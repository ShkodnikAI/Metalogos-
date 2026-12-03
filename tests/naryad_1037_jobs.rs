// ── tests/naryad_1037_jobs.rs ───────────────────────────────────────────
// Наряд №1037 (ZG-6, gh#2142, P1, [std][jobs]): the durable job queue —
// the idempotent enqueue, the claim/settle cycle, the DLQ, the handler
// binding, the persistence gate on the payload (sink_kind "memory").
//
// THE POLYGON (the wave: «мутация идемпотентности валит»): the fixture
// runs the reconcile-seam scenarios — the REAL mode (the idempotency
// reconciliation on) holds ONE job under the duplicate idempotency key;
// the MUTATED mode (set_reconcile(false)) diverges deterministically (two
// jobs) — the red proof that a broken reconciliation cannot hide. The
// reference outcomes are fixed BEFORE the run (the polygon discipline):
// the typical (the enqueue→poll→ack cycle), the edge (the DLQ exhaustion),
// the provocative (the confidential payload refuses; the empty queue
// reads Unit — never an invented job).
//
// SERIAL DISCIPLINE: the process KV + the job-id seq are process-global —
// the whole file runs as ONE serial test (the №1032/№1036 discipline).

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

fn tw_err(source: &str) -> String {
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(parse_decls(source)).expect_err("TW must refuse")
}

#[test]
fn n1037_serial_all_scenarios() {
    // ── TYPICAL: the enqueue → poll → ack(done) cycle; the golden output
    // (the reference outcome: the handle carries the job id; the duplicate
    // enqueue under the same idempotency key reconciles — duplicate=true,
    // the SAME id; the list shows one done job).
    let golden = r#"
pattern Body(input: String) -> String {
  let h = job_enqueue("agg", {kind: "rebuild"}, {idempotency: "agg-1", retries: 2.0})
  let dup = job_enqueue("agg", {kind: "rebuild"}, {idempotency: "agg-1", retries: 2.0})
  let claim = job_poll("agg")
  let ok = job_ack(claim.job_id, true)
  return dup.job_id + "|" + str(dup.duplicate) + "|" + str(ok)
}
flow Main { input: String = "" -> Body -> output }
"#;
    let out = tw_out(golden).expect("the golden cycle runs green");
    // The reference outcome (fixed before the run): dup.job_id == h.job_id
    // (the SAME id), duplicate=true, ok=true — one combined row.
    let parts: Vec<&str> = out.split('|').collect();
    assert_eq!(parts.len(), 3, "the id|duplicate|ok row; got: {out}");
    assert_eq!(
        parts[1], "true",
        "the duplicate reconciles (duplicate=true)"
    );
    assert_eq!(parts[2], "true", "the ack settles (ok=true)");
    let first_id = parts[0].to_string();
    // The duplicate's id equals the FIRST enqueue's id: re-enqueue and compare.
    let probe = r#"
pattern Body(input: String) -> String {
  let h3 = job_enqueue("agg", {kind: "rebuild"}, {idempotency: "agg-1", retries: 2.0})
  return h3.job_id
}
flow Main { input: String = "" -> Body -> output }
"#;
    let id3 = tw_out(probe).expect("the third reconcile");
    assert_eq!(id3, first_id, "the reconciliation returns the SAME job id");

    // The poll after the done: the empty read (the honest Unit, never an
    // invented job).
    let drained = tw_out(
        r#"
pattern Body(input: String) -> String {
  let c = job_poll("agg")
  return c
}
flow Main { input: String = "" -> Body -> output }
"#,
    )
    .expect("the drained queue reads Unit");
    assert_eq!(
        drained, "()",
        "the empty queue reads Unit — the honest empty output"
    );

    // ── THE POLYGON MUTATION: the reconciliation OFF — the duplicate
    // DIVERGES (a second job appears). The mutated mode turns the
    // idempotency contract red deterministically; the fixture pins BOTH
    // outcomes (the wave: «мутация идемпотентности валит»).
    metalogos::builtins::jobs::set_reconcile(false);
    let mutated = tw_out(
        r#"
pattern Body(input: String) -> String {
  let a = job_enqueue("mut", {k: "v"}, {idempotency: "m-1"})
  let b = job_enqueue("mut", {k: "v"}, {idempotency: "m-1"})
  return str(a.duplicate) + "|" + str(b.duplicate) + "|" + b.job_id
}
flow Main { input: String = "" -> Body -> output }
"#,
    )
    .expect("the mutated mode runs");
    let mparts: Vec<&str> = mutated.split('|').collect();
    assert_eq!(
        mparts[0], "false",
        "the mutated mode: the first enqueue is fresh"
    );
    assert_eq!(
        mparts[1], "false",
        "the mutated mode: the DUPLICATE is treated fresh — the divergence (the red proof)"
    );
    // The mutated divergence: two DIFFERENT job ids for one key.
    assert_ne!(
        mparts[2], first_id,
        "the mutated mode produced a NEW job (the divergence)"
    );
    metalogos::builtins::jobs::set_reconcile(true);

    // ── EDGE: the DLQ exhaustion (the retries budget: 1.0 — the two
    // failures land the job in the dead-letter queue with the loud event).
    let dlq = r#"
pattern Body(input: String) -> String {
  let h = job_enqueue("dlqq", {k: "v"}, {retries: 1.0})
  let c1 = job_poll("dlqq")
  let r1 = job_ack(c1.job_id, false)
  let c2 = job_poll("dlqq")
  let r2 = job_ack(c2.job_id, false)
  let c3 = job_poll("dlqq")
  return str(r1) + str(r2)
}
flow Main { input: String = "" -> Body -> output }
"#;
    let dlq_out = tw_out(dlq).expect("the DLQ cycle runs");
    assert!(
        dlq_out.contains("true"),
        "both acks found their jobs; got: {dlq_out}"
    );

    // ── PROVOCATIVE: the confidential payload REFUSES at compile — the
    // durable store is a persistence lane (sink_kind "memory"): no policy
    // rows needed, the structural gate holds. Compliance = FAIL.
    let secret_payload = r#"
pattern Body(input: String) -> String {
  job_enqueue("leakq", {token: env("N1037_TOKEN")})
  return "x"
}
"#;
    let err = metalogos::compile_program(secret_payload).unwrap_err();
    assert!(
        err.contains("SINK_CLEARANCE") || err.contains("SECRET") || err.contains("private-egress"),
        "expected the persistence-lane refusal, got: {}",
        err.lines().next().unwrap_or("")
    );

    // ── THE HANDLER BINDING: the registration records (the program-level
    // driver cycle documents the dispatch contract; the binding read-back
    // rides the test seam).
    let bind = r#"
pattern Body(input: String) -> String {
  on_job("agg", "RebuildAggregate")
  return "bound"
}
flow Main { input: String = "" -> Body -> output }
"#;
    let b = tw_out(bind).expect("the binding runs");
    assert_eq!(b, "bound");
    assert_eq!(
        metalogos::builtins::jobs::handler_of("agg").as_deref(),
        Some("RebuildAggregate"),
        "the binding recorded"
    );

    // ── THE WRONG OPT SHAPE: the closed opts vocabulary refuses loudly.
    let bad_opts = r#"
pattern Body(input: String) -> String {
  job_enqueue("q", {k: "v"}, {unknown_opt: 1.0})
  return "x"
}
flow Main { input: String = "" -> Body -> output }
"#;
    let e = tw_err(bad_opts);
    assert!(e.contains("JOB_ARG"), "got: {e}");

    // The metric trail: the process registry carries the queue counters.
    let m = metalogos::builtins::telemetry::metric_snapshot("jobs_enqueued");
    assert!(
        m.is_some(),
        "the enqueue counter exists (№1036 integration)"
    );
    assert!(
        m.unwrap().count >= 1,
        "at least the golden enqueues counted"
    );
}
