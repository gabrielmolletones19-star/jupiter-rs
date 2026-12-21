# Captura la ventana de un proceso sin robarla al escritorio (PrintWindow).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\shot-window.ps1 -Name jupiter-rs -Out docs\capturas\salida.png
# Importante: fija PerMonitorV2 antes de leer el rect; si no, PowerShell (DPI-unaware)
# ve el rect virtualizado al 125/150 % y la captura sale recortada por la derecha.
param([string]$Name = 'jupiter-rs', [string]$Out = "$env:TEMP\opencode\shot-window.png")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices;
public class ShotWindow {
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
  public struct R { public int L,T,Ri,B; }
}
"@
[ShotWindow]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null
$p = Get-Process -Name $Name -ErrorAction SilentlyContinue | Where-Object { $_.MainWindowHandle -ne 0 } | Select-Object -First 1
if (-not $p) { Write-Error "sin ventana $Name"; exit 1 }
$r = New-Object ShotWindow+R
[ShotWindow]::GetWindowRect($p.MainWindowHandle, [ref]$r) | Out-Null
$w = $r.Ri - $r.L; $h = $r.B - $r.T
if ($w -le 0 -or $h -le 0) { Write-Error "rect invalido ${w}x${h}"; exit 1 }
$outDir = Split-Path -Parent $Out
if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force $outDir | Out-Null }
$bmp = New-Object System.Drawing.Bitmap $w,$h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [ShotWindow]::PrintWindow($p.MainWindowHandle, $hdc, 2)
$g.ReleaseHdc($hdc)
$g.Dispose()
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
Write-Output "$Out ok=$ok rect=$($r.L),$($r.T) ${w}x${h} pid=$($p.Id)"
