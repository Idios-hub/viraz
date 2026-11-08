# Viraz Logical Architecture

> Status: discussion draft. Components and contracts are proposed; technology choices remain open.

## High-level shape

```text
Voice / Desktop GUI / CLI
          |
     Application API
          |
  Conversation Orchestrator
    |       |        |
  Models  Memory   Policy & Approval
    |       |        |
 Providers  Index   Tool/Skill Runtime
                     |
              Sandboxed Executors
                     |
        OS / Files / Apps / Network
```

The diagram is logical, not a process or deployment commitment. The three interfaces must call the same application services and enforce the same authorization rules.

## Components

- **Interface adapters:** voice, desktop GUI, and CLI. Handle input/output and presentation only.
- **Application API:** stable internal contract for conversations, tasks, settings, permissions, and events.
- **Conversation orchestrator:** maintains turn state, selects model/provider, requests tool calls, and formats results. It does not bypass policy.
- **Model gateway:** provider-neutral interface for local and optional remote LLMs. Model choice, context limits, latency, and fallback are configuration.
- **Voice gateway:** independent STT, wake-word detection, audio capture, and TTS provider interfaces. Each provider can be replaced.
- **Memory service:** separates short-lived conversation context, user-approved durable memory, and searchable external/project knowledge. Memory writes need provenance and user controls.
- **Skill registry/runtime:** versioned skill manifests, schemas, permissions, lifecycle, and execution. Generated skills are untrusted until reviewed and tested.
- **Policy and approval service:** evaluates requested operation, scope, risk, current mode, and sandbox boundary before execution.
- **Tool executor:** runs approved tools in constrained processes/containers where practical, with resource limits and explicit filesystem/network/process grants.
- **Experience/evaluation pipeline:** collects opt-in or policy-approved traces, redacts secrets, curates examples, evaluates candidates, and supports rollback.

## Model responsibilities

A small custom Viraz model (30M/50M was discussed) is an experiment, not a prerequisite and not the sole conversational brain. A small model may be evaluated for intent classification or routing; a capable local LLM can handle language generation and more complex reasoning. Deterministic code validates schemas, permissions, and tool results.

Knowledge that changes frequently (repository state, current weather, files, web results) should be retrieved through tools or indexed memory, not assumed to be embedded in model weights.

## Data and control flow

1. Interface submits text or an audio-derived transcript.
2. Orchestrator resolves conversation context and applicable language.
3. Model proposes a response or structured tool request.
4. Policy validates tool, arguments, scope, and risk.
5. Approval is requested when required; denial cancels the action.
6. Executor runs the operation in its permitted boundary.
7. Result is validated, recorded according to retention policy, and returned to the interface.

## Windows-first constraints

Windows is the initial host target. Do not assume Linux-only sandbox features are available. Prototype process isolation, filesystem ACLs, network restrictions, microphone permissions, global shortcuts, startup behavior, and packaging on the actual Windows 10 environment before committing to implementation details.

The known development machine has a Quadro P1000 with 4 GB VRAM and 32 GB system RAM (user-reported). This constrains local model and speech-provider choices; benchmark on the target machine rather than selecting providers from advertised minimums.

## Non-goals for the first architecture pass

- Unrestricted self-modification or arbitrary host-level shell access.
- Automatic retraining from every conversation.
- A mandatory cloud dependency.
- A single model/provider hard-coded into the core.
- Assuming a particular GUI toolkit, database, or audio stack before prototypes.
