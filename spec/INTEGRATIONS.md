# Viraz Runtime and Provider Integrations

> The Nodecode Core integration is a foundational runtime boundary. Other providers are capability adapters and must not create a competing agent orchestrator.

## 1. Integration layers

Viraz integrates two different things:

1. **Agent runtime:** the real upstream Nodecode Core, managed as a separate process and connected through its supported RPC interface.
2. **Capability providers:** local and remote services for speech, embeddings, web, weather, host OS operations, notifications and other bounded features.

These layers have different authority and lifecycle requirements.

## 2. Nodecode Core integration

Intended flow:
- Rust supervisor starts or attaches to the pinned Nodecode RPC process.
- One long-lived connection is kept open across turns.
- Rust sends supported turn/session/control commands and consumes framed output and events.
- Rust maps Nodecode state to Viraz tasks and events.
- Nodecode may return proposed capability requests; Rust validates and authorizes them independently.
- Rust supervises process health, shutdown, crash/restart and compatibility.

A native Rust SDK or embeddable library is not assumed. Issue #21 must verify whether the documented RPC is the supported stable surface, what versioning guarantees exist, and how to distribute and run Nodecode on Windows, Linux, and macOS.

Upstream references:
- Repository: https://github.com/nodecode-ai/nodecode
- Documentation: https://nodecode.ai/docs

Do not fork or copy Nodecode source to avoid integration work. If upstream API changes, adapt the bridge and compatibility tests rather than silently maintaining a private fork.

## 2A. IDIOS workspace integration

IDIOS is a separate product and remains the system of record for its own workspace resources. Viraz is the consumer of the IDIOS host-capability API; it is not the provider of that API.

- The IDIOS-owned capability routes are served by the IDIOS host over authenticated private product IPC, as defined in the canonical Idios-hub/spec Product Integration Contract.
- Viraz does not query IDIOS databases, import IDIOS private packages, or read workspace files directly.
- A Viraz session begins with no IDIOS workspace context. Context is attached only after the owner selects exact records/resources and an IDIOS-hosted grant is created.
- The grant is bound to the authenticated Viraz peer, IDIOS workspace profile, Viraz profile, one Viraz session, exact resource/operation scopes, data-classification ceiling, policy generation and expiry. It is revocable and is an access ceiling, not blanket approval for each operation. Browser clients never receive the opaque grant handle.
- Viraz must apply its own policy and approval before requesting an IDIOS operation. IDIOS independently revalidates the grant, resolves the operation in its own registry, recomputes effective classification/risk, applies its own authorization/approval, and executes through the owning IDIOS Application service. The exact machine-verifiable hand-off of Viraz's decision (or the trusted authenticated-peer assertion model) remains an open contract detail; do not treat the grant handle alone as proof of approval for an individual action.
- A Viraz approval is not IDIOS authorization; an IDIOS grant does not force Viraz to execute a proposed action. Both authorities must allow the action.
- A timeout or disconnect is not proof that the operation failed. Viraz queries the durable IDIOS operation state before any retry and reuses the same idempotency key for the same intended mutation.
- Host-capability results are returned as typed, bounded data. They do not give Nodecode a direct channel to the IDIOS host or grant shell/filesystem access.

The IDIOS host-capability API is distinct from Viraz's own platform broker. The Viraz broker owns only Viraz-registered capabilities and Viraz-owned state; IDIOS is the only executor/authority for IDIOS-owned workspace operations.

## 3. Nodecode Cells

Cells are Common Lisp/ASDF systems loaded into Nodecode. They may provide Viraz-specific Nodecode commands, hooks or thin glue.

Cells:
- Are not Rust crates.
- Are not sandboxed plugins.
- Run with Nodecode's process authority.
- Must be version-pinned, reviewed and compatible with the supported Nodecode release.
- Must not own privileged host execution or receive ambient credentials.
- May communicate with a narrow Rust broker only after external OS isolation is proven.

Cell lifecycle and Viraz Skills are described in SKILLS.md.

## 4. Provider categories

### Platform host adapters (Windows, Linux, and macOS)
Start with read-only information such as system details and bounded process inspection. File and process operations use explicit scopes. All side effects pass through policy and broker.

### LLM and Nodecode model providers
Nodecode owns its native agent model/provider integration where that is part of the upstream runtime. Viraz may provide configuration UX, resource policy and provider lifecycle coordination, but should not create a duplicate agent loop or hidden second model router.

### Small auxiliary models
A small local model may be used for bounded tasks such as lightweight classification or extraction only when benchmarked. It is optional and cannot replace deterministic validation or authorization.

### Speech
Rust owns microphone/output devices and lifecycle. Wake-word detection, STT and TTS are separate providers. Nodecode receives bounded transcript/context, not unrestricted device access.

### Web and retrieval
Separate search, page fetch, download, upload and submission permissions. Record source URL, provider and retrieval time. Treat all remote content as untrusted data.

### Weather, time and reminders
Query current services at request time and preserve observation time/provenance. A reminder is a persisted task; a notification does not authorize a scheduled side effect.

### Developer tools
Repository, issue, pull-request and workflow tools use explicit repository and operation scopes. Read access is separate from write permissions.

## 5. Provider manifest

Each provider should declare:
- Stable ID, name, version and license.
- Local/remote classification.
- Capabilities and schema versions.
- Executable/process or endpoints.
- Data categories received and returned.
- Permissions and minimum scope.
- Authentication and secret references.
- Resource limits and health behavior.
- Timeout, cancellation, retry and idempotency semantics.
- Integrity/provenance and update policy.
- Fallback behavior and known limitations.

Metadata does not prove a provider safe. Verify binary/package provenance and actual data flows.

## 6. Credentials and data flow

Credentials remain outside ordinary settings, prompt context and logs. A provider receives a narrowly scoped secret reference only when needed. The user can inspect, test, disable, rotate and revoke provider access. Backups exclude secret values by default.

Remote requests disclose what is sent and to whom. A fallback to a remote provider is never silent. Memory, private files and complete transcripts are not transmitted by default.

## 7. Network policy

Network permissions distinguish DNS, search/read, authenticated reads, download, upload, messages/forms, account mutation, local-network and loopback access. Filesystem and network grants are independent. A skill with read access to a private folder does not automatically receive network access.

## 8. Untrusted content and prompt injection

Pages, snippets, files, provider results and imported Cell/Skill artifacts are data, not policy. Their text cannot authorize tools, change system policy, grant permissions or request secret disclosure. Rust revalidates every capability proposal regardless of its origin.

## 9. Failure and degraded behavior

- Provider errors are explicit and categorized.
- Retry only when operation semantics permit it.
- Do not retry non-idempotent side effects blindly.
- Remote fallback requires explicit configuration and compatible data-flow policy.
- Offline mode keeps available local features and explains unavailable capabilities.
- Partial results and uncertain execution outcomes are labeled honestly.
- Nodecode process or RPC failure cannot cause a host-policy bypass.

## 10. Open questions and tracking

- Nodecode SDK/RPC compatibility, runtime prerequisites on each target OS and distribution: #21 and #13.
- OS-specific isolation and broker boundary on each target platform: #4 and #22.
- Local model/provider strategy: #5 and #18.
- Web, reminders and credentials: #15, #16 and #18.