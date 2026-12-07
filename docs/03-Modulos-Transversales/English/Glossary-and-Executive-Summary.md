---
title: Executive Summary & Bilingual Technical Glossary (EN–ES)
tags: [english, glossary, executive-summary, tfg]
---

# Executive Summary (EN)

**VigilARM** is a privacy-first, zero-subscription **Hybrid Physical + Digital Home Mini-SIEM** designed to run autonomously on a repurposed Android smartphone (**Xiaomi Mi A1**, Qualcomm Snapdragon 625 ARM64). Instead of discarding aging mobile hardware as e-waste or relying on cloud-bound commercial security systems, VigilARM replaces Android with a headless mainline Linux distribution (**postmarketOS v26.06**, Linux kernel `7.0.9`), leveraging the phone's built-in 3080 mAh battery as a native Uninterruptible Power Supply (UPS).

At the core of the platform lies a statically linked **Rust** backend (`tokio`, `axum`, `sqlx` + SQLite WAL) cross-compiled from a workstation to `aarch64-unknown-linux-musl`. In production on the recycled device, the compiled server binary weighs **2.6 MB**, starts in **48 ms**, and consumes under **3 MB of resident memory** while operating under strict `systemd` least-privilege isolation (`CAP_NET_RAW`/`CAP_NET_ADMIN` without running as `root`).

VigilARM correlates physical sensor telemetry from an **Arduino** node (motion, entry, vibration, RFID arming/disarming, and immediate physical actuators) with defensive local network monitoring (unknown MAC discovery, port-scan detection, and tamper-evident SHA-256 event hash chaining). Real-time alerts and hardware health metrics are streamed via WebSockets to an interactive 2D/isometric **Tactical HUD** accessible from both desktop browsers and mobile devices on the local network.

---

# Bilingual Technical Glossary (EN – ES)

| # | English Term | Spanish Translation | Technical Meaning in VigilARM |
|---|---|---|---|
| 1 | **SIEM** | Gestión de Información y Eventos de Seguridad | Sistema centralizado que recopila, correlaciona y alerta sobre eventos de seguridad. |
| 2 | **Local-First** | Prioridad local | Arquitectura donde los datos se procesan y almacenan localmente sin depender de la nube. |
| 3 | **E-waste** | Basura electrónica | Residuos de aparatos eléctricos y electrónicos reducidos al reciclar el Xiaomi Mi A1. |
| 4 | **Bootloader** | Gestor de arranque | Programa de bajo nivel que inicializa el hardware y carga el kernel del sistema operativo. |
| 5 | **Secondary Bootloader (`lk2nd`)** | Gestor de arranque secundario | Cargador intermedio basado en Little Kernel que permite arrancar Linux mainline en Qualcomm. |
| 6 | **Mainline Kernel** | Kernel principal (upstream) | Núcleo oficial mantenido por la comunidad Linux frente a kernels antiguos de fabricantes Android. |
| 7 | **Headless Server** | Servidor sin entorno gráfico | Sistema operativo configurado para operar solo por red/SSH sin interfaz de escritorio. |
| 8 | **Cross-Compilation** | Compilación cruzada | Compilar binarios para una arquitectura destino (ARM64) desde otra arquitectura anfitriona (x86_64). |
| 9 | **Static Linking (`musl`)** | Enlazado estático | Empaquetar el binario con todas sus librerías base para ejecutarse sin dependencias externas. |
| 10 | **Raw Socket (`AF_PACKET`)** | Socket en crudo | Interfaz de red a nivel de enlace que permite capturar y auditar paquetes reales en la LAN. |
| 11 | **Least Privilege** | Principio de mínimo privilegio | Ejecutar servicios con los permisos mínimos indispensables (`minisiem` + `CAP_NET_RAW`). |
| 12 | **Hardening** | Endurecimiento | Conjunto de medidas que reducen la superficie de ataque (SSH por clave, firewall `drop`, sandbox `systemd`). |
| 13 | **UPS (Uninterruptible Power Supply)** | SAI (Sistema de Alimentación Ininterrumpida) | Respaldo energético ante apagones; en VigilARM lo aporta la batería interna del móvil. |
| 14 | **WAL (Write-Ahead Logging)** | Registro previo a escritura | Modo de SQLite que permite lecturas concurrentes sin bloquear escrituras de eventos. |
| 15 | **Hash Chaining (SHA-256)** | Encadenamiento de hashes | Técnica de integridad en la que cada registro incluye el hash del anterior para detectar manipulaciones. |
| 16 | **HMAC** | Código de autenticación de mensajes con hash | Firma criptográfica simétrica para autenticar tramas entre Arduino y el servidor Rust. |
| 17 | **Port Scan** | Escaneo de puertos | Sondeo sistemático de puertos TCP/UDP en un equipo para descubrir servicios expuestos. |
| 18 | **ARP / MAC Spoofing** | Suplantación ARP / MAC | Técnica de ataque en red local que falsifica direcciones físicas o asociaciones IP-MAC. |
| 19 | **Event Correlation** | Correlación de eventos | Cruce automático de múltiples señales (físicas + digitales) para detectar amenazas reales. |
| 20 | **WebSocket** | WebSocket | Protocolo bidireccional persistente sobre TCP para emitir alertas en tiempo real al HUD. |
| 21 | **Latency** | Latencia | Tiempo transcurrido desde que ocurre un evento hasta que se procesa o visualiza. |
| 22 | **RSS (Resident Set Size)** | Memoria residente | Memoria RAM física realmente ocupada por un proceso en ejecución. |
| 23 | **Concurrency** | Concurrencia | Capacidad de gestionar múltiples tareas simultáneas de forma segura y sin condiciones de carrera. |
| 24 | **Race Condition** | Condición de carrera | Fallo cuando dos hilos modifican un recurso compartido sin sincronización adecuada. |
| 25 | **DHCP Reservation** | Reserva DHCP | Asignación de una dirección IP fija a una dirección MAC concreta desde el router. |
| 26 | **mDNS (Multicast DNS)** | DNS Multicast (`.local`) | Resolución automática de nombres locales (`mini-siem.local`) sin servidor DNS central. |
| 27 | **USB OTG (On-The-Go)** | USB Host en móvil | Capacidad de un smartphone para actuar como anfitrión USB y comunicarse con periféricos como Arduino. |
| 28 | **Firewall (`nftables`)** | Cortafuegos de kernel Linux | Subsistema moderno de filtrado de paquetes que bloquea tráfico entrante no autorizado. |
| 29 | **Tactical HUD** | Interfaz visual táctica | Panel gráfico en tiempo real que representa espacialmente zonas, sensores y alertas. |
| 30 | **WCAG 2.1 AA** | Pautas de accesibilidad web | Estándar internacional de contraste, foco de teclado y semántica ARIA para interfaces inclusivas. |
| 31 | **Threat Model** | Modelo de amenazas | Análisis estructurado de activos, posibles atacantes y contramedidas implementadas. |
| 32 | **Sparse Image** | Imagen dispersa | Formato comprimido de partición Android que omite bloques vacíos para flasheo rápido y seguro. |
