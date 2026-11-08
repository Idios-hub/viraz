# Requirements and Traceability

> This is a discussion baseline. Requirement IDs are stable references for issues, tests, and future implementation.

| ID | Requirement | Specification | Tracking issue |
|---|---|---|---|
| VRZ-PROD-001 | Persian and English language support | PRODUCT, DECISIONS | #5 |
| VRZ-UI-001 | Voice, desktop GUI, and CLI are peer interfaces over shared services | PRODUCT, ARCHITECTURE | #6, #10 |
| VRZ-VOICE-001 | Optional configurable wake-word activation | VOICE | #1 |
| VRZ-VOICE-002 | PTT via configurable global shortcut and desktop button | VOICE | #1, #6 |
| VRZ-VOICE-003 | PTT remains available when continuous listening is disabled | VOICE, SECURITY | #1 |
| VRZ-VOICE-004 | No microphone capture before explicit PTT activation in PTT-only mode | VOICE, SECURITY | #1 |
| VRZ-VOICE-005 | STT is provider-neutral and evaluated in Persian/English | VOICE | #2 |
| VRZ-VOICE-006 | TTS is provider-neutral and independently disableable | VOICE | #3 |
| VRZ-SEC-001 | Broader autonomy is allowed only inside a constrained sandbox | SECURITY | #4 |
| VRZ-SEC-002 | Every out-of-sandbox action requires exact-scope approval | SECURITY | #4 |
| VRZ-SEC-003 | High-impact OS/data actions require explicit confirmation | SECURITY, PRODUCT | #4, #9 |
| VRZ-SEC-004 | Agent/skills cannot weaken policy, sandbox, or audit controls | SECURITY, ARCHITECTURE | #4, #8 |
| VRZ-MEM-001 | Memory, transcripts, and audit logs have distinct privacy lifecycles | SECURITY | #7 |
| VRZ-SKILL-001 | Skills have manifests, permission declarations, trust lifecycle, and rollback | ARCHITECTURE, SECURITY | #8 |
| VRZ-MODEL-001 | Local models are benchmarked on target hardware; custom small model has bounded task | ARCHITECTURE | #5 |
| VRZ-OS-001 | MVP Windows capabilities have risk tiers and release boundaries | PRODUCT, SECURITY | #9 |
| VRZ-CORE-001 | Shared application API and orchestration contracts are documented | ARCHITECTURE | #10 |
| VRZ-DATA-001 | Storage/index choices are evidence-based and portable | ARCHITECTURE | #11 |
| VRZ-TEST-001 | Security, voice, and tool behavior have repeatable acceptance tests | SECURITY, VOICE | #12 |
| VRZ-REL-001 | Install, update, startup, recovery, and uninstall behavior are specified | PRODUCT | #13 |

## Acceptance evidence

A requirement is not complete merely because its prose exists. Completion should include, as applicable:

- A documented decision and alternatives considered.
- A reproducible prototype on the target Windows environment.
- Automated tests for normal, boundary, failure, cancellation, and permission-denial cases.
- Measured performance/quality for model and audio provider choices.
- Updated traceability links and issue acceptance criteria.
