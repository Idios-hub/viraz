# Viraz User Experience Specification

> Visual design and GUI toolkit remain open. The architecture is one Rust application with a Nodecode-backed agent runtime, not three separate assistants.

## 1. Experience model

Voice, desktop and CLI are peer interfaces. Conversation, task state, approvals, settings, memory and permissions are shared. Interfaces do not implement their own policy or call platform executors directly.

## 2. Conversation flow

The user submits text or speech. Rust creates a task and sends a bounded turn to Nodecode. The UI distinguishes:
- User input received.
- Nodecode is processing the turn.
- A response is streaming.
- A capability proposal is being validated.
- Approval is required.
- A broker operation is executing.
- Result completed, failed, cancelled, partial or outcome-unknown.

Do not show a model statement such as "I deleted the file" as fact unless the Rust executor confirms the result.

## 3. Desktop information architecture

### Conversation
Messages, streaming output, task state, sources, voice controls and cancellation.

### Activity
Recent tasks, source interface, session/task IDs, capability, approval and redacted execution result.

### Approvals
Exact operation, target, arguments, data transfer, impact, reversibility, expiry and reason. No preselected approval.

### Memory and Knowledge
Inspect/correct/delete durable memory, source permissions, index status and export/retention controls.

### Skills and Cells
Display Viraz Skills separately from Nodecode Cells. Show version, provenance, compatibility, validation, requested capabilities and trust status. Never imply that a Cell is sandboxed by its manifest.

### Providers and Runtime
Show Nodecode version/health, model/provider status, local/remote data flows, voice providers and credential revocation.

### Settings and Privacy
Wake-word, PTT, audio devices, TTS, memory/retention, network/provider permissions, startup, updates and diagnostics.

## 4. CLI

- Help and capability listing do not execute actions.
- Interactive mode shows task IDs and state transitions.
- Script mode provides stable machine-readable output and exit codes.
- Pending approvals are explicit and cannot be bypassed by scripting.
- Secrets are not echoed into terminal output or history.
- Runtime/process diagnostics distinguish the Rust host from Nodecode.

## 5. Voice interaction

Wake monitoring, active capture, transcription, Nodecode processing, approval, execution and TTS are distinct states. PTT remains available with wake-word off. TTS is independently disableable and interruptible.

## 6. Persian, English and mixed content

Use per-region text direction. Preserve file paths, URLs, code, numbers and identifiers within Persian RTL layouts. Dates/numbers are locale-formatted while stored timestamps remain unambiguous. Names and technical terms are not translated in a way that changes meaning.

## 7. Accessibility

Core workflows are keyboard accessible. Controls have accessible names and state announcements. Color and sound are never the only indicators of microphone state, approval or task progress. CLI remains viable when GUI/audio is unavailable.

## 8. Approval UX

Display what Viraz proposes, exact target/arguments, data read/changed/uploaded/deleted, impact, reversibility, expiry and why approval is needed. Changing an argument invalidates approval. Voice recognition and Nodecode output cannot approve an operation.

## 9. Open questions

- Tray-first or main-window-first?
- Which screens are essential for the first desktop release?
- Default PTT shortcut and conflict resolution?
- Which approval methods are supported in CLI-only mode?
- Notification channels, accessibility checks and minimum display sizes?

See Issues #6, #17 and SECURITY.md.