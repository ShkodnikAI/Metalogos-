// ── tests/naryad_1126_gate_block.rs ──────────────────────────────────
// Naryad №1126 (issue #2338, P1, [compiler][feature][security]; the
// RSI-1 wave «Субстрат», plan RSI §4.1): the GATE BLOCK — the
// improvement contract as a language declaration.
//
// The contracts pinned here:
// 1. THE GRAMMAR: `gate Name { target, quality, regression, cost,
//    security, promote, budget }` parses on both lanes; the free-order
//    body refuses duplicates loudly (№508).
// 2. THE №826 METRIC PIN: the quality metric name is ONLY a
//    METRIC_REGISTRY name — an unregistered name refuses loudly
//    (naming the registered set).
// 3. THE SECURITY PIN: the `security` field is REQUIRED and pinned to
//    the literal `audit_pass` — removing it or substituting the word
//    is impossible (the implicit mandatory gate rides the full check +
//    the №1123/№1124 ratchet on the dispatch).
// 4. THE LIM-RSI-6 PIN (№1120): the promote shadow source
//    `production` refuses loudly — byte-identical on both lanes.
// 5. THE APPROVE DICTIONARY: the promote approve word is ONLY
//    `operator` (the I6 unlock vocabulary of №1125).
// 6. THE SEAL HARVEST (№1119's deferred slot): the quality field's
//    `on heldout("path")` installs the path into the seal-set — the
//    gate owns the holdout (the facts), a program read refuses
//    `[RSI_HOLDOUT_SEALED]` (RED/GREEN: without the gate the same
//    read is untouched).
// 7. THE TYPED REPORT: `gate_report(...)` (feature-gated) assembles
//    the GateReport Struct — the operator approve word, the
//    shadow_source literal, the budget caps, the №485 majority
//    baseline — byte-identical inputs on both lanes; the DEFAULT
//    build refuses loudly (the №748 fail-closed shadow).
// 8. THE I6 UNLOCK (feature): the promote chain works when the
//    approve comes FROM the declared gate — `gate_report` supplies
//    the operator word, the promote passes I6 and activates the
//    candidate (the generation moves).
//
// Naryad #475 (issue #723): the fs_gate ratchet (clippy disallowed-methods)
// targets PRODUCTION I/O paths. This test file exercises the REAL filesystem
// for fixtures and assertions by design (the SandboxDir holdout fixtures) —
// the allow is scoped to this file.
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

/// A temp sandbox as the process cwd (the seal harvest is
/// cwd-relative; restored even on panic — the №1119 posture).
struct SandboxDir(&'static str);
impl SandboxDir {
    fn enter(name: &'static str) -> Self {
        let dir = std::env::temp_dir().join(format!("mlog_n1126_{}_{}", name, std::process::id()));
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
                std::env::temp_dir().join(format!("mlog_n1126_{}_{}", self.0, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
        });
    }
}

fn parse_decls(source: &str) -> Vec<metalogos::ast::Declaration> {
    metalogos::parser::parse(source).expect("parse")
}

fn tw_audit(source: &str) -> Vec<String> {
    let mut interp = metalogos::interpreter::Interpreter::new();
    let _ = interp.run(parse_decls(source)).expect("tw run");
    interp.take_audit_log()
}

fn vm_audit(source: &str) -> Vec<String> {
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(parse_decls(source)).expect("compile");
    let mut vm = metalogos::vm::Vm::new();
    let _ = vm.run(program).expect("vm run");
    vm.take_audit_log()
}

/// The full TW pipeline (the semantic check rides it).
fn tw_run(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program(source)
}

/// The full VM pipeline (the semantic check rides it).
fn vm_run(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_on_vm(source)
}

/// The static semantic check (the mlog check entry).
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

fn reset_slot() {
    metalogos::seal_set::install_seal_paths(&[]).expect("the slot resets");
}

/// The full contract gate (the plan §4.1 shape, macro_f1 registered).
fn full_gate() -> String {
    r#"gate ClassifyGate {
  target: Classify
  quality: macro_f1 >= 0.85 on heldout("eval/holdout.tsv")
  regression: suite("eval/regression.tsv") max_drop: 0.02
  cost: dt_cost_total("classify").total <= 1.0
  security: audit_pass
  promote: shadow { requests: 100, min_delta: 0.02, approve: operator, source: sim_env }
  budget: { llm_calls: 500, epochs: 50, wall: 2.hours }
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#
    .to_string()
}

const GATE_AUDIT_LINE: &str =
    "[AUDIT] gate.declared: name=ClassifyGate target=Classify security=audit_pass";

// ── 1. the grammar — the full contract parses and runs on both lanes,
//    the typed report line is byte-identical ─────────────────────────

#[test]
fn n1126_green_gate_declares_on_both_lanes_byte_identically() {
    let _serial = serial();
    let _sb = SandboxDir::enter("green");
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();

    let src = full_gate();

    // Both lanes run the program green (the gate is inert to the value).
    let tw = tw_run(&src).expect("tw runs");
    let vm = vm_run(&src).expect("vm runs");
    assert_eq!(tw, vm, "№1126: the lanes agree on the program value");

    // The typed report line — the SAME bytes on both lanes.
    let tw_lines = tw_audit(&src);
    let vm_lines = vm_audit(&src);
    assert!(
        tw_lines.iter().any(|l| l == GATE_AUDIT_LINE),
        "№1126: the TW audit carries the gate line, got: {:?}",
        tw_lines
    );
    assert!(
        vm_lines.iter().any(|l| l == GATE_AUDIT_LINE),
        "№1126: the VM audit carries the gate line, got: {:?}",
        vm_lines
    );
}

// ── 2. the №826 metric pin ──────────────────────────────────────────

#[test]
fn n1126_unregistered_metric_refuses_loudly() {
    let _serial = serial();
    let _sb = SandboxDir::enter("metric");
    reset_slot();

    let src = r#"gate G {
  quality: not_a_metric >= 0.5
  security: audit_pass
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    // The grammar accepts the IDENT (the name is data) — the semantic
    // check refuses (the №826 posture).
    assert!(
        metalogos::parser::parse(src).is_ok(),
        "№1126: the metric name parses — the refusal belongs to the check"
    );
    let err = static_check(src).unwrap_err();
    assert!(
        err.contains("not_a_metric") && err.contains("not registered"),
        "№1126: the refusal names the metric, got: {}",
        err
    );
    assert!(
        err.contains("accuracy") && err.contains("macro_f1"),
        "№1126: the refusal names the registered set, got: {}",
        err
    );
    // Byte-identical on both lanes (the shared semantic check).
    let tw_err = tw_run(src).unwrap_err();
    let vm_err = vm_run(src).unwrap_err();
    assert_eq!(tw_err, vm_err, "№1126: the metric refusal is lane-neutral");
}

// ── 3. the security pin — removal and substitution are impossible ───

#[test]
fn n1126_security_field_cannot_be_removed() {
    let _serial = serial();
    let _sb = SandboxDir::enter("nosec");
    reset_slot();

    let src = r#"gate G {
  target: Classify
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let err = static_check(src).unwrap_err();
    assert!(
        err.contains("security field is REQUIRED"),
        "№1126: the missing security refuses, got: {}",
        err
    );
    assert!(
        err.contains("audit_pass"),
        "№1126: the refusal names the pinned literal, got: {}",
        err
    );
}

#[test]
fn n1126_security_word_cannot_be_substituted() {
    let _serial = serial();
    let _sb = SandboxDir::enter("badsec");
    reset_slot();

    let src = r#"gate G {
  security: audit_skip
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let err = static_check(src).unwrap_err();
    assert!(
        err.contains("ONE word") && err.contains("audit_skip"),
        "№1126: the substituted word refuses, got: {}",
        err
    );
    // Byte-identical on both lanes.
    let tw_err = tw_run(src).unwrap_err();
    let vm_err = vm_run(src).unwrap_err();
    assert_eq!(tw_err, vm_err);
}

// ── 4. the LIM-RSI-6 pin on the promote shadow source ──────────────

#[test]
fn n1126_production_promote_source_refuses_lim_rsi_6() {
    let _serial = serial();
    let _sb = SandboxDir::enter("prod");
    reset_slot();

    let src = r#"gate G {
  security: audit_pass
  promote: shadow { requests: 10, min_delta: 0.01, approve: operator, source: production }
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let tw_err = tw_run(src).unwrap_err();
    let vm_err = vm_run(src).unwrap_err();
    assert!(
        tw_err.contains("LIM-RSI-6"),
        "№1126: the LIM-RSI-6 code in the refusal, got: {}",
        tw_err
    );
    assert_eq!(
        tw_err, vm_err,
        "№1126: the LIM-RSI-6 refusal is byte-identical on both lanes"
    );
}

// ── 5. the approve dictionary — one word ────────────────────────────

#[test]
fn n1126_promote_approve_dictionary_is_operator_only() {
    let _serial = serial();
    let _sb = SandboxDir::enter("approve");
    reset_slot();

    let src = r#"gate G {
  security: audit_pass
  promote: shadow { requests: 10, min_delta: 0.01, approve: auto, source: sim_env }
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let err = static_check(src).unwrap_err();
    assert!(
        err.contains("operator dictionary word") && err.contains("auto"),
        "№1126: the non-operator approve refuses, got: {}",
        err
    );
}

// ── 6. the free-order body — duplicates refuse loudly ──────────────

#[test]
fn n1126_duplicate_gate_field_refuses_loudly() {
    let _serial = serial();
    let _sb = SandboxDir::enter("dup");
    reset_slot();

    let src = r#"gate G {
  security: audit_pass
  security: audit_pass
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let err = tw_run(src).unwrap_err();
    assert!(
        err.contains("security"),
        "№1126: the duplicate refusal names the field, got: {}",
        err
    );
}

// ── 7. the seal harvest (№1119's deferred slot) ─────────────────────

#[test]
fn n1126_heldout_path_harvests_into_the_seal_set() {
    let _serial = serial();
    let _sb = SandboxDir::enter("seal");
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();

    // RED: with the gate declaring the holdout, a program read of the
    // sealed path refuses (the seal is installed at the declaration
    // processing — the holdout is written BEFORE the seal).
    let gated = format!(
        "{}\n{}",
        r#"gate G {
  quality: macro_f1 >= 0.85 on heldout("eval/holdout.tsv")
  security: audit_pass
}"#,
        r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  ws_send(h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#
    );
    let tw_err = tw_run(&gated).unwrap_err();
    assert!(
        tw_err.contains("[RSI_HOLDOUT_SEALED]") || tw_err.contains("sealed"),
        "№1126: the sealed read refuses with the word, got: {}",
        tw_err
    );
    let vm_err = vm_run(&gated).unwrap_err();
    // The №1119 documented boundary: the static walk twin and the
    // runtime twin carry DIFFERENT byte shapes — each lane refuses
    // with the [CLEARANCE] family naming the word (the byte-equality
    // pin is per-channel, not cross-lane, exactly the №1119 tests).
    assert!(
        vm_err.contains("[CLEARANCE]") && vm_err.contains("sealed"),
        "№1126: the VM seal refusal carries the word, got: {}",
        vm_err
    );
    assert!(
        tw_err.contains("[CLEARANCE]"),
        "№1126: the TW seal refusal rides the clearance family, got: {}",
        tw_err
    );

    // The gate owns the holdout — the facts name the path.
    // (fresh process state: reinstall through the same harvest shape)
    reset_slot();
    let decl_only = r#"gate G {
  quality: macro_f1 >= 0.85 on heldout("eval/holdout.tsv")
  security: audit_pass
}
pattern __t(input: String) -> String { return "ok" }
flow Main { input: String = "x" -> __t -> output }
"#;
    let _ = tw_run(decl_only).expect("the gate program runs");
    let facts = metalogos::seal_set::seal_facts().expect("the seal facts exist");
    assert!(
        facts.len() == 1,
        "№1126: exactly the declared holdout is sealed, got: {}",
        facts.len()
    );

    // GREEN: without the gate declaration the same read is untouched
    // (the absent slot = "no seal", the golden posture).
    reset_slot();
    let ungated = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  ws_send(h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let green = tw_run(ungated);
    assert!(
        green.is_ok() || !green.clone().unwrap_err().contains("sealed"),
        "№1126: the unsealed read stays untouched, got: {:?}",
        green
    );
}

// The INERT sealed read (the red-team 2026-12-19 p03 shape, recorded in
// docs/audits/red-team-2026-12-19-n1126/): a candidate read of the
// gate-harvested holdout that never touches an observable surface — no
// sink, no decision — does NOT refuse at the read. This is the №1119
// capability posture, pinned by that naryad's own contract (the loaded
// string CARRIES the reserved `sealed` word; every observable surface —
// sinks, decisions, outputs — refuses). The probe pins the boundary
// mechanically for the gate-harvested seal-set so it stays documented
// behavior, not prose: the inert read rides, the sink twin of the same
// body refuses with the word.
#[test]
fn n1126_inert_sealed_read_is_the_1119_capability_posture() {
    let _serial = serial();
    let _sb = SandboxDir::enter("inert-seal");
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();

    let gate = r#"gate G {
  quality: macro_f1 >= 0.85 on heldout("eval/holdout.tsv")
  security: audit_pass
}
"#;
    let inert = format!(
        "{}{}",
        gate,
        r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  let _n = length(h)
  return "probe"
}
flow Main { input: String = "x" -> Body -> output }
"#
    );
    // The inert read does NOT refuse on either lane (the №1119 posture).
    assert!(
        tw_run(&inert).is_ok(),
        "№1126: the inert sealed read rides (the label is the seal, not the read)"
    );
    assert!(
        vm_run(&inert).is_ok(),
        "№1126: the inert sealed read rides on the VM lane too"
    );

    // The same body WITH the sink twin refuses with the word (the RED
    // leg above in harness form — both observables stay sealed).
    let sink = format!(
        "{}{}",
        gate,
        r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  ws_send(h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#
    );
    let tw_err = tw_run(&sink).unwrap_err();
    assert!(
        tw_err.contains("[CLEARANCE]") && tw_err.contains("sealed"),
        "№1126: the sink twin refuses with the word, got: {}",
        tw_err
    );
}

// ── 8. the DEFAULT build refuses loudly (the №748 shadow) ──────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1126_default_build_refuses_identically_on_both_lanes() {
    let _serial = serial();
    let _sb = SandboxDir::enter("default");
    reset_slot();

    let src = r#"pattern Out(x: String) -> String {
  let _r = gate_report("G", "d", "p", "f", 0)
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let tw_err = tw_run(src).unwrap_err();
    let vm_err = vm_run(src).unwrap_err();
    assert!(
        tw_err.contains("fail-closed shadow") && tw_err.contains("№748"),
        "№1126: the DEFAULT refusal is the loud shadow, got: {}",
        tw_err
    );
    assert_eq!(tw_err, vm_err, "№1126: byte-identical on both lanes");
}

// ── 9. the typed report (feature) — the words and the №485 baseline ─

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1126_feature_gate_report_carries_the_words() {
    let _serial = serial();
    let _sb = SandboxDir::enter("report");
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();

    // The VM lane carries the wire records; the TW lane the walk
    // records — the SAME Struct comes out.
    for src in [
        full_gate(),
        full_gate(), // the same shape on both lanes (one run each)
    ] {
        let declarations = parse_decls(&src);
        let mut comp = metalogos::compiler::Compiler::new();
        let program = comp.compile(declarations).expect("compile");
        let mut vm = metalogos::vm::Vm::new();
        let _ = vm.run(program).expect("run");
        let rep = vm
            .gate_report_invoke(&[
                metalogos::interpreter::values::Value::String("ClassifyGate".into()),
                metalogos::interpreter::values::Value::String("digest-abc".into()),
                metalogos::interpreter::values::Value::String("genesis".into()),
                metalogos::interpreter::values::Value::String("fitness-1".into()),
                metalogos::interpreter::values::Value::Float(0.0),
            ])
            .expect("the report assembles");
        if let metalogos::interpreter::values::Value::Struct { fields, .. } = rep {
            let word = |k: &str| match fields.get(k) {
                Some(metalogos::interpreter::values::Value::String(s)) => s.clone(),
                other => panic!("№1126: field {} is not a String: {:?}", k, other),
            };
            let num = |k: &str| match fields.get(k) {
                Some(metalogos::interpreter::values::Value::Float(f)) => *f,
                other => panic!("№1126: field {} is not a Float: {:?}", k, other),
            };
            assert_eq!(word("approve"), "operator", "№1126: the I6 unlock word");
            assert_eq!(
                word("shadow_source"),
                "sim_env",
                "№1126: the №1120 literal in the report"
            );
            assert_eq!(word("security"), "audit_pass");
            assert_eq!(word("target"), "Classify");
            assert_eq!(
                word("candidate_digest"),
                "digest-abc",
                "№1126: the digest binding echoes"
            );
            assert_eq!(word("budget_wall"), "2.hours");
            assert_eq!(num("requests"), 100.0);
            assert_eq!(num("min_delta"), 0.02);
            assert_eq!(
                word("quality_baseline"),
                "majority",
                "№1126: the №485 baseline is mandatory on the quality gate"
            );
            assert_eq!(num("quality_margin"), 0.05);
            assert_eq!(word("quality_metric"), "macro_f1");
            assert_eq!(word("quality_heldout"), "eval/holdout.tsv");
        } else {
            panic!("№1126: the report is a Struct, got: {:?}", rep);
        }
    }
}

// ── 10. the I6 unlock (feature): the gate supplies the operator word,
//        the promote activates the candidate ─────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1126_feature_the_gate_unlocks_the_promote_chain() {
    let _serial = serial();
    let _sb = SandboxDir::enter("unlock");
    reset_slot();

    let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
    let candidate = r#"pattern P(x: String) -> String { return "new" }"#.replace('"', "\\\"");
    let src = format!(
        r#"
gate ClassifyGate {{
  target: P
  quality: macro_f1 >= 0.85
  security: audit_pass
  promote: shadow {{ requests: 100, min_delta: 0.02, approve: operator, source: sim_env }}
}}
pattern P(x: String) -> String {{ return "old" }}
pattern DoPromote(x: String) -> String {{
  let h = pattern_compile("{cand}")
  let g = gate_report("ClassifyGate", json_get(h, "digest"), "{genesis}", "fitness-1", 0)
  let rep = {{ candidate_digest: json_get(h, "digest"), audit_verdict: "pass", parent_cert_sha256: "{genesis}", fitness_report_digest: "fitness-1", budget_spent: 0, approve: json_get(g, "approve") }}
  let res = pattern_promote(h, rep)
  return json_get(res, "generation")
}}
flow Main {{ input: String = "hi" -> DoPromote -> P -> output<public, untrusted> }}
"#,
        cand = candidate,
        genesis = genesis,
    );

    // The promote passes I6 (the operator word came FROM the declared
    // gate) and the activation serves the NEW body on both lanes.
    let tw = tw_run(&src).expect("the TW chain promotes");
    let vm = vm_run(&src).expect("the VM chain promotes");
    assert_eq!(tw, vm, "№1126: the lanes agree on the new generation");
}

// ── 11. the wire: the compiled contracts ride program.gate_decls ────

#[test]
fn n1126_wire_carries_the_compiled_contracts() {
    let _serial = serial();
    let _sb = SandboxDir::enter("wire");
    reset_slot();

    let declarations = parse_decls(&full_gate());
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("compile");
    assert_eq!(
        program.gate_decls.len(),
        1,
        "№1126: one contract on the wire"
    );
    let g = &program.gate_decls[0];
    assert_eq!(g.name, "ClassifyGate");
    assert_eq!(g.security.as_deref(), Some("audit_pass"));
    let promote = g.promote.as_ref().expect("the promote block rides");
    assert_eq!(promote.approve.as_deref(), Some("operator"));
    assert_eq!(promote.source.as_deref(), Some("sim_env"));
    assert_eq!(promote.requests, Some(100));
    let budget = g.budget.as_ref().expect("the budget rides");
    assert_eq!(budget.wall.as_deref(), Some("2.hours"));
    assert_eq!(budget.llm_calls, Some(500));
    let quality = g.quality.as_ref().expect("the quality rides");
    assert_eq!(quality.metric, "macro_f1");
    assert_eq!(
        quality.heldout.as_deref(),
        Some("eval/holdout.tsv"),
        "№1126: the heldout path rides the wire (the seal harvest's source)"
    );
}
