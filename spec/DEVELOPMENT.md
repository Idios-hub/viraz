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

The repository includes a project-structure configuration in psx.yml. GitHub Actions runs the official PSX release on Windows, Linux, and macOS. This job validates repository structure only; it is not evidence that the Rust host, Nodecode runtime, or platform security boundaries work.

- psx check — inspect repository structure without changing files.
- psx explain RULE — inspect a rule and its expected paths.
- psx fix --dry-run — preview missing-file scaffolding only.

Review the preview before running psx fix. Do not use --force against existing project documentation. The configuration is intentionally permissive about tests while Viraz remains specification-first. Do not run psx init --force over the maintained configuration or apply broad psx fix output without reviewing it.

### GIX

GIX is initialized in this repository. main is the only active integration and stable target. All topic branch kinds — feature, bugfix, hotfix, and release — start from and finish into main.

The existing develop branch is retained as a legacy reference only. It is not a PR target, merge destination, or autosync target. Do not merge topic branches into it.

Useful commands:

- gix doctor — diagnose repository and flow configuration; read-only.
- gix status — inspect the current branch and working tree.
- gix config list — inspect the active flow configuration.
- gix list --tree — inspect the configured branch tree.
- gix feature start NAME / gix feature finish NAME — manage feature work against main.
- gix bugfix start NAME / gix bugfix finish NAME — manage fixes against main.
- gix release start VERSION / gix release finish VERSION --tag VERSION — prepare and finish a release on main.
- gix hotfix start NAME / gix hotfix finish NAME --tag VERSION — manage urgent fixes on main.

Keep ordinary source commits as Git commits. GIX manages the branch flow; it does not replace Git. The canonical policy is in docs/BRANCHING.md.
