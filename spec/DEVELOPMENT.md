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


## Repository tooling

### PSX

The repository includes a project-structure configuration in psx.yml. GitHub Actions runs the official PSX release on Windows, Linux, and macOS. This job validates repository structure only; it is not evidence that the Rust host, Nodecode runtime, or platform security boundaries work. Run locally when PSX is installed:

- psx check — inspect repository structure without changing files.
- psx explain RULE — inspect a rule and its expected paths.
- psx fix --dry-run — preview missing-file scaffolding only.

Review the preview before running psx fix. Do not use --force against existing project documentation. The configuration is intentionally permissive about tests while Viraz remains specification-first. Do not run psx init --force over the maintained configuration or apply broad psx fix output without reviewing it.

### GIX

GIX is already initialized in this repository: .gix/config defines main as the stable branch and develop as the integration branch, and both branches exist. Do not rerun gix flow init just to refresh this configuration; review the existing file instead. Topic branches are created from develop, except hotfix branches, which start from main.

Useful commands:

- gix doctor — diagnose repository and flow configuration; read-only.
- gix status — inspect the current branch and working tree.
- gix list --tree — inspect the configured branch tree.
- gix feature start NAME — start a feature branch.
- gix feature finish NAME — merge a completed feature into develop.
- gix bugfix start NAME / finish NAME — manage bug fixes.
- gix release start VERSION / finish VERSION --tag VERSION — prepare and finish a release.
- gix hotfix start NAME / finish NAME --tag VERSION — handle urgent production fixes.

Keep ordinary source commits as Git commits. GIX manages the branch flow; it does not replace Git.
