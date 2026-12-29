# Viraz Implementation Plan

> Platform target: Windows, Linux, and macOS. All phases must account for the three targets; platform-specific support is gated by independent evidence.

> This is the intended build sequence and repository layout. It is not a claim that the source tree already exists. The first milestone is an integration/security proof, not a broad assistant implementation.

## 1. Architecture we are building

### Viraz Rust Host

The Rust host owns the product:

- Application startup, shutdown, configuration, local profile and lifecycle.
- Shared application API, sessions, task state and event delivery.
- CLI, desktop and voice interface adapters.
- OS-specific devices, files, process inspection and approved OS adapters.
- Deterministic policy, approvals, tool registry, broker and audit.
- Storage, user-approved memory, knowledge metadata and migrations.
- Resource budgets, concurrency, cancellation and provider lifecycle.

### Upstream Nodecode Core

Nodecode remains the actual agent runtime:

- Agent turn loop and runtime semantics.
- Nodecode sessions and model-facing execution.
- Nodecode-native evaluation and Cells.
- Agent-level reasoning, planning and language interaction.

Viraz must not copy Nodecode's implementation or build a parallel agent loop. The initial host integration uses the documented long-lived RPC interface, subject to the proof in Issue #21. The v1 boundary is the documented long-lived RPC process. A native SDK is not required and is not a v1 blocker.

### Agent independence

Start with logically independent agents represented by distinct Nodecode sessions/roles, each with its own context, task identity and scoped capabilities. A separate OS process per agent is not the default. Add additional Nodecode processes only for a demonstrated isolation, crash-containment or resource requirement.

### Cells and Skills

- **Nodecode Cell:** Common Lisp/ASDF extension loaded by Nodecode. Use only for thin Nodecode-native integration.
- **Viraz Skill:** reviewed workflow/package that calls registered Viraz capabilities through typed interfaces.
- Neither a Cell nor a Skill receives privileges because it declares them. All actual grants are enforced outside the extension.
- Nodecode Cells execute with Nodecode's process authority; they cannot be treated as an isolation mechanism.

## 2. Proposed repository structure

Create this tree incrementally. Do not create empty packages for every future subsystem at the beginning.

~~~text
viraz/
├── README.md
├── LICENSE
├── Cargo.toml                    # Workspace root, created in Rust foundation phase
├── Cargo.lock
├── rust-toolchain.toml            # Only if a toolchain pin is justified
├── crates/
│   ├── viraz-app/                 # Application services, task/session coordination
│   ├── viraz-nodecode/            # Nodecode process supervisor and RPC protocol adapter
│   ├── viraz-policy/              # Policy decisions, approvals, action fingerprints
│   ├── viraz-broker/              # Typed, bounded host-capability interface
│   ├── viraz-data/                # Persistence, migrations, memory, indexes
│   ├── viraz-platform/             # Shared OS contracts and platform adapter dispatch
│   ├── viraz-cli/                 # CLI interface
│   ├── viraz-desktop/             # Desktop interface; framework selected after prototype
│   └── viraz-voice/               # Capture lifecycle, PTT, wake, STT/TTS adapters
├── cells/
│   └── viraz/                     # Thin Common Lisp/ASDF Cells for Nodecode
├── skills/
│   ├── built-in/                  # Reviewed declarative/workflow skills
│   └── examples/
├── config/
│   └── schemas/
├── tests/
│   ├── contract/
│   ├── integration/
│   ├── security/
│   ├── e2e/
│   └── fixtures/
├── benchmarks/
│   ├── models/
│   ├── speech/
│   └── platform/
├── tools/                         # Developer tooling; never runtime authority
├── packaging/
│   ├── windows/
│   ├── linux/
│   └── macos/
└── spec/
    └── ...
~~~

### Initial workspace rule

The first Rust code should be a small workspace around only the proven boundaries: application/domain contracts, Nodecode RPC adapter, and policy/broker interfaces. Split out data, platform-specific adapters, CLI, desktop, voice and provider crates when their APIs are sufficiently clear and independently testable. Avoid premature micro-crates and avoid creating an empty architecture for features not yet designed.

The Nodecode runtime is an external upstream dependency. Do not vendor its source into this repository. The distribution strategy must pin a known version and verify provenance, license, runtime prerequisites and compatibility.

## 3. Build sequence from zero to release

### Step 0 — Architecture and requirement baseline

**Work:** align README and specification; define responsibilities, trust boundaries, requirement IDs, Issue links, non-goals and release gates.

**Exit:** no document claims that Nodecode is merely a Cell plugin, no document assumes a Nodecode sandbox, and no document says Rust/Nodecode integration is still undecided.

**Tracking:** Issues #9, #10, #21, #22.

### Step 1 — Nodecode integration feasibility spike

**Work:**
- Use official upstream Nodecode v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e; verify the asset digest against the canonical supply-chain policy.
- Verify runtime prerequisites on each target OS and launch behavior.
- Build a tiny Rust process supervisor for one long-lived RPC connection.
- Validate JSON-lines framing, stdout/stderr separation, session replay, streaming events, cancellation, interruption, state reads, process exit and restart.
- Validate the documented RPC behavior and Cell compatibility. Do not block v1 on an undocumented embedded SDK.
- Measure startup and idle memory.

**Not in scope:** host shell access, broad filesystem access, autonomous OS actions, or a production UI. This proof must run inside a disposable restricted environment; it must not inherit the developer's user profile, credentials or unrestricted network.

**Exit:** a Rust proof-of-concept talks to the pinned real upstream runtime inside a disposable restricted environment with no user files, secrets, writable workspace or unrestricted network; it performs multiple turns over one connection, handles failures, and documents the stable/unstable protocol surface.

**Tracking:** Issue #21.

### Step 2 — Cross-platform OS security and isolation feasibility

Run in parallel with Step 1, but keep privileged automation disabled.

**Work:**
- Threat-model Nodecode eval, Cells, model-generated code, child processes, credentials, filesystem and network.
- Implement the selected platform mechanisms from spec ADR-0024: Windows AppContainer + Job Object; Linux Landlock + seccomp + restricted namespaces; macOS signed App Sandbox helper.
- Build a minimal denial-path prototype: Nodecode must not read or modify prohibited host data or launch prohibited processes directly.
- Verify that only explicit, bounded broker requests can reach approved capabilities.
- Test failure and degraded-isolation behavior.

**Exit:** a real OS-enforced boundary is demonstrated independently on Windows, Linux, and macOS. No interactive model-driven Nodecode session runs on an OS before its own isolation proof passes. No interactive real-Nodecode session or host automation runs on an OS before its own isolation tests pass. Until then use fixtures or an isolated disposable test environment with no user data, secrets or unrestricted network.

**Tracking:** Issues #4 and #22.

### Step 3 — Rust application foundation and text-first CLI

**Work:**
- Create the minimal Cargo workspace.
- Define typed conversation/session/task/event contracts.
- Add Nodecode supervisor/RPC adapter from the feasibility spike.
- Implement CLI input/output and streaming.
- Add health, cancellation, shutdown and redacted diagnostics.
- Define version compatibility and runtime provisioning.

**Exit:** Rust Host/CLI contracts, streaming, cancellation, supervisor and failure behavior pass using test fixtures. Real Nodecode turns are enabled only on operating systems that passed the selected isolation proof; no real session runs on an unproven OS.

**Tracking:** Issues #10, #13, #21.

### Step 4 — Policy, approvals and broker

**Work:**
- Define registered tool IDs and strict schemas.
- Implement deterministic allow/deny/approval decisions.
- Bind approval to exact action, arguments, target, request/session and expiry.
- Add typed broker protocol and bounded executors.
- Add audit events, idempotency, cancellation and partial-result handling.
- Verify no interface or Cell can bypass policy.

**Exit:** a harmless read-only capability works through Nodecode proposal → Rust validation → policy → broker → result. Invalid and unapproved proposals never execute.

**Tracking:** Issues #4, #9, #10, #12, #22.

### Step 5 — Data foundation and user-controlled memory

**Work:**
- Choose storage only after a cross-platform comparison.
- Implement versioned settings and operational state.
- Separate conversations, ephemeral context, durable memory, document metadata and audit.
- Add user review/correction/export/deletion paths.
- Add migration, backup, restore preview and corruption recovery.

**Exit:** data lifecycle tests pass; original user files are never mutated by indexing; secrets are excluded from ordinary storage and exports.

**Tracking:** Issues #7, #11, #20.

### Step 6 — Hybrid model and resource strategy

**Work:**
- Establish Nodecode's model-provider ownership and configuration boundary.
- Benchmark candidate local models on the actual machine.
- Measure cold start, warm latency, context behavior, RAM/VRAM, CPU/GPU and concurrent-load pressure.
- Keep deterministic routing/policy/scheduling in Rust.
- Evaluate small models only for bounded language tasks where they measurably help.
- Defer custom 30M/50M training unless it has a defensible dataset and success threshold.

**Exit:** a default/fallback model strategy is supported by reproducible evidence and fits a stated resource budget.

**Tracking:** Issues #5, #12, #18, #21.

### Step 7 — Cross-platform read-only capability set

**Work:** system information, selected process inspection, approved application discovery/launch, and strictly scoped file listing/search/read where permitted. Every tool has a schema, permission, output bound, timeout and test suite.

**Exit:** the first useful read-only tasks pass functional, denial-path, resource and audit tests on each target OS.

**Tracking:** Issues #4, #9, #10, #12.

### Step 8 — Voice input/output

**Order:** PTT capture → STT benchmark and adapter → optional TTS → interruption/device handling → optional local wake-word.

**Work:** Rust owns microphone and speaker lifecycle. Nodecode receives only the transcript/context required for a turn, never direct microphone authority by default. PTT-only mode must prove zero capture before activation.

**Exit:** PTT and text work independently of wake-word; voice failures cannot duplicate host actions; Persian/English quality and latency are measured.

**Tracking:** Issues #1, #2, #3, #12.

### Step 9 — Desktop control center

**Work:** compare GUI frameworks; implement conversation, task/activity, approval, provider, memory, skill and privacy views. Desktop uses the same application API and policy as CLI.

**Exit:** core workflows are keyboard accessible, Persian RTL/English LTR are readable, and no desktop action can bypass the broker.

**Tracking:** Issues #6, #17.

### Step 10 — Skills, Cells and external integrations

**Work:**
- Add reviewed Viraz Skills and the smallest necessary Nodecode Cells.
- Define compatibility, provenance, pinning, review, enable/disable, revoke and rollback.
- Add web search/retrieval, reminders and selected integrations through scoped providers.
- Treat all retrieved content as untrusted.
- Keep Cell execution within the externally enforced Nodecode isolation boundary.

**Exit:** skills cannot expand permissions; external data flows are explicit; prompt injection, revoked capability and rollback tests pass.

**Tracking:** Issues #8, #15, #16, #18, #21, #22.

### Step 11 — Wake-word and broader approved automation

**Work:** optional local wake-word, false-trigger testing, reviewed write operations, process actions and other host OS capabilities through platform adapters. Require exact approval for out-of-boundary and high-impact operations.

**Exit:** wake-word is visibly opt-in; PTT remains independent; destructive operations are guarded; duplicate execution and direct-access bypass tests pass.

**Tracking:** Issues #1, #4, #9, #12, #22.

### Step 12 — Packaging and release hardening

**Work:** per-OS installers/provisioning, Nodecode runtime distribution, integrity/version checks, update/rollback, startup preferences, crash recovery, offline behavior, uninstall and migration.

**Exit:** clean install, upgrade, failed upgrade, rollback and uninstall are repeatable; user data is preserved or removed only according to documented choices.

**Tracking:** Issues #13, #20, #21.

### Step 13 — Controlled evolution

**Work:** consented experience collection, redaction, memory review, skill drafting, evaluation dataset curation, candidate-model evaluation and rollback. These remain separate pipelines.

**Exit:** no silent training, no self-promotion, reproducible candidate comparison and recoverable releases.

**Tracking:** Issues #5, #7, #8, #12, #20.

## 4. Critical ordering rules

- Step 1 and Step 2 may be researched in parallel; neither grants host automation.
- Step 3 may build the CLI and text interface against fake runtimes before isolation, but real Nodecode turns are blocked until the relevant OS isolation proof passes.
- Step 4 and Step 7 must not expose host actions until Step 2 has passed.
- Voice and GUI are later adapters, not separate cores.
- Do not train a custom model before measuring the baseline.
- Do not build a large skill ecosystem before the capability broker and isolation model work.
- Do not select database, GUI toolkit, audio framework or installer by preference alone; use a reproducible native proof on each target OS and record the result.

## 5. Definition of done for the product

Viraz is ready for its first stable release only when:
- CLI, desktop and voice use the same Rust services and policy.
- Real Nodecode Core integration is version-pinned, supervised and tested.
- The Nodecode authority boundary is externally enforced and verified on supported each supported target OS.
- Host tools are typed, scoped, auditable, cancellable and fail closed.
- Memory/data lifecycle, migration, backup and recovery are tested.
- Persian/English text and speech workflows meet documented quality thresholds.
- Performance/resource budgets are measured on supported hardware.
- Installer, update, rollback and uninstall are repeatable.
- Documentation accurately distinguishes implemented, validated, planned and deferred features.

## 6. Immediate next action

Start with the paired feasibility work in Issues #21 and #22. Do not begin broad application implementation until the team knows how Rust will supervise the real Nodecode runtime and whether each target OS can enforce the required authority boundary.

## Cross-platform delivery rule

Do not implement Windows first and retrofit Linux/macOS later. Define the shared platform contract before adding OS-specific capabilities. For every capability, record availability, permission behavior, failure semantics and tests for all three targets. A feature may be unavailable on one OS, but must not silently fall back to a weaker permission model.

The Nodecode feasibility spike must test runtime installation, launch, RPC framing, cancellation, process supervision, Cells and resource use on each OS. Isolation proof is separate per OS. Packaging and CI must include Windows, Linux and macOS; a green build on one runner does not establish support on the others.
