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

### 5.1 Integrated workspace backup snapshot contract

Viraz remains the sole owner of its assistant data, task/session records, durable memory, approvals, audit metadata and any Nodecode runtime state explicitly included by the Viraz export policy. IDIOS never opens Viraz's database or copies a live database file. Standalone Viraz export remains independently usable.

For integrated `.idiosbackup` format 1.1, the Viraz export API captures a product-owned immutable snapshot of the exact selected Viraz profile. At the same local consistency boundary, it records the profile ID, UTC snapshot time, durable event stream epoch/watermark, managed-content inventory, outgoing cross-product references, owned object IDs and retained tombstones. It pins or copies the exact content generations represented in that snapshot, then allows normal Viraz writes to continue. Its export archive and content-free `reference-index.json` are streamed and checksummed independently.

IDIOS dispatches Viraz, IDIOS and Shelf snapshot requests concurrently. A complete backup requires a coordinator-measured capture window of at most 30 seconds; this is a bounded set of per-product points in time, not one globally atomic instant. The manifest records `global_atomic_snapshot=false` and Viraz's own snapshot metadata. Viraz MUST NOT claim that its data was captured at exactly the same instant as IDIOS or Shelf.

Viraz's reference index contains only stable IDs, object types, versions, cross-product target identities and retained tombstone metadata. It contains no conversation bodies, memory text, provider secrets, Nodecode private runtime payloads, raw paths or credentials. IDIOS compares these references against IDIOS/Shelf indexes from the same barrier; it does not ask live APIs to retroactively validate the captured backup.

Present, version-changed and known-deleted targets are represented. Missing targets without a retained tombstone and targets outside the selected profile set are unresolved and force a PARTIAL archive. A known-deleted target retains the reference/tombstone state and is not recreated. Explicit external dependencies affect portability, not archive completeness. A complete capture requires all three products to become ready within the coordinator's monotonic 30-second window. If a product does not become ready, or an artifact/reference index/checksum is invalid, IDIOS releases snapshots from that attempt and may retry once with a new barrier ID; no snapshots from different attempts are ever combined. After a failed retry, an explicitly requested PARTIAL archive may contain only snapshots ready within that retry's window. Declining a partial archive releases those snapshots.

If Viraz's snapshot or reference index is unavailable/invalid, IDIOS records the product/profile and stable reason in `unavailable_indexes`, increments `unavailable_index_count`, and marks reconciliation incomplete. It never interprets an uninspected Viraz index as zero references. The reconciliation report itself must be produced and checksummed or no format 1.1 archive is published.

New writers use `org.idios.workspace-backup` 1.1.0; legacy 1.0.0 archives remain recognizable but cannot claim the bounded capture/reference-reconciliation guarantees.

Normative rules: [ADR-0034](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0034-bounded-backup-consistency-and-reference-reconciliation.md), [Backup Format 1.1](https://github.com/Idios-hub/spec/blob/main/docs/contracts/backup-format.md), and the [product reference-index schema](https://github.com/Idios-hub/spec/blob/main/schemas/product-backup-reference-index.schema.json).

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