# Viraz Skills and Nodecode Cells

> A Viraz Skill and a Nodecode Cell are different artifacts with different runtimes and authority. Neither is trusted merely because it has a manifest.

## 1. Viraz Skill

A Viraz Skill is a versioned workflow package describing a reusable task. It may contain instructions, templates, declarative steps and references to registered Viraz capabilities.

Examples:
- Summarize files under a user-approved project root.
- Prepare a daily summary from explicitly authorized sources.
- Create a reminder with a selected schedule.
- Run a registered test workflow in a designated workspace.

A Skill is not an unrestricted prompt or a general-purpose shell script. Its capability declarations are requests; Rust policy decides whether each request is allowed.

## 2. Nodecode Cell

A Nodecode Cell is an upstream Nodecode-native extension, typically a Common Lisp/ASDF system, loaded into the Nodecode process. A Viraz-owned Cell may provide thin commands, hooks or glue needed to integrate with Nodecode's extension points.

Critical constraints:
- A Cell runs inside Nodecode and inherits the Nodecode process's authority.
- A Cell is not a sandbox, container or privilege boundary.
- A Cell is not a Rust crate or a Viraz Skill.
- Cells must not own privileged host execution, credentials or authorization.
- Any Cell code is untrusted relative to the host and must remain inside the externally enforced Nodecode isolation boundary.

See SECURITY.md and Issue #22.

## 3. Responsibility split

| Concern | Owner |
|---|---|
| Agent turns, Nodecode sessions and Nodecode-native runtime | Upstream Nodecode Core |
| Thin Nodecode hooks/commands | Viraz-owned Nodecode Cells when necessary |
| User-facing reusable workflows | Viraz Skills |
| Capability registry and typed schemas | Rust Viraz Host |
| Permission, approval and audit | Rust Viraz Host |
| host OS operations | Narrow Rust broker/executors |
| Isolation enforcement | per-platform OS isolation boundary, verified by Viraz |
| Skill/Cell lifecycle UI and provenance | Rust Viraz Host |

Do not create a Cell for a capability that belongs in a Rust OS platform adapter. Do not put an authorization rule inside a Cell and treat it as enforcement.

## 4. Skill manifest

A Skill manifest should include:
- Stable namespaced ID, name and purpose.
- Version and manifest schema version.
- Inputs/outputs with strict schemas and limits.
- Workflow steps and registered capability IDs.
- Requested permission scopes.
- Dependencies and compatible Viraz API versions.
- Author/source/provenance, content hash and license.
- Trust/lifecycle state.
- Tests and validation report.
- Resource requirements and network/data-flow declaration.

The manifest is descriptive and cannot grant permission.

## 5. Skill lifecycle

1. Draft or import; disabled.
2. Static manifest/schema/dependency/license validation.
3. Test against fixtures and denied-path cases.
4. Review source, requested capabilities, data flow and results.
5. Explicit user enablement for a pinned version and scope.
6. Update as a new candidate requiring revalidation.
7. Disable, revoke or roll back without restoring revoked grants.

## 6. Cell lifecycle

For each Viraz-owned Cell:
- Pin Nodecode version and Cell API expectations.
- Keep source in the Viraz Cell directory, separate from Rust crates.
- Review source, dependencies, hooks and authority.
- Verify compatibility with a clean supported Nodecode runtime.
- Require explicit enablement and integrity checks.
- Disable/revoke/rollback on errors or security findings.
- Test the Cell under the same externally enforced isolation as Nodecode.

A Cell permission declaration cannot constrain Common Lisp code by itself.

## 7. Execution rules

- Skills invoke registered typed capabilities only.
- Every call is validated and authorized by Rust.
- Cells may call only the narrow integration surface made available within their restricted environment.
- Filesystem and network permissions are independent.
- Credentials are brokered and request-scoped; no extension reads arbitrary secret stores.
- Time, memory, output and concurrency are bounded externally.
- Untrusted extensions are disabled by default.
- No extension can edit policy, approvals, isolation configuration or audit.

## 8. Open questions

- Which Nodecode Cell hooks are stable and necessary?
- Should Viraz Skills be purely declarative initially?
- What signing/provenance format is used?
- How are Cell/Skill dependencies pinned and cached offline?
- Which workflows belong in the first release?

See Issues #4, #8, #21 and #22.