# Nodecode RPC v0.1.23 contract fixture

This directory contains an unmodified copy of the upstream JSON Schema from:

- Repository: https://github.com/nodecode-ai/nodecode
- Release: v0.1.23
- Commit: 4512b74b29585f9d1260edfc60c444ddaa99037e
- Source: src/gateway/protocol.schema.json
- Schema ID: urn:nodecode:gateway-sync-protocol:1

The schema is vendored as a reviewable compatibility input, not as a claim
that every JSON Schema constraint is currently enforced by the Viraz host.

The integration test launches only its own test executable as a fake child
process. It exchanges a fixed start_turn command and two deterministic frames.
It never starts Nodecode, accesses a user profile, loads credentials, contacts
a model provider, or performs host operations.

The upstream RPC contract is process-oriented: keep one `nodecode rpc`
subprocess alive, write one command JSON object per stdin line, and read one
gateway Frame per stdout line. The CLI owns gateway discovery and authentication.
Do not implement direct gateway socket access or read its token/port from disk.

Important semantics to preserve in the next adapter slice:
- A session_stream_resumed frame is the initial replay; replace local folded state
  when resumed_after is absent, and append only facts after a supplied cursor.
- gateway_turn_command_result reports admission (accepted/queued/rejected), not
  turn completion.
- Durable session_stream_event facts have cursors; item_delta is live-only and
  must not be treated as durable history.
- Turn completion is represented by durable turn.completed, turn.failed or
  turn.cancelled facts.
- Exit code 0 means stdin ended; it does not prove a turn completed.

The pinned source documentation is docs/rpc.mdx at the commit above.
