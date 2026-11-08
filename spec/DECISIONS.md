# Architecture Decision Log

> Status: living discussion record. “Accepted” means agreed direction, not completed implementation.

## Accepted decisions

| ID | Decision | Rationale |
|---|---|---|
| D-001 | Product name is Viraz. | User-created project/repository. |
| D-002 | Support Persian and English with automatic language handling. | Required interaction languages. |
| D-003 | Provide voice assistant, desktop GUI, and CLI. | Multiple complementary interfaces. |
| D-004 | Support configurable wake phrases, including “Hey Viraz”, “Hello Viraz”, and “Viraz”. | Natural hands-free activation. |
| D-005 | Support PTT by keyboard shortcut and GUI button. | Explicit, predictable voice activation. |
| D-006 | Continuous listening is optional and can be disabled. PTT remains available when it is off. | Privacy and independent interaction modes. |
| D-007 | Permit broader autonomy inside a constrained sandbox; require approval for operations outside it. | User preference with a clear trust boundary. |
| D-008 | Voice recognition does not authorize high-impact actions. | Prevent accidental or malicious execution. |
| D-009 | Keep model, STT, TTS, wake-word, and tool providers replaceable. | Avoid premature provider lock-in. |

## Open decisions

| ID | Question | Required evidence / next step |
|---|---|---|
| O-001 | What is the first-release GUI toolkit and layout? | Compare Windows support, accessibility, packaging, and maintenance. |
| O-002 | Which wake-word engine and exact phrase set? | Prototype Persian/English false-accept and false-reject tests. |
| O-003 | Which audio capture and device API? | Windows 10 prototype covering device changes and permissions. |
| O-004 | Which STT provider(s), including whether Hex is viable? | Verify current Windows support; benchmark Persian/English WER/CER, latency, RAM/VRAM. |
| O-005 | Which TTS provider and voice options? | Compare offline quality, Persian support, latency, and licensing. |
| O-006 | Which local LLM(s) and routing strategy? | Benchmark on target Quadro P1000 4 GB / 32 GB RAM; test fallback and context limits. |
| O-007 | Is a custom 30M/50M model useful, and for which bounded task? | Define task-specific dataset and evaluation before training. |
| O-008 | What sandbox technology is viable on Windows 10? | Prototype filesystem/process/network isolation and fail-closed behavior. |
| O-009 | What are the default memory, transcript, and log retention policies? | Privacy review and user controls. |
| O-010 | Which tools and Windows operations are in MVP? | Prioritize use cases and assign risk tiers. |
| O-011 | Which storage/index technology is appropriate? | Compare durability, search, encryption, backup, and portability. |
| O-012 | How are skills authored, signed/versioned, reviewed, and rolled back? | Define manifest schema and lifecycle. |
| O-013 | What packaging, updates, startup, and crash-recovery model is required? | Windows deployment prototype. |

## Change process

When a decision is made, update this file and the relevant specification. For consequential changes, add a short ADR with context, alternatives, decision, and consequences. Do not treat unresolved options as implementation commitments.
