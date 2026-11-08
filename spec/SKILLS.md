# Viraz Skills and Controlled Extensibility

> Status: skill contract proposal. Manifest syntax, runtime, packaging, and sandbox technology are not selected.

## 1. What is a skill?

A skill is a versioned, reviewable capability package that gives Viraz a reusable workflow. It may combine instructions, typed tool operations, templates, or executable code, but it does not become an independent authority.

Examples:
- Find a project folder and summarize its README and recent changes.
- Prepare a daily summary from explicitly authorized sources.
- Run a test command inside a designated development workspace.
- Organize files in a user-selected sandbox folder.
- Create a reminder with a user-approved schedule.

A skill is not a prompt that can execute arbitrary commands. It must declare its identity, inputs, outputs, dependencies, permissions, and execution requirements.

## 2. Skill manifest

Every skill should have a machine-readable manifest with at least:

| Field | Purpose |
|---|---|
| Identifier | Stable, namespaced skill ID |
| Name and description | User-facing identity and purpose |
| Version | Semantic or otherwise documented version |
| Manifest schema version | Compatibility of the manifest itself |
| Entrypoint/type | Declarative workflow or bounded executable entry |
| Inputs/outputs | Strict schemas and size limits |
| Required capabilities | Tool IDs and permission scopes |
| Dependencies | Packages, providers, and minimum versions |
| Source/provenance | Author, origin, source hash, and license |
| Trust state | Draft, untrusted, validated, enabled, revoked |
| Resource limits | Time, memory, CPU, disk, and output bounds |
| Tests | Validation commands and results |
| Compatibility | Supported Viraz API and host versions |

A manifest's permission declaration is a request, not a grant. The user and policy system decide whether those capabilities are authorized.

## 3. Lifecycle

1. **Draft:** generated or imported; cannot execute.
2. **Static validation:** manifest, schema, dependencies, license, and source checks.
3. **Sandbox test:** run tests with no host permissions beyond the test fixture.
4. **Review:** show source, purpose, permissions, data flows, and test results.
5. **Enabled:** user explicitly enables the reviewed version within an approved scope.
6. **Updated:** a new version returns to validation/review; permissions are re-evaluated.
7. **Disabled:** stops new invocations; in-flight tasks are cancelled or safely completed.
8. **Revoked:** blocked from execution even if referenced by another skill.
9. **Rollback:** restore a previously validated version without restoring revoked permissions.

A skill must not become enabled merely because it was generated, downloaded, or mentioned in conversation.

## 4. Execution rules

- All tool calls pass through the shared tool gateway and policy service.
- A skill receives only declared capability handles, not arbitrary host APIs.
- Filesystem and network grants are separate.
- A skill cannot launch arbitrary executables unless its specific manifest and policy allow the operation.
- Resource and output limits are enforced outside skill code.
- Timeouts and cancellation must be supported.
- External content and tool results remain untrusted.
- Skill execution is auditable with version and source reference.
- A compromised or malformed skill must not affect the core application or another skill's data.

## 5. Security invariants

A skill cannot:
- Modify the policy engine or approval records.
- Grant itself or another skill permissions.
- Disable, edit, or delete security audit controls.
- Change sandbox enforcement or escape its execution boundary.
- Read credentials directly.
- Convert a denied action into an allowed one through another provider.
- Automatically install or update a different skill with broader access.
- Promote its own version to trusted or enabled.

## 6. Dependencies and supply chain

Dependencies must be pinned or otherwise integrity-verified for a released skill version. License and source provenance are required. Installation should not execute arbitrary post-install scripts outside the sandbox. Vulnerability and integrity checks should be repeatable.

## 7. Skill evolution

Viraz may draft a new skill from a user request or a repeated workflow. The generated result is always a candidate. It must include:
- The problem it solves and examples.
- Manifest and declared permissions.
- Source code or declarative steps.
- Test cases, including denied and malicious-input cases.
- Expected outputs and failure modes.
- Resource and network behavior.
- A review summary.

The user decides whether to enable it. A skill can improve without modifying model weights.

## 8. Versioning and rollback

Each skill version has immutable source identity, manifest, validation report, and dependency record. Updates are new versions; do not overwrite the only known-good artifact. Rollback restores a previously validated version but does not restore a permission grant that has since been revoked.

## 9. Open questions

- Declarative workflows, executable code, or both?
- Which language/runtime and package model?
- Should skills be signed, locally trusted, or both?
- Which dependency resolver and offline cache?
- How do nested skills share capability grants safely?
- Which skill categories belong in the first release?

See Issues #4 and #8.
