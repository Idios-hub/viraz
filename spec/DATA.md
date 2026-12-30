# Viraz Data, Storage and Recovery

> Storage technology, file layout, encryption and sync remain open until validated on Windows, Linux, and macOS. Viraz product data and Nodecode runtime state are related but distinct domains.

## 1. Storage principles

Keep user data under user control and separate operational state, conversations, durable memory, indexed sources, tasks, approvals, Skills, provider metadata, Nodecode references and audit. Do not select a database without test durability, concurrency, migration, encryption, backup and resource footprint independently on each target OS.

## 2. Logical data domains

| Domain | Examples | Access rule |
|---|---|---|
| Configuration | Language, provider IDs, shortcut, privacy settings | User-controlled, schema-versioned |
| Session/task state | Viraz task, conversation and logical agent-session references | Short-lived and bounded |
| Nodecode references | Runtime version, Nodecode session/turn IDs, compatibility metadata | Store only what Viraz needs; Nodecode owns its native runtime state |
| Conversation history | User-visible messages and responses | Configurable retention |
| Durable memory | Explicitly saved facts/preferences | User-inspectable and correctable |
| Knowledge metadata | Approved source paths, hashes and timestamps | Only for authorized roots |
| Skill registry | Manifests, versions, requested capabilities, test status | User and policy controlled |
| Cell registry | Cell identity, version, source hash, Nodecode compatibility | Reviewed and pinned; no secrets |
| Provider metadata | Endpoint, model identity, capabilities and health | No secret material |
| Secret references | OS credential handles and scoped identifiers | Protected store only |
| Audit events | Request, policy, approval, execution state | Minimal, redacted, retention-defined |
| Evaluation artifacts | Consented data, metrics and candidates | Separate opt-in research area |

Raw audio is not a persisted domain by default. Temporary capture buffers are short-lived and discarded after processing/cancellation according to platform capabilities.

## 3. Data ownership

- Rust/Viraz owns product configuration, tasks, app data, memory, permission decisions, broker audit and Skill metadata.
- Nodecode owns native runtime state/session artifacts required by upstream.
- Viraz stores only the Nodecode IDs/version/references needed to correlate tasks and recover safely.
- Original user files remain in their original locations.
- Indexing does not silently duplicate full contents or mutate source files.
- Credentials live in an OS-protected store or separately validated mechanism.
- Skills and Cells do not own shared policy or credential stores.

## 4. Schema and migration

Every persistent format is versioned. Migration should declare source/target versions, be deterministic/idempotent where feasible, preserve recoverable state, report outcomes and fail safely. Never start an incompatible older binary against a newer schema without an explicit decision.

Nodecode runtime upgrades are separate from Viraz data migrations. Before upgrading Nodecode, verify supported protocol compatibility, Cell compatibility and backup/recovery behavior. A Rust rollback must not corrupt state written by a newer Nodecode version.

## 5. Backup, export and import

Export/backup should identify application version, schema version, Nodecode version, included categories, timestamps and integrity metadata.

User can:
- Export settings, conversation history, durable memory and Skill manifests.
- Choose whether indexes export metadata only or derived content.
- Back up required Viraz metadata and Nodecode compatibility references.
- Preview restore conflicts before overwriting live data.
- Re-authorize credentials after restore.
- Restore to a new installation without modifying original source files.

Do not copy an unsafe or unsupported Nodecode runtime state into a restore. Document whether native Nodecode state is exported, rebuilt or intentionally excluded.

## 5.1 Export and restore HTTP retry semantics

Viraz export/import endpoints follow the common [ADR-0036](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0036-http-error-taxonomy-and-endpoint-retry-guarantees.md) and [Endpoint Error and Retry Matrix](https://github.com/Idios-hub/spec/blob/main/docs/contracts/endpoint-error-retry-matrix.md). Snapshot preparation, restore staging, activation and cancellation are side-effecting commands and require Idempotency-Key. Replaying a same-key/same-request returns the same snapshot/restore Operation or Task; it never allocates a second staging profile or commits a second restore.

Export status/artifact/reference-index reads and import validation are read-only and safe to repeat. If a timeout occurs after snapshot/restore admission, the client queries the known Operation/Task or repeats the identical request with the same key. It never uses a new key while the prior outcome is partial or unknown. API errors use RFC 9457 `application/problem+json` with stable code/status, request ID and retry directive. A 504 is not proof that no export/restore effect occurred.

## 5.2 Streamed output and durable Task state

Viraz distinguishes durable conversation/Task state from transport-only output under ADR-0030 and ADR-0037. Final assistant messages, durable Task transitions, approval decisions and audit records belong to owner-controlled persistent state according to their retention policy. Token deltas, typing indicators, transient diagnostics and progress samples are ephemeral and are not retained or replayed as durable records.

A disconnected or slow client may miss ephemeral deltas. The client must recover authoritative status and the final result from the Viraz Task/session APIs; absence of token frames does not imply failure, cancellation or loss of the Task. Durable event cursors advance only after the client has successfully processed the event and any required projection update.

The Nodecode RPC bridge and Viraz event publisher use bounded queues; they must not retain an unbounded copy of model output in RAM or duplicate complete transcripts in transient stream buffers. Durable Task/result persistence remains distinct from streaming token buffers. The Viraz durable-event queue is capped at 128 events/192 KiB and the ephemeral queue at 64 KiB within the shared 256 KiB per-stream egress budget. No raw Nodecode frame or private provider payload is persisted merely because it was streamed.

Effective per-profile stream limits are exposed through authenticated read-only `GET /.well-known/stream-limits.json` using the common [stream resource limits schema](https://github.com/Idios-hub/spec/blob/main/schemas/stream-resource-limits.schema.json). Queue budgets and stream termination do not change Viraz's durable data ownership, retention or deletion policy.

## 6. Deletion and retention

Deletion is category-aware. Removing a conversation does not automatically delete a separately saved memory unless linked deletion is requested. Deleting a memory removes applicable derived indexes/caches. Revoking a source stops future indexing and triggers documented removal. Cell/Skill removal handles artifacts and state according to user choice.

Audit and backups may have separate retention. Never claim that deleting live data immediately removes every backup copy.

## 7. Secrets and encryption

Evaluate encryption at rest for database, indexes, backups and exports. Define key ownership and recovery. Never store raw tokens, passwords or private keys in application config, logs, crash reports, prompts or training data. Provider secrets are referenced by handle and injected only for the request that needs them.

## 8. Corruption and recovery

Detect incomplete writes, schema mismatch, corrupted indexes, invalid backups and interrupted migrations. Keep a last known good copy where possible. Rebuild indexes from authorized sources without altering original files. Recovery is visible and must not overwrite the only available backup.

## 9. Open decisions

- Embedded database and full-text/vector index?
- Which Nodecode runtime state is required to preserve across restarts?
- Should Nodecode's native state be backed up with Viraz or managed separately?
- Which credential-store and key-management strategy should each supported operating system use?
- Retention defaults and deletion guarantees?
- Is multi-device sync in scope?

See Issues #7, #11, #13, #20 and #21.