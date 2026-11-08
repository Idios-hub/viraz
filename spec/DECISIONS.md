# Architecture Decision Log

> Accepted means agreed for specification work; it does not mean implemented or technically validated.

## Accepted decisions

| ID | Decision | Notes |
|---|---|---|
| D-001 | Product name is Viraz. | Canonical assistant/product name. |
| D-002 | Persian and English are first-class languages. | Automatic language handling; mixed-language utterances should work. |
| D-003 | Provide voice assistant, desktop GUI, and CLI. | Peer interfaces over shared services and policy. |
| D-004 | Support optional, configurable wake phrases. | Examples: Hey Viraz, Hello Viraz, Viraz; Jarvis/Jarviz may be configured as aliases. |
| D-005 | Support PTT through configurable keyboard shortcut and desktop button. | PTT is independent of wake-word mode. |
| D-006 | Continuous wake-word listening can be disabled without disabling PTT or text input. | PTT-only mode captures no audio before explicit activation. |
| D-007 | Broader autonomy inside constrained sandbox; explicit approval outside it. | Validate sandbox boundaries on Windows. |
| D-008 | A transcript or wake phrase is not authorization. | High-impact actions require explicit confirmation. |
| D-009 | Keep model, STT, TTS, wake-word, and tool providers replaceable. | Avoid lock-in before benchmarks. |
| D-010 | Raw audio is not retained by default. | Diagnostics/retention require explicit opt-in and controls. |
| D-011 | Generated skills/models cannot weaken policy, sandbox, or audit controls. | Security controls are outside agent-editable scope. |

## Open decisions

| ID | Question | Evidence / next step |
|---|---|---|
| O-001 | Which desktop GUI toolkit and information architecture? | Windows support, accessibility, packaging, resource use, maintainability. |
| O-002 | Which wake-word engine and phrase/alias set? | Persian/English false-accept and false-reject testing. |
| O-003 | Which microphone capture/audio device API? | Windows prototype: permissions, device switching, mute, interruption. |
| O-004 | Which STT provider(s), including Hex viability? | Verify current Windows support; benchmark WER/CER, latency, RAM/VRAM. |
| O-005 | Which TTS provider and voice options? | Persian/English quality, offline support, latency, licensing. |
| O-006 | Which local LLM(s) and routing strategy? | Reproducible benchmark on Quadro P1000 4 GB / 32 GB RAM. |
| O-007 | Is a custom 30M/50M model useful, and for which bounded task? | Dataset, evaluation set, success threshold, cost estimate. |
| O-008 | Which Windows sandbox/isolation mechanism is viable? | Prototype filesystem/process/network boundaries and fail-closed behavior. |
| O-009 | What are memory, transcript, and audit-log retention defaults? | Data classification, review/export/deletion, encryption, backup. |
| O-010 | Which OS tools and actions belong in MVP? | Risk tiers, permission matrix, Windows validation. |
| O-011 | Which storage and search/index technology? | Durability, encryption, portability, backup, performance. |
| O-012 | How are skills authored, reviewed, versioned, enabled, and revoked? | Manifest schema, trust lifecycle, rollback. |
| O-013 | What packaging, updates, startup, and crash-recovery model? | Windows deployment prototype. |
| O-014 | What is default voice response behavior? | TTS defaults, interruption, output device, voice settings. |
| O-015 | What are exact PTT interaction semantics? | Hold-to-talk, toggle-to-talk, key release, timeout behavior. |

## Change process

Record consequential decisions here and update the affected specification. For significant alternatives, add an ADR with context, options, decision, and consequences. Unresolved questions are not implementation commitments.
