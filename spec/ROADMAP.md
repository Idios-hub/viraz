# Viraz Roadmap

> Staged plan, not a date promise or a commitment to a particular technology stack. Exit criteria are evidence-based.

## Phase 0 — Product and specification baseline

- Define product vision, use cases, non-goals, and three peer interfaces.
- Document architecture, component boundaries, task lifecycle, trust boundaries, and data flow.
- Confirm voice behavior: optional wake-word, independent PTT, text fallback, visible capture state.
- Define sandbox/approval policy and threat model.
- Create traceability from requirements to focused issues.

**Exit criteria:** no major contradictions; open questions have issues; no unvalidated provider is treated as selected.

## Phase 1 — Windows feasibility and risk reduction

- PTT, microphone capture, device changes, and global shortcut prototype.
- Local wake-word prototype with false-accept/false-reject testing.
- Persian/English STT and TTS comparisons.
- GUI toolkit comparison and accessibility proof.
- Local model and embedding benchmarks on target hardware.
- Sandbox prototype for filesystem/process/network restrictions.
- Verify packaging, startup, update, and crash recovery constraints.

**Exit criteria:** each chosen technology has reproducible evidence; unresolved risks have bounded fallbacks; security boundaries are tested on Windows.

## Phase 2 — Shared application foundation (text-first)

- Application API, conversation/session/task model, event envelope, and cancellation.
- Model gateway and first local provider adapter.
- Typed tool schemas and deterministic policy/approval service.
- Tool registry, read-only tools, and redacted structured observability.
- Initial persistence with migration and deletion semantics.
- CLI text interaction and automated integration/security tests.

**Exit criteria:** CLI completes a text conversation and safe read-only tool request end-to-end; invalid proposals and denied actions never execute.

## Phase 3 — Desktop and controlled voice

- Desktop shell with conversation, activity, settings, approvals, and privacy controls.
- PTT capture and STT adapter; wake-word is not required for the first voice slice.
- Optional TTS, output interruption, and audio-device handling.
- Persian/English UX and RTL/LTR tests.
- User-controlled memory and knowledge retrieval.

**Exit criteria:** PTT and text are usable; disabling audio does not disable the product; user can inspect memory and approvals.

## Phase 4 — Sandboxed capabilities and skills

- Filesystem and process executors inside a verified sandbox.
- Selected read-only Windows adapters.
- Skill manifest, registry, validation, lifecycle, enablement, revoke, and rollback.
- Web search and other integrations through scoped providers.
- Reminders and notifications if lifecycle and policy are validated.
- Exact approvals for out-of-sandbox and high-impact actions.

**Exit criteria:** security suite demonstrates allowed and denied behavior on Windows; skills cannot alter enforcement; external data flows are visible.

## Phase 5 — Wake-word and broader automation

- Optional local wake-word mode with configurable phrase set.
- False activation, missed wake, echo, noise, and duplicate-trigger safeguards.
- Reviewed OS actions such as launch, settings, reboot, and shutdown.
- Richer web, developer, and productivity integrations.

**Exit criteria:** wake monitoring is visibly controlled; PTT-only behavior remains intact; consequential actions require approval; side effects are not duplicated.

## Phase 6 — Controlled evolution

- Experience collection with consent and redaction.
- Memory correction and provenance workflows.
- Skill drafting and validation pipeline.
- Dataset curation and evaluation harness.
- Optional model candidate training, regression, promotion, and rollback.

**Exit criteria:** memory, skills, datasets, and model weights are distinct; candidate changes are measurable and reversible; no automated self-promotion.

## Phase 7 — Packaging and release hardening

- Installer, update verification, rollback, startup preferences, crash recovery, diagnostics, migration, and clean uninstall.
- Accessibility, localization, offline mode, resource use, and performance.
- Compatibility matrix and documented support boundaries.

**Exit criteria:** repeatable install/update/rollback on a documented Windows environment; data is preserved or deliberately removed according to user choice.

## Current issue map

| Issue | Area |
|---|---|
| #1 | Windows audio capture, wake-word, and PTT |
| #2 | Persian/English STT benchmark |
| #3 | TTS contract and benchmark |
| #4 | Windows sandbox and threat model |
| #5 | Local model benchmark and custom-model scope |
| #6 | Desktop GUI and interaction design |
| #7 | Memory, transcript, and activity privacy |
| #8 | Skill manifest and trust lifecycle |
| #9 | Windows tools and MVP release boundary |
| #10 | Shared application API and orchestration contracts |
| #11 | Storage and knowledge index |
| #12 | Tests, evaluation, and observability |
| #13 | Windows packaging and application lifecycle |
| #15 | Safe web search and browsing |
| #16 | Reminders, schedules, and notifications |
| #17 | Localization and accessibility |
| #18 | Provider integration and credential lifecycle |
| #19 | Backup, export/import, and recovery |

Issue #14 is a closed duplicate of #13.

## Dependency guidance

- Do not implement high-risk Windows actions before #4 and #9 have testable acceptance evidence.
- Do not commit to a voice provider before #1–#3 have a working Windows prototype or documented blocker.
- Do not let GUI and CLI build separate permission logic; #10 is a prerequisite.
- Do not promote persistent memory or model learning before #7, #11, and #12 establish data lifecycle and evaluation.
- Do not enable generated skills before #4 and #8 demonstrate isolation and validation.
