# REA (`morluto/rea`)

**Qué es:** «Reverse Engineer Anything», un programa de línea de comandos que mira por dentro programas ya compilados y devuelve lo que encuentra con sus pruebas. No decompila por sí mismo: usa Ghidra, IDA, Hopper o JADX si los tienes.

**Veredicto: te sirve** como motor cuando solo tienes el programa y no su código.

| Dato | Valor (30-12-2026) |
|---|---|
| Licencia | MIT |
| Versión publicada | 7.2.0 |
| Versión en tu PC | **6.5.0**, instalada con npm. No la he actualizado |
| Avisos de seguridad publicados | 0 |
| Dónde se instala de forma segura | Solo el paquete `rea-agents` de npm o su repositorio. Hay copias falsas en GitHub |

## Qué lee en tu PC, comprobado con programas propios

| Tipo | Resultado |
|---|---|
| .NET | Clases, métodos, campos, textos y quién llama a quién |
| JavaScript y Electron | Archivos, funciones y relaciones |
| Java (JAR) | Solo la lista de archivos |
| `.exe` nativo | Solo el formato. **Decompilarlo exige Ghidra**, que no está instalado |

Cada orden tarda unos 6 segundos, casi todo en arrancar. En la prueba no dejó archivos en tu PC.

## Precauciones

- **No siempre compensa con IA.** Un [estudio de 482 ejecuciones](https://github.com/pablodiazjorge/rea-lab) no vio mejora clara y costó cerca del doble. Por eso `taller` lo usa sin IA y solo pasa un resumen.
- Tiene órdenes que abren, depuran o controlan programas. `taller` solo permite una lista cerrada de lectura.
- El análisis es local, pero lo que lee un asistente de IA sí llega a su proveedor.
- Decompilar depende de la ley, de la licencia del programa y de sus condiciones de uso.
