# Viraz Requirements and Traceability

> Requirement IDs are stable references for Issues, tests and implementation. A written requirement is not evidence that it is implemented.

## Product and interface

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-PROD-001 | Persian and English are first-class, including mixed-language input | PRODUCT, UX | #17 |
| VRZ-PROD-002 | One assistant is accessible through voice, desktop and CLI | VISION, PRODUCT | #6, #10 |
| VRZ-UI-001 | Interfaces share Rust application services and authorization | ARCHITECTURE, COMPONENTS | #10 |
| VRZ-UI-002 | Desktop exposes status, approvals, activity, memory, Skills, providers and privacy controls | PRODUCT, UX | #6 |
| VRZ-UI-003 | CLI supports interactive and scripted use without privilege escalation | PRODUCT, COMPONENTS | #10 |
| VRZ-UI-004 | Persian RTL, English LTR and mixed content remain readable | UX | #17 |
| VRZ-UI-005 | Core desktop workflows are keyboard accessible and have clear state | UX | #6, #17 |

## Rust host and Nodecode runtime

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-RT-001 | Rust is the primary language for the Viraz Host | ARCHITECTURE, DECISIONS | #10 |
| VRZ-RT-002 | Viraz uses the real upstream Nodecode Core, not a copied/reimplemented agent loop | ARCHITECTURE, INTEGRATIONS | #21 |
| VRZ-RT-003 | Nodecode is supervised as a separate runtime process | ARCHITECTURE, COMPONENTS | #21, #13 |
| VRZ-RT-004 | Normal turns reuse a long-lived RPC connection where supported | INTEGRATIONS, COMPONENTS | #21 |
| VRZ-RT-005 | Nodecode frames/events map to versioned Viraz session/task events | COMPONENTS | #10, #21 |
| VRZ-RT-006 | Process readiness, crash, cancellation, interruption, shutdown and protocol failure are handled | COMPONENTS, TESTING | #12, #21 |
| VRZ-RT-007 | Logical agent sessions are distinct from OS process isolation | ARCHITECTURE, IMPLEMENTATION_PLAN | #10, #21 |
| VRZ-RT-008 | Nodecode version and distribution are pinned and compatibility-tested | INTEGRATIONS, ROADMAP | #13, #21 |

## Voice and audio

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-VOICE-001 | Optional configurable wake-word activation | VOICE | #1 |
| VRZ-VOICE-002 | PTT works through shortcut and desktop control | VOICE, UX | #1, #6 |
| VRZ-VOICE-003 | PTT remains available when wake-word is disabled | VOICE, SECURITY | #1 |
| VRZ-VOICE-004 | PTT-only mode captures no audio before explicit activation | VOICE, SECURITY, TESTING | #1, #12 |
| VRZ-VOICE-005 | STT is provider-neutral and evaluated for Persian/English | VOICE | #2 |
| VRZ-VOICE-006 | TTS is optional, provider-neutral and interruptible | VOICE | #3 |
| VRZ-VOICE-007 | Microphone, monitoring, recording and processing states are distinct | VOICE, UX | #1, #6 |
| VRZ-VOICE-008 | Raw audio is not retained or transmitted remotely by default | VOICE, SECURITY | #1, #2 |
| VRZ-VOICE-009 | STT and TTS use independent, versioned provider-neutral contracts; provider-specific types do not cross into the application API | VOICE, COMPONENTS | #3, #34, #50 |
| VRZ-VOICE-010 | STT sessions normalize partial/final events where supported and define bounded buffering, finish, cancellation and failure semantics | VOICE, TESTING | #2, #12, #34, #50 |
| VRZ-VOICE-011 | TinyASR is the first planned local STT adapter for MVP, without making it a mandatory core dependency or final benchmark winner | VOICE, DECISIONS | #2, #34, #50 |
| VRZ-VOICE-012 | TTS is independently configurable and interruptible; it may be deferred beyond the first STT MVP | VOICE, TESTING | #3, #34 |

## AI, tools and integrations

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-AI-001 | Agent runtime is Nodecode Core; Viraz does not create a duplicate agent loop | ARCHITECTURE, MODELS | #21 |
| VRZ-AI-002 | LLMs handle reasoning/language; deterministic Rust handles validation and authority | MODELS, COMPONENTS | #5, #10 |
| VRZ-AI-003 | Auxiliary small models are optional and justified by benchmarks | MODELS | #5, #12 |
| VRZ-CORE-001 | Shared session/task/event and application contracts are versioned | COMPONENTS | #10 |
| VRZ-CORE-002 | Typed capability proposals are validated before policy and execution | COMPONENTS, SECURITY | #10, #4 |
| VRZ-CORE-003 | Cancellation, timeout, idempotency and partial outcomes are explicit | COMPONENTS, TESTING | #10, #12 |
| VRZ-TOOL-001 | host OS capabilities through per-platform adapters are risk-tiered before implementation | PRODUCT, SECURITY | #9 |
| VRZ-WEB-001 | Web content is untrusted and cannot change policy or trigger tools directly | INTEGRATIONS, SECURITY | #15 |
| VRZ-WEB-002 | Network and external data sharing are capability-scoped and disclosed | INTEGRATIONS, SECURITY | #15, #18 |

## Security and privacy

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-SEC-001 | Nodecode's lack of built-in sandbox is explicitly accounted for | SECURITY | #22 |
| VRZ-SEC-002 | A OS-enforced isolation boundary on each target platform blocks prohibited direct access by Nodecode/Cells | SECURITY, TESTING | #4, #22 |
| VRZ-SEC-003 | Host automation remains disabled until isolation passes denial tests | SECURITY, ROADMAP | #4, #22 |
| VRZ-SEC-004 | All host side effects pass through Rust policy and a narrow broker | COMPONENTS, SECURITY | #10, #22 |
| VRZ-SEC-005 | Out-of-boundary and high-impact operations require exact-scope approval | SECURITY | #4, #9 |
| VRZ-SEC-006 | Model, Nodecode, Cells and Skills cannot approve themselves or weaken policy | SECURITY, SKILLS | #4, #8, #22 |
| VRZ-SEC-007 | Model output, transcripts, files and web content are untrusted | SECURITY | #4, #15 |
| VRZ-SEC-008 | Credentials are scoped, redacted, revocable and excluded from ordinary memory/logs | SECURITY, INTEGRATIONS | #18 |
| VRZ-SEC-009 | Unknown or degraded isolation fails closed | SECURITY, TESTING | #4, #12, #22 |

## Data and extensibility

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-MEM-001 | Context, conversations, durable memory, indexes, transcripts and audit have separate lifecycles | MEMORY, DATA | #7, #11 |
| VRZ-MEM-002 | User can inspect, correct, export and delete durable memory | MEMORY | #7, #20 |
| VRZ-DATA-001 | Storage/index choices are evidence-based and portable | DATA | #11 |
| VRZ-DATA-002 | Backup, migration, import/export and recovery are specified and tested | DATA | #13, #20 |
| VRZ-SKILL-001 | Viraz Skills have manifests, review, lifecycle and rollback | SKILLS | #8 |
| VRZ-SKILL-002 | Nodecode Cells are distinguished from Skills and are not treated as sandboxed | SKILLS, SECURITY | #8, #22 |
| VRZ-SKILL-003 | Extensions cannot grant their own permissions or modify policy/audit | SKILLS, SECURITY | #4, #8 |

## Quality and release

| ID | Requirement | Specification | Issue |
|---|---|---|---|
| VRZ-TEST-001 | Functional, integration, end-to-end, security and hardware tests are defined | TESTING | #12 |
| VRZ-TEST-002 | Nodecode RPC contract, lifecycle and failure paths are tested | TESTING | #12, #21 |
| VRZ-TEST-003 | Security tests exercise actual OS isolation on each supported target platform, not only mocks | TESTING, SECURITY | #4, #12, #22 |
| VRZ-TEST-004 | Speech/model benchmarks have provenance and reproducible metrics | TESTING, VOICE, MODELS | #2, #5, #12 |
| VRZ-REL-001 | Nodecode/SBCL and Rust host provisioning, update and rollback are specified | ROADMAP, INTEGRATIONS | #13, #21 |
| VRZ-REL-002 | Install, migration, recovery and uninstall protect user data | DATA, ROADMAP | #13, #20 |

## Completion evidence

Depending on the requirement, completion requires:
- A decision record and alternatives.
- A reproducible prototype on Windows, Linux, and macOS, with platform-specific limitations documented.
- Automated success and denial-path tests.
- Boundary, failure, cancellation and recovery tests.
- Measured speech/model quality and performance where relevant.
- Issue, implementation and test references.
- Documentation that accurately distinguishes planned, validated, implemented and released.