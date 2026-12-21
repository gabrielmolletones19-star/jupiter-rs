# Publica una release en GitHub con los paquetes Windows de Jupiter Rust.
# Requiere `gh` autenticado con permisos de escritura en el repo.
# Uso:
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\release-windows.ps1 -Tag v0.1.0 -Notes "Primera beta"
#   ... -Draft | -Prerelease | -SkipPackage | -DryRun
# Antes empaqueta con scripts\package-windows.ps1 -SkipBuild -Installer (genera portable .zip y,
# si Inno Setup 6 esta instalado, el instalador .exe). GitHub calcula el digest SHA-256 de cada
# asset subido; el aplicador nativo de Jupiter lo usa para verificar la descarga.
param(
  [string]$Tag = "",
  [string]$Notes = "",
  [string]$NotesFile = "",
  [switch]$Draft,
  [switch]$Prerelease,
  [switch]$SkipPackage,
  [switch]$DryRun
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

$version = ""
$inPkg = $false
foreach ($line in Get-Content (Join-Path $root "Cargo.toml") -Encoding UTF8) {
  if ($line -match '^\s*\[package\]') { $inPkg = $true; continue }
  if ($inPkg -and $line -match '^\s*\[') { break }
  if ($inPkg -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $version = $matches[1]; break }
}
if (-not $version) { throw "No se pudo leer la version de Cargo.toml" }
if (-not $Tag) { $Tag = "v$version" }
if ($Tag -notmatch '^v?\d+\.\d+\.\d+') { throw "Tag no valido: $Tag (usa vX.Y.Z)" }
if (-not $Tag.StartsWith("v")) { $Tag = "v$Tag" }

if ($NotesFile) {
  if (-not (Test-Path $NotesFile)) { throw "No existe NotesFile: $NotesFile" }
  $Notes = Get-Content $NotesFile -Raw -Encoding UTF8
}
if (-not $Notes) { $Notes = "Jupiter Rust $version" }

if (-not $SkipPackage) {
  & powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $PSScriptRoot "package-windows.ps1") -SkipBuild -Installer
  if ($LASTEXITCODE -ne 0) { throw "Fallo scripts\\package-windows.ps1" }
}

$dist = Join-Path $root "dist"
$zip = Join-Path $dist "JupiterRust-$version-portable.zip"
$setup = Join-Path $dist "JupiterRust-setup-$version.exe"
if (-not (Test-Path $zip)) { throw "Falta $zip (ejecuta scripts\\package-windows.ps1 -SkipBuild)" }
$files = @($zip)
if (Test-Path $setup) { $files += $setup } else {
  Write-Warning "No hay instalador ($setup): solo se publicara el portable .zip. Instala Inno Setup 6 y empaqueta con -Installer para incluir JupiterRust-setup-$version.exe."
}

$ghArgs = @("release", "create", $Tag) + $files + @("--title", "Jupiter Rust $version", "--notes", $Notes)
if ($Draft) { $ghArgs += "--draft" }
if ($Prerelease) { $ghArgs += "--prerelease" }

$shown = ($ghArgs | ForEach-Object { if ($_ -match '\s') { "`"$_`"" } else { $_ } }) -join " "
if ($DryRun) {
  Write-Output "DRY-RUN: gh $shown"
  Write-Output "Tag=$Tag Version=$version Assets=$($files.Count)"
  exit 0
}

$gh = Get-Command gh -ErrorAction SilentlyContinue
if (-not $gh) { throw "gh (GitHub CLI) no esta instalado o no esta en PATH" }
Write-Output "Publicando release $Tag con $($files.Count) asset(s)..."
& gh @ghArgs
if ($LASTEXITCODE -ne 0) { throw "gh release create fallo" }
Write-Output "Release publicada: https://github.com/gabrielmolletones19-star/jupiter-rs/releases/tag/$Tag"
