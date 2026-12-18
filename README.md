# Viraz

Viraz is a cross-platform personal AI assistant for **Windows, Linux, and macOS**, with voice, desktop, and CLI interfaces.

The shared host is written in Rust and integrates the real upstream [Nodecode Core](https://github.com/nodecode-ai/nodecode) through its RPC boundary. Models handle reasoning; Rust owns policy, permissions, and host operations.

**Status:** specification-first. Production code, Nodecode compatibility, and OS-level security boundaries are not yet validated.

Start here: [specification](spec/README.md) · [platform matrix](spec/PLATFORMS.md) · [architecture](spec/ARCHITECTURE.md) · [development](spec/DEVELOPMENT.md) · [security](SECURITY.md)

See [CONTRIBUTING.md](CONTRIBUTING.md) before contributing.
