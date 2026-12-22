# Empaqueta Jupiter Rust en Windows:
#   - dist\JupiterRust-<version>-portable\ + .zip (runtime CEF + portable.txt; datos en .\data)
#   - dist\payload\ (sin portable.txt, listo para el instalador Inno Setup)
#   - con -Installer y Inno Setup 6 (ISCC.exe) instalado: dist\JupiterRust-setup-<version>.exe
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\package-windows.ps1 [-SkipBuild] [-Installer] [-KeepPayload]
param(
  [string]$Version = "",
  [switch]$SkipBuild,
  [switch]$Installer,
  [switch]$KeepPayload
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
Set-Location $root

if (-not $Version) {
  $inPkg = $false
  foreach ($line in Get-Content (Join-Path $root "Cargo.toml") -Encoding UTF8) {
    if ($line -match '^\s*\[package\]') { $inPkg = $true; continue }
    if ($inPkg -and $line -match '^\s*\[') { break }
    if ($inPkg -and $line -match '^\s*version\s*=\s*"([^"]+)"') { $Version = $matches[1]; break }
  }
}
if (-not $Version) { throw "No se pudo leer la version de Cargo.toml" }

$target = Join-Path $root "target\release"
if (-not $SkipBuild) {
  & cmd /c scripts\build.cmd build --release --locked | Out-Host
  if ($LASTEXITCODE -ne 0) { throw "Fallo scripts\build.cmd build --release --locked" }
}

$runtimeFiles = @(
  "jupiter-rs.exe", "libcef.dll", "chrome_elf.dll",
  "chrome_100_percent.pak", "chrome_200_percent.pak", "resources.pak",
  "d3dcompiler_47.dll", "dxcompiler.dll", "icudtl.dat", "v8_context_snapshot.bin",
  "vk_swiftshader.dll", "vk_swiftshader_icd.json", "vulkan-1.dll", "CREDITS.html"
)
foreach ($f in $runtimeFiles) {
  if (-not (Test-Path (Join-Path $target $f))) { throw "Falta $f en target\release (compila antes con scripts\build.cmd build --release)" }
}
if (-not (Test-Path (Join-Path $target "locales"))) { throw "Falta locales\ en target\release" }

$dist = Join-Path $root "dist"
$payload = Join-Path $dist "payload"
$portableName = "JupiterRust-$Version-portable"
$portable = Join-Path $dist $portableName
$zip = Join-Path $dist "$portableName.zip"
New-Item -ItemType Directory -Force $dist | Out-Null
foreach ($d in @($payload, $portable)) {
  if (Test-Path $d) { Remove-Item -Recurse -Force $d }
  New-Item -ItemType Directory -Force $d | Out-Null
}
if (Test-Path $zip) { Remove-Item -Force $zip }

function Copy-App([string]$dest, [bool]$portableMarker) {
  foreach ($f in $runtimeFiles) {
    Copy-Item (Join-Path $target $f) (Join-Path $dest $f) -Force
  }
  Copy-Item (Join-Path $target "locales") (Join-Path $dest "locales") -Recurse -Force
  Copy-Item (Join-Path $root "README.md") (Join-Path $dest "README.md") -Force
  Copy-Item (Join-Path $root "LICENSE") (Join-Path $dest "LICENSE") -Force
  Copy-Item (Join-Path $root "THIRD-PARTY-NOTICES.md") (Join-Path $dest "THIRD-PARTY-NOTICES.md") -Force
  Copy-Item (Join-Path $root "assets\icon.ico") (Join-Path $dest "icon.ico") -Force
  if ($portableMarker) {
    Set-Content -Path (Join-Path $dest "portable.txt") -Value "" -Encoding ASCII
  }
}

Write-Output "Copiando runtime CEF y metadatos..."
Copy-App $payload $false
Copy-App $portable $true

Write-Output "Comprimiendo $portableName.zip (puede tardar por libcef.dll)..."
Compress-Archive -Path (Join-Path $portable "*") -DestinationPath $zip -CompressionLevel Optimal
$zipMb = [math]::Round((Get-Item $zip).Length / 1MB, 1)
$dirMb = [math]::Round((Get-ChildItem $portable -Recurse -File | Measure-Object Length -Sum).Sum / 1MB, 1)
Write-Output "Portable listo: $zip ($zipMb MB comprimido, $dirMb MB descomprimido)"

if ($Installer) {
  $candidates = @(
    "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe",
    "$env:ProgramFiles\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
  )
  $iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
  if (-not $iscc) {
    $cmd = Get-Command iscc -ErrorAction SilentlyContinue
    if ($cmd) { $iscc = $cmd.Source }
  }
  if (-not $iscc) {
    Write-Warning "Inno Setup 6 (ISCC.exe) no esta instalado; se genero solo el portable. Instala Inno Setup 6 y repite con -Installer para crear JupiterRust-setup-$Version.exe."
  } else {
    Write-Output "Compilando instalador con $iscc ..."
    & $iscc "/DAppVersion=$Version" (Join-Path $root "installer\jupiter-rs.iss")
    if ($LASTEXITCODE -ne 0) { throw "ISCC fallo al compilar el instalador" }
    Write-Output "Instalador listo: $(Join-Path $dist "JupiterRust-setup-$Version.exe")"
  }
}

if (-not $KeepPayload) { Remove-Item -Recurse -Force $payload }
