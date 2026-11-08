# Viraz Glossary

| Term | Meaning in this project |
|---|---|
| Assistant | The complete Viraz product and its shared services, not one specific model. |
| Interface adapter | Voice, desktop, or CLI layer that collects input and presents status/results. |
| Orchestrator | Application service that manages conversation turns, context, planning, and task flow. |
| Model gateway | Provider-neutral boundary for LLM inference and structured proposals. |
| Tool | A registered, typed capability that performs one bounded operation. |
| Tool proposal | A model- or skill-generated request to invoke a registered tool; it is not yet authorized. |
| Tool gateway | Validates proposals, invokes policy, dispatches permitted execution, validates results, and audits. |
| Executor | Narrow component that performs an approved operation against a local host or external provider. |
| Policy service | Deterministic component that evaluates capability grants, risk, scope, sandbox state, and approval requirements. |
| Approval | A user decision bound to one exact operation, target, arguments, and relevant session/time. |
| Sandbox | An enforced isolation boundary limiting filesystem, process, network, device, and resource access. A working directory alone is not a sandbox. |
| Wake word | Configured phrase that activates command capture while wake monitoring is enabled. It is not authentication. |
| PTT / Push-to-talk | Explicit microphone activation through a key or button. PTT remains available when wake-word monitoring is disabled. |
| STT | Speech-to-text: converts an audio payload into transcript text. |
| TTS | Text-to-speech: converts response text into spoken audio. |
| Transcript | Text recognized from speech; untrusted input, not proof of identity or authorization. |
| Turn context | Short-lived information used to answer the current conversation. |
| Durable memory | User-approved information intended to be reused across sessions. |
| Knowledge index | Searchable representation of authorized files or sources; original documents remain the source of truth. |
| Audit event | Minimal, redacted record of a security-relevant request, policy decision, approval, or execution result. |
| Skill | Versioned reusable workflow with declared inputs, outputs, dependencies, permissions, and trust lifecycle. |
| Provider | Replaceable implementation for a capability such as LLM, STT, TTS, weather, search, or embeddings. |
| Data evolution | Redaction, review, labeling, deduplication, and curation of candidate examples. |
| Model evolution | Candidate training/fine-tuning, evaluation, promotion, and rollback of model artifacts. |
| Idempotency | Property that repeating the same operation does not create unintended duplicate side effects. |
| Local-first | Prefer local processing and storage where practical, while allowing explicit remote providers. |
| Fail closed | When permission or isolation cannot be established, deny the action rather than silently relaxing controls. |
| RAG / Retrieval-augmented generation | Supplying relevant content retrieved from approved sources to a model at request time. |
| ADR | Architecture Decision Record: context, alternatives, decision, consequences, and validation evidence. |
