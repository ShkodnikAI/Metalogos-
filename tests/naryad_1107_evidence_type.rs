// ── Naryad №1107 (MX-008, issue #2311): the attempt's evidence is a ──
// ── STRING — the ADR-0235 §2.2 clarification (the variant (а))       ──
//
// The trap (reproduced on the Stapel binary 0.42.0): the TICKET's
// `evidence` is the accumulated LIST, the ATTEMPT's `evidence` is a
// STRING (one fact link or the joined text of one attempt's facts) —
// the attempt with a sequence evidence refuses
// `[WAVE_CONTRACT] … invalid type: sequence, expected a string`. The
// validator text is UNCHANGED by this naryad (the variant (а) is
// documentation only — ADR-0235 stays Proposed, the (а)/(б) choice is
// the owner's §2.2 acceptance point); the battery PINS the refusal and
// the asymmetry so the next consumer does not step on the same rake.
//
// MUTATION CONTRACTS: accept the sequence form in from_json_value → the
// refusal tests go red; drop the apply_attempt append → the asymmetry
// test goes red; a lane that diverges on the refusal → the both-lane
// test goes red.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use metalogos::waves::{WaveAttempt, WaveDocument};

static FILE_LOCK: Mutex<()> = Mutex::new(());

fn lock_file() -> MutexGuard<'static, ()> {
    FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn tickets() -> &'static str {
    r#"[{"id": "t"}]"#
}

#[test]
fn n1107_sequence_evidence_refuses_with_the_named_type() {
    let _lock = lock_file();
    let attempt = serde_json::json!({
        "ticket": "t",
        "outcome": "ok",
        "evidence": ["a", "b"]
    });
    let err = WaveAttempt::from_json_value(&attempt)
        .expect_err("the sequence evidence refuses");
    assert!(err.starts_with("[WAVE_CONTRACT] "), "{}", err);
    assert!(
        err.contains("the attempt is an object"),
        "the refusal carries the closed attempt schema: {}",
        err
    );
    assert!(
        err.contains("expected a string"),
        "the refusal NAMES the string type (ADR-0235 §2.2): {}",
        err
    );
}

#[test]
fn n1107_string_evidence_passes_and_appends_to_the_ticket_list() {
    let _lock = lock_file();
    let attempt = WaveAttempt::from_json_value(&serde_json::json!({
        "ticket": "t",
        "outcome": "ok",
        "evidence": "the PR #2305 link"
    }))
    .expect("the string evidence constructs");
    let doc = WaveDocument::from_json_str(tickets()).expect("the ticket document");
    let updated = doc.apply_attempt(&attempt).expect("the attempt applies");
    let t = updated
        .tickets
        .iter()
        .find(|t| t.id == "t")
        .expect("the ticket survives");
    assert_eq!(
        t.evidence,
        vec!["the PR #2305 link".to_string()],
        "the attempt's string evidence APPENDS to the ticket's accumulated list — the documented asymmetry"
    );
}

#[test]
fn n1107_the_refusal_is_identical_on_both_lanes() {
    let _lock = lock_file();
    // The .mlog surface: the attempt JSON rides the second wave_plan
    // argument; the try-result carries error.code + error.message.
    let attempt_json = r#"{"ticket":"t","outcome":"ok","evidence":["a","b"]}"#;
    let source = format!(
        "pattern Plan(tickets: String) -> String {{\n  let r = try wave_plan(tickets, \"{}\")\n  return r.error.code + \"|\" + r.error.message\n}}\nflow Main {{ input: String = \"[{{\\\"id\\\": \\\"t\\\"}}]\" -> Plan -> output<public, untrusted> }}\n",
        attempt_json.replace('\\', "\\\\").replace('"', "\\\"")
    );
    metalogos::parser::parse(&source)
        .expect("the probe parses — a probe that does not parse is not evidence");
    let run = |lane: Result<Option<String>, String>| -> String {
        lane.expect("the lane runs the probe")
            .expect("the program returns")
    };
    let tw = run(metalogos::run_program(&source));
    let vm = run(vm_run(&source));
    for (lane, out) in [("TW", &tw), ("VM", &vm)] {
        assert!(
            out.contains("WAVE_CONTRACT"),
            "{}: the refusal code surfaces: {}",
            lane,
            out
        );
        assert!(
            out.contains("expected a string"),
            "{}: the refusal names the string type: {}",
            lane,
            out
        );
    }
    assert_eq!(tw, vm, "the refusal text is byte-identical on both lanes");
}

fn vm_run(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}
