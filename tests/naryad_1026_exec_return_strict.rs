// ── tests/naryad_1026_exec_return_strict.rs ──────────────────────────
// №1026 (issue #2128, пакет M1-6, внешний аудит «Проба» 28.11.2026 —
// факт 1) — THE DEDUPLICATION VERDICT, pinned as regression tests.
//
// The audit's fact 1 («the exec/exec_argv return is not a taint
// source; exec_argv → respond passes check cleanly») reproduced ONLY
// on the release binary v0.40.1 (BUILD-INFO commit 245fe99) — the code
// BEFORE №978. The SAME 18.11 audit produced №978 (issue #1987,
// finding C, landed 19.11 as fed08665): the external-sink-return table
// (sink_receipt::EXTERNAL_RETURN_NAMES) includes exec and exec_argv,
// and their return is pinned `public, untrusted` on ALL FOUR lanes
// (the static expr_label walk, the TW value-label line, the VM builtin
// result, the interproc summaries) — the (а)-equivalent DEFAULT the
// audit asked for, landed one day after the 18.11 run. The 28.11
// dispatcher verification (main 5634a03) missed it: on main the
// audit's own probe does NOT pass — it refuses.
//
// These tests pin the dedup verdict on main: the audit's probe
// refuses, the whole exec → file chain (the №1025 tie-in) refuses,
// and the arg side stays untouched (the naryad's ban). The strict
// option (б) is moot under the marking default (a flag that re-marks
// an already-marked return); the option (а) dispatch is likewise
// moot — it landed with №978.
#![allow(clippy::disallowed_methods)]

use metalogos::audit::audit_category_a;

fn findings_for(src: &str) -> Vec<(String, String)> {
    let decls = metalogos::parser::parse(src.trim()).expect("parses");
    audit_category_a(&decls, "")
        .into_iter()
        .map(|f| (f.check_id.to_string(), f.message))
        .collect()
}

/// The audit's headline probe (the exec return into a public channel)
/// REFUSES on main — the fact 1 does not reproduce: №978 marks the
/// return `public, untrusted` on every lane.
#[test]
fn n1026_dedup_exec_return_into_respond_refuses() {
    let src = r#"
pattern P(d: String) -> String {
  let raw = exec("echo evidence-from-engine")
  respond("200 OK", raw)
  return "sent"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = findings_for(src);
    let hit = fs
        .iter()
        .find(|(id, _)| id == "HTML_INJECTION")
        .expect("the exec return must refuse in a public channel (№978 already closed this)");
    let (_, msg) = hit;
    assert!(msg.contains("respond"), "msg: {}", msg);
    assert!(
        msg.contains("public, untrusted"),
        "the exec return carries the UserInput projection: {}",
        msg
    );
    assert!(
        msg.contains("untrusted-egress"),
        "the integrity threshold name the lanes fail: {}",
        msg
    );
}

/// The exec → file chain (the audit's p15 tie-in with №1025) refuses
/// with the durable-store class — the two naryads compose.
#[test]
fn n1026_dedup_exec_return_into_file_refuses() {
    let src = r#"
pattern P(d: String) -> String {
  let raw = exec("echo CANARY-p15-exec-stdout")
  write_file("probe-tmp/n1026_out.txt", raw)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = findings_for(src);
    assert!(
        fs.iter().any(|(id, _)| id == "TAINT_PERSISTENCE"),
        "the exec → write_file chain refuses (the №1025 file gate consumes the №978 source)"
    );
}

/// The audit's exact reproduction shape (exec_argv) refuses too.
#[test]
fn n1026_dedup_exec_argv_return_refuses() {
    let src = r#"
pattern P(d: String) -> String {
  let raw = exec_argv("/bin/echo", ["evidence-from-engine"])
  respond("200 OK", raw)
  return "sent"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = findings_for(src);
    assert!(
        fs.iter().any(|(id, _)| id == "HTML_INJECTION"),
        "exec_argv is in the same №978 table: {:?}",
        fs.iter().map(|(id, _)| id).collect::<Vec<_>>()
    );
}

/// The arg side is untouched (the ban): the untrusted decision data
/// into exec keeps its UNTRUSTED_EXEC_DECISION class.
#[test]
fn n1026_dedup_arg_side_gates_untouched() {
    let src = r#"
pattern P(d: String) -> String {
  let cmd = http_get("http://127.0.0.1:9/")
  let _ = exec(cmd)
  return "ran"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = findings_for(src);
    assert!(
        fs.iter().any(|(id, _)| id == "UNTRUSTED_EXEC_DECISION"),
        "the arg-side gate keeps its class"
    );
}

/// The №978 table carries BOTH spellings the audit named.
#[test]
fn n1026_dedup_table_names_pinned() {
    for name in ["exec", "exec_argv"] {
        assert!(
            metalogos::sink_receipt::EXTERNAL_RETURN_NAMES.contains(&name),
            "the №978 table carries {} (the dedup fact)",
            name
        );
    }
    assert!(metalogos::sink_receipt::external_sink_return("exec"));
    assert!(metalogos::sink_receipt::external_sink_return("exec_argv"));
}
