# Development Workflow

## Current state

Viraz is specification-first. There is no Cargo workspace or runnable product yet. The directories shown in architecture documents are target structure, not existing source files.

## Prerequisites (planned)

- Git
- Rust stable toolchain and Cargo
- Go only if required by the selected Nodecode provisioning/build workflow
- SBCL and the pinned, verified Nodecode release/revision
- Platform-native build tools for Windows, Linux, and macOS

Exact minimum versions will be pinned after the first reproducible integration spike. Avoid installing large toolchains before the corresponding phase needs them.

## Platform matrix

All implementation and validation work targets Windows, Linux, and macOS. CI should use native runners for each OS. Cross-compilation alone does not replace runtime and security tests on the target OS.

## Planned quality gates

When the Rust workspace is introduced, add reproducible commands for formatting, linting, unit and contract tests, Nodecode RPC lifecycle and protocol tests, platform adapter integration tests, security denial-path tests, packaging, install, update, rollback, and clean uninstall.

Do not add placeholder commands that appear to pass while doing no work.

## Nodecode integration

Use the real upstream Nodecode Core via its documented RPC boundary. Pin the tested upstream revision and document runtime prerequisites, provenance, licensing, protocol compatibility, and upgrade procedure. Do not vendor or reimplement the agent loop.

## Change discipline

Record exact OS, toolchain versions, commands, and outcomes. Separate not run, failed, passed, and not applicable. Never describe an unexecuted check as verified.
