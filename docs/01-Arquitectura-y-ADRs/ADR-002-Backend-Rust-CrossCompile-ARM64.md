---
title: ADR-002 — Backend en Rust, Cross-Compilation ARM64 musl y Hardening systemd
tags: [adr, rust, cross-compile, musl, systemd, seguridad]
status: aceptado
fecha: 2026-12-07
---

# ADR-002: Backend en Rust con Compilación Cruzada Estática `aarch64-unknown-linux-musl`

## Contexto
El servidor del Mini-SIEM debe operar de forma concurrente 24/7 sobre un SoC embebido ARM64 (Snapdragon 625) con consumo mínimo de memoria (< 30 MB objetivo), alta seguridad de memoria (sin *buffer overflows* ni *data races*) y despliegues rápidos desde el portátil Windows del desarrollador sin compilar dentro del teléfono.

## Decisiones clave

1. **Lenguaje y stack (`Rust` + `tokio` + `axum` + `sqlx`/SQLite WAL):**
   - Frente a Java/Spring Boot (JVM consume ~150–300 MB en arranque) o Python/FastAPI (~60–90 MB + GIL), Rust compila a código máquina nativo sin recolector de basura y garantiza ausencia de condiciones de carrera en compilación (`Send`/`Sync`).
   - SQLite embebido en modo **WAL** (`journal_mode = WAL`, `synchronous = NORMAL`) elimina la necesidad de un demonio de base de datos separado y permite lecturas concurrentes del HUD mientras los recolectores escriben eventos.

2. **Target `aarch64-unknown-linux-musl` (binario 100 % estático):**
   - `postmarketOS` se basa en **Alpine Linux (`musl libc`)**, por lo que compilar contra `glibc` fallaría por bibliotecas dinámicas ausentes.
   - Se utiliza **WSL2 Ubuntu + Rust (`rustup`) + Zig (`zig cc`)** para compilar el código C embebido de `libsqlite3-sys`, y el enlazador nativo **`rust-lld` (`ld.lld`)**, que además conserva el flag de seguridad `--fix-cortex-a53-843419` específico para la errata de CPU Cortex-A53 presente en el Snapdragon 625.

3. **Principio de mínimo privilegio en `systemd` (`backend/deploy/mini-siem.service`):**
   - El servicio **no corre como `root`**: utiliza un usuario de sistema bloqueado (`minisiem`, `/sbin/nologin`) perteneciente al grupo `dialout` (acceso serie Arduino).
   - Se conceden únicamente las capacidades Linux estrictamente necesarias (`AmbientCapabilities=CAP_NET_RAW CAP_NET_ADMIN`, `CapabilityBoundingSet=CAP_NET_RAW CAP_NET_ADMIN`) junto con `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes` y `MemoryMax=64M`.

## Resultados verificados (Fase 2)

| Métrica | Objetivo TFG | Resultado medido en Xiaomi Mi A1 |
|---|---|---|
| Tamaño del binario estático ARM64 (`--release`, LTO, `strip`) | Ligero (< 15 MB) | **2,6 MB** |
| Consumo RAM `systemd` (`MemoryCurrent` / `MemoryPeak`) | < 30 MB | **1,19 MB** actual / **2,58 MB** pico |
| Consumo `VmRSS` reportado por `/proc/self/status` | < 30 MB | **2,84 MB** (`2908 KB`) |
| Tiempo de arranque inicial hasta servir HTTP | < 1 s | **48 ms** CPU |
| Latencia HTTP mínima `/api/health` por Wi-Fi | < 50 ms | **12,26 ms** |
