# Viraz Voice and Audio Specification

> Voice is a Rust-hosted interface. Nodecode is the agent runtime; it does not own microphone capture or receive ambient audio by default.

## 1. Ownership

Rust owns audio device permissions, capture/output lifecycle, PTT, wake-word coordination, audio buffering, STT/TTS adapter calls and user-visible microphone state. After STT, Rust submits only the transcript and minimum task context required for a Nodecode turn.

Nodecode, Cells and Skills do not receive direct microphone authority. No provider receives audio remotely unless the user explicitly configures and enables that data flow.

## 2. Interaction modes

### Optional wake-word
- Explicit opt-in and immediate mute/disable control.
- Initial configurable examples: Hey Viraz, Hello Viraz, Viraz.
- Aliases such as Jarvis/Jarviz are routing cues, not authentication.
- Prefer local wake detection; verify false accepts/rejects and resource use.

### Push-to-talk
- Configurable keyboard shortcut and desktop button.
- Works when wake monitoring is disabled.
- In PTT-only mode, no capture before explicit activation.
- First prototype uses clear hold-to-talk behavior; toggle may follow tests.
- Stop/release ends capture; cancel discards the pending utterance under retention policy.

### Text fallback
CLI and desktop text remain usable when microphone permission or audio providers are unavailable.

## 3. Audio state machine

States: DISABLED, WAKE_MONITORING, PTT_IDLE, COMMAND_CAPTURE, TRANSCRIBING, NODECODE_PROCESSING, POLICY_CHECK, AWAIT_APPROVAL, EXECUTING, SPEAKING, CANCELLED and ERROR.

The UI must distinguish wake monitoring from active recording and Nodecode processing from actual host execution.

## 4. Pipeline

Microphone → Rust capture → optional local wake detector or explicit PTT → STT provider → transcript validation/metadata → Rust application task → Nodecode turn → Rust policy/broker if a capability is proposed → response → optional TTS → audio output.

A transcript is untrusted input. It follows the same policy as typed input. A recognized high-impact command still requires exact approval.

## 5. Privacy and reliability

- Recommended initial default: wake-word off; PTT available after permission.
- No raw audio retention by default.
- No remote audio transmission by default.
- Show mic, mute, monitoring, recording and processing states.
- Support device removal, timeout, silence, cancellation, interruption and provider failure.
- Never repeat a side effect solely because STT, Nodecode or TTS failed.
- Distinguish transcribed, proposed, approved and executed states.

## 6. Provider evaluation

Capture, wake-word, STT and TTS are independent replaceable contracts. Compare at least two viable candidates where possible. Measure Persian/English and code-switched WER/CER, cold/warm latency, CPU/RAM/GPU, offline capability, licensing, noise and device behavior.

Hex is only a candidate, not a selected dependency. All provider claims must be revalidated against current Windows, Linux, and macOS support.

## 7. Provider-neutral contracts and MVP direction

STT and TTS are separate, versioned, provider-neutral contracts owned by the Rust Host. Each provider is an adapter; application and Nodecode contracts must not expose provider-specific types. STT supports normalized partial/final events where available, explicit finish/cancel semantics and bounded buffering. Batch-only providers may omit partial events rather than fabricate streaming. TTS is independently selectable and interruptible; it is not required for the first STT MVP. Provider capabilities, language tags, formats, locality/network behavior, cancellation, versions and provenance are declared rather than inferred.

**MVP direction:** TinyASR is the first planned local STT adapter. This is not a benchmark win or a permanent dependency. Issue #2 continues comparative evaluation. Whisper or another engine can be added later behind the same contract. Assistant speech output is a later TTS milestone and must not be coupled to the selected STT engine. See [VOICE-PROVIDERS.md](VOICE-PROVIDERS.md) and Issue #50.

## 8. Open questions

- Which audio capture API and global shortcut approach?
- Which local wake detector and phrase model?
- Hold-to-talk only or optional toggle?
- Which Persian/English STT and TTS candidates?
- What are acceptable latency/quality targets?

See Issues #1, #2, #3 and #12.