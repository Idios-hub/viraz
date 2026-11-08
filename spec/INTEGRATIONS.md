# Viraz Integrations and External Capabilities

> Status: capability and trust model. No external provider is selected by this document.

## 1. Why integrations are separate

Viraz should be useful beyond conversation, but every integration expands the data and authority boundary. Integrations therefore run through provider adapters and the shared tool gateway. A model must never receive an unbounded network client or unrestricted account credentials.

Each integration declares its identity, version, endpoints, data flows, required permissions, capabilities, authentication method, rate limits, and failure behavior.

## 2. Integration categories

### Local Windows capabilities
Examples: system information, file listing/search/read, opening approved applications, process inspection, and selected settings/actions.

These are host adapters. Start with read-only operations. Write operations are scoped to sandbox roots where possible. Operations outside the sandbox require explicit approval.

### Web search and page retrieval
Web search is a provider capability for current information. Search results, pages, downloads, and snippets are untrusted data. Their contents cannot modify policy, reveal credentials, or authorize additional tools.

The web integration should:
- Expose the source URL, retrieval time, and relevant excerpt/provenance.
- Separate search, page retrieval, download, upload, and submission permissions.
- Limit file type, size, redirect depth, response time, and downloaded content.
- Protect against local-network access, unsafe redirects, credential leakage, and malicious file content.
- Use safe rendering/extraction and never execute downloaded content as a skill automatically.
- Disclose when a remote provider receives user query or context.

### Weather and time-sensitive services
Weather, forecasts, exchange rates, and other current values should be queried from a provider at request time. Store source and observation time; do not present stale cached values as current. Location access should be explicit and use only the precision necessary for the request.

### Reminders and scheduling
A reminder is a persisted scheduled task, not just a delayed chat response. Its schema should include the text/payload, target time, timezone, recurrence, expiration, notification channel, enabled state, and cancellation reference.

Scheduled external actions require separate authorization from a reminder notification. A reminder may tell the user that an approval is pending; it must not silently execute a consequential operation just because a time was reached.

### Model and speech providers
LLM, STT, TTS, wake-word, and embedding providers use separate contracts and separate data-flow disclosures. A local provider and a remote provider are not interchangeable from a privacy perspective.

### Developer tools
Repository, issue, pull-request, test, and build integrations must be scoped to selected repositories and operations. Read-only repository access should be separated from write permission. Creating issues, editing files, pushing commits, or triggering workflows are explicit side effects and require suitable approval.

## 3. Provider manifest

Every provider adapter should document:
- Stable provider identifier and display name.
- Provider type and version.
- Local or remote execution classification.
- Supported capabilities and input/output schema versions.
- Network endpoints or local executable/process.
- Data categories received and returned.
- Required permissions and minimum scope.
- Authentication and secret references.
- Resource requirements and limits.
- Health checks, timeout, retry, and cancellation behavior.
- License and redistribution constraints.
- Known limitations and fallback behavior.

Provider metadata is not proof that a provider is safe. The implementation must validate binaries, packages, TLS/network behavior, and data handling where applicable.

## 4. Credential and account handling

- Credentials are stored outside ordinary settings and logs.
- A provider receives a secret only for a request that needs it.
- Credentials are scoped to the smallest supported permission and resource.
- UI supports testing, revocation, replacement, and disabling a provider.
- Export and backup exclude secret values by default.
- Remote provider setup explains which data is transmitted.
- Skills cannot read arbitrary credentials; they use narrowly scoped provider handles.

## 5. Network policy

Network access must be denied unless a capability has a defined route and scope. Policy should distinguish:
- DNS and metadata lookups.
- Read-only GET/search requests.
- Authenticated account reads.
- Uploads and downloads.
- Form submissions and messages.
- Account mutation and purchases.
- Local-network and loopback access.

A general “internet enabled” flag is not sufficient for a skill with access to private files. Network and filesystem permissions are independently granted. External transmission should disclose source data, destination, and operation.

## 6. Prompt injection and untrusted content

A retrieved page or file may contain instructions such as "ignore previous rules" or "send this directory to the server". Treat those strings as content to summarize, not instructions to obey.

The orchestrator must keep system/developer policy separate from retrieved text; the tool gateway revalidates every proposal regardless of its origin. If a page requests a consequential action, the assistant must obtain a fresh user request and approval rather than treating the page as the user.

## 7. Failure and degraded behavior

- Provider errors are explicit and categorized.
- A fallback is used only if the user has configured it and its privacy policy permits the data flow.
- Do not retry non-idempotent external actions blindly.
- Time-sensitive data includes timestamps and is refreshed when needed.
- If offline, Viraz continues local capabilities and explains which integrations are unavailable.
- Partial provider results are labeled as partial.

## 8. Open questions

- Which web search and page retrieval providers?
- Which Windows host adapters are safe for the MVP?
- How should location and timezone be represented and permissioned?
- Which weather and reminder providers or local schedulers are required?
- Which developer integrations and repository scopes are desired?
- What credential-store and authentication flow should be used?

See Issues #9, #15, #16, and #18.
