# Viraz

Viraz is a cross-platform personal AI assistant for **Windows, Linux, and macOS**, with voice, desktop, and CLI interfaces.

The shared host is written in Rust and integrates the real upstream [Nodecode Core](https://github.com/nodecode-ai/nodecode) through its RPC boundary. Models handle reasoning; Rust owns policy, permissions, and host operations.

**Implementation status:** the initial Rust host foundation is being introduced. The current CLI supports `version` and `status`; the generic JSON-lines module provides bounded framing only. Nodecode protocol compatibility, process supervision, product IPC, and OS isolation are not yet implemented or validated. No interactive model-driven Nodecode session or host automation is enabled.

Start here: [specification](spec/README.md) · [platform matrix](spec/PLATFORMS.md) · [architecture](spec/ARCHITECTURE.md) · [development](spec/DEVELOPMENT.md) · [security](SECURITY.md)

See [CONTRIBUTING.md](CONTRIBUTING.md) before contributing.
