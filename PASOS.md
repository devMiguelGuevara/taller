# Pasos

## Usar `taller`

Antes hay que [compilarlo](#compilar-taller). Después, abre [Taller.bat](Taller.bat) con doble clic. Cada proyecto pasa por ocho estaciones y la ventana resalta la que toca:

1. **Ficha:** pulsa «Nuevo proyecto». Escribe el nombre, qué quieres conseguir, qué permiso tienes y la ruta del programa o carpeta.
2. **Reconocer:** averigua si es código, Electron, .NET, Android, Java o un `.exe` nativo.
3. **Analizar:** crea el informe. Se lee con «Ver informe» y, si hay código, en la pestaña «Plan de migración».
4. **Referencias:** apunta repos o webs parecidos. Según su licencia, `taller` dice si se puede copiar o solo sirve para tomar ideas.
5. **Especificación:** pulsa «Escribir», rellena las cuatro partes y guarda. Después, «Aprobar».
6. **Lenguaje:** compara Rust, Zig, Nim y Blood, y elige uno.
7. **Construir:** «Preparar» deja una carpeta `construccion` con su `ENCARGO.md`. Abre Claude Code en esa carpeta y sigue el encargo.
8. **Comprobar:** todavía no existe.

**Con órdenes:**

```powershell
.\Taller.bat estado
```

```powershell
.\Taller.bat nuevo "Mi proyecto" --objetivo "Qué quiero conseguir" --permiso mio --origen "C:\ruta\programa"
```

```powershell
.\Taller.bat analizar "Mi proyecto"
```

### Qué debes saber

- **Nunca ejecuta el programa que analiza** ni lo modifica.
- **Sin permiso** no lo mira por dentro: solo sirve para apuntar referencias y escribir la especificación.
- **`.exe` nativos:** da la estructura, las funciones de Windows que usa y los recursos. Decompilarlos exige instalar Ghidra.
- **Java (JAR):** solo la lista de archivos.
- **Programas Electron muy grandes:** la lectura con REA puede tardar varios minutos y tiene un tope. Con uno de 3.820 archivos lo superó a los 7 minutos y el informe quedó solo con el plan de migración, que sí salió completo. La barra de abajo muestra el avance y se puede cancelar.
- **Código ajeno:** el encargo cierra los obreros gratuitos de la Fábrica, para que no reciban ese código. Sigue el orden de `ENCARGO.md`.
- **Sin probar:** un APK real. Solo se ha probado uno mínimo hecho aquí.

## Usar `archivador`

Antes hay que [compilarlo](#compilar-archivador). Lo más fácil es abrir [Archivador.bat](Archivador.bat) con doble clic y elegir en el menú.

También puedes usar los comandos. Ejecuta los comandos desde la carpeta de este proyecto. Ninguno modifica tus archivos.

**Comparar dos carpetas.** Un ejemplo con dos carpetas de aquí:

```powershell
.\archivador\bin\archivador.exe comparar analisis seguridad --contenido
```

Sin `--contenido` compara nombres, tamaños y fechas, con 2 segundos de margen. Con `--contenido` lee también los archivos.

**Ver qué hay en un archivo comprimido:**

```powershell
.\archivador\bin\archivador.exe listar "C:\ruta\archivo.zip"
```

**Simular unas reglas:**

1. Copia [archivador/ejemplos/reglas.json](archivador/ejemplos/reglas.json) con otro nombre, por ejemplo `mis-reglas.json`.
2. Cambia `TU_USUARIO` y las carpetas por las tuyas. En JSON las barras van dobles: `C:\\Users\\Ana\\Downloads`.
3. Ejecuta:

```powershell
.\archivador\bin\archivador.exe organizar --reglas mis-reglas.json
```

### Cómo se escribe una regla

La primera regla que encaja con un archivo decide qué le pasa. Toda regla necesita `name`, `folder`, al menos una condición y una acción.

| Condición (`type`) | Campos |
|---|---|
| `extension` | `list`: `["jpg", "png"]` |
| `kind` | `kinds`: `image`, `video`, `audio`, `document`, `archive`, `program`, `other` |
| `name` | `op`: `contains`, `starts_with`, `ends_with` o `wildcard`; `text` |
| `size` | `cmp`: `greater` o `less`; `bytes` |
| `age` | `field`: `modified` o `created`; `cmp`: `greater` o `less`; `days` |

| Acción (`type`) | Campos |
|---|---|
| `move_to` | `folder` |
| `move_to_template` | `template`, con `{year}`, `{month}`, `{day}`, `{kind}`, `{name}`, `{ext}` |
| `rename` | `template`, solo el nombre del archivo |
| `recycle` | Ninguno |

Opcionales: `join` (`all` o `any`), `subfolders` y `enabled`.

### Qué debes saber

- **Códigos de salida:** 0 correcto, 1 hay diferencias, 2 error o lectura incompleta.
- **Carpetas protegidas:** `organizar` rechaza Windows, Archivos de programa, AppData, la raíz de un disco y tu carpeta de usuario entera.
- **Enlaces:** `comparar` y `organizar` no entran en ellos. `listar` no muestra los que haya dentro de un TAR o una ISO.
- **OneDrive:** los archivos que están solo en la nube no se descargan para compararlos; se avisa de que quedaron sin leer. Este caso no lo he podido probar.
- **RAR:** la lectura solo se ha probado con archivos RAR generados por las pruebas de la librería, no con uno creado por WinRAR.
- **Contraseñas:** lista un ZIP con contraseña, pero no un archivo que también oculte los nombres.
- **Tildes raras al guardar la salida en un archivo:** ejecuta antes esta línea en la misma ventana:

```powershell
[Console]::OutputEncoding = [Text.UTF8Encoding]::new()
```

## Compilar `taller`

Necesita Windows, PowerShell 7, git, Rust 1.101 y conexión la primera vez. Ejecuta los comandos desde la carpeta del proyecto.

1. Instala Rust 1.101. Queda junto al que ya tengas, sin cambiarlo:

```powershell
rustup toolchain install 1.101.0 --profile minimal
```

2. Descarga el código de rust-anything, el motor que hace el plan de migración:

```powershell
pwsh -File scripts\clonar.ps1 -Destino repos -Solo rust-anything
```

3. Compila el motor, pasa las pruebas y crea los programas. Tarda unos 15 minutos:

```powershell
pwsh -File scripts\construir-taller.ps1 -Motor -Pruebas
```

Si después cambias el código, basta con el último comando sin `-Motor`. Todo lo intermedio va a `%TEMP%\taller`, que se puede borrar.

Para quitar Rust 1.101:

```powershell
rustup toolchain uninstall 1.101.0
```

### Resultado de las pruebas (30-12-2026)

| Qué | Resultado |
|---|---|
| Pruebas automáticas | 38 aprobadas, 0 fallos |
| Plan de migración frente a la salida directa del motor | Igual en 4 proyectos de 4 |
| Archivos analizados, antes y después | 51 huellas, idénticas |
| Abrir la ventana | 0,15 s; la primera vez, 0,48 s |
| En reposo | Entre 26 y 39 MB, y el procesador a 0 |

## Compilar `archivador`

Necesita Rust 1.95 o posterior y conexión la primera vez.

```powershell
pwsh -File scripts\construir.ps1
```

Con todas las pruebas, tarda bastante más:

```powershell
pwsh -File scripts\construir.ps1 -Pruebas
```

No instala nada. Todo lo intermedio va a `%TEMP%\archivador`, que se puede borrar.

### Resultado de las pruebas (28-12-2026)

| Qué | Aprobadas | Fallos | Omitidas |
|---|---|---|---|
| `archivador` | 20 | 0 | 0 |
| `rf-core` | 648 | 0 | 1 |
| `rf-archive` | 111 | 0 | 6 |
| `rf-convert` | 60 | 0 | 1 |
| `rf-jxl` | 21 | 0 | 1 |

Cinco de las omitidas necesitan archivos RAR que no descargué. Las otras cuatro las omite el propio autor, por pesadas o por necesitar datos suyos.

Además, comparé los resultados con los calculados aparte en Python: [archivador-verificacion.txt](seguridad/resultados/archivador-verificacion.txt), con [scripts/verificar.py](scripts/verificar.py).

## Hecho

1. Descarga de los cuatro repos: solo código, en versiones fijas y sin binarios.
2. Escaneo, retirada de lo sospechoso y análisis de cada repo.
3. Revisión de las 285 dependencias de `archivador` antes de compilar.
4. Compilación y pruebas de las cuatro librerías por separado.
5. `archivador`, con tres órdenes de solo lectura.
6. `taller`: revisión de sus dependencias y las de rust-anything, compilación, consola y ventana.

## Siguiente, si decides seguir

### Ampliar `taller`

1. **Comprobar contra el original** (plan 3): exige ejecutar el programa, así que necesita su propio plan.
2. **Ghidra**, para decompilar `.exe` nativos.
3. **Publicarlo:** instalador, firma digital y revisión legal.

Nada de esto se ha hecho.

### Ampliar `archivador`

Aplicar de verdad las reglas de `organizar`, extraer, renombrar y convertir. Siempre con simulación por defecto y con forma de deshacer. Una interfaz gráfica iría aparte; ideas en [analisis/open-ui.md](analisis/open-ui.md).

### Tablero de migración

1. Instalar Rust 1.97 o superior junto al actual y compilar rust-anything.
2. Levantar Plane con Docker, accesible solo desde tu PC, con claves nuevas y sin telemetría.
3. Crear tú la cuenta de administrador y una clave de API.
4. Escribir el puente y probarlo con un proyecto pequeño.

## Repetir la descarga de los repos

Crea una copia nueva en `_cuarentena/` sin tocar `repos/`:

```powershell
pwsh -File scripts\clonar.ps1
```

## Precauciones

- No abras las carpetas de `repos/` como proyecto en un editor con extensiones que compilen solas, como la de Rust: ejecutarían los `build.rs`.
- No descargues los instaladores de rustyfiles.
- Antes de cambiar de versión un repo o una dependencia, repite el escaneo.
