# Security Policy & Responsible Use

## Defensive-Only Scope

**VigilARM** is an academic, defensive, *local-first* Mini-SIEM designed strictly to monitor and protect the owner's own local network and physical environment.

- Do **not** run network scans or intrusion tests against third-party networks or devices without explicit authorization.
- Never commit secrets, passwords, SSH private keys, Wi-Fi credentials, router keys, or real personal data to this repository.

## Implemented Hardening Controls

| Layer | Security Control |
|---|---|
| **OS & SSH** | `PasswordAuthentication no`, `PermitRootLogin no`, `Ed25519` key-only authentication |
| **Network Firewall** | `nftables` default-drop inbound policy; only SSH (`22/tcp`), API/HUD (`8080/tcp`), and mDNS (`5353/udp`) allowed |
| **Service Isolation** | Dedicated non-root system user `minisiem` (`/sbin/nologin`), `NoNewPrivileges=yes`, `ProtectSystem=strict`, `ProtectHome=yes`, `PrivateTmp=yes`, `MemoryMax=64M` |
| **Kernel Capabilities** | Bounded strictly to `CAP_NET_RAW` and `CAP_NET_ADMIN` (never full `root`) |
| **Memory Safety** | Rust statically linked binary (`aarch64-unknown-linux-musl`), eliminating buffer overflows and data races |
| **Audit Integrity** | Tamper-evident SHA-256 hash chaining on stored security events (Phase 3) |

## Reporting a Vulnerability

If you discover a security issue in VigilARM, please open a private security advisory on GitHub or contact the maintainer directly before public disclosure.
