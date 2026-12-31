# Taller

Orquestador para rehacer programas: analiza uno que ya existe, reúne referencias y deja listo el encargo para construir el nuevo en Rust u otro lenguaje. Tiene ventana para Windows y órdenes de consola, todo en español.

**Nunca ejecuta ni modifica el programa que analiza**, y sin permiso no lo mira por dentro.

```
1 Ficha → 2 Reconocer → 3 Analizar → 4 Referencias → 5 Especificación → 6 Lenguaje → 7 Construir → 8 Comprobar
```

| Tienes | Qué obtienes |
|---|---|
| Código fuente | Plan de migración: qué piezas pasar a Rust, en qué orden y qué tiene cada una de delicado |
| Electron | Módulos y funciones, más el plan de migración de su código |
| .NET | Clases, métodos y textos |
| Android (APK) | Clases y métodos |
| Java (JAR) | Lista de archivos |
| `.exe` nativo | Estructura, funciones de Windows que usa y recursos |

Taller no construye el programa nuevo: prepara una carpeta con la especificación y las instrucciones para hacerlo con Claude Code y la Fábrica IA, mi flujo de trabajo. La estación 8, comprobar contra el original, todavía no existe.

El repo incluye también **Archivador**, una herramienta de consola que compara carpetas, simula reglas de organización y lista archivos comprimidos, sin modificar nada.

## Empezar

No hay programas ya compilados: se crean en tu PC. Hace falta Windows, PowerShell 7, git y Rust.

- **Compilar y usar:** [PASOS.md](PASOS.md).
- **Abrir:** `Taller.bat` y `Archivador.bat`, después de compilar.
- **Para programas compilados** (Electron, .NET, Android y los recursos de un `.exe`) se necesita además Node.js y [REA](https://github.com/morluto/rea), probado con la versión 6.5.0. Para Android, también su JADX. Con código fuente no hacen falta.

## Carpetas

| Carpeta | Contenido |
|---|---|
| `taller/` | El orquestador: `nucleo/`, `consola/` y `ventana/` |
| `archivador/` | La herramienta de archivos. `app/` es código propio; `crates/`, librerías de rustyfiles con [estos cambios](archivador/CAMBIOS.md) |
| `scripts/` | Descargar el código ajeno, revisarlo y compilar |
| `analisis/` | Qué se estudió antes de construir: [rust-anything](analisis/rust-anything.md), [REA](analisis/rea.md), [Craft Anything](analisis/craft-anything.md), [Plane](analisis/plane.md), [rscode](analisis/rscode.md), [rustyfiles](analisis/rustyfiles.md), [open-ui](analisis/open-ui.md), [Blood](analisis/blood.md) y [otros lenguajes](analisis/lenguajes.md) |
| `seguridad/` | [Informe](seguridad/informe.md) de la revisión de las dependencias, con lo que no cubre |
| `notas/` | [Decisiones](notas/decisiones.md) y sus motivos |

[combinacion.md](combinacion.md) compara las formas de unir esas piezas. Los análisis y las notas son apuntes de trabajo, escritos para mí.

## Límites conocidos

- Solo se ha probado en Windows 11.
- Android solo se ha probado con un APK mínimo hecho para la prueba, no con uno real.
- Para decompilar un `.exe` nativo haría falta Ghidra, que Taller todavía no usa.
- En programas Electron de miles de archivos, REA puede pasarse de su límite; el plan de migración sale igualmente.

## Licencia

**El código propio no tiene licencia de uso:** puedes leerlo, pero no copiarlo ni usarlo en otros proyectos sin permiso.

Las piezas ajenas conservan la suya:

- `archivador/crates/`: [rustyfiles](https://github.com/gelenmedya/rustyfiles), de Özer Güzel, con [licencia MIT](archivador/crates/LICENSE).
- Motor de migración: [rust-anything](https://github.com/erkamyaman/rust-anything), con licencia MIT. Se descarga aparte.
- Ventana: hecha con [Slint](https://slint.dev).

Lista completa: [Taller](taller/LICENCIAS.md) y [Archivador](archivador/LICENCIAS.md).
