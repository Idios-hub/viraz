# Viraz Component Model and Contracts

> Status: logical component specification. These contracts are conceptual; concrete language types, IPC, protocols, and process boundaries remain open.

## 1. Why components are separated

Viraz must keep user interaction, language reasoning, authorization, and execution separate. This prevents a model, voice adapter, plugin, or generated skill from becoming a privileged component simply because it is convenient to call.

The preferred dependency direction is:

Interface adapters → application API → orchestrator → gateways/services → policy → narrow executors.

The policy service is a mandatory control point for every side-effecting tool. No interface or model provider receives a direct reference to a host executor.

## 2. Component catalogue

| Component | Owns | Must not own |
|---|---|---|
| Voice adapter | Capture lifecycle, voice status, PTT/wake coordination, playback UX | Authorization, arbitrary command execution |
| Desktop adapter | Screens, controls, approval presentation, notifications | Duplicate business logic or bypass policy |
| CLI adapter | Terminal interaction, scripts, diagnostics | Privilege escalation or a second policy engine |
| Application API | Stable commands, queries, events, task lifecycle | Provider-specific implementation |
| Conversation orchestrator | Context assembly, model interaction, turn lifecycle, structured proposals | Permission grants or direct host calls |
| Model gateway | Provider selection, inference, cancellation, capability reporting | Tool execution and security decisions |
| Memory service | Context retrieval, durable memory operations, provenance | Silent retention or automatic training |
| Knowledge index | Search over approved local sources | Expanding filesystem access on its own |
| Policy service | Capability checks, risk rules, approval validation | Natural-language intent generation |
| Approval service | Exact-scope approval state and expiry | Approving on behalf of the user |
| Tool gateway | Schema validation, policy routing, executor dispatch, result validation | Accepting arbitrary shell strings |
| Executor adapters | One bounded action family, OS/provider interaction | Expanding their own capabilities |
| Skill registry | Manifest, version, provenance, trust, enablement metadata | Granting permissions to a skill |
| Skill runtime | Isolated execution of enabled skills | Policy mutation or unrestricted host access |
| Experience pipeline | Redaction, curation, evaluation, candidate packaging | Directly modifying production weights |
| Observability | Redacted diagnostics, audit and task events | Persisting raw audio or secrets |

## 3. Application API

The application API should expose a narrow, versioned surface. Conceptual operations include:

- Create or continue a conversation session.
- Submit a user message with interface and provenance metadata.
- Start, inspect, cancel, or await a task.
- Query available tools and their user-visible descriptions.
- Submit a typed tool proposal for validation.
- Review, approve, deny, or expire a pending approval.
- Read and update user settings.
- Search, inspect, correct, export, or delete user-approved memory.
- List, inspect, enable, disable, or roll back skills.
- Inspect provider health and capabilities.

The API should use typed request/response schemas and explicit error categories. It must never expose a general-purpose function equivalent to "execute this arbitrary string on the host".

## 4. Event envelope

Every internal event should have enough metadata to correlate actions and diagnose failures without storing unnecessary private content.

Conceptual fields:
- Event ID.
- Event type and schema version.
- Occurrence timestamp.
- Request ID, task ID, session ID, and correlation ID where relevant.
- Source interface and authenticated local profile.
- Component that produced the event.
- Status, bounded payload, and error category.
- Provenance or source reference when a fact came from memory or an external provider.

Large content such as audio, full documents, and secrets should not be placed in the event bus. Use short-lived references with explicit access and retention controls where necessary.

## 5. Tool proposal contract

A model or skill may propose a typed operation containing:
- Tool identifier and schema version.
- Validated argument object.
- User request/task reference.
- Reason or user-facing explanation.
- Data sources used to build the proposal.
- Idempotency key or one-shot execution reference where appropriate.

The gateway then:
1. Resolves the registered tool and schema.
2. Rejects unknown fields, invalid types, oversized values, and unsafe paths.
3. Normalizes the operation into a canonical representation.
4. Asks the policy service for an allow/deny/approval decision.
5. Presents an approval request where necessary.
6. Dispatches one validated execution.
7. Validates the result and emits an audit event.

A tool result must distinguish success, failure, timeout, cancellation, and partial completion. A natural-language model response cannot be used as proof that the operation actually succeeded.

## 6. Policy decision contract

A policy decision should include:
- Decision: allow, require approval, or deny.
- Reason code and user-readable explanation.
- Exact action fingerprint or canonical action reference.
- Grant and sandbox scope used.
- Approval reference and expiry if required.
- Policy version that made the decision.

Missing, malformed, stale, or mismatched decisions fail closed. The executor should verify the authorization reference immediately before the side effect, not rely on an old in-memory flag.

## 7. Task lifecycle

Tasks need visible and machine-readable states:
- Created and queued.
- Running.
- Awaiting approval.
- Cancelling.
- Succeeded.
- Failed.
- Cancelled.
- Partially completed.
- Expired.

Only valid transitions are permitted. For example, an expired approval cannot transition to execution. A cancelled task cannot be silently retried as a fresh side effect. If a host operation cannot be interrupted after commitment, the UI must disclose that boundary.

## 8. Cancellation and idempotency

- Every long-running task has a cancellation handle.
- Providers receive cancellation where supported.
- Tool operations that may change state require idempotency or duplicate detection.
- Retries are safe only when the operation contract explicitly says they are safe.
- The orchestrator must not repeat a side effect solely because the model response was lost.
- A timeout does not always mean that the host action did not happen; uncertain outcomes must be reported honestly and reconciled.

## 9. Provider contracts

LLM, STT, TTS, wake-word, embedding, vector/index, web search, weather, and notification integrations should be replaceable behind interfaces. A provider advertises supported capabilities, health, version, resource needs, data-flow class, and licensing metadata.

Providers cannot read all user memory or files by default. Each request gets the minimum context and data necessary for that operation.

## 10. Process and IPC topology

The first implementation may be in one process or several processes. This is intentionally undecided. Choose process boundaries based on measured reliability, audio lifecycle, crash isolation, packaging, and Windows security constraints.

Regardless of topology:
- Interfaces cannot call executors directly.
- Policy and audit controls must be outside generated skill code.
- IPC must authenticate the local caller and validate every message.
- A compromised provider process must not inherit broader host permissions than required.
- Process separation is not automatically a sandbox; the OS boundary must be validated.

## 11. Invariants

1. Every side effect has a request ID and an authorization decision.
2. Every out-of-sandbox operation has explicit approval.
3. No voice, model, or skill component can approve its own action.
4. No interface has a separate permission path.
5. Every skill has a version and permission declaration.
6. Data retention is category-specific.
7. Raw audio is not logged or retained by default.
8. Every action result reports real execution state, not model belief.
9. Security failures do not trigger an unrestricted fallback.
10. Security policy cannot be edited by the agent it governs.
