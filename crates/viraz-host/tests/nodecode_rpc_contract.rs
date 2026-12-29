use std::{
    io::{BufRead, BufReader, Write},
    process::{Command, Stdio},
};

const START_TURN: &str = r#"{"type":"start_turn","request":{"prompt":"fixture only: do not invoke a model"}}"#;
const REPLAY: &str = r#"{"sequence":1,"session_id":"s-fixture","payload":{"type":"session_stream_resumed","session_id":"s-fixture","accumulated_frames":[],"admission_state":"ready","replay_chunk_final":true,"cursor":0}}"#;
const ACCEPTED: &str = r#"{"sequence":0,"session_id":"s-fixture","payload":{"type":"gateway_turn_command_result","result":{"command_id":"fixture-command","correlation_id":"fixture-command","session_id":"s-fixture","command":"start_turn","status":"accepted","message":"turn admitted","response":{"turn_id":"fixture-turn","queue_depth":0}}}}"#;

#[test]
fn fake_nodecode_rpc_child() {
    if std::env::var_os("VIRAZ_FAKE_NODECODE_RPC_CHILD").is_none() {
        return;
    }

    let stdin = std::io::stdin();
    let mut input = String::new();
    BufReader::new(stdin.lock())
        .read_line(&mut input)
        .expect("read one command line");

    assert_eq!(input.trim_end(), START_TURN);

    let mut stdout = std::io::stdout().lock();
    writeln!(stdout, "{REPLAY}").expect("write replay frame");
    writeln!(stdout, "{ACCEPTED}").expect("write command result frame");
    stdout.flush().expect("flush protocol output");
}

#[test]
fn long_lived_child_process_uses_nodecode_rpc_json_lines() {
    let executable = std::env::current_exe().expect("current test executable");
    let mut child = Command::new(executable)
        .args(["--exact", "fake_nodecode_rpc_child", "--nocapture"])
        .env("VIRAZ_FAKE_NODECODE_RPC_CHILD", "1")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("spawn fake Nodecode RPC child");

    {
        let mut stdin = child.stdin.take().expect("child stdin");
        writeln!(stdin, "{START_TURN}").expect("send start_turn command");
        stdin.flush().expect("flush command");
    }

    let stdout = child.stdout.take().expect("child stdout");
    let mut reader = BufReader::new(stdout);
    let mut observed = Vec::new();
    let mut line = String::new();

    while observed.len() < 2 {
        line.clear();
        let count = reader.read_line(&mut line).expect("read child output");
        assert_ne!(count, 0, "fake child exited before returning protocol frames");
        let trimmed = line.trim_end();
        if trimmed == REPLAY || trimmed == ACCEPTED {
            observed.push(trimmed.to_owned());
        }
    }

    assert_eq!(observed, [REPLAY, ACCEPTED]);

    let _ = child.kill();
    let _ = child.wait();
}

#[test]
fn pinned_protocol_fixture_has_expected_command_and_frame_kinds() {
    let schema = include_str!("../protocol/nodecode-v0.1.23.schema.json");
    assert!(schema.contains(r#""$id": "urn:nodecode:gateway-sync-protocol:1""#));
    assert!(schema.contains(r#""const": "start_turn""#));
    assert!(schema.contains(r#""const": "session_stream_resumed""#));
    assert!(schema.contains(r#""const": "gateway_turn_command_result""#));
    assert!(schema.contains(r#""const": "session_stream_event""#));
}
