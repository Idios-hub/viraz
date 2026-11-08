# Viraz Roadmap

> Staged plan for discussion. This is not a promise of dates or a commitment to a specific technology stack.

## Phase 0 — Product and architecture baseline

- Confirm product scope, languages, interfaces, voice activation/privacy behavior, and autonomy boundary.
- Organize specification documents and requirement traceability.
- Identify unresolved decisions and split them into evidence-driven issues.

**Exit criteria:** requirements are internally consistent, major risks have owners/issues, and no unvalidated technology is treated as selected.

## Phase 1 — Technical feasibility on Windows 10

- Voice capture, wake-word, PTT, STT, and TTS prototypes.
- GUI framework comparison and first interaction flow.
- Local model benchmark on target hardware.
- Sandbox and permission-boundary prototype.
- Windows OS capability inventory and risk classification.

**Exit criteria:** prototypes demonstrate compatibility and document limitations; security-sensitive paths fail closed.

## Phase 2 — Core application foundation

- Define application API, event model, task lifecycle, cancellation, and error contracts.
- Implement orchestrator, model gateway, tool registry, policy/approval service, and structured observability.
- Add storage and memory interfaces with explicit retention controls.
- Establish automated unit, integration, and security test harnesses.

**Exit criteria:** text-first vertical slice works end-to-end without granting unrestricted host access.

## Phase 3 — First usable interfaces

- CLI and desktop GUI use the same application services.
- PTT voice flow with visible recording/processing/approval state.
- Read-only Windows tools and safe file operations.
- User-controlled memory and basic skill registry.

**Exit criteria:** core workflows are usable with PTT or text; continuous listening remains opt-in.

## Phase 4 — Controlled automation and learning

- Add wake-word mode after false-activation and privacy tests.
- Add approval-gated side-effecting Windows actions.
- Add skill authoring, validation, sandboxing, enablement, revocation, and rollback.
- Add curated experience/evaluation pipeline; model training remains optional and gated.

**Exit criteria:** no action can bypass policy; all generated skills and candidate models pass validation.

## Phase 5 — Packaging and release hardening

- Installer/update/uninstall, startup preferences, crash recovery, diagnostics, and migration.
- Accessibility, localization, performance, and regression testing.
- Document support boundaries and release channel.

**Exit criteria:** repeatable clean install/update/rollback on supported Windows configurations.

## Current issue map

- #1 Wake-word and PTT architecture/prototype
- #2 STT benchmark
- #3 TTS contract and benchmark
- #4 Windows sandbox and threat model
- #5 Local model benchmark and custom-model scope
- #6 Desktop GUI research and UX
- #7 Memory/transcript/activity privacy lifecycle
- #8 Skill manifest and trust lifecycle
- #9 Windows tools and MVP boundaries
- #10 Shared application API and orchestration contracts
- #11 Storage and knowledge-index decision
- #12 Test, evaluation, and observability foundation
- #13 Windows packaging and application lifecycle
