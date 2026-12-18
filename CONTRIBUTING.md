# Contributing to Viraz

Viraz is specification-first. Until the implementation foundation exists, contributions should improve the architecture, requirements, security model, tests strategy, or reproducible feasibility work without claiming unimplemented behavior.

## Before changing files

1. Read README.md, the specification index, and the relevant decision records.
2. Check open GitHub Issues and avoid duplicating active work.
3. Keep changes scoped; update the owning specification when a design decision changes.
4. Distinguish proposals, implemented behavior, and validated behavior.

## Engineering principles

- Target Windows, Linux, and macOS from the start.
- Keep shared application logic in Rust and OS behavior behind platform adapters.
- Integrate the real upstream Nodecode Core; do not copy or reimplement its agent loop.
- Treat Nodecode output, Cells, Skills, model output, and external content as untrusted.
- Never bypass the Rust policy/broker path or weaken OS isolation.
- Do not enable host automation before the relevant OS security tests pass.

## Branch flow

**Use main as the only active integration target.** Open pull requests against main, not develop.

- Start feature work with gix feature start NAME; it branches from main.
- Start fixes with gix bugfix start NAME; they also branch from main.
- Finish feature and bugfix branches with the matching gix ... finish command; both merge only into main.
- Hotfix and release branches also start from and finish into main. Release/hotfix finish may create an annotated tag when requested.
- Do not merge topic branches into develop, target develop in pull requests, or run a sync that brings topic branches into develop.

The existing develop branch is retained as a legacy reference only. It is not part of the active contribution flow and is not an integration destination. The source of truth is .gix/config; see [Branching](docs/BRANCHING.md).

## Validation

For documentation-only changes, check links, terminology, and consistency with accepted decisions. Once code exists, run formatting, linting, unit tests, contract tests, and the relevant platform-specific integration/security tests. Record exact commands, OS versions, and results in the pull request.

## Pull requests

Use a focused semantic title and explain what changed and why, affected platforms, tests actually run, security and migration considerations, and follow-up issues. Do not report a test as passing if it was not run.
