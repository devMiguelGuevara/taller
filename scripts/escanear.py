"""Escaner estatico: lee los archivos como bytes. No importa, compila ni ejecuta nada de los repos.

Uso:  python -I scripts/escanear.py <carpeta con los repos> <carpeta de resultados>

Un hallazgo es una pista para revisar a mano, no una condena: un explorador de archivos o una
herramienta que lanza compiladores usan de forma legitima muchas de estas funciones.
"""
import collections
import concurrent.futures as cf
import json
import os
import re
import sys

# (regla, gravedad, subcadenas en minuscula que deben aparecer para probar la regex, regex)
REGLAS = [
    ("defender-manipulado", "alta", [b"mppreference", b"disableantispyware", b"amsiscanbuffer", b"amsiinitfailed"],
     rb"(add|set)-mppreference|disableantispyware|amsiscanbuffer|amsiinitfailed"),
    ("powershell-ofuscado", "alta", [b"encodedcommand", b"frombase64string", b" -enc "],
     rb"-encodedcommand|frombase64string|powershell[^\n]{0,80}\s-enc\s"),
    ("descarga-y-ejecuta", "alta", [b"iex", b"invoke-expression", b"downloadstring", b"| sh", b"| bash", b"|sh", b"|bash"],
     rb"\b(iex|invoke-expression)\b[^\n]{0,120}(http|irm|iwr|webclient|invoke-)|(irm|iwr|downloadstring)[^\n]{0,160}\|\s*iex|(curl|wget)[^\n|]{0,200}\|\s*(sudo\s+)?(ba)?sh\b"),
    ("lolbin-descarga", "alta", [b"certutil", b"bitsadmin", b"mshta", b"regsvr32"],
     rb"certutil[^\n]{0,40}(-urlcache|-decode)|bitsadmin\s*/transfer|mshta\s+http|regsvr32[^\n]{0,40}/i:http"),
    ("inyeccion-procesos", "alta", [b"createremotethread", b"writeprocessmemory", b"virtualallocex", b"ntunmapviewofsection", b"queueuserapc"],
     rb"createremotethread|writeprocessmemory|virtualallocex|ntunmapviewofsection|queueuserapc"),
    ("captura-teclado", "alta", [b"setwindowshookex", b"getasynckeystate", b"wh_keyboard_ll", b"pynput"],
     rb"setwindowshookex|getasynckeystate|wh_keyboard_ll|\bpynput\b"),
    ("robo-credenciales", "alta", [b"login data", b"cookies.sqlite", b"logins.json", b"wallet.dat", b"cryptunprotectdata", b"mimikatz", b"lsass", b"key4.db"],
     rb"user data[^\n]{0,60}login data|cookies\.sqlite|logins\.json|key4\.db|wallet\.dat|cryptunprotectdata|mimikatz|\blsass\b"),
    ("exfiltracion", "alta", [b"api.telegram.org/bot", b"discord.com/api/webhooks", b"discordapp.com/api/webhooks", b"webhook.site", b"ngrok", b"pastebin.com/raw", b"transfer.sh"],
     rb"api\.telegram\.org/bot|discord(app)?\.com/api/webhooks/\d|webhook\.site/|\.ngrok(-free)?\.|pastebin\.com/raw|transfer\.sh/"),
    ("minero", "alta", [b"stratum+", b"xmrig", b"coinhive"], rb"stratum\+(tcp|ssl)|\bxmrig\b|coinhive"),
    ("persistencia", "media", [b"currentversion\\run", b"currentversion\\\\run", b"schtasks", b"register-scheduledtask", b"winlogon", b"launchagents", b"crontab", b"/etc/cron"],
     rb"currentversion\\{1,2}run|schtasks|register-scheduledtask|winlogon|launchagents|crontab\s+-|/etc/cron"),
    ("codigo-dinamico", "media", [b"eval(", b"exec(", b"new function(", b"marshal.loads", b"pickle.loads", b"__import__("],
     rb"eval\(\s*(atob|unescape|buffer\.from|base64|decode)|exec\(\s*(base64|zlib|bytes|marshal|compile|codecs)|marshal\.loads|pickle\.loads|new function\([^)\n]{0,40}(atob|decode)"),
    ("script-instalacion-npm", "media", [b"preinstall", b"postinstall", b"\"install\""], rb"\"(preinstall|install|postinstall)\"\s*:\s*\"[^\"]+\""),
    ("secreto", "media", [b"akia", b"ghp_", b"github_pat_", b"sk-ant-", b"private key-----", b"xoxb-", b"aiza"],
     rb"(?-i:\bAKIA[0-9A-Z]{16}\b|\bghp_[A-Za-z0-9]{36}\b|\bgithub_pat_[A-Za-z0-9_]{60,}|\bsk-ant-[A-Za-z0-9_-]{30,}|-----BEGIN [A-Z ]*PRIVATE KEY-----|\bxoxb-[0-9]{8,}-|\bAIza[0-9A-Za-z_-]{35}\b)"),
    ("instruccion-oculta-ia", "alta", [b"ignore ", b"disregard", b"the user", b"exfiltrat"],
     rb"(ignore|disregard) (all |any )?(the )?(previous|prior|above|system) (instructions|prompts?|rules)|(do not|don't|never) (tell|inform|alert|mention (this|it) to) the user"),
    ("ejecuta-procesos", "info", [b"command::new", b"child_process", b"subprocess", b"os.system", b"start-process", b"shellexecute", b"createprocess"],
     rb"command::new\s*\(|child_process|\bsubprocess\.(run|popen|call|check_)|os\.system\(|start-process|shellexecute(ex)?w?\b|createprocess(asuser)?w?\b"),
]
REGLAS = [(n, g, s, re.compile(r, re.I)) for n, g, s, r in REGLAS]

# Direccion bidi, ancho cero y etiquetas Unicode, que sirven para esconder texto en el codigo
OCULTO = re.compile("[\u202a-\u202e\u2066-\u2069\u200b\u2060\U000e0000-\U000e007f]")
BASE64 = re.compile(rb"[A-Za-z0-9+/]{1200,}={0,2}")
MAGIA = [(b"MZ", "ejecutable Windows"), (b"\x7fELF", "ejecutable Linux"), (b"\xcf\xfa\xed\xfe", "ejecutable macOS"),
         (b"\xca\xfe\xba\xbe", "Mach-O/clase Java"), (b"\0asm", "WebAssembly"), (b"PK\x03\x04", "zip"),
         (b"\x1f\x8b\x08", "gzip"), (b"Rar!", "rar"), (b"7z\xbc\xaf", "7z"), (b"\xfd7zXZ", "xz")]
CODIGO = {".rs", ".py", ".js", ".mjs", ".cjs", ".ts", ".tsx", ".jsx", ".sh", ".ps1", ".bat", ".cmd", ".go", ".rb", ".java", ".kt",
          ".php", ".cs", ".swift", ".c", ".h", ".toml", ".json", ".yml", ".yaml", ".md", ".mdx"}


def clase(ruta):
    p = "/" + ruta.lower()
    if re.search(r"/(tests?|__tests__|fixtures?|testdata|evals|demo|examples?|bench(es)?)/|[._]test\.|_tests?\.rs$", p):
        return "prueba"
    if p.endswith((".md", ".mdx", ".txt", ".body")) or "/docs/" in p:
        return "texto"
    if "/.github/" in p:
        return "ci"
    return "codigo"


def archivo(args):
    base, ruta = args
    with open(os.path.join(base, ruta), "rb") as f:
        datos = f.read()
    ruta = ruta.replace("\\", "/")
    out = []

    def anota(regla, grav, pos, texto):
        out.append({"regla": regla, "gravedad": grav, "clase": clase(ruta), "archivo": ruta,
                    "linea": datos.count(b"\n", 0, pos) + 1, "extracto": texto})

    for firma, que in MAGIA:
        if datos.startswith(firma) and not (firma == b"MZ" and datos[:400].isascii() and b"\0" not in datos[:400]):
            anota("binario", "alta", 0, "%s, %d bytes" % (que, len(datos)))
    # Instrucciones para asistentes de IA que mandan descargar algo: su contenido puede cambiar sin aviso
    if re.search(r"(^|/)(\.claude|\.agents|skills)/|(^|/)(agents|claude)\.md$", ruta.lower()):
        m = re.search(rb"(?m)^\s*(curl|wget)\b|npx (-y )?[\w@/-]+@latest", datos)
        if m:
            anota("ia-descarga-remota", "media", m.start(), m.group().decode().strip())
    es_binario = b"\0" in datos[:4096]
    if es_binario:
        return out
    minus = datos.lower()
    for nombre, grav, pistas, rx in REGLAS:
        if not any(p in minus for p in pistas):
            continue
        for i, m in enumerate(rx.finditer(datos)):
            if i >= 15:
                break
            ini = datos.rfind(b"\n", 0, m.start()) + 1
            fin = datos.find(b"\n", m.end())
            linea = datos[ini:fin if fin > 0 else len(datos)]
            corte = max(0, m.start() - ini - 60)
            anota(nombre, grav, m.start(), linea[corte:corte + 220].decode("utf-8", "replace").strip())
    ext = os.path.splitext(ruta)[1].lower()
    if ext in CODIGO:
        texto = datos.decode("utf-8", "replace")
        m = OCULTO.search(texto)
        if m:
            chars = collections.Counter("U+%04X" % ord(c) for c in OCULTO.findall(texto))
            ln = texto.count("\n", 0, m.start()) + 1
            out.append({"regla": "unicode-oculto", "gravedad": "media", "clase": clase(ruta), "archivo": ruta, "linea": ln,
                        "extracto": " ".join("%s x%d" % x for x in chars.most_common(5))})
        m = BASE64.search(datos)
        if m:
            anota("bloque-base64", "media", m.start(), "%d caracteres: %s..." % (len(m.group()), m.group()[:50].decode()))
    return out


def main():
    origen, salida = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
    if os.name == "nt":
        origen = "\\\\?\\" + origen
    os.makedirs(salida, exist_ok=True)
    with cf.ProcessPoolExecutor(max_workers=max(2, (os.cpu_count() or 4) - 3)) as ex:
        for repo in sorted(os.listdir(origen)):
            base = os.path.join(origen, repo)
            rutas = []
            for d, subs, fs in os.walk(base):
                if ".git" in subs:
                    subs.remove(".git")
                rutas += [os.path.relpath(os.path.join(d, f), base) for f in fs]
            hall = [h for r in ex.map(archivo, [(base, r) for r in rutas], chunksize=60) for h in r]
            with open(os.path.join(salida, repo + ".json"), "w", encoding="utf-8") as f:
                json.dump({"repo": repo, "archivos": len(rutas), "hallazgos": hall}, f, ensure_ascii=False, indent=1)
            print("=== %s: %d archivos, %d pistas" % (repo, len(rutas), len(hall)))
            for (g, r, c), n in sorted(collections.Counter((h["gravedad"], h["regla"], h["clase"]) for h in hall).items()):
                print("   %-6s %-24s %-7s %d" % (g, r, c, n))


if __name__ == "__main__":
    main()
