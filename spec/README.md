# Viraz Specification

> **Status:** discussion baseline. This specification makes product behavior, system boundaries, and unresolved questions explicit before implementation. Accepted product decisions are listed in DECISIONS.md; they are not claims of technical validation.

## 1. Product definition

Viraz is a personal, Windows-first assistant with three peer interfaces: a Jarvis-like voice assistant, a desktop graphical application, and a CLI. Persian and English are first-class languages.

All three interfaces use one shared application core, memory and skill systems, and authorization policy. Viraz understands natural-language requests and uses explicitly authorized capabilities to help with the user's digital environment.

Viraz is not an unrestricted autonomous shell, a single LLM wrapped in a microphone, or a service that silently sends audio and private data to the cloud.

## 2. Confirmed decisions

- Persian and English are first-class; mixed-language input is in scope.
- Voice, desktop GUI, and CLI are peer interfaces over shared services.
- Optional wake-word monitoring supports configurable phrases: “Hey Viraz”, “Hello Viraz”, and “Viraz”; “Jarvis”/“Jarviz” may be configured aliases.
- PTT is available through a configurable keyboard shortcut and desktop microphone button.
- Disabling continuous wake-word listening does not disable PTT or text input. In PTT-only mode, capture begins only after explicit activation.
- Broader autonomy is allowed only inside a constrained sandbox. Every out-of-sandbox operation requires explicit approval.
- Voice recognition, wake phrase, transcript, model output, and skill execution are not authorization.
- Raw audio is not retained by default.
- Model, STT, TTS, wake-word, storage, and tool providers remain replaceable until evidence supports a choice.

## 3. Specification map

### Product and experience
| Document | Responsibility |
|---|---|
| [VISION.md](VISION.md) | Product identity, mission, intended outcomes, and non-goals |
| [PRODUCT.md](PRODUCT.md) | User-visible behavior, use cases, capabilities, and MVP boundaries |
| [UX.md](UX.md) | Voice, desktop, CLI, accessibility, and localization |
| [VOICE.md](VOICE.md) | Wake-word, PTT, audio lifecycle, STT, TTS, and privacy |

### Architecture and capabilities
| Document | Responsibility |
|---|---|
| [ARCHITECTURE.md](ARCHITECTURE.md) | Logical system architecture, trust boundaries, and data/control flow |
| [COMPONENTS.md](COMPONENTS.md) | Component responsibilities, APIs, task lifecycle, and invariants |
| [INTEGRATIONS.md](INTEGRATIONS.md) | Web, weather, Windows, provider, and external-service boundaries |
| [SKILLS.md](SKILLS.md) | Skill manifest, lifecycle, trust, permissions, and rollback |
| [MODELS.md](MODELS.md) | LLM roles, local model strategy, evaluation, and evolution |

### Data, privacy, and assurance
| Document | Responsibility |
|---|---|
| [SECURITY.md](SECURITY.md) | Threat model, sandbox, permissions, approvals, and audit |
| [MEMORY.md](MEMORY.md) | Memory categories, consent, retrieval, retention, and deletion |
| [DATA.md](DATA.md) | Storage responsibilities, migrations, backup, export, and recovery |
| [TESTING.md](TESTING.md) | Functional, security, speech, model, and hardware evaluation |
| [GLOSSARY.md](GLOSSARY.md) | Shared vocabulary |

### Project control
| Document | Responsibility |
|---|---|
| [DECISIONS.md](DECISIONS.md) | Accepted, proposed, and open decisions |
| [REQUIREMENTS.md](REQUIREMENTS.md) | Stable requirement IDs and issue traceability |
| [ROADMAP.md](ROADMAP.md) | Staged plan, dependencies, and exit criteria |

## 4. Non-negotiable principles

1. Shared authority: interfaces never decide whether an action is permitted.
2. Untrusted reasoning: model output is a proposal; validate structured requests before use.
3. Explicit consent: every out-of-sandbox operation requires approval bound to the exact action and arguments.
4. Fail closed: if a security boundary cannot be established or verified, deny the operation.
5. Privacy by default: no raw audio retention or remote audio transmission by default; wake-word monitoring is optional.
6. Provider independence: components depend on contracts, not a specific model vendor or SDK.
7. Separate learning: memory, skill evolution, dataset curation, and model training are different workflows.
8. Reversibility: settings, data, skills, and model upgrades should have export, rollback, or recovery paths where possible.
9. Observable behavior: show what Viraz heard, understood, proposed, and actually did.
10. Evidence before selection: compare alternatives on Windows before freezing implementation choices.

## 5. Decision semantics

- **Accepted:** direction agreed for specification work.
- **Proposed:** recommended starting point that still needs discussion.
- **Open:** requires research, prototype, or user decision.
- **Validated:** demonstrated through reproducible evidence on target environment.
- **Implemented:** present in code and covered by appropriate tests.

A written requirement is not proof of implementation. A passing prototype is not automatically a production-ready security boundary.

## 6. Change process

For a small clarification, update the owning document and traceability table. For a consequential choice, add a decision record in DECISIONS.md with context, options, rationale, consequences, and validation status. Create one focused issue for research, implementation, or acceptance tests. Avoid duplicated issues and duplicated requirements.
