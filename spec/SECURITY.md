# Security, Permissions, and Sandbox

> Status: baseline policy. The Windows threat model and isolation implementation must be validated before host automation is enabled.

## 1. Trust boundaries

Treat model output, voice transcripts, retrieved memory, files, web pages, external tool results, and generated skills as untrusted input. A model or skill cannot grant itself permissions, approve its own actions, or change security policy.

## 2. Autonomy boundary

- Inside sandbox: broader autonomy is allowed only within explicitly granted capabilities, scoped paths/destinations, and resource limits.
- Outside sandbox: every operation requires explicit user approval before execution.
- Unknown or degraded isolation: fail closed; never silently fall back to unrestricted host execution.
- Approval is bound to the exact operation, target, arguments, and relevant time/session.
- The agent, model, skill, and generated code cannot expand grants or weaken enforcement.

## 3. Permission dimensions

Grant capabilities independently and use least privilege:

- Filesystem: read/write/delete, allowed roots, file types, symlinks/reparse points, overwrite and bulk operations.
- Process: executable allowlist, arguments, child processes, environment, termination, and resource limits.
- Network: inbound/outbound access, domains/IPs, protocols, ports, and data transfer.
- OS control: settings, services, startup/persistence, logoff, reboot, and shutdown.
- Credentials: secret/token access is denied by default and separately gated.
- Devices: microphone, speakers, camera, and removable devices.
- Resources: CPU, RAM, GPU, disk, timeouts, concurrency, and output size.

## 4. Approval requirements

Require explicit confirmation for every operation outside the sandbox; reboot/shutdown/logoff; permanent deletion, bulk modification, or overwrite; software installation and security/service/startup changes; credential access, external uploads, and consequential network actions; and enabling/updating skills with host-resource access.

The approval UI must show exact action, target, arguments, impact, and reversibility. Spoken confirmation is acceptable only when clearly tied to the currently displayed approval and the active session is unambiguous. Voice recognition alone never approves an action.

## 5. Voice-specific security

- Wake phrases and assistant aliases are not authentication factors.
- A transcript is untrusted input and passes through the same policy as typed text.
- PTT-only mode captures no microphone audio before explicit key/button activation.
- Wake-word monitoring is opt-in and clearly indicated.
- No raw audio retention or remote audio transmission by default.
- Mute, cancellation, and session timeout must be honored by all providers.

## 6. Skills and controlled evolution

- New/generated skills start disabled and untrusted.
- Validate manifests and schemas; run static checks and sandbox tests before review/enablement.
- Skills cannot edit policy, grant permissions, disable audit, or escape their boundary.
- Keep memory updates, skill evolution, dataset curation, and model training separate.
- Training data requires provenance, consent where applicable, redaction, curation, and evaluation.
- Candidate models pass quality, safety, and regression gates before promotion; preserve rollback.

## 7. Audit, privacy, and recovery

Record security-relevant events: request ID, interface, action, bounded arguments, policy result, approval/denial, executor identity, result, and error. Redact secrets and avoid raw audio in logs. Retention and deletion must be user-configurable and documented.

Side-effecting operations should be idempotent where possible, cancellable before commit where possible, and protected against duplicate wake triggers and retries. Report whether an operation completed, failed, or may have partially changed state.

## 8. Threat model to validate

Create abuse cases and tests for prompt injection, malicious skills, compromised model/provider, hostile documents/web pages, path traversal, symlink/reparse-point attacks, process abuse, credential leakage, network exfiltration, sandbox escape, replay/false wake, unauthorized audio capture, approval spoofing, and resource exhaustion. Validate mitigations on the target Windows 10 host.


## 9. Related specifications

- COMPONENTS.md describes the policy and tool-gateway contracts.
- SKILLS.md defines the skill trust lifecycle and permission manifest.
- INTEGRATIONS.md defines external data flows and provider/credential boundaries.
- MEMORY.md and DATA.md define retention, export, deletion, and recovery semantics.
- TESTING.md defines the required security and denial-path regression tests.
