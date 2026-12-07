param(
    [string]$TargetHost = "mini-siem",
    [int]$Port = 8080
)

$ErrorActionPreference = "Stop"
$RepoRoot = Resolve-Path (Join-Path $PSScriptRoot "..")
$WslRepo = ($RepoRoot.Path -replace '\\', '/') -replace '^([A-Za-z]):', { "/mnt/$($_.Groups[1].Value.ToLower())" }
$TargetDir = '$HOME/.cache/vigilarm-target'
$DistDir = Join-Path $RepoRoot "dist"
New-Item -ItemType Directory -Force -Path $DistDir | Out-Null

Write-Host "==> [1/3] Cross-compiling mini-siem for aarch64-unknown-linux-musl in WSL2..." -ForegroundColor Cyan
$buildCmd = "export PATH=`"`$HOME/.cargo/bin:`$HOME/.local/bin:`$PATH`"; cd '$WslRepo' && CARGO_TARGET_DIR=$TargetDir cargo build --release --target aarch64-unknown-linux-musl && cp $TargetDir/aarch64-unknown-linux-musl/release/mini-siem '$WslRepo/dist/mini-siem'"
wsl -d Ubuntu -- bash -lc $buildCmd
if ($LASTEXITCODE -ne 0) { throw "Cross-compilation failed." }

$BinPath = Join-Path $DistDir "mini-siem"
Write-Host ("==> Binary ready: {0:N2} MB" -f ((Get-Item $BinPath).Length / 1MB)) -ForegroundColor Green

Write-Host "==> [2/3] Uploading ARM64 binary to $TargetHost..." -ForegroundColor Cyan
scp $BinPath "${TargetHost}:/tmp/mini-siem.new"
if ($LASTEXITCODE -ne 0) { throw "SCP upload failed." }

Write-Host "==> [3/3] Installing binary & restarting mini-siem.service on $TargetHost..." -ForegroundColor Cyan
ssh -t $TargetHost "sudo install -m 0755 /tmp/mini-siem.new /usr/local/bin/mini-siem && rm -f /tmp/mini-siem.new && sudo systemctl restart mini-siem && systemctl status mini-siem --no-pager -n 10"
if ($LASTEXITCODE -ne 0) { throw "Remote restart failed." }

$ResolvedHost = (ssh -G $TargetHost | Select-String -Pattern '^hostname\s+(.+)$').Matches[0].Groups[1].Value
Write-Host "==> Verifying http://${ResolvedHost}:${Port}/api/health ..." -ForegroundColor Cyan
Start-Sleep -Seconds 2
Invoke-RestMethod -Uri "http://${ResolvedHost}:${Port}/api/health" | ConvertTo-Json -Depth 5
