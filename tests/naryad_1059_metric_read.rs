// ── tests/naryad_1059_metric_read.rs ─────────────────────────────────
// Naryad №1059 (ZG-2, issue #2207, P1, [std][telemetry][security]):
// the metric READ seam — `metric_get(name)` / `metric_list()`, the
// reserved `internal` word, and the telemetry constant-name rule
// ([TELEMETRY_NAME_TAINT]).
//
// The contracts pinned here:
// 1. the READ: `metric_get` returns the four-field aggregate Struct
//    (count/sum/min/max), an unknown name returns Unit (the kv_get
//    form — absence is a VALUE, not an error); `metric_list` lists the
//    names of THIS process sorted; both backends agree on the INVARIANT
//    facts (the registry is process-global and accumulates across the
//    lanes in one process — the №1036 honest semantics — so the numeric
//    reads are pinned through the registry deltas around each run, and
//    the program-level parity rides the lane-invariant booleans).
// 2. the RESERVED WORD: the metric-read value carries the user word
//    `internal` — a public sink refuses it ([CLEARANCE] internal ->
//    respond) unless the program's №1032 row explicitly releases it
//    (`requires internal`); the derived-decision form
//    (`if seen.count > 5`) never carries the word outward.
// 3. the NAME RULE: the name argument of the journal-writing telemetry
//    builtins must be a literal or a public value — the concat of an
//    `area`-labeled id into the name refuses at COMPILE
//    ([TELEMETRY_NAME_TAINT]) and at RUNTIME (the VM twin; the static
//    gate off — the №952 form). The integrity axis stays ungated (the
//    №951 lane reasoning).
//
// SERIAL DISCIPLINE: every registry-touching assertion lives in ONE
// #[test] run in a fixed order (the №1036 convention); the name-taint
// and release pins are separate tests — they share no registry names
// with the serial test (unique `n1059_*` prefixes per test).

use std::path::Path;
use std::sync::Mutex;

use metalogos::interpreter::values::Value;

/// The process-ambient facts (the metric registry, the USER_POLICY
/// matrix) are process-global — the tests of this file serialize on
/// this lock (the №1036 serial discipline; the parallel installs of
/// the other tests' programs would race the release rows away).
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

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

/// The compile gate: the static semantic check (the mlog check entry —
/// the SAME analysis the VM compile runs; used directly here so the
/// TW-side refusal pins do not need a bytecode roundtrip). The errors
/// ride the AnalysisResult (Ok with errors = REFUSED).
fn static_check(source: &str) -> Result<(), String> {
    let result = metalogos::check_program(source)?;
    if result.errors.is_empty() {
        Ok(())
    } else {
        Err(result
            .errors
            .iter()
            .map(|e| e.message.clone())
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

/// The №952 harness form: the static gate OFF (the loud env), the
/// RUNTIME value-label lane stays ON — the runtime refusals are
/// observable on programs the static lane refuses.
fn seed_gate_off() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
}

fn unset_gate_off() {
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

fn snap(name: &str) -> Option<metalogos::builtins::telemetry::Metric> {
    metalogos::builtins::telemetry::metric_snapshot(name)
}

// ── 1. the READ seam — the impl pins + the program parity, serial ───
#[test]
fn n1059_read_seam_serial() {
    let _serial = serial();
    // (a) the IMPL pins: the aggregate fields, the Unit absence, the
    // sorted listing — the direct Rust-level pins (the №187 convention
    // for the Value shapes; Value carries no PartialEq). The histogram
    // name is HISTOGRAM-ONLY: a counter-created entry keeps the honest
    // zero bounds (min=0) — the counter name pins that shape separately.
    let sv = |s: &str| Value::String(s.to_string());
    let _ = metalogos::builtins::telemetry::metric_counter_impl(&[
        sv("n1059_serial_hit"),
        Value::Float(1.0),
    ])
    .expect("counter runs");
    let _ = metalogos::builtins::telemetry::metric_histogram_impl(&[
        sv("n1059_serial_hist"),
        Value::Float(7.5),
    ])
    .expect("histogram runs");
    let agg = metalogos::builtins::telemetry::metric_get_impl(&[sv("n1059_serial_hist")])
        .expect("get runs");
    match agg {
        Value::Struct { fields: got, .. } => {
            let f = |k: &str, expect: f64| match got.get(k) {
                Some(Value::Float(v)) => assert!(
                    (v - expect).abs() < 1e-9,
                    "{k} = {v}, expected {expect}"
                ),
                Some(other) => panic!("expected Float {k}, got {}", other.type_name()),
                None => panic!("missing field {k}"),
            };
            f("count", 1.0);
            f("sum", 7.5);
            f("min", 7.5);
            f("max", 7.5);
        }
        other => panic!("expected the Metric Struct, got {}", other.type_name()),
    }
    // The counter-created entry: the honest zeros of the №1036 registry
    // (min=max=0.0 until a histogram observation arrives — documented in
    // metric_get_impl).
    let hit = metalogos::builtins::telemetry::metric_get_impl(&[sv("n1059_serial_hit")])
        .expect("get runs");
    match hit {
        Value::Struct { fields: got, .. } => {
            let f = |k: &str, expect: f64| match got.get(k) {
                Some(Value::Float(v)) => assert!(
                    (v - expect).abs() < 1e-9,
                    "{k} = {v}, expected {expect}"
                ),
                Some(other) => panic!("expected Float {k}, got {}", other.type_name()),
                None => panic!("missing field {k}"),
            };
            f("count", 1.0);
            f("sum", 1.0);
            f("min", 0.0);
            f("max", 0.0);
        }
        other => panic!("expected the Metric Struct, got {}", other.type_name()),
    }
    let absent = metalogos::builtins::telemetry::metric_get_impl(&[sv("n1059_no_such_metric")])
        .expect("the absence read is not an error");
    assert!(
        matches!(absent, Value::Unit),
        "the unknown name reads Unit, got {}",
        absent.type_name()
    );
    let listed = metalogos::builtins::telemetry::metric_list_impl(&[]).expect("list runs");
    match listed {
        Value::List(items) => {
            let names: Vec<&str> = items
                .iter()
                .map(|v| match v {
                    Value::String(s) => s.as_str(),
                    other => panic!("expected String names, got {}", other.type_name()),
                })
                .collect();
            // The BTreeMap keeps the registry sorted — the deterministic
            // listing (the dashboards' contract).
            let mut sorted = names.clone();
            sorted.sort();
            assert_eq!(names, sorted, "the listing is sorted");
            assert!(
                names.contains(&"n1059_serial_hit"),
                "this test's name is listed: {names:?}"
            );
            assert!(
                !names.iter().any(|n| n.contains("n1059_no_such_metric")),
                "the never-written name is not listed"
            );
        }
        other => panic!("expected the List, got {}", other.type_name()),
    }

    // (b) the PROGRAM-level parity: the lane-invariant facts only — the
    // bounds on the histogram-only name (7.5 both runs — the invariant),
    // the positivity, the listing membership. The counter's exact count
    // is pinned through the registry deltas around each run.
    let before = snap("n1059_serial_hit").map(|m| m.count).unwrap_or(0);
    // The derived strings CARRY the word (the contagion rides the join —
    // the conservative choice: booleans derived from an internal value
    // can encode it). The dashboard form prints through the explicit
    // release row; the release-free route is the BRANCH form (pinned in
    // n1059_internal_word_gates_the_public_sink (c)).
    let src = r#"
policy {
  sink print requires internal;
}
pattern Body(_t: String) -> String {
  let _c = metric_counter("n1059_serial_hit")
  let _h = metric_histogram("n1059_serial_hist", 7.5)
  let seen = metric_get("n1059_serial_hist")
  let names = metric_list()
  return "ok=" + str(seen.min > 0)
       + "/" + str(seen.max >= seen.min) + "/listed=" + str(len(names) > 0)
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let tw = tw_out(src).expect("TW read runs");
    let mid = snap("n1059_serial_hit").map(|m| m.count).unwrap_or(0);
    let vm = vm_out(src).expect("VM read runs");
    let after = snap("n1059_serial_hit").map(|m| m.count).unwrap_or(0);
    // Each lane added EXACTLY one counter observation: the deltas prove
    // the read seam rode the real registry.
    assert_eq!(mid - before, 1, "the TW run added exactly 1");
    assert_eq!(after - mid, 1, "the VM run added exactly 1");
    assert_eq!(
        tw, vm,
        "TW and VM agree on the lane-invariant read facts: {tw} vs {vm}"
    );
    assert_eq!(tw, "ok=true/true/listed=true", "the read facts: {tw}");
}

// ── 2. the RESERVED WORD: the value refuses the public sink ─────────
// (a) the negative: `respond(metric_get(...))` — the compile refusal
//     names the [CLEARANCE] verdict with the release recipe;
// (b) the release: the explicit №1032 row (`requires internal`) lets
//     the SAME flow compile and run — the golden DoD form;
// (c) the derived decision: `if seen.count > 5` decides internally,
//     only the public verdict flows — the release-free route.
#[test]
fn n1059_internal_word_gates_the_public_sink() {
    let _serial = serial();
    let negative = r#"
pattern Body(_t: String) -> String {
  let _c = metric_counter("n1059_gate_hits")
  let seen = metric_get("n1059_gate_hits")
  return respond(seen.count)
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let err = static_check(negative).expect_err("the internal value refuses respond");
    assert!(
        err.contains("[CLEARANCE]") && err.contains("internal") && err.contains("respond"),
        "the refusal names the verdict and the release route: {err}"
    );

    let released = r#"
policy {
  sink respond requires internal;
}
pattern Body(_t: String) -> String {
  let _c = metric_counter("n1059_gate_hits")
  let seen = metric_get("n1059_gate_hits")
  return respond(seen.count)
}
flow Main { input: String = "x" -> Body -> output }
"#;
    // The release row works WITHOUT a `label internal` declaration —
    // the reserved word is always in scope (the №1059 vocabulary
    // exemption).
    static_check(released).expect("the explicit release row lets the flow compile");

    let derived = r#"
pattern Body(_t: String) -> String {
  metric_counter("n1059_gate_hits")
  let seen = metric_get("n1059_gate_hits")
  if seen.count > 0 {
    return "seen"
  }
  return "fresh"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    static_check(derived).expect("the derived-decision form compiles clean");
    let vm = vm_out(derived).expect("the derived form runs");
    assert_eq!(vm, "seen", "the counter this test wrote is visible: {vm}");
    let tw = tw_out(derived).expect("the derived form runs on TW");
    assert_eq!(tw, "seen", "the TW lane sees the same aggregate");
}

// ── 3. the NAME RULE: the leak channel closes ────────────────────────
// (a) the leak-corpus negative n1059_metric_name_taint: the `area`
//     label joins into the name — the compile refusal;
// (b) the RUNTIME twin: the static gate off, the VM refuses with the
//     SAME [TELEMETRY_NAME_TAINT] code;
// (c) the literal and the public-computed names pass (the positive).
#[test]
fn n1059_metric_name_taint() {
    let _serial = serial();
    let leak = r#"
label area
pattern SpotViewed(grid_id: String<public, area>) -> String {
  let _w = metric_counter("spot.view." + grid_id, 1)
  return "ok"
}
flow Main { input: String = "x" -> SpotViewed -> output }
"#;
    let err = static_check(leak).expect_err("the area-join into the name refuses");
    assert!(
        err.contains("[TELEMETRY_NAME_TAINT]"),
        "the refusal carries the loud code: {err}"
    );

    // The runtime twin: the same program, the static gate off, the VM
    // dispatch refuses before the builtin runs.
    seed_gate_off();
    let vm = vm_out(leak);
    unset_gate_off();
    let err = vm.expect_err("the VM twin refuses the tainted name");
    assert!(
        err.contains("[TELEMETRY_NAME_TAINT]"),
        "the runtime refusal carries the same code: {err}"
    );

    // The positive: the literal name and the PUBLIC-computed name pass
    // the rule (the integrity axis stays ungated — the №951 reasoning).
    let ok = r#"
pattern PublicView(kind: String<public, untrusted>) -> String {
  let _a = metric_counter("spot.view.public", 1)
  let _b = metric_counter("spot.view." + kind, 1)
  let _s = trace_span("spot.view.span")
  return "ok"
}
flow Main { input: String = "x" -> PublicView -> output }
"#;
    static_check(ok).expect("the literal and the public-computed names pass");
}

// ── 4. the log/trace names are covered by the same rule ─────────────
// The ticket names log_*/metric_*/trace_span together — the log MESSAGE
// and the span name ride the same journal verbatim.
#[test]
fn n1059_log_and_span_names_obey_the_rule() {
    let _serial = serial();
    let leak = r#"
label pii
pattern LogIt(user_tag: String<public, pii>) -> String {
  log_info("login: " + user_tag)
  trace_span("span." + user_tag)
  return "ok"
}
flow Main { input: String = "x" -> LogIt -> output }
"#;
    let err = static_check(leak).expect_err("the pii-join into the log name refuses");
    assert!(
        err.contains("[TELEMETRY_NAME_TAINT]"),
        "the log/span name rule carries the same code: {err}"
    );
}

// ── 5. the tw/vm parity of the RELEASED dashboard program ───────────
// The listing rides to the OUTPUT TERMINATOR (print) through an
// explicit release row — the same №1032 form, pinned at the flow edge.
// No counts (the registry accumulates), only the membership facts.
#[test]
fn n1059_metric_list_program_parity() {
    let _serial = serial();
    let src = r#"
policy {
  sink print requires internal;
}
pattern Body(_t: String) -> String {
  metric_counter("n1059_list_beta")
  metric_counter("n1059_list_alpha")
  let names = metric_list()
  return join(names, "|")
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let vm = vm_out(src).expect("VM list runs");
    let tw = tw_out(src).expect("TW list runs");
    // Both lanes agree on the listing membership (the sorted join; the
    // exact string differs only by the OTHER names this process
    // accumulated — both outputs contain this test's two names).
    assert!(
        vm.contains("n1059_list_alpha") && vm.contains("n1059_list_beta"),
        "the VM listing contains this test's names: {vm}"
    );
    assert!(
        tw.contains("n1059_list_alpha") && tw.contains("n1059_list_beta"),
        "the TW listing contains this test's names: {tw}"
    );
    // The relative order of the two names is the sorted one on BOTH
    // lanes (the BTreeMap contract).
    let order_ok = |s: &str| {
        let (a, b) = (
            s.find("n1059_list_alpha"),
            s.find("n1059_list_beta"),
        );
        match (a, b) {
            (Some(a), Some(b)) => a < b,
            _ => false,
        }
    };
    assert!(order_ok(&tw) && order_ok(&vm), "the sorted order on both lanes");
}
