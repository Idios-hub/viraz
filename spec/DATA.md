# Viraz Data, Storage, and Recovery

> Status: logical data model and lifecycle principles. Database, encryption method, file layout, and sync behavior remain open until validated on Windows.

## 1. Storage principles

Viraz should keep personal data under user-controlled application storage, with clear separation between operational state, conversations, durable memory, indexed sources, skills, provider configuration, and audit events.

A storage choice must be evaluated for Windows compatibility, durability, concurrency, migration, encryption, export/import, backup, recovery, and resource footprint. Do not select a database only because it is popular.

## 2. Logical data domains

| Domain | Examples | Access rule |
|---|---|---|
| Configuration | Language, providers, shortcut, privacy settings | User-controlled; schema-versioned |
| Session state | Active conversation, task state, ephemeral context | Short-lived and bounded |
| Conversation history | Messages and assistant responses | Retention configurable |
| Durable memory | Explicitly saved preferences and facts | User-inspectable and correctable |
| Knowledge metadata | Index references, source paths, hashes, timestamps | Only for approved sources |
| Skill registry | Manifests, versions, permissions, test status | User and policy controlled |
| Skill artifacts | Source, packages, dependencies, outputs | Untrusted until validated |
| Provider metadata | Endpoint, model identity, capability, health | No secret material in plain metadata |
| Secret references | Credential identifiers and secure-store handles | OS-protected secret storage |
| Audit events | Requests, approvals, decisions, execution results | Minimal, redacted, retention-defined |
| Evaluation artifacts | Curated examples, metrics, candidate models | Separate opt-in research area |

Raw audio is not a persisted domain by default. Temporary capture buffers must be short-lived and securely discarded after transcription/cancellation according to platform capabilities.

## 3. Data ownership and boundaries

- The application owns its operational database and indexes.
- Original user files remain in their original locations; indexing should not silently duplicate full contents.
- Every indexed source has a source reference, allowed root, last indexed time, and content hash or equivalent freshness marker.
- Skills own only their declared state/output namespace.
- Providers receive only the data needed for a request.
- Secrets live in an OS-protected credential store or a separately evaluated mechanism; ordinary settings and logs contain references, not secret values.

## 4. Schema and migration

Persistent data must be versioned. A migration should:
- Declare source and target schema versions.
- Be deterministic and idempotent where feasible.
- Back up or preserve recoverable state before destructive transforms.
- Fail safely and report which data was migrated.
- Avoid starting an incompatible older binary against a newer schema without an explicit compatibility decision.

Configuration migration and user-data migration should be distinguished. A rollback of application code must not silently corrupt or erase data written by a newer version.

## 5. Backup, export, and import

The user should be able to:
- Export durable memory, conversations, settings, and skill manifests in documented formats.
- Choose whether indexed content or only index metadata is included.
- Create a local backup with integrity verification.
- Restore from a backup and inspect the target before replacing live data.
- Move data to a new installation or computer.
- Exclude credentials by default and re-authorize providers after restore.

A backup should carry an application/data schema version, creation time, included categories, integrity metadata, and warnings for data not included.

## 6. Deletion and retention

Deletion is category-aware:
- Removing a conversation should not automatically remove an explicitly saved memory derived from it unless the user requests linked deletion.
- Deleting a memory entry should remove searchable copies and derived indexes where appropriate.
- Revoking a source should stop future indexing and remove derived index entries according to the documented policy.
- Removing a skill should remove or archive skill state and artifacts based on the user's choice.
- Audit records may have a separate minimal retention requirement, but must not preserve secret or excessive personal content.
- Backups and snapshots have separate retention and deletion disclosure.

The UI must not claim that every backup copy has disappeared immediately when only live storage was changed.

## 7. Encryption and secret handling

Evaluate encryption at rest for databases, exports, indexes, backups, and skill artifacts. Define key ownership, Windows integration, recovery, and behavior when a user loses access to a key.

Never store raw API keys, passwords, tokens, private keys, or authentication codes in plaintext application configuration, logs, crash dumps, or training data. Prefer OS credential storage or provider-specific secure authentication. Secret values should be redacted from errors and diagnostics.

## 8. Corruption and recovery

The system should detect incomplete writes, schema mismatches, corrupted indexes, invalid backups, and interrupted migrations. Recovery should preserve the original source files and the last known good application data where possible.

An index should be rebuildable from authorized source files and metadata. A damaged index must not be treated as evidence that original files are damaged. Recovery operations should be visible and should not overwrite the only available backup.

## 9. Open decisions

- Which embedded database and full-text/vector search approach?
- Should operational state and searchable documents share a database?
- Which Windows credential store and encryption strategy?
- Which categories are included in default backup?
- What are the retention defaults and deletion guarantees?
- Is multi-device synchronization in scope, or explicitly deferred?

See Issues #7, #11, and #20.
