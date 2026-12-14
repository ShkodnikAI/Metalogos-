// ── Naryad №1108 (MX-009, issue #2312): the cron_add dispatch-target ──
// ── guard — the check-time refusal (ADR-0239, variant (а))            ──
//
// The defect (Kamerton #116, the flagship app, pinned v0.42.0):
// `cron_add(weekly, "tg_weekly_tick")` — a literal prompt name with NO
// declared pattern — registers SILENTLY and then fails
// [CRON_JOB_FAILED] unknown pattern on every tick until a human
// intervenes. The check-time guard refuses that class at the ADR-0009
// point (the same unknown-name check the flow steps carry), with the
// declared boundaries:
//
//   1. a `try`-wrapped registration is the program's DECLARED failure
//      path — the runtime handles the refusal, the check stays silent
//      (the №413 forms stay green unchanged);
//   2. a call doomed on the cron expression itself is not the class —
//      the registration would fail on the expr anyway (the №413 stamps);
//   3. a non-identifier-form literal (free text) and a runtime-known
//      (non-literal) name stay outside the guard — the №418 contract
//      (arity, D1–D6, store, fire decision) is byte-for-byte unchanged;
//   4. the dispatch target may be a builtin — the resolution set is
//      patterns ∪ learnables ∪ builtins (the CronJobSpec contract).
//
// MUTATION CONTRACTS: drop the identifier-form test → the free-text
// test goes red; drop the try boundary → the 413-form test goes red;
// drop the expr scoping → the invalid-expr test goes red; drop the
// resolution set → the declared/builtin tests go red.

fn check_errors(source: &str) -> Vec<String> {
    let result = metalogos::check_program(source).expect("program parses for the check lane");
    result.errors.iter().map(|e| e.message.clone()).collect()
}

#[test]
fn n1108_unguarded_unknown_literal_refuses_at_check() {
    // THE Kamerton mutation: an unguarded registration against a dead
    // target — refused at the check, never silently registered
    let src = r#"
pattern Setup(x: String) -> String {
  let j = cron_add("0 9 * * 1-5", "tg_weekly_tick")
  return j.id
}
flow Main { input: String = "x" -> Setup -> output }
"#;
    let errors = check_errors(src);
    assert!(
        errors
            .iter()
            .any(|m| m.contains("tg_weekly_tick") && m.contains("cron_add")),
        "the guard names the dead target: {:?}",
        errors
    );
    assert!(
        errors.iter().any(|m| m.contains("CRON_JOB_FAILED")),
        "the refusal names the defect class (the every-tick failure): {:?}",
        errors
    );
    assert!(
        errors.iter().any(|m| m.contains("ADR-0239")),
        "the refusal carries the ADR anchor: {:?}",
        errors
    );
}

#[test]
fn n1108_declared_target_is_green() {
    let src = r#"
pattern tg_weekly_tick(x: String) -> String {
  return "weekly digest"
}
pattern Setup(x: String) -> String {
  let j = cron_add("0 9 * * 1-5", "tg_weekly_tick")
  return j.id
}
flow Main { input: String = "x" -> Setup -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("cron_add")),
        "the declared target resolves — no cron_add diagnostic: {:?}",
        errors
    );
}

#[test]
fn n1108_builtin_target_resolves() {
    // the CronJobSpec contract: the target is a builtin OR a pattern
    let src = r#"
pattern Setup(x: String) -> String {
  let j = cron_add("0 9 * * 1-5", "print")
  return j.id
}
flow Main { input: String = "x" -> Setup -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("cron_add")),
        "the builtin target resolves: {:?}",
        errors
    );
}

#[test]
fn n1108_try_wrapped_registration_is_the_declared_failure_path() {
    // the №413 form: the program declares the failure path — the check
    // stays silent, the runtime stamps own the refusal
    let src = r#"
pattern Probe(x: String) -> String {
  let r = try cron_add("0 9 * * 1-5", "some_pattern")
  return r.ok
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("cron_add")),
        "the try-wrapped registration is the declared path: {:?}",
        errors
    );
}

#[test]
fn n1108_invalid_expr_stays_outside_the_guard() {
    // a call doomed on the expression is not the defect class — the
    // runtime refusal (the №413 stamp) owns it
    let src = r#"
pattern Probe(x: String) -> String {
  let j = cron_add("not-a-cron", "never_declared_name")
  return j.id
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("never_declared_name")),
        "the invalid-expr call is the runtime's class: {:?}",
        errors
    );
}

#[test]
fn n1108_free_text_prompt_stays_outside_the_guard() {
    // a non-identifier-form literal is not a dispatch-target name form
    let src = r#"
pattern Probe(x: String) -> String {
  let j = cron_add("0 9 * * 1-5", "Напоминание про стендап")
  return j.id
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("cron_add")),
        "the free-text literal is outside the guard: {:?}",
        errors
    );
}

#[test]
fn n1108_runtime_known_name_stays_outside_the_guard() {
    // a non-literal prompt (the name known only at runtime) — the
    // declared boundary of the check-time variant
    let src = r#"
pattern Probe(x: String) -> String {
  let name = "tg_weekly_tick"
  let j = cron_add("0 9 * * 1-5", name)
  return j.id
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|m| m.contains("cron_add")),
        "the runtime-known name is the declared boundary: {:?}",
        errors
    );
}
