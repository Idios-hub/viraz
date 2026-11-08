# Product Requirements

> Status: product baseline for discussion. Requirement identifiers are defined in REQUIREMENTS.md.

## Vision

Viraz is a personal assistant that can be addressed naturally by voice, used through a desktop application, and controlled through a CLI. All interfaces share the same application services, permission policy, memory, skills, and task history.

## Confirmed experience

- Persian and English are first-class languages; detect language automatically and handle mixed-language utterances.
- Jarvis-like voice interaction with optional configurable wake phrases: Hey Viraz, Hello Viraz, Viraz. User-configured aliases may include Jarvis or Jarviz.
- Push-to-talk through a configurable keyboard shortcut and desktop microphone button.
- Disabling continuous wake-word listening does not disable PTT or text input.
- Desktop GUI exposes conversation, microphone/listening state, approvals, activity, skills, providers, and privacy settings.
- CLI supports interactive use, scripts, diagnostics, and administration.
- Sensitive actions use the same policy regardless of whether requested by voice, GUI, or CLI.

## Interface requirements

### Voice assistant
- Show a persistent distinction between wake-word monitoring and active command recording.
- Provide clear start/stop, mute, cancel, timeout, and approval feedback.
- Treat assistant name/alias as a routing cue, never as authentication.
- Never imply execution merely because speech was recognized.

### Desktop application
- Display microphone, wake-word, PTT, and active-recording states.
- Provide explicit independent controls for wake-word listening and PTT.
- Show pending approvals with exact action, target, arguments, and consequences.
- Provide accessible controls for memory, skills, providers, permissions, and privacy/retention settings.
- Tray/background mode must be visible and user-controlled.

### CLI
- Expose core operations without duplicating business logic.
- Support scripted use with stable output and exit status.
- Never silently elevate permissions because an invocation originated in a terminal.

## Functional capability areas

1. Conversation, context, and language handling.
2. Audio capture, wake-word activation, STT, and optional TTS.
3. User-controlled memory and knowledge retrieval.
4. Versioned skills and tool execution.
5. Windows integration: files, apps, processes, settings, and system actions.
6. Optional web search and network-connected tools.
7. Permission checks, approvals, audit events, and cancellation.
8. Controlled data curation, model evaluation, and rollback.

## MVP principles

- Begin with text interaction and PTT before enabling continuous wake-word monitoring by default.
- Prioritize safe, read-only capabilities before side-effecting OS actions.
- Require explicit confirmation for reboot/shutdown and destructive or security-sensitive operations.
- Keep useful degraded modes when model, network, STT, or TTS providers are unavailable.
- Do not make cloud services mandatory for core local interactions.

## Reliability and accessibility

- Every asynchronous operation has a visible state: queued, running, awaiting approval, succeeded, failed, or cancelled.
- Side-effecting operations must not be silently retried.
- Key GUI workflows have keyboard-accessible alternatives; CLI remains available when audio is unavailable.
- Privacy and permission controls are never voice-only.
- Errors explain what failed, whether anything changed, and the safe next action.

## Open product questions

- Which GUI workflows are essential for the first usable release?
- Which Windows actions are included in MVP, and which are excluded?
- What are default retention periods for audio, transcripts, tool logs, and durable memory?
- What offline/degraded behavior is required for each provider failure?
- What accessibility, localization, and notification requirements apply?


## Related specifications

- VISION.md describes the long-term product identity and success criteria.
- UX.md details the voice, desktop, CLI, Persian/English, and accessibility experience.
- INTEGRATIONS.md defines network and provider boundaries for web, weather, reminders, and developer tools.
- MEMORY.md and DATA.md define what is stored and how the user controls it.
- SECURITY.md defines what the assistant is allowed to do and when approval is mandatory.
