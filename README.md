<div align="center">

<img src="docs/assets/vigilarm-banner.jpg" alt="VigilARM — Hybrid Physical + Digital Home Mini-SIEM" width="100%" />

<br />

# 🛡️ VigilARM

**Hybrid Physical + Digital · Local-First Home Mini-SIEM on Recycled ARM64 Linux**

*Turning a 2017 Android smartphone into an autonomous, battery-backed (UPS), 2.8 MB RAM Rust cybersecurity & IoT command node.*

<br />

[![Rust CI](https://github.com/Thepimen/vigilarm/actions/workflows/rust-ci.yml/badge.svg)](https://github.com/Thepimen/vigilarm/actions/workflows/rust-ci.yml)
[![Release](https://img.shields.io/github/v/release/Thepimen/vigilarm?include_prereleases&style=flat-square&color=00E5FF)](https://github.com/Thepimen/vigilarm/releases)
[![Rust](https://img.shields.io/badge/Rust-1.100%2B%20aarch64--musl-DEA584?style=flat-square&logo=rust&logoColor=white)](backend/Cargo.toml)
[![Linux](https://img.shields.io/badge/postmarketOS-Linux%207.0.9%20Mainline-009900?style=flat-square&logo=linux&logoColor=white)](docs/01-Arquitectura-y-ADRs/ADR-001-Servidor-Linux-en-Android-Reciclado.md)
[![SQLite](https://img.shields.io/badge/SQLite-WAL%20Mode-003B57?style=flat-square&logo=sqlite&logoColor=white)](backend/migrations/0001_init.sql)
[![RAM](https://img.shields.io/badge/Runtime%20RAM-2.87%20MB%20RSS-00C853?style=flat-square)](docs/03-Modulos-Transversales/Sostenibilidad.md)
[![Arduino](https://img.shields.io/badge/IoT-Arduino%20Sensors-00979D?style=flat-square&logo=arduino&logoColor=white)](firmware/README.md)
[![License: MIT](https://img.shields.io/badge/License-MIT-FFB300?style=flat-square)](LICENSE)

<p>
  <a href="#-why-vigilarm">Why VigilARM</a> ·
  <a href="#-architecture">Architecture</a> ·
  <a href="#-verified-hardware-benchmarks">Benchmarks</a> ·
  <a href="#-roadmap">Roadmap</a> ·
  <a href="#-quick-start">Quick Start</a> ·
  <a href="#-git-branching-strategy">Branches</a> ·
  <a href="#-obsidian-vault--documentation">Obsidian Vault</a>
</p>

</div>

---

## 🎯 Why VigilARM?

Commercial home security and smart-home alarms suffer from three structural flaws: **third-party cloud dependency** (privacy loss), **recurring monthly fees** (40–60 €/month), and **untrusted IoT devices** with zero visibility into local network intrusions. Meanwhile, millions of fully functional smartphones end up as **e-waste**.

**VigilARM** solves all four problems in a single *local-first* system:

| Pillar | What VigilARM Delivers |
|---|---|
| 🕵️ **Vigil** *(24/7 Hybrid Security)* | Correlates **physical Arduino sensors** (motion, entry, vibration, RFID) with **defensive LAN auditing** (unknown MAC discovery, `AF_PACKET` port-scan detection, SHA-256 hash-chained logs). |
| ♻️ **ARM** *(Recycled ARM64 Linux)* | Replaces stock Android 9 on a **Xiaomi Mi A1 (Snapdragon 625)** with headless mainline **Linux `7.0.9`** (`postmarketOS`), cutting idle RAM by **84%** and leveraging its 3080 mAh battery as a native **UPS** during power cuts. |
| 🔐 **ARM**ed *(Zero-Cloud Hardening)* | Static **Rust** binary (**2.6 MB**), non-root `systemd` sandbox (`CAP_NET_RAW`/`CAP_NET_ADMIN` only), `Ed25519`-only SSH, `nftables` default-drop firewall, and **0 €/month** operating cost. |

---

## 🏗️ Architecture

```mermaid
flowchart LR
    subgraph Physical["⚡ Physical Layer (Arduino)"]
        S["Sensors<br/>PIR · Door · Vibration · RFID"] --> MCU["Arduino Node"]
        MCU --> A["Actuators<br/>Status LEDs · Buzzer · Servo"]
    end

    subgraph Server["📱 Xiaomi Mi A1 · postmarketOS Linux 7.0.9 (ARM64 + Built-in 3080 mAh UPS)"]
        direction TB
        NET["LAN Monitor<br/>AF_PACKET · ARP · Port Scan"] --> CORR["Hybrid Correlation Engine<br/>(Tokio Async)"]
        SER["Signed Serial Bridge<br/>(HMAC-SHA256)"] --> CORR
        UPS["Battery / UPS Telemetry<br/>/sys/class/power_supply"] --> API
        CORR --> DB[("SQLite WAL<br/>SHA-256 Hash Chain")]
        CORR --> API["Axum REST API &<br/>WebSockets (:8080)"]
        API --> DB
    end

    subgraph Clients["🖥️ Local-First Clients"]
        HUD["2D/Isometric Tactical HUD<br/>React + TypeScript (WCAG 2.1 AA)"]
        MOB["Mobile Companion<br/>Offline Cache"]
    end

    MCU <-->|"USB OTG Serial"| SER
    LAN["Home Wi-Fi / LAN"] <--> NET
    API <-->|"HTTP / WS"| HUD
    API <-->|"HTTP / WS"| MOB
```

---

## 📊 Verified Hardware Benchmarks

All metrics below were measured live on the actual **Xiaomi Mi A1 (`xiaomi-tissot`, 4 GB RAM, 64 GB eMMC)** running `mini-siem.service` over Wi-Fi (`benchmarks/bench_health.ps1`):

| Metric | Target | Measured Live Result | Notes |
|---|---|---|---|
| **Operating System** | Headless mainline Linux | `postmarketOS v26.06` · **Linux `7.0.9-msm8953`** | `multi-user.target`, `sleep`/`suspend` masked |
| **System Idle RAM** | Minimal overhead | **207 MB used** / 3,082 MB available | **-84.1%** vs stock Android 9 (~1,300 MB) |
| **Static ARM64 Binary** | Lightweight deploy | **2.6 MB** (`aarch64-unknown-linux-musl`) | LTO + `strip` + `rust-lld` (`--fix-cortex-a53-843419`) |
| **Backend Runtime RAM** | `< 30 MB` | **2.87 MB `VmRSS`** (`1.19 MB` cgroup current / `2.58 MB` peak) | **>10× better than target** |
| **Cold Boot CPU Time** | `< 1,000 ms` | **48 ms** | Measured via `systemd` |
| **LAN HTTP Latency** | Low latency | **11.49 ms** min · **13.62 ms** p50 | `GET /api/health` over 2.4 GHz Wi-Fi |
| **Power Draw / UPS** | Resilient to outages | **~1.0 W** (`3.974 V × 0.249 A`) | Live `/sys/class/power_supply/qcom-battery` |
| **Raw Sockets (`AF_PACKET`)** | Packet capture | **0 packets dropped** | Verified live via `tcpdump` on `wlan0` |

---

## 🗺️ Roadmap

| Phase | Milestone | Status | Tag / Branch |
|---|---|---|---|
| **Phase 1** | Transform Xiaomi Mi A1 into hardened headless Linux `7.0.9` server (SSH `Ed25519`, `nftables`, Wi-Fi + static DHCP, `AF_PACKET`) | ✅ **Completed** | [`v0.1.0-phase1-linux-server`](../../tags) |
| **Phase 2** | Rust core (`tokio`, `axum`, `sqlx`/SQLite WAL), ARM64 `musl` cross-compilation, least-privilege `systemd` unit, `/api/health` & live benchmarks | ✅ **Completed** | [`v0.2.0-phase2-rust-core`](../../releases) |
| **Phase 3** | Digital Cybersecurity Module: LAN ARP/MAC monitor, `AF_PACKET` port-scan detector, UPS outage alerts, SHA-256 log hash chain & WebSockets | 🚧 **Next** | `feat/cyber-monitor` |
| **Phase 4** | Physical Layer: Arduino sensor/actuator firmware, HMAC-signed serial bridge & hybrid physical+digital correlation rules | ⬜ Planned | `feat/arduino-bridge` |
| **Phase 5** | 2D/Isometric Tactical HUD SPA (React + TypeScript, WCAG 2.1 AA, CSV/JSON export) & Mobile Companion with offline cache | ⬜ Planned | `feat/tactical-hud` |
| **Phase 6** | Concurrency/stress tests, full sustainability measurements, thesis PDF & live defense rehearsal | ⬜ Planned | `docs/obsidian-tfg` |

---

## 🚀 Quick Start

<details>
<summary><b>Build, Cross-Compile & Deploy to ARM64 Linux (click to expand)</b></summary>

### Prerequisites (Workstation)
- **Rust** (`rustup` stable + `rustup target add aarch64-unknown-linux-musl`)
- **Zig `0.13.0`** (used via `aarch64-musl-cc` wrapper to cross-compile bundled `libsqlite3-sys`)
- **SSH** host alias `mini-siem` configured in `~/.ssh/config` with an `Ed25519` key

### 1. Run Unit Tests Locally
```bash
cd backend
cargo test
```

### 2. Cross-Compile & Deploy via SSH (One Command)
```powershell
.\backend\deploy\deploy.ps1 -TargetHost mini-siem
```

### 3. Run Live Health & Latency Benchmark
```powershell
.\benchmarks\bench_health.ps1 -BaseUrl "http://mini-siem.local:8080" -Iterations 20
```

</details>

<details>
<summary><b>Security & Hardening Controls (click to expand)</b></summary>

- **Zero `root` execution:** runs as locked system user `minisiem` (`/sbin/nologin`, group `dialout`).
- **Least-privilege capabilities:** `AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN` + `CapabilityBoundingSet=CAP_NET_RAW CAP_NET_ADMIN`.
- **Filesystem & resource sandbox:** `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `MemoryMax=64M`, `TasksMax=64`.
- **Network firewall:** `nftables` default-drop policy allowing only `22/tcp`, `8080/tcp`, and `5353/udp` (mDNS).
- See [`SECURITY.md`](SECURITY.md) for the full threat model and responsible-use policy.

</details>

---

## 🌿 Git Branching Strategy

| Branch | Role |
|---|---|
| `main` | Stable, verified milestones & tagged releases (`v0.1.0`, `v0.2.0`, …) |
| `develop` | Integration branch for active development |
| `feat/cyber-monitor` | Phase 3 — LAN auditing, `AF_PACKET` port-scan detector, SHA-256 chain & WebSockets |
| `feat/arduino-bridge` | Phase 4 — Arduino firmware, HMAC serial protocol & hybrid correlation |
| `feat/tactical-hud` | Phase 5 — Tactical 2D/isometric HUD frontend & mobile companion |
| `docs/obsidian-tfg` | Obsidian Vault thesis documentation, ADRs & benchmarks |

See [`CONTRIBUTING.md`](CONTRIBUTING.md) for commit conventions and CI checks.

---

## 📓 Obsidian Vault & Documentation

The [`docs/`](docs/00-Home-TFG.md) folder is structured as a **ready-to-open Obsidian Vault** with YAML frontmatter, Mermaid diagrams, and relative links that render natively in both **Obsidian** and **GitHub**:

- 🏠 [Master Vault Dashboard (`00-Home-TFG.md`)](docs/00-Home-TFG.md)
- 📐 [ADR-001: Linux on Recycled Android Hardware](docs/01-Arquitectura-y-ADRs/ADR-001-Servidor-Linux-en-Android-Reciclado.md)
- ⚙️ [ADR-002: Rust Static ARM64 Cross-Compilation & systemd Hardening](docs/01-Arquitectura-y-ADRs/ADR-002-Backend-Rust-CrossCompile-ARM64.md)
- 🧩 [Architecture Diagrams & Threat Model](docs/01-Arquitectura-y-ADRs/Diagrama-Arquitectura.md)
- 🎓 [Technical Module Mapping (AD · PSP · DI · PMDM · SGE)](docs/02-Modulos-Tecnicos/Mapa-Modulos-Tecnicos.md)
- 🌱 [Sustainability Report, SDGs & Before/After Metrics](docs/03-Modulos-Transversales/Sostenibilidad.md)
- 💼 [Business Viability (IPE II) & Digitalization](docs/03-Modulos-Transversales/IPE-y-Digitalizacion.md)
- 🇬🇧 [Executive Summary & Bilingual Technical Glossary (32 Terms)](docs/03-Modulos-Transversales/English/Glossary-and-Executive-Summary.md)
- 🗓️ [Engineering Phase Logbook (Phases 1 & 2)](docs/04-Bitacora-Fases/Bitacora-Fases-1-y-2.md)
- 🎤 [Live Defense Script & Verification Checklist](docs/05-Defensa-y-Memoria/Guion-Defensa-y-Checklist.md)

---

## 📂 Repository Layout

```text
VigilARM/
├── .github/workflows/           # Automated Rust CI (fmt, clippy, unit tests)
├── backend/                     # Rust core (tokio, axum, sqlx/SQLite WAL, systemd, nftables)
├── firmware/                    # Arduino sensors/actuators & HMAC serial protocol
├── frontend/                    # Tactical 2D/isometric HUD (React + TypeScript)
├── mobile-client/               # Lightweight mobile companion with offline cache
├── data/                        # Synthetic seed fixtures & test datasets
├── benchmarks/                  # Reproducible RAM, latency & power benchmark scripts
├── docs/                        # Integrated Obsidian Vault + assets/
├── CONTRIBUTING.md              # Branching model & Conventional Commits
├── SECURITY.md                  # Defensive scope & hardening policy
├── LICENSE                      # MIT License
└── README.md
```

---

<div align="center">

Built by **Luis Lázaro Pimentel** · TFG · 2.º DAM (Instituto Nebrija)

*Defensive, local-first, open-source cybersecurity.*

</div>
