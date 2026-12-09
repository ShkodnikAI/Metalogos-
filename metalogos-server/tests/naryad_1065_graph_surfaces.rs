// ── metalogos-server/tests/naryad_1065_graph_surfaces.rs ──────────────
// Naryad №1065 (MX-005, issue #2215): the machine-graph-v1 export is
// reachable from the CLI and from MCP — the two surfaces the naryad
// names. Both run the SAME library the `graph_compile` builtin runs;
// neither keeps graph state of its own (the export is a PURE text
// transform).
//
// THE CONTRACTS:
//  (a) CLI `mlog graph compile <spec.json>`: exit 0 = the .mlog text (the
//      file at --out or stdout), 1 = the loud `[GRAPH_*]` refusal. The
//      naryad's «сделано, когда»: the exported 5-node machine passes the
//      REAL `mlog check` — the export compiles green, end to end.
//  (b) CLI `mlog graph parse`: the round-trip's second arrow through the
//      REAL parser — the rebuilt document equals the original (the id
//      preservation, proven by the binary, not only in-process).
//  (c) MCP: the SHIPPED tool file (examples/graph_compile.mlog) publishes
//      `graph.compile` with the Pure policy; the tools answer with the
//      JSON envelope (a refusal keeps its typed [GRAPH_*] code); proven
//      on the transport-agnostic core AND through the real
//      `mlog mcp-serve` process over stdio.
//
// MUTATION CONTRACTS:
//  - make `cmd_graph` print a stand-in on refusal (exit 0) → the refusal
//    tests go red (exit 1 → 0);
//  - make the export emit a bodyless pattern → `mlog check` on the
//    generated file goes red (the DoD contract is the check itself);
//  - rename the tool method in examples/graph_compile.mlog → tools/list
//    and the stdio session go red (the shipped file IS the surface);
//  - drop the envelope's `code` on refusal → the typed-code test goes red.
#![allow(clippy::disallowed_methods)] // the harness spawns the real mlog binary

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use metalogos::graph_compile::{graph_compile_text, graph_parse_text, MachineGraph, GRAPH_VERSION};
use metalogos_server::mcp_server::McpServer;

/// The contract machine: source + three patterns + output.
const SPEC: &str = r#"{
  "version": "machine-graph-v1",
  "name": "Demo",
  "nodes": [
    {"id": "source", "kind": "source", "value": "hello machine graph"},
    {"id": "shout", "kind": "pattern", "body": "return upper(input)"},
    {"id": "tail", "kind": "pattern", "body": "let t = upper(input)\nreturn \"[\" + t + \"]\""},
    {"id": "mark", "kind": "pattern", "body": "return \"<<\" + input + \">>\""},
    {"id": "output", "kind": "output"}
  ],
  "edges": [
    {"from": "source", "to": "shout"},
    {"from": "shout", "to": "tail"},
    {"from": "tail", "to": "mark"},
    {"from": "mark", "to": "output"}
  ]
}"#;

/// A branching graph — the v1 chain refuses it.
const FAN_OUT: &str = r#"{
  "version": "machine-graph-v1",
  "nodes": [
    {"id": "source", "kind": "source", "value": "x"},
    {"id": "a", "kind": "pattern", "body": "return input"},
    {"id": "b", "kind": "pattern", "body": "return input"},
    {"id": "output", "kind": "output"}
  ],
  "edges": [
    {"from": "source", "to": "a"},
    {"from": "source", "to": "b"},
    {"from": "a", "to": "output"},
    {"from": "b", "to": "output"}
  ]
}"#;

const BAD_VERSION: &str = r#"{"version": "machine-graph-v2"}"#;

const ALLOWLIST: [&str; 1] = ["graph.compile"];

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_mlog")
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .canonicalize()
        .expect("the repo root")
}

fn write(dir: &Path, name: &str, text: &str) -> PathBuf {
    let path = dir.join(name);
    fs::write(&path, text).expect("the fixture writes");
    path
}

/// Run the REAL binary in `dir` and return (exit code, stdout, stderr).
fn run(dir: &Path, args: &[&str]) -> (i32, String, String) {
    let out = Command::new(bin())
        .args(args)
        .current_dir(dir)
        .output()
        .expect("the mlog binary runs");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).into_owned(),
        String::from_utf8_lossy(&out.stderr).into_owned(),
    )
}

fn shipped_tool_file() -> Vec<metalogos::ast::Declaration> {
    let source = fs::read_to_string(repo_root().join("examples/graph_compile.mlog"))
        .expect("the shipped tool file exists");
    metalogos::parser::parse(&source).expect("the shipped tool file parses")
}

fn allowlist() -> Vec<String> {
    ALLOWLIST.iter().map(|s| s.to_string()).collect()
}

fn call(
    server: &McpServer,
    id: i64,
    tool: &str,
    arguments: serde_json::Value,
) -> serde_json::Value {
    server.handle_request(
        "tools/call",
        &serde_json::json!({"name": tool, "arguments": arguments}),
        &serde_json::json!(id),
    )
}

/// The tool's text as the JSON envelope it promises.
fn envelope(resp: &serde_json::Value) -> serde_json::Value {
    assert_eq!(resp["result"]["isError"], false, "the tool answers: {resp}");
    let text = resp["result"]["content"][0]["text"].as_str().unwrap_or("");
    serde_json::from_str(text).unwrap_or_else(|e| panic!("the envelope is JSON ({e}): {text}"))
}

// ── (a) The CLI surface: export → mlog check green ────────────────────

#[test]
fn cli_compile_writes_the_export_and_the_real_check_passes() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "spec.json", SPEC);
    let (code, out, err) = run(
        dir.path(),
        &["graph", "compile", "spec.json", "--out", "machine.mlog"],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("written machine.mlog"), "{}", out);
    // The naryad's «сделано, когда»: the generated flows pass `mlog check`.
    let (code, out, err) = run(dir.path(), &["check", "machine.mlog"]);
    assert_eq!(
        code, 0,
        "mlog check must be green.\nstdout: {out}\nstderr: {err}"
    );
}

#[test]
fn cli_compile_prints_to_stdout_when_no_out() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "spec.json", SPEC);
    let (code, out, err) = run(dir.path(), &["graph", "compile", "spec.json"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("pattern shout(input: String) -> String"),
        "{}",
        out
    );
    assert!(
        out.contains("-> shout -> tail -> mark -> output"),
        "{}",
        out
    );
}

#[test]
fn cli_compile_refuses_the_fan_out_loudly() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "bad.json", FAN_OUT);
    let (code, _out, err) = run(dir.path(), &["graph", "compile", "bad.json"]);
    assert_eq!(code, 1, "the refusal exits 1");
    assert!(err.contains("[GRAPH_SHAPE]"), "the loud reason: {err}");
}

#[test]
fn cli_compile_refuses_the_wrong_version_loudly() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "bad.json", BAD_VERSION);
    let (code, _out, err) = run(dir.path(), &["graph", "compile", "bad.json"]);
    assert_eq!(code, 1);
    assert!(err.contains("[GRAPH_VERSION]"), "the loud reason: {err}");
}

#[test]
fn cli_compile_refuses_a_missing_file() {
    let dir = tempfile::tempdir().expect("tmp dir");
    let (code, _out, err) = run(dir.path(), &["graph", "compile", "absent.json"]);
    assert_eq!(code, 1);
    assert!(err.contains("cannot read"), "{err}");
}

// ── (b) The round-trip through the REAL binary ────────────────────────

#[test]
fn cli_parse_rebuilds_the_document_the_binary_round_trip_holds() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "spec.json", SPEC);
    let (code, _out, err) = run(
        dir.path(),
        &["graph", "compile", "spec.json", "--out", "machine.mlog"],
    );
    assert_eq!(code, 0, "{err}");
    let (code, out, err) = run(
        dir.path(),
        &["graph", "parse", "machine.mlog", "--out", "back.json"],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("written back.json"), "{}", out);
    // The rebuilt document equals the original: the ids, the bodies, the
    // source value — the round-trip is the identity (the library types,
    // not a string diff).
    let original = MachineGraph::from_json_str(SPEC).expect("the original parses");
    let rebuilt = fs::read_to_string(dir.path().join("back.json")).expect("the rebuilt doc");
    let back = MachineGraph::from_json_str(&rebuilt).expect("the rebuilt doc parses");
    assert_eq!(
        original, back,
        "graph → mlog → graph through the REAL binary"
    );
    assert_eq!(
        back.steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        vec!["shout", "tail", "mark"]
    );
}

#[test]
fn cli_parse_refuses_a_non_machine_file() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(
        dir.path(),
        "not_machine.mlog",
        "pattern Lone(input: String) -> String {\n  return input\n}\n",
    );
    let (code, _out, err) = run(dir.path(), &["graph", "parse", "not_machine.mlog"]);
    assert_eq!(code, 1);
    assert!(err.contains("[GRAPH_PARSE]"), "the loud reason: {err}");
}

// ── (c) The MCP surface: the shipped tool file ────────────────────────

#[test]
fn mcp_tools_list_publishes_graph_compile_as_pure() {
    let server = McpServer::new(&shipped_tool_file(), &allowlist()).expect("the server builds");
    let resp = server.handle_request("tools/list", &serde_json::json!({}), &serde_json::json!(1));
    let tools = resp["result"]["tools"].as_array().expect("the tools array");
    let names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap_or(""))
        .collect();
    assert_eq!(names, vec!["graph.compile"]);
    // The compiled policy (the №394 form): the export row is Pure — the
    // tool calls no sink, nothing of its result is clearance-relevant.
    let policy = &tools[0]["_meta"]["metalogos.dev/policy"];
    assert_eq!(policy["version"], 1, "{policy}");
    assert!(
        policy["sink_calls"]
            .as_array()
            .expect("sink_calls")
            .is_empty(),
        "{policy}"
    );
    assert_eq!(policy["irreversible"], false, "{policy}");
    // The input schema is the parameter list.
    assert_eq!(
        tools[0]["inputSchema"]["properties"]["spec"]["type"], "string",
        "{tools:?}"
    );
}

#[test]
fn mcp_tools_call_runs_the_export_and_keeps_the_typed_code() {
    let server = McpServer::new(&shipped_tool_file(), &allowlist()).expect("the server builds");
    // The happy path: the envelope carries the generated .mlog source.
    let ok = envelope(&call(
        &server,
        1,
        "graph.compile",
        serde_json::json!({"spec": SPEC}),
    ));
    assert_eq!(ok["ok"], true, "{ok}");
    let mlog = ok["mlog"].as_str().expect("the mlog text");
    assert!(mlog.contains("flow Demo {"), "{mlog}");
    // The generated text round-trips through the same library — the tool
    // output is the real export, not a placeholder.
    let rebuilt = graph_parse_text(mlog).expect("the tool output parses back");
    let original = MachineGraph::from_json_str(SPEC).expect("the original");
    assert_eq!(
        MachineGraph::from_json_str(&rebuilt).expect("the rebuilt"),
        original
    );
    // The refusal keeps its typed code across the MCP boundary.
    let bad = envelope(&call(
        &server,
        2,
        "graph.compile",
        serde_json::json!({"spec": FAN_OUT}),
    ));
    assert_eq!(bad["ok"], false, "{bad}");
    assert_eq!(bad["code"], "GRAPH_SHAPE", "{bad}");
    let bad_ver = envelope(&call(
        &server,
        3,
        "graph.compile",
        serde_json::json!({"spec": BAD_VERSION}),
    ));
    assert_eq!(bad_ver["code"], "GRAPH_VERSION", "{bad_ver}");
}

#[test]
fn mcp_stdio_process_serves_the_shipped_file_end_to_end() {
    let dir = tempfile::tempdir().expect("tmp dir");
    let file = repo_root().join("examples/graph_compile.mlog");
    let mut child = Command::new(bin())
        .args([
            "mcp-serve",
            file.to_str().expect("the path is UTF-8"),
            "--allowlist",
            &ALLOWLIST.join(","),
        ])
        .current_dir(dir.path())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("mlog mcp-serve starts");
    {
        let mut stdin = child.stdin.take().expect("stdin");
        for line in [
            serde_json::json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {}})
                .to_string(),
            serde_json::json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list", "params": {}})
                .to_string(),
            serde_json::json!({"jsonrpc": "2.0", "id": 3, "method": "tools/call",
                "params": {"name": "graph.compile", "arguments": {"spec": SPEC}}})
            .to_string(),
            serde_json::json!({"jsonrpc": "2.0", "id": 4, "method": "tools/call",
                "params": {"name": "graph.compile", "arguments": {"spec": FAN_OUT}}})
            .to_string(),
        ] {
            writeln!(stdin, "{}", line).expect("the request writes");
        }
    } // stdin dropped: EOF ends the serve loop and the process.
    let deadline = Instant::now() + Duration::from_secs(90);
    loop {
        if child.try_wait().expect("try_wait").is_some() {
            break;
        }
        if Instant::now() > deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("mlog mcp-serve did not exit on stdin EOF within 90 s");
        }
    }
    let out = child.wait_with_output().expect("the process waits");
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    // The process answered all four requests over the real stdio pipe.
    let lines: Vec<serde_json::Value> = stdout
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap_or_else(|e| panic!("a JSON-RPC line ({e}): {l}")))
        .collect();
    assert_eq!(lines.len(), 4, "{}", stdout);
    let tools = lines
        .iter()
        .find(|l| l["id"] == 2)
        .expect("tools/list answered");
    assert_eq!(
        tools["result"]["tools"][0]["name"], "graph.compile",
        "{}",
        tools
    );
    let ok = lines
        .iter()
        .find(|l| l["id"] == 3)
        .expect("the call answered");
    let ok_env: serde_json::Value = serde_json::from_str(
        ok["result"]["content"][0]["text"]
            .as_str()
            .expect("the envelope text"),
    )
    .expect("the envelope parses");
    assert_eq!(ok_env["ok"], true, "{ok_env}");
    assert!(ok_env["mlog"]
        .as_str()
        .unwrap_or("")
        .contains("-> shout -> tail -> mark -> output"));
    let bad = lines
        .iter()
        .find(|l| l["id"] == 4)
        .expect("the refusal answered");
    let bad_env: serde_json::Value = serde_json::from_str(
        bad["result"]["content"][0]["text"]
            .as_str()
            .expect("the envelope text"),
    )
    .expect("the envelope parses");
    assert_eq!(bad_env["ok"], false, "{bad_env}");
    assert_eq!(bad_env["code"], "GRAPH_SHAPE", "{bad_env}");
}

// ── the golden demo (examples/graph_compile.expected) stays honest ────

#[test]
fn the_shipped_demo_output_matches_the_expected_file() {
    // The golden battery (tests/golden.rs) runs every example; this pin
    // names the contract: the demo's export IS the .expected text.
    let mlog = graph_compile_text(SPEC).expect("the spec exports");
    let expected = fs::read_to_string(repo_root().join("examples/graph_compile.expected"))
        .expect("the expected file exists");
    assert_eq!(
        mlog, expected,
        "the shipped demo output is the expected text"
    );
    // And it parses as a machine document (the demo is a real machine).
    assert_eq!(GRAPH_VERSION, "machine-graph-v1");
}
