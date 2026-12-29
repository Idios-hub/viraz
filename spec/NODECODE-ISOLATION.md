# Nodecode Platform Isolation Targets

**Status:** Selected architecture; implementation and denial-path validation are release blockers  
**Owner:** Viraz  
**Runtime pin:** Nodecode v0.1.23, commit 4512b74b29585f9d1260edfc60c444ddaa99037e

This document implements the security architecture selected in [spec ADR-0024](https://github.com/Idios-hub/spec/blob/main/docs/decisions/ADR-0024-nodecode-platform-isolation.md).

## Selected OS mechanisms

| Platform | Selected isolation | Required controls | Fail-closed condition |
|---|---|---|---|
| Windows | Unique AppContainer identity + Job Object | No broad capabilities; explicit read-only runtime and private-home ACLs; explicit inherited broker handles; process/memory/time/child limits; no network capability | AppContainer token/ACL/Job checks fail or policy cannot be installed |
| Linux | Landlock + seccomp-BPF + user/mount/PID/network namespaces | Read-only Nodecode distribution; private writable home/scratch; no-new-privileges; deny privilege/mount/ptrace/network escape syscalls; cgroup v2 where available and mandatory rlimits | Required Landlock ABI/rules, seccomp, or namespace boundary unavailable |
| macOS | Signed embedded helper in App Sandbox | App Sandbox on host; helper uses sandbox + inherit entitlements only; no file/network/device entitlements; hardened runtime; explicit inherited broker pipes | Helper signature/entitlements/sandbox state cannot be verified |

The OS vendor mechanisms are not assumed equivalent and are validated separately. See the platform references in ADR-0024.

## Common runtime policy

- Nodecode receives only its pinned runtime files, private home and temporary scratch. It never receives IDIOS/Shelf workspace paths, user home, credentials, SSH material or browser profiles.
- Nodecode and all Cells have no direct network egress. Remote provider requests must be mediated by the Viraz Rust host/provider proxy, which enforces provider allowlists, TLS, per-request data disclosure, rate/size bounds and audit.
- The broker uses typed capability IDs and validated schemas. No arbitrary shell, SQL, file path or command-string execution.
- IPC is private to the current process pair and profile. The launcher passes only explicit handles. No inherited ambient handles or credentials.
- Resource limits cover memory, CPU/time, process count, file descriptors, output bytes and temporary disk.
- Broker/policy loss, stale approvals, scope expiry, malformed IPC and isolation setup failures deny new actions and stop active work safely.
- Revocation closes the broker channel and terminates the complete Nodecode process tree.

Official kernel documentation: [Landlock](https://www.kernel.org/doc/html/latest/userspace-api/landlock.html) and [Seccomp BPF](https://www.kernel.org/doc/html/latest/userspace-api/seccomp_filter.html). Seccomp is expressly not a sandbox alone; use it together with Landlock and namespaces.

Official Windows documentation: [AppContainer isolation](https://learn.microsoft.com/en-us/windows/win32/secauthz/appcontainer-isolation) and [Job Objects](https://learn.microsoft.com/en-us/windows/win32/procthread/job-objects). Official macOS documentation: [App Sandbox](https://developer.apple.com/documentation/security/app-sandbox) and [embedding a helper tool in a sandboxed app](https://developer.apple.com/documentation/xcode/embedding-a-helper-tool-in-a-sandboxed-app).

## Implementation order

1. Build the Windows AppContainer + Job Object launcher and verify its actual token, ACL, inherited handles and child containment.
2. Build Linux Landlock/seccomp/namespace launcher and detect feature ABI at runtime; unsupported hosts show automation unavailable.
3. Build the signed macOS sandboxed helper and verify both host and helper entitlements plus Activity Monitor sandbox state.
4. Implement a shared hostile-process fixture that attempts filesystem, process, network, credential, IPC and resource-limit escapes.
5. Wire the provider proxy and broker over the selected restricted IPC path.
6. Keep model-driven host automation disabled until each OS independently passes all denial-path tests.

## Release gate

A successful Rust build or a mocked policy unit test is not evidence of OS isolation. Each supported OS requires reproducible real-machine tests and recorded OS/kernel/build, policy configuration, denied operations and test outputs. A failed OS gate disables host automation on that OS without disabling ordinary text-only assistant use.
