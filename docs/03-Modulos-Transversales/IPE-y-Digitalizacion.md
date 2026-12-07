---
title: IPE II (Negocio y Viabilidad) y Digitalización — VigilARM
tags: [ipe, digitalizacion, lean-canvas, dafo, presupuesto]
---

# Viabilidad, Mercado (IPE II) y Digitalización — VigilARM

## 1. Problema de mercado y comparativa con alternativas comerciales

| Solución | Coste inicial | Cuota mensual | Privacidad | Resiliencia corte luz | Auditoría de red LAN |
|---|---|---|---|---|---|
| **Verisure / Securitas Direct** | 200 – 500 € | 40 – 60 €/mes | Nube propietaria | Sí (SAI propietario) | No |
| **Ring / Arlo / Xiaomi Cloud** | 100 – 250 € | 4 – 15 €/mes | Nube de terceros | Limitada | No |
| **Home Assistant (Raspberry Pi 5 + SAI)** | ~130 – 160 € | 0 € | Local | Requiere HAT/SAI extra | Solo vía add-ons |
| **VigilARM (este TFG)** | **~20 €** (kit Arduino + móvil reciclado 0 €) | **0 €/mes** | **100 % Local-First** | **Sí (batería integrada)** | **Nativa (AF_PACKET / Rust)** |

## 2. Lean Canvas (Resumen)
- **Problema:** Los sistemas domésticos comerciales son caros (cuotas perpetuas), dependen de la nube (riesgo de privacidad) y no protegen la red local frente a intrusiones digitales; paralelamente se desechan millones de smartphones funcionales.
- **Segmento de clientes:** Usuarios técnicos, pequeños comercios/despachos, estudiantes y hogares preocupados por su privacidad y el coste recurrente.
- **Propuesta de valor única:** Mini-SIEM híbrido físico + digital en un smartphone reciclado con Linux real, SAI integrado y coste operativo cero.
- **Ventaja diferencial:** Binario Rust de < 3 MB de RAM, correlación física+digital en tiempo real y reutilización de hardware ya existente.
- **Estructura de costes (prototipo TFG):** Smartphone reciclado (`0 €`) + Kit Arduino y sensores (`~20 €`) + Consumo eléctrico anual 24/7 a ~2 W (`< 3 €/año`).

## 3. Análisis DAFO

| | Positivo | Negativo |
|---|---|---|
| **Interno** | **Fortalezas:** coste casi cero, privacidad 100 % local, consumo mínimo (2,8 MB RAM), SAI integrado, arquitectura abierta y auditable. | **Debilidades:** sin soporte de cámara nativa en mainline Linux para `tissot`; requiere conocimientos técnicos para el flasheo inicial. |
| **Externo** | **Oportunidades:** auge del *local-first*, regulaciones de privacidad (RGPD), conciencia contra el *e-waste* y demanda de ciberseguridad doméstica/PyME. | **Amenazas:** ecosistemas cerrados de grandes fabricantes, posibles cambios de hardware en futuros modelos de smartphones con bootloader bloqueado. |

## 4. Digitalización y Flujo de Datos (*Local-First*)
- **Tecnologías habilitadoras:** *Edge Computing* en ARM64 reciclado, IoT/Arduino, Ciberseguridad defensiva (*raw sockets*, SSH `Ed25519`, `nftables`, hashes SHA-256), APIs REST/WebSockets y visualización táctica en tiempo real.
- **Privacidad y ética (RGPD):** Ningún dato de sensores, MACs ni eventos sale de la red local del hogar. En pruebas y defensa se utilizan únicamente datos sintéticos y auditorías defensivas sobre la propia red controlada del entorno de pruebas.
