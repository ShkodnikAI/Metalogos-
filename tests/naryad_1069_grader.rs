// ── Naryad №1069 (DR-1 wave, issue #2230): the grader-verifiers contract ──
//
// The issue's contract tests (задача 5, 1:1): the exact grader's noise
// normalization (case / whitespace / numeric equivalence) and determinism,
// the rubric grader over the DETERMINISTIC mock lane (no network) and the
// loud fault path, the TW/VM parity (the homestead rule — the builtins ride
// the shared registry, the VM dispatches through the same table), and the
// decision-trace rows (decision = "grade", digests, the carrier split).
//
// The trace rows are read through `grade_trace_rows()` (the pub read-only
// view of the append shape) — the same shape the decision-trace-verify
// contour consumes.

use metalogos::builtins::grade::grade_trace_rows;
use metalogos::decision_trace::DecisionCarrier;
use std::sync::Mutex;

/// The env mutations (METALOGOS_MOCK_LLM, the fault injection) are
/// process-global — the tests serialize on one lock (the №269 form).
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

struct MockEnv;
impl MockEnv {
    fn set() -> Self {
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        MockEnv
    }
}
impl Drop for MockEnv {
    fn drop(&mut self) {
        std::env::remove_var("METALOGOS_MOCK_LLM");
        std::env::remove_var("METALOGOS_MOCK_LLM_FAULT");
    }
}

const EXACT_CONTRACT: &str = r#"
pattern Grade(x: String) -> String {
  let v = grade_exact(x, "12")
  return json_get(v, "reason")
}
flow Main {
  input: String = "GIVEN"
  -> Grade
  -> output<public, untrusted>
}
"#;

const RUBRIC_CONTRACT: &str = r#"
pattern Grade(x: String) -> String {
  let v = grade_rubric(x, ["The answer names the exact number", "The answer carries no units"])
  return json_get(v, "reason")
}
flow Main {
  input: String = "GIVEN"
  -> Grade
  -> output<public, untrusted>
}
"#;

fn run_tw(src: &str) -> String {
    metalogos::run_program(src)
        .expect("TW must run the grader contract")
        .expect("the contract produces an output")
}

fn run_vm(src: &str) -> String {
    let declarations = metalogos::parser::parse(src).expect("the contract must parse");
    let program = metalogos::compiler::Compiler::new()
        .compile(declarations)
        .expect("the contract must compile");
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
        .expect("VM must run the grader contract")
        .expect("the contract produces an output")
}

const EXACT_MATCH_REASON: &str =
    "exact match after normalization (case, whitespace, numeric value)";

// ── 1. The exact grader: the noise normalization ─────────────────────

#[test]
fn n1069_exact_numeric_equivalence_tw() {
    let _env = lock_env();
    let out = run_tw(&EXACT_CONTRACT.replace("GIVEN", " 12.0 "));
    assert_eq!(out, EXACT_MATCH_REASON);
}

#[test]
fn n1069_exact_case_and_whitespace_tw() {
    let _env = lock_env();
    // Case folds and the whitespace runs collapse — "  12" vs "12" matches.
    let out = run_tw(&EXACT_CONTRACT.replace("GIVEN", "  12 "));
    assert_eq!(out, EXACT_MATCH_REASON);
    // A TEXT pair (no numeric path): the whitespace RUNS must collapse —
    // the double space is normalized noise, not a different answer.
    let src = r#"
pattern Grade(x: String) -> String {
  let v = grade_exact(x, "hello world")
  return json_get(v, "reason")
}
flow Main {
  input: String = "GIVEN"
  -> Grade
  -> output<public, untrusted>
}
"#;
    let out = run_tw(&src.replace("GIVEN", "hello  world"));
    assert_eq!(
        out, EXACT_MATCH_REASON,
        "the whitespace runs collapse in a text pair"
    );
}

#[test]
fn n1069_exact_negative_is_named_tw() {
    let _env = lock_env();
    let out = run_tw(&EXACT_CONTRACT.replace("GIVEN", "13"));
    assert!(out.starts_with("no match after normalization"), "{}", out);
}

#[test]
fn n1069_exact_text_not_numeric_tw() {
    let _env = lock_env();
    // "abc" is not a number — no numeric comparison path is taken.
    let out = run_tw(&EXACT_CONTRACT.replace("GIVEN", "abc"));
    assert!(out.starts_with("no match after normalization"), "{}", out);
}

#[test]
fn n1069_exact_deterministic_tw() {
    let _env = lock_env();
    let first = run_tw(&EXACT_CONTRACT.replace("GIVEN", "12.0"));
    let second = run_tw(&EXACT_CONTRACT.replace("GIVEN", "12.0"));
    assert_eq!(
        first, second,
        "the exact grader must be bit-for-bit deterministic"
    );
}

// ── 2. The rubric grader: the mock lane and the loud fault ───────────

#[test]
fn n1069_rubric_mock_tw() {
    let _env = lock_env();
    let _mock = MockEnv::set();
    // The deterministic schema mock answers {pass: true, score: 1.0, reason: "reason"}
    // (the schema-derived instance) — the verdict must arrive as a Struct the
    // flow reads through json_get without any free-text scraping.
    let out = run_tw(&RUBRIC_CONTRACT.replace("GIVEN", "The exact number is 12"));
    assert_eq!(out, "reason");
}

#[test]
fn n1069_rubric_vm_parity() {
    let _env = lock_env();
    let _mock = MockEnv::set();
    let src = RUBRIC_CONTRACT.replace("GIVEN", "The exact number is 12");
    let tw = run_tw(&src);
    let vm = run_vm(&src);
    assert_eq!(
        tw, vm,
        "the builtins ride the shared registry — the parity is by construction"
    );
}

#[test]
fn n1069_exact_vm_parity() {
    let _env = lock_env();
    let src = EXACT_CONTRACT.replace("GIVEN", " 12.0 ");
    let tw = run_tw(&src);
    let vm = run_vm(&src);
    assert_eq!(tw, vm);
}

#[test]
fn n1069_rubric_unconfigured_provider_is_loud() {
    let _env = lock_env();
    // No mock and no provider: the schema verdict lane propagates the
    // transport refusal UNTOUCHED (№898) — grade_rubric never answers a
    // silent false when the judge cannot be reached.
    let err = metalogos::run_program(&RUBRIC_CONTRACT.replace("GIVEN", "x"))
        .expect_err("an unconfigured provider must refuse LOUDLY — never a silent false");
    assert!(err.contains("LLM is not configured"), "{}", err);
}

#[test]
fn n1069_rubric_type_errors_are_loud() {
    let _env = lock_env();

    let string_rubric = r#"
pattern Grade(x: String) -> String {
  let v = grade_rubric(x, "a single string is not a rubric")
  return json_get(v, "reason")
}
flow Main {
  input: String = "x"
  -> Grade
  -> output<public, untrusted>
}
"#;
    let err =
        metalogos::run_program(string_rubric).expect_err("a String rubric is a loud type refusal");
    assert!(err.contains("expected List as rubric"), "{}", err);

    let empty_rubric = r#"
pattern Grade(x: String) -> String {
  let v = grade_rubric(x, [])
  return json_get(v, "reason")
}
flow Main {
  input: String = "x"
  -> Grade
  -> output<public, untrusted>
}
"#;
    let err = metalogos::run_program(empty_rubric).expect_err("an empty rubric is not a grade");
    assert!(err.contains("the rubric is empty"), "{}", err);
}

// ── 3. The decision-trace contour ─────────────────────────────────────

#[test]
fn n1069_trace_rows_recorded_with_digests() {
    let _env = lock_env();
    let before = grade_trace_rows().len();
    // The payloads are unique for THIS test: the №892 duplicate rule makes
    // the same-grade-same-second a log construction error, and the shared
    // static log must not silently absorb an identical row twice.
    let _ = run_tw(&EXACT_CONTRACT.replace("GIVEN", "trace-local-12.0"));
    let _mock = MockEnv::set();
    let _ = run_tw(&RUBRIC_CONTRACT.replace("GIVEN", "trace-rubric-the exact number is 12"));
    let rows = grade_trace_rows();
    assert!(
        rows.len() >= before + 2,
        "both graders must append trace rows"
    );

    let local = rows[before].clone();
    assert_eq!(local.decision, "grade");
    assert_eq!(local.carrier, DecisionCarrier::Local);
    assert_eq!(
        local.inputs.len(),
        2,
        "the exact grader digests given and expected"
    );
    assert_eq!(
        local.outputs.len(),
        1,
        "the verdict digest is the row's output"
    );
    for d in local.inputs.iter().chain(local.outputs.iter()) {
        assert_eq!(
            d.len(),
            64,
            "trace digests are SHA-256 hex, never raw payloads"
        );
    }

    let language = rows[before + 1].clone();
    assert_eq!(language.decision, "grade");
    assert_eq!(language.carrier, DecisionCarrier::Language);
    assert!(
        !language.model_version.is_empty(),
        "the Language carrier must carry the version line (№879)"
    );
    assert_eq!(language.inputs.len(), 2);
}
