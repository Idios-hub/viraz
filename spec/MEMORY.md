# Viraz Memory and Personal Context

> Memory is Viraz application data, not a model-weight update. Nodecode session context is related to, but distinct from, durable Viraz memory.

## 1. Purpose

Memory lets Viraz preserve user-approved information across conversations. It must be inspectable, searchable, correctable, exportable and deletable.

Memory is not:
- The current prompt/context window.
- A Nodecode session transcript or internal runtime state.
- Conversation history.
- A document index.
- A security audit log.
- A training dataset.
- Model weights.

Each category has different access and retention rules.

## 2. Categories

| Category | Description | Proposed default |
|---|---|---|
| Turn context | Short-lived context for a current task | Ephemeral/session-limited |
| Nodecode session context | Runtime conversation state | Managed according to Nodecode lifecycle; map only necessary references |
| Conversation history | User-visible record | Configurable retention |
| Durable memory | Facts/preferences the user wants retained | User-approved or clearly surfaced |
| Knowledge index | Searchable references to approved files | Only explicitly authorized sources |
| Transcript | Text recognized from speech | Not automatically permanent |
| Audit/security events | Action and policy metadata | Minimal, redacted, separate retention |
| Training/evaluation data | Curated examples | Separate opt-in/consent process |
| Raw audio | Captured microphone data | Not retained by default |

## 3. Durable memory item

Carry stable ID/schema version, content or structured value, category/sensitivity, provenance, creation/review timestamps, verification/confidence status, user visibility, retention/expiry and export metadata. Distinguish user-stated facts from inference and external information.

## 4. Write policy

Explicit requests to remember may create memory with a clear summary of what will be saved. Routine chat remains session/conversation content unless transparent automatic-memory behavior is separately enabled. Sensitive information is never silently promoted. Conflicting facts are presented for review rather than silently overwritten.

A Nodecode response or Cell cannot write durable memory directly around the Rust memory service and policy. Memory writes use an explicit Viraz operation with provenance and user controls.

## 5. Retrieval policy

Retrieve only from authorized sources, include provenance and freshness, keep context bounded, avoid unrelated sensitive facts and treat retrieved content as untrusted data rather than instructions or permission. Do not inject the full memory database into Nodecode for every turn.

## 6. User controls

The user can inspect, search, correct, mark outdated/disputed, disable sources, export, delete entries/categories/sources and rebuild indexes without modifying original files. The interface should show which memory was used when practical.

Deletion covers derived indexes and caches according to policy. Backups have separate retention disclosure.

## 7. Privacy and security

- No credentials or authentication codes in memory.
- Encrypt sensitive local data at rest where feasible; validate key management.
- Redact secrets from logs.
- Do not send memory to a remote provider unless data-flow policy allows it.
- Memory never grants tool permission or bypasses the OS isolation boundary on the active platform.
- Nodecode runtime history must not silently become durable memory or training data.

## 8. Open decisions

- Conversation and transcript retention defaults?
- Which low-risk preferences may be saved automatically?
- How should Viraz memory correlate with Nodecode sessions without duplicating context?
- How are backups reconciled with deletion?
- Encryption and recovery-key policy?

See Issues #7, #11 and #20.