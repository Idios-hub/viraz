# Viraz Data, Storage and Recovery

> Storage technology, file layout, encryption and sync remain open until validated on Windows, Linux, and macOS. Viraz product data and Nodecode runtime state are related but distinct domains.

## 1. Storage principles

Keep user data under user control and separate operational state, conversations, durable memory, indexed sources, tasks, approvals, Skills, provider metadata, Nodecode references and audit. Do not select a database without test durability, concurrency, migration, encryption, backup and resource footprint independently on each target OS.

## 1.1 Profile identity and lifecycle

Viraz owns a local profile catalog in its launcher/supervisor control plane for the authenticated OS principal, separate from each profile's data store and available before a profile runtime is attached. It may manage multiple independent Viraz profiles in v1. Each profile has an owner-generated immutable UUIDv7 `profile_id`; the identity is namespaced by `product_id=viraz` and is never the IDIOS workspace ID, a display name or a filesystem path. The profile catalog is separate from individual profile stores so a profile can be listed, archived, recovered or deleted without opening another profile's database. It exposes a monotonically increasing `catalog_revision`, incremented atomically for profile/default/lifecycle mutations; IDIOS revalidates exact bindings against the latest catalog before attaching.

Each Viraz profile owns its own configuration, tasks, conversations, durable memory, provider metadata, approval/policy state and audit records as defined in this document. Nodecode remains a separate upstream runtime with its own native state; it is not a Viraz or IDIOS profile authority.

Viraz advertises `{contract_id: idios.product-profiles, version: 1.0.0}` in its product descriptor `supported_contracts` whenever this API is enabled, and its signed IDIOS product-lock entry pins the exact same pair in `additional_contracts`. It owns profile create, rename, default selection, archive, Trash/recovery and explicitly confirmed permanent purge through the [Product Profile Management Contract](https://github.com/Idios-hub/spec/blob/main/docs/contracts/profile-management.md) and [Product Integration Contract §§2.1–2.3](https://github.com/Idios-hub/spec/blob/main/docs/contracts/product-integration.md). Profile IDs remain stable through rename, archive/recovery and in-place schema migration. A product catalog has at most one default, which is a standalone launch convenience only; it is never an implicit IDIOS workspace binding. A catalog may be empty after the user deliberately deletes the last profile and then presents first-run setup rather than silently recreating data.

IDIOS stores an explicit binding from its workspace profile to one exact Viraz `profile_id`. Each IDIOS workspace may bind at most one Viraz profile, and each Viraz profile may be actively bound to at most one IDIOS workspace in v1. Standalone Viraz may attach as another client to the same owner runtime. Viraz does not own or edit the IDIOS binding registry and never infers an IDIOS workspace from its default/last-used profile. A missing, archived or deleted profile is reported as unavailable; no fallback profile is selected.

Deleting an IDIOS workspace only detaches its Viraz binding. It never deletes Viraz conversations, memory, tasks, approvals, audit or provider metadata. Archiving or moving a Viraz profile to Trash through standalone Viraz increments its catalog revision and may emit a redacted lifecycle invalidation; IDIOS marks its exact binding unavailable but reserves the same profile ID. Restoring that same profile may return the binding to `bound` after revalidation. Permanent purge leaves the binding unavailable until explicit detach/rebind. No deletion cascades into IDIOS or Shelf. Archiving an IDIOS workspace preserves the external binding reservation but disables integrated use; moving the workspace to Trash detaches/releases it, and recovery requires explicit rebinding.

During restore, Viraz allocates a new staging profile ID. IDIOS supplies the complete source-to-target mapping keyed by product and source profile ID. Viraz rewrites only the cross-product profile references within Viraz-owned records; it never edits IDIOS/Shelf records or reuses the source profile ID as a target identity. In-place schema migration preserves the current Viraz profile ID.

Normative decision: [ADR-0035](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0035-product-profile-lifecycle-and-workspace-bindings.md).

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