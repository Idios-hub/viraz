# Viraz ↔ IDIOS Integration

**Status:** Accepted contract baseline; implementation and per-platform validation pending  
**Contract family:** idios.product-integration 1.0.0  
**Provider:** Viraz  
**Integrated host:** IDIOS

## Product boundary

Viraz is an independently distributable personal assistant. IDIOS is an additional host and integrated user experience; it does not own Viraz's assistant identity, session/task lifecycle, conversations, durable memory, provider configuration, approvals, audit, or Nodecode runtime.

Viraz owns its Rust host, interfaces, policy, approvals, capability broker, audit, provider configuration, data lifecycle and Nodecode integration. IDIOS owns workspace identity, workspace records, domain APIs, and authorization for every operation on IDIOS-owned data.

The former IDIOS Mimi platform is legacy implementation evidence and migration input. It is not the target assistant runtime and must not become a parallel production agent engine.

## Runtime model

- Viraz is a separately supervised local product runtime.
- IDIOS starts Viraz lazily or attaches to an existing same-user Viraz runtime.
- Standalone Viraz and IDIOS integration attach to the same Viraz profile/runtime.
- Communication uses the Product Integration Contract over private OS IPC: Unix domain socket on Linux/macOS, Windows named pipe.
- The transport uses HTTP/1.1 semantics over the IPC stream and authenticates peers through OS identity/ACLs. Do not expose product IPC over TCP, LAN, or a browser.
- IDIOS proxies the integrated browser experience through same-origin routes. Browser code does not receive IPC paths, handles, host capabilities, or credentials.
- Viraz owns its own store and migrations. IDIOS does not open Viraz private databases or execute Viraz migrations.

## Session and context hand-off

- No workspace context is supplied by default.
- IDIOS provides only user-selected, explicitly granted context for a specific Viraz session/task.
- A context descriptor identifies product/profile/object IDs, resource type, version, classification, and permitted operation; it is not a filesystem path.
- A session-bound, time-limited scope handle is delivered over authenticated local IPC. It cannot be reused by another session and is revoked on session close or grant revocation.
- PRIVATE data requires explicit context selection. SENSITIVE data is denied to model/agent context unless separately granted for the exact resource and operation; remote provider transmission requires a further explicit confirmation.
- SECRET values are never sent to Viraz, Nodecode, prompt context, browser JavaScript, or ordinary logs.

## Capability request flow

1. Nodecode/model proposes a typed capability request.
2. Viraz validates it against its registered capability catalogue, session, risk and approval policy.
3. Viraz requests the exact IDIOS operation through the host capability API with an operation ID, idempotency key, resource type/ID/version, typed arguments, classification, risk, user-visible summary and expiry.
4. IDIOS validates the scope handle and independently authorizes the operation against current workspace policy and the owning domain service.
5. High-impact or irreversible actions require explicit user confirmation. A prior Viraz approval is not sufficient to authorize IDIOS data access.
6. IDIOS executes through its owning domain application service, records its authorization/audit result, and returns a typed result.
7. Viraz records cross-product correlation and presents the actual executor outcome. A model claim is never a successful write.

Viraz policy and IDIOS resource authorization are complementary required checks. Neither replaces the other. Arbitrary SQL, shell, raw database access, wildcard resource grants, and direct filesystem access to the IDIOS workspace are not exposed.

## Runtime and failure lifecycle

- One writable Viraz runtime is allowed per local profile.
- Client leases heartbeat every 10 seconds and expire after 30 seconds; after the last client releases its lease, the runtime may exit after five minutes idle unless a task/write is active.
- Runtime descriptor and readiness are validated before integration. An unknown required major version, invalid product identity, missing capability, or failed integrity check disables only Viraz integration.
- When Viraz is unavailable, IDIOS and Shelf continue to operate. When IDIOS is unavailable, Viraz remains usable standalone but cannot access IDIOS workspace data.
- Cancellation and retry follow idempotency rules. A timeout does not imply a failed side effect; query durable operation state before retry.

## Nodecode boundary

Viraz manages upstream Nodecode Core as a distinct runtime. Initial compatibility pin: official Nodecode v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e. The Idios-hub/nodecode fork is mirror/patch staging only, not a moving production dependency.

Nodecode has no built-in sandbox. A separate process is not sufficient isolation. Viraz must not enable model-driven host automation on an operating system until direct filesystem, process, network, child-process, credential, resource-exhaustion and broker-bypass denial tests pass on that OS. Nodecode Cells inherit Nodecode process authority and are not sandboxes.

## Release and compatibility

- IDIOS pins exact compatible Viraz build ID, product version and contract version in its integrated product lock manifest.
- Viraz owns the Nodecode version pin and reports its verified runtime identity to IDIOS; IDIOS does not override it.
- Contract compatibility is SemVer. Providers support the current and previous major for 12 months. A breaking change requires at least 90 days deprecation notice, except an urgent documented security fix.
- Product updates are staged side-by-side, verified and health-tested before promotion. Viraz owns Viraz migrations; failed readiness rolls back the runtime binary without silently reverting destructive data migrations.

## Acceptance gates

1. Standalone Viraz and IDIOS integration attach to the same Viraz profile/runtime without duplicate sessions or stores.
2. OS IPC rejects a different OS user; no product IPC listener is reachable over TCP/LAN.
3. Session-scoped context and capability handles expire and revoke correctly.
4. Viraz policy and IDIOS workspace authorization both run before a host operation.
5. Task state, cancellation, idempotency, events and uncertain outcomes are conformance-tested.
6. Viraz unavailability does not block IDIOS; IDIOS unavailability does not block standalone Viraz.
7. Nodecode pin integrity and per-OS isolation gates pass before enabling host automation.
8. Version mismatch disables only Viraz integration and is visible to the user.

Canonical contract: https://github.com/Idios-hub/spec/blob/main/docs/contracts/product-integration.md  
Canonical decisions: ADR-0012, ADR-0015, ADR-0020, ADR-0022, ADR-0023.
