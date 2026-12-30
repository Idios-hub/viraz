# Platform Support Matrix

## Target platforms

Windows, Linux, and macOS are equal first-class targets. Viraz must not be designed as a Windows application with later compatibility ports.

| Area | Windows | Linux | macOS |
|---|---|---|---|
| Shared Rust host | Planned | Planned | Planned |
| CLI | Planned | Planned | Planned |
| Desktop UI | Planned | Planned | Planned |
| Optional IDIOS-integrated browser UI | Only with a verified UI manifest | Only with a verified UI manifest | Only with a verified UI manifest |
| Voice capture / playback | Research required | Research required | Research required |
| Nodecode Core + SBCL | Compatibility unverified | Compatibility unverified | Compatibility unverified |
| Nodecode RPC lifecycle | Proof required | Proof required | Proof required |
| OS capability adapters | Not implemented | Not implemented | Not implemented |
| Nodecode isolation | Not proven; blocker | Not proven; blocker | Not proven; blocker |
| Packaging / updates | Not implemented | Not implemented | Not implemented |
| CI platform tests | Not implemented | Not implemented | Not implemented |

Planned describes the target, not current support. No platform is production-supported today.

## Integrated browser UI

An IDIOS-integrated browser surface is optional on each platform and release. When present it follows [ADR-0033](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0033-integrated-ui-asset-contract.md): exact build-bound manifest, complete asset hashes, IDIOS-owned CSP/route/proxy and coupled update/rollback. This row is a target, not evidence that a browser UI exists or is validated on any OS.

## Architecture rule

Shared Rust code owns product behavior and contracts. OS-specific code implements those contracts behind platform adapters. Do not scatter platform checks through domain logic or silently weaken behavior on an unsupported OS.

The initial structure should remain small: one shared platform abstraction with per-OS adapter modules. Split into separate crates only when boundaries and tests justify it.

## Nodecode compatibility

Nodecode is an upstream runtime and must be tested separately on all three operating systems. Verify SBCL availability, installation/provisioning, startup, RPC framing, stdout/stderr separation, streaming, cancellation, restart, Cells/ASDF loading, process supervision, and memory use. Do not infer support from source portability or a successful compile.

## Security parity

Isolation is OS-specific. Candidate mechanisms must be evaluated rather than assumed equivalent. Each platform must pass tests proving that Nodecode and its Cells cannot directly access prohibited files, launch prohibited processes, use unapproved network paths, inherit secrets, or bypass the authenticated Rust broker.

Host automation remains disabled on any platform that has not passed its own isolation and denial-path tests. Text-only interaction may be developed independently where safe.

## Release gate

A platform may be marked supported only after its CI build, integration tests, packaging, update/rollback path, voice/device behavior (if shipped), and security boundary have reproducible passing evidence.
