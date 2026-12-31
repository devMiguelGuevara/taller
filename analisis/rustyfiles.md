# rustyfiles

**Qué es:** un explorador de archivos para Windows y macOS escrito en Rust.

**Veredicto: el programa queda descartado; cuatro de sus librerías sí te sirven.** Son la mejor base para construir algo propio.

| Dato | Valor |
|---|---|
| Versión | `v1.3.4` (`2b79409`) |
| Licencia | MIT |
| Descargado | 117 archivos. Se excluyeron 7.676 |
| Edad | Creado el 7-11-2026. El autor principal hace casi todos los cambios |

## Por qué se descartó el programa

- Microsoft Defender marcó su descarga como troyano ([aviso 1200](https://github.com/gelenmedya/rustyfiles/issues/1200)). El autor dice que es un falso positivo. **No lo puedo confirmar**, así que no se descargó.
- Hace cosas legítimas en un explorador, pero muy invasivas: ayudante con permisos de administrador, reemplazo opcional del escritorio, una DLL que se carga en otros programas y [captura global de teclado](https://github.com/gelenmedya/rustyfiles/blob/v1.3.4/docs/switcher.md) para su Alt+Tab.
- Suma 21 avisos de seguridad en menos de dos meses, todos corregidos en esta versión.

En lo que revisé de su código no encontré comportamiento malicioso. Se descarta por prudencia, como pediste.

## Qué piezas aprovechar

| Librería | Líneas | Pruebas | Qué hace |
|---|---|---|---|
| `rf-core` | 28.399 | 667 | Lógica pura, sin tocar el disco en la mayoría de módulos |
| `rf-archive` | 10.149 | 125 | Leer ZIP, 7z, TAR, RAR e ISO; crear ZIP, 7z y TAR; contraseñas y volúmenes |
| `rf-convert` | 10.621 | 90 | Convertir imágenes, documentos, tablas, PDF y audio |
| `rf-jxl` | 2.622 | 22 | Codificador JPEG XL propio |

Lo más útil dentro de ellas:

- **Organizar carpetas por reglas**, sin sobrescribir nunca: [plan.rs:300](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/organize/plan.rs#L300)
- **Renombrar en lote** detectando choques: [rename.rs:301](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/rename.rs#L301)
- **Comparar carpetas**: [treecompare.rs:182](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/treecompare.rs#L182)
- **Comparar archivos** línea a línea: [filediff.rs:76](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/filediff.rs#L76)
- **Listar, extraer y comprimir**: [lib.rs:749](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-archive/src/lib.rs#L749), [lib.rs:1157](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-archive/src/lib.rs#L1157), [lib.rs:1931](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-archive/src/lib.rs#L1931)
- **Convertir imágenes**: [lib.rs:255](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-convert/src/lib.rs#L255)

## Qué comprobé de las cuatro librerías

- Ninguna abre conexiones de red ni carga DLL, y ninguna depende de las piezas excluidas.
- `rf-core`, `rf-convert` y `rf-jxl` no usan `unsafe`. `rf-archive` lo usa en 14 líneas.
- `rf-archive` solo lanza otro programa fuera de las pruebas en dos casos: WinRAR si lo tienes instalado ([winrar.rs](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-archive/src/winrar.rs)) y una consulta de idioma en macOS. Al crear un RAR con contraseña, esta queda visible en la lista de procesos. **Recomiendo no usar ese módulo.**

## Riesgos y límites

- **Compilan por separado** con un `Cargo.toml` nuevo y Rust 1.95: 840 pruebas aprobadas, 0 fallos y 9 omitidas. Se usan en [`archivador`](../archivador/); los cambios están en [CAMBIOS.md](../archivador/CAMBIOS.md).
- Dependencias: 328 paquetes y 12 avisos. Nueve son de `heapless`, que entra por el codificador de audio FLAC. Los otros tres son paquetes sin mantenimiento.
- El audio Opus usa código traído directamente de otro repositorio, `storytold/filmcraft`, que no revisé. **Recomiendo dejar fuera el audio y el vídeo de `rf-convert`**: así desaparecen esa dependencia y los avisos de `heapless`.
