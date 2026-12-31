# Lenguajes frente a Rust

Consultado el 29-12-2026; Blood se añadió el 30-12-2026, porque faltaba. «Cercanos» se entendió como parecidos a Rust en rendimiento y usables hoy.

**Conclusión:** para este proyecto conviene seguir en Rust. Zig es el que más se le acerca, pero protege menos la memoria.

| Lenguaje | Memoria | Tiempo | RAM | Estado |
|---|---|---|---|---|
| Rust | Segura, se comprueba al compilar | 4,73 s | 216 MB | Maduro, 1.101 |
| Zig | Manual, con ayudas | 4,59 s | 192 MB | 0.17.1, aún cambia |
| Nim | Automática | 5,24 s | 762 MB | Estable, 2.4.4 |
| Swift | Automática y segura | 7,72 s | 331 MB | Maduro, 6.4.4 |
| Mojo | Parecida a Rust | Sin dato | Sin dato | 1.3.0, en Windows solo con WSL |
| Odin | Manual | Sin dato | Sin dato | Sin versión 1.0 |
| C3 | Manual | Sin dato | Sin dato | 0.8, prevé la 1.0 en 2028 |
| [Blood](blood.md) | Se comprueba al compilar, con fallos conocidos | Sin dato | Sin dato | Prealfa, en Windows experimental |

Los tiempos y la RAM salen de una sola prueba independiente, [benchLANG](https://github.com/GlebOlsen/benchLANG), del 15-11-2026, con dos ejecuciones por lenguaje. Son orientativos.

## Detalles

- **Zig** no detecta al compilar el uso de memoria ya liberada ([LWN, 2024](https://lwn.net/Articles/960744)).
- **Bun** pasó de Zig a Rust en 2026, sobre todo por fallos de memoria ([InfoQ](https://www.infoq.com/news/2026/09/bun-AI-rewrite-zig-rust-4-months/)).
- **Hylo** busca la seguridad de Rust con menos complejidad. Parece aún experimental; no encontré una declaración oficial.
- **Vale** está [archivado](https://vale.dev/); lo sigue Valen.

## Por qué no cambiar `archivador`

Sus cuatro librerías son de Rust y habría que reescribirlas. Para aprender otro lenguaje: Zig si interesa entender la memoria a fondo, Nim para utilidades rápidas.

## Fuentes de las versiones

[Rust](https://github.com/rust-lang/rust/releases) · [Zig](https://ziglang.org/download/) · [Nim](https://nim-lang.org/blog.html) · [Swift](https://github.com/swiftlang/swift/releases) · [Mojo](https://docs.modular.com/mojo/requirements/) · [Odin](https://github.com/odin-lang/Odin/releases) · [C3](https://c3-lang.org/getting-started/roadmap/)
