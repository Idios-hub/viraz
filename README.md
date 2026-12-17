# Viraz

**Viraz is a cross-platform personal AI assistant for Windows, Linux, and macOS, with voice, desktop, and CLI interfaces.**

Viraz combines a shared Rust application host with the real upstream [Nodecode Core](https://github.com/nodecode-ai/nodecode) runtime. Language models handle reasoning and language; deterministic Rust services own permissions, approvals, scheduling, and host operations.

## Status

Viraz is currently specification-first. The architecture is defined, but production code, Nodecode integration, platform adapters, isolation, and installers are not yet validated. See the [platform support matrix](spec/PLATFORMS.md).

## Architecture

- **Rust host:** shared application services, interfaces, policy, broker, data, and lifecycle.
- **Nodecode Core:** upstream agent runtime, supervised through its documented RPC boundary.
- **Platform adapters:** OS-specific implementations behind shared contracts.
- **Security:** host automation stays disabled on an OS until its isolation boundary is independently proven.

## Documentation

Start with the [specification index](spec/README.md) and [implementation plan](spec/IMPLEMENTATION_PLAN.md).

- [Architecture](spec/ARCHITECTURE.md)
- [Platform support](spec/PLATFORMS.md)
- [Security](spec/SECURITY.md)
- [Development](spec/DEVELOPMENT.md)
- [Requirements](spec/REQUIREMENTS.md)
- [Roadmap](spec/ROADMAP.md)

## Development

There is no runnable application yet. Development prerequisites and planned validation are documented in [spec/DEVELOPMENT.md](spec/DEVELOPMENT.md). Do not treat the target repository layout as implemented source code.

## License

Proprietary. See [LICENSE](LICENSE).
