# NOVA SHIELD

**Your devices. Your security. Your control.**

NOVA SHIELD is a Windows-only endpoint-security project built around a shared Rust core, a Windows Service Control Manager (SCM) service, and an unprivileged desktop interface.

> **Status: active development, not production-ready.** Do not install this build as your antivirus, disable Microsoft Defender, or rely on it to detect or remove malware. The current scanner is a small prototype with an EICAR test marker only; it is not a commercial malware detection engine.

## Executables

- `Nova.Defender.exe` — desktop security center. It intentionally reports protection as inactive until a verified service connection exists.
- `novadefenderbackground.exe` — reserved for the user-session tray/background host; service IPC and tray controls are not yet implemented.
- `novadefenderservices.exe` — SCM-dispatched Windows service host with start, stop, shutdown and status lifecycle. It does not yet perform endpoint monitoring.

## Implemented today

- Rust workspace and shared core.
- SHA-256 hashing and a bounded single-file scanner.
- EICAR test-marker recognition (test signal only; not broad malware detection).
- Recursive manual scan prototype.
- Confirmation-gated quarantine prototype with JSONL history.
- Windows service dispatcher and SCM lifecycle.
- Desktop dashboard that does not falsely claim protection is enabled.
- Windows CI build/test workflow.
- Fail-closed Authenticode release workflow and production-readiness checklist.

## Not implemented yet

- Authenticated named-pipe IPC and per-operation authorization.
- Service installation/upgrade/uninstall tooling and hardened service ACLs.
- Real-time file and process monitoring.
- Production detection engine, signed detection content and safe archive scanning.
- Hardened quarantine ACLs, restore workflow and tamper-evident audit.
- Windows Firewall integration, network controls and application/startup review.
- Emergency lockdown with recovery and rollback.
- Finished tray host, notifications, service-backed UI and installer.
- Signed updater, external security review and production certification.

## Build

Requires stable Rust and the Windows toolchain.

```powershell
cargo test --workspace --all-targets
cargo build --workspace --release
```

## Production release signing

The tag-triggered signed release workflow requires Actions secrets:

- `WINDOWS_SIGNING_PFX_BASE64`
- `WINDOWS_SIGNING_PFX_PASSWORD`

The workflow fails closed if the certificate is missing and verifies Authenticode signatures before publishing. Never commit signing keys or passwords.

## Security and privacy

No telemetry is sent. The service is not designed to hide itself or resist administrators, Task Manager, or Windows recovery. Service ACL hardening will limit ordinary-user control while preserving administrator recovery. Destructive operations must require explicit confirmation and audit logging.

See [docs/PRODUCTION_READINESS.md](docs/PRODUCTION_READINESS.md), [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md), [docs/THREAT_MODEL.md](docs/THREAT_MODEL.md), and [SECURITY.md](SECURITY.md).

## License

MIT. See [LICENSE](LICENSE).
