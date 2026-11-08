# Architecture Decision Log

> **Decision status is not implementation status.** Accepted means the direction is agreed for specification work; Proposed means a recommended starting point; Open means evidence or a user decision is still required; Validated requires a reproducible proof on the target environment.

## Accepted decisions

| ID | Decision | Rationale / constraints |
|---|---|---|
| D-001 | Product name is Viraz. | Canonical assistant and repository identity. |
| D-002 | Persian and English are first-class languages. | Mixed-language and technical vocabulary are in scope. |
| D-003 | Provide voice assistant, desktop GUI, and CLI. | Three peer interfaces; shared services and policy. |
| D-004 | Support optional configurable wake phrases. | Examples: Hey Viraz, Hello Viraz, Viraz; user may configure Jarvis/Jarviz aliases. |
| D-005 | Support PTT through a configurable keyboard shortcut and desktop button. | Explicit user-initiated capture. |
| D-006 | Turning off continuous wake-word listening must not disable PTT or text. | PTT-only mode captures no audio before explicit activation. |
| D-007 | Broader autonomy is allowed only inside a constrained, verified sandbox. | Scope and resource limits are explicit; sandbox must be validated on Windows. |
| D-008 | Every out-of-sandbox operation requires explicit approval. | Approval is exact-scope; no interface is a bypass. |
| D-009 | Voice recognition, wake phrase, transcript, or model output is not authorization. | High-impact actions require explicit confirmation. |
| D-010 | Keep model, STT, TTS, wake-word, storage, and tool providers replaceable. | No vendor lock-in before comparative evidence. |
| D-011 | Raw audio is not retained by default. | Diagnostics/retention need explicit opt-in and controls. |
| D-012 | Agent, model, and generated skills cannot weaken policy, sandbox, or audit. | Trust enforcement remains outside generated code. |
| D-013 | Memory, skill evolution, data curation, and model evolution are separate workflows. | Prevent accidental weight changes and unreviewed learning. |

## Proposed defaults (not yet final)

| ID | Proposal | Why it is proposed | What must be discussed/validated |
|---|---|---|---|
| P-001 | First-run voice mode is wake-word OFF and PTT available after microphone permission. | Strong privacy default while retaining convenient voice interaction. | Onboarding wording, default shortcut, OS permission behavior. |
| P-002 | Wake-word detection runs locally. | Avoid continuously transmitting ambient audio. | Windows-compatible engine, false-accept rate, CPU/RAM use, licensing. |
| P-003 | Durable memory writes are visible and user-controllable; sensitive facts are not silently retained. | Keeps personal context inspectable and correctable. | Which low-risk preferences may be remembered automatically. |
| P-004 | Local inference is the default preference; remote providers are opt-in per provider and data flow. | Reduces unexpected data egress. | Provider setup and per-request routing UX. |
| P-005 | Begin with a text-first vertical slice, then PTT, then wake-word and host automation. | Validates core contracts before always-on or high-risk capability. | MVP sequence and priority. |

## Open decisions

| ID | Question | Evidence / next step |
|---|---|---|
| O-001 | Which GUI toolkit and desktop architecture? | Windows 10 support, accessibility, packaging, resource use, maintainability. |
| O-002 | Which wake-word engine and default phrase set? | Persian/English false accepts, false rejects, noise, CPU use. |
| O-003 | Which audio capture/output API? | Windows permission, global shortcuts, devices, echo, interruption. |
| O-004 | Which STT provider(s), including Hex viability? | Current Windows support and Persian/English WER/CER, latency, memory. |
| O-005 | Which TTS provider and voice options? | Persian/English quality, offline support, latency, licensing. |
| O-006 | Which local LLM(s), embedding model, and routing strategy? | Reproducible benchmark on reported Quadro P1000 4 GB / 32 GB RAM. |
| O-007 | Is a custom 30M/50M model useful, and for which bounded task? | Dataset, evaluation set, success threshold, cost; never a prerequisite. |
| O-008 | Which Windows sandbox/isolation mechanism is viable? | Filesystem/process/network boundary prototype and fail-closed tests. |
| O-009 | What are retention defaults for conversations, transcripts, memory, and audit? | Data classification, review/export/deletion, backup. |
| O-010 | Which Windows actions belong in the MVP? | Capability catalog, risk tiers, permission matrix, acceptance tests. |
| O-011 | Which storage and search/index technology? | Durability, encryption, portability, backup, migration, performance. |
| O-012 | How are skills authored, reviewed, versioned, enabled, revoked, and rolled back? | Manifest schema, trust lifecycle, sandbox execution. |
| O-013 | What packaging, update, startup, crash recovery, and uninstall model? | Windows deployment prototype. |
| O-014 | What is the default voice response behavior? | TTS defaults, voice, interruption, output device. |
| O-015 | What are exact PTT semantics? | Hold-to-talk, toggle-to-talk, shortcut conflicts, key release, timeout. |
| O-016 | Which web search/browsing provider and network policy? | Data flow, prompt-injection containment, offline behavior; Issue #15. |
| O-017 | How do reminders and scheduled tasks behave? | Time zone, recurrence, missed schedule, notifications, persistence; Issue #16. |
| O-018 | What are multilingual UI and accessibility requirements? | Persian RTL, English LTR, mixed scripts, keyboard/screen-reader tests; Issue #17. |
| O-019 | What provider credential and secret-handling model is acceptable? | Windows credential storage, scopes, redaction, revocation; Issue #18. |
| O-020 | What backup/export/import and recovery guarantees are required? | Portability, encryption, restore, deletion semantics; Issue #20. |

## Decision record template

For a consequential decision, document:
1. Context and constraints.
2. Realistic options, including defer.
3. Decision and status.
4. Evidence, rationale, and trade-offs.
5. Consequences, migration, and security impact.
6. Validation prototype, benchmarks, tests, and revision.

## Change process

Update the owning specification and requirement traceability whenever a decision changes. Do not mark an option selected merely because an issue proposes it. Open issues track research and acceptance evidence; this log tracks the resulting decision.
