# Viraz Specification

> Status: initial architecture discussion draft — not an implementation contract.
> Language: Persian and English. Repository: `m-mdy-m/viraz`.

## Purpose

Viraz is a privacy-conscious personal assistant with a Jarvis-like voice experience, a desktop application, and a CLI. It should combine local models with explicit tools, memory, skills, and optional online capabilities rather than expecting one small model to do everything.

## Current confirmed decisions

- **Interfaces:** voice assistant + desktop GUI + CLI. They are peers over shared application services; none is the source of truth for business logic.
- **Languages:** Persian and English, with automatic language detection and the ability to switch within a conversation.
- **Voice activation:** configurable wake phrases such as `Hey Viraz`, `Hello Viraz`, and `Viraz`. Natural commands that address the assistant by name should be supported where technically reliable.
- **Push-to-talk:** supported through a configurable keyboard shortcut and a desktop microphone button.
- **Privacy:** continuous wake-word listening is optional and can be disabled. Disabling it must not disable push-to-talk. In PTT-only mode, audio capture starts only after an explicit key/button action.
- **Execution permissions:** broader autonomy is allowed inside a constrained sandbox. Actions outside the sandbox require explicit user approval.
- **Sensitive actions:** recognizing a spoken command is not equivalent to authorizing it. Reboot, shutdown, destructive file operations, credential access, and other high-impact actions follow explicit confirmation and permission policies.

## Architecture principles

1. Keep the core, interfaces, model providers, tools, memory, and skills separated behind documented contracts.
2. Prefer local-first processing; make network access explicit, observable, and policy-controlled.
3. Do not bind the system to one LLM, STT, TTS, or wake-word provider.
4. Separate conversational reasoning from deterministic tool execution and authorization.
5. Treat memory, skill creation, dataset curation, and model training as distinct evolution paths.
6. Never let an agent silently weaken its own sandbox, permission policy, or audit controls.
7. Make important behavior testable, observable, and reversible.

## Documents

- [Architecture](ARCHITECTURE.md) — logical components and boundaries.
- [Product requirements](PRODUCT.md) — interfaces and user-facing behavior.
- [Voice and audio](VOICE.md) — wake word, PTT, listening modes, and audio lifecycle.
- [Security model](SECURITY.md) — sandbox, permissions, approvals, and audit.
- [Decision log](DECISIONS.md) — accepted decisions and unresolved questions.

## Scope of this draft

This is a starting point for discussion. It intentionally does not select final model sizes, frameworks, audio providers, databases, packaging systems, or Windows integration APIs. Those choices require focused issues, compatibility checks, and measurable prototypes before implementation.
