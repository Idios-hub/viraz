# ADR-0001: Cross-platform host and Nodecode runtime

- **Status:** Accepted direction; platform integration and isolation not yet validated.
- **Date:** 2026-12-17

## Context

Viraz needs voice, desktop, and CLI interfaces while keeping authorization, deterministic host operations, and user data under product control. Reimplementing an agent runtime would duplicate upstream behavior. Designing Windows first and porting later would create avoidable platform assumptions.

## Decision

1. Build the Viraz application host and shared product services in Rust.
2. Integrate the real upstream Nodecode Core as an independently managed runtime through its documented RPC boundary; do not copy or reimplement its agent loop.
3. Treat Nodecode Cells as in-process extensions that inherit Nodecode's process authority, not as sandboxes.
4. Treat Windows, Linux, and macOS as equal first-class targets. Keep shared behavior behind portable contracts and implement OS-specific behavior in platform adapters.
5. Keep host automation disabled on a platform until Nodecode provisioning, runtime behavior, and an OS-enforced isolation boundary pass platform-native tests there.

## Consequences

- Runtime compatibility, provisioning, and RPC lifecycle must be tested separately on all three operating systems.
- Isolation is a per-OS engineering problem; no single mechanism or parity claim is assumed.
- Platform gaps must be explicit. A missing capability may remain unavailable instead of silently falling back to weaker security.
- The Rust host may be developed text-first while privileged automation remains gated.
- The chosen architecture does not imply that Nodecode currently runs or is sandboxed on every target OS.

## References

- [spec/ARCHITECTURE.md](../../spec/ARCHITECTURE.md)
- [spec/PLATFORMS.md](../../spec/PLATFORMS.md)
- [spec/SECURITY.md](../../spec/SECURITY.md)
- [Nodecode upstream](https://github.com/nodecode-ai/nodecode)
