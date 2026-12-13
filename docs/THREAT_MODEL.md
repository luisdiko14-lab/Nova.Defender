# Threat Model

## Assets
- User files and application data.
- Security policy, allow/deny rules, and quarantine contents.
- Integrity of the service, UI, update channel, and audit history.
- Availability and correctness of network controls.

## Trust boundaries
1. Unprivileged UI to privileged Windows service over a local named pipe.
2. Service to filesystem, process, Windows Filtering Platform / Windows Firewall APIs.
3. Updater to release metadata and signed binaries.
4. Scanner to untrusted file contents and filesystem paths.

## Threats and mitigations
- Malicious local process sends crafted IPC: strict pipe DACL, caller-token checks, bounded messages, typed commands, schema validation, rate limits.
- Standard user attempts to stop protection: restrictive service DACL; administrative recovery remains possible.
- Path traversal or symlink tricks during quarantine: canonicalize paths, reject reparse-point escapes, use a private ACL-protected quarantine directory, verify file identity before move.
- False positive: detections are labeled by confidence and evidence; heuristic results are not called confirmed malware; allow-list and restore workflow.
- Malicious update: signed manifest, pinned signing identity, HTTPS transport, rollback protection and staged update.
- Log tampering: append-only intent, restrictive ACLs, integrity chaining planned; local administrators remain able to alter local data.
- Resource exhaustion: file-size limits, bounded queues, cancellation and scan budgets.
- Firewall lockout: preview changes, require confirmation, preserve a recovery path and audit all modifications.
- Emergency lockdown misuse: explicit confirmation, clear scope, timed recovery option, and audit record.

## Out of scope
- Kernel-level rootkit detection.
- Guaranteed prevention against a malicious local administrator, compromised kernel, or physical attacker.
- Claiming antivirus-grade detection without a maintained, tested signature intelligence source.
