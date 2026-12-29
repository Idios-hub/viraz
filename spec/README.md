# Viraz Specification

> **Status: architecture direction selected; implementation and platform validation pending.** This specification describes the intended product and system. It distinguishes accepted direction from technology that still requires proof on Windows, Linux, and macOS.

## 1. Product and architecture baseline

**Cross-repository implementation parent:** [IDIOS + Shelf + Viraz delivery roadmap](https://github.com/Idios-hub/spec/issues/4). Viraz's implementation phases are coordinated with IDIOS #170 and Shelf #76.

Viraz is a cross-platform personal assistant with three peer interfaces: voice, desktop, and CLI. Persian and English are first-class.

The selected architecture is:

- **Rust is the Viraz host language.** It owns application services, interface adapters, OS integration, deterministic operations, policy, approvals, auditing, data lifecycle, and resource controls.
- **The real upstream Nodecode Core is the agent runtime.** Viraz connects to it as an independent runtime process; it does not copy or reimplement its core.
- **Nodecode RPC is the initial integration direction.** A long-lived RPC connection is preferred over starting one runtime per prompt. The protocol, runtime startup, distribution, and compatibility on all target operating systems must be proven in Issue #21.
- **Nodecode Cells are narrow extensions.** They can provide Nodecode-native commands/hooks, but run with the authority of the Nodecode process. They are not a sandbox and must not perform privileged host operations.
- **Hybrid AI is the strategy.** LLMs handle natural-language understanding, reasoning, and language generation. Deterministic Rust services handle policy, validation, execution, scheduling, and state.
- **Security is externally enforced.** Nodecode has no built-in sandbox. No interactive real-Nodecode session or host automation runs on an OS until its OS-specific isolation and broker boundary pass tests (#22 for Windows; #29 for Linux/macOS). A separate process or a text-only UI is not a security boundary.

## 2. Important terminology and runtime semantics

"Independent runtime" means Nodecode remains its own upstream runtime/process, supervised and connected by the Rust host. It does **not** automatically mean spawning one Nodecode process for every logical agent.

Initial agent independence is logical: distinct roles, context, permissions, and sessions within the Nodecode organism. Separate Nodecode processes may be introduced only when isolation, fault containment, or measured resource behavior justifies them.

A Nodecode Cell is not the same thing as a Viraz Skill. A Cell extends Nodecode inside its process. A Viraz Skill is a reviewed Viraz workflow/package that can request only registered, scoped capabilities through the Rust application and broker.

## 3. Specification map

| Document | Responsibility |
|---|---|
| [VISION.md](VISION.md) | Mission, product promise, non-goals, success criteria |
| [PRODUCT.md](PRODUCT.md) | User-visible behavior, scenarios, first-release scope |
| [IMPLEMENTATION_PLAN.md](IMPLEMENTATION_PLAN.md) | Planned repository structure and ordered build sequence |
| [ARCHITECTURE.md](ARCHITECTURE.md) | Rust host, Nodecode Core, RPC, trust and process boundaries |
| [COMPONENTS.md](COMPONENTS.md) | Service responsibilities, contracts, events, broker and task lifecycle |
| [SECURITY.md](SECURITY.md) | Threat model, per-OS isolation, permissions, approvals, fail-closed rules |
| [INTEGRATIONS.md](INTEGRATIONS.md) | Nodecode integration, providers, external data flows and network permissions |
| [MODELS.md](MODELS.md) | Hybrid AI strategy, model ownership, resource policy and evaluation |
| [VOICE.md](VOICE.md) | Audio ownership, wake-word, PTT, STT and TTS |
| [UX.md](UX.md) | Voice, desktop, CLI, approvals, localization and accessibility |
| [DATA.md](DATA.md) | Persistence, schema, backup, export, migration and recovery |
| [MEMORY.md](MEMORY.md) | Ephemeral context, durable memory, provenance, retention and deletion |
| [SKILLS.md](SKILLS.md) | Viraz Skills, Nodecode Cells, trust and lifecycle distinctions |
| [TESTING.md](TESTING.md) | Contract, integration, security, platform and benchmark requirements |
| [REQUIREMENTS.md](REQUIREMENTS.md) | Stable requirement IDs and Issue traceability |
| [DECISIONS.md](DECISIONS.md) | Accepted direction, proposals, open choices and validation status |
| [ROADMAP.md](ROADMAP.md) | Phases, dependencies, release gates and exit criteria |
| [GLOSSARY.md](GLOSSARY.md) | Shared terminology |
| [IDIOS-INTEGRATION.md](IDIOS-INTEGRATION.md) | Public product boundary, runtime IPC, host capabilities, data ownership, compatibility and failure behavior |
| [NODECODE-ISOLATION.md](NODECODE-ISOLATION.md) | Selected Windows, Linux and macOS isolation architecture, fail-closed behavior and release gates |

## 4. Non-negotiable invariants

1. No interface has its own authorization implementation.
2. Nodecode and model output are untrusted with respect to host authority.
3. All host side effects pass through Rust policy and a narrow broker.
4. Nodecode and Cells never receive implicit access to unrestricted host resources.
5. No host automation is enabled on a platform until its actual OS-enforced isolation has been tested.
6. Unknown, stale, malformed, or mismatched authorization fails closed.
7. No raw audio retention or remote transmission by default.
8. A Nodecode Cell is not a sandbox; a manifest is not a permission grant.
9. Deterministic tasks do not call an LLM without a reason.
10. A task result reflects actual executor state, never a model's claim of success.
11. Memory, skills, datasets, and model weights have separate lifecycles.
12. Decisions are not marked validated until reproducible evidence exists.

## 5. Status vocabulary

- **Accepted direction:** agreed architectural/product direction.
- **Proposed:** recommendation awaiting review or evidence.
- **Open:** requires research, a user decision, or a prototype.
- **Validated:** demonstrated with reproducible evidence on the target environment.
- **Implemented:** present in source and covered by the appropriate tests.
- **Released:** packaged, documented, and passed the release gates.

A GitHub Issue being open or closed does not itself establish that a requirement is implemented.

## 6. Change control

A focused clarification updates its owning document and requirement traceability. A consequential architectural choice receives a decision record with alternatives, rationale, risks, consequences, and validation evidence. Keep one canonical Issue per unit of work; use related-issue links instead of duplicated work items.

## IDIOS product integration

Viraz is integrated into IDIOS as an independently owned product runtime. IDIOS is an additional host, not Viraz's owner or a replacement for the standalone Viraz application. See [IDIOS Integration](IDIOS-INTEGRATION.md) and the canonical [Product Integration Contract](https://github.com/Idios-hub/spec/blob/main/docs/contracts/product-integration.md).

## Platform and development specifications

- [Platform support matrix](PLATFORMS.md)
- [Development workflow](DEVELOPMENT.md)
