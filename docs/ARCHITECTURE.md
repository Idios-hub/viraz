# Architecture Overview

Viraz has a shared Rust application host and integrates the real upstream [Nodecode Core](https://github.com/nodecode-ai/nodecode) as its agent runtime.

Rust owns product lifecycle, interfaces, deterministic services, policy, approvals, audit, data, and the narrow host-capability broker. Nodecode owns agent execution and remains an independently managed upstream runtime connected through its RPC boundary.

Windows, Linux, and macOS are equal first-class targets. Shared behavior belongs in portable Rust services; OS-dependent behavior belongs behind platform adapters. Nodecode provisioning, RPC compatibility, and OS-enforced isolation must be proven independently on each platform.

This document is an entry point, not a second specification. See [spec/ARCHITECTURE.md](../spec/ARCHITECTURE.md) for boundaries, contracts, process topology, and security invariants, and [spec/PLATFORMS.md](../spec/PLATFORMS.md) for support gates.
