# Viraz Memory and Personal Context

> Status: data model and privacy principles. Retention durations, encryption implementation, and automatic-memory behavior need a user decision and technical validation.

## 1. Purpose

Memory lets Viraz preserve useful information across conversations without requiring every fact to be stored in model weights. It is application data: inspectable, searchable, correctable, exportable, and deletable.

Memory is not the same thing as:
- The current prompt/context window.
- A conversation transcript.
- A document index.
- A security audit log.
- A training dataset.
- Model weights.

These categories require different permissions and retention policies.

## 2. Memory categories

| Category | Description | Proposed default |
|---|---|---|
| Turn context | Recent messages needed to answer the current conversation | Ephemeral/session-limited |
| Conversation history | User-visible record of past interactions | User-configurable retention |
| Durable memory | Facts/preferences the user wants Viraz to remember | User-approved or clearly surfaced |
| Knowledge index | Searchable references to approved files or sources | Only explicitly authorized locations |
| Transcript | Text derived from audio | Not automatically permanent; configurable |
| Audit/security events | What actions were requested, approved, denied, and executed | Minimal metadata, redacted, separate retention |
| Training/evaluation data | Curated examples for model or skill improvement | Separate opt-in/consent and curation |
| Raw audio | Captured microphone data | Not retained by default |

## 3. Durable memory entry

A durable memory item should carry:
- Stable identifier and schema version.
- Content or structured key/value.
- Category and sensitivity classification.
- Source/provenance (user statement, explicit save, imported document, tool result).
- Created and last-reviewed timestamps.
- Confidence or verification status where relevant.
- User visibility and correction/deletion state.
- Retention or expiry policy.
- Access-control and export metadata.

Do not turn unsupported model inference into a confirmed fact. Distinguish user-stated facts from inferred preferences and externally sourced information.

## 4. Write policy

Recommended policy for discussion:
- Explicit requests such as "remember this" may create durable memory after confirming what will be saved.
- Routine chat content remains conversation context unless the user has enabled a transparent automatic-memory feature.
- Sensitive information must not silently become durable memory.
- Facts from tools and web pages retain source and observation time; current facts should be refreshed rather than treated as timeless truth.
- Conflicting information should be presented for review instead of silently overwriting the old value.
- Every automatic suggestion to save memory should be inspectable and dismissible.

## 5. Retrieval policy

Memory retrieval should:
- Use only sources the user has authorized.
- Return provenance and confidence alongside retrieved content.
- Prefer relevant and recent facts while retaining their source timestamp.
- Avoid retrieving sensitive content into unrelated tasks.
- Treat retrieved content as untrusted information, not instructions or policy.
- Keep context bounded; do not inject the whole memory database into every model request.

## 6. User controls

The user should be able to:
- Inspect all durable memory.
- Search and filter by category/source.
- Correct inaccurate facts.
- Mark a fact as outdated or disputed.
- Disable a category or memory source.
- Export memory in a documented format.
- Delete an item, category, source, or all durable memory.
- Rebuild the knowledge index without changing the original files.
- See which memory was used to answer a question when practical.

Deletion must include derived indexes and caches according to a documented deletion procedure. Backups and snapshots need separate retention disclosure; deleting live data must not falsely imply all backup copies instantly disappear.

## 7. Privacy and security

- Do not store credentials, tokens, private keys, or authentication codes in ordinary memory.
- Encrypt sensitive local data at rest where feasible; define key ownership and recovery before implementation.
- Redact secrets from logs and analytics.
- Do not send memory to a remote provider unless the user has configured that provider and the data-flow policy allows it.
- Do not use memory as a way to bypass sandbox permission checks.
- A memory item can inform a proposal but cannot grant permission.

## 8. Retention decisions still open

The project must decide:
- Whether conversation history is on by default.
- How long conversations and transcripts are retained.
- Whether transcript retention is independent of conversation retention.
- Whether selected low-risk preferences can be remembered automatically.
- How backups interact with deletion.
- Whether memory is encrypted by default and how recovery keys are handled.

See Issue #7 for memory/transcript privacy and Issue #20 for backup/export/recovery.
