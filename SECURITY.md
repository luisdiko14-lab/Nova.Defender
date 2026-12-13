# Security Policy

## Reporting a vulnerability
Please do not publish exploitable details in a public issue. Use GitHub's private vulnerability reporting feature for this repository when available. Include affected version, Windows version, reproduction steps, impact, and any relevant logs with personal data removed.

## Supported versions
Security fixes target the latest published release and the current default branch.

## Security commitments
- No telemetry or analytics unless the user explicitly opts in.
- UI runs without elevation; the service performs only narrowly authorized privileged operations.
- Quarantine, firewall modifications, and emergency lockdown require explicit confirmation and are audited.
- Updates must be signature-verified before installation.
- No hidden persistence, anti-Task-Manager behavior, or unremovable service. Administrators must retain recovery and uninstall control.

## Safe testing
Use the EICAR test string only in an isolated test file. Do not test with live malware on production systems.
