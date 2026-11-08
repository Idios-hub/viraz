# Product Requirements

> Status: initial requirements draft for discussion.

## Product vision

Viraz is a personal assistant that can be addressed naturally by voice, used through a desktop application, and controlled through a CLI. All interfaces share one permission model, memory, skill registry, and task history.

## Confirmed user experience

- Support Persian and English; detect the language automatically and allow mixed-language conversations.
- Provide a Jarvis-like voice interaction with configurable wake phrases.
- Provide push-to-talk using both a configurable keyboard shortcut and an explicit desktop button.
- Allow continuous listening to be disabled without disabling push-to-talk.
- Provide a desktop GUI for conversation, microphone/listening state, approvals, skills, settings, and activity history.
- Provide a CLI for interactive use, scripting, diagnostics, and administration.
- Keep sensitive actions subject to permission checks and approval even when requested by voice.

## Interface responsibilities

### Voice
- Show or audibly communicate whether wake-word listening or active recording is enabled.
- Give clear feedback when recording starts/stops and when a command needs approval.
- Support cancellation and interruption.
- Never imply that a command ran merely because it was transcribed.

### Desktop
- Show microphone and listening mode state persistently.
- Offer obvious controls for enabling/disabling wake-word listening and PTT.
- Display pending approvals with the exact action, target, and consequences.
- Provide controls for memory, skills, providers, and privacy/retention settings.

### CLI
- Expose core operations without duplicating business logic.
- Support non-interactive/scripted invocations with explicit output and exit status.
- Never silently elevate permissions because a command came from a terminal.

## Functional capability areas

1. Conversation and context.
2. Voice activation, speech recognition, and speech synthesis.
3. Memory and knowledge retrieval.
4. Skills and tool execution.
5. Desktop/OS integration (files, applications, processes, settings).
6. Optional web search and network-connected tools.
7. Permissions, approvals, audit events, and cancellation.
8. Controlled learning and model evaluation.

## Reliability and accessibility

- Every asynchronous action has a visible state: queued, running, awaiting approval, succeeded, failed, or cancelled.
- Errors must be recoverable and must not silently repeat side-effecting operations.
- Keyboard navigation and CLI alternatives should exist for key GUI actions.
- Voice interaction must not be the only way to control privacy or permissions.

## Open product questions

- Which GUI workflows are essential for the first usable release?
- Should voice replies be enabled by default, configurable per conversation, or disabled until a TTS provider is selected?
- What should the default retention period be for raw audio, transcripts, tool logs, and memory?
- Which Windows actions belong in the first release, and which should remain out of scope?
- What offline behavior and degraded modes are required when model/audio providers are unavailable?
