# Viraz Model Strategy

> Status: provider-neutral strategy. No specific model is selected as the default. Benchmark on the target Windows machine before deciding.

## 1. Model roles

Viraz should not depend on one model doing everything. Distinguish these responsibilities:

1. **Conversation model:** understands natural-language requests, explains, drafts, summarizes, and plans.
2. **Intent/router model (optional):** classifies a request or selects a bounded workflow where a small model can be measured to help.
3. **Embedding model:** indexes and retrieves relevant documents and memory.
4. **Speech models:** STT and TTS are specified independently in VOICE.md.
5. **Evaluation/candidate models:** non-production models used for comparison, fine-tuning, or experiments.

Deterministic code—not a model—owns schema validation, authorization, approval, and verification of tool results.

## 2. Local-first strategy

Prefer local inference for personal data and ordinary conversation when it provides acceptable quality and performance. A remote provider may be configured for tasks that benefit from it, but provider selection and data sharing must be explicit.

The model gateway should support:
- Provider discovery and health checks.
- Model identity, version, quantization, context limit, and capabilities.
- Structured output and tool-proposal support.
- Streaming, timeout, and cancellation where supported.
- Resource diagnostics and fallback behavior.
- Per-provider privacy/data-flow settings.

A provider outage must produce a clear failure or a safe fallback. Do not silently send private context to a different remote provider.

## 3. Target hardware and practical constraints

The reported benchmark machine is Windows 10, Quadro P1000 with 4 GB VRAM, and 32 GB RAM. The GPU is an older Pascal-class device. Available system RAM does not replace VRAM, and current PyTorch/CUDA packages may not include kernels for every older compute capability.

Therefore:
- Benchmark the actual installed model and runtime.
- Measure CPU-only and GPU-assisted paths separately.
- Include cold start, warm token latency, memory, context length, and failure under memory pressure.
- Do not assume that a package's latest release supports the target GPU.
- Do not assume Ollama GGUF files are directly suitable for gradient training.

## 4. Custom 30M/50M model

A small custom model is an experiment, not a prerequisite for Viraz and not the main conversational model.

Potentially useful bounded tasks:
- Intent classification.
- Routing among a small, fixed list of capability groups.
- Detection of whether a request needs clarification.
- Lightweight command category tagging.

It should not be expected to:
- Replace a capable conversational model.
- Know current filesystem, web, weather, or repository state without tools.
- Reliably reason over arbitrary tasks.
- Enforce permissions or approve an operation.
- Become a coding assistant merely by training on source code.

The experiment proceeds only if a representative dataset, held-out evaluation set, and a meaningful quality/latency target can be defined. Otherwise, defer it.

## 5. Fine-tuning versus training from scratch

Fine-tuning a suitable existing base model may be more practical than training a general language model from random initialization. Training from scratch is an educational/research track and should have a narrow objective. Quantized inference artifacts such as GGUF are not automatically appropriate training checkpoints.

Any training pipeline should document:
- Base model license and source.
- Dataset provenance, licensing, consent, and redaction.
- Train/validation/test split and contamination controls.
- Objective, tokenizer, sequence length, and compute budget.
- Reproducibility and checkpoint lineage.
- Safety, tool-use, and regression evaluation.
- Rollback procedure.

## 6. Data sources and knowledge

Frequently changing or user-specific facts belong in tools, memory, or a knowledge index rather than being baked into model weights. A model can learn a stable workflow pattern, but the current file contents, weather, schedule, and repository state must be queried from their authoritative source.

The model receives only the context necessary for the current task. Sensitive memory, credentials, and entire document corpora are not inserted by default.

## 7. Tool-use reliability

Tool use must be a structured protocol:
- The model proposes a registered tool and arguments.
- The application parses and validates the schema.
- Policy independently determines permission and approval.
- An executor runs a bounded operation.
- The result is validated and returned with status.
- The model explains the result without inventing success.

Evaluate invalid arguments, hallucinated tools, prompt injection, repeated calls, cancellation, timeouts, and partial failures.

## 8. Evaluation dimensions

Compare models using a fixed and versioned Persian/English dataset:
- Intent accuracy and clarification behavior.
- Factuality and instruction following.
- Mixed-language and technical-term handling.
- Structured tool-call validity.
- Tool selection precision/recall.
- Prompt-injection resistance when used with the policy/tool protocol.
- Latency, tokens per second, cold start, memory and VRAM.
- Context-window behavior and long-conversation degradation.
- Offline behavior and license/use restrictions.

Model benchmarks must be reproducible and include the exact runtime, model file, quantization, settings, and hardware.

## 9. Model evolution lifecycle

A candidate model must pass:
1. Artifact and license verification.
2. Dataset provenance and privacy checks.
3. Training reproducibility checks.
4. Held-out quality evaluation.
5. Tool-use and safety regression.
6. Performance and resource limits.
7. Human review and explicit promotion.
8. Versioned deployment with rollback.

Production weights are never changed by an ordinary conversation. No candidate can self-promote or rewrite the policy layer.

## 10. Open questions

- Which installed local models perform best for Persian/English conversation and structured tools?
- Should routing use deterministic rules, a small model, or both?
- Which embedding model and index are suitable for approved documents?
- What thresholds justify a custom 30M/50M experiment?
- Which tasks, if any, justify a remote model provider?
- What model license constraints apply to redistribution or bundled packaging?

See Issue #5 and TESTING.md.
