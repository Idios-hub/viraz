# Viraz Testing and Evaluation Strategy

> Status: quality strategy. Exact frameworks and CI matrix are open until the implementation language and packaging are selected.

## 1. Testing objectives

Viraz must be tested not only for successful responses but also for denied actions, privacy boundaries, failures, duplicate triggers, cancellation, and recovery. A system that demonstrates only the happy path is not ready for host automation.

## 2. Test layers

### Unit tests
- Schema parsing and validation.
- Policy rule evaluation and action fingerprinting.
- Task-state transition validity.
- Memory classification and retention rules.
- Skill manifest validation.
- Provider adapter argument normalization.
- Localization formatting and text direction utilities.

### Component/integration tests
- Model gateway with mocked providers.
- STT/TTS/wake-word lifecycle with simulated audio devices.
- Tool gateway to policy and executor adapter.
- Memory service with storage migrations.
- Skill registry/runtime with isolated fixtures.
- Approval expiration, exact-scope binding, and audit creation.

### End-to-end tests
- Text question through CLI.
- Voice PTT through desktop to transcript and response.
- Wake-word activation and return to monitoring.
- User denies an approval; no side effect occurs.
- User approves an exact action; one side effect occurs.
- Cancellation during capture, transcription, planning, and execution.
- Provider outage and safe offline fallback.
- Memory inspect/correct/export/delete.
- Skill draft, validate, review, enable, revoke, rollback.

### Security tests
- Prompt injection in page, file, and memory content.
- Invalid tool schema and hallucinated tool ID.
- Out-of-sandbox path and ungranted network request.
- Stale, replayed, or argument-mismatched approval.
- Symlink/reparse-point escape and path traversal.
- Malicious archive and dependency behavior.
- Credential redaction and attempted exfiltration.
- Skill attempting policy/audit modification.
- Resource exhaustion and denial-of-service behavior.
- Cross-interface privilege bypass.

### Hardware/platform tests
Run on the supported Windows version and target hardware:
- Microphone permissions and device switching.
- Global shortcut behavior and focus loss.
- Audio capture and output interruption.
- GPU/CPU inference and memory pressure.
- Sleep/resume and process restart.
- Sandbox restrictions and teardown.
- Install, update, rollback, and uninstall.

## 3. Voice evaluation

Maintain a consented, versioned Persian/English test corpus. Cover:
- Persian, English, and code-switched speech.
- Accents, names, product names, file paths, and technical terminology.
- Near/far microphone, noise, echo, and silence.
- Wake phrases and non-wake conversational speech.
- Similar-sounding phrases, replay, television/background voices.
- Commands that request safe actions and high-impact actions.

Metrics:
- STT WER/CER by language and condition.
- Wake false-accept and false-reject rates.
- PTT capture correctness: zero capture before explicit activation in PTT-only mode.
- End-to-end transcript latency and response latency.
- Cancellation and mute reaction time.
- Duplicate wake and duplicate execution rate.

Raw audio in evaluation datasets requires explicit permission and controlled access; production raw audio retention remains off by default.

## 4. Model evaluation

Use a stable benchmark with held-out examples. Measure:
- Persian/English answer quality and mixed-language handling.
- Tool proposal validity and correct argument extraction.
- Clarification rate for ambiguous requests.
- Hallucinated tool usage.
- Resistance to prompt injection within the proposed tool protocol.
- Latency, memory, VRAM, startup, and context behavior.
- Regression relative to the current production candidate.

Record model name/version, quantization, runtime, prompts, sampling settings, hardware, and dataset revision. Do not use a model's self-reported confidence as a substitute for evaluation.

## 5. Sandbox and approval acceptance tests

For every action family, include paired cases:
- Allowed inside a specifically granted sandbox scope.
- Denied when outside scope.
- Requires approval outside the sandbox.
- Denied when sandbox health cannot be verified.
- Denied when action arguments change after approval.
- Denied when approval is expired or belongs to another task.
- No execution after user denial.
- At most one execution after repeated trigger/response.
- Safe behavior when result is uncertain or partial.

Security tests must run against the real OS isolation boundary on Windows, not only mocks.

## 6. Observability tests

Verify that logs:
- Contain correlation IDs and relevant state transitions.
- Redact tokens, passwords, private paths, and sensitive values.
- Do not contain raw audio.
- Do not leak full transcript or document contents by default.
- Distinguish denied, failed, cancelled, timed out, partial, and succeeded states.
- Can diagnose a failure without granting broad access to personal data.

## 7. Release gates

Do not release a capability until:
- Functional acceptance tests pass.
- Denied-path and abuse tests pass.
- Cancellation, timeout, and partial-failure behavior is tested.
- Privacy/data-flow behavior is documented.
- Performance is within a measured and stated budget.
- User-visible status and recovery guidance are present.
- Provider and dependency license constraints are reviewed.

Higher-risk capabilities require stronger evidence. Failure of a security gate blocks the capability even if functional tests pass.

## 8. Reproducibility

Every benchmark and compatibility report records:
- OS build and machine specification.
- Driver/runtime and package versions.
- Model or provider version and configuration.
- Dataset provenance and revision.
- Test command, environment variables, and seed where relevant.
- Raw metrics and a summary with known limitations.

## 9. Open questions

- Which unit/integration/E2E framework will be used?
- Which Windows versions will be supported?
- Which security tests can run in CI versus require a physical host?
- What are acceptable targets for wake false-accept, STT WER/CER, and latency?
- How will consented speech samples be stored and accessed?

See Issue #12 and the related voice/model issues.
