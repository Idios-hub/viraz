# Viraz Hybrid AI and Model Strategy

> **Selected direction:** hybrid AI with the real Nodecode Core as the agent runtime. Specific model/provider choices remain open until benchmarks are complete.

## 1. Two kinds of work

Viraz must not call a language model for tasks that deterministic code can perform reliably.

**Use Nodecode/LLMs for:**
- Natural-language conversation and multilingual interpretation.
- Reasoning, planning and summarization.
- Converting user intent into structured capability proposals.
- Explaining results and asking clarifying questions.

**Use deterministic Rust services for:**
- Schema validation and argument normalization.
- Authentication, policy, approvals and access checks.
- File/process/OS execution and provider dispatch.
- Scheduling, timers, retries, task state and cancellation.
- Resource limits, auditing, idempotency and result verification.

A model proposal never authorizes or proves execution.

## 2. Nodecode owns agent execution

The real Nodecode Core is the selected agent runtime. Its model/provider interaction is used for agent turns where supported by the upstream runtime. Viraz should not implement a competing orchestrator, silently split one conversation across unrelated agents, or assume a native Rust model SDK is available.

The Rust host owns application lifecycle, provider configuration UX and security/data-flow policy. Exact division of model settings and provider credentials must be defined in Issue #18 and validated with the Nodecode integration in Issue #21.

## 3. Optional auxiliary models

Small models may be considered for bounded tasks such as intent tagging, extraction, routing or language detection. They are optional optimizations, not mandatory agents and not a security layer.

Use deterministic rules first for trivial and structured tasks. Add an auxiliary model only when evaluation shows a measurable quality or latency benefit.

Embeddings are a separate retrieval capability. They do not execute agent turns and must not be conflated with the Nodecode runtime.

## 4. Resource policy

One reported development benchmark host is Windows 10 with a Quadro P1000 (4 GB VRAM) and 32 GB RAM. This is a hardware baseline for measurements, not the product's platform target or a compatibility guarantee. Equivalent workload measurements are still required on Linux and macOS.

Measure:
- Cold startup and model loading.
- Idle and peak RAM/VRAM.
- Warm latency and tokens/second.
- Context length and degradation.
- CPU/GPU utilization.
- Concurrent sessions and memory pressure.
- Nodecode process overhead independent of model memory.
- Provider failure, cancellation and unload behavior.

Do not infer runtime memory usage from the model file's disk size. Do not assume all logical agents run separate models concurrently.

## 5. Custom small model

A custom 30M/50M Viraz model is a research experiment, not a prerequisite and not the main conversational brain.

Consider it only for a bounded task with:
- A justified reason a rule-based implementation is insufficient.
- Licensed, representative and consented data.
- Held-out evaluation set.
- Defined quality/latency/resource target.
- Comparison against a small off-the-shelf model and deterministic baseline.

Do not use it to authorize actions, replace Nodecode, or memorize current user/device state.

## 6. Provider privacy and fallback

Local inference is preferred where quality and resource limits permit. Remote providers are opt-in and must disclose data categories, endpoint, retention and relevant account requirements. Never silently send private memory, files, transcripts or credentials to a remote fallback.

## 7. Evaluation

Maintain versioned Persian/English and mixed-language test sets. Evaluate:
- Conversation usefulness and factuality.
- Tool proposal schema validity.
- Correct tool selection and argument extraction.
- Clarification when intent is ambiguous.
- Prompt-injection behavior with untrusted content.
- Latency, context handling and resource cost.
- Regression against the current candidate.
- License and redistribution restrictions.

Record exact model/runtime versions, quantization, settings, hardware, dataset revision and test command. A model's self-reported confidence is not a validation metric.

## 8. Candidate lifecycle

Every candidate passes artifact/license checks, data-provenance checks, reproducible evaluation, tool-use and safety regression, performance budget, human review and explicit promotion. Preserve rollback. Production weights are not changed by a conversation.

## 9. Open decisions

- Which Nodecode-supported providers work best on the measured hardware, and what differs across Windows, Linux, and macOS?
- What is the Rust/Nodecode provider configuration and credential boundary?
- Do any auxiliary small models measurably help?
- Which embedding model/index is appropriate?
- Is a custom 30M/50M model worth the cost?

See Issues #5, #12, #18 and #21.