# Viraz Glossary

| Term | Meaning |
|---|---|
| Viraz Host | Rust application and shared services that own product lifecycle, policy, data, interfaces and host capabilities through platform adapters. |
| Nodecode Core | The real upstream Nodecode agent runtime, retained as an external dependency rather than copied or reimplemented. |
| Nodecode RPC bridge | Rust supervisor/adapter for the supported Nodecode process communication protocol. |
| Nodecode organism | The running Nodecode runtime process/session environment. |
| Nodecode Cell | Common Lisp/ASDF extension loaded inside Nodecode; inherits the process authority and is not a sandbox. |
| Viraz Skill | Reviewed reusable workflow/package that requests registered Viraz capabilities. Not the same as a Nodecode Cell. |
| Logical agent | A role/context/session within the runtime, with its own task identity and scoped capabilities. It does not imply a separate OS process. |
| Runtime process | An operating-system process hosting Nodecode; separately supervised but not automatically isolated. |
| Rust broker | Narrow authenticated service that dispatches validated, approved host capabilities. |
| Policy service | Deterministic evaluator of capability scope, risk, isolation health and approval. |
| Approval | User decision bound to exact operation, target, canonical arguments, task/session and expiry. |
| Sandbox / isolation boundary | OS-enforced restriction of filesystem, process, network, device and resource access. A working directory, process split or Cell manifest is not a sandbox. |
| Capability | Registered typed operation with explicit scope, schema and executor. |
| Tool proposal | Model/runtime request to invoke a capability; not an authorization. |
| PTT | Push-to-talk: explicit microphone activation by key or button. |
| Wake word | Configured phrase that begins command capture while monitoring is enabled; not authentication. |
| STT / TTS | Speech-to-text / text-to-speech. |
| Transcript | Text recognized from speech; untrusted input, not identity or authorization. |
| Turn context | Short-lived information for one conversation turn/task. |
| Durable memory | User-approved application data reused across sessions. |
| Knowledge index | Searchable representation of authorized sources; original files remain authoritative. |
| Audit event | Minimal redacted record of request, policy, approval or execution state. |
| Provider | Replaceable local or remote implementation of a capability such as model, speech, search or weather. |
| Hybrid AI | Use LLMs where language/reasoning is needed and deterministic code for validation, authorization, scheduling and execution. |
| RPC | Remote procedure call protocol between Rust host and the independently managed Nodecode runtime. |
| ADR | Architecture Decision Record documenting context, alternatives, decision, consequences and validation. |
| Fail closed | Deny an operation when authorization, isolation or validation cannot be established. |
| Idempotency | Repeating an operation does not create unintended duplicate side effects. |
| Local-first | Prefer local processing/storage where practical while allowing explicitly configured remote providers. |
| RAG | Retrieval-augmented generation: adding relevant content from authorized sources to a model request. |
