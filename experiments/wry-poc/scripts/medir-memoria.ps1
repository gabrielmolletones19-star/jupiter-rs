# Mide arbol de procesos (Working Set y privado) de la PoC wry en Windows.
# Uso (desde experiments\wry-poc):
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\medir-memoria.ps1 -Tabs 5 -Policy hide
#   powershell -NoProfile -ExecutionPolicy Bypass -File scripts\medir-memoria.ps1 -Tabs 5 -Policy discard -Cycle
param(
  [string]$Exe = (Join-Path $PSScriptRoot '..\target\release\jupiter-wry-poc.exe'),
  [ValidateRange(1, 9)][int]$Tabs = 3,
  [ValidateSet('hide', 'discard')][string]$Policy = 'hide',
  [int]$SampleMs = 2600,
  [int]$CloseMs = 5000,
  [switch]$Cycle,
  [string]$ExtraArgs = ''
)
$ErrorActionPreference = 'Stop'
$exe = (Resolve-Path $Exe).Path
$tag = [guid]::NewGuid().ToString('N').Substring(0, 8)
$profile = Join-Path $env:TEMP "jupiter-wry-poc-med-$tag"
$log = Join-Path $env:LOCALAPPDATA "Temp\opencode\wry-med-$Tabs-$Policy$tag.log"
New-Item -ItemType Directory -Force (Split-Path -Parent $log) | Out-Null

$argList = @('--tabs', "$Tabs", '--policy', $Policy, '--close-after-ms', "$CloseMs", '--profile', $profile)
if ($Cycle) { $argList += '--cycle-tabs' }
if ($ExtraArgs) { $argList += $ExtraArgs.Split(' ') }

$p = Start-Process -FilePath $exe -ArgumentList $argList -PassThru -RedirectStandardError $log
Start-Sleep -Milliseconds $SampleMs

$all = Get-CimInstance Win32_Process
$ids = @([uint32]$p.Id)
$changed = $true
while ($changed) {
  $changed = $false
  foreach ($x in $all) {
    if (($ids -contains [uint32]$x.ParentProcessId) -and ($ids -notcontains [uint32]$x.ProcessId)) {
      $ids += [uint32]$x.ProcessId
      $changed = $true
    }
  }
}
$procs = @($all | Where-Object { $ids -contains [uint32]$_.ProcessId })
$edge = @($procs | Where-Object { $_.Name -eq 'msedgewebview2.exe' })
$poc = @($procs | Where-Object { $_.ProcessId -eq $p.Id })
$conhost = @($procs | Where-Object { $_.Name -eq 'conhost.exe' })
$ws = ($procs | Measure-Object WorkingSetSize -Sum).Sum
$priv = ($procs | Measure-Object PrivatePageCount -Sum).Sum
$wsEdge = ($edge | Measure-Object WorkingSetSize -Sum).Sum
$wsConhost = ($conhost | Measure-Object WorkingSetSize -Sum).Sum

$p.WaitForExit($CloseMs + 10000) | Out-Null
# Los procesos de WebView2 pueden tardar un poco en salir tras cerrar la última WebView.
$leftover = 0
for ($try = 0; $try -lt 6; $try++) {
  Start-Sleep -Milliseconds 500
  $leftover = @(Get-CimInstance Win32_Process -Filter "Name='msedgewebview2.exe'" | Where-Object { $_.CommandLine -like "*$profile*" }).Count
  if ($leftover -eq 0) { break }
}
$leftPoc = @(Get-Process jupiter-wry-poc -ErrorAction SilentlyContinue).Count
$logText = if (Test-Path $log) { (Get-Content $log) -join "`n" } else { '' }
Remove-Item -Recurse -Force $profile -ErrorAction SilentlyContinue

[pscustomobject]@{
  Tabs              = $Tabs
  Policy            = $Policy
  SampleMs          = $SampleMs
  Procs             = $procs.Count
  WebView2Procs     = $edge.Count
  WorkingSetMB      = [math]::Round($ws / 1MB, 1)
  PrivateMB         = [math]::Round($priv / 1MB, 1)
  PocMB             = if ($poc.Count) { [math]::Round(($poc | Measure-Object WorkingSetSize -Sum).Sum / 1MB, 1) } else { 0 }
  WebView2MB        = [math]::Round($wsEdge / 1MB, 1)
  ConhostMB         = [math]::Round($wsConhost / 1MB, 1)
  LeftoverWebView2  = $leftover
  LeftoverPoc       = $leftPoc
  Log               = $logText
}
