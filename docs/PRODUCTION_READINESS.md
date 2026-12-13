# Production Readiness Gates

NOVA SHIELD is not production-ready until every required gate below is implemented, independently tested, and documented. A successful compile is not a security certification.

## Required release gates

- [ ] Windows service lifecycle: install, start, stop, repair, upgrade, rollback, uninstall.
- [ ] Service runs under a least-privilege service identity; restrictive service and executable ACLs.
- [ ] Authenticated local IPC with explicit named-pipe DACL, caller-token validation, bounded messages, typed commands, replay protection, and authorization per operation.
- [ ] Real-time filesystem monitoring with bounded queues, event-loss recovery scans, and safe handling of reparse points.
- [ ] Process monitoring with documented detection coverage and false-positive controls.
- [ ] Scanner with maintained, provenance-tracked detection content; safe archive handling; size/time limits; cancellation; and deterministic test corpus.
- [ ] Quarantine uses private ACLs, atomic moves where possible, file identity checks, restore validation, and audit records.
- [ ] Firewall operations use supported Windows APIs, preview/rollback, confirmation, and recovery path.
- [ ] Network inventory and app/startup review are read-only until a user confirms a specific change.
- [ ] Emergency lockdown is scoped, confirmed, time-bounded or recoverable, and fully audited.
- [ ] Update manifest and packages are signed; updater pins the expected publisher identity and rejects downgrade/tampered packages.
- [ ] Production binaries are Authenticode-signed and timestamped.
- [ ] No telemetry unless explicitly opted in; privacy behavior covered by tests.
- [ ] UI accessibility, keyboard navigation, reduced motion, notification controls, and secure error handling.
- [ ] Installer/uninstaller tested on clean supported Windows versions and upgrade paths.
- [ ] CI includes unit, integration, Windows service/IPC, installer, dependency audit, formatting, lint, and release verification.
- [ ] External security review and staged beta validation completed.

## Signing configuration

The signed-release workflow requires repository Actions secrets:

- `WINDOWS_SIGNING_PFX_BASE64`: base64-encoded Authenticode PFX certificate.
- `WINDOWS_SIGNING_PFX_PASSWORD`: PFX password.

Never commit a certificate, password, private key, or signing token. The workflow deliberately fails closed when signing secrets are missing. A release must not be advertised as signed unless every executable passes SignTool verification.

## Current status

The repository currently contains an initial scanner prototype, a placeholder desktop dashboard, and service/background executable scaffolds. The first CI run is a build/test check only. Those components do not yet provide the complete protection features. Do not deploy this build as endpoint protection or disable Microsoft Defender.
