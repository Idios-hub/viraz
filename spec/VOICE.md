# Voice and Audio Specification

> Status: interaction policy agreed; provider and implementation choices remain open.

## 1. Interaction modes

### Wake-word mode — optional continuous monitoring

- The user explicitly enables or disables wake-word monitoring.
- Initial configurable phrase examples: Hey Viraz, Hello Viraz, and Viraz.
- Optional user-configured aliases may include Jarvis or Jarviz; these are aliases, not separate product identities.
- After detection, Viraz captures the following command, transcribes it, and returns to idle/wake-monitoring state.
- UI distinguishes wake-word monitoring from active command recording.
- Continuous raw audio is never streamed to a remote service by default. Prefer local wake-word detection.

### Push-to-talk — independent of wake-word mode

- PTT is activated only by an explicit configured keyboard shortcut or desktop microphone button.
- PTT remains available when continuous wake-word monitoring is disabled.
- In PTT-only mode, the microphone does not capture audio before explicit user action.
- First prototype should support clear hold-to-talk behavior; toggle-to-talk may follow interaction testing.
- Key release/stop ends capture; cancellation discards the pending utterance according to privacy policy.
- PTT must not implicitly enable wake-word monitoring.

### Text mode

GUI and CLI text input remain functional regardless of microphone permissions, wake-word settings, or audio provider availability.

## 2. Addressed natural-language commands

Examples: “Viraz, reboot the system” and “Jarviz, please restart Windows”. The configured assistant name/alias is a conversational routing cue, not a security credential. The request passes through intent validation, typed tool schemas, and the same authorization policy as typed input.

Reboot, shutdown, deletion, and other high-impact actions require explicit confirmation. A correctly transcribed command is not proof of intent or authorization.

## 3. Audio state machine

States: DISABLED, WAKE_MONITORING, PTT_IDLE, COMMAND_CAPTURE, TRANSCRIBING, UNDERSTANDING, POLICY_CHECK, AWAIT_APPROVAL, EXECUTING, CANCELLED, and ERROR.

Wake-word path: user enables monitoring -> WAKE_MONITORING -> phrase detected -> COMMAND_CAPTURE -> TRANSCRIBING -> UNDERSTANDING -> POLICY_CHECK -> approval or execution -> return to monitoring.

PTT path: PTT_IDLE -> explicit key/button action -> COMMAND_CAPTURE -> stop/release -> TRANSCRIBING -> UNDERSTANDING -> POLICY_CHECK. Without explicit activation, no microphone capture occurs.

Error, mute, device removal, provider failure, and cancellation return to a safe idle/disabled state.

## 4. Audio pipeline and ownership

Host microphone capture -> optional local wake-word detector -> command capture (wake follow-up or explicit PTT) -> STT provider -> transcript/confidence metadata -> orchestrator -> schema validation -> policy/approval -> tool or response -> optional TTS -> host audio output.

Capture, wake-word detection, STT, and TTS are independent interfaces. STT does not own microphone permissions; TTS does not perform recognition. Host application owns device selection, capture lifecycle, audio output, and OS permission handling.

## 5. Privacy and reliability requirements

- Recommended first-run default (proposed, not final): PTT-only; wake-word monitoring is opt-in. The onboarding flow and default shortcut still require discussion.
- Disabling wake-word monitoring does not disable PTT or text interaction.
- Raw audio is not persisted by default. Diagnostics/retention require explicit opt-in, scope, and deletion controls.
- No online audio transmission unless the user explicitly configures/enables the provider after disclosure.
- Show microphone, mute, wake-monitoring, active-recording, and processing states distinctly.
- Support cancellation, timeout, silence detection, interruption, noise, false wake, duplicate triggers, device removal, and STT/TTS failure.
- Never silently repeat a side-effecting operation after audio/provider failure.
- Distinguish heard/transcribed, awaiting approval, and executed.

## 6. Provider strategy and evaluation

Define replaceable contracts for audio capture, wake-word detection, STT, and TTS. Hex is a candidate STT integration only; it is not a selected dependency. Verify current Windows support, packaging, Persian/English quality, resource use, and lifecycle before adoption.

Benchmark at least two viable candidates where possible using consented Persian/English samples. Measure WER/CER, cold/warm latency, CPU/RAM/GPU/VRAM use, offline behavior, mixed-language commands, names, accents, noise, false accepts, and false rejects.

## 7. Open questions

- Which wake-word engine and phrase/alias customization model?
- Should wake-word detection be strictly offline? (Preferred default.)
- Hold-to-talk only, toggle-to-talk, or both?
- Audio device selection, echo cancellation, and noise suppression requirements?
- Voice response defaults, voice selection, interruption, and output device?
- Measurable Persian/English quality and latency thresholds?
