# Viraz Voice Provider Architecture

> Status: accepted architecture direction for the MVP. TinyASR is the first planned local STT adapter. This document does not claim that the adapter or voice pipeline is implemented or validated.

## 1. Goals and boundaries

Viraz owns voice orchestration in the Rust Host. Capture, wake-word detection, STT and TTS are separate concerns with independent lifecycles and replaceable provider implementations.

The application layer must depend on Viraz-owned contracts, never on TinyASR, Whisper, a specific ONNX runtime, a vendor SDK, or provider-specific model types. Provider-specific code, FFI, model loading, device requirements and errors stay behind adapters.

Nodecode receives a validated transcript and the minimum task context required for a turn. It does not own microphone access, raw audio capture, STT/TTS provider selection, or ambient audio.

## 2. Provider-neutral layers

1. **Audio I/O:** platform microphone/speaker access, permission state, capture/playback buffers and device lifecycle.
2. **Voice orchestration:** PTT/wake state, utterance/session lifecycle, language policy, cancellation, deadlines and routing.
3. **STT provider contract:** audio input to normalized transcript events.
4. **TTS provider contract:** text and voice options to normalized audio output events.
5. **Application API:** submits transcript text as an ordinary untrusted user turn and presents assistant text/audio output.

Audio I/O, STT, TTS and wake-word are independently replaceable. Replacing an STT or TTS engine must not require changes to Nodecode RPC, task policy, memory, host broker, or the public application API.

## 3. STT contract — version 1

The conceptual Rust contract has two levels:

- A provider factory exposes provider identity, contract version, capabilities, configuration validation and session creation.
- A per-utterance session accepts bounded audio chunks and emits normalized events until completion, cancellation or failure.

Normalized events:

- `Started`: session accepted and transcription began.
- `Partial`: provisional text; never submitted as a completed user turn by default.
- `Final`: final transcript for the utterance.
- `LanguageDetected`: optional BCP 47 language tag and bounded confidence metadata.
- `Warning`: non-fatal provider condition.
- `Failed`: categorized, provider-neutral failure.

The session supports push-audio, finish, cancel and close semantics. Implementations must define backpressure and bounded buffering. If a provider only supports batch transcription, its adapter may implement the same contract with no partial events; it must not fabricate streaming behavior.

Normalized transcript metadata may include BCP 47 language tag, segment timestamps, confidence when genuinely supplied, provider ID/version and a correlation ID. Provider-specific opaque values must not leak into application contracts.

Audio format is negotiated through declared capabilities/configuration. Do not assume every provider accepts the same sample rate, channel count, encoding, chunk size or streaming mode. The adapter owns any required conversion and reports unsupported input clearly.

## 4. TTS contract — version 1

TTS is independent from STT. A TTS provider exposes identity, contract version, supported language/voice capabilities, configuration validation and synthesis.

A synthesis request contains text, requested language (BCP 47 where known), optional voice/style selection, output format constraints and a cancellation/deadline context. Normalized output is a stream of bounded audio chunks plus completion or categorized failure. Providers that only support whole-response synthesis may return one chunk; they must not pretend to stream.

Playback is owned by Audio I/O / Voice orchestration, not by the TTS provider. Viraz controls queueing, interruption, mute, device removal and cancellation. TTS failure must not repeat or re-execute the assistant's underlying operation.

Persian and English are first-class requirements, but a provider's support must be declared and measured per voice/model. Do not infer language support from a provider name.

## 5. Capabilities and configuration

Provider capabilities are descriptive and machine-checkable. At minimum, report:

- Supported language tags and whether automatic language detection is available.
- Batch and/or streaming behavior.
- Supported audio input/output formats and constraints.
- Local versus remote execution and required network access.
- Model/runtime requirements and estimated resource profile when known.
- Cancellation and interruption guarantees.
- Provider and model version, license/provenance metadata and platform availability.

Configuration selects STT and TTS independently. A provider switch changes provider configuration and adapter construction only. It must not alter the application API or persisted conversation schema. Persist stable provider identifiers and user configuration, not runtime handles or secrets.

No remote audio transmission is allowed unless the user explicitly configures and enables that provider/data flow. Raw audio is ephemeral and is not retained by default. Provider diagnostics must not log raw audio, credentials or unrestricted transcript content.

## 6. MVP decision

**Accepted MVP direction:** use TinyASR as the first local STT adapter for the initial Viraz voice path.

This is a sequencing decision, not a benchmark conclusion. Issue #2 remains responsible for comparing viable Persian/English STT candidates on target hardware. TinyASR must pass the common contract tests and its actual quality, latency, resource use, platform support, license and model provenance must be recorded. Whisper or another engine can later be added as another adapter and selected through configuration.

TTS is part of the architecture from the start but is not a prerequisite for the first STT MVP. The first useful milestone may accept speech and return text. A later TTS adapter can provide spoken Persian/English responses without changing STT or the application API.

## 7. Failure and security semantics

- Treat every transcript as untrusted user input. STT confidence is not authorization.
- Apply the same policy, exact approval and broker rules as typed input.
- Never execute a command based solely on a partial transcript.
- Cancellation, timeout, device removal, provider crash and malformed audio must terminate or fail the voice session deterministically.
- A provider retry must not create a second application turn or repeat a host side effect.
- Do not silently fall back from local to remote processing.
- Do not claim a provider is offline, private, supported or streaming unless its implementation and tests prove that property.
- Keep STT/TTS provider failures separate from Nodecode turn and host-operation outcomes.

## 8. Conformance and evaluation

Every provider adapter runs the same contract suite, including success, empty/silent input, malformed input, unsupported language/format, timeout, cancellation, provider failure, shutdown, bounded buffering and no-duplicate-turn behavior.

STT evaluation records Persian, English and code-switched WER/CER; cold and warm latency; real-time factor; CPU/RAM/GPU; model load time; offline/network behavior; noise robustness; platform/device behavior; licensing and model provenance.

TTS evaluation records language/voice coverage, intelligibility and naturalness methodology, first-audio and total latency, CPU/RAM/GPU, interruption latency, output format, offline/network behavior, licensing and provenance.

Benchmark reports must identify hardware, OS, provider/model/runtime versions, configuration, dataset provenance and test commands. Do not promote a provider to a default based only on model-file size or one successful demo.

## 9. Delivery sequence

1. Keep the current text interface functional.
2. Prove PTT capture and the no-capture-before-activation invariant.
3. Implement the provider-neutral STT contract and TinyASR adapter.
4. Run the common contract suite and measure TinyASR on declared MVP hardware.
5. Continue the independent STT benchmark in #2; add a second adapter only when selected and tested.
6. Implement optional TTS behind its independent contract.
7. Add optional wake-word only after PTT reliability.

Related: Issues #1, #2, #3, #12, #34 and #50.
