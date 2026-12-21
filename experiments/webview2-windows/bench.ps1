# Benchmark de la PoC WebView2 (Windows): procesos de la app + WebView2 Runtime,
# working set y memoria privada sumados, CPU en % del total de hilos y de un núcleo.
# Uso: powershell -File experiments\webview2-windows\bench.ps1 -Seconds 15 -UserDataPattern "wv2-bench" -Nota "reposo"
param(
  [int]$Seconds = 15,
  [string]$UserDataPattern = "JupiterRustWebView2Poc",
  [string]$Nota = ""
)

function Get-Wv2Processes {
  $all = Get-CimInstance Win32_Process
  $mine = @($all | Where-Object { $_.Name -eq 'jupiter-webview2-poc.exe' })
  $wv = @($all | Where-Object {
    $_.Name -eq 'msedgewebview2.exe' -and $_.CommandLine -and $_.CommandLine.Contains($UserDataPattern)
  })
  return @{ Mine = $mine; Wv2 = $wv }
}

$s0 = Get-Wv2Processes
$p0 = @()
$cpu0 = @{}
foreach ($c in @($s0.Mine + $s0.Wv2)) {
  $gp = Get-Process -Id $c.ProcessId -ErrorAction SilentlyContinue
  if ($gp) { $p0 += $gp; $cpu0[[int]$c.ProcessId] = $gp.CPU }
}
if ($p0.Count -eq 0) { Write-Output "No hay procesos de la PoC WebView2 en ejecución."; exit 1 }
$total0 = ($p0 | Measure-Object WorkingSet64 -Sum).Sum

Start-Sleep -Seconds $Seconds

$s1 = Get-Wv2Processes
$rows = @()
$ws = 0.0; $priv = 0.0; $cpu = 0.0
foreach ($c in @($s1.Mine + $s1.Wv2)) {
  $gp = Get-Process -Id $c.ProcessId -ErrorAction SilentlyContinue
  if (-not $gp) { continue }
  $type = if ($c.Name -eq 'jupiter-webview2-poc.exe') { 'poc' }
    elseif ($c.CommandLine -match '--type=([a-z-]+)') { $matches[1] }
    elseif ($c.CommandLine -match '--utility-sub-type=([^ ]+)') { 'utility:' + $matches[1] }
    else { 'browser' }
  $d = if ($cpu0.ContainsKey([int]$c.ProcessId)) { $gp.CPU - $cpu0[[int]$c.ProcessId] } else { 0 }
  $ws += $gp.WorkingSet64
  $priv += $gp.PrivateMemorySize64
  $cpu += $d
  $rows += [pscustomobject]@{ Tipo = $type; PID = $c.ProcessId; MB = [math]::Round($gp.WorkingSet64 / 1MB); PrivMB = [math]::Round($gp.PrivateMemorySize64 / 1MB); CPU_s = [math]::Round($d, 2) }
}
$cores = (Get-CimInstance Win32_Processor | Measure-Object NumberOfLogicalProcessors -Sum).Sum
if (-not $cores) { $cores = 1 }
$pct = [math]::Round(100.0 * $cpu / $Seconds / $cores, 2)
$oneCore = [math]::Round($cpu / $Seconds, 2)
Write-Output "=== Jupiter WebView2 PoC - benchmark $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') - $Nota ==="
Write-Output "ventana: $Seconds s | procesos: $($rows.Count) | user-data: $UserDataPattern"
Write-Output "RAM working set: $([math]::Round($ws / 1MB)) MB | privada: $([math]::Round($priv / 1MB)) MB | inicio ventana: $([math]::Round($total0 / 1MB)) MB"
Write-Output "CPU: $([math]::Round($cpu, 2)) s en $Seconds s = $pct % del total ($cores hilos; equivale a $oneCore de un nucleo)"
Write-Output "Detalle por proceso:"
$rows | Sort-Object MB -Descending | Format-Table -AutoSize | Out-String | Write-Output
