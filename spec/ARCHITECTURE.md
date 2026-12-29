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

## 6A. IDIOS host-capability boundary

IDIOS owns the IDIOS workspace database and the authorization boundary for IDIOS-owned resources. Viraz is a consumer of that boundary, not a second owner or an alternate executor for IDIOS data.

Keep these two capability authorities distinct:

1. **Viraz platform/product broker:** authorizes and executes only capabilities explicitly owned by Viraz, through Viraz's own policy, broker and platform adapters.
2. **IDIOS workspace-capability API:** is served and enforced by the IDIOS host over private product IPC. It resolves IDIOS operation IDs and executes them through the owning IDIOS Application service.

For an IDIOS-owned operation, the flow is:
- A Viraz session starts with no IDIOS workspace context.
- The owner selects exact records/resources and operation scopes in an IDIOS-controlled surface.
- IDIOS creates a revocable grant bound to the authenticated Viraz peer, IDIOS workspace profile, Viraz profile, one Viraz session, exact resource/operation scopes, data-classification ceiling, policy generation and expiry. The grant limits access; it does not approve each future operation.
- Viraz independently evaluates whether the proposed operation is allowed under Viraz policy and whether its approval requirements are met. The exact machine-verifiable hand-off of that decision to IDIOS (or the trusted authenticated-peer assertion model) remains an open contract detail; the grant itself is not proof of an individual action approval.
- Viraz calls the IDIOS-hosted API over private IPC. IDIOS independently validates peer identity, grant, current resource state, its own operation schema, effective data classification, risk and approval requirements.
- IDIOS executes the operation through its owning Application service and returns a durable operation identity/state.

Neither authority substitutes for the other. A Viraz approval is not IDIOS permission; an IDIOS grant does not authorize Viraz policy to bypass its own denial. Nodecode output is never a grant or an approval.

The relevant routes are hosted by IDIOS, not Viraz: /v1/integrations/viraz/host/capabilities, /scopes, and /operations. The normative request/operation contract is maintained in the Idios-hub/spec Product Integration Contract. Browser JavaScript never receives the private IPC channel or grant handle.

Viraz must not read IDIOS private databases, import IDIOS private source packages, or obtain a raw workspace directory. A timeout does not imply failure; Viraz queries the durable IDIOS operation state and retries only with the same idempotency key for the same intended mutation.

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
