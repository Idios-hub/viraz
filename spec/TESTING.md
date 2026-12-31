# Viraz Testing and Evaluation Strategy

> Testing includes the upstream runtime boundary and independent OS authority boundaries on Windows, Linux, and macOS. Mocked policy tests are necessary but are not proof of isolation.

## 1. Testing objectives

Test expected behavior and the cases where Viraz must refuse: unauthorized operations, malicious model/Cell behavior, privacy boundary violations, process failures, duplicate triggers, cancellation, partial completion and recovery.

## 2. Test layers

### Rust unit tests
- Schema parsing, validation and canonical action fingerprints.
- Policy decisions, exact approvals and expiry.
- Task-state transitions, cancellation and idempotency.
- Memory classification and retention.
- Skill manifest validation.
- Provider argument normalization.
- Localization and direction formatting.

### Nodecode contract tests
Against each supported pinned Nodecode version:
- RPC command framing and response parsing.
- Long-lived connection over multiple turns.
- Session replay/subscription behavior.
- Streaming output and event ordering.
- Start/steer/cancel/interrupt/state behavior where supported.
- Malformed, truncated, oversized and out-of-order frames.
- stdout protocol separation from stderr diagnostics.
- Version mismatch and unsupported capability behavior.

### Component/integration tests
- Rust supervisor with a real Nodecode process.
- Process readiness, graceful shutdown, crash, restart and backpressure.
- Nodecode turn proposals mapped to Viraz task IDs.
- Policy/broker path with typed capabilities.
- Data persistence and migrations.
- Voice capture/STT/TTS lifecycle.
- Approval expiration, exact-argument binding and audit creation.

### End-to-end tests
- CLI text request through real Nodecode and streamed response.
- Harmless read-only tool proposal through Rust validation, policy and broker.
- Denied proposal produces no side effect.
- User denial produces no side effect.
- Exact approved operation runs once.
- RPC disconnect during a turn is reported truthfully.
- Cancellation during capture, transcription, planning and execution.
- Memory inspect/correct/export/delete.
- Skill/Cell update, disable, revoke and rollback.

## 3. OS isolation tests — release blocker for automation

Run against the actual OS boundary on each supported target OS:
- Nodecode cannot directly read prohibited user directories or credentials.
- Nodecode cannot launch prohibited executables or unrestricted child processes.
- Nodecode cannot access unapproved network destinations.
- Cell code inherits only the restricted Nodecode boundary.
- Nodecode can reach only the intended authenticated broker endpoint.
- Broker rejects malformed, unauthenticated, replayed and oversized requests.
- Isolation unavailable or unhealthy results in denial.
- A broker or supervisor crash does not trigger an unrestricted fallback.
- A compromised Nodecode/Cell cannot modify Rust policy or audit state.

A successful unit test or prompt instruction is not proof of OS-specific isolation.

## 4. Voice evaluation

Maintain a consented, versioned Persian/English dataset covering code-switching, accents, names, technical terms, file paths, noise, echo, silence, wake phrases and command phrases.

Metrics:
- STT WER/CER by language and environment.
- Wake false-accept/false-reject.
- PTT capture correctness: no capture before explicit activation.
- End-to-end latency and cancellation/mute response.
- Duplicate wake and duplicate side-effect rates.

Raw evaluation audio requires explicit consent and controlled retention. Production raw audio is not retained by default.

## 5. Voice provider contract tests

Run the same conformance suite against every STT and TTS adapter. Cover provider identity/version and capability declarations; valid and empty input; malformed or unsupported formats; unsupported language; batch versus streaming behavior; partial/final event ordering; bounded buffering/backpressure; finish, cancellation and timeout; device removal where applicable; provider crash; shutdown and cleanup; and no duplicate application turn after retry or reconnect. A batch-only provider must pass without emitting synthetic partial events.

For STT, measure Persian, English and code-switched WER/CER, cold/warm latency, real-time factor, model load time, CPU/RAM/GPU, noise behavior and offline/network behavior. For TTS, record supported language/voice combinations, intelligibility/naturalness methodology, first-audio and total latency, interruption latency, resource use and offline/network behavior. Record hardware, OS, provider/model/runtime versions, configuration, dataset provenance, license and test commands. TinyASR is the first MVP adapter, but it does not bypass comparative evaluation in Issue #2.

## 6. Model and agent evaluation

Use held-out test sets. Measure:
- Persian/English task completion and factuality.
- Structured capability proposal validity.
- Correct capability selection and argument extraction.
- Clarification behavior for ambiguity.
- Tool hallucination and repeated proposal behavior.
- Prompt injection behavior with untrusted content.
- Latency, context behavior, RAM/VRAM and concurrency.
- Nodecode runtime overhead independently from model memory.

Record Nodecode version, model/runtime, quantization, settings, hardware, dataset and test commands.

## 7. Resource and reliability tests

Measure cold/warm startup, idle memory, peak memory, CPU/GPU, stream backpressure, provider timeout, cancellation, long session behavior, crash recovery and multiple logical sessions. Do not equate logical agent count with process count.

## 8. Observability tests

Logs must:
- Include request/task/session/correlation identifiers.
- Redact credentials and sensitive arguments.
- Avoid raw audio and full document contents by default.
- Distinguish denied, failed, cancelled, timed out, partial and outcome-unknown.
- Diagnose failures without granting broad access to user data.

## 9. Release gates

A capability is not ready until:
- Functional and schema tests pass.
- Denial-path and abuse tests pass.
- Cancellation, timeout and partial-failure semantics are verified.
- Data-flow and privacy behavior are documented.
- Resource use fits a stated measured budget.
- User-visible status and recovery guidance exist.
- Provider/dependency licensing and provenance are reviewed.

Any failure in a security gate blocks the affected capability even if the happy path works.

## 10. Reproducibility

Every report records OS build, hardware, runtime and dependency versions, Nodecode revision, model/provider version, configuration, dataset provenance, test command, seeds where relevant, raw metrics and known limitations.

## 11. Open questions

- Which test framework and CI matrix?
- Which supported versions for each target OS are supported?
- Which tests require a physical host or VM?
- What are the numeric latency/resource/speech acceptance thresholds?
- How will consented speech samples be stored?

See Issues #4, #5, #12, #21 and #22.