# Cómo combinar los cuatro

> **Actualización del 30-12-2026:** lo que se construyó después es [`taller`](README.md#taller), un orquestador con rust-anything y REA. Sustituye a la opción 2, sin Plane. Lo de abajo es la comparación original, sin cambios. Plan 2

**Recomendación: empezar por una herramienta de archivos propia (opción 1) y añadir después el tablero de migración (opción 2).** La primera versión de la opción 1 ya existe: [`archivador`](archivador/). Funciona sola en tu PC, sin servidores, y te sirve aunque no tengas nada que migrar.

## Qué papel hace cada uno

```mermaid
flowchart LR
    RF["rustyfiles<br/>4 librerías"] --> H["Tu herramienta<br/>de archivos"]
    RS["rscode<br/>crates sueltos y reglas"] --> H
    TU["Tus scripts actuales"] --> RA["rust-anything<br/>analiza y comprueba"]
    RA --> H
    RA -->|"JSON"| P["Tu puente"]
    P -->|"API"| PL["Plane<br/>servicio aparte"]
```

## Comparación

| | Opción | Qué obtienes | Esfuerzo | ¿La recomiendo? |
|---|---|---|---|---|
| 1 | Herramienta de archivos propia | Un programa tuyo para organizar, renombrar, comparar, comprimir y convertir | Mediano | **Sí. Primera versión hecha**, de solo lectura |
| 2 | Tablero de migración | Cada parte por migrar aparece como tarea en Plane y se actualiza sola | Pequeño, más montar Plane | **Sí, después**, si tienes código que migrar |
| 3 | Visor de código y diferencias | Un visor con colores y comparación | Mediano | Solo si te interesa ese caso |
| 4 | Unir rustyfiles y rscode en una sola aplicación | Explorador y editor juntos | Muy grande | **No** |

## Opción 1: herramienta de archivos propia

Un programa de línea de comandos en Rust.

| Función | Estado |
|---|---|
| Comparar carpetas | **Hecho** |
| Organizar por reglas | **Hecho solo como simulación** |
| Listar archivos comprimidos | **Hecho** |
| Mover, renombrar, extraer, comprimir y convertir de verdad | Sin hacer |

Piezas que se usan o se podrían usar:

| Función | Pieza |
|---|---|
| Organizar por reglas | [organize/plan.rs:300](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/organize/plan.rs#L300): calcula los pasos sin tocar el disco y nunca sobrescribe |
| Renombrar | [rename.rs:301](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/rename.rs#L301) |
| Comparar | [treecompare.rs:182](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/treecompare.rs#L182) y [filediff.rs:76](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-core/src/filediff.rs#L76) |
| Comprimir y extraer | [rf-archive](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-archive/src/lib.rs), sin su módulo de WinRAR |
| Convertir | [rf-convert](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/crates/rf-convert/src/lib.rs), solo imágenes, tablas y documentos |
| Guardar ajustes | [config](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/config/src/lib.rs) de rscode, opcional |

**Lo que falta por escribir:** la parte que mueve archivos de verdad. Las librerías planifican; quien ejecuta es tu programa.

**Riesgos:**
- Las librerías compilan por separado y pasan sus pruebas, pero `rf-convert` no se usa todavía en la herramienta.
- Mover o renombrar archivos exige un modo de simulación por defecto.

**Licencia:** MIT y Apache-2.0 se combinan bien. Basta con conservar los avisos.

## Opción 2: tablero de migración

Un puente pequeño lee `rust-anything analyze --json` y crea una tarea en Plane por cada unidad.

| En rust-anything | En Plane |
|---|---|
| `id` de la unidad ([analyze.rs:200](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/analyze.rs#L200)) | Nombre y `external_id`, con `external_source = "rust-anything"` |
| `wave`, el orden de migración | Un módulo por oleada |
| `priority`, de 0 a 100 | Prioridad `high`, `medium` o `low`; los cortes los decides tú |
| `status`: `ready`, `caution`, `blocked`, `keep` | Etiqueta |
| `risks`, con archivo y línea | Descripción |
| `internal_deps` | Relaciones entre tareas |
| `last_gate` y `enabled` ([port_map.rs:53](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/port_map.rs#L53)) | Estado: pendiente, en curso o terminada |

**Por qué encaja:** se puede repetir sin duplicar tareas. Al crear una que ya existe, Plane responde 409 y da su identificador ([issue.py:535](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/api/views/issue.py#L535)); entonces el puente la actualiza con `PATCH`.

**A tener en cuenta:**
- Límite de 60 llamadas por minuto: el puente debe ir despacio.
- `external_id` admite 255 caracteres ([db/models/issue.py:163](https://github.com/makeplane/plane/blob/940e27cb8a31c153d9a96cc17934235c0149c9c8/apps/api/plane/db/models/issue.py#L163)).
- Las tareas mostrarán nombres de archivos de tu código, así que Plane debe quedarse en tu PC.
- La telemetría de Plane debe estar desactivada.
- Necesita Docker abierto y Rust 1.97 o superior.

**Licencia:** el puente habla con Plane solo por su API y no copia su código, así que puede tener la licencia que elijas.

## Opción 3: visor de código y diferencias

Une [`textmate`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/textmate/src/lib.rs) para los colores con [`diff`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/diff/src/lib.rs) para los cambios. Es viable, pero VS Code ya lo hace bien. Tiene sentido como ejercicio o como parte de la opción 1.

## Opción 4: por qué no

- Cada uno usa **su propia versión modificada** de la misma librería gráfica: `rf-gpui` en [rustyfiles](https://github.com/gelenmedya/rustyfiles/blob/2b7940947639e814be8354182bf47145d4df56d2/Cargo.toml) y `gpui-fast` en [rscode](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/Cargo.toml). No encajan sin rehacer una de las dos.
- La interfaz de rustyfiles es justo la parte descartada.
- Solo la aplicación de rscode ronda las 404.000 líneas.

## Orden propuesto

1. **Hecho.** Prueba de viabilidad: las cuatro librerías compilan solas y pasan sus pruebas.
2. **Hecho.** Primera versión: `comparar`, `organizar` en simulación y `listar`.
3. **Ampliar:** aplicar las reglas de verdad, extraer, convertir y renombrar.
4. **Migrar un script tuyo** con rust-anything y sumarlo a la herramienta.
5. **Plane y el puente**, si ya hay suficiente trabajo como para necesitar un tablero.
