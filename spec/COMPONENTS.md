# Viraz Components and Contracts

> **Architecture baseline:** Rust owns the product and authority boundary; the upstream Nodecode Core owns agent execution. Concrete Rust types and IPC schemas are finalized during the proof-of-concept, not guessed in advance.

## 1. Dependency direction

Interfaces → Rust application API → task coordinator → (Nodecode RPC bridge, data services, voice/provider adapters, policy and broker).

Nodecode may return proposed tool/capability requests. It never receives direct references to platform executors. Every side effect is revalidated by Rust policy and broker.

## 2. Component catalogue

| Component | Owns | Must not own |
|---|---|---|
| Voice adapter | Microphone/speaker lifecycle, PTT/wake state, STT/TTS coordination | Host authorization or arbitrary commands |
| Desktop adapter | Conversation, status, approvals, settings, activity UI | Separate business logic or policy |
| CLI adapter | Terminal I/O, scripts, diagnostics, administration | Privilege escalation or direct executor access |
| Rust application API | Versioned commands, queries, events, sessions and task lifecycle | Provider-specific runtime logic |
| Task coordinator | Request tracking, cancellation, deadlines, idempotency references | Permission grants |
| Nodecode supervisor | Start/attach, readiness, RPC framing, process health, shutdown/restart | Host capability authorization |
| Nodecode RPC adapter | Translate Nodecode frames/events/commands to Viraz contracts | Trusting unvalidated output |
| Nodecode Core | Agent turns, sessions, model-facing runtime behavior | Viraz host policy and ambient operating-system privileges |
| Nodecode Cells | Thin Nodecode-native extensions | Sandbox enforcement or privileged OS execution |
| Policy service | Deterministic allow/deny/approval decisions | Natural-language reasoning |
| Approval service | Exact-scope user approval, expiry, replay protection | Approving for the user |
| Host broker | Authenticated bounded capability dispatch | General-purpose shell or ambient authority |
| platform executors | One narrow, typed OS action family each | Expanding their permissions |
| Data service | Settings, tasks, memory, indexes, migrations and retention | Silent memory promotion |
| Provider adapters | Explicit local/remote provider I/O | Unbounded access to private data |
| STT provider adapter | Converts bounded audio sessions into normalized transcript events under the STT contract | Application-level provider-specific types or authorization |
| TTS provider adapter | Converts text requests into normalized audio output under the TTS contract | Audio device ownership, playback policy or operation execution |
| Viraz Skill registry | Workflow metadata, provenance, validation and lifecycle | Granting authority from a manifest |
| Observability | Redacted diagnostic and security events | Secrets, raw audio or unrestricted content logs |

## 3. Nodecode process and RPC contract

The bridge must:
- Keep one long-lived RPC connection open for normal operation.
- Keep protocol output separate from logs/diagnostics.
- Parse complete frames, reject malformed or oversized messages and preserve ordering.
- Map upstream session/turn IDs to Viraz task and correlation IDs.
- Support start, steer, cancel, interrupt, state, subscription and completion/failure semantics supported by the pinned Nodecode version.
- Apply deadlines, backpressure and bounded queue sizes.
- Detect process exit, protocol incompatibility and stalled streams.
- Shut down gracefully and apply a bounded restart policy.
- Never repeat a side effect merely because an RPC response was lost.

Do not assume the RPC protocol is a stable public SDK until Issue #21 verifies versioning and compatibility behavior. Keep the adapter behind an internal Rust trait so upstream protocol changes do not leak into the rest of Viraz.

## 4. Application API

Conceptual operations:
- Create/resume a conversation and logical agent session.
- Submit a user turn with source-interface and provenance metadata.
- Inspect task state and stream events.
- Cancel or interrupt a task.
- List registered capabilities and visible descriptions.
- Submit a typed capability proposal for validation.
- Inspect, approve or deny a pending exact-scope approval.
- Read/update settings and provider configuration.
- Inspect/correct/export/delete durable memory.
- List/inspect/enable/disable/rollback Viraz Skills.

No API should expose an arbitrary host command string.

## 5. Event envelope

Every event should carry, as applicable:
- Event type and schema version.
- Event ID, request ID, task ID, correlation ID and logical session ID.
- Nodecode runtime/session/turn reference when relevant.
- Timestamp and source interface.
- Producer component.
- Status, bounded payload and categorized error.
- Provenance reference for memory/provider-derived content.

Avoid placing raw audio, full documents, secrets or unrestricted transcript text in generic event payloads. Use bounded references with explicit retention/access policies.

## 6. Typed capability proposal

A proposal contains:
- Registered capability identifier and schema version.
- Typed argument object.
- Request/task/logical-session reference.
- User-facing purpose and required data sources.
- Optional idempotency key and deadline.

Rust then:
1. Resolves the capability from the registry.
2. Validates schema, size, path and value constraints.
3. Canonicalizes the target and arguments.
4. Checks caller identity, isolation health and granted scope.
5. Returns deny, allow or approval-required.
6. Obtains an exact approval where required.
7. Revalidates the grant immediately before the side effect.
8. Dispatches through one bounded broker executor.
9. Validates the result and records a redacted audit event.

Unknown capabilities, unknown fields, stale grants and malformed values are denied.

## 7. Policy decision

A decision includes:
- Allow, deny or require approval.
- Reason code and user-readable explanation.
- Canonical action fingerprint.
- Capability grant and isolation evidence used.
- Approval reference and expiry, when applicable.
- Policy version and request/task identity.

The executor must validate the decision reference immediately before execution. A general "approved" boolean is insufficient.

## 8. Task lifecycle

States: created, queued, running, awaiting approval, cancelling, succeeded, failed, cancelled, partially completed, expired, and outcome-unknown.

A timeout or disconnected RPC stream does not prove that a side effect did not occur. Operations must define idempotency and reconciliation semantics. A cancelled task cannot silently restart as a new side effect.

## 9. Process boundaries

Rust and Nodecode are separate runtime processes. That separation improves lifecycle and language independence but is **not** sufficient security isolation. OS-enforced restrictions on the active target platform are required to block direct access. Do not confuse process supervision, a Job Object, a working directory, a Cell manifest or a tool policy with a complete sandbox.

## 10. Invariants

1. All interfaces share the same application and policy services.
2. Nodecode output is untrusted with respect to host authority.
3. Every host side effect passes through Rust policy and broker.
4. Nodecode/Cells cannot approve their own operations.
5. Cells are not sandboxed.
6. Unknown or degraded isolation denies host capabilities.
7. Approval is exact, scoped, expires and cannot be replayed.
8. Side effects are not blindly retried.
9. Every result reports actual executor state.
10. Logs redact secrets and do not retain raw audio by default.
11. Logical agent sessions do not imply OS process isolation.
12. No generated code can weaken policy, isolation or audit.