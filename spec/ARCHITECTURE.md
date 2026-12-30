# Viraz Architecture

> Platform target: Windows, Linux, and macOS. Shared product behavior belongs in Rust; operating-system behavior belongs behind platform adapters. Support is not validated until each platform passes its own integration and security tests.

> **Selected direction:** Rust application host + real upstream Nodecode Core as an independently managed agent runtime. This is an architectural decision, not a claim that the integration or security boundary has already been validated.

## 1. System shape

Viraz is one cross-platform personal assistant presented through voice, desktop and CLI. All interfaces connect to shared Rust application services.

### Responsibility split

**Viraz Host (Rust)**
- Owns application lifecycle, configuration, local user state and shutdown.
- Owns interface adapters and shared application/task contracts.
- Owns deterministic host capabilities through platform adapters and external provider adapters that belong to the product.
- Owns policy, approval, broker dispatch, audit and data lifecycle.
- Owns resource limits, concurrency, cancellation and process supervision.
- Does not reimplement Nodecode's agent loop.

**Nodecode Core (upstream SBCL/Common Lisp runtime)**
- Owns the agent runtime and turn execution.
- Owns Nodecode sessions and Nodecode-native behavior.
- Provides the reasoning/runtime environment that Viraz talks to.
- Is treated as an external process with a versioned integration boundary.
- Is not assumed to be safe merely because it is a separate process.

**Nodecode RPC bridge (Rust)**
- Maintains a long-lived RPC connection.
- Encodes commands and decodes streamed frames/events.
- Maps Nodecode turn/session state to Viraz task/event contracts.
- Handles process readiness, interruption, cancellation, shutdown, restart and protocol errors.
- Does not grant host capabilities.

**Nodecode Cells (Common Lisp)**
- Extend Nodecode using its native Cell mechanism.
- Are limited to thin Viraz-specific commands/hooks and integration glue.
- Execute inside Nodecode and inherit its authority.
- Are not used as a host-security boundary or as privileged host executors.

## 2. Independent agent semantics

The Nodecode runtime is independent of the Rust implementation: Viraz supervises and communicates with it rather than embedding or copying it.

Logical agent independence initially means:
- Distinct agent role and instructions.
- Distinct Nodecode session/context.
- Distinct task and correlation identifiers.
- Explicitly scoped capability handles.
- Separate lifecycle and cancellation semantics where supported.

It does not mean one OS process per agent by default. Start with one long-lived Nodecode organism and multiple logical sessions if the upstream runtime supports the required isolation. Separate Nodecode processes require evidence of a security, reliability, or resource benefit and must be evaluated against startup/idle memory costs.

## 3. High-level topology

~~~text
Voice Adapter ─┐
Desktop UI ─────┼──> Rust Application API / Task Coordinator
CLI Adapter ────┘                    │
                                     ├──> Rust Policy / Approval
                                     │           │
                                     │           v
                                     │      Rust Host Broker ──> bounded OS/provider executors
                                     │
                                     ├──> Data / Memory / Audit
                                     │
                                     ├──> Voice and Provider Adapters
                                     │
                                     └──> Nodecode RPC Supervisor
                                                  │
                                           long-lived RPC
                                                  │
                                           Nodecode Core
                                                  │
                                           Nodecode Cells
~~~

The diagram shows logical boundaries, not yet a final process topology. The Nodecode side must be placed behind an externally enforced OS-specific isolation boundary before it receives access to any sensitive host resource.

## 4. Nodecode integration

The first integration direction is the upstream long-lived RPC interface:
- Rust starts or attaches to the Nodecode RPC process.
- One connection is kept alive across multiple turns.
- Rust sends typed commands such as start/steer/cancel/interrupt/state requests supported by the selected Nodecode version.
- Rust consumes framed output, streamed deltas, events and turn completion/failure states.
- Session replay and subscriptions are handled according to the documented protocol.
- stdout is protocol-only; stderr is diagnostics. Protocol contamination must be treated as an error.
- The supervisor owns readiness, timeouts, backpressure, shutdown and restart policy.

A native Rust SDK or safe embeddable library is not assumed to exist. Issue #21 must verify the supported API, protocol stability, runtime provisioning and packaging on each target OS, Cell extension compatibility and version policy. Pin a known Nodecode revision/release after the proof.

## 5. Request and execution flow

1. Voice, desktop or CLI submits input to the Rust application API.
2. Rust creates or resumes a task and attaches interface/session metadata.
3. If speech was used, Rust handles capture and STT; Nodecode receives only the transcript/context needed for the turn.
4. The Nodecode bridge sends the turn to the real Nodecode runtime.
5. Nodecode returns language output and, where applicable, a proposed typed capability request.
6. Rust resolves the registered capability, validates schema and canonicalizes its arguments.
7. Rust policy evaluates caller, grant, isolation health, risk and approval requirements.
8. If required, the requesting interface presents exact action/target/arguments and waits for explicit user approval.
9. The Rust broker revalidates the authorization reference immediately before dispatch.
10. A bounded executor runs the operation; the result is validated, audited and returned to Nodecode.
11. Nodecode completes the response; Rust maps runtime state and result to the user interface.

Nodecode can reason and propose. It cannot authorize itself or invoke arbitrary Rust executors.

## 6. Trust boundaries

- **Interface to Rust application:** local application contract; validate all inputs and session identity.
- **Rust to Nodecode:** process/RPC boundary; treat all Nodecode output as untrusted proposals.
- **Nodecode to Cells:** same-process extension boundary, not a security boundary.
- **Nodecode to host broker:** narrow, authenticated, typed IPC only; only available after external isolation proof.
- **Rust broker to platform adapters:** OS-specific execution boundary with per-capability scopes and denial tests.
- **Provider/network:** remote content and responses are untrusted; network grants are separate from filesystem grants.
- **Persistent data:** category-specific access, retention, encryption and deletion.

The most important constraint is that Nodecode has no built-in sandbox. A process running under the user's unrestricted user account on the target OS can potentially use that account's authority directly. Merely placing a Rust approval check in front of intended tool calls does not block direct filesystem/process/network access. See SECURITY.md and Issue #22.

## 7. AI strategy

Hybrid means the assistant uses language models for tasks that need language or reasoning and deterministic code for everything that can be handled reliably without inference.

- Nodecode Core is the agent runtime; its configured model/provider path is the primary agent reasoning route.
- Viraz Rust owns policy, validation, execution, scheduling, resource limits, retries, audit, deterministic classification and routing.
- Small auxiliary local models may be used for bounded tasks only when benchmarked and useful.
- Embeddings are retrieval infrastructure, not an agent runtime.
- Avoid duplicate competing orchestrators or a second model gateway that silently duplicates Nodecode's agent reasoning.
- Remote inference is explicitly configured, data-flow disclosed and policy-controlled.

## 8. Data and lifecycle

Rust owns Viraz product data: settings, conversations/retention policy, durable memory, knowledge metadata, tasks, approvals, audit, provider metadata, Cell/Skill registry metadata and compatibility state.

Nodecode owns its native runtime state/session artifacts as required by upstream. Viraz must document how these are referenced, retained, backed up and migrated without assuming they are the same as Viraz memory. Do not duplicate private context unnecessarily between systems.

## 9. cross-platform requirements

Validate independently on Windows, Linux, and macOS:
- Nodecode and SBCL installation, launch and process supervision.
- Required platform-native runtime prerequisites for the selected Nodecode version.
- Isolation, user/account ACLs, child-process restrictions, network restrictions and broker IPC.
- Microphone, global PTT shortcut, audio devices and desktop startup.
- Resource ceilings for Nodecode, models, voice and concurrent sessions.
- Installer, runtime provisioning, update, rollback and clean uninstall.

An isolation method is not selected until its actual boundary and usability with broker communication have been demonstrated on that operating system. Do not claim equivalent controls across platforms without evidence.

## 10. Explicit non-goals

- Copying or forking Nodecode's agent core into Viraz.
- Rewriting the Nodecode agent runtime in Rust.
- Treating Nodecode Cells as sandboxed plugins.
- Giving Nodecode unrestricted administrator/shell access.
- Starting one heavy Nodecode process for every logical agent without evidence.
- Enabling host automation before external isolation is verified.
- Selecting unbenchmarked models or providers as mandatory dependencies.

## Platform adapter model

The Rust host is shared across all target operating systems. Platform-dependent behavior is exposed through stable Rust traits/contracts and implemented by isolated adapters: Windows, Linux, and macOS. These are target boundaries, not files that already exist. Start with a shared viraz-platform abstraction and add per-OS implementations as each capability is designed and tested. Do not create empty platform crates prematurely.

Nodecode/SBCL availability, packaging, RPC behavior, and Cell compatibility must be verified separately on all three operating systems. Validation on one operating system does not establish support on the others.

## Security parity and release gates

Isolation is OS-specific, not a single cross-platform checkbox. Evaluate and test Windows, Linux, and macOS independently. Candidate mechanisms may include restricted tokens/AppContainer or dedicated accounts on Windows, namespaces/seccomp/cgroups and dedicated users on Linux, and sandbox profiles/seatbelt or app entitlements on macOS. These are candidates only; none is approved by name alone. A platform is not marked supported for host automation until direct filesystem, process, network, child-process, credential and broker-bypass denial tests pass on that platform. If a platform cannot provide the required boundary, keep host automation disabled there.


## HTTP error, idempotency and retry guarantees (ADR-0036)

Viraz's public assistant API follows the common [ADR-0036](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0036-http-error-taxonomy-and-endpoint-retry-guarantees.md), [Operation and Event Semantics](https://github.com/Idios-hub/spec/blob/main/docs/contracts/operation-semantics.md), and [Endpoint Error and Retry Matrix](https://github.com/Idios-hub/spec/blob/main/docs/contracts/endpoint-error-retry-matrix.md).

Viraz session creation, turn submission, and Task cancellation are side-effecting commands and require Idempotency-Key. A same-key/same-request retry returns the original session/Task/Operation identity and latest state; it never creates a second session or submits a duplicate turn. Same key with a different semantic request returns 409 `idempotency_key_reused`. A turn that has an uncertain provider/Nodecode handoff is reconciled through the original Task/child Operation; it is not resubmitted with a new key.

GET assistant profile/session/Task and GET event-stream requests are read-only and safe to repeat. Cancellation is an idempotent request, not proof of rollback; clients query the Task and child Operations for authoritative state. Durable Task/Operation state and effect certainty remain under ADR-0029.

All API errors use RFC 9457 `application/problem+json`, stable machine code/status, request ID and mandatory retry directive. 408/429/503 are pre-admission only; post-dispatch 500/502/504 may have uncertain effects and require same-key receipt recovery or owner reconciliation. The shared control-plane response budget is 15 seconds by default/30 seconds maximum for synchronous replies; token/progress streams and quotas remain under the streaming contract/CPD-013.


## Product runtime identity and discovery (ADR-0038)

When Viraz is integrated into IDIOS, its Rust host is an independently supervised product runtime whose exact installed build must match the active signed IDIOS product lock. Viraz advertises `idios.product-runtime-identity` 1.0.0 in the existing product descriptor's `supported_contracts` and exposes authenticated, private-IPC-only `GET /.well-known/runtime-identity.json`. The response is no-store, challenge-bound with `X-IDIOS-Discovery-Challenge`, and conforms to the common [runtime identity schema](https://github.com/Idios-hub/spec/blob/main/schemas/runtime-identity.schema.json). It reports the exact Viraz product/version/build, protocol, Viraz profile, runtime generation, runtime-instance UUIDv7, platform/architecture and execution model.

The signed IDIOS product lock schema 1.2.0 pins the Viraz package artifact and exact Rust executable path/size/SHA-256 (Viraz's execution model is `native_executable`). It includes a monotonic unsigned-64-bit `lock_generation`; the installer rejects replay of a lower generation or changed lock content under the active generation, and rollback to a prior binary uses a newly signed higher-generation lock. The private active-lock state is persisted using the common [product-runtime-lock-state schema](https://github.com/Idios-hub/spec/blob/main/schemas/product-runtime-lock-state.schema.json), outside profile backups. Its product entry's `additional_contracts` includes `idios.product-runtime-identity` 1.0.0. IDIOS separately pins the same contract under its host contract list. The runtime response is self-reported freshness metadata, not executable proof; it cannot establish or override the signed lock.

For each private IPC connection, IDIOS derives the actual process peer from the OS socket/pipe and verifies the live executable image against the signed launch pin. The host compares `/.well-known/product.json` and `/.well-known/runtime-identity.json` on that same connection and re-verifies after reconnect. A stale PID file, pipe name, command line, or product descriptor is never accepted as process identity. Viraz must report a new runtime-instance ID on every process start and a strictly increasing persisted profile runtime generation; sessions/grants bound to an older generation are invalidated.

The Nodecode process is a separate upstream worker, not the product runtime whose identity is returned by this endpoint. Its artifact identity, Nodecode version/commit and digest remain pinned and supervised independently by Viraz under ADR-0022 and the per-OS isolation gate in ADR-0024. Verifying the Viraz Rust executable does not prove that Nodecode is isolated or approved, and must never relax the Nodecode/Cells sandbox or grant it product IPC access.

A standalone Viraz runtime may be attached by IDIOS only when its exact build and actual process image match the active signed product lock. A mismatched process is not killed or automatically replaced and cannot be bypassed by launching a second writer; IDIOS marks only the assistant integration unavailable until the owner updates/restarts Viraz. A valid runtime replacement uses a new process-instance ID and higher generation. Lower generation, changed process image, same generation with a different process instance, invalid lock/signature or descriptor mismatch fails closed.

This build-consistency check preserves ADR-0025's OS-user trust boundary. It does not claim protection against malicious code running with full privileges as the same interactive OS user. Normative details: [ADR-0038](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0038-product-runtime-identity-and-discovery-integrity.md) and [Runtime Identity Contract](https://github.com/Idios-hub/spec/blob/main/docs/contracts/runtime-identity.md). Implementation, standalone attach and platform conformance remain pending.

## Stream quotas and backpressure (ADR-0037)

Viraz's public assistant API and Nodecode RPC bridge follow the accepted [Stream Resource Limits and Backpressure Policy](https://github.com/Idios-hub/spec/blob/main/docs/contracts/stream-resource-limits.md) and [ADR-0037](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0037-stream-backpressure-and-resource-quotas.md). Streaming limits are enforced per authenticated OS principal, exact Viraz profile and runtime generation; integrated and standalone clients share that profile's quota.

The common per-profile egress ceiling is eight simultaneous streams, including at most four SSE subscriptions, two export artifact/reference-index transfers and up to two snapshot-page responses, subject to the aggregate cap. Viraz may expose lower effective values. Its application/proxy buffer is at most 256 KiB per egress stream and 2 MiB aggregate per process/profile; each durable-event queue is bounded to 128 events and 192 KiB, one envelope is at most 64 KiB, and the ephemeral output queue is 64 KiB within the same 256 KiB per-stream egress budget. Queue high-water pauses upstream reads at 75% and resumes below 50%.

Viraz sends SSE heartbeats at least every 15 seconds, limits one event connection to 30 minutes and disconnects a consumer that remains downstream-blocked for 30 seconds. Durable task/session/approval/lifecycle events remain in the owner event log and replay from the last successfully processed cursor. Token/text deltas, typing state and progress samples are ephemeral and may be coalesced or dropped; they never become proof of Task completion.

The Rust host must bound the Nodecode RPC receive queue independently, apply backpressure or stop reading upstream when its bounded output lane is full, and map validated frames into Viraz-owned event types. Raw Nodecode protocol frames are not exposed directly to browser or IDIOS clients. A full/slow downstream queue must not be answered by allowing unbounded accumulation in Rust memory or by dropping durable events.

Disconnecting an SSE/token stream ends only that connection. It does not cancel the durable Viraz Task or Nodecode turn. Missing token deltas are not replayed; the client queries durable Task/session state and consumes the final result through the owner API. Explicit cancellation remains a separate idempotent API command. The common authenticated read-only endpoint `GET /.well-known/stream-limits.json` reports effective values under the `stream-limits-v1` descriptor capability and conforms to the common schema.

These are specification requirements only. Nodecode bridge queue bounds, Viraz task/event behavior, memory limits, cross-platform behavior and slow-consumer recovery remain unimplemented and require future conformance evidence.
