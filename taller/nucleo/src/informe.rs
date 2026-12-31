//! Lo que se averigua de un programa compilado, resumido en español. Todos los nombres vienen del
//! programa analizado: pasan siempre por `celda`.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::Value;

use crate::pe::Pe;
use crate::texto::{celda, cuenta};

pub struct Resumen {
    pub titular: String,
    pub texto: String,
}

const MAX: usize = 150;

fn lista<'a>(v: &'a Value, clave: &str) -> &'a [Value] {
    v.get(clave).and_then(Value::as_array).map_or(&[], Vec::as_slice)
}

fn texto<'a>(v: &'a Value, clave: &str) -> &'a str {
    v.get(clave).and_then(Value::as_str).unwrap_or_default()
}

fn dato(v: &Value, clave: &str) -> String {
    match v.get(clave) {
        Some(Value::String(s)) if !s.is_empty() => celda(s),
        Some(Value::Number(n)) => n.to_string(),
        _ => "no lo dice".into(),
    }
}

/// Una lista en Markdown, cortada a `MAX`, que dice cuántos quedan fuera.
fn puntos<S: AsRef<str>>(t: &mut String, titulo: &str, v: impl IntoIterator<Item = S>) {
    let v: Vec<S> = v.into_iter().collect();
    if v.is_empty() {
        return;
    }
    t.push_str(&format!("\n## {titulo} ({})\n\n", v.len()));
    for x in v.iter().take(MAX) {
        t.push_str(&format!("- {}\n", celda(x.as_ref())));
    }
    if v.len() > MAX {
        t.push_str(&format!("- … y {} más, en los datos\n", v.len() - MAX));
    }
}

/// Nombres completos agrupados por paquete o espacio de nombres.
fn grupos(t: &mut String, titulo: &str, sueltos: &str, nombres: &[&str], separador: char) {
    let mut g: BTreeMap<&str, usize> = BTreeMap::new();
    for n in nombres {
        *g.entry(n.rsplit_once(separador).map_or("", |(p, _)| p)).or_default() += 1;
    }
    t.push_str(&format!("\n## {titulo} ({})\n\n| Grupo | Clases |\n|---|---|\n", g.len()));
    for (p, n) in g.iter().take(MAX) {
        t.push_str(&format!("| {} | {n} |\n", if p.is_empty() { sueltos.into() } else { celda(p) }));
    }
    if g.len() > MAX {
        t.push_str(&format!("| … y {} más, en los datos | |\n", g.len() - MAX));
    }
}

pub fn electron(r: &Value) -> Resumen {
    let nodos = r.get("graph").map_or(&[][..], |g| lista(g, "nodes"));
    let de = |clase: &'static str| nodos.iter().filter(move |n| texto(n, "kind") == clase).flat_map(|n| lista(n, "observations")).filter_map(|o| o.get("properties"));
    let modulos: BTreeSet<&str> = de("javascript-module").filter(|p| texto(p, "semantic_role") == "source-module").map(|p| texto(p, "path")).collect();
    let externos: BTreeSet<&str> = de("javascript-module").map(|p| texto(p, "specifier")).filter(|s| !s.is_empty() && !s.starts_with('.')).collect();
    let titular = format!("{} de JavaScript y {}", cuenta(modulos.len(), "módulo", "módulos"), cuenta(externos.len(), "biblioteca externa", "bibliotecas externas"));
    let mut t = String::new();
    if let Some(p) = de("package").next() {
        t.push_str(&format!("\n| Nombre | Versión | Empieza en |\n|---|---|---|\n| {} | {} | {} |\n", dato(p, "name"), dato(p, "version"), dato(p, "main")));
    }
    let n = |g: &str, c: &str| r.get(g).and_then(|x| x.get(c)).and_then(Value::as_u64).unwrap_or(0);
    let mensajes = r.get("summary").and_then(|s| s.get("ipc")).and_then(|i| i.get("operations")).and_then(Value::as_u64).unwrap_or(0);
    t.push_str(&format!(
        "\n| Ventanas | Mensajes entre procesos | Módulos nativos | Archivos leídos | Con errores |\n|---|---|---|---|---|\n| {} | {mensajes} | {} | {} | {} |\n",
        n("summary", "browser_windows"),
        n("summary", "native_addon_bindings"),
        n("statistics", "parsed_javascript_files"),
        n("statistics", "parse_failures")
    ));
    puntos(&mut t, "Bibliotecas que pide", externos);
    puntos(&mut t, "Módulos propios", modulos);
    Resumen { titular, texto: t }
}

pub fn dotnet(miembros: &Value, artefacto: &Value) -> Resumen {
    let tipos: Vec<&str> = lista(miembros, "types").iter().map(|t| texto(t, "full_name")).filter(|n| !n.starts_with('<')).collect();
    let metodos = lista(miembros, "methods");
    let titular = format!("{} y {}", cuenta(tipos.len(), "clase", "clases"), cuenta(metodos.len(), "método", "métodos"));
    let nulo = Value::Null;
    let e = artefacto.get("assembly").unwrap_or(&nulo);
    let mut t = format!("\n| Nombre | Versión |\n|---|---|\n| {} | {} |\n", dato(e, "name"), dato(e, "version"));
    grupos(&mut t, "Cómo está organizado", "(sin grupo)", &tipos, '.');

    t.push_str("\n## Clases y métodos\n\n| Clase | Métodos |\n|---|---|\n");
    let mut por: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
    for m in metodos {
        por.entry(texto(m, "declaring_type")).or_default().push(texto(m, "name"));
    }
    for (c, m) in por.iter().take(MAX) {
        let mas = if m.len() > 12 { format!(" y {} más", m.len() - 12) } else { String::new() };
        t.push_str(&format!("| {} | {}{mas} |\n", celda(c), m.iter().take(12).map(|x| celda(x)).collect::<Vec<_>>().join(", ")));
    }
    if por.len() > MAX {
        t.push_str(&format!("| … y {} más, en los datos | |\n", por.len() - MAX));
    }
    puntos(&mut t, "Bibliotecas que usa", lista(artefacto, "references").iter().map(|r| texto(r, "name")).collect::<BTreeSet<_>>());
    let mut llama: BTreeMap<String, usize> = BTreeMap::new();
    for l in lista(miembros, "call_edges").iter().filter(|l| texto(l, "target_kind") == "member-ref") {
        *llama.entry(format!("{}.{}", texto(l, "target_declaring_type"), texto(l, "target_name"))).or_default() += 1;
    }
    let mut llama: Vec<(String, usize)> = llama.into_iter().collect();
    llama.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    puntos(&mut t, "Funciones de fuera que más llama", llama.iter().take(40).map(|(n, v)| format!("{n} ({v})")));
    let textos = miembros.get("user_strings").map_or(&[][..], |s| lista(s, "literals"));
    puntos(&mut t, "Textos que lleva dentro", textos.iter().map(|x| texto(x, "value")).filter(|x| x.trim().len() > 2).collect::<BTreeSet<_>>());
    Resumen { titular, texto: t }
}

pub fn android(paquete: &Value, clases: &Value) -> Resumen {
    let nombres: Vec<&str> = lista(clases, "matches").iter().filter_map(Value::as_str).collect();
    let total = paquete.get("class_count").and_then(Value::as_u64).unwrap_or(nombres.len() as u64) as usize;
    let permisos: Vec<&str> = lista(paquete, "permissions").iter().filter_map(Value::as_str).collect();
    let titular = format!("{} y {}", cuenta(total, "clase", "clases"), cuenta(permisos.len(), "permiso", "permisos"));
    let mut t = format!(
        "\n| Paquete | Versión | Android mínimo | Pensada para |\n|---|---|---|---|\n| {} | {} | {} | {} |\n",
        dato(paquete, "package_name"),
        dato(paquete, "version_name"),
        dato(paquete, "min_sdk"),
        dato(paquete, "target_sdk")
    );
    puntos(&mut t, "Permisos que pide", permisos);
    grupos(&mut t, "Cómo está organizada", "(sin grupo)", &nombres, '.');
    if nombres.len() < total {
        t.push_str(&format!("\nEl motor dio {} de {total} nombres de clase.\n", nombres.len()));
    }
    Resumen { titular, texto: t }
}

pub fn java(clases: &[String]) -> Resumen {
    let nombres: Vec<String> = clases.iter().map(|c| c.trim_end_matches(".class").replace('/', ".")).collect();
    let nombres: Vec<&str> = nombres.iter().map(String::as_str).filter(|n| !n.ends_with("module-info")).collect();
    let mut t = String::new();
    grupos(&mut t, "Cómo está organizado", "(sin grupo)", &nombres, '.');
    puntos(&mut t, "Clases", nombres.iter().filter(|n| !n.contains('$')));
    Resumen { titular: cuenta(nombres.len(), "clase", "clases"), texto: t }
}

/// Qué suele indicar cada biblioteca de Windows.
const PISTAS: [(&str, &[&str]); 11] = [
    ("Red e internet", &["ws2_32", "winhttp", "wininet", "urlmon", "iphlpapi", "dnsapi"]),
    ("Ventanas y dibujo", &["user32", "gdi32", "gdiplus", "comctl32", "comdlg32", "uxtheme", "dwmapi", "d2d1", "dwrite"]),
    ("Gráficos 3D", &["d3d9", "d3d11", "d3d12", "dxgi", "opengl32", "vulkan-1"]),
    ("Sonido", &["winmm", "dsound", "xaudio2_9", "mmdevapi", "avrt"]),
    ("Vídeo y cámara", &["mf", "mfplat", "mfreadwrite", "avicap32", "msvfw32"]),
    ("Cifrado y certificados", &["bcrypt", "ncrypt", "crypt32", "secur32"]),
    ("Registro, usuarios y servicios", &["advapi32", "userenv", "samcli", "netapi32"]),
    ("Impresión", &["winspool"]),
    ("Mandos y teclado", &["xinput1_4", "xinput1_3", "dinput8", "hid"]),
    ("Bases de datos", &["odbc32", "sqlite3"]),
    ("Instaladores", &["msi", "setupapi", "cabinet"]),
];

pub fn nativo(p: &Pe, recursos: Option<&Value>) -> Resumen {
    let funciones: usize = p.importa.iter().map(|(_, f)| f.len()).sum();
    let titular = format!("Usa {} y pide {}", cuenta(p.importa.len(), "biblioteca", "bibliotecas"), cuenta(funciones, "función", "funciones"));
    let mut t = format!("\n| Para | Partes | Funciones que ofrece |\n|---|---|---|\n| {} | {} | {} |\n", p.maquina, celda(&p.secciones.join(", ")), p.ofrece.len());
    let base = |b: &str| b.to_lowercase().trim_end_matches(".dll").trim_end_matches(".drv").to_string();
    let usa: BTreeSet<String> = p.importa.iter().map(|(b, _)| base(b)).collect();
    let pistas: Vec<String> = PISTAS
        .iter()
        .filter_map(|(que, libs)| {
            let hay: Vec<&str> = libs.iter().copied().filter(|l| usa.contains(*l)).collect();
            (!hay.is_empty()).then(|| format!("{que}: por {}", hay.join(", ")))
        })
        .collect();
    puntos(&mut t, "Para qué parece prepararse", pistas);
    t.push_str("\n## Bibliotecas y funciones que pide\n\n| Biblioteca | Funciones |\n|---|---|\n");
    for (b, f) in p.importa.iter().take(MAX) {
        let mas = if f.len() > 25 { format!(" y {} más", f.len() - 25) } else { String::new() };
        t.push_str(&format!("| {} | {}{mas} |\n", celda(b), f.iter().take(25).map(|x| celda(x)).collect::<Vec<_>>().join(", ")));
    }
    puntos(&mut t, "Funciones que ofrece", &p.ofrece);
    if let Some(r) = recursos {
        t.push_str(&format!("\nRecursos dentro (iconos, textos, imágenes): {}.\n", lista(r, "resources").len()));
    }
    if p.incompleto {
        t.push_str("\n**Ojo:** alguna lista está cortada o dañada en el propio programa.\n");
    }
    t.push_str("\nEsto es lo que declara la cabecera; un programa puede pedir más cosas mientras funciona. Para ver su código hace falta instalar Ghidra.\n");
    Resumen { titular, texto: t }
}

#[cfg(test)]
mod pruebas {
    use super::*;
    use serde_json::json;

    #[test]
    fn dotnet_agrupa_y_no_deja_pasar_marcas_ajenas() {
        let m = json!({
            "types": [{"full_name": "<Module>"}, {"full_name": "Ej.Nota"}, {"full_name": "Ej.Datos.Caja"}, {"full_name": "Suelta"}],
            "methods": [{"declaring_type": "Ej.Nota", "name": ".ctor"}, {"declaring_type": "Ej.Nota", "name": "Largo|x"}],
            "call_edges": [{"target_kind": "member-ref", "target_declaring_type": "System.String", "target_name": "get_Length"}, {"target_kind": "method-def", "target_declaring_type": "Ej.Nota", "target_name": "x"}],
            "user_strings": {"literals": [{"value": "[pulsa](http://malo)"}, {"value": " "}]}});
        let r = dotnet(&m, &json!({"assembly": {"name": "nota", "version": "1.0"}, "references": [{"name": "mscorlib"}]}));
        assert_eq!(r.titular, "3 clases y 2 métodos");
        for x in ["| Ej.Datos | 1 |", "| (sin grupo) | 1 |", "Largo\\|x", "System.String.get\\_Length (1)", "- mscorlib", "\\[pulsa\\]"] {
            assert!(r.texto.contains(x), "falta {x} en:\n{}", r.texto);
        }
    }

    #[test]
    fn una_respuesta_sin_datos_no_rompe_el_resumen() {
        let v = json!({});
        for r in [electron(&v), dotnet(&v, &v), android(&v, &v), java(&[]), nativo(&Pe::default(), Some(&v))] {
            assert!(!r.titular.is_empty());
        }
    }

    #[test]
    fn android_dice_si_falta_algo() {
        let r = android(&json!({"class_count": 3, "package_name": "com.x", "permissions": ["android.permission.INTERNET"]}), &json!({"matches": ["com.x.A", "com.x.b.C"]}));
        assert_eq!(r.titular, "3 clases y 1 permiso");
        assert!(r.texto.contains("2 de 3 nombres"));
    }
}
