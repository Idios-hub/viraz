# Viraz

**Viraz is a personal, Windows-first assistant with voice, desktop, and CLI interfaces, built around a Rust host and the real upstream Nodecode Core runtime.**

Viraz is one assistant, not three separate applications. Its interfaces share one task model, data layer, authorization policy, and execution path. The language model reasons and proposes; deterministic Viraz services decide what may run.

> **Project status — architecture/specification baseline.** The repository is still specification-first. The architecture direction is selected, but no production implementation, Windows isolation boundary, provider, GUI toolkit, database, or installer has been validated yet.

## Architecture at a glance

| Layer | Responsibility |
|---|---|
| **Viraz Host — Rust** | Application lifecycle, CLI/Desktop/voice interfaces, Windows integration, deterministic services, approvals, policy, audit, data ownership, resource limits, and host-operation broker. |
| **Nodecode Core — upstream project** | The actual agent runtime: agent turn loop, sessions, model-facing reasoning and Nodecode-native runtime behavior. Viraz integrates with it; it does not copy or reimplement it. |
| **Nodecode RPC bridge — Rust** | Supervises a long-lived Nodecode RPC connection and translates its commands/events into versioned Viraz contracts. |
| **Nodecode Cells — Common Lisp** | Small Viraz-owned extensions for Nodecode-native hooks/commands only. Cells are not a sandbox and do not receive privileged Windows execution. |
| **Security boundary** | Windows-enforced isolation around Nodecode and any untrusted executable extension, plus a narrow Rust broker. This boundary must be demonstrated before host automation is enabled. |

### Why Nodecode is a separate runtime

Viraz intends to use the real upstream Nodecode Core, not a copied implementation or a home-grown replacement. The current integration direction is a managed, long-lived Nodecode RPC process. A supported native Rust SDK or embeddable library has not been established; Issue #21 validates the supported integration surface and Windows lifecycle.

Nodecode Cells execute inside the Nodecode process with that process's authority. Nodecode documents that it does not provide a built-in sandbox. A Rust policy check alone cannot protect the host if Nodecode can independently access host resources. Issue #22 and Issue #4 therefore block privileged host automation until an external Windows isolation boundary has passed denial-path tests.

- Upstream project: https://github.com/nodecode-ai/nodecode
- Nodecode documentation: https://nodecode.ai/docs

## Product principles

1. **One assistant, three interfaces.** Voice, desktop, and CLI call shared Rust services and cannot create separate permission paths.
2. **Real Nodecode, not a fork.** Nodecode owns the agent runtime; Viraz owns the Windows application and its security policy.
3. **Hybrid intelligence.** Use language models where language or reasoning is needed. Use deterministic code for validation, authorization, scheduling, file/process operations, state transitions, and auditing.
4. **Local-first, not local-only.** Prefer local providers when their quality and resource costs are acceptable. Remote providers are explicit and data-flow aware.
5. **The model has no authority.** A proposal is not permission. Only the Rust policy/broker path can authorize host operations.
6. **Fail closed.** If isolation, approval, or broker validation is unavailable, the operation is denied.
7. **Privacy by default.** Wake-word monitoring is optional; PTT remains independent; raw audio is not retained or transmitted by default.
8. **Observable and reversible.** Users can inspect task state, approvals, memory, providers, skills, and audit history; risky changes have recovery paths.

## Planned repository structure

This is the **target structure**, not a claim that these directories already exist. Create directories only when their phase begins; keep the first Rust workspace small.

~~~text
viraz/
├── README.md
├── LICENSE
├── spec/
│   ├── README.md
│   ├── VISION.md
│   ├── PRODUCT.md
│   ├── IMPLEMENTATION_PLAN.md
│   ├── ARCHITECTURE.md
│   ├── COMPONENTS.md
│   ├── SECURITY.md
│   ├── INTEGRATIONS.md
│   ├── MODELS.md
│   ├── VOICE.md
│   ├── UX.md
│   ├── DATA.md
│   ├── MEMORY.md
│   ├── SKILLS.md
│   ├── TESTING.md
│   ├── REQUIREMENTS.md
│   ├── DECISIONS.md
│   ├── ROADMAP.md
│   └── GLOSSARY.md
├── crates/                       # Rust workspace, introduced incrementally
│   ├── viraz-app/                # Application services and task lifecycle
│   ├── viraz-nodecode/            # Nodecode process supervisor and RPC adapter
│   ├── viraz-policy/              # Deterministic authorization and approvals
│   ├── viraz-broker/              # Narrow, typed host-capability broker
│   ├── viraz-data/                # Persistence, migrations, memory, indexes
│   ├── viraz-windows/             # Windows-specific adapters and isolation checks
│   ├── viraz-cli/                 # Terminal interface
│   ├── viraz-desktop/             # Desktop interface (toolkit TBD)
│   └── viraz-voice/               # Capture, PTT, wake, STT/TTS orchestration
├── cells/                        # Viraz-owned Nodecode Cells (Common Lisp/ASDF)
│   └── viraz/
├── skills/                       # Reviewed Viraz workflow packages/manifests
├── tests/
│   ├── contract/
│   ├── integration/
│   ├── security/
│   ├── e2e/
│   └── fixtures/
├── benchmarks/                   # Model, speech, startup, memory and latency data
├── tools/                        # Developer scripts and local validation
└── packaging/                    # Windows installer/update assets
~~~

Nodecode itself is an upstream dependency/runtime, not a source subtree to copy into this repository. The exact distribution model—bundled, separately installed, or provisioned by Viraz—remains open until the Windows integration and licensing checks are complete. The initial Rust workspace may start with fewer crates and split only when boundaries are exercised by tests.

## First implementation slice

The first useful proof is deliberately small:

1. A Rust CLI accepts a text request.
2. Rust starts or attaches to one real Nodecode RPC process.
3. Nodecode handles the agent turn and streams events back.
4. A typed tool proposal reaches the Rust policy layer.
5. The policy layer denies by default or authorizes a harmless, read-only demonstration capability.
6. The result is returned to Nodecode and shown by the CLI.

This slice does **not** grant Nodecode arbitrary shell, filesystem, credential, network, or administrator access. The security boundary must be validated before any privileged or side-effecting Windows capability is exposed.

## Build plan

The staged plan and exit criteria are in [spec/ROADMAP.md](spec/ROADMAP.md). The detailed implementation order and target tree are in [spec/IMPLEMENTATION_PLAN.md](spec/IMPLEMENTATION_PLAN.md).

Recommended first work:
- [Issue #21 — Prove Rust-to-Nodecode Core integration](https://github.com/m-mdy-m/viraz/issues/21)
- [Issue #22 — Establish Nodecode isolation boundary](https://github.com/m-mdy-m/viraz/issues/22)
- [Issue #4 — Windows security and sandbox proof](https://github.com/m-mdy-m/viraz/issues/4)
- [Issue #10 — Shared contracts and orchestration](https://github.com/m-mdy-m/viraz/issues/10)

## Specification guide

Start with [the implementation plan](spec/IMPLEMENTATION_PLAN.md), then read:
- [Vision and product behavior](spec/VISION.md), [Product requirements](spec/PRODUCT.md)
- [Architecture](spec/ARCHITECTURE.md), [Component contracts](spec/COMPONENTS.md)
- [Security and isolation](spec/SECURITY.md), [Nodecode and provider integration](spec/INTEGRATIONS.md)
- [Models](spec/MODELS.md), [Voice](spec/VOICE.md), [UX](spec/UX.md)
- [Data](spec/DATA.md), [Memory](spec/MEMORY.md), [Skills and Cells](spec/SKILLS.md)
- [Testing](spec/TESTING.md), [Requirements](spec/REQUIREMENTS.md)
- [Decisions](spec/DECISIONS.md), [Roadmap](spec/ROADMAP.md), [Glossary](spec/GLOSSARY.md)

## Decisions still open

The architecture direction is set, but implementation choices still require evidence: Nodecode version and distribution, Windows isolation mechanism, GUI toolkit, database/index, audio APIs, wake-word/STT/TTS providers, model choices, credentials store, and installer/update mechanism. An Issue is a work request, not proof that a decision has been validated or implemented.

## License

This is a private, proprietary project. See [LICENSE](LICENSE).