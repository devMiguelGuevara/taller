# Blood (`anomalyco/blood`)

**Qué es:** un lenguaje nuevo de los creadores de OpenCode. Compila a código nativo y a WebAssembly, y comprueba la memoria al compilar, sin recolector y sin las anotaciones de duración de Rust.

**Veredicto: solo para experimentar.** No lo usaría en un proyecto tuyo todavía. No se ha instalado.

| Dato | Valor (30-12-2026) |
|---|---|
| Licencia | MIT |
| Repositorio creado | 12-12-2026 |
| Estado | Prealfa. Avisa de que no mantendrá compatibilidad antes de la 1.0 |
| Windows | Experimental |
| Avisos de seguridad | 10. Dos son de uso de memoria ya liberada en código «seguro», justo lo que promete evitar |

## Qué tiene de interesante

- Más sencillo que Rust al leerlo: no pide duraciones.
- Pruebas que se repiten solas al cambiar el código, y piezas de interfaz, bases de datos y red incluidas.

## Cuándo volver a mirarlo

Cuando publique una 1.0, o al menos cuando Windows deje de ser experimental. Hasta entonces, una prueba pequeña y aislada, con tu permiso para instalarlo.
