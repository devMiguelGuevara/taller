# Compila archivador y deja el programa en archivador\bin\archivador.exe
#   .\scripts\construir.ps1             compila
#   .\scripts\construir.ps1 -Pruebas    pasa antes todas las pruebas (herramienta y librerias)
# No instala nada. Todo lo intermedio va a %TEMP%\archivador, que se puede borrar cuando quieras.
# La primera vez descarga las dependencias de crates.io; Cargo.lock fija la version y la suma de cada una.
param([switch]$Pruebas)
$ErrorActionPreference = 'Stop'
$proyecto = Join-Path (Split-Path $PSScriptRoot) 'archivador'
$temporal = Join-Path ([IO.Path]::GetTempPath()) 'archivador'
if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) { throw 'Falta Rust (cargo). Hace falta la version 1.95 o posterior.' }

$antes = $env:CARGO_HOME, $env:CARGO_TARGET_DIR, $env:TEMP, $env:TMP
$hilos = [Math]::Max(1, [Environment]::ProcessorCount - 2)
try {
    $env:CARGO_HOME = Join-Path $temporal 'cargo'
    $env:CARGO_TARGET_DIR = Join-Path $temporal 't'   # ruta corta: la del proyecto es demasiado larga para el enlazador
    $env:TEMP = $env:TMP = (New-Item -ItemType Directory -Force (Join-Path $temporal 'tmp')).FullName   # lo que dejen las pruebas
    Push-Location $proyecto
    if ($Pruebas) {
        cargo test --workspace --locked -j $hilos
        if ($LASTEXITCODE) { throw 'Alguna prueba ha fallado; no se crea el programa.' }
    }
    cargo build --release --locked -j $hilos -p archivador
    if ($LASTEXITCODE) { throw 'No se pudo compilar.' }
} finally {
    Pop-Location
    $env:CARGO_HOME, $env:CARGO_TARGET_DIR, $env:TEMP, $env:TMP = $antes
}
$bin = New-Item -ItemType Directory -Force (Join-Path $proyecto 'bin')
Copy-Item (Join-Path $temporal 't\release\archivador.exe') $bin.FullName -Force
$exe = Join-Path $bin.FullName 'archivador.exe'
"Listo: $exe"
"SHA-256: $((Get-FileHash $exe).Hash)"
