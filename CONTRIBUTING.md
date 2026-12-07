# Contributing & Git Workflow

VigilARM follows a structured branching and commit strategy suitable for production software engineering and academic evaluation.

## Branching Strategy

| Branch | Purpose |
|---|---|
| `main` | Stable, verified milestones and tagged releases (`v0.1.0`, `v0.2.0`, …) |
| `develop` | Active integration branch for completed features |
| `feat/cyber-monitor` | Phase 3 — LAN auditing, `AF_PACKET` port-scan detector, SHA-256 log chain, WebSockets |
| `feat/arduino-bridge` | Phase 4 — Arduino firmware, HMAC-signed serial bridge, hybrid correlation engine |
| `feat/tactical-hud` | Phase 5 — 2D/isometric Tactical HUD SPA (React + TypeScript) & mobile companion |
| `docs/obsidian-tfg` | Obsidian Vault notes, ADRs, sustainability metrics, and thesis documentation |

## Commit Convention

We follow [Conventional Commits](https://www.conventionalcommits.org/):

- `feat(backend): add AF_PACKET port scan detector`
- `fix(deploy): resolve target hostname dynamically from ssh config`
- `docs(adr): document Rust ARM64 musl cross-compilation`
- `test(concurrency): add race-condition verification test`
- `chore(ci): add GitHub Actions workflow for Rust backend`

## Running Checks Before Pushing

```bash
cd backend
cargo fmt --check
cargo test
```
