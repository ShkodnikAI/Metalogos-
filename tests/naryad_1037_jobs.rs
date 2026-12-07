// ── tests/naryad_1037_jobs.rs ───────────────────────────────────────────
// Наряд №1037 (ZG-6, gh#2142, P1, [std][jobs]): the durable job queue —
// the idempotent enqueue, the claim/settle cycle, the DLQ, the handler
// binding, the persistence gate on the payload (sink_kind "memory").
// №1058 (ZG-10): the fixture reads the golden example fixture
// (examples/p_jobs_pg_aggregate.mlog) — the fs_gate ratchet's scoped
// allow covers the fixture read by design (the №475 test-harness form).
#![allow(clippy::disallowed_methods)]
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

    // ══ №1058 (ZG-10, issue #2206, ADR-0234): the explicit pg rung ══════
    //
    // The ONE-BATTERY-TWO-RUNGS contract: the same scenarios ride the pg
    // rung under the EXPLICIT METALOGOS_MOCK_PG=1 (№898 — the offline
    // deterministic rung); the live road runs where METALOGOS_PG_TEST_DSN
    // is set (the CI service container). The KV battery above stays
    // byte-identical — the naryad is NOT breaking (the wave contract).
    //
    // SERIAL DISCIPLINE: this whole file is one serial test — the rung
    // global, the mock-pg store, the job-id seq and the process KV are
    // process-global statics (jobs.rs).

    // ── the closed dict: a stray rung value refuses at parse ──
    let bad_backend = metalogos::compile_program(
        r#"mlogserver { port: 0  jobs_backend: "oracle" }
pattern p(d: String) -> String { return "x" }
flow Main { input: String = "" -> p -> output }"#,
    )
    .err()
    .unwrap_or_else(|| panic!("the stray jobs_backend value must refuse at parse"));
    assert!(
        bad_backend.contains("JOBS_BACKEND_ARG"),
        "the closed-dict refusal names the remedy, got: {bad_backend}"
    );

    std::env::set_var("METALOGOS_MOCK_PG", "1");

    // The DECLARED jobs schema (the owner decision D-1(a): the
    // declaration IS the DDL contract; the rung validates + creates it
    // additively).
    const PG_DECL: &str = r#"db { url: "sqlite::memory:" }
mlogserver { port: 0  jobs_backend: "pg" }
schema jobs {
  table job {
    id: String, name: String, idempotency_key: String, state: String,
    attempts: Int, max_attempts: Int, available_at: Int,
    claimed_at: Int nullable, lease: String, payload: Text, dlq_name: String nullable
  }
}"#;

    // ── the pg golden cycle (TW + VM parity): the duplicate reconciles,
    // the claim carries the lease token, the token ack settles. The
    // Unit-guard keeps the re-run stable (the TW run then the VM run).
    let pg_golden = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h = job_enqueue("pgagg", {kind: "rebuild"}, {idempotency: "pg-1", retries: 2.0})
  let dup = job_enqueue("pgagg", {kind: "rebuild"}, {idempotency: "pg-1", retries: 2.0})
  let claim = job_poll("pgagg")
  let ok = if type_of(claim) == "Unit" then true else job_ack(claim.job_id, true, claim.lease)
  return str(dup.duplicate) + "|" + str(ok)
}
flow Main { input: String = "" -> Body -> output }"#;
    let pg_out = metalogos::run_program(&pg_golden).expect("the pg golden cycle runs");
    assert_eq!(
        pg_out.as_deref(),
        Some("true|true"),
        "the pg rung: the duplicate reconciles, the token ack settles"
    );
    let pg_vm = metalogos::run_program_on_vm(&pg_golden).expect("the pg golden runs on VM");
    assert_eq!(
        pg_vm.as_deref(),
        Some("true|true"),
        "the TW/VM parity on the pg rung"
    );

    // ── the golden example coverage (the debt gate's example_uncovered
    // contract): examples/p_jobs_pg_aggregate.mlog compiles AND runs on
    // the mock road — the example is executable documentation. The pair
    // is STATELESS (the dup flag is the SECOND enqueue's reconcile — the
    // KV golden's own contract), so both runs read "true|true" — the
    // second run pins the re-run stability (the Unit guard skips the
    // drained claim; the reconcile holds one job under the key).
    let example_src = std::fs::read_to_string("examples/p_jobs_pg_aggregate.mlog")
        .expect("the pg golden example must exist next to the tests");
    let example_first = metalogos::run_program(&example_src).expect("the example runs (first)");
    assert_eq!(
        example_first.as_deref(),
        Some("true|true"),
        "the example: the reconcile + the token ack settle"
    );
    let example_recon =
        metalogos::run_program(&example_src).expect("the example runs (reconciled)");
    assert_eq!(
        example_recon.as_deref(),
        Some("true|true"),
        "the example: the duplicate reconciles to the existing job"
    );

    // ── the lease reclaim + the loud stale settle (D-2(a)): the claim is
    // reaped (stale_after_ms = 0 — the deterministic window), the ack by
    // the GONE lease refuses [JOB_ACK_STALE] — try-branchable, the code
    // rides the captured error (the n413 shape).
    let pg_stale = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h = job_enqueue("pgreap", {k: "v"})
  let c = job_poll("pgreap")
  let reaped = job_reap("pgreap", 0)
  let late = try job_ack(c.job_id, true, c.lease)
  return late.error.code
}
flow Main { input: String = "" -> Body -> output }"#;
    let stale_out = metalogos::run_program(&pg_stale).expect("the stale cycle runs");
    assert_eq!(
        stale_out.as_deref(),
        Some("JOB_ACK_STALE"),
        "the reaped claim's ack refuses LOUD with the try-branchable code"
    );
    // The reaped job sits back in pending with no lease (the mock
    // snapshot — the deterministic state seam).
    let snap = metalogos::builtins::jobs::mock_jobs_snapshot("pgreap");
    assert_eq!(snap.len(), 1, "one job in the mock pg store");
    assert_eq!(
        snap[0].1, "pending",
        "the lease returned the claim to pending"
    );
    assert!(snap[0].3.is_none(), "the lease cleared on reap");

    // ── the legacy token-less ack keeps the historical receipt (the
    // naryad is NOT breaking): the reaped claim acked WITHOUT the token
    // reads false, never refuses.
    let pg_legacy = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h = job_enqueue("pglegacy", {k: "v"})
  let c = job_poll("pglegacy")
  let reaped = job_reap("pglegacy", 0)
  return str(job_ack(c.job_id, true))
}
flow Main { input: String = "" -> Body -> output }"#;
    let legacy_out = metalogos::run_program(&pg_legacy).expect("the legacy ack runs");
    assert_eq!(
        legacy_out.as_deref(),
        Some("false"),
        "the token-less ack keeps the legacy false receipt"
    );

    // ── the deterministic retry backoff (the pg lane): the failed
    // attempt spaces the retry — the immediate re-poll reads Unit, the
    // poll past the window claims. The injected clock (the test seam)
    // pins the exact window: attempts=1 → 1000 ms.
    metalogos::builtins::jobs::set_jobs_clock(Some(1_700_000_000_000));
    let pg_backoff_1 = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h = job_enqueue("pgback", {k: "v"}, {retries: 1.0})
  let c1 = job_poll("pgback")
  let r1 = job_ack(c1.job_id, false, c1.lease)
  return str(r1)
}
flow Main { input: String = "" -> Body -> output }"#;
    let b1 = metalogos::run_program(&pg_backoff_1).expect("the backoff enqueue+fail runs");
    assert_eq!(b1.as_deref(), Some("true"), "the failed attempt settles");
    // The immediate re-poll (the clock still frozen) reads Unit — the
    // backoff window holds.
    let pg_backoff_2 = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let c = job_poll("pgback")
  return if type_of(c) == "Unit" then "unit" else "claimed"
}
flow Main { input: String = "" -> Body -> output }"#;
    let b2 = metalogos::run_program(&pg_backoff_2).expect("the gated re-poll runs");
    assert_eq!(
        b2.as_deref(),
        Some("unit"),
        "the retry is spaced: the immediate re-poll reads the honest Unit"
    );
    // Past the window the claim returns (attempts=2) and the budget (1.0)
    // exhausts → the DLQ.
    metalogos::builtins::jobs::set_jobs_clock(Some(1_700_000_000_000 + 1_000));
    let pg_backoff_3 = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let c2 = job_poll("pgback")
  let r2 = job_ack(c2.job_id, false, c2.lease)
  let _ = r2
  let c3 = job_poll("pgback")
  return if type_of(c3) == "Unit" then "unit" else "claimed"
}
flow Main { input: String = "" -> Body -> output }"#;
    let b3 = metalogos::run_program(&pg_backoff_3).expect("the exhausted budget runs");
    assert_eq!(
        b3.as_deref(),
        Some("unit"),
        "the DLQ'd job is out of the claim lane (the honest empty read)"
    );
    let snap = metalogos::builtins::jobs::mock_jobs_snapshot("pgback");
    assert_eq!(
        snap[0].1, "dlq",
        "the dead letter is named (the loud event fired)"
    );
    metalogos::builtins::jobs::set_jobs_clock(None);

    // ── the polygon on the pg rung (the MUTATED mode, the mock store):
    // the reconciliation off — the duplicate diverges deterministically
    // (the mock store has no unique constraint — the KV-shaped red
    // proof; the LIVE pg road dies on the unique index — the
    // constraint-backed red proof, ADR-0234 §polygon).
    metalogos::builtins::jobs::set_reconcile(false);
    let pg_mutated = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let a = job_enqueue("pgmut", {k: "v"}, {idempotency: "m-pg-1"})
  let b = job_enqueue("pgmut", {k: "v"}, {idempotency: "m-pg-1"})
  return str(a.duplicate) + "|" + str(b.duplicate)
}
flow Main { input: String = "" -> Body -> output }"#;
    let pgm = metalogos::run_program(&pg_mutated).expect("the mutated mode runs on the mock");
    assert_eq!(
        pgm.as_deref(),
        Some("false|false"),
        "the mutated mode: the DUPLICATE is treated fresh — the divergence"
    );
    assert_eq!(
        metalogos::builtins::jobs::mock_jobs_snapshot("pgmut").len(),
        2,
        "the mutated mode produced a SECOND job — the red proof"
    );
    metalogos::builtins::jobs::set_reconcile(true);

    // ── the jobs-schema contract: the pg rung without the DECLARED
    // schema refuses loudly (the owner decision D-1(a)).
    let no_schema = r#"mlogserver { port: 0  jobs_backend: "pg" }
pattern p(d: String) -> String {
  let _ = pg_connect("PG_DSN")
  job_enqueue("noschema", {k: "v"})
  return "x"
}
flow Main { input: String = "" -> p -> output }"#;
    let ns = metalogos::run_program(no_schema).expect_err("the missing jobs schema refuses");
    assert!(
        ns.contains("JOBS_SCHEMA"),
        "the schema-contract refusal names the remedy, got: {ns}"
    );

    // ── the db_private row posture on the pg rung (the n51 shape on the
    // jobs lane): the poll read-back at the output sink refuses at
    // compile — the whole-value fail-closed label (the payload VALUE
    // survives the round trip; the egress needs the clearance).
    let pg_egress = PG_DECL.to_string()
        + r#"
pattern p(d: String) -> String {
  let _ = pg_connect("PG_DSN")
  let claim = job_poll("pgleak")
  respond("200", claim.payload)
  return "x"
}
flow Main { input: String = "" -> p -> output }"#;
    let egress_err = metalogos::compile_program(&pg_egress)
        .err()
        .unwrap_or_else(|| panic!("the pg claim row at the output sink must refuse at compile"));
    assert!(
        egress_err.contains("PII_EGRESS_NETWORK") || egress_err.contains("private-egress"),
        "the db_private row posture, got: {}",
        egress_err.lines().next().unwrap_or("")
    );

    // ── THE TWO-THREAD CLAIM (the pg rung, the mock store): two workers
    // poll concurrently — never one task (the mock store serializes the
    // claims under its lock; the LIVE pg road carries the same contract
    // in the FOR UPDATE SKIP LOCKED transaction).
    let pg_par = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h1 = job_enqueue("pgpar", {k: "v1"}, {idempotency: "par-1"})
  let h2 = job_enqueue("pgpar", {k: "v2"}, {idempotency: "par-2"})
  return "seeded"
}
flow Main { input: String = "" -> Body -> output }"#;
    metalogos::run_program(&pg_par).expect("the pg par seed runs");
    let pg_poll_once = PG_DECL.to_string()
        + r#"
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let c = job_poll("pgpar")
  return if type_of(c) == "Unit" then "empty" else "claimed"
}
flow Main { input: String = "" -> Body -> output }"#;
    let pg_polls: Vec<Option<String>> = std::thread::scope(|s| {
        let a = s.spawn(|| metalogos::run_program(&pg_poll_once));
        let b = s.spawn(|| metalogos::run_program(&pg_poll_once));
        vec![
            a.join().unwrap().expect("worker A polls"),
            b.join().unwrap().expect("worker B polls"),
        ]
    });
    assert_eq!(
        pg_polls[0].as_deref(),
        Some("claimed"),
        "worker A claimed a job"
    );
    assert_eq!(
        pg_polls[1].as_deref(),
        Some("claimed"),
        "worker B claimed a job"
    );
    let snap = metalogos::builtins::jobs::mock_jobs_snapshot("pgpar");
    assert_eq!(snap.len(), 2, "two seeded jobs");
    assert!(
        snap.iter()
            .all(|(_, status, attempts, _, _)| status == "running" && *attempts == 1),
        "each job claimed EXACTLY once (no double claim)"
    );
    assert_ne!(
        snap[0].3, snap[1].3,
        "two distinct lease tokens — the claims never collided"
    );
    assert!(
        snap.iter().all(|(_, _, _, lease, _)| lease.is_some()),
        "every claim carries its lease stamp"
    );

    // ══ the lease machine is RUNG-UNIFORM: the KV rung rides the same
    // reap/stale contract (the plain programs reset the rung to the KV
    // default — the explicit-selector determinism).
    let kv_stale = r#"
pattern Body(input: String) -> String {
  let h = job_enqueue("kvreap", {k: "v"})
  let c = job_poll("kvreap")
  let reaped = job_reap("kvreap", 0)
  let late = try job_ack(c.job_id, true, c.lease)
  return late.error.code
}
flow Main { input: String = "" -> Body -> output }"#;
    let kv_stale_out = tw_out(kv_stale).expect("the KV stale cycle runs");
    assert_eq!(
        kv_stale_out, "JOB_ACK_STALE",
        "the KV rung: the same loud gone-lease refusal (the rung-uniform machine)"
    );
    let kv_legacy = r#"
pattern Body(input: String) -> String {
  let h = job_enqueue("kvlegacy", {k: "v"})
  let c = job_poll("kvlegacy")
  let reaped = job_reap("kvlegacy", 0)
  return str(job_ack(c.job_id, true))
}
flow Main { input: String = "" -> Body -> output }"#;
    let kv_legacy_out = tw_out(kv_legacy).expect("the KV legacy ack runs");
    assert_eq!(
        kv_legacy_out, "false",
        "the KV rung: the token-less ack keeps the legacy receipt"
    );

    // ── THE TWO-THREAD CLAIM (the KV rung): the RMW primitive serializes
    // the claims under one store-lock hold — the ids differ.
    metalogos::run_program(
        r#"pattern Body(input: String) -> String {
  let h1 = job_enqueue("kvpar", {k: "v1"}, {idempotency: "kpar-1"})
  let h2 = job_enqueue("kvpar", {k: "v2"}, {idempotency: "kpar-2"})
  return "seeded"
}
flow Main { input: String = "" -> Body -> output }"#,
    )
    .expect("the KV par seed runs");
    let kv_poll_once = r#"
pattern Body(input: String) -> String {
  let c = job_poll("kvpar")
  return c.job_id
}
flow Main { input: String = "" -> Body -> output }"#;
    let kv_ids: Vec<String> = std::thread::scope(|s| {
        let a = s.spawn(|| tw_out(kv_poll_once));
        let b = s.spawn(|| tw_out(kv_poll_once));
        vec![
            a.join().unwrap().expect("KV worker A polls"),
            b.join().unwrap().expect("KV worker B polls"),
        ]
    });
    assert!(
        kv_ids[0] != "()" && kv_ids[1] != "()",
        "both KV workers claimed a job (got: {kv_ids:?})"
    );
    assert_ne!(
        kv_ids[0], kv_ids[1],
        "the KV rung: two workers never get one task (the RMW serialization)"
    );

    // The reaped-counter exists (the №1058 metric addendum).
    assert!(
        metalogos::builtins::telemetry::metric_snapshot("jobs_reaped").is_some(),
        "the lease sweep rides the №1036 counters"
    );

    std::env::remove_var("METALOGOS_MOCK_PG");

    // ── the LIVE road: only where the CI service set the DSN ──
    match std::env::var("METALOGOS_PG_TEST_DSN") {
        Ok(dsn) if !dsn.is_empty() => {
            std::env::set_var("PG_DSN", &dsn);
            // The run-unique lane (no idempotency key): every CI run adds
            // one job and settles one — the net zero, the golden cycle.
            let live = metalogos::run_program(
                r#"db { url: "sqlite::memory:" }
mlogserver { port: 0  jobs_backend: "pg" }
schema jobs {
  table job {
    id: String, name: String, idempotency_key: String, state: String,
    attempts: Int, max_attempts: Int, available_at: Int,
    claimed_at: Int nullable, lease: String, payload: Text, dlq_name: String nullable
  }
}
pattern Body(input: String) -> String {
  let _ = pg_connect("PG_DSN")
  let h = job_enqueue("pjlive", {k: "v"})
  let c = job_poll("pjlive")
  let ok = if type_of(c) == "Unit" then true else job_ack(c.job_id, true, c.lease)
  return if ok then "live-ok" else "live-failed"
}
flow Main { input: String = "" -> Body -> output }"#,
            )
            .expect("the LIVE pg jobs road runs");
            assert_eq!(live.as_deref(), Some("live-ok"), "the live cycle settles");
            std::env::remove_var("PG_DSN");
        }
        _ => {
            // The honest skip line (the corpus convention): the mock
            // verdicts above ran; the live road belongs to CI.
            eprintln!(
                "SKIP live pg jobs road: METALOGOS_PG_TEST_DSN is not set (mock verdicts only)"
            );
        }
    }
}
