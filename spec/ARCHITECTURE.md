# Viraz Logical Architecture

> Status: proposal for discussion. Logical boundaries are intentional; technology and deployment choices remain open.

## 1. Product shape

Viraz has three peer interfaces: a voice assistant (optional wake-word mode and push-to-talk), a desktop application (conversation, privacy controls, approvals, status, settings), and a CLI (interactive, scripted, diagnostic, administrative). All call the same application services. UI adapters must not duplicate authorization or business logic, and no interface may bypass policy.

## 2. Logical components

- Interface adapters: voice, desktop GUI, and CLI. Collect input, render output/status, and expose controls; they do not make permission decisions.
- Application API: stable internal contracts for conversations, tasks, settings, events, approvals, and cancellation.
- Conversation orchestrator: manages turns/context, invokes models, interprets structured proposals, and requests tool execution. It never grants permissions.
- Model gateway: provider-neutral access to local and explicitly configured remote LLMs, with capability discovery, timeouts, cancellation, and fallback.
- Voice gateway: separates microphone capture, wake-word detection, STT, and TTS. Each is independently replaceable.
- Memory service: distinguishes ephemeral context, user-approved durable memory, indexed knowledge, transcripts, and audit records.
- Skill registry/runtime: stores versioned manifests, schemas, declared permissions, provenance, validation state, and lifecycle.
- Policy/approval service: evaluates action, arguments, target, risk, caller, sandbox status, and approval scope.
- Tool gateway/executor: validates schemas and executes permitted operations with least privilege, resource limits, cancellation, and bounded outputs.
- Experience pipeline: permitted/consented traces, redaction, curation, evaluation, promotion, and rollback.
- Observability service: structured, redacted diagnostics and security events without raw audio retention by default.

## 3. Trust and control flow

1. An interface submits text or an audio-derived transcript with source/session metadata.
2. The orchestrator resolves context and language; transcript text remains untrusted input.
3. A model may propose a response or typed tool request.
4. The tool gateway validates the request against a registered schema.
5. Policy evaluates the exact operation and arguments against capability grants and sandbox boundaries.
6. If approval is required, the UI displays the exact action, target, arguments, and consequences. No execution occurs before approval.
7. The executor runs the operation in the narrowest available boundary.
8. Results are validated, recorded under retention rules, and returned to the requesting interface.

The assistant must distinguish heard, understood, awaiting approval, running, completed, failed, and cancelled.

## 4. Model strategy

A custom 30M/50M Viraz model is an experiment, not a prerequisite or the only conversational brain. A small model may be tested for a bounded task such as intent classification or routing. A capable local LLM may handle language generation and complex reasoning. Deterministic code validates tool schemas, authorization, and results.

Frequently changing facts (repository state, weather, current files, web results) should come from tools or indexed knowledge, not be assumed to reside in model weights. Fine-tuning and training are separate from memory and skills.

## 5. Evolution boundaries

Keep four workflows independent: memory evolution (reviewed attributable updates), skill evolution (creation/versioning under trust lifecycle), data evolution (opt-in collection, redaction, curation, labeling), and model evolution (candidate training, evaluation, regression, promotion, rollback). No conversation directly changes model weights. No generated skill may modify policy, sandbox, or audit controls.

## 6. Windows-first constraints

Windows 10 is the initial host target. Do not assume Linux-only sandbox features exist. Validate filesystem isolation, process restrictions, network controls, microphone permissions, global shortcuts, device changes, startup, crash recovery, and packaging on the actual host before selecting implementation APIs.

The target development machine is reported as Windows 10, Quadro P1000 (4 GB VRAM), and 32 GB system RAM. This constrains local model and speech provider selection; benchmark real workloads instead of relying on advertised minimums.

## 7. Explicit non-goals

- Unrestricted self-modification or arbitrary host-level shell access.
- Automatic training from every conversation.
- Mandatory cloud inference or remote audio processing.
- A single hard-coded model, STT, TTS, or wake-word provider.
- Premature selection of GUI toolkit, database, or sandbox implementation.


## 8. Detailed companion specifications

The logical architecture in this document is complemented by:
- COMPONENTS.md for API boundaries, event envelopes, tool proposals, task lifecycle, cancellation, and system invariants.
- MODELS.md for model roles, provider neutrality, local hardware constraints, and candidate evaluation.
- INTEGRATIONS.md for external service boundaries, network access, credentials, and untrusted web content.
- SKILLS.md for the skill manifest, trust lifecycle, and isolated execution rules.
- DATA.md and MEMORY.md for storage domains, retention, user control, export, deletion, and recovery.
- TESTING.md for the measurable evidence required before a capability is considered ready.
