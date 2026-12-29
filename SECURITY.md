# Security Policy

Viraz currently contains only a diagnostic bootstrap CLI and transport-framing primitives; it does not yet ship a production assistant runtime. Nodecode sessions and host operations remain disabled until the required platform isolation proof passes on the relevant operating system.

## Reporting a vulnerability

Please do not publish exploitable details in a public issue. Use GitHub's private vulnerability reporting for this repository where available. Include affected commit/version, platform, reproduction steps, impact, and relevant logs with secrets removed.

## Security invariants

- Nodecode Core has no assumed built-in sandbox. A separate process is not sufficient isolation.
- Nodecode, Cells, Skills, model output, files, transcripts, and remote content are untrusted.
- Rust policy and a narrow broker are the only intended route to host capabilities.
- OS enforcement must prevent direct access that bypasses the broker.
- Isolation must be independently tested on Windows, Linux, and macOS.
- If isolation, approval, or broker health is unavailable, deny host operations.

See the [detailed security specification](spec/SECURITY.md).
