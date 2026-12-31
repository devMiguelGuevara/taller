# Descarga SOLO codigo fuente, a una etiqueta fija, sin historial y sin hooks.
# No compila, no instala y no ejecuta nada de los repos.
# Lo excluido no se escribe en disco (sparse-checkout) ni se pide al servidor (blob:none).
# Uso:  pwsh -File scripts\clonar.ps1 [-Destino carpeta] [-Solo nombre]   (por defecto, los cuatro en _cuarentena\)
param([string]$Destino, [string]$Solo)
$ErrorActionPreference = 'Stop'
$raiz = Split-Path $PSScriptRoot -Parent
if (-not $Destino) { $Destino = Join-Path $raiz '_cuarentena' }
$Destino = (New-Item -ItemType Directory -Force $Destino).FullName

# Binarios y empaquetados que no se descargan de ningun repo
$binarios = '!*.exe','!*.dll','!*.so','!*.dylib','!*.node','!*.wasm','!*.pyd','!*.o','!*.a','!*.lib','!*.jar','!*.class',
            '!*.msi','!*.msix','!*.dmg','!*.apk','!*.vsix','!*.zip','!*.gz','!*.tgz','!*.7z','!*.rar','!*.xz','!*.zst','!*.bin'

$repos = @(
  @{ n='rust-anything'; u='https://github.com/erkamyaman/rust-anything.git'; t='v6.4.1'
     p=@('/*','!/.githooks/','!.mcp.json') + $binarios }
  @{ n='plane'; u='https://github.com/makeplane/plane.git'; t='v1.5.3'
     p=@('/*','!/.husky/','!/.claude/') + $binarios }
  @{ n='rscode'; u='https://github.com/rokartur/rscode.git'; t='v1.151.0.6'
     p=@('/*') + $binarios }
  @{ n='rustyfiles'; u='https://github.com/gelenmedya/rustyfiles.git'; t='v1.3.4'
     p=@('/crates/rf-core/','/crates/rf-archive/','/crates/rf-convert/','/crates/rf-jxl/','!/crates/rf-archive/tests/data/','/Cargo.toml','/Cargo.lock',
         '/deny.toml','/LICENSE','/README.md','/SECURITY.md','/PRIVACY.md','/THIRD-PARTY-NOTICES.md','/AGENTS.md','/CONTRIBUTING.md') + $binarios }
)

if ($Solo) { $repos = @($repos | Where-Object { $_.n -eq $Solo }); if (-not $repos) { throw "No conozco el repo $Solo" } }
$repos | ForEach-Object -ThrottleLimit 4 -Parallel {
  $r = $_; $d = Join-Path $using:destino $r.n
  if (Test-Path $d) { "$($r.n): ya existe, no se toca"; return }
  $env:GIT_LFS_SKIP_SMUDGE = '1'; $env:GIT_TERMINAL_PROMPT = '0'
  $c = '-c','core.hooksPath=NUL','-c','core.longpaths=true','-c','core.symlinks=false','-c','advice.detachedHead=false'
  $s = git @c clone --quiet --no-checkout --depth 1 --filter=blob:none --branch $r.t $r.u $d 2>&1
  if ($LASTEXITCODE) { "$($r.n): ERROR al clonar: $s"; return }
  git -C $d config core.hooksPath NUL
  git -C $d config core.longpaths true
  git -C $d config core.symlinks false
  $s = git -C $d sparse-checkout set --no-cone $r.p 2>&1
  if ($LASTEXITCODE) { "$($r.n): ERROR en exclusiones: $s"; return }
  $s = git -C $d checkout --quiet 2>&1
  if ($LASTEXITCODE) { "$($r.n): ERROR en checkout: $s"; return }
  "{0}: {1} {2}" -f $r.n, $r.t, (git -C $d rev-parse HEAD)
}
