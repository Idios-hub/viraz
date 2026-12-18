# Viraz Product Requirements

> This document defines intended user-visible behavior. Architecture and security decisions are detailed in ARCHITECTURE.md and SECURITY.md.

## 1. Product baseline

Viraz is one cross-platform personal assistant for Windows, Linux, and macOS, with three peer interfaces: voice, desktop, and CLI. Persian and English are first-class, including mixed-language technical conversation.

The selected system direction is a Rust application host connected to the real upstream Nodecode Core as its agent runtime. Nodecode handles agent turns; Rust owns product services, data, policy, approvals, and host capabilities through per-OS adapters. The integration is not yet validated.

## 2. Core user experience

- A user can converse in Persian, English or mixed language.
- The user can reach the same conversations and task status from CLI, desktop and voice.
- The user can inspect what Viraz understood, what it plans to do and whether it actually executed the action.
- The user can cancel a task and see failed, partial or uncertain outcomes.
- The user can manage providers, memory, Skills, privacy and approval controls.
- A user can keep using text/CLI when microphone, STT, TTS, GUI or network providers are unavailable.

## 3. Interfaces

### Voice
- Configurable optional wake-word monitoring.
- PTT by configurable shortcut and desktop microphone button.
- PTT works when wake-word monitoring is disabled.
- Clear off, monitoring, recording, transcription, processing, approval, execution and speaking states.
- Independently disableable TTS and interruptible playback.
- Rust owns capture/device lifecycle. Nodecode receives a bounded transcript/context request, not ambient microphone access.
- No raw audio retention or remote transmission by default.

### Desktop
- Conversation and streaming response.
- Task/activity history and cancellation.
- Exact-scope approval screen.
- Memory and knowledge inspection.
- Skill and Cell status, provenance and compatibility.
- Provider health and data-flow disclosure.
- Microphone, wake-word, device, privacy, retention and update settings.
- Keyboard accessibility and clear Persian RTL/English LTR behavior.

### CLI
- Interactive conversation with the real Nodecode runtime.
- Task status, streaming, cancellation and pending approval visibility.
- Stable machine-readable scripting output and exit statuses.
- Diagnostics and configuration commands.
- No implicit privilege elevation for terminal-originated requests.

## 4. Capability roadmap

The first capability set is text conversation through Nodecode plus a safe, harmless, read-only demonstration tool through Rust policy and broker. Additional capabilities are gated behind security evidence.

Capability groups:
1. Text conversation and streaming.
2. System information and other low-risk read-only tools.
3. Scoped file discovery/read and approved application interactions.
4. User-controlled memory and knowledge.
5. PTT and STT, followed by optional TTS.
6. Desktop control center.
7. Reviewed Skills and minimal Nodecode Cells.
8. Web, reminders and selected integrations.
9. Optional wake-word and explicitly approved side-effecting host operations, subject to the isolation and permission gates of each target OS.

## 5. Safety and approval behavior

A recognized command is a request, not authorization. Model output, Nodecode Cells, Skills and retrieved web/file content cannot grant permission. The Rust policy service decides allow, deny or approval-required. Approval is bound to the exact operation, target, arguments, request/task/session and expiry.

Out-of-boundary and high-impact operations require explicit approval. If isolation is unavailable or degraded, host capability execution is disabled. See SECURITY.md.

## 6. First-release boundary

The first usable release must not depend on every planned feature. Initial scope should prioritize:
- Real Nodecode runtime connectivity through Rust.
- Text-first CLI.
- Shared task/event contracts.
- A deterministic policy and broker boundary.
- A small safe read-only capability set after isolation is validated.
- Redacted diagnostics and cancellation.

Wake-word, broad host automation, custom model training, complex self-evolution and nonessential integrations are not prerequisites for this slice.

## 7. Reliability and accessibility

- Async work exposes queued, running, awaiting approval, succeeded, failed, cancelled, partial and outcome-unknown states.
- Non-idempotent operations are never blindly retried.
- Errors explain what failed and whether state may have changed.
- Core workflows are keyboard accessible.
- Color and sound are never the only indicators of approval or microphone state.
- Persian/English mixed text preserves code, paths, URLs and identifiers.

## 8. Open product questions

- Which minimum set of read-only tools is useful for the first release?
- Which GUI workflows are essential?
- Which retention defaults should apply to conversations and transcripts?
- What are the quality/latency thresholds for Persian and English speech?
- Which notifications and proactive behaviors are acceptable?

See Issues #6, #9, #17 and the implementation plan.