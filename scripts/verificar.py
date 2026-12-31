"""Comprueba archivador contra resultados calculados aparte con Python y tar. Uso: verifica.py EXE CARPETA_VACIA"""
import hashlib, os, random, re, shutil, subprocess, sys, tarfile, unicodedata, zipfile
exe, base = os.path.abspath(sys.argv[1]), os.path.abspath(sys.argv[2])
L = lambda p: "\\\\?\\" + p
fallos = []
def ok(que, cond, extra=""):
    print(("bien  " if cond else "FALLO ") + que + ("" if cond else "  " + str(extra)[:900]));  fallos.append(que) if not cond else None
def corre(*a):
    r = subprocess.run([exe, *a], capture_output=True); return r.returncode, r.stdout.decode("utf-8"), r.stderr.decode("utf-8")
def huella(raiz):
    h = {}
    for d, sub, fs in os.walk(L(raiz)):
        for x in sub + fs:
            p = os.path.join(d, x); st = os.lstat(p)
            h[p] = (st.st_mtime_ns, st.st_ctime_ns, st.st_size if x in fs else 0, st.st_file_attributes, hashlib.sha256(open(p, "rb").read()).hexdigest() if x in fs else "")
    return h
rnd = random.Random(7)
silabas = ["ñu", "ca", "té", "Pi", "lü", "so", "x", "año", " y ", "日本", "é", "É", "straße", "👍"]
nombre = lambda: ("".join(rnd.choice(silabas) for _ in range(rnd.randint(2, 6)))).strip() + rnd.choice([".txt", ".jpg", "", ".tar.gz"])
A, B = os.path.join(base, "A"), os.path.join(base, "B")
def crea(raiz, rel, datos, t):
    p = L(os.path.join(raiz, rel)); os.makedirs(os.path.dirname(p), exist_ok=True)
    if os.path.lexists(p): return False
    open(p, "wb").write(datos); os.utime(p, (t, t)); return True
carpetas = [""]
for _ in range(120): carpetas.append(os.path.join(rnd.choice(carpetas), "c " + nombre().replace(".", "_")))
for i in range(3000):
    rel = os.path.join(rnd.choice(carpetas), f"{i} {nombre()}"); d = rnd.randbytes(rnd.randint(0, 400)); t = 1_700_000_000 + rnd.randint(0, 10**7)
    q = rnd.random()
    if q < .8: crea(A, rel, d, t); crea(B, rel, d, t + (1 if q < .1 else 0))      # iguales (1 s de margen)
    elif q < .84: crea(A, rel, d, t)
    elif q < .88: crea(B, rel, d, t)
    elif q < .91: crea(A, rel, d, t + 500); crea(B, rel, d + b"z", t)
    elif q < .94: crea(A, rel, d, t); crea(B, rel, d, t + 500)
    elif q < .97: crea(A, rel, d, t); crea(B, rel, d + b"zz", t)
    else: crea(A, rel, d + b"a", t); crea(B, rel, d + b"b", t)
for c in carpetas[::9]: os.makedirs(L(os.path.join(A, c, "vacía")), exist_ok=True)
def arbol(raiz):
    r = {}
    for d, sub, fs in os.walk(L(raiz)):
        for x in sub + fs:
            p = os.path.join(d, x); rel = p[len(L(raiz)) + 1:]
            r[rel.lower()] = (rel, x in sub, os.stat(p).st_size, os.stat(p).st_mtime_ns // 10**6, p)
    return r
a, b = arbol(A), arbol(B)
def esperado(contenido):
    g = {}
    def pon(t, v): g.setdefault(t, set()).add(v)
    for x, y, t in ((a, b, "Solo en A"), (b, a, "Solo en B")):
        for k, (rel, dr, *_ ) in x.items():
            if k not in y and (os.path.dirname(k) == "" or os.path.dirname(k) in y): pon(t, rel + ("\\" if dr else ""))
    for k in a.keys() & b.keys():
        (rel, da, sa, ta, pa), (_, db, sb, tb, pb) = a[k], b[k]
        if da or db: continue
        igual = open(pa, "rb").read() == open(pb, "rb").read()
        if abs(ta - tb) > 2000: pon("Solo cambia la fecha (el contenido es igual)" if contenido and igual else "Más recientes en A" if ta > tb else "Más recientes en B", rel)
        elif sa != sb: pon("Misma fecha y distinto tamaño", rel)
        elif contenido and not igual: pon("Distintos por dentro", rel)
    return g
def grupos(t):
    g, act = {}, None
    for l in t.split("\n"):
        m = re.fullmatch(r"(.+) \((\d+)\)", l)
        if m and not l.startswith(" "): act = m[1]; g[act] = set(); n = int(m[2]); continue
        if act and l.startswith("  "): g[act].add(l[2:])
        else: act = None
    return g
h = huella(base)
for cont in (False, True):
    c, t, e = corre("comparar", A, B, *(["--contenido"] if cont else [])); g, x = grupos(t), esperado(cont)
    ok(f"comparar contenido={cont}: código 1", c == 1, (c, e)); ok(f"  mismos grupos que Python: { {k: len(v) for k, v in x.items()} }", g == x, {k: (g.get(k, set()) ^ x.get(k, set())) for k in g.keys() | x.keys() if g.get(k) != x.get(k)})
c, t, e = corre("comparar", A, A, "--contenido"); ok("una carpeta consigo misma: 0", c == 0 and "coinciden" in t, t)
ok("comparar no modifica nada (%d elementos)" % len(h), huella(base) == h)
# --- listar
arch = os.path.join(base, "arch"); src = os.path.join(base, "src"); os.makedirs(arch)
for i in range(40): crea(src, os.path.join(rnd.choice(["", "uno", "dos ñ", "dos ñ\\tres"]), f"{i} documento {'áé' if i % 3 else 'x'}.txt"), rnd.randbytes(rnd.randint(0, 5000)), 1_710_000_000 + i * 1000)
fichero = {r[0].replace("\\", "/"): r[2] for r in arbol(src).values() if not r[1]}
with zipfile.ZipFile(f"{arch}\\py.zip", "w", zipfile.ZIP_DEFLATED) as z: [z.write(os.path.join(src, k), k) for k in fichero]
for ext, m in (("tar", "w"), ("tar.gz", "w:gz"), ("tar.xz", "w:xz"), ("tar.bz2", "w:bz2")):
    with tarfile.open(f"{arch}\\py.{ext}", m) as z: [z.add(os.path.join(src, k), k) for k in fichero]
tar = r"C:\Windows\System32\tar.exe"
for f, n in (("7zip", "w.7z"), ("iso9660", "w.iso"), ("zip", "w.zip")):
    r = subprocess.run([tar, "--format", f, "-cf", f"{arch}\\{n}", "-C", src, "."], capture_output=True, text=True); print("   tar crea", n, r.returncode, r.stderr[:120])
def leido(t):
    o = {}
    for l in t.split("\n"):
        m = re.match(r"  +(\S+(?: [KMG]?B)?)  (.{16})  (.*)$", l)
        if m and m[1] != "carpeta": o[m[3]] = m[1]
    return o
def tam(n):
    if n < 1024: return f"{n} B"
    return f"{n/1024:.1f} KB".replace(".", ",")
h = huella(base)
for n in sorted(os.listdir(arch)):
    c, t, e = corre("listar", f"{arch}\\{n}"); x = {k: tam(v) for k, v in fichero.items()}
    g = leido(t); ok(f"listar {n}: {len(g)} archivos, mismos nombres y tamaños", c == 0 and g == x, (c, e, sorted(set(g.items()) ^ set(x.items()))[:6]))
# dañados: recortes y bytes cambiados; nunca debe bloquearse ni caerse
malos = os.path.join(base, "malos"); os.makedirs(malos); cod = {}
for n in os.listdir(arch):
    d = open(f"{arch}\\{n}", "rb").read()
    for j in range(12):
        m = bytearray(d[: rnd.randint(1, len(d))] if j % 2 else d)
        for _ in range(0 if j % 2 else rnd.randint(1, 40)): m[rnd.randrange(len(m)) if j % 4 else max(0, len(m) - rnd.randint(1, min(len(m), 400)))] = rnd.randrange(256)
        p = f"{malos}\\{j} {n}"; open(p, "wb").write(m)
        try: r = subprocess.run([exe, "listar", p], capture_output=True, timeout=20); k = r.returncode
        except subprocess.TimeoutExpired: k = "bloqueado"
        cod[k] = cod.get(k, 0) + 1
        if k == 2 and not r.stderr.startswith(b"Error: "): cod["sin mensaje"] = 1
ok(f"archivos dañados: solo códigos 0 o 2 {cod}", set(cod) <= {0, 2}, cod)
h2 = huella(base); ok("listar no modifica nada (%d elementos)" % len(h), all(h2.get(k) == v for k, v in h.items() if k != L(base)))
print("\nFALLOS:", fallos or "ninguno"); sys.exit(bool(fallos))
