# Qué cambié en las librerías copiadas

`crates/` contiene copias de cuatro librerías de [rustyfiles](https://github.com/gelenmedya/rustyfiles) v1.3.4, commit `2b7940947639e814be8354182bf47145d4df56d2`. El original sin tocar está en [repos/rustyfiles](https://github.com/gelenmedya/rustyfiles/tree/2b7940947639e814be8354182bf47145d4df56d2/).

| Dónde | Cambio | Motivo |
|---|---|---|
| `rf-archive/src/winrar.rs` | Eliminado, con sus dos líneas de `lib.rs` | Lanzaba el WinRAR instalado y le pasaba la contraseña a la vista de otros programas |
| `rf-archive/examples/` | Eliminado | Programas de prueba que no hacen falta |
| `rf-archive/src/iso.rs` | Al listar una ISO con nombres ilegibles, usa su otra tabla de nombres (Joliet) | Las tildes salían como `��` en las ISO creadas con el `tar` de Windows |
| `rf-archive/src/lib.rs` | Cinco pruebas de RAR marcadas con `#[ignore]` | Necesitan archivos RAR que no descargué |
| `rf-convert/src/{audio,video,mp3,mp3_tables}.rs` | Eliminados, con sus líneas de `lib.rs` y sus dependencias en `Cargo.toml` | Traían una dependencia desde Git y nueve avisos de seguridad |
| `Cargo.toml` del proyecto | Nuevo | El original incluye la interfaz gráfica y el actualizador |
| `Cargo.lock` | El original, sin los paquetes que ya no se usan | Conserva las mismas versiones y sumas de verificación |

`rf-core` y `rf-jxl` están sin cambios. Puedes comprobar esta lista con la propia herramienta:

```powershell
.\archivador\bin\archivador.exe comparar repos\rustyfiles\crates archivador\crates --contenido
```

El arreglo de las ISO solo se aplica a `listar`. Si algún día se añade la extracción, habrá que llevarlo también ahí.

## Dos comportamientos que la herramienta evita

- **Regla sin acción:** `rf-core` la interpreta como «enviar a la papelera». `archivador` lee las reglas por su cuenta y rechaza las que no tengan acción o condiciones, o tengan campos mal escritos.
- **Archivo de reglas dañado:** `RulesFile::load` lo renombra. `archivador` no usa esa función, porque no debe modificar nada.
