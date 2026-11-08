# Voice and Audio Specification

> Status: confirmed interaction decisions plus open implementation questions.

## Interaction modes

### 1. Wake-word mode (optional continuous listening)

- User can enable or disable continuous wake-word detection.
- Candidate phrases include `Hey Viraz`, `Hello Viraz`, and `Viraz`; phrase list must be configurable and evaluated for Persian/English pronunciation and false activations.
- While enabled, the wake-word subsystem may process a minimal audio stream locally to detect the wake phrase. It must not send continuous raw audio to a remote service.
- After detection, the system enters an active command-capture state, obtains the command, and returns to the idle state.
- A visible, persistent indicator must distinguish wake-word monitoring from active command recording.

### 2. Push-to-talk (always independently configurable)

- PTT is activated only by an explicit configured keyboard shortcut or desktop microphone button.
- When activated, audio capture starts; releasing the key or pressing stop ends capture according to the selected interaction setting.
- PTT remains available when continuous listening/wake-word mode is disabled.
- In PTT-only mode, no microphone capture occurs before the explicit user action. Device initialization or OS permission prompts must not be confused with active recording.
- Provide cancel, mute, and clear recording-state feedback.

### 3. Direct text

Text input through GUI and CLI remains available regardless of microphone permissions or audio provider health.

## Addressed commands

Natural forms such as “Viraz, reboot the system” should be supported after reliable speech recognition. Addressing the assistant by name is a routing cue, not a security credential. Reboot, shutdown, deletion, and other high-impact actions require the configured confirmation policy.

## Audio lifecycle

```text
Microphone capture (host)
       |
Wake-word detector (only in wake-word mode)
       |
Command capture (wake-word follow-up or PTT)
       |
STT provider -> transcript + confidence/metadata
       |
Orchestrator -> policy -> tool/response
       |
TTS provider (optional) -> audio output
```

Keep capture, wake-word detection, STT, and TTS as separate replaceable interfaces. STT is not microphone capture; TTS is not STT. The host application owns device permissions, capture lifecycle, and audio output.

## Privacy and safety requirements

- Default behavior for the first prototype should be PTT-only until wake-word behavior and indicators have been reviewed.
- Wake-word listening must be an explicit opt-in and easy to disable.
- Disabling wake-word listening must not disable PTT or text interaction.
- Do not persist raw audio by default. Any diagnostic recording or retention requires explicit opt-in, clear scope, and deletion controls.
- Do not transmit audio to a remote provider unless the user has explicitly enabled that provider and understands the data flow.
- Provide a hardware/software microphone mute path and reflect its state in the UI.
- Prevent accidental repeated execution when a wake phrase is detected multiple times.
- Support timeout, silence detection, noise, false wake, interruption, cancellation, device removal, and STT failure.
- Clearly separate “heard/transcribed”, “awaiting approval”, and “executed”.

## Provider strategy

Define provider-neutral contracts for:
- Audio input/capture.
- Wake-word detection.
- Speech-to-text (STT).
- Text-to-speech (TTS).

Hex has been considered as a possible STT integration, but it is not selected as a dependency. Verify current Windows support, packaging, Persian/English quality, resource use, and lifecycle before adoption. Benchmark candidate providers on representative recordings and the target machine.

## Open questions

- Exact wake phrase set and whether custom phrases are user-trainable.
- Whether PTT is hold-to-talk, toggle-to-talk, or supports both.
- Whether wake-word detection must run entirely offline (recommended for privacy).
- Whether voice responses are enabled by default and how voice/persona settings work.
- Audio device selection, echo cancellation, noise suppression, and multi-device behavior.
- Required Persian/English STT accuracy and latency thresholds.
