# Viraz Security, Permissions and Isolation

> Viraz targets Windows, Linux, and macOS. Security controls and isolation must be proven independently on each operating system; no parity is assumed.

> **Critical gate:** Nodecode has no built-in sandbox. Do not start an interactive, model-driven Nodecode session or enable host automation until an external OS isolation boundary is demonstrated and denial-path tested on that OS.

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

Viraz's initial Nodecode pin is official upstream v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e. The organization fork is mirror/patch staging only. Issue #22 must prove external OS isolation independently on Windows, Linux, and macOS; Issue #4 owns the broader host threat model. Until the proof passes, Nodecode receives no privileged host capabilities or SENSITIVE user data.

## 3. Required trust zones

**Zone A — Rust trusted host:** owns policy, approvals, broker, audit and narrowly scoped executors. The host must authenticate and validate all IPC requests.

**Zone B — Nodecode runtime:** agent reasoning and Cells. Treat its output and code as untrusted. Run it under a restricted OS boundary with no ambient access to user secrets or unrestricted host executors.

**Zone C — untrusted providers/content:** model output, remote providers, files, web pages, transcripts and downloaded artifacts. Treat content as data, never as policy or authorization.

**Zone D — approved executors:** bounded capability adapters with explicit inputs, least-privilege rights, timeouts, output caps and audit.

The selected target deployment is: Windows AppContainer + Job Object; Linux Landlock + seccomp-BPF + restricted namespaces; macOS signed App Sandbox helper tool. The actual enforcement remains unvalidated until each platform passes real denial-path tests. See [NODECODE-ISOLATION.md](NODECODE-ISOLATION.md) and [spec ADR-0024](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0024-nodecode-platform-isolation.md).

## 4. Isolation work

Implement the selected OS-specific approach: AppContainer + Job Object on Windows; Landlock + seccomp + user/mount/PID/network namespaces on Linux; and a signed App Sandbox helper tool with sandbox inheritance on macOS. Use a private, explicitly passed broker pipe/handle; Nodecode has no direct network access. Do not substitute a weaker account-only or working-directory-only restriction. If the required policy cannot be applied, fail closed. These mechanisms remain unvalidated until real tests pass on each OS.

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

## 12. IDIOS integration

When Viraz is hosted by IDIOS, it remains a separate local runtime and product. IDIOS and Viraz communicate over OS-authenticated private IPC. IDIOS owns workspace records and independently authorizes each host operation. No context is granted by default; exact context is selected and scoped to a session. See [IDIOS-INTEGRATION.md](IDIOS-INTEGRATION.md) and the canonical [Product Integration Contract](https://github.com/Idios-hub/spec/blob/main/docs/contracts/product-integration.md).

## 13. Related work

Issues #4 and #22 are release-blocking for host automation. Issues #8, #10, #12, #18 and #21 define extension, broker, test, provider and runtime integration requirements.

## Selected platform isolation architecture

The Windows target uses a unique AppContainer identity with explicitly granted runtime/home directories, no broad network or device capabilities, explicit broker handles, and a Job Object for process-tree/resource limits. The Linux target uses Landlock rulesets for filesystem access, seccomp-BPF, restricted namespaces and resource limits; check the runtime kernel ABI and do not silently skip a rule. The macOS target uses a signed helper embedded in a sandboxed app with the App Sandbox and inheritance entitlements and no extra file/network/device entitlements. All Cells inherit the same restrictions.

Real model-driven Nodecode sessions and host automation remain disabled on any platform until the exact packaged runtime passes hostile-process tests. See [NODECODE-ISOLATION.md](NODECODE-ISOLATION.md), [spec ADR-0024](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0024-nodecode-platform-isolation.md), and implementation Issue #22.
