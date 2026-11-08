# Viraz — Product Vision

> Status: foundational product definition for discussion. This document explains the product's identity and intended value; it does not freeze technology choices.

## 1. The idea

Viraz is a personal AI assistant that can understand what its owner is asking, use authorized capabilities to help, remember information the owner chooses to preserve, and improve its usefulness through a controlled extension and evaluation process.

The intended feeling is closer to having a capable digital companion on the computer than opening a chatbot website. The assistant should be reachable by voice, approachable through a desktop application, and efficient from a terminal. It should maintain a coherent understanding of the user's ongoing tasks across those interfaces, subject to the user's privacy and retention settings.

Viraz is not simply speech-to-text connected to an LLM. Nor is it an autonomous shell that can do anything the host operating system permits. It is an application with explicit services, data ownership, permissions, auditability, and recoverable behavior.

## 2. The product promise

A user should be able to say or type a natural request such as:

- “Viraz, find the latest document I worked on.”
- “Hey Viraz, what is the weather today?”
- “Viraz, explain what this error means.”
- “Viraz, open my editor and find the project I was working on.”
- “Viraz, remind me about this tomorrow.”
- “Viraz, organize these files, but show me what you plan to change first.”
- “Viraz, restart Windows.”

Viraz should understand the intent, gather missing context, choose a suitable capability, explain uncertainty, and perform only those actions authorized by policy. It should be comfortable asking a question or showing a proposed plan rather than guessing.

For consequential actions, the user's request is only the beginning of the workflow. Viraz must show the exact action and obtain approval before it changes the host outside its permitted sandbox or performs a high-impact operation.

## 3. Three interfaces, one assistant

### Voice assistant

A Jarvis-like experience is the primary interaction vision. The user can enable configurable wake phrases such as “Hey Viraz”, “Hello Viraz”, or “Viraz”, and may configure aliases such as “Jarvis” or “Jarviz”. Push-to-talk remains available independently through a keyboard shortcut or desktop microphone button.

Continuous wake-word monitoring must be controllable and disableable. When it is off, PTT still works; in PTT-only mode, the microphone is not captured before the user explicitly activates it.

### Desktop application

The desktop app is the control center. It is where the user can see what Viraz is doing, review and approve operations, inspect activity, manage memory and skills, configure model and speech providers, and control privacy settings. It should not be a second implementation of assistant logic.

### CLI

The CLI is the keyboard-first and automation interface. It should support interactive conversations, scripts, diagnostics, configuration, task status, and administration. It uses the same services and permissions as the desktop app and voice assistant.

## 4. Who it is for

The initial design target is one person using a personal Windows computer. This permits a focused local-first experience and a user-owned memory model. The architecture should not make multi-user operation impossible, but multi-user collaboration, shared organizational policy, and hosted SaaS operation are outside the first product boundary.

The development machine currently reported for feasibility work is Windows 10, NVIDIA Quadro P1000 with 4 GB VRAM, and 32 GB system RAM. That is a practical benchmark target, not a guarantee that every proposed model or audio provider will fit.

## 5. The assistant's capabilities

Viraz is expected to grow through capability groups rather than one enormous privileged agent:

1. Conversation and language handling.
2. Voice capture, wake-word activation, STT, and optional TTS.
3. User-controlled memory and document knowledge.
4. Local files and approved application interactions.
5. Windows status, process inspection, and selected OS actions.
6. Web search and explicitly configured network providers.
7. Weather, reminders, notifications, and time-aware tasks.
8. Skills that package reusable workflows.
9. Developer and repository workflows where the user grants access.
10. Evaluation and carefully controlled improvement.

These are product capability areas, not a statement that all features belong in the first release.

## 6. What makes Viraz trustworthy

- The user can always tell whether the microphone is off, monitoring for a wake phrase, or actively recording.
- Disabling continuous listening does not break PTT or text interaction.
- Raw audio is not retained by default, and remote audio transmission is not silently enabled.
- Memory is reviewable and correctable; conversation history is not silently treated as permanent memory.
- Model output is a proposal, not authority.
- Every out-of-sandbox operation requires explicit approval.
- Skills start untrusted and disabled, declare their permissions, and cannot grant themselves new authority.
- The system reports partial completion and failure honestly.
- The user can cancel tasks and revoke permissions.
- New model versions and skills are evaluated and can be rolled back.

## 7. Product principles

### Local-first, not local-only

The assistant should perform useful work locally wherever practical, but should not pretend every model, search, or speech task can be solved well offline. Remote services may be configured deliberately, with data-flow disclosure and per-capability network permission.

### Natural interaction, deterministic enforcement

Language models are useful for understanding, conversation, planning, and drafting structured proposals. They are not trusted to enforce security, validate every argument, or determine whether the user has granted permission. Those jobs belong to deterministic application code.

### Extensible, never self-authorizing

Viraz should be able to gain capabilities through skills and adapters. A skill must declare what it needs and run within an enforced boundary. Neither a skill nor the assistant can edit the mechanism that decides its authority.

### Learn from evidence, not every utterance

The system may learn useful preferences through explicit memory controls and may improve skills or models through a review process. It must not automatically convert every conversation into permanent memory or training data.

### Make state visible

A task is not merely a chat response. It can be queued, running, awaiting approval, cancelled, failed, completed, or partially completed. The interface must make this state clear.

## 8. What Viraz is not

- Not an unrestricted administrator agent.
- Not a mandatory cloud assistant.
- Not an always-listening product that hides or prevents disabling microphone capture.
- Not a system where wake words or voice biometrics substitute for approval.
- Not a single model whose weights must contain all user knowledge.
- Not a self-modifying program with unrestricted access to its own host.
- Not a collection of three separate products with inconsistent permissions.
- Not a replacement for backups, antivirus, operating-system security, or human judgment.

## 9. Success criteria

Viraz is moving in the right direction when:
- The user can complete a useful task from voice, desktop, or CLI without different behavior or permission loopholes.
- PTT-only mode can be proven not to capture audio before activation.
- The assistant can use a small set of tools reliably and explain the result.
- Denied operations stay denied even when the model, interface, skill, or retrieved content asks otherwise.
- The user can inspect, correct, export, and delete personal memory.
- Skills are useful, reviewable, bounded, and reversible.
- Provider choices are based on measured quality, latency, compatibility, licensing, and resource use.
- New capabilities can be added without destabilizing the core or weakening the security model.

## 10. How to use this vision

Use this document to evaluate product scope and priorities. Use PRODUCT.md for concrete user-visible requirements, ARCHITECTURE.md and COMPONENTS.md for system boundaries, SECURITY.md for authority, and DECISIONS.md for unresolved technology and policy choices.
