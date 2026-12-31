# Installe la dernière version publiée de l'application de bureau ADÈS sur Windows.
#   irm https://raw.githubusercontent.com/chahmeldine/ades-agents/main/install.ps1 | iex
$ErrorActionPreference = "Stop"
try { $release = Invoke-RestMethod "https://api.github.com/repos/chahmeldine/ades-agents/releases/latest" }
catch { throw "Aucune version d'ADÈS n'est encore publiée." }
$file = $release.assets | Where-Object { $_.name -like "*_x64-setup.exe" } | Select-Object -First 1
if (-not $file) { throw "La dernière version n'a pas d'installeur Windows." }
$target = Join-Path $env:TEMP $file.name
Write-Host "ADÈS  Téléchargement de $($file.name)"
Invoke-WebRequest $file.browser_download_url -OutFile $target
Start-Process $target -Wait
