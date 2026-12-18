# Viraz — Product Vision

> **Architecture direction selected:** Rust host + the real upstream Nodecode Core. This is the intended product shape; the RPC bridge and OS-specific isolation still require validation.

## 1. The idea

Viraz is a cross-platform personal assistant that understands what its owner asks, uses authorized capabilities to help, preserves information the owner chooses to remember, and grows through a controlled extension and evaluation process.

The intended experience is a capable digital assistant on the computer: reachable by voice, approachable through a desktop control center, and efficient from a terminal. All three interfaces share the same application state and authorization rules.

Viraz is not speech-to-text attached to an unrestricted shell. It is a product with a Rust-owned application layer, a real upstream Nodecode agent runtime, explicit data ownership, externally enforced security boundaries and recoverable behavior.

## 2. Product promise

The user should be able to ask naturally:
- Find the latest document I worked on.
- Explain this error.
- Open my editor and locate a project.
- Summarize selected project files.
- Remind me about something tomorrow.
- Organize a chosen folder and show the proposed changes first.
- Shut down or restart the host OS after an explicit approval.

Viraz should understand intent, gather missing context, choose a suitable capability, explain uncertainty and perform only operations allowed by policy. It should prefer a clarifying question or preview over a risky guess.

## 3. One assistant, three interfaces

**Voice:** configurable optional wake-word and independent PTT; clear microphone state, cancellation and interruption.

**Desktop:** a control center for conversation, task activity, approvals, memory, Skills, providers, devices and privacy.

**CLI:** interactive conversation, scripting, diagnostics, configuration and administration.

All interfaces use Rust application services. None can call host executors directly or implement a separate permission system.

## 4. Runtime and implementation identity

- Rust is the implementation language of the Viraz Host.
- The real Nodecode Core remains the agent runtime and is managed as a separate process.
- The Rust host communicates through a long-lived supported Nodecode interface, initially targeting RPC.
- Viraz does not copy, fork or reimplement Nodecode's core agent loop.
- Nodecode Cells are optional in-process Common Lisp extensions, not sandboxed plugins.
- Viraz Skills are distinct workflow packages that can only request registered, scoped capabilities.

The runtime integration and runtime distribution on each target OS are subject to proof. See Issues #21 and #13.

## 5. Trust promise

Nodecode has no built-in sandbox. A separate process and a Rust approval UI do not by themselves prevent Nodecode from using the operating-system permissions of its account. The product must establish and test an external per-platform OS security boundary before enabling host automation.

The user must always be able to see:
- Whether the microphone is off, wake-monitoring or recording.
- What Viraz understood and what it proposes to do.
- Whether an approval is required.
- Which capability is executing and with what result.
- Which providers receive data and whether they are local or remote.

Model output, a transcript, retrieved content, a Cell or a Skill is never authorization.

## 6. Capability growth

Viraz grows through bounded capability groups:
1. Conversation and language handling through Nodecode.
2. CLI, desktop and voice interaction.
3. User-controlled memory and document knowledge.
4. Read-only host information and approved application interactions through per-platform adapters.
5. Scoped file and process operations.
6. Web search and external providers.
7. Reminders and scheduled tasks.
8. Reviewed Skills and thin Nodecode Cells.
9. Optional wake-word and explicitly approved higher-impact OS actions.
10. Evaluation and controlled improvement.

These are a long-term capability map, not a promise that all features ship in the first version.

## 7. Success criteria

Viraz is succeeding when:
- Real Nodecode Core runs through a tested, versioned Rust integration.
- CLI, desktop and voice share one application and authorization path.
- Direct access outside the permitted OS-specific isolation boundary is demonstrably blocked.
- Useful read-only tasks work end-to-end.
- Denied operations remain denied despite malicious prompts, model output or Cell behavior.
- Persian/English interaction is useful and measured.
- Memory is inspectable, correctable, exportable and deletable.
- Providers and Skills are scoped, visible and revocable.
- Packaging, updates, rollback and recovery are repeatable.

## 8. Non-goals

- Rewriting Nodecode's agent runtime in Rust.
- Copying or maintaining a Viraz fork of Nodecode.
- Treating Cells as sandboxed code.
- Unrestricted administrator or shell access.
- Mandatory cloud inference or silent audio upload.
- Training a custom model before measuring baseline models.
- Separate permission implementations for different interfaces.

Use PRODUCT.md for user-visible requirements, ARCHITECTURE.md for runtime boundaries, SECURITY.md for authority and IMPLEMENTATION_PLAN.md for build order.