// Naryad #475 (issue #723): the fs_gate ratchet (clippy disallowed-methods)
// targets PRODUCTION I/O paths. This test file exercises the REAL filesystem
// for fixtures and assertions by design — the allow is scoped to this file.
#![allow(clippy::disallowed_methods)]

// ── Naryad №1164 (issue #2470, волна W-G — G2, P1): the incident-report
// producer ─────────────────────────────────────────────────────────────
//
// The surfaces of ADR-0246 §2.4 over the ONE library assembly routine
// (src/incident_report.rs — the kernel legs live in its mod kernel_tests):
//
//   1. the builtin `ledger_incident_report(path, opts?)` on BOTH lanes
//      (the №1072/№825 convention: ONE implementation, both engines
//      intercept before the registry) — the live-contour assembly is
//      byte-identical across TW and VM, and the artifact re-verifies
//      (the consumer's pin recheck);
//   2. the fail-closed negative legs on BOTH lanes: the closed opts
//      dictionary refuses an unknown field loudly (№1060/№284), a
//      contradicting anchor pin refuses (the runbook §3 form), the
//      sandbox escape stays a loud [SANDBOX_VIOLATION];
//   3. the CLI `--json` verdict contract (the №415 posture): the
//      machine verdict carries {ok, records, traces, head_hash,
//      key_id, report_digest} on success and {ok:false, fault} on the
//      refusal — the offline producer over an EXPORTED chain file;
//   4. the byte-identity pin of the OFFLINE double build over the same
//      chain file (the wave DoD evidence form).
//
// The runtime ledger is process-global (the consent-ledger template) —
// the live-contour legs assert the seeded decision_trace rows are IN
// the report, never absolute counts (the №393 posture).

use metalogos::decision_trace::{record_trace, DecisionCarrier, DecisionTrace};
use metalogos::incident_report::{
    build_incident_report, verify_incident_report, IncidentReportVerdict,
};
use metalogos::ledger::{build_chain, records_to_jsonl};
use std::path::{Path, PathBuf};

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

fn run_tw(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source.trim(), base_dir.to_path_buf())
}

fn run_vm(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source.trim()).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(base_dir.to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The lane-runner type — the TW/VM parity harness form (№748/№874).
type LaneRunner = fn(&str, &Path) -> Result<Option<String>, String>;

fn runners() -> [(&'static str, LaneRunner); 2] {
    [("tw", run_tw), ("vm", run_vm)]
}

/// Seed ONE decision_trace row into the live ledger contour (the №892
/// consumption API — the journal of the decision is a Ledger row keyed
/// by the trace digest, never a parallel store).
fn seed_trace(decision: &str) {
    let t = DecisionTrace::new(
        decision,
        DecisionCarrier::Local,
        &["a".repeat(64)],
        "",
        "",
        "",
        &[],
        &[],
        &[],
        &["b".repeat(64)],
        1_700_000_010,
    )
    .expect("the seeded trace is constructible");
    record_trace("n1164-e2e", "decision-trace", &t);
}

fn sandbox_dir(tag: &str) -> PathBuf {
    let rel = format!("target/n1164-{}", tag);
    let abs = Path::new(MANIFEST).join(&rel);
    let _ = std::fs::remove_dir_all(&abs);
    std::fs::create_dir_all(&abs).expect("sandbox dir");
    abs
}

// ── 1. The builtin on BOTH lanes — the live-contour assembly ──────────

#[test]
#[serial_test::serial]
fn n1164_builtin_on_both_lanes_byte_identical_and_reverifiable() {
    seed_trace("n1164.tw.vm@incident");
    seed_trace("n1164.tw.vm@incident");
    seed_trace("n1164.tw.vm@incident");
    let dir = sandbox_dir("lanes");
    let script = r#"
pattern R(_p: String) -> String {
  let p = ledger_incident_report("report.txt")
  return "BUILT:" + p
}
flow Main { input: String = "x" -> R -> output }
"#;

    let mut saved: Option<String> = None;
    for (name, run) in runners() {
        let out = run(script, &dir)
            .unwrap_or_else(|e| panic!("ledger_incident_report runs on {}: {}", name, e));
        let out = out.as_deref().unwrap_or_default().trim_end();
        assert!(
            out.starts_with("BUILT:"),
            "the report builds on {} (the FILE EGRESS returns the safe path): {:?}",
            name,
            out
        );
        let built_path = out
            .strip_prefix("BUILT:")
            .expect("the safe path rides BUILT:");
        let bytes = std::fs::read_to_string(built_path).unwrap_or_else(|e| {
            panic!(
                "the report file {} exists after {}: {}",
                built_path, name, e
            )
        });
        verify_incident_report(&bytes)
            .unwrap_or_else(|e| panic!("the {} artifact re-verifies: {}", name, e));
        // The seeded decision_trace rows are IN the report's trace
        // section (the chain's own rows, never a parallel store).
        assert!(
            bytes.contains("---BEGIN TRACE ROWS---"),
            "the trace section is present on {}",
            name
        );
        match &saved {
            None => saved = Some(bytes),
            Some(prev) => assert_eq!(
                &bytes, prev,
                "the TW and VM assemblies are byte-identical (the ONE routine, both engines)"
            ),
        }
        // The tree stays clean: the sandboxed write resolved beside the
        // test's CWD — remove the artifact after the assertion.
        let _ = std::fs::remove_file(built_path);
    }
}

// ── 2. The fail-closed negative legs on BOTH lanes ────────────────────

#[test]
#[serial_test::serial]
fn n1164_fail_closed_legs_on_both_lanes() {
    seed_trace("n1164.neg@incident");
    let dir = sandbox_dir("neg");

    // (a) the closed opts dictionary: an unknown field refuses LOUDLY
    // (the №1060/№284 form) — the same refusal bytes on both lanes.
    let bad_opts = r#"
pattern R(_p: String) -> String {
  let p = ledger_incident_report("r.txt", {anchor_heads: "x"})
  return p
}
flow Main { input: String = "x" -> R -> output }
"#;
    for (name, run) in runners() {
        let e = run(bad_opts, &dir).expect_err("the unknown opts field refuses");
        assert!(
            e.contains("unknown opts field") && e.contains("anchor_heads"),
            "{}: the closed dictionary refuses loudly: {}",
            name,
            e
        );
    }

    // (b) a contradicting anchor pin: the out-of-band head that does
    // not match the chain refuses (the verify fault rides verbatim).
    let bad_anchor = r#"
pattern R(_p: String) -> String {
  let p = ledger_incident_report("r.txt", {anchor_head: "aa1111bb1111cc1111dd1111ee1111ff1111aa1111bb1111cc1111dd1111ff00"})
  return p
}
flow Main { input: String = "x" -> R -> output }
"#;
    for (name, run) in runners() {
        let e = run(bad_anchor, &dir).expect_err("the contradicting anchor refuses");
        assert!(
            e.contains("head anchor"),
            "{}: the anchor contradiction is a fault: {}",
            name,
            e
        );
    }

    // (c) the sandbox escape stays a loud [SANDBOX_VIOLATION] (the
    // №475 egress facade form).
    let escape = r#"
pattern R(_p: String) -> String {
  let p = ledger_incident_report("../escaped-report.txt")
  return p
}
flow Main { input: String = "x" -> R -> output }
"#;
    for (name, run) in runners() {
        let e = run(escape, &dir).expect_err("the escape refuses");
        assert!(
            e.contains("SANDBOX_VIOLATION"),
            "{}: the escape names the class: {}",
            name,
            e
        );
    }
}

// ── 3. The CLI --json verdict contract + the offline double build ─────

#[test]
fn n1164_offline_cli_contract_and_double_build() {
    // A chain WITH trace rows (the build_chain fixture — the №393/№415
    // form), exported to a file exactly as ledger_export would.
    let chain = records_to_jsonl(&build_chain(&[
        ("ledger.rotate", "n1164", "cli"),
        ("decision_trace", "n1164", "cli"),
        ("irreversible.db_execute", "n1164", "cli"),
        ("decision_trace", "n1164", "cli"),
    ]));
    let dir = sandbox_dir("cli");
    let chain_path = dir.join("chain.jsonl");
    std::fs::write(&chain_path, chain.as_bytes()).expect("chain exported");

    // The OFFLINE double build over the SAME file: byte-identical (the
    // determinism contract — the wave DoD evidence).
    let head = build_incident_report(&chain, None, None).expect("build one");
    let second = build_incident_report(&chain, None, None).expect("build two");
    assert_eq!(
        head.report, second.report,
        "two builds over the same inputs are byte-identical"
    );
    assert_eq!(head.records, 4);
    assert_eq!(head.traces, 2);
    verify_incident_report(&head.report).expect("the artifact re-verifies");
    std::fs::write(dir.join("report.jsonl"), head.report.as_bytes()).expect("report written");

    // The CLI --json success verdict carries the machine facts (the
    // №415 posture — the SAME facts the human line prints).
    let v = IncidentReportVerdict::from_ok(&head);
    let j = serde_json::to_string(&v).expect("the verdict serializes");
    for needle in [
        "\"ok\":true",
        "\"records\":4",
        "\"traces\":2",
        "\"report_digest\":\"",
        &format!("\"head_hash\":\"{}\"", head.head_hash),
        &format!("\"key_id\":\"{}\"", head.key_id),
    ] {
        assert!(j.contains(needle), "JSON verdict misses {}: {}", needle, j);
    }

    // The CLI --json fault verdict: the offline producer over an empty
    // chain refuses loudly and names the fault.
    let e = build_incident_report("", None, None).expect_err("the empty chain refuses");
    let f = IncidentReportVerdict::from_fault(&e);
    let fj = serde_json::to_string(&f).expect("the fault verdict serializes");
    assert!(fj.contains("\"ok\":false"), "JSON fault: {}", fj);
    assert!(
        fj.contains("\"fault\":\""),
        "the fault rides the JSON: {}",
        fj
    );

    // The anchor-pinned offline build: the correct head pin passes, the
    // contradicting one refuses (the runbook §3 form). The key pin is
    // the EXTERNAL SIGNER anchor — the chain's own pubkey (the №415
    // `expect_key` contract), read off the parsed chain.
    let parsed = metalogos::ledger::records_from_jsonl(&chain).expect("the chain parses");
    let signer_pubkey = parsed[0].pubkey.clone();
    let pinned = build_incident_report(&chain, Some(&head.head_hash), Some(&signer_pubkey))
        .expect("the correct pins pass");
    assert_eq!(pinned.report_digest, head.report_digest);
    assert!(
        !pinned.report.contains("anchor_expect_head: -"),
        "the pinned artifact carries the pins"
    );
    let wrong = build_incident_report(&chain, Some(&"e".repeat(64)), None)
        .expect_err("the wrong head pin refuses");
    assert!(
        wrong.contains("head anchor"),
        "the fault names it: {}",
        wrong
    );
}
