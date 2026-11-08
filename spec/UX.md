# Viraz User Experience Specification

> Status: interaction principles and information architecture proposal. Visual design, GUI toolkit, and exact shortcuts remain open.

## 1. Experience model

Viraz has three peer interfaces:
- Voice assistant for natural, low-friction interaction.
- Desktop application as the visual control center.
- CLI for keyboard-first, scripted, and administrative workflows.

The interfaces must feel like the same assistant. Conversation history, task status, approvals, settings, memory, and permissions must not diverge by interface.

## 2. Voice interaction

### Wake-word
When enabled, show a distinct "monitoring for wake phrase" state. Do not confuse this with active command recording. Provide an immediate disable/mute control. Display the configured phrase/alias and the microphone device.

### Push-to-talk
PTT must remain available when wake-word monitoring is off. The user should be able to configure a shortcut and activate a microphone button in the desktop app. While pressed, show recording state clearly; after release, show transcription/processing state. Provide cancel/discard.

### Speech response
TTS is independently disableable. When speaking, show a speaking state and allow interruption. A text answer must remain available even when TTS fails or is disabled.

### Feedback states
The user must be able to distinguish:
- Microphone unavailable or permission denied.
- Microphone muted.
- Wake-word monitoring active.
- PTT waiting.
- Recording active.
- Transcription in progress.
- Understanding/planning.
- Waiting for approval.
- Tool executing.
- Speaking.
- Completed, failed, cancelled, or partially completed.

## 3. Desktop information architecture

The first information architecture should include the following areas:

### Home / Conversation
- Current and recent conversations.
- Text input and voice controls.
- Streaming response and source/citation display where applicable.
- Current task badge/state with cancellation.
- Clear distinction between answer and proposed action.

### Activity
- Recent tasks and actions.
- Request source, start/end time, result state, and relevant approval.
- Filter by tool/category/status.
- Redacted details; never display secrets.

### Approvals
- Pending operations with exact target and arguments.
- Plain-language consequences and reversibility.
- Approve, deny, or inspect details.
- Expiry and reason approval is required.
- No pre-selected approval by default.

### Memory and Knowledge
- Inspect stored facts and provenance.
- Correct, pin, disable, or delete entries.
- Search indexed documents and review source access.
- Export and retention controls.

### Skills
- List installed, draft, disabled, enabled, and revoked skills.
- Inspect source, permissions, dependencies, validation results, and version.
- Enable only after review; disable and roll back.

### Providers and Integrations
- Configure local/remote models, STT/TTS, wake-word, web search, weather, and other services.
- Show whether a provider is local or remote.
- Disclose which data a provider receives.
- Test connectivity and inspect health.
- Revoke credentials and disable network access.

### Settings and Privacy
- Wake-word mode on/off and phrase list.
- PTT enablement and shortcut.
- Microphone and output device.
- Spoken response on/off.
- Network/provider permissions.
- Memory/transcript/audit retention.
- Startup/tray behavior, notifications, updates, and diagnostics.

## 4. CLI experience

The CLI should be discoverable and safe:
- Help and capability listing must not execute actions.
- Interactive mode should show task IDs, state transitions, and pending approvals.
- Script mode should have stable machine-readable output and exit codes.
- Destructive commands should not be triggered by ambiguous abbreviations.
- A script must not be able to approve an out-of-sandbox action unless the user has explicitly configured a narrow, auditable automation grant.
- Secrets must not be echoed into terminal output or shell history.

## 5. Persian, English, and mixed content

- Support Persian right-to-left and English left-to-right layouts.
- Direction should be selected per text region, not forced globally.
- Mixed code, paths, URLs, numbers, and Latin product names should remain legible inside Persian text.
- Do not reverse file paths or command strings in the UI.
- Use locale-aware date, number, and calendar formatting; the stored timestamp remains timezone-aware and unambiguous.
- Language can be detected per user turn. The user may set a preferred response language.
- Names, technical identifiers, and code are not translated or normalized in a way that changes meaning.

## 6. Accessibility and keyboard use

- Essential desktop tasks must be keyboard accessible.
- Controls need accessible names and state announcements.
- Color must not be the only way to communicate microphone, approval, or task state.
- Focus order and modal dialogs must be predictable.
- Provide high-contrast and scalable text behavior where supported.
- CLI should remain a viable path when GUI or audio is unavailable.

## 7. Approval experience

Approval is not a generic "Are you sure?" prompt. It should display:
- What Viraz intends to do.
- Exact targets and arguments.
- What information will be read, changed, uploaded, or deleted.
- Whether the action is reversible.
- Why approval is required.
- How long the approval remains valid.

Changing the operation after approval invalidates the approval. High-impact actions must require an explicit, deliberate interaction. Voice recognition alone is insufficient.

## 8. Notifications and proactive behavior

Reminders and background task notifications should be user-configured. Each scheduled task should expose its schedule, time zone, recurrence, action scope, expiration, and notification channel. Notifications must not hide the fact that an action requires approval. A notification click should open a reviewable pending item, not automatically execute it.

## 9. Open UX questions

- Is the desktop app a single main window, tray-first, or both?
- Which screens must be included in the first usable release?
- What is the default PTT shortcut and how are shortcut conflicts resolved?
- Should the wake phrase be visible in tray state or only in the main window?
- Which notification channels are acceptable?
- Which accessibility checks and minimum supported display sizes are required?
- What UI confirmation methods are available when only CLI is running?
