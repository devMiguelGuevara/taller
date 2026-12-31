# Informe de seguridad

**Resultado: no encontré código malicioso en lo que quedó en `repos/`.** Es una revisión estática con lectura manual de las partes sensibles, no una auditoría completa.

Fecha: 28-12-2026.

## Qué se hizo

| Comprobación | Resultado |
|---|---|
| El commit de cada repo coincide con su etiqueta en GitHub | 4 de 4 |
| Windows Defender sobre `repos/` | Sin amenazas ([defender.txt](resultados/defender.txt)) |
| Escáner propio: 12.330 archivos leídos como texto | 0 casos maliciosos tras revisar a mano las pistas altas y medias |
| Dependencias en la base pública OSV | 2.822 paquetes, 0 marcados como malware |
| Código que se ejecuta al compilar (`build.rs`) | Revisados los 9 distintos que hay; del de macOS, solo qué acciones realiza. Ninguno se conecta a internet |
| Instrucciones para asistentes de IA | Una retirada, en Plane. En el resto no vi instrucciones ocultas |

No se compiló, instaló ni ejecutó nada de `repos/`. Lo único compilado después es [`archivador`](../archivador/), que usa copias de cuatro librerías; su revisión está [más abajo](#dependencias-de-archivador).

## Qué se dejó fuera

| Repo | Excluido | Motivo |
|---|---|---|
| rustyfiles | 7.676 archivos: todo menos cuatro librerías y sus textos legales | Microsoft Defender marcó su descarga compilada como troyano. Su autor dice que es un falso positivo ([aviso 1200](https://github.com/gelenmedya/rustyfiles/issues/1200)) y no lo pude confirmar. Además controla partes muy profundas de Windows |
| rustyfiles | Archivos RAR de prueba | Binarios innecesarios |
| rust-anything | Un `.so` y un `.gz` de demostración | Binarios que no se pueden leer |
| rust-anything | `.githooks` y dos `.mcp.json` | Lanzan programas de forma automática |
| rscode | Dos `.wasm` | Binarios ya compilados |
| Plane | `.husky` | Hook que lanza programas al guardar cambios |
| Plane | `.claude/`, cinco skills | Una, `react-doctor`, manda a un asistente de IA descargar instrucciones de una web y seguirlas. Quien controle esa web controlaría al asistente. No es malware |

Listas completas: [rustyfiles](resultados/excluidos-rustyfiles.txt), [rust-anything](resultados/excluidos-rust-anything.txt), [rscode](resultados/excluidos-rscode.txt), [Plane](resultados/excluidos-plane.txt).

## Pistas que revisé y descarté

| Pista | Qué era |
|---|---|
| Clave de AWS en Plane | `AKIAIOSFODNN7EXAMPLE`, la clave de ejemplo oficial de Amazon |
| `curl … \| sh` | En Plane, documentación de Docker. En rust-anything, el texto que sugiere instalar Rust; no lo ejecuta |
| «do not tell the user» en rust-anything | La frase completa pide no decir que la app funciona **hasta que pase la verificación** |
| Unicode invisible | Espacios de ancho cero en una traducción al portugués, en un script que evita mencionar a gente en GitHub y en una demo |
| `pickle.loads` y `exec` en rust-anything | Dentro de sus propias pruebas |
| Bloque largo en rscode | Las letras en miniatura del minimapa |
| «Winlogon» y «LaunchAgents» en rscode | Un comentario y un script de pruebas para Mac |

## Vulnerabilidades conocidas en dependencias

No son código malicioso: son fallos en paquetes de terceros. Importan si se llega a ejecutar.

| Conjunto | Paquetes | Avisos |
|---|---|---|
| rust-anything | 166 | 0 |
| Plane, API | 121 | 1 |
| Plane, web | 1.358 | 26, uno crítico en `vite` (servidor de desarrollo) |
| rscode | 849 | 8, la mayoría por falta de mantenimiento |
| rustyfiles, 4 librerías | 328 | 12, nueve de ellos en `heapless` |

Detalle: [resumen-dependencias.txt](resultados/resumen-dependencias.txt).

## Dependencias de `archivador`

Se revisaron **antes** de compilar nada, el 28-12-2026.

| Comprobación | Resultado |
|---|---|
| Paquetes externos | 285, todos de crates.io y ninguno desde Git |
| Versión y suma de verificación | 285 de 285 iguales a las del proyecto original |
| Contenido de cada archivo descargado | 11.612 archivos, 0 alterados ([detalle](resultados/archivador-dependencias.txt)) |
| Windows Defender | Sin amenazas, ni en las dependencias ni en el programa final |
| OSV | 0 marcados como malware y 0 vulnerabilidades. Tres avisos de «sin mantenimiento»: `chrono`, `paste` y `ttf-parser` |
| Escáner propio | 83 pistas altas y 58 medias ([resumen](resultados/archivador-escaneo.txt)), descartadas |
| Programas que se ejecutan al compilar | 36 `build.rs`: consultan la versión del compilador, escriben en su carpeta de salida o compilan código C incluido. Ninguno usa la red |
| Macros de compilación | 22: ninguna lanza procesos ni usa la red |

Casi todas las pistas son declaraciones de funciones de Windows en los paquetes `windows` y `windows-sys`, que enumeran toda la API del sistema. El resto son guiones de integración continua de otros proyectos, datos de prueba y tres archivos ya compilados de `wit-bindgen`, que solo sirven para WebAssembly y aquí no se usan.

**El programa final** no importa funciones de red, del registro ni de creación de procesos, según su tabla de funciones de Windows. Tampoco `DeleteFile`, `MoveFile` ni `CreateDirectory`. Sí aparecen `SetFileInformationByHandle` y `SetFileTime`, que podrían modificar archivos y que atribuyo a la librería estándar de Rust: el código propio no las usa. En las pruebas, ninguna orden cambió ni creó un solo archivo.

Los `build.rs` y las macros los revisé buscando acciones peligrosas y leyendo esas líneas, no enteros.

## Dependencias de `taller` y de su motor

Se revisaron **antes** de compilar nada, el 30-12-2026, con el mismo método.

| Comprobación | rust-anything | `taller` |
|---|---|---|
| Paquetes externos | 166, todos de crates.io | 608, todos de crates.io. En Windows entran 304 en el programa y otros 11 solo al compilar |
| Archivos descargados | 6.064, 0 alterados | 29.067, 0 alterados |
| Windows Defender | Sin amenazas | Sin amenazas |
| OSV, los dos juntos | 0 marcados como malware y 0 vulnerabilidades | Siete avisos de «sin mantenimiento» ([detalle](resultados/taller-dependencias.txt)) |
| Escáner propio | 21 pistas altas y 31 medias | 158 altas y 181 medias ([resumen](resultados/taller-escaneo.txt)) |

Las pistas se descartaron igual que con `archivador`: casi todas son declaraciones de la API de Windows. `skia-bindings` puede descargar archivos al compilar, pero no se compila en Windows: la ventana dibuja por software con `tiny-skia`, que es otro paquete.

**Lo que `taller` ejecuta:** solo `rust-anything analyze` y seis órdenes de lectura de REA. rust-anything pregunta además su versión a Node y, si lo que se analiza es Go, a Go; no ejecuta el programa analizado.

## Qué no cubre

- No se leyó cada línea: son unos 1,87 millones, contando pruebas y demos.
- De las dependencias de los repos no se revisó el código, solo si tienen avisos publicados. La excepción son las de `archivador`.
- Las dependencias que vienen de repositorios Git no están en OSV.
- Los proyectos de demostración de rust-anything tienen sus propias dependencias, que no se consultaron.
- Un ataque bien disimulado podría escapar a este método.

## Repetirlo

```powershell
python -I scripts\escanear.py repos seguridad\resultados
```

```powershell
python -I scripts\dependencias.py repos seguridad\resultados
```
