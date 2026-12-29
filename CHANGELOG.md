# Changelog

Notable changes to Viraz are recorded here. Implementation and release claims are limited to behavior that has been verified.

## [Unreleased]

### Added
- Introduce the first Rust workspace and a diagnostic-only `viraz` CLI.
- Add bounded, newline-delimited UTF-8 framing primitives with boundary tests.

### Changed
- Extend the Windows, Linux, and macOS CI matrix to run Rust formatting, Clippy, tests, and builds.
- Clarify that Nodecode compatibility, process supervision, IPC, and OS isolation remain unimplemented and unvalidated.
