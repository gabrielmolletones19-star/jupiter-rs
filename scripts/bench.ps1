# Benchmark reproducible (Windows) — Jupiter Rust vs otros navegadores.
# Uso:  powershell -File scripts\bench.ps1 -Seconds 30 -Name jupiter-rs -Nota "YouTube 4K AV1"
# Mide en una ventana de N segundos: procesos, RAM (working set y privada), tiempo de CPU
# consumido y su % sobre el total de hilos lógicos del equipo. Misma metodología que docs/BENCHMARK.md.
param(
  [int]$Seconds = 10,
  [string]$Name = "jupiter-rs",
  [string]$Nota = ""
)
$procs = @(Get-Process -Name $Name -ErrorAction SilentlyContinue)
if ($procs.Count -eq 0) { Write-Output "No hay procesos '$Name' en ejecución."; exit 1 }
$cpu0 = @{}; foreach ($p in $procs) { $cpu0[$p.Id] = $p.CPU }
$total0 = ($procs | Measure-Object WorkingSet64 -Sum).Sum
Start-Sleep -Seconds $Seconds
$procs2 = @(Get-Process -Name $Name -ErrorAction SilentlyContinue)
$ws = ($procs2 | Measure-Object WorkingSet64 -Sum).Sum
$priv = ($procs2 | Measure-Object PrivateMemorySize64 -Sum).Sum
$cpu = 0.0
foreach ($p in $procs2) { if ($cpu0.ContainsKey($p.Id)) { $cpu += ($p.CPU - $cpu0[$p.Id]) } }
$cores = (Get-CimInstance Win32_Processor | Measure-Object NumberOfLogicalProcessors -Sum).Sum
if (-not $cores) { $cores = 1 }
$pct = [math]::Round(100.0 * $cpu / $Seconds / $cores, 2)
Write-Output "=== Jupiter Rust · benchmark $(Get-Date -Format 'yyyy-MM-dd HH:mm:ss') — $Nota ==="
Write-Output "ventana: $Seconds s | procesos: $($procs2.Count)"
Write-Output "RAM working set: $([math]::Round($ws/1MB)) MB | privada: $([math]::Round($priv/1MB)) MB | inicio ventana: $([math]::Round($total0/1MB)) MB"
Write-Output "CPU: $([math]::Round($cpu,2)) s en $Seconds s = $pct % del total ($cores hilos; equivale a $([math]::Round($cpu/$Seconds,2)) de un núcleo)"
Write-Output "Detalle por proceso:"
Get-CimInstance Win32_Process -Filter "Name='$Name.exe'" | ForEach-Object {
  $p = Get-Process -Id $_.ProcessId -ErrorAction SilentlyContinue
  if (-not $p) { return }
  $tipo = if ($_.CommandLine -match '--type=([a-z-]+)') { $matches[1] } else { 'browser' }
  $pidKey = [int]$_.ProcessId
  $d = if ($cpu0.ContainsKey($pidKey)) { $p.CPU - $cpu0[$pidKey] } else { 0 }
  [pscustomobject]@{ Tipo=$tipo; PID=$pidKey; MB=[math]::Round($p.WorkingSet64/1MB); CPU_s=[math]::Round($d,2) }
} | Sort-Object MB -Descending | Format-Table -AutoSize | Out-String | Write-Output
