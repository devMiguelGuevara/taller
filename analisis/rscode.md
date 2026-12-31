# rscode

**Qué es:** una reescritura de Visual Studio Code en Rust que ejecuta las extensiones originales.

**Veredicto: úsalo como referencia y como fuente de unas pocas librerías.** No lo recomiendo como editor diario todavía.

| Dato | Valor |
|---|---|
| Versión | `v1.151.0.6` (`408c9e2`) |
| Licencia | Apache-2.0, y conserva el aviso MIT de Microsoft |
| Tamaño | Unas 404.000 líneas solo en la aplicación, más 11 crates |
| Edad | Creado el 25-11-2026. Un mes de vida y 576 incidencias abiertas |

## Por qué no como editor ahora

- Compilarlo exige descargar y compilar VS Code entero, además de Bun y Zig.
- El propio autor indica que las pruebas automáticas de Windows están en pausa y se lanzan a mano ([README.md](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/README.md)).
- Ya tienes VS Code instalado.

## Qué piezas aprovechar

**Corrección al plan:** ahí dije que sus módulos dependen del código de VS Code. Es cierto para la aplicación, pero no para todos los crates. Estos prohíben `unsafe` y no conocen la interfaz gráfica:

| Crate | Qué hace | ¿Necesita VS Code? |
|---|---|---|
| [`config`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/config/src/lib.rs) | Ajustes por capas y JSON con comentarios | No |
| [`storage`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/storage/src/lib.rs) | Guardar datos clave-valor en SQLite | No |
| [`textmate`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/textmate/src/lib.rs) | Colorear código con gramáticas TextMate | No |
| [`pixeldiff`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/pixeldiff/src/lib.rs) | Comparar dos capturas de pantalla | No |
| [`diff`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/diff/src/lib.rs) | Diferencias por línea y carácter | Solo en sus pruebas y en `build.rs`, que habría que quitar |
| [`files`](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/crates/files/src/lib.rs) | Archivos, codificaciones, patrones y vigilancia | Igual que `diff` |

**Como material de aprendizaje es excelente:**

- [ARCHITECTURE.md](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/ARCHITECTURE.md): cómo separar lógica e interfaz para que las pruebas no necesiten ventana.
- [memory-safety.md](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/docs/memory-safety.md): reglas claras sobre cuándo permitir `unsafe` y cómo revisarlo.
- [Cargo.toml](https://github.com/rokartur/rscode/blob/408c9e284dbfa3ce12127391db5fb3cbb55e3b5d/native/Cargo.toml): reglas automáticas que detectan descuidos típicos.

## Riesgos

- No tiene avisos de seguridad publicados. Con un mes de vida, eso indica que se ha revisado poco, no que sea seguro.
- Dependencias: 849 paquetes y 8 avisos, la mayoría por paquetes sin mantenimiento. Cinco dependencias vienen de repositorios Git y no de crates.io.
