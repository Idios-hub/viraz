# Requirements and Traceability

> Status: discussion baseline. IDs should remain stable after use in issues, tests, or implementation. A requirement is not complete merely because it is written here.

## Product and interaction

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-PROD-001 | Persian and English are first-class; mixed-language input is supported | PRODUCT, UX | #5, #17 |
| VRZ-PROD-002 | Viraz is one personal assistant with voice, desktop, and CLI interfaces | VISION, PRODUCT | #6, #10 |
| VRZ-UI-001 | All interfaces share application services and authorization | PRODUCT, ARCHITECTURE | #6, #10 |
| VRZ-UI-002 | Desktop exposes status, approvals, activity, memory, skills, providers, and privacy controls | PRODUCT, UX | #6 |
| VRZ-UI-003 | CLI supports interactive and scripted use without privilege escalation | PRODUCT, COMPONENTS | #10 |
| VRZ-UI-004 | Persian RTL, English LTR, and mixed-content layouts remain readable | UX | #17 |
| VRZ-UI-005 | Core workflows are keyboard-accessible and have clear status feedback | UX | #6, #17 |

## Voice and audio

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-VOICE-001 | Optional configurable wake-word activation | VOICE | #1 |
| VRZ-VOICE-002 | PTT through configurable shortcut and desktop button | VOICE, UX | #1, #6 |
| VRZ-VOICE-003 | PTT remains available while continuous wake-word listening is off | VOICE, SECURITY | #1 |
| VRZ-VOICE-004 | PTT-only mode captures no audio before explicit activation | VOICE, SECURITY | #1 |
| VRZ-VOICE-005 | STT is provider-neutral and evaluated in Persian/English | VOICE | #2 |
| VRZ-VOICE-006 | TTS is provider-neutral and independently disableable | VOICE | #3 |
| VRZ-VOICE-007 | Wake monitoring, recording, processing, and mute states are distinguishable | VOICE, UX | #1, #6 |
| VRZ-VOICE-008 | Raw audio is not stored or remotely transmitted by default | VOICE, SECURITY | #1, #2 |

## Core, tools, and integrations

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-CORE-001 | Shared application API, task lifecycle, orchestration, and event contracts are defined | ARCHITECTURE, COMPONENTS | #10 |
| VRZ-CORE-002 | Typed tool proposals are validated before policy evaluation and execution | COMPONENTS, SECURITY | #10, #4 |
| VRZ-CORE-003 | Cancellation, timeout, idempotency, and partial failure are explicit | COMPONENTS, TESTING | #10, #12 |
| VRZ-TOOL-001 | Windows capabilities are inventoried and risk-tiered before implementation | PRODUCT, SECURITY | #9 |
| VRZ-WEB-001 | Web content is untrusted and cannot modify policy or trigger tools directly | INTEGRATIONS, SECURITY | #15 |
| VRZ-WEB-002 | Network access and external data sharing are capability-scoped and disclosed | INTEGRATIONS, SECURITY | #15, #18 |
| VRZ-TIME-001 | Reminders and scheduled actions have explicit time-zone, recurrence, and cancellation semantics | INTEGRATIONS, PRODUCT | #16 |

## Security and privacy

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-SEC-001 | Broader autonomy is limited to a verified, constrained sandbox | SECURITY | #4 |
| VRZ-SEC-002 | Every out-of-sandbox action requires exact-scope approval | SECURITY | #4 |
| VRZ-SEC-003 | High-impact OS/data actions require explicit confirmation | SECURITY, PRODUCT | #4, #9 |
| VRZ-SEC-004 | Agent and skills cannot weaken policy, sandbox, or audit controls | SECURITY, SKILLS | #4, #8 |
| VRZ-SEC-005 | Model output, transcripts, files, and web content are untrusted input | SECURITY | #4, #15 |
| VRZ-SEC-006 | Credentials are isolated, scoped, redacted, and revocable | SECURITY, INTEGRATIONS | #18 |
| VRZ-MEM-001 | Transient context, memory, documents, transcripts, and audit have distinct lifecycles | MEMORY, DATA | #7, #11 |
| VRZ-MEM-002 | User can inspect, correct, export, and delete durable memory | MEMORY | #7, #20 |
| VRZ-DATA-001 | Storage/index choices are evidence-based and portable | DATA | #11 |
| VRZ-DATA-002 | Backup, import/export, and recovery are specified and tested | DATA | #20 |

## Skills and models

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-SKILL-001 | Skills have manifests, permission declarations, trust lifecycle, and rollback | SKILLS, SECURITY | #8 |
| VRZ-SKILL-002 | Generated skills start disabled and cannot expand their own authority | SKILLS, SECURITY | #8 |
| VRZ-MODEL-001 | Local model choices are benchmarked on target hardware | MODELS, ARCHITECTURE | #5 |
| VRZ-MODEL-002 | A custom small model has a narrow, measurable task or is deferred | MODELS | #5 |
| VRZ-MODEL-003 | Model candidates pass quality, safety, and regression gates before promotion | MODELS, TESTING | #5, #12 |

## Quality and release

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-TEST-001 | Functional, integration, E2E, security, and hardware test layers are defined | TESTING | #12 |
| VRZ-TEST-002 | Voice and model evaluation sets have provenance and reproducible metrics | TESTING, VOICE, MODELS | #2, #5, #12 |
| VRZ-REL-001 | Install, update, startup, recovery, and uninstall behavior is specified | PRODUCT | #13 |
| VRZ-REL-002 | Backup, migration, and downgrade behavior protects user data | DATA | #13, #20 |

## Completion evidence

Depending on the requirement, completion requires:
- A documented decision and realistic alternatives.
- A reproducible prototype on the target Windows environment.
- Automated allowed-path and denied-path tests.
- Boundary, failure, cancellation, and recovery tests.
- Measured speech/model quality and performance where relevant.
- Updated traceability to the issue, implementation, and tests.
