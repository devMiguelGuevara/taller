"""Consulta en OSV (https://osv.dev) si las dependencias fijadas tienen vulnerabilidades conocidas.

Uso:  python -I scripts/dependencias.py <carpeta con los repos> <carpeta de resultados>

Solo envia nombres y versiones de paquetes publicos. No descarga ni instala ningun paquete.
"""
import concurrent.futures as cf
import json
import os
import re
import sys
import tomllib
import urllib.request

API = "https://api.osv.dev/v1/"


def pide(ruta, cuerpo=None):
    datos = json.dumps(cuerpo).encode() if cuerpo is not None else None
    req = urllib.request.Request(API + ruta, data=datos, headers={"Content-Type": "application/json"})
    with urllib.request.urlopen(req, timeout=40) as r:
        return json.load(r)


def cargo(ruta, raices=None):
    with open(ruta, "rb") as f:
        pk = tomllib.load(f)["package"]
    if raices:  # solo lo que alcanzan los crates que conservamos
        por_nombre = {}
        for p in pk:
            por_nombre.setdefault(p["name"], []).append(p)
        vistos, cola = set(), [p for r in raices for p in por_nombre[r]]
        while cola:
            p = cola.pop()
            k = (p["name"], p["version"])
            if k in vistos:
                continue
            vistos.add(k)
            for d in p.get("dependencies", []):
                partes = d.split()
                cola += [q for q in por_nombre[partes[0]] if len(partes) == 1 or q["version"] == partes[1]]
        pk = [p for p in pk if (p["name"], p["version"]) in vistos]
    otras = sorted({p["source"] for p in pk if p.get("source") and "crates.io" not in p["source"]})
    return {("crates.io", p["name"], p["version"]) for p in pk if "crates.io" in p.get("source", "")}, otras


def pnpm(ruta):
    with open(ruta, encoding="utf-8") as f:
        t = f.read()
    sec = t.split("\npackages:\n", 1)[1].split("\nsnapshots:\n", 1)[0]
    return {("npm", m[1], m[2]) for m in re.finditer(r"^  '?((?:@[^/\s]+/)?[^@\s']+)@([^:'(\s]+)'?:", sec, re.M)}, []


def uv(ruta):
    with open(ruta, "rb") as f:
        pk = tomllib.load(f)["package"]
    return {("PyPI", p["name"], p["version"]) for p in pk if "registry" in p.get("source", {})}, []


def main():
    base, salida = sys.argv[1], sys.argv[2]
    j = lambda *p: os.path.join(base, *p)
    conj = {
        "rust-anything": cargo(j("rust-anything", "Cargo.lock")),
        "rscode": cargo(j("rscode", "native", "Cargo.lock")),
        "rustyfiles (4 librerias)": cargo(j("rustyfiles", "Cargo.lock"), ["rf-core", "rf-archive", "rf-convert", "rf-jxl"]),
        "plane (web)": pnpm(j("plane", "pnpm-lock.yaml")),
        "plane (api)": uv(j("plane", "apps", "api", "uv.lock")),
    }
    todo = sorted(set().union(*(c for c, _ in conj.values())))
    lotes = [todo[i:i + 500] for i in range(0, len(todo), 500)]
    consulta = lambda l: pide("querybatch", {"queries": [{"package": {"ecosystem": e, "name": n}, "version": v} for e, n, v in l]})["results"]
    with cf.ThreadPoolExecutor(8) as ex:
        res = [r for lote in ex.map(consulta, lotes) for r in lote]
        vul = {p: [v["id"] for v in r["vulns"]] for p, r in zip(todo, res) if r.get("vulns")}
        ids = sorted({i for v in vul.values() for i in v})
        det = dict(zip(ids, ex.map(lambda i: pide("vulns/" + i), ids)))
    informe = {}
    for nombre, (pk, otras) in conj.items():
        filas = []
        for p in sorted(pk):
            for i in vul.get(p, []):
                d = det[i]
                esp = d.get("database_specific", {})
                filas.append({"paquete": p[1], "version": p[2], "id": i, "gravedad": esp.get("severity") or esp.get("informational") or "sin clasificar",
                              "malware": i.startswith("MAL-"), "resumen": d.get("summary", "")[:160]})
        if not pk:
            sys.exit("ERROR: %s salio con 0 paquetes; no se leyo su lockfile" % nombre)
        informe[nombre] = {"paquetes": len(pk), "fuera_de_registro": otras, "avisos": filas}
        print("=== %s: %d paquetes, %d avisos, malware: %d" % (nombre, len(pk), len(filas), sum(f["malware"] for f in filas)))
        for f in filas[:40]:
            print("   %-14s %s %s  %s  %s" % (f["gravedad"], f["paquete"], f["version"], f["id"], f["resumen"][:95]))
        for o in otras:
            print("   git:", o)
    os.makedirs(salida, exist_ok=True)
    with open(os.path.join(salida, "dependencias-osv.json"), "w", encoding="utf-8") as f:
        json.dump(informe, f, ensure_ascii=False, indent=1)


if __name__ == "__main__":
    main()
