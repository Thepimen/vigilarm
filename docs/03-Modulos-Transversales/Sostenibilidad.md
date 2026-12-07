---
title: Sostenibilidad, ODS y Mediciones Reproducibles — VigilARM
tags: [sostenibilidad, ods, e-waste, benchmarks, green-software]
---

# Informe de Sostenibilidad Aplicada — VigilARM

## 1. Relación con los Objetivos de Desarrollo Sostenible (ODS)

| ODS | Relación directa con VigilARM |
|---|---|
| **ODS 9 · Industria, innovación e infraestructura** | Construye una infraestructura doméstica de ciberseguridad resiliente (*local-first* + SAI integrado) usando software libre y compilación eficiente. |
| **ODS 12 · Producción y consumo responsables** | **Economía circular directa contra la basura electrónica (*e-waste*):** recupera un **Xiaomi Mi A1 (2017)** funcional y lo actualiza de Android 9 abandonado a **Linux 7.0.9 mainline**, extendiendo años su vida útil. |
| **ODS 13 · Acción por el clima** | Reduce drásticamente el consumo energético 24/7 (~1–2 W en SoC ARM Snapdragon 625 frente a ~40–60 W de un PC o servidor doméstico x86 tradicional, evitando > 350 kWh/año). |
| **ODS 16 · Paz, justicia e instituciones sólidas** | Garantiza soberanía digital y privacidad doméstica real: cero telemetría en la nube de terceros, cero dependencia de servidores propietarios. |

## 2. Mediciones Reproducibles Antes / Después (Hardware Real)

### Mejora 1: Sustitución de Android 9 + Escritorio gráfico por `postmarketOS` *headless* (`multi-user.target`)

| Escenario medido en Xiaomi Mi A1 (`tissot`, 3,55 GB RAM) | RAM usada | RAM disponible | Reducción vs Android |
|---|---|---|---|
| Android 9 Pie stock (referencia base) | ~1.300 MB | ~2.250 MB | — |
| `postmarketOS v26.06` con interfaz gráfica Sxmo (`tinydm`) | 342 MB | 2.864 MB | **-73,7 %** |
| `postmarketOS v26.06` en modo servidor *headless* (`multi-user.target`) | **207 MB** | **3.082 MB** | **-84,1 %** |

### Mejora 2: Backend nativo en Rust estático (`aarch64-unknown-linux-musl`, LTO + `strip`) vs stacks interpretados/JVM

| Métrica | Referencia típica JVM / Python | VigilARM (Rust `release` medido) |
|---|---|---|
| Memoria residente (`VmRSS` / `MemoryCurrent`) | 80 – 250 MB | **2,84 MB RSS** (`1,19 MB` cgroup actual, `2,58 MB` pico) |
| Tamaño del artefacto desplegado | 50 – 180 MB (runtime + deps) | **2,6 MB** binario estático único |
| Tiempo de CPU en arranque (`systemd`) | 1.500 – 4.000 ms | **48 ms** |
| Consumo eléctrico observado en carga (`/sys/class/power_supply`) | 40 – 60 W (PC x86) | **~1,0 W** (`3.97 V × 0.249 A` medidos en batería) |

*(Se ampliará con comparativas antes/después de WebSockets vs polling HTTP y paginación de `/api/events` en las Fases 3–5).*

## 3. Decálogo de Software Sostenible aplicado en VigilARM
1. **Hardware reciclado primero:** aprovechar dispositivos ARM existentes antes de adquirir hardware nuevo.
2. **Compilación cruzada externa:** compilar en el equipo de desarrollo para no desperdiciar energía ni degradar la eMMC/batería del nodo embebido.
3. **Cero procesos gráficos en servidores:** modo *headless* (`multi-user.target`) por defecto.
4. **Código nativo sin *garbage collector*:** Rust con LTO y `strip` para minimizar ciclos de CPU y RAM.
5. **Comunicación basada en eventos (*push*):** WebSockets en vez de *polling* HTTP constante.
6. **Lectura directa del kernel (`/proc`, `/sys`):** evitar lanzar subprocesos periódicos innecesarios.
7. **Persistencia ligera local (SQLite WAL):** sin motores de bases de datos pesados en segundo plano.
8. **Paginación y límites de consulta estrictos:** reducir transferencia de datos por Wi-Fi.
9. **Arquitectura *local-first*:** evitar tráfico constante hacia nubes externas.
10. **Resiliencia energética integrada:** aprovechar la batería del móvil como SAI sin hardware duplicado.
