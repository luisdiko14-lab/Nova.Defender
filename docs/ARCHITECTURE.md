# NOVA SHIELD Architecture

## Product boundary
NOVA SHIELD is a Windows endpoint-security application. The UI is an unprivileged desktop process; privileged operations are performed by a narrowly scoped Windows service. The shared Rust core contains deterministic scanning, hashing, detection primitives, quarantine records, and policy types.

## Processes
- `Nova.Defender.exe`: interactive desktop UI; normal user token.
- `novadefenderbackground.exe`: per-user background host and notification/tray integration.
- `novadefenderservices.exe`: Windows Service Control Manager-hosted service; least-privilege service identity and restricted service DACL.
- `nova-shield-core`: shared Rust library.

## IPC
Milestone 3 will introduce a local named-pipe protocol. The pipe must use an explicit DACL, authenticate the caller's Windows token, validate message size/schema, reject unknown commands, and authorize every privileged operation independently. Never expose a TCP listener for local control. Sensitive requests carry a request ID and require explicit confirmation in the UI.

## Security boundaries
The UI never receives a general-purpose privileged command shell. The service exposes typed operations only. Scanning is read-only. Quarantine, firewall changes, and lockdown require explicit confirmation and append an audit record. Permanent deletion is not part of the initial product.

## Tamper resistance
The service may be protected from ordinary standard-user stop requests by its Service Control Manager DACL and file permissions. A local administrator and Windows itself must retain the ability to stop, repair, uninstall, or recover it. NOVA SHIELD will not hide processes, block Task Manager, install a kernel driver to resist termination, or make itself impossible to remove.

## Update trust
Release artifacts will be signed before production distribution. The updater must verify a pinned publisher certificate and signed manifest before replacing binaries. Unsigned development builds are clearly marked and must not silently update production installations.
