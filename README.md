# Viraz

Viraz is a cross-platform personal AI assistant for **Windows, Linux, and macOS**, with voice, desktop, and CLI interfaces.

The shared host is written in Rust and integrates the real upstream [Nodecode Core](https://github.com/nodecode-ai/nodecode) through its RPC boundary. The initial compatibility pin is Nodecode v0.1.23 (commit 4512b74b29585f9d1260edfc60c444ddaa99037e); the Idios-hub/nodecode fork is mirror/patch staging only. Models handle reasoning; Rust owns policy, permissions, and host operations.

Viraz is an independent product and is also integrated into IDIOS as a separately supervised local runtime over private OS IPC. IDIOS owns and authorizes its own workspace data; Viraz owns assistant identity, sessions, memory, policy, approvals, audit, and Nodecode lifecycle. See [IDIOS integration](spec/IDIOS-INTEGRATION.md).

**Status:** specification-first. Production code, Nodecode compatibility, and OS-level security boundaries are not yet validated.

Start here: [specification](spec/README.md) · [platform matrix](spec/PLATFORMS.md) · [architecture](spec/ARCHITECTURE.md) · [development](spec/DEVELOPMENT.md) · [security](SECURITY.md)

See [CONTRIBUTING.md](CONTRIBUTING.md) before contributing.
