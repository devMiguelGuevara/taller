# rust-anything

**Qué es:** una herramienta de línea de comandos que ayuda a pasar un programa a Rust por partes. Graba lo que hace el original, repite las mismas entradas contra la versión en Rust y muestra las diferencias.

**Veredicto: te sirve.** Es la pieza central si quieres migrar código.

| Dato | Valor |
|---|---|
| Versión | `v6.4.1` (`a4fd281`) |
| Licencia | MIT: puedes usarla, modificarla e integrarla conservando el aviso |
| Tamaño | 231 archivos y unas 331.000 líneas de Rust en `src/` |
| Edad | Creado el 16-11-2026. Es muy joven y cambia casi a diario |
| Requisito | Rust 1.97 o superior (tienes 1.95) |
| Lenguajes de origen | TypeScript/JavaScript, Python, C, Go, Ruby, Java, Kotlin, PHP, C#, PowerShell y Swift |

## Cómo trabaja

1. `projects` y `analyze` leen el código y ordenan qué conviene portar. No usan IA ni cambian tus archivos.
2. `worth-it` mide una ejecución real y dice si merece la pena. Puede responder que no.
3. `bridge` crea el crate con los enlaces al lenguaje original.
4. `record`, `diff` y `fuzz` comparan el original con la versión nueva.
5. `gate` da el visto bueno solo si pasa comportamiento, compilación y pruebas.

## Qué piezas aprovechar

| Pieza | Para qué | Dónde |
|---|---|---|
| Informe en JSON | Plan de migración legible por otra herramienta, con esquema versionado `rust-anything/analyze@1` | [analyze.rs:31](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/analyze.rs#L31), [analyze.rs:133](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/analyze.rs#L133) |
| Mapa de avance | Qué está portado, su última prueba y si ya está activo | [port_map.rs:53](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/port_map.rs#L53) |
| Registro de cambios | Una línea JSON por cada cambio, en `rust/audit.jsonl` | [audit.rs:24](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/audit.rs#L24) |
| Servidor MCP | Lo mismo, usable desde un asistente de IA | [mcp.rs](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/src/mcp.rs) |
| Guías por lenguaje | Buen material para aprender a portar, aunque no uses la herramienta | [languages/](https://github.com/erkamyaman/rust-anything/tree/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/plugin/skills/rust-anything/languages) |

## Riesgos

- **`record`, `worth-it` y `profile` ejecutan el programa original.** Úsalos sobre una copia y nunca contra datos reales. El modo aislado (`--sandbox`) existe para macOS y Linux, no para Windows.
- Ha tenido 8 avisos de seguridad, 4 de gravedad alta, por proyectos preparados con mala intención. Todos están corregidos en 6.4.1. Conclusión: no lo apuntes a código de desconocidos.
- El autor declara que no envía código ni telemetría ([README.md:292](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/README.md?plain=1#L292)). En `src/` no vi envíos a un servicio suyo: solo un enlace a su versión Pro. Sí lanza las herramientas de tu proyecto, como `cargo` o `git`, y abre servidores locales para capturar tráfico.
- Existe una versión Pro de pago que sí envía datos. No está incluida aquí.
- El proyecto prohíbe `unsafe` en su propio código ([Cargo.toml:76](https://github.com/erkamyaman/rust-anything/blob/a4fd281ef4b6952a4d0eba665ef8a6a3c2edf72e/Cargo.toml#L76)).
- Dependencias: 166 paquetes, 0 avisos conocidos.
