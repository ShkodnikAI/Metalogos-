// ── metalogos-server/tests/naryad_1063_wave_surfaces.rs ───────────────
// Naryad №1063 (MX-003, issue #2213, ADR-0235): the wave runtime is
// reachable from the CLI and from MCP — the two surfaces the naryad
// names. Both run the SAME library the `wave_plan` / `wave_report`
// builtins run; neither keeps wave state of its own.
//
// THE CONTRACTS:
//  (a) CLI `mlog wave plan|report <tickets.json>`: exit 0 = planned,
//      1 = refusal (the loud `[WAVE_*]` reason), 2 = usage, 3 = planned,
//      but PAUSED. An attempt recorded with `--attempt` must land in a
//      carrier (`--out`, or the `--json` plan) — a recorded attempt that
//      is silently lost is the defect the usage rule closes. The carrier
//      is the library's own schema (the next call reads it back).
//  (b) MCP: the SHIPPED tool file (examples/wave_runtime.mlog) publishes
//      `wave.plan` / `wave.attempt` / `wave.report`; the tools answer
//      with the JSON envelope (a refusal keeps its typed code); the
//      allowlist stays fail-closed. Proven twice — on the transport-
//      agnostic core AND end to end through the real `mlog mcp-serve`
//      process over stdio.
//
// MUTATION CONTRACTS:
//  - drop the usage rule in `cmd_wave` → the "attempt without a carrier"
//    tests go red (exit 2 → 0);
//  - drop `wave_exit` → the paused tests go red (exit 3 → 0);
//  - rename a tool method in examples/wave_runtime.mlog → tools/list and
//    the stdio session go red (the shipped file IS the surface);
//  - publish an unlisted tool → the allowlist test goes red.
#![allow(clippy::disallowed_methods)] // the harness spawns the real mlog binary

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use metalogos_server::mcp_server::McpServer;

const WAVE: &str = r#"[
  {"id": "core", "title": "Core", "priority": "P0"},
  {"id": "a", "title": "A", "requires": ["core"], "priority": "P1"},
  {"id": "b", "title": "B", "requires": ["core"], "priority": "P0"},
  {"id": "c", "title": "C", "requires": ["a", "b"]}
]"#;
const CYCLE: &str = r#"[{"id": "a", "requires": ["b"]}, {"id": "b", "requires": ["a"]}]"#;
const OK_CORE: &str =
    r#"{"ticket": "core", "outcome": "ok", "evidence": "PR #1, run 11, merge 41c0de"}"#;
const FAIL_T: &str = r#"{"ticket": "t", "outcome": "fail"}"#;
const NEARLY: &str = r#"[{"id": "t", "attempts": 2, "max_attempts": 3, "status": "doing"}]"#;

const ALLOWLIST: [&str; 3] = ["wave.plan", "wave.attempt", "wave.report"];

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

// ── (a) The CLI surface ────────────────────────────────────────────────

#[test]
fn cli_plan_prints_the_summary_and_exits_zero() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "wave.json", WAVE);
    let (code, out, err) = run(dir.path(), &["wave", "plan", "wave.json"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert_eq!(
        out,
        concat!(
            "verdict: in_progress\n",
            "tickets: 4 — done 0 · doing 0 · open 1 · blocked 3 · paused 0\n",
            "ready:\n",
            "  - core\n",
            "- level 0 (take now): core\n",
            "- level 1 (after the previous level): b (blocked: waiting for core), a (blocked: waiting for core)\n",
            "- level 2 (after the previous level): c (blocked: waiting for a, b)\n",
            "escalations: none\n",
            "violations: none\n",
        ),
        "the summary the CLI prints"
    );
}

#[test]
fn cli_attempt_lands_in_the_carrier_and_feeds_the_next_call() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "wave.json", WAVE);
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "wave.json",
            "--attempt",
            OK_CORE,
            "--out",
            "next.json",
        ],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("done 1 · doing 0 · open 2 · blocked 1"),
        "{}",
        out
    );
    assert!(out.contains("ready:\n  - b\n  - a\n"), "{}", out);
    // The carrier is the library's own schema, not a CLI-private format.
    let text = fs::read_to_string(dir.path().join("next.json")).expect("the carrier is written");
    let document =
        metalogos::waves::WaveDocument::from_json_str(&text).expect("the carrier parses");
    let core = &document.tickets[0];
    assert_eq!(core.id, "core");
    assert_eq!(core.status, metalogos::waves::TicketStatus::Done);
    assert_eq!(
        core.evidence,
        vec!["PR #1, run 11, merge 41c0de".to_string()]
    );
    // The next call reads the carrier back.
    let (code, out, err) = run(dir.path(), &["wave", "plan", "next.json"]);
    assert_eq!(code, 0, "stderr: {err}");
    assert!(out.contains("verdict: in_progress\n"), "{}", out);
    assert!(
        out.contains("done 1 · doing 0 · open 2 · blocked 1"),
        "{}",
        out
    );
    // A refused attempt leaves the carrier untouched (in-place update).
    let before = fs::read_to_string(dir.path().join("next.json")).expect("the carrier");
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "next.json",
            "--attempt",
            r#"{"ticket": "c", "outcome": "ok", "evidence": "PR #9"}"#,
            "--out",
            "next.json",
        ],
    );
    assert_eq!(code, 1, "an attempt on a blocked ticket refuses: {out}");
    assert!(
        err.contains("[WAVE_ATTEMPT] ") && err.contains("is BLOCKED"),
        "{}",
        err
    );
    let after = fs::read_to_string(dir.path().join("next.json")).expect("the carrier");
    assert_eq!(
        before, after,
        "a refused attempt must not rewrite the carrier"
    );
}

#[test]
fn cli_attempt_without_a_carrier_destination_is_a_usage_error() {
    let dir = tempfile::tempdir().expect("tmp dir");
    let path = write(dir.path(), "wave.json", WAVE);
    let before = fs::read_to_string(&path).expect("the document");
    // plan: no --out and no --json.
    let (code, out, err) = run(
        dir.path(),
        &["wave", "plan", "wave.json", "--attempt", OK_CORE],
    );
    assert_eq!(code, 2, "a recorded attempt must land somewhere: {out}");
    assert!(err.contains("--out"), "{}", err);
    // report: no --out.
    let (code, out, err) = run(
        dir.path(),
        &["wave", "report", "wave.json", "--attempt", OK_CORE],
    );
    assert_eq!(code, 2, "{out}");
    assert!(err.contains("--out"), "{}", err);
    assert_eq!(
        fs::read_to_string(&path).unwrap_or_default(),
        before,
        "nothing was written"
    );
    // `--json` IS a destination: the plan carries the updated `tickets`.
    let (code, out, err) = run(
        dir.path(),
        &["wave", "plan", "wave.json", "--attempt", OK_CORE, "--json"],
    );
    assert_eq!(code, 0, "stderr: {err}");
    let plan: serde_json::Value = serde_json::from_str(out.trim()).expect("the plan is JSON");
    assert_eq!(plan["verdict"], "in_progress");
    assert_eq!(plan["tickets"][0]["status"], "done");
    assert_eq!(
        plan["tickets"][0]["evidence"][0],
        "PR #1, run 11, merge 41c0de"
    );
    assert_eq!(plan["ready"], serde_json::json!(["b", "a"]));
}

#[test]
fn cli_plan_json_is_the_whole_plan() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "wave.json", WAVE);
    let (code, out, err) = run(dir.path(), &["wave", "plan", "wave.json", "--json"]);
    assert_eq!(code, 0, "stderr: {err}");
    let plan: serde_json::Value = serde_json::from_str(out.trim()).expect("the plan is JSON");
    assert_eq!(plan["verdict"], "in_progress");
    assert_eq!(
        plan["levels"],
        serde_json::json!([["core"], ["b", "a"], ["c"]])
    );
    assert_eq!(plan["ready"], serde_json::json!(["core"]));
    assert_eq!(
        plan["edges"],
        serde_json::json!(["core -> a", "core -> b", "a -> c", "b -> c"])
    );
    assert_eq!(
        plan["blocked"][0],
        serde_json::json!({"id": "a", "waiting_for": ["core"]})
    );
    assert_eq!(plan["counts"]["total"], 4);
    assert_eq!(plan["counts"]["blocked"], 3);
    assert_eq!(plan["tickets"].as_array().map(Vec::len), Some(4));
    assert!(plan["escalations"].as_array().is_some_and(Vec::is_empty));
}

#[test]
fn cli_cycle_is_the_loud_refusal_on_both_subcommands() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "cycle.json", CYCLE);
    for sub in ["plan", "report"] {
        let (code, out, err) = run(dir.path(), &["wave", sub, "cycle.json"]);
        assert_eq!(code, 1, "{sub}: {out}");
        assert!(
            out.is_empty(),
            "{sub} prints no plan for a refused document: {out}"
        );
        assert!(err.contains("[WAVE_CYCLE] "), "{}: {err}", sub);
        assert!(
            err.contains("a -> b -> a"),
            "{}: the path is named: {err}",
            sub
        );
    }
    // A malformed document and a malformed event refuse the same way.
    write(dir.path(), "bad.json", r#"[{"id": "t", "max_attempt": 9}]"#);
    let (code, _, err) = run(dir.path(), &["wave", "plan", "bad.json"]);
    assert_eq!(code, 1);
    assert!(
        err.contains("[WAVE_CONTRACT] ") && err.contains("max_attempt"),
        "{}",
        err
    );
    write(dir.path(), "t.json", r#"[{"id": "t"}]"#);
    let (code, _, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "t.json",
            "--attempt",
            "not json",
            "--out",
            "o.json",
        ],
    );
    assert_eq!(code, 1);
    assert!(
        err.contains("[WAVE_CONTRACT] ") && err.contains("--attempt is not JSON"),
        "{}",
        err
    );
    assert!(
        !dir.path().join("o.json").exists(),
        "a refused run writes no carrier"
    );
    // A file that cannot be read is the loader's own refusal.
    let (code, _, err) = run(dir.path(), &["wave", "plan", "no-such-file.json"]);
    assert_eq!(code, 1);
    assert!(err.contains("cannot read"), "{}", err);
}

#[test]
fn cli_paused_wave_exits_three_and_keeps_the_pause_in_the_carrier() {
    let dir = tempfile::tempdir().expect("tmp dir");
    // The in-place form: the document file IS the state carrier.
    write(dir.path(), "t.json", NEARLY);
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "t.json",
            "--attempt",
            FAIL_T,
            "--out",
            "t.json",
        ],
    );
    assert_eq!(
        code, 3,
        "planned, but paused — the owner's decision is required: {out}{err}"
    );
    assert!(out.starts_with("verdict: paused\n"), "{}", out);
    assert!(out.contains("paused 1\n"), "{}", out);
    assert!(
        out.contains(
            "escalations:\n  - t — ATTEMPTS_EXHAUSTED (attempts 3/3, budget 0) RAISED NOW — paused; the owner's decision is required: resume with a new ceiling, or re-scope\n"
        ),
        "{}",
        out
    );
    let carrier = fs::read_to_string(dir.path().join("t.json")).expect("the carrier is rewritten");
    assert!(carrier.contains("\"status\": \"paused\""), "{}", carrier);
    assert!(
        carrier.contains("\"pause_reason\": \"ATTEMPTS_EXHAUSTED\""),
        "{}",
        carrier
    );
    // The pause holds: the next attempt on the carrier refuses, the file stays.
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "t.json",
            "--attempt",
            FAIL_T,
            "--out",
            "t.json",
        ],
    );
    assert_eq!(code, 1, "{out}");
    assert!(
        err.contains("[WAVE_ATTEMPT] ") && err.contains("is paused (ATTEMPTS_EXHAUSTED)"),
        "{}",
        err
    );
    assert_eq!(
        fs::read_to_string(dir.path().join("t.json")).unwrap_or_default(),
        carrier
    );
    // The owner's decision reopens it.
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "plan",
            "t.json",
            "--attempt",
            r#"{"ticket": "t", "outcome": "resume", "max_attempts": 5}"#,
            "--out",
            "t.json",
        ],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.contains("verdict: in_progress\n") && out.contains("ready:\n  - t\n"),
        "{}",
        out
    );
}

#[test]
fn cli_report_is_markdown_with_the_named_title() {
    let dir = tempfile::tempdir().expect("tmp dir");
    write(dir.path(), "wave.json", WAVE);
    let (code, out, err) = run(
        dir.path(),
        &["wave", "report", "wave.json", "--name", "ZG-12"],
    );
    assert_eq!(code, 0, "stderr: {err}");
    assert!(
        out.starts_with("# Wave report — ZG-12\n\n**Verdict:** IN PROGRESS\n"),
        "{}",
        out
    );
    assert!(
        out.contains(
            "## Status\n\n| Ticket | Title | Status | Attempts | Budget | Requires | Evidence |\n"
        ),
        "{}",
        out
    );
    assert!(
        out.contains("| core | Core | open | 0/3 | 0 | — | 0 |\n"),
        "{}",
        out
    );
    for section in ["## Order", "## Escalations", "## Evidence", "## Violations"] {
        assert!(
            out.contains(&format!("\n{section}\n\n")),
            "the report lacks {section}:\n{out}"
        );
    }
    // The default title is the wave's own name.
    let (_, out, _) = run(dir.path(), &["wave", "report", "wave.json"]);
    assert!(out.starts_with("# Wave report — wave\n"), "{}", out);
    // A paused wave: the report prints, the exit code says what it waits for.
    write(dir.path(), "t.json", NEARLY);
    let (code, out, err) = run(
        dir.path(),
        &[
            "wave",
            "report",
            "t.json",
            "--attempt",
            FAIL_T,
            "--out",
            "next.json",
        ],
    );
    assert_eq!(code, 3, "{out}{err}");
    assert!(
        out.contains("**Verdict:** PAUSED — 1 escalation(s) outstanding"),
        "{}",
        out
    );
    assert!(
        dir.path().join("next.json").exists(),
        "--out wrote the carrier"
    );
}

// ── (b) The MCP surface: the transport-agnostic core ──────────────────

fn shipped_tool_file() -> Vec<metalogos::ast::Declaration> {
    let source = fs::read_to_string(repo_root().join("examples/wave_runtime.mlog"))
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

#[test]
fn mcp_tools_list_publishes_the_wave_tools_as_pure() {
    let server = McpServer::new(&shipped_tool_file(), &allowlist()).expect("the server builds");
    let resp = server.handle_request("tools/list", &serde_json::json!({}), &serde_json::json!(1));
    let tools = resp["result"]["tools"].as_array().expect("the tools array");
    let mut names: Vec<&str> = tools
        .iter()
        .map(|t| t["name"].as_str().unwrap_or(""))
        .collect();
    names.sort_unstable();
    assert_eq!(names, vec!["wave.attempt", "wave.plan", "wave.report"]);
    // The compiled policy (the №394 form): the wave rows are Pure — the
    // tools call no sink, nothing of theirs is clearance-relevant.
    for tool in tools {
        let policy = &tool["_meta"]["metalogos.dev/policy"];
        assert_eq!(policy["version"], 1, "{policy}");
        let sinks = policy["sink_calls"].as_array().expect("sink_calls");
        assert!(sinks.is_empty(), "{} calls no sink: {policy}", tool["name"]);
        assert_eq!(policy["irreversible"], false, "{policy}");
    }
    // The input schema of each tool is its parameter list.
    let plan = tools
        .iter()
        .find(|t| t["name"] == "wave.plan")
        .expect("wave.plan is listed");
    assert_eq!(
        plan["inputSchema"]["properties"]["tickets"]["type"], "string",
        "{plan}"
    );
}

#[test]
fn mcp_tools_call_plan_attempt_and_report_run_the_builtins() {
    let server = McpServer::new(&shipped_tool_file(), &allowlist()).expect("the server builds");
    // plan: the envelope carries the whole plan.
    let plan = envelope(&call(
        &server,
        1,
        "wave.plan",
        serde_json::json!({"tickets": WAVE}),
    ));
    assert_eq!(plan["ok"], true, "{plan}");
    assert_eq!(plan["plan"]["verdict"], "in_progress");
    assert_eq!(
        plan["plan"]["levels"],
        serde_json::json!([["core"], ["b", "a"], ["c"]])
    );
    assert_eq!(plan["plan"]["ready"], serde_json::json!(["core"]));
    // attempt on the real wave: the carrier is the caller's — the returned
    // tickets feed the next call; the first naryad lands with its evidence.
    let done = envelope(&call(
        &server,
        10,
        "wave.attempt",
        serde_json::json!({"tickets": plan["plan"]["tickets"].to_string(), "attempt": OK_CORE}),
    ));
    assert_eq!(done["ok"], true, "{done}");
    assert_eq!(done["plan"]["verdict"], "in_progress", "{done}");
    assert_eq!(done["plan"]["tickets"][0]["status"], "done", "{done}");
    assert_eq!(
        done["plan"]["ready"],
        serde_json::json!(["b", "a"]),
        "{done}"
    );
    // The three-failure walk over a one-ticket wave: the returned tickets
    // feed every next call, the third failure pauses and raises.
    let first = envelope(&call(
        &server,
        20,
        "wave.plan",
        serde_json::json!({"tickets": r#"[{"id": "t"}]"#}),
    ));
    let mut carrier = first["plan"]["tickets"].clone();
    assert_eq!(carrier[0]["status"], "open", "{carrier}");
    for n in 1..=3 {
        let resp = call(
            &server,
            20 + n,
            "wave.attempt",
            serde_json::json!({"tickets": carrier.to_string(), "attempt": FAIL_T}),
        );
        let value = envelope(&resp);
        assert_eq!(value["ok"], true, "{value}");
        carrier = value["plan"]["tickets"].clone();
        if n < 3 {
            assert_eq!(
                value["plan"]["verdict"], "in_progress",
                "attempt {n}: {value}"
            );
        } else {
            assert_eq!(value["plan"]["verdict"], "paused", "{value}");
            assert_eq!(
                value["plan"]["escalations"][0]["raised_now"], true,
                "{value}"
            );
        }
    }
    // The fourth attempt refuses — the typed code crosses the boundary.
    let refused = envelope(&call(
        &server,
        30,
        "wave.attempt",
        serde_json::json!({"tickets": carrier.to_string(), "attempt": FAIL_T}),
    ));
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(refused["code"], "WAVE_ATTEMPT", "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap_or("")
            .contains("is paused (ATTEMPTS_EXHAUSTED)"),
        "{refused}"
    );
    // report: the Markdown wave report.
    let resp = call(
        &server,
        40,
        "wave.report",
        serde_json::json!({"tickets": WAVE, "name": "ZG-12"}),
    );
    assert_eq!(resp["result"]["isError"], false, "{resp}");
    let text = resp["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(
        text.starts_with("# Wave report — ZG-12\n\n**Verdict:** IN PROGRESS\n"),
        "{text}"
    );
    // A refused document keeps its code instead of a generic tool error.
    let refused = envelope(&call(
        &server,
        50,
        "wave.plan",
        serde_json::json!({"tickets": CYCLE}),
    ));
    assert_eq!(refused["ok"], false, "{refused}");
    assert_eq!(refused["code"], "WAVE_CYCLE", "{refused}");
    assert!(
        refused["message"]
            .as_str()
            .unwrap_or("")
            .contains("a -> b -> a"),
        "{refused}"
    );
    let resp = call(
        &server,
        51,
        "wave.report",
        serde_json::json!({"tickets": CYCLE, "name": "x"}),
    );
    let text = resp["result"]["content"][0]["text"].as_str().unwrap_or("");
    assert!(text.starts_with("# Wave refusal — WAVE_CYCLE\n"), "{text}");
}

#[test]
fn mcp_the_allowlist_stays_fail_closed() {
    let decls = shipped_tool_file();
    assert!(
        McpServer::new(&decls, &[]).is_err(),
        "an empty allowlist refuses"
    );
    // A listed subset: the unlisted tool is refused by the core.
    let server = McpServer::new(&decls, &["wave.plan".to_string()]).expect("the server builds");
    let resp = server.handle_request("tools/list", &serde_json::json!({}), &serde_json::json!(1));
    let tools = resp["result"]["tools"].as_array().expect("the tools array");
    assert_eq!(tools.len(), 1);
    assert_eq!(tools[0]["name"], "wave.plan");
    let denied = call(
        &server,
        2,
        "wave.report",
        serde_json::json!({"tickets": WAVE, "name": "x"}),
    );
    assert_eq!(denied["error"]["code"], -32602, "{denied}");
}

// ── (b) The MCP surface: the real `mlog mcp-serve` process over stdio ──

fn jsonrpc(id: i64, method: &str, params: serde_json::Value) -> String {
    serde_json::json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}).to_string()
}

#[test]
fn mcp_stdio_process_serves_the_shipped_file_end_to_end() {
    let dir = tempfile::tempdir().expect("tmp dir");
    let file = repo_root().join("examples/wave_runtime.mlog");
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
            jsonrpc(1, "initialize", serde_json::json!({})),
            jsonrpc(2, "tools/list", serde_json::json!({})),
            jsonrpc(
                3,
                "tools/call",
                serde_json::json!({"name": "wave.plan", "arguments": {"tickets": WAVE}}),
            ),
            jsonrpc(
                4,
                "tools/call",
                serde_json::json!({"name": "wave.report", "arguments": {"tickets": CYCLE, "name": "x"}}),
            ),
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
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = child.wait_with_output().expect("the output is collected");
    assert_eq!(
        out.status.code(),
        Some(0),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let mut answers: Vec<serde_json::Value> = Vec::new();
    for line in String::from_utf8_lossy(&out.stdout).lines() {
        if line.trim().is_empty() {
            continue;
        }
        answers.push(
            serde_json::from_str(line).unwrap_or_else(|e| panic!("a JSON-RPC line ({e}): {line}")),
        );
    }
    let by_id = |id: i64| {
        answers
            .iter()
            .find(|a| a["id"] == id)
            .unwrap_or_else(|| panic!("the answer to {id} is missing: {answers:?}"))
    };
    assert_eq!(
        by_id(1)["result"]["serverInfo"]["name"],
        "metalogos-mcp-server"
    );
    let listed: Vec<String> = by_id(2)["result"]["tools"]
        .as_array()
        .expect("the tools")
        .iter()
        .map(|t| t["name"].as_str().unwrap_or("").to_string())
        .collect();
    let mut sorted = listed.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, vec!["wave.attempt", "wave.plan", "wave.report"]);
    // The plan over the wire is the plan the core and the CLI produce.
    let text = by_id(3)["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    let plan: serde_json::Value = serde_json::from_str(text).expect("the envelope is JSON");
    assert_eq!(plan["ok"], true);
    assert_eq!(plan["plan"]["verdict"], "in_progress");
    assert_eq!(
        plan["plan"]["levels"],
        serde_json::json!([["core"], ["b", "a"], ["c"]])
    );
    // The refusal keeps its code over the wire too.
    let text = by_id(4)["result"]["content"][0]["text"]
        .as_str()
        .unwrap_or("");
    assert!(text.starts_with("# Wave refusal — WAVE_CYCLE\n"), "{text}");
    // The session wrote nothing into the caller's directory: the wave rows
    // are Pure — the carrier is the caller's, never the server's.
    let leftovers: Vec<String> = fs::read_dir(dir.path())
        .expect("the working directory")
        .map(|e| {
            e.expect("an entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    assert!(
        leftovers.is_empty(),
        "the wave tools write nothing: {leftovers:?}"
    );
}
