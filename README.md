# VigilARM

**Hybrid Physical + Digital Local-First Home Mini-SIEM** running natively on a repurposed Android smartphone (**Xiaomi Mi A1 · Snapdragon 625 ARM64**) under headless mainline Linux (**postmarketOS**, Linux `7.0.9`), powered by a statically linked **Rust** backend and an **Arduino** physical sensor/actuator layer.

> **Why *VigilARM*?**
> **Vigil** (24/7 physical & cyber vigilance with built-in battery UPS) · **ARM** (recycled ARM64 mobile hardware against e-waste) · **ARM**ed/Disarmed (physical security state via Arduino/RFID).

---

## Key Features & Verified Hardware Benchmarks

| Dimension | Target | Measured on Xiaomi Mi A1 (`tissot`) |
|---|---|---|
| **Operating System** | Pure headless Linux (no Android layers) | `postmarketOS v26.06`, Linux `7.0.9-msm8953` (`aarch64`) |
| **Base System RAM** | Minimal idle footprint | **207 MB used** / 3,082 MB available (-84% vs stock Android 9) |
| **Backend Artifact** | Static cross-compiled ARM64 binary | **2.6 MB** (`aarch64-unknown-linux-musl`, LTO, stripped) |
| **Backend RAM Usage** | `< 30 MB` RSS | **2.84 MB VmRSS** (`1.19 MB` cgroup current / `2.58 MB` peak) |
| **Cold Startup CPU** | `< 1 s` | **48 ms** (`systemd`) |
| **LAN API Latency** | Low latency over Wi-Fi | **12.26 ms** min (`GET /api/health`) |
| **Security & Hardening** | Least privilege, zero cloud | Dedicated non-root `minisiem` user, `CAP_NET_RAW`/`CAP_NET_ADMIN`, `ProtectSystem=strict`, SSH `Ed25519`-only, `nftables` default-drop |
| **Power Resilience (UPS)** | Survives power outages | Built-in 3080 mAh battery monitored via `/sys/class/power_supply` (~1 W draw) |

---

## Repository Structure

```text
VigilARM/
├── backend/                     # Rust core (tokio, axum, sqlx/SQLite WAL, telemetry, systemd & nftables)
├── firmware/                    # Arduino/IoT physical sensors & actuators + HMAC-signed serial protocol
├── frontend/                    # 2D/Isometric Tactical HUD SPA (React + TypeScript, WCAG 2.1 AA)
├── mobile-client/               # Lightweight mobile viewer with offline cache
├── data/                        # Synthetic seed datasets (zones, trusted assets, test rules)
├── benchmarks/                  # Reproducible latency, RAM, and power benchmark scripts
├── docs/                        # Integrated Obsidian Vault (open docs/ directly in Obsidian)
│   ├── 00-Home-TFG.md           # Master vault dashboard
│   ├── 01-Arquitectura-y-ADRs/  # Architecture Decision Records & Mermaid diagrams
│   ├── 02-Modulos-Tecnicos/     # Technical evidence mapped to 2nd DAM modules
│   ├── 03-Modulos-Transversales/# Sustainability (SDGs), Business (IPE), Digitalization, English Glossary
│   ├── 04-Bitacora-Fases/       # Engineering phase logbook
│   └── 05-Defensa-y-Memoria/    # Live defense script & verification checklist
└── README.md
```

---

## Architecture Overview

```mermaid
flowchart LR
    Arduino["Arduino Sensors & Actuators"] <-->|"Signed Serial (USB OTG)"| Core
    LAN["Local Home Network"] <-->|"AF_PACKET / ARP / Port Scan"| Core
    subgraph Phone["Xiaomi Mi A1 · postmarketOS Linux 7.0.9 (Built-in Battery UPS)"]
        Core["VigilARM Rust Core<br/>(tokio · axum · SQLite WAL)"]
    end
    Core <-->|"REST + WebSockets (:8080)"| HUD["Tactical HUD (Web / Desktop)"]
    Core <-->|"REST + WebSockets (:8080)"| Mobile["Mobile Client (Offline Cache)"]
```

---

## Quick Start (Cross-Compilation & Deployment)

### Prerequisites (Development Workstation)
- **Rust** (`rustup` stable + target `aarch64-unknown-linux-musl`)
- **Zig** (`0.13.0`, used via `aarch64-musl-cc` wrapper to cross-compile bundled `libsqlite3-sys`)
- **SSH** alias `mini-siem` configured in `~/.ssh/config` pointing to your ARM64 Linux server with an `Ed25519` key.

### 1. Run Unit Tests
```bash
cd backend
cargo test
```

### 2. Cross-Compile & Deploy to the ARM64 Server
```powershell
.\backend\deploy\deploy.ps1 -TargetHost mini-siem
```

### 3. Verify Live Health & Telemetry
```powershell
.\benchmarks\bench_health.ps1 -BaseUrl "http://mini-siem.local:8080"
```

---

## Documentation & Obsidian Vault

Open the [`docs/`](docs/00-Home-TFG.md) folder directly as a **Vault in Obsidian** (or browse it on GitHub — all Mermaid diagrams and relative Markdown links render natively in both).

- [ADR-001: Linux on Recycled Android Hardware](docs/01-Arquitectura-y-ADRs/ADR-001-Servidor-Linux-en-Android-Reciclado.md)
- [ADR-002: Rust Static ARM64 Cross-Compilation & systemd Hardening](docs/01-Arquitectura-y-ADRs/ADR-002-Backend-Rust-CrossCompile-ARM64.md)
- [Executive Summary & Bilingual Technical Glossary](docs/03-Modulos-Transversales/English/Glossary-and-Executive-Summary.md)
- [Sustainability Report & Before/After Benchmarks](docs/03-Modulos-Transversales/Sostenibilidad.md)

---

## Responsible Use Notice

VigilARM is strictly a **defensive, local-first security and monitoring system**. All network detection tests (such as port-scan alerts) are executed exclusively against our own controlled test node and synthetic datasets. No secrets, private keys, or real third-party network data are stored in this repository.

## Author

**Luis Lázaro Pimentel** — Final Degree / Higher Vocational Project (TFG · 2.º DAM, Instituto Nebrija).
