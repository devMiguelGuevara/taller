# Compila taller y deja los programas en taller\bin
#   .\scripts\construir-taller.ps1             compila la consola y la ventana
#   .\scripts\construir-taller.ps1 -Pruebas    pasa antes todas las pruebas
#   .\scripts\construir-taller.ps1 -Motor      vuelve a compilar tambien rust-anything
# Usa Rust 1.101, que se instala junto al tuyo sin cambiarlo:
#   rustup toolchain install 1.101.0 --profile minimal
# No instala nada. Todo lo intermedio va a %TEMP%\taller, que se puede borrar cuando quieras.
# La primera vez descarga las dependencias de crates.io; Cargo.lock fija la version y la suma de cada una.
param([switch]$Pruebas, [switch]$Motor)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot
$proyecto = Join-Path $raiz 'taller'
$temporal = Join-Path ([IO.Path]::GetTempPath()) 'taller'
$rust = '1.101.0'
if (-not (Get-Command rustup -ErrorAction SilentlyContinue)) { throw 'Falta Rust. Se instala desde https://rustup.rs' }
if (-not (rustup toolchain list | Select-String -SimpleMatch $rust)) { throw "Falta Rust $rust. Se anade junto al tuyo con: rustup toolchain install $rust --profile minimal" }

$antes = $env:CARGO_HOME, $env:CARGO_TARGET_DIR, $env:TEMP, $env:TMP
$hilos = [Math]::Max(1, [Environment]::ProcessorCount - 2)
Push-Location $proyecto
try {
    $env:CARGO_HOME = Join-Path $temporal 'cargo'
    $env:CARGO_TARGET_DIR = Join-Path $temporal 'v'   # ruta corta: la del proyecto es demasiado larga para el enlazador
    $env:TEMP = $env:TMP = (New-Item -ItemType Directory -Force (Join-Path $temporal 'tmp')).FullName   # lo que dejen las pruebas
    if ($Motor) {
        $origen = Join-Path $raiz 'repos\rust-anything'
        if (-not (Test-Path $origen)) { throw 'Falta repos\rust-anything. Descargalo con: pwsh -File scripts\clonar.ps1 -Destino repos -Solo rust-anything' }
        cargo "+$rust" build --release --locked -j $hilos --manifest-path (Join-Path $origen 'Cargo.toml') --bin rust-anything
        if ($LASTEXITCODE) { throw 'No se pudo compilar rust-anything.' }
        $destino = New-Item -ItemType Directory -Force (Join-Path $proyecto 'motor')
        Copy-Item (Join-Path $env:CARGO_TARGET_DIR 'release\rust-anything.exe') $destino.FullName -Force
        Copy-Item (Join-Path $origen 'LICENSE-MIT') (Join-Path $destino.FullName 'LICENSE-MIT.txt') -Force
    }
    if ($Pruebas) {
        cargo "+$rust" test --workspace --locked -j $hilos
        if ($LASTEXITCODE) { throw 'Alguna prueba ha fallado; no se crean los programas.' }
    }
    cargo "+$rust" build --release --workspace --locked -j $hilos
    if ($LASTEXITCODE) { throw 'No se pudo compilar.' }
} finally {
    Pop-Location
    $env:CARGO_HOME, $env:CARGO_TARGET_DIR, $env:TEMP, $env:TMP = $antes
}
$bin = New-Item -ItemType Directory -Force (Join-Path $proyecto 'bin')
foreach ($n in 'taller.exe', 'taller-ventana.exe') {
    Copy-Item (Join-Path $temporal "v\release\$n") $bin.FullName -Force
    "Listo: $(Join-Path $bin.FullName $n)"
    "SHA-256: $((Get-FileHash (Join-Path $bin.FullName $n)).Hash)"
}
