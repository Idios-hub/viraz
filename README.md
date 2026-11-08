# Viraz

**Viraz is a personal, Windows-first AI assistant for understanding, organizing, and safely operating its owner's digital environment.**

It combines a Jarvis-like voice assistant, a desktop application, and a command-line interface. These are three ways to use one assistant—not separate products with duplicated logic.

> **Project status:** product definition and architecture specification. The repository is specification-first; no implementation baseline or technology stack is frozen yet.

## What Viraz is

Viraz is intended to be a persistent personal assistant with:

- **Natural conversation:** Persian and English are first-class languages, including mixed-language input.
- **Voice interaction:** optional wake-word activation (for example, “Hey Viraz”, “Hello Viraz”, or “Viraz”) and push-to-talk from a configurable keyboard shortcut or desktop microphone button.
- **A desktop home:** a graphical control center for conversation, activity, approvals, memory, skills, providers, and privacy.
- **A CLI:** an efficient interface for interactive use, scripts, diagnostics, and administration.
- **Useful capabilities:** local files and applications, Windows system information/actions, web search, weather, reminders, and user-approved extensions.
- **Personal context:** inspectable memory and searchable knowledge, separate from transient conversation context.
- **Controlled extensibility:** versioned skills with declared permissions, validation, sandbox execution, enable/disable controls, and rollback.
- **Controlled improvement:** experience review, dataset curation, model evaluation, and optional training—never silent self-modification of the security boundary.

## Product principles

1. **One assistant, three peer interfaces.** Voice, desktop, and CLI share the same application services and authorization policy.
2. **Local-first, not local-only.** Prefer local processing where practical. Network-connected providers are optional, visible, and explicitly configured.
3. **The model does not grant authority.** Models propose; deterministic validation and policy code decide whether an action may run.
4. **Privacy is a product feature.** Continuous wake-word monitoring is optional. Turning it off leaves PTT and text input available. In PTT-only mode, microphone capture begins only after explicit activation.
5. **Sandbox autonomy, host approval.** Viraz may have broader but bounded autonomy inside a constrained sandbox. Every operation outside it requires explicit approval.
6. **No invisible side effects.** The user can see when Viraz is listening, processing, waiting for approval, executing, or finished.
7. **Learn carefully.** Memory, skills, curated experience, and model weights have separate lifecycles.

## Important safety boundary

Saying “Viraz, reboot the computer” is a request, not proof of authorization. A recognized name, wake phrase, push-to-talk activation, transcript, model response, or generated skill is never by itself permission to perform a high-impact operation. Reboot, shutdown, destructive file changes, credential access, software installation, and all out-of-sandbox operations require explicit approval under [spec/SECURITY.md](spec/SECURITY.md).

## Start with the specifications

Suggested reading order:

1. [Product vision](spec/VISION.md) — why Viraz exists and what it is meant to become.
2. [Product requirements](spec/PRODUCT.md) — user-visible behavior, scenarios, and MVP boundaries.
3. [Logical architecture](spec/ARCHITECTURE.md) — system shape and trust boundaries.
4. [Component contracts](spec/COMPONENTS.md) — responsibilities and interaction rules.
5. [Voice and audio](spec/VOICE.md) — wake-word, PTT, audio lifecycle, and privacy.
6. [Security and sandbox](spec/SECURITY.md) — permissions, approvals, and threat model.
7. [Memory](spec/MEMORY.md) and [data/storage](spec/DATA.md).
8. [Models](spec/MODELS.md) and [skills](spec/SKILLS.md).
9. [Desktop, CLI, and voice UX](spec/UX.md).
10. [Integrations](spec/INTEGRATIONS.md) and [testing](spec/TESTING.md).
11. [Requirements](spec/REQUIREMENTS.md), [decisions](spec/DECISIONS.md), [roadmap](spec/ROADMAP.md), and [glossary](spec/GLOSSARY.md).

The full document map is in [spec/README.md](spec/README.md).

## Current feasibility target

The initial development environment is Windows 10 with a reported NVIDIA Quadro P1000 (4 GB VRAM) and 32 GB system RAM. This is a benchmark target, not a promise that every model, speech engine, or sandbox will run on it. Provider and framework choices must be validated on the actual machine.

## What is intentionally not decided

No GUI toolkit, programming language, audio capture API, wake-word engine, STT/TTS provider, LLM, database, sandbox implementation, package format, or cloud provider is selected yet. A proposal becomes an implementation decision only after alternatives, evidence, trade-offs, and consequences are recorded in [spec/DECISIONS.md](spec/DECISIONS.md).

## Repository status

- Documentation and architecture discussion are active.
- Open GitHub Issues represent bounded research, design, and prototype work.
- An open issue does not mean its feature is implemented.
- The first implementation milestone should be a safe, text-first vertical slice, followed by PTT, before default-on continuous listening or broad host automation.

## License

This is a private, proprietary project. The repository's [LICENSE](LICENSE) reserves all rights; GitHub access does not grant permission to reuse, distribute, or create derivative works. No open-source license is granted at this time.
