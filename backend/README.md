# VigilARM Backend (Rust · ARM64 `musl`)

Concurrent, low-memory (`< 3 MB` RSS) Rust backend cross-compiled to `aarch64-unknown-linux-musl` for headless Linux on a recycled Xiaomi Mi A1.

## Stack
- **Async HTTP/WS:** `tokio` + `axum` + `tower-http`
- **Persistence:** `sqlx` + bundled SQLite in WAL mode (`migrations/0001_init.sql`)
- **Native Telemetry:** direct Linux `/proc` and `/sys/class/power_supply` reads (zero subprocesses)
- **Systemd Hardening:** non-root `minisiem` user, `CAP_NET_RAW`/`CAP_NET_ADMIN`, `ProtectSystem=strict`, `MemoryMax=64M`

## Cross-Compile & Deploy

```powershell
.\deploy\deploy.ps1 -TargetHost mini-siem
```
