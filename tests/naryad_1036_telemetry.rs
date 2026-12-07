// ── tests/naryad_1036_telemetry.rs ──────────────────────────────────────
// Наряд №1036 (ZG-5, gh#2141, P1, [std][telemetry][hygiene]): the
// observability surface — log_info/log_warn/log_error(msg, fields?),
// metric_counter(name, delta?), metric_histogram(name, value),
// trace_span(name, fields?).
//
// The lane contract (the wave's core claim): observability must not carry
// confidential data — the labeled values refuse at COMPILE ([CLEARANCE] for
// the №1032 user rows, the fixed private-egress for Secret/private), the
// UNTRUSTED integrity passes (logging request data is the primary use), and
// there is NO implicit redact. The golden runs GREEN on both backends (the
// TW interpreter and the VM — the twin parity).
//
// SERIAL DISCIPLINE: the process metric registry is process-global — the
// aggregate assertions run in ONE serial test in a fixed order.

use std::path::Path;

fn parse_decls(source: &str) -> Vec<metalogos::ast::Declaration> {
    metalogos::parser::parse(source).expect("parse")
}

fn tw_out(source: &str) -> Result<String, String> {
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp
        .run(parse_decls(source))
        .map(|o| o.unwrap_or_default().trim_end().to_string())
}

fn vm_out(source: &str) -> Result<String, String> {
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(parse_decls(source))?;
    metalogos::run_bytecode(program).map(|o| o.unwrap_or_default().trim_end().to_string())
}

const GOLDEN: &str = r#"
pattern Body(input: String) -> Float {
  log_info("auth ok", {user: "u1", lane: "password"})
  let total = metric_counter("n1036_auth_events")
  metric_histogram("n1036_latency_ms", 42.0)
  metric_histogram("n1036_latency_ms", 58.5)
  trace_span("auth", {user: "u1"})
  log_error("cache miss", {key: "profile:u1"})
  return total
}
flow Main { input: String = "" -> Body -> output }
"#;

fn n1036_golden_tw_and_vm_parity() {
    let before = metalogos::builtins::telemetry::metric_snapshot("n1036_auth_events")
        .map(|m| m.sum)
        .unwrap_or(0.0);
    let tw = tw_out(GOLDEN).expect("TW golden runs green");
    assert_eq!(
        tw, "1",
        "the counter read-back after one increment; got: {tw}"
    );
    let after_tw = metalogos::builtins::telemetry::metric_snapshot("n1036_auth_events")
        .map(|m| m.sum)
        .unwrap_or(0.0);
    assert!(
        (after_tw - before - 1.0).abs() < 1e-9,
        "the TW run added exactly 1"
    );
    // The VM twin runs the SAME program in the SAME process — the metric
    // registry is process-global (the honest semantics: the aggregates
    // accumulate across lanes), so the read-back continues.
    let vm = vm_out(GOLDEN).expect("VM golden runs green");
    assert_eq!(
        vm, "2",
        "the VM twin continues the process aggregate; got: {vm}"
    );
    let after_vm = metalogos::builtins::telemetry::metric_snapshot("n1036_auth_events")
        .map(|m| m.sum)
        .unwrap_or(0.0);
    assert!(
        (after_vm - after_tw - 1.0).abs() < 1e-9,
        "the VM run added exactly 1"
    );
}

fn n1036_metric_aggregates_process_registry() {
    // The process registry keeps the honest aggregates (the test seam; the
    // language surface stays write-only per the wave — ADR-0228 §5).
    // The golden ran TW+VM above (the serial order is not guaranteed across
    // tests — warm it here AGAIN and assert the DELTA over the snapshot).
    let _ = tw_out(GOLDEN).expect("warm the aggregates");
    let m = metalogos::builtins::telemetry::metric_snapshot("n1036_latency_ms")
        .expect("the histogram aggregate exists");
    assert_eq!(m.count % 2, 0, "the observations come in lane pairs");
    assert!(m.count >= 2, "at least the warm-up pair; got: {}", m.count);
    // Every observation is 42.0 or 58.5 — the sum/count ratio and the
    // bounds stay pinned regardless of how many pairs ran.
    assert!(
        m.min >= 42.0 - 1e-9 && m.max <= 58.5 + 1e-9,
        "min/max bounds; got {}..{}",
        m.min,
        m.max
    );
    let per = m.sum / m.count as f64;
    assert!(
        (42.0..=58.5).contains(&per),
        "the mean of the 42/58.5 pairs; got: {per}"
    );
}

fn n1036_counter_delta_and_total() {
    let src = r#"
pattern Body(input: String) -> Float {
  let a = metric_counter("n1036_delta", 10.0)
  let b = metric_counter("n1036_delta", 2.5)
  return a + b
}
flow Main { input: String = "" -> Body -> output }
"#;
    let out = tw_out(src).expect("runs green");
    // 10 + 12.5 — the returns are the running totals.
    let v: f64 = out.trim().parse().expect("the numeric read-back");
    assert!((v - 22.5).abs() < 1e-9, "got: {v}");
}

fn n1036_negative_exact_geo_user_row_refuses_compile() {
    // The n50 corpus contract: the exact_geo-labeled field under the
    // `policy { sink log_info denies exact_geo; }` row refuses at compile —
    // [CLEARANCE] (№1032) on the "log" sink kind (ADR-0228 §2). The static
    // walk covers the lane on BOTH backends (the shared compile check).
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/examples/leak/n50_log_exact_geo.mlog"
    ));
    let err = metalogos::compile_program(source).unwrap_err();
    assert!(
        err.contains("USER_CLEARANCE") || err.contains("CLEARANCE"),
        "expected the [CLEARANCE] refusal, got: {}",
        err.lines().next().unwrap_or("")
    );
}

fn n1036_negative_secret_field_refuses_without_policy() {
    // The FIXED lane: a Secret/private value in the log fields refuses with
    // NO policy rows at all — the confidentiality gate is structural
    // (the wave: observability must not carry secrets; NO implicit redact).
    let source = r#"
pattern Body(input: String) -> String {
  log_info("boot", {token: env("N1036_TOKEN")})
  return "x"
}
"#;
    let err = metalogos::compile_program(source).unwrap_err();
    assert!(
        err.contains("SINK_CLEARANCE") || err.contains("SECRET") || err.contains("private-egress"),
        "expected the structural confidentiality refusal, got: {}",
        err.lines().next().unwrap_or("")
    );
}

fn n1036_untrusted_integrity_passes_the_log_lane() {
    // The №951 delivery reasoning: the UNTRUSTED values PASS — logging the
    // request data is the lane's primary use. The compile-level proof: the
    // UserInput-tainted source (xml_parse — the source_return_label family)
    // feeding log_info compiles CLEAN on the "log" sink kind; only the
    // CONFIDENTIALITY axis gates the lane. The runtime twin rides the same
    // source_label family (the n49 machinery pins the runtime behavior).
    let src = r#"
pattern Body(input: String) -> String {
  let raw = xml_parse("<r>hi</r>")
  log_info("request", {body: raw})
  return "logged"
}
"#;
    metalogos::compile_program(src).expect("the untrusted field passes the log lane");
}

fn n1036_wrong_field_shape_refuses_loudly() {
    // The fields argument is a Struct or nothing — the lane does not guess
    // shapes (the implicit-coercion refusal, ADR-0228 §2).
    let src = r#"
pattern Body(input: String) -> String {
  log_info("x", "not-a-struct")
  return "x"
}
flow Main { input: String = "" -> Body -> output }
"#;
    let err = tw_out(src).expect_err("TW refuses the wrong field shape");
    assert!(err.contains("TELEMETRY_ARG"), "got: {err}");
    let err_vm = vm_out(src).expect_err("VM refuses the wrong field shape");
    assert!(err_vm.contains("TELEMETRY_ARG"), "got: {err_vm}");
}

// ── №1059 (ZG-2, issue #2207, ADR-0233): the metric READ seam joins the
// surface — the write-then-read round trip stays green on both backends.
// The reserved-word (`internal`) and the constant-name
// ([TELEMETRY_NAME_TAINT]) contracts live in
// tests/naryad_1059_metric_read.rs.
fn n1036_metric_read_seam_tw_and_vm() {
    // The derived string carries the reserved word (the join contagion) —
    // the dashboard prints through the explicit release row (the №1059
    // contract; the release-free route is the branch form — see
    // naryad_1059_metric_read.rs).
    let src = r#"
policy {
  sink print requires internal;
}
pattern Body(_t: String) -> String {
  metric_histogram("n1036_read_seam", 21.5)
  let seen = metric_get("n1036_read_seam")
  let names = metric_list()
  return "bounds=" + str(seen.max >= seen.min) + "/named=" + str(len(names) > 0)
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let tw = tw_out(src).expect("TW read seam runs");
    let vm = vm_out(src).expect("VM read seam runs");
    assert_eq!(tw, vm, "the read seam parity");
    assert_eq!(
        tw, "bounds=true/named=true",
        "the invariant read facts: {tw}"
    );
}

// ── THE SERIAL ORCHESTRATOR ──────────────────────────────────────────────
// The process metric registry is process-global (ADR-0228 §4): the whole
// file runs as ONE serial test (the №1032 test file's discipline) — the
// ordered scenario, no cross-test interference.
#[test]
fn n1036_serial_all_scenarios() {
    n1036_golden_tw_and_vm_parity();
    n1036_metric_aggregates_process_registry();
    n1036_counter_delta_and_total();
    n1036_negative_exact_geo_user_row_refuses_compile();
    n1036_negative_secret_field_refuses_without_policy();
    n1036_untrusted_integrity_passes_the_log_lane();
    n1036_wrong_field_shape_refuses_loudly();
    n1036_metric_read_seam_tw_and_vm();
}
