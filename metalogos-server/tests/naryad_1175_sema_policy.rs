// ── metalogos-server/tests/naryad_1175_sema_policy.rs ────────────────
// №1175 (issue #2496, волна W-I): the pins of the native sema-policy
// CLI surface (ADR-0248 §2.4, docs/spec/refusal-policy.md v0.1) — the
// REAL binary seam (`CARGO_BIN_EXE_mlog`, the on-demand build): the
// golden policy evaluates to the CANONICAL spec report byte-for-byte,
// every fail-closed defect refuses LOUDLY naming the violated norm's
// SPEC SECTION, and the expect mismatch is the loud step refusal — the
// SILENT PASS is the test's red (the №1170 mutation posture).
#![allow(clippy::disallowed_methods)]

use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

// The spec's own canonical example (docs/spec/refusal-policy.md
// §The policy document — the same bytes the CI job drives).
const GOLDEN: &str = "{\"requests\":[{\"expect\":\"deny\",\"expect_code\":\"SECRET_EGRESS_NETWORK\",\"name\":\"egress-join\",\"op\":\"join\",\"reasons\":[\"SECRET_EGRESS_NETWORK\",\"PII_EGRESS_NETWORK\"]},{\"name\":\"empty-is-allow\",\"op\":\"verdict\",\"reasons\":[]},{\"expect\":\"deny\",\"expect_code\":\"HTML_INJECTION\",\"name\":\"sink-meet\",\"op\":\"meet\",\"reasons\":[\"SINK_CLEARANCE\",\"HTML_INJECTION\"]}]}";

// The spec's canonical report (§The canonical serialization) — the
// cross-consumer byte-identity oracle of №1176/№1178.
const EXPECTED_REPORT: &str = "{\"aggregate\":{\"code\":\"SECRET_EGRESS_NETWORK\",\"verdict\":\"deny\"},\"format\":\"refusal-policy-v1\",\"rows\":[{\"code\":\"SECRET_EGRESS_NETWORK\",\"expect\":\"deny\",\"expect_code\":\"SECRET_EGRESS_NETWORK\",\"name\":\"egress-join\",\"ok\":true,\"op\":\"join\",\"reasons\":[\"SECRET_EGRESS_NETWORK\",\"PII_EGRESS_NETWORK\"],\"verdict\":\"deny\"},{\"code\":null,\"expect\":null,\"expect_code\":null,\"name\":\"empty-is-allow\",\"ok\":true,\"op\":\"verdict\",\"reasons\":[],\"verdict\":\"allow\"},{\"code\":\"HTML_INJECTION\",\"expect\":\"deny\",\"expect_code\":\"HTML_INJECTION\",\"name\":\"sink-meet\",\"ok\":true,\"op\":\"meet\",\"reasons\":[\"SINK_CLEARANCE\",\"HTML_INJECTION\"],\"verdict\":\"deny\"}]}";

static SEQ: AtomicUsize = AtomicUsize::new(0);

/// Write the policy bytes to a per-call temp file and drive the REAL
/// binary (`mlog sema policy <file> --json`). Returns (exit code,
/// stdout, stderr).
fn run_sema_json(policy: &str) -> (Option<i32>, Vec<u8>, Vec<u8>) {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("n1175-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("policy.json");
    std::fs::write(&path, policy).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_mlog"))
        .args(["sema", "policy"])
        .arg(&path)
        .arg("--json")
        .output()
        .expect("the mlog binary runs");
    let _ = std::fs::remove_dir_all(&dir);
    (out.status.code(), out.stdout, out.stderr)
}

#[test]
fn the_golden_policy_evaluates_to_the_canonical_spec_report() {
    let (code, stdout, stderr) = run_sema_json(GOLDEN);
    assert_eq!(
        code,
        Some(0),
        "the golden policy exits 0 — stderr: {stderr:?}"
    );
    let got = String::from_utf8(stdout).expect("stdout is UTF-8");
    assert_eq!(
        got.trim_end(),
        EXPECTED_REPORT,
        "the report is NOT the canonical spec form (ADR-0248 §2.2 — the \
         byte-identity oracle of №1176/№1178)"
    );
}

#[test]
fn an_unknown_vocabulary_word_refuses_naming_the_frozen_section() {
    let policy = r#"{"requests":[{"op":"join","reasons":["NOT_A_WORD"]}]}"#;
    let (code, stdout, stderr) = run_sema_json(policy);
    assert_eq!(
        code,
        Some(1),
        "the fail-closed table refuses — stdout: {stdout:?}"
    );
    let err = String::from_utf8_lossy(&stderr);
    assert!(
        err.contains("the frozen vocabulary"),
        "the refusal names the frozen-vocabulary section — stderr: {err}"
    );
    assert!(err.contains("NOT_A_WORD"), "the refusal carries the word");
}

#[test]
fn malformed_json_refuses_naming_the_document_section() {
    let (code, stdout, stderr) = run_sema_json("not json at all");
    assert_eq!(code, Some(1), "malformed JSON refuses");
    assert!(
        stdout.is_empty(),
        "no report on a refusal — stdout: {stdout:?}"
    );
    let err = String::from_utf8_lossy(&stderr);
    assert!(
        err.contains("§The policy document (format v1)"),
        "the refusal names the violated norm's spec section — stderr: {err}"
    );
}

#[test]
fn an_extra_top_level_field_refuses() {
    let policy = r#"{"requests":[{"op":"verdict","reasons":["SINK_CLEARANCE"]}],"extra":1}"#;
    let (code, _stdout, stderr) = run_sema_json(policy);
    assert_eq!(code, Some(1), "the closed document object refuses");
    let err = String::from_utf8_lossy(&stderr);
    assert!(err.contains("§The policy document"), "stderr: {err}");
}

#[test]
fn an_unknown_op_refuses() {
    let policy = r#"{"requests":[{"op":"explode","reasons":[]}]}"#;
    let (code, _stdout, stderr) = run_sema_json(policy);
    assert_eq!(code, Some(1), "the closed op set refuses");
    let err = String::from_utf8_lossy(&stderr);
    assert!(err.contains("join|meet|verdict"), "stderr: {err}");
}

#[test]
fn a_request_key_beyond_the_closed_five_refuses() {
    let policy = r#"{"requests":[{"op":"verdict","reasons":["SINK_CLEARANCE"],"bogus":1}]}"#;
    let (code, _stdout, stderr) = run_sema_json(policy);
    assert_eq!(code, Some(1), "the closed request object refuses");
    let err = String::from_utf8_lossy(&stderr);
    assert!(err.contains("beyond the closed five"), "stderr: {err}");
}

#[test]
fn an_empty_requests_array_refuses() {
    let policy = r#"{"requests":[]}"#;
    let (code, _stdout, stderr) = run_sema_json(policy);
    assert_eq!(code, Some(1), "the empty document refuses (the №856 form)");
    let err = String::from_utf8_lossy(&stderr);
    assert!(err.contains("carries no requests"), "stderr: {err}");
}

#[test]
fn an_expect_mismatch_is_the_loud_step_refusal() {
    // The row expects `allow`, the kernel denies — the run FAILS with
    // exit 1 while the canonical report still rides stdout (the №856
    // semantics verbatim, now normative: the mismatch is loud).
    let policy = r#"{"requests":[{"expect":"allow","name":"mismatched","op":"verdict","reasons":["SINK_CLEARANCE"]}]}"#;
    let (code, stdout, stderr) = run_sema_json(policy);
    assert_eq!(code, Some(1), "the expect mismatch refuses the step");
    let out = String::from_utf8(stdout).expect("stdout is UTF-8");
    assert!(
        out.contains("\"ok\":false") && out.contains("\"name\":\"mismatched\""),
        "the report carries the failing row — stdout: {out}"
    );
    let err = String::from_utf8_lossy(&stderr);
    assert!(
        err.contains("the expect contract failed"),
        "the loud refusal names the expect contract — stderr: {err}"
    );
}

#[test]
fn an_unreadable_file_refuses() {
    let out = Command::new(env!("CARGO_BIN_EXE_mlog"))
        .args(["sema", "policy", "/nonexistent/n1175/policy.json", "--json"])
        .output()
        .expect("the mlog binary runs");
    assert_eq!(out.status.code(), Some(1), "the unreadable file refuses");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(err.contains("not readable"), "stderr: {err}");
}

#[test]
fn the_usage_error_is_exit_two() {
    // The №856 form: exit 2 on a usage error (the missing <file> arg).
    let out = Command::new(env!("CARGO_BIN_EXE_mlog"))
        .args(["sema", "policy"])
        .output()
        .expect("the mlog binary runs");
    assert_eq!(out.status.code(), Some(2), "the usage error exits 2");
}

#[test]
fn the_aggregate_join_rides_the_algebra_not_a_local_ranking() {
    // The two denying rows carry codes 5 and 11 (the №392 ranks); the
    // aggregate code is the algebra's join = the MORE severe (rank 5).
    // The golden pin above already byte-pins it; this probe asserts the
    // aggregate fields separately so a drift is named precisely.
    let (code, stdout, _stderr) = run_sema_json(GOLDEN);
    assert_eq!(code, Some(0));
    let out = String::from_utf8(stdout).expect("stdout is UTF-8");
    let agg = out
        .split("\"aggregate\":")
        .nth(1)
        .and_then(|rest| rest.split("\"rows\"").next())
        .unwrap_or_default()
        .to_string();
    assert!(
        agg.contains("\"code\":\"SECRET_EGRESS_NETWORK\"") && agg.contains("\"verdict\":\"deny\""),
        "the aggregate is the algebra's join over the denying codes — got: {agg}"
    );
}

#[test]
fn the_sema_policy_cli_job_is_live_wired_in_blocking_ci() {
    // The №857 SEMA_EXTERNAL candidate (г) counts the CLI ONLY while its
    // live blocking-CI wiring holds (the №735 form: the fact rides its
    // checker). This leg pins the job structure — removing the job, the
    // golden leg or the negative probes turns it red.
    let ci = std::fs::read_to_string(
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("..")
            .join(".github")
            .join("workflows")
            .join("ci.yml"),
    )
    .expect(".github/workflows/ci.yml readable");
    assert!(
        ci.contains("sema-policy-cli:") && ci.contains("sema-policy-cli (blocking)"),
        "the sema-policy-cli job is missing from ci.yml (the №1175 wiring)"
    );
    for needle in [
        "mlog sema policy /tmp/golden-policy.json --json",
        "diff -u /tmp/report-expected.json /tmp/report-cli.json",
        "the frozen vocabulary",
        "§The policy document (format v1)",
        "the expect contract (ADR-0248 §2.3) refuses the step",
    ] {
        assert!(
            ci.contains(needle),
            "the sema-policy-cli job lost its leg «{needle}» — the №1175 pins"
        );
    }
}
