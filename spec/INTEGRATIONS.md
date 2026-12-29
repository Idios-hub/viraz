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

Use official upstream Nodecode releases pinned by tag, commit, asset and SHA-256 digest. The Idios-hub/nodecode repository is a mirror and temporary patch-staging fork only; it is not the production source of truth and its moving main branch must never be consumed. A fork-only patch requires an explicit Viraz decision, reproducible build, license/NOTICE audit, integrity pin and upstream PR or documented exception. See the [Nodecode Upstream and Fork Policy](https://github.com/Idios-hub/spec/blob/main/docs/architecture/nodecode-supply-chain.md) and [ADR-0022](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0022-nodecode-upstream-and-fork-policy.md).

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

## 10. Validation work and tracking

- The initial compatibility pin is official Nodecode v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e; validate RPC compatibility, runtime prerequisites and distribution on each target OS: #21 and #13.
- OS-specific isolation and broker boundary on each target platform: #4 and #22.
- Local model/provider strategy: #5 and #18.
- Web, reminders and credentials: #15, #16 and #18.