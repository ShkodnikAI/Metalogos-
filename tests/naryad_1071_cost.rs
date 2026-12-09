// ── Naryad №1071 (DR-1 wave, issue #2232): the search-call economics
// counter contract ──
//
// The issue's contract tests (задача 3, 1:1): the accumulation and the
// per-session aggregate, the DIGEST-V1 INVARIANT (the canonical trace
// form and the digests of the existing rows do not move when a cost
// event lands — the non-BREAKING line of the issue), the loud refusals
// (fractional calls, a negative cost, an unknown label at readout), and
// the TW/VM parity (the builtins ride the shared registry — the homestead
// rule of the №1069 test).
//
// The trace rows are read through `cost_trace_rows()` (the pub read-only
// view of the append shape).

use metalogos::builtins::dt_cost::cost_trace_rows;
use metalogos::decision_trace::{
    canonical_trace, canonical_trace_digest, DecisionCarrier, DecisionTrace,
};
use std::sync::Mutex;

/// The process-global cost contour is shared — the tests serialize on
/// one lock and use PER-TEST-UNIQUE labels so the aggregates cannot
/// cross-contaminate (the №1069 ENV_LOCK form).
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn run_tw(src: &str) -> String {
    metalogos::run_program(src)
        .expect("TW must run the cost contract")
        .expect("the contract produces an output")
}

fn run_vm(src: &str) -> String {
    let declarations = metalogos::parser::parse(src).expect("the contract must parse");
    let program = metalogos::compiler::Compiler::new()
        .compile(declarations)
        .expect("the contract must compile");
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
        .expect("VM must run the cost contract")
        .expect("the contract produces an output")
}

fn num_to_string(v: metalogos::interpreter::Value, what: &str) -> f64 {
    match v {
        metalogos::interpreter::Value::Float(f) => f,
        other => panic!("{what} must be a number, got {}", other.type_name()),
    }
}

fn contract(label: &str, calls: &str, unit: &str) -> String {
    format!(
        r#"
pattern Cost(x: String) -> String {{
  let rec = dt_cost("{label}", {calls}, {unit})
  let t = dt_cost_total("{label}")
  let rec_total = to_string(json_get(rec, "total"))
  let agg_total = to_string(json_get(t, "total"))
  return rec_total + "|" + agg_total
}}
flow Main {{
  input: String = "go"
  -> Cost
  -> output
}}
"#
    )
}

// ── 1. Accumulation and the per-session aggregate ─────────────────────

#[test]
fn n1071_accumulation_and_aggregate_tw() {
    let _env = lock_env();
    let label = "n1071-acc-web.search";
    // Two events: 5 × 2 and 7 × 3 → the totals 10 and 21, the aggregate
    // calls 12, the total 31. WHOLE numbers: the contract is the
    // arithmetic, not the f64 formatting of fractional cents.
    let first = run_tw(&contract(label, "5", "2"));
    assert_eq!(
        first, "10|10",
        "the returned record and the aggregate agree"
    );
    let second = run_tw(&contract(label, "7", "3"));
    assert_eq!(second, "21|31", "the aggregate ACCUMULATES over the events");
}

#[test]
fn n1071_aggregate_vm_parity() {
    let _env = lock_env();
    // The cost contour is PER-SESSION and shared by the process — the
    // TW and the VM runs use DISTINCT labels so neither run's aggregate
    // absorbs the other's event. Each run sees exactly its own event.
    let vm_src = contract("n1071-parity-vm.env.search", "4", "0.25");
    let vm = run_vm(&vm_src);
    let tw = run_tw(&contract("n1071-parity-tw.env.search", "4", "0.25"));
    assert_eq!(vm, "1|1", "the VM run sees its own event only");
    assert_eq!(tw, "1|1", "the TW run sees its own event only");
    assert_eq!(
        tw, vm,
        "the cost builtins ride the shared registry — the parity is by construction"
    );
}

// ── 2. The digest-v1 invariant (the non-BREAKING line of the issue) ───

#[test]
fn n1071_digest_v1_invariant() {
    let _env = lock_env();
    // A frozen v1 row: its digest is a pure function of its fields.
    let frozen = DecisionTrace::new(
        "invoke_db_execute_with_grant",
        DecisionCarrier::Local,
        &["a".repeat(64)],
        "",
        "",
        "",
        &[],
        &[],
        &[],
        &["b".repeat(64)],
        1_764_000_000,
    )
    .expect("the frozen row must construct");
    let digest_before = canonical_trace_digest(&frozen);
    let canon_before = canonical_trace(&frozen);

    // Land a cost event.
    let _ = run_tw(&contract("n1071-invariant-live.cost", "3", "0.5"));

    // The v1 schema version did not move, the canonical form did not
    // grow a field, and the frozen row's digest re-derives EXACTLY.
    assert_eq!(
        metalogos::decision_trace::DECISION_TRACE_SCHEMA_VERSION,
        1,
        "cost rides as its own row — the canonical form v1 is not bumped"
    );
    let digest_after = canonical_trace_digest(&frozen);
    assert_eq!(
        digest_before, digest_after,
        "the frozen row's digest is untouched by the cost event"
    );
    assert_eq!(
        canon_before,
        canonical_trace(&frozen),
        "the canonical serialization is untouched"
    );
    assert!(
        !canon_before.contains("cost"),
        "the v1 canonical form knows no cost field"
    );
}

#[test]
fn n1071_cost_rows_are_digest_only() {
    let _env = lock_env();
    let before = cost_trace_rows().len();
    let _ = run_tw(&contract("n1071-digest-rows.trace.cost", "2", "1.5"));
    let rows = cost_trace_rows();
    assert!(rows.len() > before, "dt_cost must append its trace row");
    let row = &rows[rows.len() - 1];
    assert_eq!(
        row.decision, "cost",
        "the cost event rides as its own decision row"
    );
    assert_eq!(row.carrier, DecisionCarrier::Local, "no model is consumed");
    assert_eq!(
        row.inputs.len(),
        3,
        "the label, the call count and the unit cost ride as digests"
    );
    assert_eq!(row.outputs.len(), 1, "the total digest is the row's output");
    for d in row.inputs.iter().chain(row.outputs.iter()) {
        assert_eq!(
            d.len(),
            64,
            "trace digests are SHA-256 hex, never raw payloads"
        );
    }
}

// ── 3. The loud refusals ──────────────────────────────────────────────

#[test]
fn n1071_fractional_calls_are_loud() {
    let _env = lock_env();
    let src = contract("n1071-fractional.calls", "2.5", "0.1");
    let err = metalogos::run_program(&src)
        .expect_err("a fractional call count is not a cost event — loud refusal");
    assert!(err.contains("whole number of calls"), "{}", err);
}

#[test]
fn n1071_negative_cost_is_loud() {
    let _env = lock_env();
    let src = contract("n1071-negative.calls", "3", "-0.5");
    let err = metalogos::run_program(&src)
        .expect_err("a negative unit cost is a loud refusal, not a negative ledger");
    assert!(err.contains("non-negative"), "{}", err);
}

#[test]
fn n1071_unknown_label_total_is_loud() {
    let _env = lock_env();
    let src = r#"
pattern Cost(x: String) -> String {
  let t = dt_cost_total("n1071-never-written-label")
  return json_get(t, "total")
}
flow Main {
  input: String = "go"
  -> Cost
  -> output
}
"#;
    let err = metalogos::run_program(src)
        .expect_err("a total for a label never written refuses loudly — never a silent zero");
    assert!(err.contains("DT_COST_UNKNOWN_LABEL"), "{}", err);
}

#[test]
fn n1071_empty_label_is_loud() {
    let _env = lock_env();
    let src = contract("", "1", "1.0");
    let err = metalogos::run_program(&src)
        .expect_err("an empty label is a loud refusal — a cost event names what was paid for");
    assert!(err.contains("the label is empty"), "{}", err);
}

// ── 4. The readout fields ─────────────────────────────────────────────

#[test]
fn n1071_total_fields_are_complete() {
    let _env = lock_env();
    let src = r#"
pattern Cost(x: String) -> String {
  let _ = dt_cost("n1071-fields-live.cost", 10, 4)
  let t = dt_cost_total("n1071-fields-live.cost")
  return to_string(json_get(t, "calls")) + "/" + to_string(json_get(t, "events")) + "/" + to_string(json_get(t, "total"))
}
flow Main {
  input: String = "go"
  -> Cost
  -> output
}
"#;
    let out = run_tw(src);
    assert_eq!(
        out, "10/1/40",
        "the aggregate carries the call count, the event count and the total"
    );
    // The float formatting of the language is its own surface — the
    // assertion above pins the CONTRACT fields, not the formatting.
    let _ = num_to_string(metalogos::interpreter::Value::Float(1.0), "unused seam");
}
