# Viraz Architecture Decision Log

> **Status matters:** accepted direction is not proof of implementation. Validated requires reproducible evidence on the each supported operating system.

## Accepted architecture and product direction

| ID | Decision | Rationale / consequence |
|---|---|---|
| D-001 | Product name is Viraz. | Canonical product and repository identity. |
| D-002 | Persian and English are first-class. | Mixed-language and technical vocabulary are in scope. |
| D-003 | Voice, desktop and CLI are peer interfaces. | One assistant; shared services and policy. |
| D-004 | Wake-word monitoring is optional and configurable. | Phrases/aliases are user-controlled, not authentication. |
| D-005 | PTT works independently of wake-word mode. | PTT-only mode captures nothing before explicit activation. |
| D-006 | Raw audio is not retained or remotely transmitted by default. | Privacy baseline. |
| D-007 | Rust is the primary implementation language for the Viraz Host. | Owns product lifecycle, interfaces, deterministic services, policy, broker and shared platform contracts. |
| D-008 | Viraz uses the real upstream Nodecode Core as its agent runtime. | Do not copy, fork or reimplement the Nodecode agent loop. |
| D-009 | Nodecode remains an independently managed runtime process. | Rust supervises and communicates with it through a defined boundary. |
| D-010 | A long-lived Nodecode RPC connection is the initial integration direction. | Avoid per-prompt process spawn; validate supported API/version behavior in Issue #21. |
| D-011 | Nodecode Cells are thin Nodecode-native extensions only. | Cells run inside Nodecode and inherit its authority; they are not sandboxed plugins. |
| D-012 | Viraz uses a hybrid AI strategy. | LLMs reason and produce language; deterministic Rust code validates, authorizes, schedules and executes. |
| D-013 | Logical agent independence is the initial model. | Separate roles/context/sessions first; separate processes only with measured need. |
| D-014 | All host operations go through Rust policy and a narrow broker. | Nodecode and model output never grant authority. |
| D-015 | Host automation remains disabled until external OS-specific isolation is verified. | Nodecode has no built-in sandbox; process separation alone is insufficient. |
| D-016 | No model, transcript, wake phrase, Cell or Skill can approve its own action. | Approval and enforcement remain outside generated/reasoning code. |
| D-017 | Memory, Skills/Cells, datasets and model weights have separate lifecycles. | Prevent silent learning and self-promotion. |
| D-018 | Viraz is integrated into IDIOS as an independently supervised local product runtime over private OS IPC. | Preserve independent product, data, release and failure boundaries; see IDIOS-INTEGRATION.md and spec ADR-0015/0020. |
| D-019 | IDIOS supplies no workspace context by default; Viraz requests exact scoped operations through IDIOS's host capability API. | Viraz policy and IDIOS workspace authorization are separate required checks. |
| D-020 | Viraz consumes official upstream Nodecode v0.1.23 at commit 4512b74b29585f9d1260edfc60c444ddaa99037e as the initial integration pin. | Idios-hub/nodecode is mirror/patch staging only; never consume a moving fork branch. See spec ADR-0022. |
| D-021 | The default IDIOS integration uses the same per-profile Viraz runtime as standalone Viraz, started lazily and leased by clients. | No duplicate Viraz DB/session store; IDIOS or Viraz can be unavailable independently. |
| D-022 | Nodecode isolation uses OS-native enforcement: Windows AppContainer + Job Object; Linux Landlock + seccomp + namespaces; macOS App Sandbox helper with inherited sandbox entitlements. | Selected architecture is documented in NODECODE-ISOLATION.md and spec ADR-0024. Host automation remains disabled on an OS until real denial-path tests pass there. |

## Cross-platform target

Windows, Linux, and macOS are equal first-class product targets. Shared Rust services and contracts must not encode one OS as the default. Platform-specific behavior is implemented behind adapters. Nodecode runtime availability and isolation are separately validated on each OS; no platform is declared supported merely because the Rust host compiles there.

## Validation required before implementation commitments

| ID | Direction | Required evidence | Tracking |
|---|---|---|---|
| V-001 | Rust-to-Nodecode RPC bridge | Real Rust POC, one long-lived session, streaming, cancel, restart, protocol compatibility | #21 |
| V-002 | Nodecode isolation on each OS | Prove selected OS-native boundary, prohibited direct access denied, broker-only capability route | #4, #22 |
| V-003 | Nodecode installation/distribution | per-OS runtime prerequisites, provenance, version pinning, licensing and rollback | #13, #21 |
| V-004 | Local model strategy | Persian/English tool-use benchmark and measured RAM/VRAM/latency | #5, #12 |
| V-005 | Persistent storage | cross-platform comparison, migration, encryption and recovery tests | #11, #20 |
| V-006 | GUI toolkit | Accessibility, resource use, packaging and integration proof | #6, #17 |
| V-007 | Voice providers | PTT/STT/TTS/wake compatibility and measured quality | #1, #2, #3 |
| V-008 | OS-specific sandbox mechanisms | Threat model, practical communication path and fail-closed tests | #4, #22 |

## Proposed defaults

| ID | Proposal | Validation still needed |
|---|---|---|
| P-001 | First-run voice state is wake-word OFF, with PTT available after permission. | Onboarding, shortcut and OS permission behavior. |
| P-002 | Wake-word detection is local. | compatible engines per OS, false-accept rate, CPU/RAM, licensing. |
| P-003 | Local model providers are preferred; remote providers are explicit opt-in. | Data-flow and user experience. |
| P-004 | Keep one Nodecode organism with multiple logical sessions initially. | Confirm upstream session model and measure resource use. |
| P-005 | Begin text-first; add read-only capabilities after isolation; then PTT; later GUI/wake-word and broader automation. | Release sequencing. |
| P-006 | Use Nodecode Cells only where native extension points are necessary. | Exact Cell API and stable compatibility contract. |

## Implementation research and validation (not owner-choice blockers)

- No platform architecture choice remains open: implement and prove the selected Windows/Linux/macOS mechanisms in NODECODE-ISOLATION.md; host automation stays disabled on any OS without proof.
- None for the initial integration: use the documented long-lived RPC process boundary. A native SDK/library is not required and must not be assumed.
- Provisioning direction is selected: Viraz downloads only pinned official artifacts, verifies SHA-256/provenance, installs side-by-side, and performs health-tested update/rollback. Per-OS packaging and runtime compatibility remain validation tasks.
- Which GUI toolkit and desktop process model?
- Which storage and search/index technologies?
- Which microphone capture, PTT shortcut, wake-word, STT and TTS providers?
- Which local LLM and embedding models meet quality/resource budgets?
- Security direction is selected: OS secure storage for provider secrets and product-owned keys; product-owned encrypted SENSITIVE records; normal backups exclude secrets and OS-wrapped keys. Platform adapter tests remain.
- Update direction is selected: staged side-by-side artifacts, exact version/contract manifest, product-owned migrations, health verification, and rollback to the prior binary. Native packaging details remain platform implementation work.

## Decision record template

For a consequential change to an accepted direction, record:
1. Context and constraints.
2. Realistic alternatives, including defer.
3. Decision and status.
4. Evidence and rationale.
5. Security, resource, compatibility and migration consequences.
6. Prototype/tests/benchmarks and criteria for reconsideration.

## Change process

Do not mark an option selected merely because an Issue proposes it. Update the owning specification and requirement traceability when a decision changes. A validated choice must include reproducible evidence and known limitations.