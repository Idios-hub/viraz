# Viraz Specification

> Status: architecture and product discussion baseline. No implementation contract is frozen unless marked Accepted in DECISIONS.md.

Viraz is a Windows-first, privacy-conscious personal assistant with three first-class interfaces: a Jarvis-like voice assistant, a desktop application, and a CLI. Persian and English are first-class interaction languages.

## Confirmed decisions

- Interfaces: voice + desktop GUI + CLI, sharing application services and authorization policy.
- Languages: Persian and English, with automatic language handling and mixed-language utterances.
- Voice activation: optional wake-word mode with configurable phrases. Initial examples: Hey Viraz, Hello Viraz, Viraz; aliases such as Jarvis or Jarviz may be configured.
- Push-to-talk: keyboard shortcut and desktop microphone button.
- Privacy: disabling continuous wake-word listening leaves PTT and text input available. In PTT-only mode, microphone capture begins only after explicit user action.
- Autonomy: broader autonomy inside a constrained sandbox; explicit approval for every operation outside it.
- High-impact actions: voice recognition is not authorization. Reboot, shutdown, destructive file operations, credential access, and similar actions require confirmation.

## Specification map

| Document | Responsibility |
|---|---|
| PRODUCT.md | Product goals, interfaces, user-visible behavior, MVP boundaries |
| ARCHITECTURE.md | Logical components, boundaries, data/control flow |
| VOICE.md | Wake-word, PTT, audio lifecycle, privacy, provider contracts |
| SECURITY.md | Threat model, sandbox, permissions, approvals, audit |
| DECISIONS.md | Accepted decisions and unresolved choices |
| REQUIREMENTS.md | Requirement IDs, traceability, acceptance evidence |
| ROADMAP.md | Staged delivery plan and issue dependencies |

## Design principles

1. Local-first by default; network access is explicit and policy-controlled.
2. Provider-neutral contracts for LLM, STT, TTS, wake-word, storage, and tools.
3. Separate language reasoning from deterministic validation, authorization, and execution.
4. Separate memory, skill evolution, dataset curation, and model evolution.
5. Generated code and retrieved content are untrusted until validated.
6. Security policy and audit controls cannot be modified by the agent or its skills.
7. Prefer measurable prototypes over premature framework/provider decisions.
8. Every interface uses the same permission model; no interface is a privilege bypass.

## Status

These documents record decisions and questions before implementation. They do not select a GUI toolkit, audio stack, wake-word engine, STT/TTS provider, model, database, sandbox technology, or packaging framework. Those choices require evidence on the target Windows 10 machine.

See REQUIREMENTS.md and ROADMAP.md for traceability and the discussion sequence.
