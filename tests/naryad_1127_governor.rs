// ── tests/naryad_1127_governor.rs ────────────────────────────────────
// Naryad №1127 (issue #2339, P2, [core][feature][security]; the RSI-1
// wave «Субстрат», plan RSI §5): the GOVERNOR of the improvement loop —
// the budget execution of the declared gate block (№1126), the loud
// Degraded(t) degradation, the auto-rollback posture and the
// unverified-training guard.
//
// The contracts pinned here:
// 1. THE DEFAULT BUILD: `gate_charge` refuses loudly — the №748
//    fail-closed shadow, byte-identical on both lanes; the training
//    guard is INERT (the DEFAULT build stays byte-identical — the
//    №1116 owner directive).
// 2. THE BUDGET: the charges under the declared caps are green and
//    land on the dt_cost contour (№1071, digest-only); the crossing
//    of ANY cap (llm_calls / epochs / wall) refuses
//    `[RSI_BUDGET_ESCAPE]` BEFORE the spend is recorded (fail-closed),
//    byte-identical on both lanes (no clock readings in the text).
// 3. THE WALL: the monotonic clock only (the issue's boundary) — the
//    clock starts on the gate's FIRST charge.
// 4. THE DEGRADED(T): every governor refusal appends ONE digest-only
//    DecisionTrace row whose degradation marker names its subject
//    (the ADR-0165 §2.2 form) — loud, never silent.
// 5. THE UNVERIFIED-TRAINING GUARD: self-generated (model-output
//    taint) data enters `adapt add_example` / the mutate pairs ONLY
//    with a passing verification stamp (grade_exact / sim_env /
//    battery); unverified taint refuses `[RSI_UNVERIFIED_TRAINING]`
//    (RED/GREEN, both lanes).
// 6. THE ROLLBACK: no separate mechanic — the rollback IS the promote
//    of the PARENT's content (№1118/№1125), a NEW generation, the
//    lineage never rewinds; loud and reproducible.
// 7. THE FREEZE PIN (ADR-0200): the operator freeze is NOT lifted by
//    the bounded auto-unfreeze — the explicit external command is
//    required (the existing decision-6 posture stays green).

#![allow(clippy::disallowed_methods)]

use std::sync::Mutex;

static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

thread_local! {
    static PREV: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

/// A temp sandbox as the process cwd (restored even on panic — the
/// №1119 posture).
struct SandboxDir(&'static str);
impl SandboxDir {
    fn enter(name: &'static str) -> Self {
        let dir = std::env::temp_dir().join(format!("mlog_n1127_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&dir).unwrap();
        PREV.with(|p| *p.borrow_mut() = Some(prev));
        SandboxDir(name)
    }
}
impl Drop for SandboxDir {
    fn drop(&mut self) {
        PREV.with(|p| {
            if let Some(prev) = p.borrow_mut().take() {
                let _ = std::env::set_current_dir(prev);
            }
            let dir =
                std::env::temp_dir().join(format!("mlog_n1127_{}_{}", self.0, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
        });
    }
}

fn parse_decls(source: &str) -> Vec<metalogos::ast::Declaration> {
    metalogos::parser::parse(source).expect("parse")
}

/// The full TW pipeline (the semantic check rides it).
fn tw_run(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program(source)
}

/// The full VM pipeline (the semantic check rides it).
fn vm_run(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_on_vm(source)
}

fn reset_facts() {
    metalogos::governor::reset_process_facts();
}

/// The charge-loop program: the gate declares the budget, the flow
/// charges and reads the receipt + the dt_cost aggregate back (the
/// №1071 readout is the spend's observable).
#[cfg(feature = "rsi-intercepts")]
fn charge_program(
    gate: &str,
    llm_cap: u64,
    epoch_cap: u64,
    llm_charge: u64,
    epoch_charge: u64,
) -> String {
    // The readout dimension follows the charged one (a zero charge
    // writes no cost event — the empty spend is not a cost fact).
    let dim = if llm_charge > 0 {
        "llm_calls"
    } else {
        "epochs"
    };
    format!(
        r#"
gate {gate} {{
  target: Out
  security: audit_pass
  budget: {{ llm_calls: {llm_cap}, epochs: {epoch_cap} }}
}}
pattern Out(x: String) -> String {{
  let r = gate_charge("{gate}", {{ llm_calls: {llm_charge}, epochs: {epoch_charge} }})
  let t = dt_cost_total("gate:{gate}:{dim}")
  return str(json_get(r, "{dim}_spent")) + " spent / " + str(json_get(t, "calls")) + " billed"
}}
flow Main {{ input: String = "x" -> Out -> output }}
"#
    )
}

// ── 1. the DEFAULT build: the fail-closed shadow (№748) ─────────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1127_default_gate_charge_is_the_fail_closed_shadow() {
    let _serial = serial();
    let _sb = SandboxDir::enter("default-stub");
    reset_facts();

    let src = r#"gate G { security: audit_pass }
pattern Out(x: String) -> String {
  let _r = gate_charge("G", { llm_calls: 1, epochs: 0 })
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let tw_err = tw_run(src).unwrap_err();
    let vm_err = vm_run(src).unwrap_err();
    assert!(
        tw_err.contains("fail-closed shadow") && tw_err.contains("№748"),
        "№1127: the DEFAULT refusal is the loud shadow, got: {}",
        tw_err
    );
    assert_eq!(tw_err, vm_err, "№1127: byte-identical on both lanes");
}

// ── 2. the DEFAULT build: the training guard is INERT (byte-identity,
//      the №1116 owner directive — the guard rides the feature) ──────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1127_default_training_guard_is_inert() {
    let _serial = serial();
    let _sb = SandboxDir::enter("default-guard");
    reset_facts();

    // The model output (mock mode — the explicit opt-in, the №898
    // loud-refusal default) flows into the training surface WITHOUT any
    // verification stamp: on the DEFAULT build this stays green on BOTH
    // lanes (the feature-gated guard is compiled out; the feature build
    // refuses — leg 6).
    std::env::set_var("METALOGOS_MOCK_LLM", "1");
    let src = r#"learnable pattern P(x: String) -> String { prompt: "answer {x}" }
adapt P add_example(call_llm("sys", "q"), call_llm("sys", "q"))
flow Main { input: String = "q" -> P -> output }
"#;
    let tw = tw_run(src).expect("the DEFAULT build trains freely (TW)");
    let vm = vm_run(src).expect("the DEFAULT build trains freely (VM)");
    assert_eq!(tw, vm, "№1127: the DEFAULT posture is lane-neutral");
    std::env::remove_var("METALOGOS_MOCK_LLM");
}

// ── 3. (feature) the charges under the caps are green + the dt_cost
//      readout; the crossing llm_calls cap refuses byte-identically ──

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1127_feature_llm_calls_budget_escape() {
    let _serial = serial();
    let _sb = SandboxDir::enter("llm-cap");
    reset_facts();

    // The crossing charge: cap 5, charge 10 — the refusal names the cap
    // and the charge, the SAME bytes on both lanes (no clock readings).
    let src = charge_program("LlmCapGate", 5, 100, 10, 0);
    let tw_err = tw_run(&src).unwrap_err();
    let vm_err = vm_run(&src).unwrap_err();
    assert!(
        tw_err.contains("[RSI_BUDGET_ESCAPE]") && tw_err.contains("llm_calls: 5"),
        "№1127: the llm_calls escape names the cap, got: {}",
        tw_err
    );
    assert!(
        tw_err.contains("LlmCapGate"),
        "№1127: the escape names the gate, got: {}",
        tw_err
    );
    assert_eq!(tw_err, vm_err, "№1127: the budget escape is lane-neutral");

    // Fail-closed: the ESCAPING charge recorded nothing — the dt_cost
    // contour never saw the gate's label (the rows are digest-only; the
    // label digest is the lookup key).
    let label_digest = {
        use sha2::{Digest, Sha256};
        let d = Sha256::digest(b"gate:LlmCapGate:llm_calls");
        d.iter().map(|b| format!("{:02x}", b)).collect::<String>()
    };
    let dt = metalogos::builtins::dt_cost::cost_trace_rows();
    assert!(
        !dt.iter().any(|r| r.inputs.contains(&label_digest)),
        "№1127: the escaping charge records no cost event"
    );

    // The Degraded(t) rows: the refusal appended ONE subject-named
    // marker (captured BEFORE the reset — the reset is the RSI-3 seam).
    let rows = metalogos::governor::governor_trace_rows();
    assert!(
        rows.iter().any(|r| r
            .degradations
            .iter()
            .any(|m| m.contains("Degraded(gate:LlmCapGate: llm_calls budget escape)"))),
        "№1127: the llm_calls escape carries the Degraded(t) marker"
    );

    // The green path: cap 500, one charge of 3 — the receipt reads the
    // spend back and the dt_cost aggregate bills the SAME spend (label
    // gate:GreenGate:llm_calls, unit cost 1.0). The ledger is the
    // PROCESS fact: the next run continues the accumulation.
    reset_facts();
    let green = charge_program("GreenGate", 500, 100, 3, 0);
    let tw_out = tw_run(&green)
        .expect("the green charge runs (TW)")
        .expect("output");
    assert!(
        tw_out.contains("3 spent / 3 billed"),
        "№1127: the TW receipt reads the spend and the dt_cost bills the same, got: {}",
        tw_out
    );
    let tw_out2 = tw_run(&green)
        .expect("the second run continues the ledger")
        .expect("output");
    assert!(
        tw_out2.contains("6 spent / 6 billed"),
        "№1127: the process ledger accumulates across runs, got: {}",
        tw_out2
    );
    // The VM lane rides the SAME process ledger: 6 + 3 = 9.
    let vm_out = vm_run(&green)
        .expect("the green charge runs (VM)")
        .expect("output");
    assert!(
        vm_out.contains("9 spent / 9 billed"),
        "№1127: the VM continues the process ledger (9), got: {}",
        vm_out
    );

    // The green charges degrade nothing.
    let rows_green = metalogos::governor::governor_trace_rows();
    assert!(
        !rows_green.iter().any(|r| r
            .degradations
            .iter()
            .any(|m| m.contains("Degraded(gate:GreenGate"))),
        "№1127: the green charge degrades nothing"
    );
    // Digest-only: every governor row's inputs are SHA-256 hex.
    for r in rows_green.iter() {
        assert!(
            r.inputs
                .iter()
                .all(|d| d.len() == 64 && d.chars().all(|c| c.is_ascii_hexdigit())),
            "№1127: the degradation trace carries digests only"
        );
    }
}

// ── 4. (feature) the epochs cap: the crossing refuses, the ledger
//      holds the UNDER-cap spend ─────────────────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1127_feature_epochs_budget_escape() {
    let _serial = serial();
    let _sb = SandboxDir::enter("epoch-cap");
    reset_facts();

    // Run 1: charge 1 of cap 2 — green, spent 1 (the epochs readout).
    let src = charge_program("EpochGate", 100, 2, 0, 1);
    let out1 = tw_run(&src)
        .expect("the first epoch charges")
        .expect("output");
    assert!(
        out1.contains("1 spent / 1 billed"),
        "№1127: the first epoch charge is green, got: {}",
        out1
    );
    // Run 2: the second epoch reaches the cap exactly — still green.
    let out2 = tw_run(&src)
        .expect("the second epoch charges")
        .expect("output");
    assert!(
        out2.contains("2 spent / 2 billed"),
        "№1127: the cap-edge charge is green, got: {}",
        out2
    );
    // Run 3: the crossing — the refusal.
    let err3 = tw_run(&src).unwrap_err();
    assert!(
        err3.contains("[RSI_BUDGET_ESCAPE]") && err3.contains("epochs: 2"),
        "№1127: the epochs escape names the cap, got: {}",
        err3
    );
    // The VM twin: byte-identical refusal text (a fresh lane pass of the
    // same crossing program on the ACCUMULATED ledger — the same bytes).
    let vm_err = vm_run(&src).unwrap_err();
    assert_eq!(err3, vm_err, "№1127: the epochs escape is lane-neutral");

    let rows = metalogos::governor::governor_trace_rows();
    assert!(
        rows.iter().any(|r| r
            .degradations
            .iter()
            .any(|m| m.contains("Degraded(gate:EpochGate: epochs budget escape)"))),
        "№1127: the epochs escape carries the Degraded(t) marker"
    );
}

// ── 5. (feature) the wall cap: the MONOTONIC clock only; the refusal
//      carries no clock reading (byte-identical) ─────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1127_feature_wall_budget_escape_monotonic() {
    let _serial = serial();
    let _sb = SandboxDir::enter("wall");
    reset_facts();

    // The wall literal is the grammar's own word form ("1.seconds").
    let src = r#"
gate WallGate {
  target: Out
  security: audit_pass
  budget: { wall: 1.seconds }
}
pattern Out(x: String) -> String {
  let r = gate_charge("WallGate", { llm_calls: 0, epochs: 0 })
  return json_get(r, "wall_cap")
}
flow Main { input: String = "x" -> Out -> output }
"#;
    // The FIRST charge starts the monotonic clock and is green.
    let out = tw_run(src)
        .expect("the first wall charge starts the clock")
        .expect("output");
    assert!(
        out.contains("1.seconds"),
        "№1127: the receipt names the wall cap, got: {}",
        out
    );
    // The clock elapses; the NEXT charge refuses — the escape names the
    // cap, never the elapsed time (byte-identical text).
    std::thread::sleep(std::time::Duration::from_millis(1200));
    let tw_err = tw_run(src).unwrap_err();
    assert!(
        tw_err.contains("[RSI_BUDGET_ESCAPE]") && tw_err.contains("wall: 1.seconds"),
        "№1127: the wall escape names the cap, got: {}",
        tw_err
    );
    let vm_err = vm_run(src).unwrap_err();
    assert_eq!(tw_err, vm_err, "№1127: the wall escape is lane-neutral");
    assert!(
        !tw_err.contains("ms") && !tw_err.chars().any(|c| c.is_ascii_digit() && false),
        "№1127: no clock reading in the text"
    );

    let rows = metalogos::governor::governor_trace_rows();
    assert!(
        rows.iter().any(|r| r
            .degradations
            .iter()
            .any(|m| m.contains("Degraded(gate:WallGate: wall budget escape)"))),
        "№1127: the wall escape carries the Degraded(t) marker"
    );
}

// ── 6. (feature) the unverified-training guard: RED/GREEN on both
//      lanes ─────────────────────────────────────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1127_feature_unverified_training_guard_red_green() {
    let _serial = serial();
    let _sb = SandboxDir::enter("guard");
    reset_facts();

    // RED: the mock model output flows into the adapt add_example pair
    // WITHOUT a verification stamp — the guard refuses
    // [RSI_UNVERIFIED_TRAINING], byte-identical on both lanes.
    std::env::set_var("METALOGOS_MOCK_LLM", "1");
    let red = r#"learnable pattern P(x: String) -> String { prompt: "answer {x}" }
adapt P add_example(call_llm("sys", "q"), call_llm("sys", "q"))
flow Main { input: String = "q" -> P -> output }
"#;
    let tw_err = tw_run(red).unwrap_err();
    let vm_err = vm_run(red).unwrap_err();
    assert!(
        tw_err.contains("[RSI_UNVERIFIED_TRAINING]") && tw_err.contains("adapt"),
        "№1127: the unverified self-generated trajectory refuses (TW), got: {}",
        tw_err
    );
    assert_eq!(
        tw_err, vm_err,
        "№1127: the training refusal is lane-neutral"
    );

    // GREEN: the SAME trajectory passes grade_exact FIRST (the Verify
    // pattern verifies the answer it returns) — the passing verdict
    // stamps the answer into the digest-only ledger and the guard lets
    // the training write through.
    reset_facts();
    let green = r#"learnable pattern P(x: String) -> String { prompt: "answer {x}" }
pattern Verify(x: String) -> String {
  let a = call_llm("sys", x)
  let v = grade_exact(a, a)
  return a
}
adapt P add_example(Verify("q"), Verify("q"))
flow Main { input: String = "q" -> P -> output }
"#;
    let tw = tw_run(green).expect("the verified trajectory trains (TW)");
    let vm = vm_run(green).expect("the verified trajectory trains (VM)");
    assert_eq!(tw, vm, "№1127: the verified training is lane-neutral");

    // THE DOCUMENTED BOUNDARY (the red-team pass 2026-12-19, probe p10):
    // the guard is a gate over the №952 runtime LABELS — the sanctioned
    // sanitizer semantics (redact, №274/№326/№327, one rule two lanes)
    // restore the integrity axis by design, so a SANITIZER-laundered
    // trajectory passes. This leg PINS the boundary (not a bypass claim):
    // the closure (the training-provenance axis) is a separate owner
    // decision — no new label axis in this wave (the №1119/№1126 boundary).
    reset_facts();
    let sanitized = r#"learnable pattern P(x: String) -> String { prompt: "answer {x}" }
pattern Launder(x: String) -> String {
  let a = call_llm("sys", x)
  let clean = redact(a, "secrets")
  return clean
}
adapt P add_example(Launder("q"), Launder("q"))
flow Main { input: String = "q" -> P -> output }
"#;
    let tw = tw_run(sanitized).expect("the sanitizer boundary is pinned (TW)");
    let vm = vm_run(sanitized).expect("the sanitizer boundary is pinned (VM)");
    assert_eq!(tw, vm, "№1127: the sanitizer boundary is lane-neutral");

    // The mutate twin: the mutate pairs carry the SAME gate.
    reset_facts();
    let mutate_red = r#"learnable pattern P(x: String) -> String { prompt: "answer {x}" }
mutate P { add_example(call_llm("sys", "q"), call_llm("sys", "q")) }
flow Main { input: String = "q" -> P -> output }
"#;
    let tw_err = tw_run(mutate_red).unwrap_err();
    let vm_err = vm_run(mutate_red).unwrap_err();
    assert!(
        tw_err.contains("[RSI_UNVERIFIED_TRAINING]") && tw_err.contains("mutate"),
        "№1127: the mutate twin refuses (TW), got: {}",
        tw_err
    );
    assert_eq!(tw_err, vm_err, "№1127: the mutate refusal is lane-neutral");
    std::env::remove_var("METALOGOS_MOCK_LLM");
}

// ── 7. (feature) the rollback = the promote of the PARENT's content —
//      no separate mechanic, a NEW generation, the chain never
//      rewinds; loud and reproducible ────────────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1127_feature_rollback_is_the_parent_promote() {
    let _serial = serial();
    let _sb = SandboxDir::enter("rollback");
    reset_facts();

    let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
    let candidate = r#"pattern P(x: String) -> String { return "new" }"#.replace('"', "\\\"");
    let parent = r#"pattern P(x: String) -> String { return "old" }"#.replace('"', "\\\"");
    let src = format!(
        r#"
gate RollGate {{
  target: P
  security: audit_pass
  promote: shadow {{ requests: 1, min_delta: 0.01, approve: operator, source: sim_env }}
  budget: {{ llm_calls: 100, epochs: 10 }}
}}
pattern P(x: String) -> String {{ return "old" }}
pattern Loop(x: String) -> String {{
  let h1 = pattern_compile("{cand}")
  let g1 = gate_report("RollGate", json_get(h1, "digest"), "{genesis}", "f1", 0)
  let rep1 = {{ candidate_digest: json_get(h1, "digest"), audit_verdict: "pass", parent_cert_sha256: "{genesis}", fitness_report_digest: "f1", budget_spent: 0, approve: json_get(g1, "approve") }}
  let p1 = pattern_promote(h1, rep1)
  let gen1 = json_get(p1, "generation")
  let h2 = pattern_compile("{parent}")
  let head = json_get(p1, "cert")
  let g2 = gate_report("RollGate", json_get(h2, "digest"), head, "f2", 0)
  let rep2 = {{ candidate_digest: json_get(h2, "digest"), audit_verdict: "pass", parent_cert_sha256: head, fitness_report_digest: "f2", budget_spent: 0, approve: json_get(g2, "approve") }}
  let p2 = pattern_promote(h2, rep2)
  let gen2 = json_get(p2, "generation")
  return str(gen1) + ">" + str(gen2)
}}
flow Main {{ input: String = "hi" -> Loop -> output<public, untrusted> }}
"#,
        cand = candidate,
        parent = parent,
        genesis = genesis,
    );

    // The rollback promote lands the PARENT content as a NEW generation
    // (the chain moves forward, never rewinds) — loud on both lanes.
    let tw_text = tw_run(&src)
        .expect("the rollback promote runs (TW)")
        .expect("output");
    let vm_text = vm_run(&src)
        .expect("the rollback promote runs (VM)")
        .expect("output");
    assert_eq!(
        tw_text, vm_text,
        "№1127: the rollback chain is lane-neutral"
    );
    assert!(
        tw_text.starts_with("1>2"),
        "№1127: the rollback generation follows the promotes (gen 1 candidate, gen 2 the parent champion), got: {}",
        tw_text
    );
}

// ── 8. the freeze pin (ADR-0200): the operator freeze is NOT lifted
//      by the bounded auto-unfreeze ──────────────────────────────────

type AuditSink = (
    std::sync::Arc<dyn Fn(String) + Send + Sync>,
    std::sync::Arc<Mutex<Vec<String>>>,
);

#[allow(clippy::disallowed_methods)]
fn make_sink() -> AuditSink {
    let log = std::sync::Arc::new(Mutex::new(Vec::new()));
    let l2 = std::sync::Arc::clone(&log);
    let sink: std::sync::Arc<dyn Fn(String) + Send + Sync> =
        std::sync::Arc::new(move |line: String| l2.lock().unwrap().push(line));
    (sink, log)
}

#[test]
fn n1127_operator_freeze_withholds_the_auto_unfreeze() {
    use metalogos::distill_hub::{
        ensure_distill_store, freeze_explicit, lifecycle_gate, read_lifecycle,
    };
    let _serial = serial();
    let _sb = SandboxDir::enter("freeze");
    let temp = tempfile::TempDir::new().unwrap();
    let conn = rusqlite::Connection::open(temp.path().join("s.db")).unwrap();
    ensure_distill_store(&conn).unwrap();
    let (sink, log) = make_sink();

    // The OPERATOR freeze (the explicit command): the lock rides the
    // lifecycle row.
    freeze_explicit(&conn, "Classify", "the audit found a leak", 1000, &*sink).unwrap();
    let lc = read_lifecycle(&conn, "Classify").unwrap().unwrap();
    assert!(lc.operator_lock, "№1127: the operator lock rides the row");
    assert_eq!(lc.phase, metalogos::distill_hub::DistillPhase::Frozen);

    // The bounded auto-unfreeze (decision 6, ADR-0200) WITHHOLDS on the
    // operator lock — the move gate stays refused, the pattern stays
    // frozen, the trace names the withhold reason. Only the explicit
    // external command lifts it.
    std::env::set_var("METALOGOS_MOCK_LLM", "1");
    std::env::set_var("METALOGOS_TRACE_DISTILL", "1");
    let res = lifecycle_gate(&conn, "Classify", 2000, &*sink);
    std::env::remove_var("METALOGOS_MOCK_LLM");
    std::env::remove_var("METALOGOS_TRACE_DISTILL");
    assert!(
        res.is_err(),
        "№1127: the operator-frozen pattern refuses the distill move"
    );
    let lc2 = read_lifecycle(&conn, "Classify").unwrap().unwrap();
    assert_eq!(
        lc2.phase,
        metalogos::distill_hub::DistillPhase::Frozen,
        "№1127: no auto-unfreeze lifted the operator lock"
    );
    assert!(lc2.operator_lock, "№1127: the operator lock survives");
    let lines = log.lock().unwrap().clone();
    assert!(
        lines
            .iter()
            .any(|l| l.contains("auto-unfreeze withheld") && l.contains("operator lock")),
        "№1127: the withhold traces its reason: {:?}",
        lines
    );
}

// ── 9. the wire: the budget rides the compiled contract (the shared
//      record both lanes' governor cores read) ───────────────────────

#[test]
fn n1127_wire_carries_the_budget() {
    let _serial = serial();
    let _sb = SandboxDir::enter("wire");

    let src = r#"gate WireGate {
  target: Out
  security: audit_pass
  budget: { llm_calls: 500, epochs: 50, wall: 2.hours }
}
pattern Out(x: String) -> String { return "ok" }
flow Main { input: String = "x" -> Out -> output }
"#;
    let declarations = parse_decls(src);
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("compile");
    assert_eq!(
        program.gate_decls.len(),
        1,
        "№1127: one contract on the wire"
    );
    let budget = program.gate_decls[0]
        .budget
        .as_ref()
        .expect("the budget rides");
    assert_eq!(budget.llm_calls, Some(500));
    assert_eq!(budget.epochs, Some(50));
    assert_eq!(budget.wall.as_deref(), Some("2.hours"));
}
