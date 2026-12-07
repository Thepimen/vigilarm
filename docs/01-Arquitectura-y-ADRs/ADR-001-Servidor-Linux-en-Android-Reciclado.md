---
title: ADR-001 — Elección de Sistema Operativo Linux en Smartphone Reciclado
tags: [adr, arquitectura, linux, postmarketos, xiaomi-tissot]
status: aceptado
fecha: 2026-12-07
---

# ADR-001: Transformación del Xiaomi Mi A1 (`tissot`) en Servidor Linux Nativo

## Contexto
El proyecto requiere reutilizar un smartphone Android antiguo (**Xiaomi Mi A1**, codename `xiaomi-tissot`, Qualcomm Snapdragon 625 `MSM8953`, 8× Cortex-A53 ARM64, 4 GB RAM, 64 GB eMMC, USB-C OTG, batería 3080 mAh) como servidor autónomo 24/7 para un Mini-SIEM híbrido con capacidades reales de ciberseguridad a bajo nivel y resistencia ante cortes eléctricos (SAI).

## Alternativas evaluadas

### Nivel 1: Arquitectura base sobre el dispositivo

| Alternativa | Ventajas | Motivo de descarte / aceptación |
|---|---|---|
| **Opción 1 — Binarios por `adb` en `/data/local/tmp`** | Cero modificación del sistema. | **Descartada:** sin persistencia tras reinicios sin root, sin gestor de servicios nativo y acceso restringido al hardware y red. |
| **Opción 2 — Termux sin root (`Termux:API` + `Termux:Boot`)** | Acceso rápido a cámara/batería vía API Android. | **Descartada:** impide abrir *raw sockets* (`AF_PACKET`/`CAP_NET_RAW`), bloquea puertos `< 1024`, y sufre el *Doze* y *Low Memory Killer* de Android. |
| **Opción 3 — Entorno Linux real (ELEGIDA)** | Control del kernel, *raw sockets*, `systemd`, `nftables`, SSH nativo y máximo aprovechamiento de RAM. | **Aceptada:** el dispositivo está 100 % dedicado al TFG y los requisitos de ciberseguridad exigen control real de red y servicios. |

### Nivel 2: `postmarketOS` vs `Root (Magisk) + chroot Linux` para `xiaomi-tissot`

| Criterio técnico | `postmarketOS v26.06` (`qcom-msm8953`, Community) | `Root (Magisk) + chroot Linux` (Android 9 stock) |
|---|---|---|
| **Kernel Linux** | **Linux `7.0.9-msm8953` mainline** (`aarch64`) | Kernel Android **4.9** antiguo (2018–2020) con parches propietarios y SELinux |
| **Wi-Fi** | Operativo (`wlan0`, NetworkManager, ahorro de energía desactivable) | Operativo |
| **Batería / SAI** | Telemetría real en `/sys/class/power_supply/qcom-battery` (`status`, `capacity`, `voltage_now`, `current_now`) | Operativo vía Android |
| **USB OTG + Drivers Arduino** | Host Mode operativo; kernel incluye `cdc_acm`, `cp210x` y `ftdi_sio` como módulos | **Limitación crítica:** el kernel 4.9 stock omite `cdc_acm`, `cp210x` y `ch341` |
| **Cámara** | Sin soporte en mainline (ISP propietario Qualcomm Spectra) | Solo desde espacio Android (no V4L2 nativo en `chroot`) |
| **Consumo base de RAM** | **207 MB** en modo *headless* (`multi-user.target`) | ~1.300 MB (Android completo corriendo detrás) |
| **Riesgo de *brick*** | Bajo y reversible: Android One permite `fastboot oem unlock` nativo y particiones A/B | Bajo, pero exige compilar/flashear kernel custom 4.9 si se necesita serie USB |

## Decisión
Se selecciona **`postmarketOS v26.06` (`qcom-msm8953`)** instalado con bootloader secundario **`lk2nd`** en `boot_a` y sistema raíz en `userdata` (auto-expandido a **50 GB**), desactivando el entorno gráfico (`tinydm`) para operar en modo servidor **100 % *headless*** (`multi-user.target`) con suspensión enmascarada (`sleep.target`/`suspend.target` → `/dev/null`).

## Consecuencias y verificación
- **Positivas:** kernel Linux 7.0.9 moderno, `AF_PACKET` (`SOCK_RAW`) verificado con `tcpdump` (0 paquetes perdidos), `nftables` con política `drop` por defecto, SSH endurecido solo con clave `Ed25519` y **3,08 GB de RAM libres**.
- **Trade-off asumido:** se prescinde de la cámara integrada del Mi A1, que no forma parte del alcance crítico de la defensa (sensores físicos Arduino + auditoría de red + resiliencia SAI).
