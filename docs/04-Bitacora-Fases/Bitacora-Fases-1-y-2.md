---
title: Bitácora Técnica — Fases 1 y 2
tags: [bitacora, evidencias, fase-1, fase-2]
fecha: 2026-12-07
---

# Bitácora Técnica y Evidencias (Fases 1 y 2)

## Fase 1 — Transformación del Xiaomi Mi A1 (`tissot`) en Servidor Linux *Headless*
- **Hardware identificado:** Xiaomi Mi A1 (`tissot_sprout`), Android 9 stock (`PKQ1.180917.001.V10.0.24.0.PDHMIXM`), 64 GB (`userdata` ≈ 55 GB), particiones A/B (slot activo `a`).
- **Desbloqueo de bootloader:** `fastboot oem unlock` completado en `0,382 s` (ventaja directa de Android One sin espera ni Mi Unlock).
- **Imagen oficial verificada:** `postmarketOS v26.06` (`qcom-msm8953`, `20261204-1007`), verificación criptográfica SHA-256 `OK` tanto de `lk2nd` (343 KB) como de rootfs (2,0 GB).
- **Resolución de incidencia técnica (documentable en Memoria):** `fastboot.exe` de 32 bits en Windows devolvió `std::bad_alloc` al intentar flashear la imagen raw de 2,0 GB. Se implementó un conversor propio a *Android Sparse Image v1.0* con verificación SHA-256 bit a bit (reducción a 1,24 GB en 4.326 chunks) y flasheo limpio en 5 bloques con `-S 256M` (`132,5 s`, `OKAY`).
- **Configuración y *hardening*:**
  - Acceso SSH por clave pública `Ed25519`, `PasswordAuthentication no`, `PermitRootLogin no`.
  - Desactivación de interfaz gráfica (`tinydm`) → `multi-user.target` (**207 MB RAM usados / 3.082 MB libres**).
  - Enmascaramiento de `sleep.target` y `suspend.target` para servicio 24/7.
  - Red Wi-Fi persistente (2,4 GHz, ahorro de energía desactivado) con reserva DHCP fija en router.
  - Verificación en vivo de *raw sockets* (`AF_PACKET` + `tcpdump` en `wlan0`: 3 paquetes capturados, 0 perdidos).
  - Verificación de telemetría de batería SAI (`/sys/class/power_supply/qcom-battery`) y módulos USB-Serial del kernel 7.0.9 (`cdc_acm`, `cp210x`, `ftdi_sio`).

## Fase 2 — Entorno Rust, Compilación Cruzada ARM64 y Servicio `systemd`
- **Toolchain en WSL2 Ubuntu 26.04:** Rust `1.100.1`, target `aarch64-unknown-linux-musl`, Zig `0.13.0` (compilador C cruzado para `libsqlite3-sys`) y enlazador nativo `rust-lld` (conservando `--fix-cortex-a53-843419` para Snapdragon 625).
- **Tests unitarios:** `3 passed; 0 failed` (`telemetry::tests`).
- **Artefacto generado:** binario estático `ELF 64-bit LSB executable, ARM aarch64, statically linked, stripped` de **2,6 MB**.
- **Despliegue endurecido en `mini-siem`:**
  - Servicio `mini-siem.service` corriendo bajo usuario de sistema sin privilegios `minisiem` con `CAP_NET_RAW` y `CAP_NET_ADMIN`, `ProtectSystem=strict` y `MemoryMax=64M`.
  - Firewall `nftables` (`60_mini_siem.nft`): apertura selectiva de `8080/tcp` (API/HUD) y `5353/udp` (mDNS `mini-siem.local`).
  - **Resultados reales de `/api/health` por Wi-Fi:**
    - `status: "ok"`, `db_ok: true`, `events_count: 1` (SQLite WAL + migración automática).
    - `process_rss_kb: 2908` (**2,84 MB RSS**; cgroup `MemoryCurrent: 1,19 MB`, `MemoryPeak: 2,58 MB`, CPU arranque `48 ms`).
    - `ups_battery`: `Charging`, `56 %`, `3970 mV`, `249 mA`.
    - Latencia HTTP mínima por Wi-Fi: **12,26 ms**.
