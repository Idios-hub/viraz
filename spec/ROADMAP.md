# Viraz Roadmap

> Phases are ordered by dependency and evidence, not calendar estimates. A phase is complete only when its exit criteria are demonstrated.

## Phase 0 — Align architecture and specifications (COMPLETE)

- [x] Record Rust as Viraz Host language.
- [x] Record the real upstream Nodecode Core as the agent runtime.
- [x] Define the RPC/process boundary, logical agent independence and Cell/Skill distinction.
- [x] Define the Nodecode authority risk and security gate.
- [x] Align requirements and Issue traceability.
- [x] Pin the initial upstream compatibility baseline and select platform isolation targets in spec ADR-0022/0024.

**Exit (met):** README and specifications agree; no document assumes Nodecode Cells are sandboxed or the runtime has been implemented. Cross-product integration ownership is specified in spec ADR-0012/0015/0020.

## Phase 1 — Nodecode integration feasibility

- Use official upstream Nodecode v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e; verify the platform asset SHA-256 from the canonical supply-chain policy.
- Verify SBCL/runtime prerequisites on Windows, Linux and macOS and supported launch modes.
- Prototype a Rust supervisor for one long-lived RPC connection.
- Validate streaming frames, sessions, cancellation, interruption, state reads, shutdown and crash recovery.
- Validate the documented long-lived RPC interface and Cell compatibility. A native SDK is not required for v1; do not make integration depend on an undocumented embedded API.
- Measure runtime startup/idle resource cost.

**Exit:** a Rust POC communicates with real Nodecode for multiple turns inside a disposable, restricted test environment and documents compatibility/limitations. No user files, credentials, unrestricted network or host capabilities are available to the POC.

**Tracking:** #21, with #13 for per-OS runtime lifecycle.

## Phase 2 — per-platform OS security feasibility

- Threat-model Nodecode eval, Cells, child processes, files, credentials and network.
- Implement the selected OS-specific isolation targets from spec ADR-0024: Windows AppContainer + Job Object; Linux Landlock + seccomp + restricted namespaces; macOS signed App Sandbox helper.
- Prove prohibited direct access is blocked.
- Verify fail-closed behavior on isolation/broker failure.

**Exit:** OS-enforced isolation passes real denial-path tests independently on every target OS. No model-driven Nodecode turns or host automation run on an OS before this gate passes; unsupported OS builds report the runtime unavailable.

**Tracking:** #4, #22.

## Phase 3 — Rust application foundation and CLI

- Build the Host/CLI against fake RPC fixtures before isolation; real Nodecode sessions run only after the relevant OS passes Phase 2.
- Create the minimal Rust workspace.
- Define app/session/task/event contracts and versioning.
- Integrate the Nodecode bridge.
- Implement CLI conversation, streaming, cancellation and diagnostics.

**Exit:** Rust Host/CLI contracts, streaming, cancellation, supervisor and failure behavior pass using test fixtures; real Nodecode turns are enabled only on OSes that passed Phase 2 isolation. No real Nodecode session runs on an unproven OS.

**Tracking:** #10, #13, #21.

## Phase 4 — Policy, approvals and safe broker

- Define typed capabilities and schemas.
- Implement deterministic policy, approval and action fingerprints.
- Add authenticated broker IPC and bounded executors.
- Add audit, idempotency, cancellation and partial-outcome handling.

**Exit:** a harmless read-only capability completes end-to-end; invalid, denied and unapproved proposals never execute.

**Tracking:** #4, #9, #10, #12, #22.

## Phase 5 — Data and memory foundation

- Choose storage after equivalent Windows, Linux, and macOS comparisons.
- Implement settings, task state, category-separated history and user-approved memory.
- Add retention, inspect/correct/delete/export and migrations.
- Add backup, restore preview, integrity and recovery.

**Exit:** data lifecycle and migration/recovery tests pass.

**Tracking:** #7, #11, #20.

## Phase 6 — Hybrid model and resource validation

- Define Nodecode/host provider ownership.
- Benchmark supported local models and embeddings on target hardware.
- Define concurrency, model loading and low-memory behavior.
- Evaluate optional small auxiliary models.
- Defer custom training without evidence.

**Exit:** measured default/fallback model strategy and resource budgets.

**Tracking:** #5, #12, #18, #21.

## Phase 7 — Cross-platform read-only host tools

- Add bounded system information, process inspection, approved app discovery and scoped file search/read.
- Validate isolation and broker scopes for every executor.
- Add denied-path and audit tests.

**Exit:** useful read-only tasks work under the verified boundary.

**Tracking:** #4, #9, #10, #12, #22.

## Phase 8 — Voice

- Implement explicit PTT capture.
- Benchmark and add Persian/English STT.
- Add optional TTS and interruption/device management.
- Add local wake-word only after PTT reliability.

**Exit:** PTT-only zero-capture-before-activation test passes; speech failures do not cause duplicate side effects.

**Tracking:** #1, #2, #3, #12.

## Phase 9 — Desktop

- Compare GUI framework options.
- Implement conversation, activity, approvals, settings, providers, memory and Skills.
- Validate RTL/LTR, accessibility, keyboard use and task state.

**Exit:** desktop uses the same Rust services and policy as CLI, with no bypass.

**Tracking:** #6, #17.

## Phase 10 — Skills, Cells and integrations

- Add a minimal Viraz Cell only where Nodecode-native hooks are needed.
- Add declarative/reviewable Viraz Skills through registered capability calls.
- Add selected web, reminder and external providers.
- Test prompt injection, revoked access, compatibility and rollback.

**Exit:** no extension has ambient host authority; provider data flows are visible and consented.

**Tracking:** #8, #15, #16, #18, #21, #22.

## Phase 11 — Wake-word and broader automation

- Add optional local wake-word and false-trigger protection.
- Add reviewed side-effecting host operating-system operations with exact approvals.
- Expand capability catalog only after risk-specific tests.

**Exit:** PTT remains independent; high-impact actions require approval; direct access is blocked; duplicate operations are prevented.

**Tracking:** #1, #4, #9, #12, #22.

## Phase 12 — Packaging and release

- Define Nodecode/SBCL provisioning and version pinning.
- Build per-OS installer, update, rollback, crash recovery and uninstall.
- Validate clean/offline install, upgrade, failed upgrade and data migration.
- Publish supported hardware/provider compatibility.

**Exit:** repeatable install/update/rollback; data and permissions survive according to explicit user choice.

**Tracking:** #13, #20, #21.

## Phase 13 — Controlled evolution

- Add consented experience capture, redaction and dataset curation.
- Improve memory review and Skill drafting.
- Evaluate candidate models and versioned rollbacks.
- Keep memory, Skills/Cells, datasets and weights separate.

**Exit:** no silent training or self-promotion; all candidates have reproducible evaluation and rollback.

**Tracking:** #5, #7, #8, #12, #20.

## Critical dependencies

- Phase 1 (RPC compatibility) and Phase 2 (OS isolation) can run in parallel in controlled test environments. Real Nodecode model turns remain disabled on an OS until Phase 2 passes.
- Phase 3 can develop Host/CLI behavior against fake runtimes before isolation, but real Nodecode model turns are blocked until the OS-specific isolation proof passes.
- Phase 4 and 7 are blocked on Phase 2 security evidence. Phase 4 may build typed policy/broker contracts and tests with fakes but cannot execute live Nodecode proposals before isolation.
- GUI and voice must reuse the application API and broker, never build their own policy.
- Custom model training, wake-word and broad automation are not first-milestone requirements.

## Issue map

| Issue | Area |
|---|---|
| #1 | cross-platform audio capture, PTT and wake-word |
| #2 | Persian/English STT evaluation |
| #3 | TTS interface and evaluation |
| #4 | per-platform OS security and sandbox validation |
| #5 | Hybrid local model/resource benchmarks |
| #6 | Desktop GUI |
| #7 | Memory/privacy lifecycle |
| #8 | Viraz Skills and Nodecode Cell lifecycle |
| #9 | cross-platform capability and MVP boundary |
| #10 | Rust application contracts and orchestration |
| #11 | Storage and knowledge index |
| #12 | Tests, evaluation and observability |
| #13 | per-OS packaging and runtime lifecycle |
| #15 | Web retrieval and untrusted content |
| #16 | Reminders and scheduling |
| #17 | Persian/English UX and accessibility |
| #18 | Provider and credential boundaries |
| #20 | Backup, export/import and recovery |
| #21 | Real Nodecode Core integration |
| #22 | Nodecode isolation and Rust broker boundary |

#14 is a closed duplicate of #13; #19 is a closed duplicate of #20.