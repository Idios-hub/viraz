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

## Validation

For documentation-only changes, check links, terminology, and consistency with accepted decisions. Once code exists, run formatting, linting, unit tests, contract tests, and the relevant platform-specific integration/security tests. Record exact commands, OS versions, and results in the pull request.

## Pull requests

Use a focused semantic title and explain what changed and why, affected platforms, tests actually run, security and migration considerations, and follow-up issues. Do not report a test as passing if it was not run.
