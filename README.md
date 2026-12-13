# NOVA SHIELD

**Your devices. Your security. Your control.**

NOVA SHIELD is a Windows-only, local-first endpoint security suite built around a shared Rust security core, a least-privilege Windows service, and a Liquid Glass desktop interface.

> **Development status:** foundational workspace and initial scanner primitives are being built. This is not yet a complete antivirus product and must not be relied on as your only security control.

## Planned executables
- `Nova.Defender.exe` — desktop security center.
- `novadefenderbackground.exe` — user-session background and tray host.
- `novadefenderservices.exe` — privileged Windows service.

## Features
- Real-time file and process monitoring.
- Deep scans of selected files, folders, Downloads, and removable drives.
- Firewall and network connection center.
- Heuristic threat and potentially-unwanted-app indicators.
- Application permission and startup review.
- Security history, scan reports, and recoverable quarantine.
- Confirmed emergency lockdown with audit history.

Features are delivered milestone by milestone. Detection results are evidence-based indicators, not a guarantee that a file is safe or malicious.

## Architecture
See [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) and [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md).

## Build
Requires stable Rust and the Windows target toolchain.

```powershell
cargo test --workspace
cargo build --release --workspace
```

## Privacy and safety
No telemetry is sent. Destructive or disruptive actions require confirmation and are logged. The service will use Windows service permissions to resist ordinary-user tampering, but administrators and Windows recovery tools retain the ability to stop and uninstall it. NOVA SHIELD does not hide itself or interfere with Task Manager.

## License
MIT. See [LICENSE](LICENSE).
