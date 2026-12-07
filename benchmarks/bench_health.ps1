param(
    [string]$BaseUrl = "http://mini-siem.local:8080",
    [int]$Iterations = 20
)

$ErrorActionPreference = "Stop"
$url = "$BaseUrl/api/health"

Write-Host "==> Benchmarking $url ($Iterations requests)..." -ForegroundColor Cyan
# Warm-up request
$sample = Invoke-RestMethod -Uri $url -TimeoutSec 5

$latencies = @()
for ($i = 1; $i -le $Iterations; $i++) {
    $ms = (Measure-Command { Invoke-RestMethod -Uri $url -TimeoutSec 5 | Out-Null }).TotalMilliseconds
    $latencies += $ms
}

$sorted = $latencies | Sort-Object
$avg = ($sorted | Measure-Object -Average).Average
$min = $sorted[0]
$p50 = $sorted[[math]::Floor($sorted.Count * 0.50)]
$p95 = $sorted[[math]::Min($sorted.Count - 1, [math]::Floor($sorted.Count * 0.95))]
$max = $sorted[-1]

Write-Host ""
Write-Host "=== VigilARM Live Health Benchmark ===" -ForegroundColor Green
Write-Host ("Host / Kernel : {0} ({1}, {2})" -f $sample.system.hostname, $sample.system.kernel_release, $sample.system.arch)
Write-Host ("DB OK / Events: {0} / {1}" -f $sample.db_ok, $sample.events_count)
Write-Host ("Process VmRSS : {0:N2} MB ({1} KB)" -f ($sample.system.process_rss_kb / 1024), $sample.system.process_rss_kb)
if ($sample.system.ups_battery) {
    $b = $sample.system.ups_battery
    Write-Host ("UPS Battery   : {0} ({1}%, {2} mV, {3} mA)" -f $b.status, $b.capacity_pct, $b.voltage_mv, $b.current_ma)
}
Write-Host ("Latency (ms)  : min={0:N2} | p50={1:N2} | avg={2:N2} | p95={3:N2} | max={4:N2}" -f $min, $p50, $avg, $p95, $max)
