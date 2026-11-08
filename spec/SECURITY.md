# Security, Permissions, and Sandbox

> Status: baseline security principles. Exact implementation and threat model remain open.

## Trust boundaries

Treat model output, transcripts, retrieved documents, web pages, generated skills, and tool arguments as untrusted input. No model or skill may grant itself permissions.

## Autonomy boundary

- **Inside sandbox:** Viraz may have broader autonomy within explicitly granted capabilities and resource limits.
- **Outside sandbox:** every operation requires explicit user approval before execution.
- A sandbox escape, unavailable isolation mechanism, or ambiguous boundary must fail closed.
- User approval is scoped to the displayed action and arguments; it is not a blanket grant for future unrelated operations.

## Permission dimensions

Grant capabilities independently, not as one all-powerful switch:
- Filesystem: read/write paths, path allowlists, destructive operations.
- Process: executable allowlist, arguments, child process behavior, termination.
- Network: destination/domain, protocol, inbound/outbound, data transfer.
- OS control: settings, shutdown/reboot, services, startup tasks.
- Credentials: access to secrets and tokens (deny by default).
- Devices: microphone, speakers, camera, and removable devices.
- Resources: CPU, memory, GPU, disk, execution time, and concurrency.

## Approval policy

Require explicit confirmation for at least:
- Any action outside the sandbox.
- Reboot, shutdown, logoff, or power-state changes.
- Permanent deletion, bulk modification, or overwrite of user data.
- Installing software, changing security settings, or modifying startup/persistence.
- Credential access, external data upload, and consequential network actions.
- Creating or enabling a skill that can access host resources.

The approval prompt must state what will happen, the target, relevant arguments, and whether the action is reversible. Spoken confirmation may be accepted only when the active session and intent are unambiguous; GUI/CLI confirmation must remain available.

## Skill and self-evolution safety

- Generated skills start disabled/untrusted.
- Require manifest validation, static checks, sandboxed tests, declared permissions, and explicit enablement.
- Skills cannot edit policy, grant permissions, or disable audit logging.
- Memory updates, skill evolution, dataset curation, and model training are separate workflows.
- Candidate model versions must pass evaluation and regression tests before promotion; retain rollback capability.
- Never train directly on raw conversation logs without consent, redaction, curation, and evaluation.

## Audit and recovery

Record security-relevant events: request, transcript reference (not raw audio by default), policy decision, approval/denial, executor identity, bounded arguments, result, and failure. Redact secrets. Provide retention and deletion controls.

Side-effecting operations must be idempotent where possible, cancellable before commit where possible, and protected against duplicate wake-word triggers or retries.

## Threat model to complete

Create explicit abuse cases for prompt injection, malicious skills, compromised model/provider, hostile documents/web pages, path traversal, symlink/reparse-point attacks, process injection, credential leakage, network exfiltration, sandbox escape, and denial of service. Windows-specific mitigations must be validated on the target OS.
