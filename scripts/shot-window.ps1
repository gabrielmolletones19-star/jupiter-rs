# Captura la ventana visible más grande de un proceso sin robarla al escritorio (PrintWindow).
# Uso: powershell -NoProfile -ExecutionPolicy Bypass -File scripts\shot-window.ps1 -Name jupiter-rs -Out docs\capturas\salida.png
# Importante: fija PerMonitorV2 antes de leer el rect; si no, PowerShell (DPI-unaware)
# ve el rect virtualizado al 125/150 % y la captura sale recortada por la derecha.
# Se elige la ventana visible más grande del proceso (MainWindowHandle de .NET a veces
# apunta a una ventana auxiliar/tooltip).
param([string]$Name = 'jupiter-rs', [string]$Out = "$env:TEMP\opencode\shot-window.png")
Add-Type -AssemblyName System.Drawing
Add-Type @"
using System; using System.Runtime.InteropServices; using System.Collections.Generic;
public class ShotWindow {
  public delegate bool EnumProc(IntPtr h, IntPtr l);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr l);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out R r);
  [DllImport("user32.dll")] public static extern bool SetProcessDpiAwarenessContext(IntPtr ctx);
  public struct R { public int L,T,Ri,B; }
  public static IntPtr LargestWindow(HashSet<uint> pids) {
    IntPtr best = IntPtr.Zero; long bestArea = 0;
    EnumWindows((h, l) => {
      uint pid; GetWindowThreadProcessId(h, out pid);
      if (!pids.Contains(pid) || !IsWindowVisible(h)) return true;
      R r; if (!GetWindowRect(h, out r)) return true;
      long w = r.Ri - r.L, ht = r.B - r.T;
      if (r.L <= -30000 || r.T <= -30000 || w <= 0 || ht <= 0) return true;
      if (w * ht > bestArea) { bestArea = w * ht; best = h; }
      return true;
    }, IntPtr.Zero);
    return best;
  }
}
"@
[ShotWindow]::SetProcessDpiAwarenessContext([IntPtr](-4)) | Out-Null
$pids = New-Object 'System.Collections.Generic.HashSet[uint32]'
Get-Process -Name $Name -ErrorAction SilentlyContinue | ForEach-Object { [void]$pids.Add([uint32]$_.Id) }
if ($pids.Count -eq 0) { Write-Error "sin proceso $Name"; exit 1 }
$hwnd = [ShotWindow]::LargestWindow($pids)
if ($hwnd -eq [IntPtr]::Zero) { Write-Error "sin ventana visible $Name"; exit 1 }
$r = New-Object ShotWindow+R
[ShotWindow]::GetWindowRect($hwnd, [ref]$r) | Out-Null
$w = $r.Ri - $r.L; $h = $r.B - $r.T
if ($w -le 0 -or $h -le 0) { Write-Error "rect invalido ${w}x${h}"; exit 1 }
$outDir = Split-Path -Parent $Out
if ($outDir -and -not (Test-Path $outDir)) { New-Item -ItemType Directory -Force $outDir | Out-Null }
$bmp = New-Object System.Drawing.Bitmap $w,$h
$g = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $g.GetHdc()
$ok = [ShotWindow]::PrintWindow($hwnd, $hdc, 2)
$g.ReleaseHdc($hdc)
$g.Dispose()
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
Write-Output "$Out ok=$ok hwnd=$($hwnd.ToInt64()) rect=$($r.L),$($r.T) ${w}x${h}"
