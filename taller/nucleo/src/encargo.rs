//! Lo que recibe la Fábrica para construir: el encargo, la especificación aprobada y, si el
//! programa de partida es de otro, un guion que cierra los obreros gratuitos.

use std::path::Path;

use crate::proyecto::Proyecto;
use crate::referencias::Uso;
use crate::texto::celda;

/// Sustituye al `delegar.ps1` de la Fábrica: nunca envía nada fuera.
const CERRADO: &str = "\
# Cerrado por taller: este proyecto parte de un programa de otro autor y los obreros gratuitos
# pueden entrenar con lo que reciben. Para reabrirlo, copia otra vez el delegar.ps1 de la Fabrica.
param([Parameter(ValueFromRemainingArguments)]$Todo)
Write-Output 'ESCALAR A CLAUDE: obreros gratuitos cerrados en este proyecto.'
exit 2
";

const MARCA: &str = "# Cerrado por taller";

pub fn sin_obreros() -> String {
    format!(
        "\
# Cierra los obreros gratuitos de la Fabrica en este proyecto. Ejecutalo despues de /fabrica-init y
# antes de /fabrica:   pwsh -File sin-obreros.ps1
$ErrorActionPreference = 'Stop'
$fabrica = Join-Path $PSScriptRoot '.fabrica'
$perfil = Join-Path $fabrica 'perfil.json'
if (-not (Test-Path $perfil)) {{ throw 'Falta la Fabrica en esta carpeta. Usa antes /fabrica-init.' }}
$cerrado = @'
{CERRADO}'@
Set-Content (Join-Path $fabrica 'bin\\delegar.ps1') $cerrado -Encoding utf8
$j = Get-Content $perfil -Raw | ConvertFrom-Json
foreach ($r in @($j.revisores.PSObject.Properties)) {{ if ($r.Value -ne 'no') {{ $r.Value = 'claude' }} }}
$j | ConvertTo-Json -Depth 20 | Set-Content $perfil -Encoding utf8
'Listo: los obreros gratuitos estan cerrados en este proyecto.'
"
    )
}

/// La Fábrica está montada en la carpeta y todavía puede enviar trabajo a obreros gratuitos.
pub fn obreros_abiertos(construccion: &Path) -> bool {
    std::fs::read_to_string(construccion.join(".fabrica/bin/delegar.ps1")).is_ok_and(|s| !s.trim_start_matches('\u{feff}').starts_with(MARCA))
}

pub fn texto(p: &Proyecto, fecha: &str) -> String {
    let l = p.lenguaje.as_ref();
    let mut s = format!(
        "# Encargo: {}\n\nLo escribe `taller` ({fecha}); se vuelve a escribir cada vez que se prepara.\n\n- **Objetivo:** {}\n- **Lenguaje:** {}. {}\n- **Qué construir:** lo que dice [especificacion.md](especificacion.md), ya aprobada.\n- **Partida:** {}{}\n",
        p.nombre,
        celda(&p.objetivo),
        l.map_or("Rust", |l| l.nombre.as_str()),
        celda(l.map_or("", |l| l.motivo.as_str())),
        p.permiso.etiqueta().to_lowercase(),
        if p.prueba.is_empty() { String::new() } else { format!(" ({})", celda(&p.prueba)) },
    );
    s.push_str("\n## Reglas\n\n- Construye solo a partir de la especificación. No abras la carpeta `analisis/` ni el programa original.\n- Pruebas primero, una por cada punto de «Cómo se sabe que funciona».\n- Lleva desde el principio un `.bat` que lo arranque.\n- No pongas a ninguna IA como autora ni coautora.\n");
    if p.permiso.es_ajeno() {
        s.push_str("- **Obreros gratuitos cerrados:** el programa de partida es de otro autor. No envíes nada de este proyecto a servicios que puedan entrenar con ello.\n");
    }
    for (titulo, uso) in [("Se puede copiar, con su aviso de licencia", Uso::SePuedeCopiar), ("Solo ideas: no copies su código", Uso::SoloIdeas), ("Solo como servicio aparte", Uso::SoloServicio)] {
        let r: Vec<_> = p.referencias.iter().filter(|r| r.uso == uso).collect();
        if !r.is_empty() {
            s.push_str(&format!("\n## {titulo}\n\n"));
            for x in r {
                let nota = if x.nota.is_empty() { String::new() } else { format!(": {}", celda(&x.nota)) };
                s.push_str(&format!("- {} ({}){nota}\n", celda(&x.enlace), if x.licencia.is_empty() { "sin licencia".into() } else { celda(&x.licencia) }));
            }
        }
    }
    s.push_str("\n## Cómo empezar\n\nAbre Claude Code en esta carpeta y sigue este orden:\n\n1. `git init`\n2. `/fabrica-init`\n");
    let mut n = 3;
    if p.permiso.es_ajeno() {
        s.push_str("3. `pwsh -File sin-obreros.ps1`, que cierra los obreros gratuitos\n");
        n = 4;
    }
    s.push_str(&format!("{n}. `/fabrica Construye lo que pide ENCARGO.md`\n"));
    s
}
