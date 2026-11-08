# Viraz

Viraz is a personal, Windows-first assistant project: a Jarvis-like voice assistant, a desktop application, and a CLI built around shared services, user-controlled memory, replaceable local AI providers, and a strict permission model.

> **Project status:** specification and architecture discussion. Implementation has not started as a committed product baseline.

## Product direction

- Persian and English conversations, including mixed-language input.
- Optional wake-word activation with configurable phrases such as Hey Viraz, Hello Viraz, and Viraz. Optional aliases may include Jarvis/Jarviz.
- Push-to-talk through a configurable keyboard shortcut or desktop microphone button.
- Disabling continuous listening does not disable PTT. In PTT-only mode, audio capture starts only after explicit user action.
- Desktop GUI and CLI share the same application services and security policy.
- Broader autonomy is permitted only inside a constrained sandbox. Every operation outside it requires explicit approval.
- Voice recognition never authorizes high-impact actions such as reboot, shutdown, destructive file changes, or credential access.

## Documentation

- [Specification index](spec/README.md)
- [Product requirements](spec/PRODUCT.md)
- [Logical architecture](spec/ARCHITECTURE.md)
- [Voice and audio](spec/VOICE.md)
- [Security and sandbox](spec/SECURITY.md)
- [Architecture decisions](spec/DECISIONS.md)
- [Requirements and traceability](spec/REQUIREMENTS.md)
- [Roadmap](spec/ROADMAP.md)

## Development status

The current work is specification-first. Frameworks, model providers, audio providers, storage, sandbox technology, and packaging are intentionally not locked in until prototypes and benchmarks provide evidence on the target Windows environment.

See the GitHub Issues for scoped research and validation tasks. An issue being open means the work is planned or under discussion, not implemented.

## License

This repository is currently private and proprietary. See [LICENSE](LICENSE). No open-source license is granted at this time.
