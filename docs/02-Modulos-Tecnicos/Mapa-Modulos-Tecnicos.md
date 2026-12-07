---
title: Mapa de Módulos Técnicos (2.º DAM) — VigilARM
tags: [modulos, ad, psp, di, pmdm, sge, er-diagram]
---

# Alineación de VigilARM con los Módulos Técnicos de 2.º DAM

Inspirado en la rúbrica de proyectos del Instituto Nebrija, cada área técnica del TFG aporta evidencias claras, reproducibles y demostrables en directo.

---

## 1. Acceso a Datos (AD)
- **Persistencia:** SQLite embebido en modo **WAL** con `sqlx` (`migrations/0001_init.sql`), transacciones atómicas y carga inicial reproducible desde `data/`.
- **Integridad verificable:** cadena de hashes SHA-256 sobre la tabla `events` (`prev_hash`, `event_hash`) y validación de entradas antes de persistir.
- **Modelo Entidad-Relación inicial:**

```mermaid
erDiagram
    EVENTS {
        INTEGER id PK
        TEXT timestamp
        TEXT source
        TEXT severity
        TEXT category
        TEXT zone
        TEXT summary
        TEXT payload
        TEXT prev_hash
        TEXT event_hash
    }
    NETWORK_ASSETS {
        TEXT mac PK
        TEXT ip
        TEXT hostname
        TEXT vendor
        INTEGER trusted
        TEXT first_seen
        TEXT last_seen
    }
    SENSOR_ZONES {
        TEXT zone_id PK
        TEXT name
        TEXT sensor_type
        INTEGER armed
        TEXT state
        TEXT updated_at
    }
    SENSOR_ZONES ||--o{ EVENTS : "genera (zone)"
    NETWORK_ASSETS ||--o{ EVENTS : "asociado en payload"
```

## 2. Programación de Servicios y Procesos (PSP)
- **Servicio HTTP/REST + WebSockets:** `axum` sobre runtime asíncrono multi-hilo `tokio`.
- **Concurrencia segura:** múltiples tareas concurrentes (API HTTP, emisor WebSockets `tokio::sync::broadcast`, monitor pasivo/activo de red, lector serie Arduino y vigilante de batería SAI) compartiendo estado protegido sin *race conditions*, respaldado por **tests reproducibles de concurrencia**.
- **Proceso hijo controlado:** ejecución supervisada de herramientas del sistema o generador de informe forense (`tokio::process::Command`) con control de salida, *timeout* y código de retorno.

## 3. Desarrollo de Interfaces (DI)
- **HUD Táctico 2D/Isométrico:** SPA modular en **React + TypeScript** con estética inspirada en mapas tácticos (*Watch Dogs* / *Rainbow Six*), cumpliendo accesibilidad **WCAG 2.1 AA** (contraste, navegación por teclado y semántica ARIA).
- **Analítica y exportación:** gráficos en vivo de alertas por severidad/origen, mapa interactivo de zonas físicas iluminándose en tiempo real y exportación de informes en **CSV/JSON**.

## 4. Programación Multimedia y Dispositivos Móviles (PMDM)
- **Acceso desde el móvil diario:** cliente móvil (PWA instalable / app Android ligera) conectado a la misma API REST y WebSockets de `mini-siem`, con estados explícitos de carga/error y **caché local offline** para consultar el último estado del hogar sin conexión.

## 5. Sistemas de Gestión Empresarial (SGE)
- **Gestión de activos e incidentes:** inventario de dispositivos de red (confiables vs desconocidos) y zonas físicas con criticidad.
- **Reglas de negocio de correlación:** por ejemplo, detección de MAC desconocida + salto de sensor de movimiento con sistema armado → escalado automático a **CRITICAL** y disparo de actuador físico.
- **Flujo operativo (BPMN resumido):**

```mermaid
flowchart LR
    A["Recepción de evento<br/>(Red o Sensor)"] --> B{"¿Validación y firma OK?"}
    B -- No --> C["Descartar + registrar<br/>anomalía de integridad"]
    B -- Sí --> D["Persistir en SQLite WAL<br/>con hash encadenado"]
    D --> E{"¿Regla de correlación<br/>o severidad >= HIGH?"}
    E -- No --> F["Emitir actualización<br/>normal al HUD (WS)"]
    E -- Sí --> G["Disparar alerta táctica<br/>+ Actuador Arduino"]
```
