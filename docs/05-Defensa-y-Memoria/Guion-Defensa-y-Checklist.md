---
title: Guion de Defensa Oral y Checklist de Demostración — VigilARM
tags: [defensa, demo, tribunal, checklist]
---

# Guion de Defensa Técnica (20 min + 5 min preguntas)

## Estructura recomendada de tiempos

| Bloque | Duración | Contenido clave |
|---|---|---|
| **1. Problema y propuesta de valor** | 3 min | Privacidad vs nube comercial, cuotas mensuales, *e-waste* y concepto *VigilARM* (*Vigil*ancia + *ARM*64 reciclado + *ARM*ado físico). |
| **2. Arquitectura y decisiones técnicas** | 4 min | Por qué Opción 3 (`postmarketOS` Linux 7.0.9 vs Android/Termux/chroot), Rust + `musl` estático (2,6 MB), hardening `systemd` (`CAP_NET_RAW` sin `root`). |
| **3. Demostración en directo (4 pruebas)** | 8 min | ① Sensor físico Arduino → HUD + actuador · ② Escaneo de puertos real (`nmap`) desde el portátil → alerta instantánea + hash SHA-256 · ③ Desenchufar cargador del Mi A1 → sigue vivo en modo SAI (`Discharging`) · ④ Consulta desde móvil diario (offline/online). |
| **4. Rigor técnico, benchmarks y sostenibilidad** | 3 min | Tabla real antes/después (RAM 1.300 MB → 207 MB + Rust 2,84 MB, consumo ~1 W), prueba de concurrencia y ODS 9/12/13/16. |
| **5. Bloque en inglés y cierre** | 2 min | *Executive Summary* + conclusiones y evolución futura (ESP32 mTLS, reglas YAML, exportación SIEM estándar). |

## Checklist pre-defensa (día D)
- [ ] Batería del Xiaomi Mi A1 cargada > 85 % antes de entrar al aula.
- [ ] Punto de acceso Wi-Fi / hotspot de pruebas configurado y `mini-siem.local` verificado.
- [ ] `systemctl status mini-siem` en `active (running)` y prueba previa de `GET /api/health`.
- [ ] Cableado de Arduino revisado y secuencia de armado/desarmado probada.
- [ ] Script de escaneo defensivo (`nmap` apuntando únicamente a la IP local de `mini-siem`) listo.
- [ ] Plan B: capturas y vídeo breve grabado de cada demo por si fallara la red del aula.
