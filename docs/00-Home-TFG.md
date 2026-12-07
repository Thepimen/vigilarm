---
title: VigilARM — Centro de Control del TFG
tags: [tfg, vigilarm, home, siem, rust, linux, arduino]
status: en-progreso
fase_actual: Fase 2 completada
---

# VigilARM — Mini-SIEM Doméstico Híbrido (*Local-First*)

![VigilARM Banner](assets/vigilarm-banner.jpg)

> [!IMPORTANT] Objetivo del TFG
> Construir un **Mini-SIEM doméstico híbrido (físico + digital)**, 100 % privado, sin nube ni cuotas mensuales y de coste casi nulo, reutilizando un **Xiaomi Mi A1 (2017)** como servidor autónomo Linux ARM64 con batería integrada a modo de SAI, conectado a sensores/actuadores físicos con **Arduino** y gobernado por un backend ultrarrápido en **Rust** con interfaz **HUD táctico 2D/isométrico**.

---

## Estado de Fases

| Fase | Descripción | Estado |
|---|---|---|
| **Fase 1** | Transformar Xiaomi Mi A1 en servidor Linux *headless* (`postmarketOS v26.06`, kernel `7.0.9`, SSH `Ed25519`, *raw sockets*, Wi-Fi + IP fija) | ✅ Completada y verificada |
| **Fase 2** | Entorno Rust + compilación cruzada `aarch64-unknown-linux-musl` + servicio `systemd` endurecido + `/api/health` + benchmark RAM (**1,7–2,8 MB**) | ✅ Completada y verificada |
| **Fase 3** | Módulo de Ciberseguridad Digital (auditoría LAN, detección MAC desconocidas, detección de *port scans*, cadena hash SHA-256, WebSockets) | ⏳ Siguiente |
| **Fase 4** | Capa Física (Arduino/ESP sensores + actuadores + protocolo firmado HMAC + correlación híbrida físico-digital) | ⬜ Pendiente |
| **Fase 5** | Interfaz HUD Táctico 2D/Isométrico (SPA React + TypeScript, WCAG 2.1 AA, acceso móvil offline) | ⬜ Pendiente |
| **Fase 6** | Benchmarks reproducibles, pruebas de concurrencia/seguridad, memoria PDF y ensayo de defensa | ⬜ Pendiente |

---

## Mapa de la Bóveda (Obsidian / GitHub)

### 1. Arquitectura y Decisiones Técnicas (ADRs — 35 % Bloque A)
- [ADR-001: Servidor Linux en Android Reciclado](01-Arquitectura-y-ADRs/ADR-001-Servidor-Linux-en-Android-Reciclado.md)
- [ADR-002: Backend Rust, Cross-Compilation ARM64 musl y Hardening systemd](01-Arquitectura-y-ADRs/ADR-002-Backend-Rust-CrossCompile-ARM64.md)
- [Diagrama de Arquitectura y Modelo de Amenazas](01-Arquitectura-y-ADRs/Diagrama-Arquitectura.md)

### 2. Módulos Técnicos (2.º DAM)
- [Mapa de Evidencias Técnicas (AD, PSP, DI, PMDM, SGE)](02-Modulos-Tecnicos/Mapa-Modulos-Tecnicos.md)

### 3. Módulos Transversales
- [Sostenibilidad, ODS y Mediciones Antes/Después](03-Modulos-Transversales/Sostenibilidad.md)
- [IPE II (Modelo de Negocio, Presupuesto, DAFO) y Digitalización](03-Modulos-Transversales/IPE-y-Digitalizacion.md)
- [English: Executive Summary & Bilingual Technical Glossary](03-Modulos-Transversales/English/Glossary-and-Executive-Summary.md)

### 4. Bitácora y Defensa
- [Bitácora Técnica — Fases 1 y 2](04-Bitacora-Fases/Bitacora-Fases-1-y-2.md)
- [Guion de Defensa Oral y Checklist de Demostración](05-Defensa-y-Memoria/Guion-Defensa-y-Checklist.md)
