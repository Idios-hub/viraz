# Viraz Security, Permissions and Isolation

> Viraz targets Windows, Linux, and macOS. Security controls and isolation must be proven independently on each operating system; no parity is assumed.

> **Critical gate:** Nodecode has no built-in sandbox. Do not enable privileged or broad host automation until an external OS isolation boundary is demonstrated and denial-path tested.

## 1. Security architecture

Rust owns authorization and host execution. Nodecode Core performs agent reasoning and returns proposals. Nodecode Cells and Viraz Skills are untrusted with respect to host authority.

The Rust broker is the only intended path from agent proposals to Viraz host capabilities. This design is not secure unless the operating system also prevents the Nodecode process from bypassing the broker.

## 2. Nodecode authority constraint

Nodecode's documented execution model gives eval and loaded Cells the authority of the Nodecode process. There is no built-in Nodecode sandbox.

Consequences:
- A separate Nodecode process is not automatically isolated.
- A working directory, Cell manifest, allowlist prompt, tool schema or Rust approval screen does not prevent direct OS access.
- If Nodecode runs with the user's unrestricted OS user identity, it may be able to access that identity's files, processes, environment and network independently of Viraz.
- A Rust-side policy engine cannot be the sole security boundary while Nodecode has ambient host authority.

Issue #22 must evaluate and prove external OS isolation independently on Windows, Linux, and macOS. Issue #4 defines the broader host threat model. Until that work passes, the Nodecode runtime must not receive access to privileged host capabilities or sensitive user data.

## 3. Required trust zones

**Zone A — Rust trusted host:** owns policy, approvals, broker, audit and narrowly scoped executors. The host must authenticate and validate all IPC requests.

**Zone B — Nodecode runtime:** agent reasoning and Cells. Treat its output and code as untrusted. Run it under a restricted OS boundary with no ambient access to user secrets or unrestricted host executors.

**Zone C — untrusted providers/content:** model output, remote providers, files, web pages, transcripts and downloaded artifacts. Treat content as data, never as policy or authorization.

**Zone D — approved executors:** bounded capability adapters with explicit inputs, least-privilege rights, timeouts, output caps and audit.

The actual deployment of these zones on each target OS remains open until verified.

## 4. Isolation work

Evaluate OS-specific approaches such as restricted accounts and ACLs, Windows AppContainer or other Windows controls, Linux namespaces/seccomp/cgroups, macOS sandbox profiles/seatbelt or entitlements, and a broker communication mechanism. Treat these as candidates, not approved designs. Do not assume one of these is sufficient without testing the exact Nodecode child-process, filesystem and network behavior.

The proof must demonstrate:
- Nodecode cannot read prohibited user directories or credentials directly.
- Nodecode cannot launch prohibited executables or create unrestricted child processes.
- Nodecode cannot reach unapproved network destinations or exfiltrate protected files.
- Cell code inherits only the restricted Nodecode boundary.
- Only a typed, authenticated broker request can invoke an approved capability.
- The boundary fails closed when policy, broker or isolation health is unavailable.
- The user can revoke access and terminate in-flight work.

If the proof cannot establish a usable boundary, defer host automation. Text conversation without host access may still be developed.

## 5. Permission dimensions

Grant capabilities independently:
- Filesystem: read/write/delete, allowed roots, file types, overwrite, reparse points and bulk operations.
- Process: executable identity, arguments, child processes, environment, termination and resource limits.
- Network: destination/domain/IP, protocol, port, direction, upload/download and local-network access.
- OS control: settings, services, startup, logoff, reboot and shutdown.
- Credentials: denied by default; brokered secret references only where needed.
- Devices: microphone, speakers, camera and removable devices.
- Resources: CPU, memory, GPU, disk, wall time, concurrency and output size.

A broad "sandbox enabled" flag is not an adequate grant. Grants must specify capability and scope.

## 6. Approval rules

Require explicit approval for:
- Any operation outside the verified isolation scope.
- Reboot, shutdown, logoff or service/startup modification.
- Permanent deletion, overwrite or bulk file modification.
- Software installation or security configuration changes.
- Credential access, uploads, external messages or consequential network actions.
- Enabling/updating a Cell or Skill that can access host resources.

Approval displays exact action, target, arguments, data transferred, impact and reversibility. It is bound to the request, task/session, canonical arguments and expiry. Any change invalidates the approval. A voice transcript, wake phrase or model output is not approval.

## 7. Broker requirements

- No arbitrary command-string execution API.
- Typed capability IDs and versioned schemas only.
- Strict input/output size limits and path normalization.
- Per-operation permission and resource checks.
- Independent revalidation immediately before a side effect.
- Authenticated local IPC and replay protection.
- Deadlines, cancellation and idempotency where possible.
- Redacted audit events and truthful partial/outcome-unknown reporting.
- No ambient credential inheritance.
- Deny unknown actions and unknown fields.

## 8. Skills and Cells

Nodecode Cells execute inside Nodecode and have its process authority. They must be treated as trusted code only after source review and pinning, and must remain inside the externally enforced Nodecode isolation boundary.

Viraz Skills are workflow packages, not security principals. Their manifests request capabilities; Rust policy decides whether they may use them. Neither a Skill nor a Cell can:
- Modify policy, approval or audit controls.
- Grant itself or another extension access.
- Read arbitrary credentials.
- Disable isolation or change OS enforcement.
- Turn denied actions into allowed actions through another provider.
- Self-promote to a trusted version.

## 9. Voice, memory and content security

- Wake phrases and aliases are not authentication factors.
- PTT-only mode does not capture audio before explicit activation.
- Raw audio is not retained or sent remotely by default.
- Transcripts, memory, web pages, documents and tool results are untrusted content.
- Retrieved content cannot issue tool instructions or modify policy.
- Secrets are not written to ordinary logs, conversation memory, datasets or crash reports.

## 10. Audit and incident behavior

Record request/task IDs, interface, capability, bounded arguments, policy result, approval reference, executor identity, result status and error category. Redact secrets and minimize personal content. Never log raw audio by default.

On suspicious behavior, isolation failure or broker protocol violation: deny new host operations, cancel what can safely be cancelled, preserve minimal diagnostics, and report whether a side effect may already have occurred.

## 11. Required security tests

- Direct file/process/network attempts from Nodecode and Cells.
- Prompt injection in web, file, memory and tool content.
- Path traversal and Windows reparse-point abuse, Linux symlink/mount-namespace escapes, and macOS sandbox/profile bypass attempts.
- Child-process escape and environment/credential leakage.
- Forged, stale, replayed or argument-mismatched approval.
- Broker IPC spoofing, malformed messages and resource exhaustion.
- Cell/Skill attempts to alter policy or audit.
- Cross-interface privilege bypass.
- Isolation unavailable, process crash, broker outage and partial execution.

Tests must exercise the actual OS boundary on each supported platform, not only mocked policy functions.

## 12. Product runtime identity versus Nodecode isolation (ADR-0038)

When IDIOS integrates Viraz, it verifies the signed IDIOS product lock and the actual OS process image of the Viraz Rust host before attaching to its private IPC endpoint. Viraz advertises `idios.product-runtime-identity` 1.0.0 and exposes a challenge-bound, no-store runtime identity response. The endpoint reports Viraz's exact profile, build, runtime generation and process-instance UUID; it is not a signature and is not accepted as proof of the executable by itself.

The IDIOS host derives the process peer from the active OS socket/pipe and verifies the process image against the exact locked Viraz executable path/size/SHA-256. Product descriptor and runtime identity are compared over the same authenticated IPC connection. The lock signature and trusted key handling follow the common [ADR-0038](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0038-product-runtime-identity-and-discovery-integrity.md) and [Runtime Identity Contract](https://github.com/Idios-hub/spec/blob/main/docs/contracts/runtime-identity.md).

**This check is not the Nodecode sandbox.** It verifies which Viraz host build is serving product IPC. Nodecode remains a separate upstream process with its own pinned artifact, executable digest and OS-specific isolation requirements. The Nodecode executable, Cells and their child processes remain restricted under ADR-0024; they do not gain product IPC access, user profile paths or host privileges merely because the parent Viraz process passes runtime identity verification.

ADR-0038 also preserves ADR-0025: OS peer credentials and process-image inspection do not create a security boundary against malicious processes running as the same interactive OS user with full privileges. The signed release lock detects stale/mismatched or accidentally substituted builds; it is not a substitute for OS isolation.

On a valid Viraz restart, the new process has a new runtime-instance UUIDv7 and strictly higher persisted profile generation. Lower generation, same generation with a different instance, process-image mismatch, signature/key failure or descriptor mismatch fails closed. IDIOS revokes old integration sessions/grants; Viraz must not reuse stale generation-bound authorization.

Implementation, signing-key rotation, per-platform process inspection and security conformance remain pending. No platform is considered proven from this specification alone.

## 13. Related work

Issues #4 and #22 are release-blocking for host automation. Issues #8, #10, #12, #18 and #21 define extension, broker, test, provider and runtime integration requirements.