# Viraz Repository Agent Guide

## 1. Product identity and status
Viraz is an independent cross-platform personal AI assistant for Windows, Linux, and macOS, with voice, desktop, and CLI interfaces. Its shared application host is intended to be written in Rust and to integrate the real upstream Nodecode Core through Nodecode's supported RPC boundary.

Viraz is currently specification-first. The main branch contains product/architecture/security specifications and repository tooling, not a validated production Rust host, Nodecode integration, or OS isolation boundary. Do not describe target directories, diagrams, issues, draft PRs, or design decisions as completed runtime behavior.

## 2. Ownership and responsibility
Viraz owns:
- Assistant product identity, settings, configuration, lifecycle, and interfaces.
- Assistant task/session orchestration and user-facing assistant conversations.
- Durable assistant memory and Viraz-owned knowledge metadata.
- Provider configuration and provider lifecycle metadata; secrets must use the approved secure-secret mechanism.
- Policy evaluation, permission grants, approval workflows, and revocation.
- Audit records, data lifecycle, retention, and export of Viraz-owned data.
- The Viraz-owned broker and deterministic capabilities that operate on Viraz-owned state or explicitly approved platform capabilities. It does not own or authorize IDIOS workspace operations; those are served and enforced by the IDIOS host.
- Nodecode provisioning/version pin, process supervision, RPC compatibility bridge, and Nodecode integration lifecycle.
- Voice/device coordination and platform-specific adapters within the accepted capability policy.

Viraz does not own IDIOS workspace data, Projects, Issues, repositories, or IDIOS resource authorization. It does not own Shelf library, PDF bytes, reading progress, bookmarks, annotations, quotes, or Reader migrations. It does not own the Nodecode agent loop, upstream source, or Nodecode's native internal session semantics beyond the adapter boundary.

## 3. Architecture
The selected direction is a shared Rust application host plus the real upstream Nodecode Core as an independently managed agent runtime.

Logical trust and dependency flow:
Voice/Desktop/CLI adapters → Rust application services → policy/approval → narrow broker → bounded OS/provider executors
Rust application services ↔ Nodecode RPC supervisor ↔ isolated Nodecode Core

- Rust owns application lifecycle, deterministic services, policy, approvals, audit, data, resource limits, cancellation, and host capability authorization.
- Nodecode owns agent execution, reasoning loop, and Nodecode-native runtime/session behavior.
- The Rust RPC bridge translates the supported Nodecode protocol into Viraz task/event contracts. It does not grant host authority.
- Nodecode Cells execute inside Nodecode and inherit Nodecode's process authority. They are not a host security boundary.
- Viraz Skills are workflow packages that request capabilities; they are not security principals and cannot authorize themselves.
- Logical independent agents do not automatically require one OS process per agent. Prefer explicit logical sessions unless security, reliability, or resource evidence requires process separation.

Do not reimplement the Nodecode agent loop, create a competing orchestrator, or silently introduce a second model gateway for agent reasoning.

## 4. Security is a release gate, not a UI feature
Nodecode has no built-in sandbox. A separate process, working directory, prompt allowlist, Cell manifest, or Rust approval dialog does not by itself prevent direct operating-system access.

Treat Nodecode, Cells, Skills, model output, providers, files, web pages, transcripts, and retrieved memory as untrusted. Rust policy is necessary but not sufficient: the operating system must enforce the required isolation boundary.

Mandatory safety rules:
- No interactive real-Nodecode model-driven session or host automation on an OS until that OS has passed its isolation proof.
- Fake RPC fixtures and host/CLI tests that do not start real Nodecode may be used for design/contract work.
- Any real Nodecode RPC feasibility work before the isolation proof must run only in a disposable restricted environment with no user files, secrets, writable personal workspace, or unrestricted network.
- Do not provide Nodecode or Cells ambient access to user home directories, credentials, unrestricted process execution, or host network.
- Nodecode output is a proposal, never an authorization.
- Every Viraz-owned platform operation must pass Viraz policy/approval and its relevant OS enforcement. An IDIOS-owned workspace operation additionally requires an independent grant and authorization decision from the IDIOS host; Viraz must call the IDIOS-hosted API rather than execute that operation itself.
- Deny unknown capability IDs, unknown fields, malformed requests, stale grants, replayed approvals, and unavailable isolation health.
- Fail closed when broker, policy, or isolation health is unavailable.

Platform isolation must be proven independently for Windows, Linux, and macOS. A passing test on one OS does not establish support on another. Follow spec/SECURITY.md, spec/PLATFORMS.md, and accepted ADRs; treat candidate OS mechanisms as unproven until denial-path tests establish the boundary.

## 5. Nodecode integration boundary
- Integrate the real upstream Nodecode Core through its documented, supported RPC interface.
- Do not embed, copy, or reimplement its agent loop.
- Viraz owns the immutable upstream release/commit pin and compatibility policy.
- The Idios-hub/nodecode fork is a mirror/temporary patch-staging repository only. Do not consume its moving main branch or floating tags as a production dependency.
- Any fork-only patch requires the provenance, license/security review, reproducible build, SBOM/NOTICE audit, digest pinning, and explicit runtime-lock update described in the fork policy.
- Keep RPC protocol stdout separate from diagnostics on stderr. Treat malformed frames, protocol contamination, sequence errors, and incompatible versions as failures.
- Map Nodecode sessions/events to Viraz task contracts without pretending admission/queued status means turn completion.
- Handle replay/cursors, live-only deltas, durable completion/failure/cancellation, backpressure, cancellation, process exit, and restart semantics explicitly.
- Cells are Common Lisp/ASDF extensions, not Rust crates or sandboxed plugins. Keep them thin and do not give them privileged host execution.

## 6. Cross-product integration

### IDIOS
- IDIOS owns workspace records and host-side resource authorization.
- Viraz owns assistant data and policy decisions.
- IDIOS workspace context is not available to Viraz by default. Access must be exact, selected, explicitly granted, purpose-bound, session-bound, bounded, and revocable.
- For a host operation, both Viraz policy/approval and IDIOS host authorization must pass. Neither product may assume the other's approval.
- Use versioned public contracts and private OS IPC as specified. Do not access IDIOS private databases or source packages.
- Browser interfaces reach Viraz only through the IDIOS host's authorized same-origin integration path where defined; do not expose private product IPC directly to browser code.

### Shelf
Shelf owns Reader data and the Shelf runtime. Viraz may consume only explicit public references/context granted for a task; it must not read Shelf's private database or document store directly. Document context must be source-bounded and data-classification-aware.

## 7. Rust implementation rules (when implementation is authorized)
- Use stable Rust and Cargo workspace conventions selected by the repository's implementation specification.
- Keep shared application logic portable; isolate OS-specific code behind explicit platform adapter modules.
- Use typed request/response/event models and explicit error enums; avoid stringly typed capability dispatch.
- Keep policy and authorization deterministic and independently testable. Model output must never mutate policy state or grant permissions.
- Keep Nodecode RPC parsing/translation separate from application policy and broker execution.
- Avoid holding locks across blocking process, network, or filesystem operations.
- Bound frame sizes, queues, output, concurrency, memory, CPU, and wall-clock duration.
- Make cancellation and shutdown explicit; report uncertain side effects rather than claiming cancellation undid them.
- Use structured, redacted logs. Never log credentials, raw audio, unrestricted transcripts, private file contents, or secret-bearing environment variables.
- Keep unsafe Rust and FFI isolated, documented, and minimized. Do not use unsafe code as a shortcut around platform security APIs.
- Keep public contracts versioned and independent from internal Rust structs.

## 8. Platform adapter rules
- Shared behavior belongs in portable Rust services.
- Windows, Linux, and macOS system APIs, secure storage, process restrictions, IPC, audio devices, and packaging belong behind platform adapters.
- Do not claim cross-platform parity based only on compilation or cross-compilation.
- A supported platform requires native runtime, integration, security denial-path, install/update/uninstall, and recovery evidence.
- If the required isolation boundary cannot be demonstrated on a platform, host automation remains disabled on that platform.

## 9. Data, privacy, and provider rules
- Keep Viraz-owned durable memory distinct from Nodecode native session artifacts and IDIOS workspace data.
- Define retention and deletion for every persistent category.
- Keep secrets out of ordinary settings, prompts, memory, logs, crash reports, and backups.
- Remote inference and provider calls must disclose data flow and require the appropriate configuration/permission; never silently fall back to a remote provider.
- Filesystem and network permissions are independent. Reading a private file does not grant permission to upload it.
- Treat external content and prompt-injection attempts as untrusted data.
- Use scoped secret references rather than copying credentials into Nodecode context or Cells.

## 10. Tests and evidence
Once implementation is authorized, quality gates must include formatting, linting, unit tests, contract/schema tests, fake-process RPC tests, platform adapter tests, real Nodecode compatibility tests only after the relevant isolation gate, and native OS security denial-path tests.

Tests must cover malformed/oversized frames, protocol version skew, process crash/restart, event replay, cancellation, backpressure, forged/stale approvals, broker spoofing, capability scope violations, data leakage, and failure-closed behavior.

Record exact OS version, toolchain, Nodecode pin, commands, and results. Distinguish NOT RUN, FAILED, PASSED, and NOT APPLICABLE. A mocked policy test is not evidence of OS isolation.

## 11. Specification and change workflow
Before proposing a change:
1. Read README.md, spec/README.md, the relevant spec pages, docs/adr/, and SECURITY.md.
2. Check the owning GitHub Issue and avoid duplicating active work.
3. Identify the owner of the data, capability, protocol, and failure path.
4. Keep proposal, accepted design, implementation, and validated support status distinct.
5. Update the normative spec/ADR before changing architecture.
6. Keep changes scoped; update changelog and compatibility notes when appropriate.
7. Do not introduce an unapproved provider, capability, transport, permission, or runtime dependency.

Current work mode is specification and architecture first. Do not start implementation or enable real Nodecode sessions/host operations without explicit authorization and the security gates above.

## 12. Repository workflow
The active integration branch is main. Follow docs/BRANCHING.md and CONTRIBUTING.md. Do not use the legacy develop branch as a PR or merge destination. For documentation-only changes, validate links, terminology, and consistency with accepted decisions. Do not add placeholder checks that appear to pass while doing no work.
