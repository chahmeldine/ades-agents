# ADÈS en direct : regarde le dépôt, et à chaque nouveauté reconstruit et relance l'application.
$racine = Split-Path $PSScriptRoot
Set-Location $racine
[Console]::OutputEncoding = [Text.Encoding]::UTF8
$windows = $env:OS -eq 'Windows_NT'
$npm = if ($windows) { 'npm.cmd' } else { 'npm' }
$npx = if ($windows) { 'npx.cmd' } else { 'npx' }
if (-not $env:ACROM_DATA) { $env:ACROM_DATA = Join-Path $HOME 'ades-essai/donnees' }
if (-not $env:ACROM_WORKSPACE) { $env:ACROM_WORKSPACE = Join-Path $HOME 'ades-essai/projets' }
if (-not $env:ADES_PORT) { $env:ADES_PORT = '47300' }
$cible = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $racine 'apps/target' }
$exe = Join-Path $cible ('debug/examples/serve' + $(if ($windows) { '.exe' } else { '' }))
$adresse = "http://127.0.0.1:$($env:ADES_PORT)"
$script:serveur = $null
$vu = ''
$ouvert = $false

function Arreter {
    if ($script:serveur -and -not $script:serveur.HasExited) {
        Stop-Process -Id $script:serveur.Id -Force
        $script:serveur.WaitForExit()
    }
}

function Construire {
    Push-Location (Join-Path $racine 'apps/demo')
    & $npm install --no-save --no-audit --no-fund | Out-Host
    $ok = $LASTEXITCODE -eq 0
    if ($ok) { & $npx nuxt generate | Out-Host; $ok = $LASTEXITCODE -eq 0 }
    Pop-Location
    if (-not $ok) { return $false }
    # L'interface est incluse dans le moteur : on le force à la reprendre.
    (Get-Item (Join-Path $racine 'apps/engine/src/lib.rs')).LastWriteTime = Get-Date
    Push-Location (Join-Path $racine 'apps')
    & cargo build -p ades-engine --example serve | Out-Host
    $ok = $LASTEXITCODE -eq 0
    Pop-Location
    return $ok
}

try {
    while ($true) {
        git pull --ff-only --quiet
        $tete = git rev-parse HEAD
        if ($tete -ne $vu) {
            Write-Host "`n=== $(Get-Date -Format HH:mm) — ce qui a changé ===" -ForegroundColor Magenta
            if ($vu) { git log --format='  - %s' "$vu..$tete" } else { git log -5 --format='  - %s' }
            Write-Host "Construction en cours (quelques minutes la première fois)...`n"
            Arreter
            if (Construire) {
                $script:serveur = Start-Process $exe -PassThru -NoNewWindow
                if ($ouvert) { Write-Host "`nPRÊT : recharge la page (F5)." -ForegroundColor Green }
                else {
                    Start-Sleep 3
                    if ($windows) { Start-Process "$adresse/welcome" }
                    $ouvert = $true
                    Write-Host "`nPRÊT : $adresse — laisse cette fenêtre ouverte." -ForegroundColor Green
                }
            }
            else { Write-Host "`nLa construction a échoué : copie le message ci-dessus à Claude." -ForegroundColor Red }
            $vu = $tete
        }
        Start-Sleep 20
    }
}
finally { Arreter }
