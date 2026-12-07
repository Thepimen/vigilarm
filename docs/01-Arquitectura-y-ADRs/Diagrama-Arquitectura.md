---
title: Diagrama de Arquitectura y Modelo de Amenazas — VigilARM
tags: [arquitectura, mermaid, seguridad, threat-model]
---

# Arquitectura General de VigilARM

## Vista de Componentes (Híbrida Física + Digital)

```mermaid
flowchart LR
    subgraph Physical["Capa Física (Arduino / Sensores)"]
        S1["Sensores: PIR / Puerta / Vibración / RFID"]
        A1["Actuadores: LEDs / Zumbador / Servo"]
        MCU["Microcontrolador Arduino"]
        S1 --> MCU
        MCU --> A1
    end

    subgraph Server["Servidor Autónomo ARM64 (Xiaomi Mi A1 · postmarketOS Linux 7.0.9)"]
        direction TB
        UPS["Batería 3080 mAh (SAI Integrado)<br/>/sys/class/power_supply"]
        NET["Monitor de Red (AF_PACKET / ARP / Port Scan)"]
        SER["Bridge Serie / IoT (HMAC-SHA256)"]
        CORR["Motor de Correlación Híbrida (Tokio)"]
        DB[("SQLite WAL<br/>Cadena Hash SHA-256")]
        API["Axum REST API + WebSockets (:8080)"]

        NET --> CORR
        SER --> CORR
        UPS --> API
        CORR --> DB
        CORR --> API
        API --> DB
    end

    subgraph Clients["Clientes de Monitorización (LAN Local-First)"]
        HUD["HUD Táctico 2D/Isométrico<br/>SPA React + TypeScript"]
        MOB["Móvil Diario<br/>Cliente Móvil + Caché Offline"]
    end

    MCU <-->|"USB OTG / Serie firmado"| SER
    LAN["Red Local Doméstica (Wi-Fi / LAN)"] <--> NET
    API <-->|"HTTP / WebSockets"| HUD
    API <-->|"HTTP / WebSockets"| MOB
```

## Flujo de Correlación en Tiempo Real

```mermaid
sequenceDiagram
    participant Attacker as Equipo en LAN / Intruso Físico
    participant Sensor as Arduino / Monitor Red
    participant Engine as VigilARM Core (Rust)
    participant DB as SQLite WAL
    participant HUD as HUD Táctico + Móvil

    Attacker->>Sensor: Escaneo de puertos (nmap) o activación PIR
    Sensor->>Engine: Evento normalizado (timestamp + firma/origen)
    Engine->>Engine: Evalúa reglas de correlación + severidad
    Engine->>DB: INSERT evento con prev_hash y event_hash (SHA-256)
    Engine-->>HUD: Push instantáneo vía WebSocket (< 50 ms)
    opt Alerta Crítica y Sistema Armado
        Engine->>Sensor: Comando actuador (alarma / LED rojo)
    end
```

## Modelo de Amenazas Resumido (Seguridad Defensiva)

| Activo protegido | Amenaza potencial | Control implementado en VigilARM |
|---|---|---|
| Acceso administrativo al servidor | Fuerza bruta SSH sobre la LAN | `PasswordAuthentication no`, `PermitRootLogin no`, autenticación exclusiva por clave `Ed25519`, firewall `nftables` con política `drop`. |
| Proceso del backend SIEM | Escalada de privilegios ante un fallo | Usuario no-root `minisiem`, `NoNewPrivileges=yes`, `ProtectSystem=strict`, capacidades acotadas a `CAP_NET_RAW` + `CAP_NET_ADMIN`, seguridad de memoria de Rust. |
| Integridad de evidencias/logs | Manipulación silenciosa de registros SQLite | Cadena criptográfica de hashes SHA-256 (`prev_hash` → `event_hash`) verificable mediante endpoint/comando de auditoría. |
| Comunicación con nodo físico | Inyección o suplantación de mensajes de sensores | Autenticación de tramas con firma HMAC + validación estricta de esquema en backend. |
| Disponibilidad ante corte eléctrico | Sabotaje cortando el suministro eléctrico | Batería integrada del Xiaomi Mi A1 actuando como SAI nativo + alerta automática al pasar `status` de `Charging` a `Discharging`. |
