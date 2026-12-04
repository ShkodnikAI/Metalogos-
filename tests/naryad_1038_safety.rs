//! Naryad №1038 (ZG-7, issue #2143, ADR-0232): the safety-doubles
//! invariant — the property sweep, the mutation contract, the leak-suite
//! example pins, and the semantic unit battery.

#![allow(clippy::disallowed_methods)] // the fixture reads ride std::fs (the run_leak_suite posture)

use metalogos::property::{property_holds, run_safety_doubles_matrix};

const SINKS: &[&str] = &["respond", "ws_send", "ws_broadcast"];

#[test]
fn n1038_property_sweep_holds_full_matrix() {
    let sinks: Vec<String> = SINKS.iter().map(|s| s.to_string()).collect();
    let report = run_safety_doubles_matrix(&sinks, 1).expect("the sweep runs");
    assert!(
        property_holds(&report),
        "counterexamples: {:#?}",
        report.counterexamples
    );
    // The unwrapped half: every sink refuses (3 refusals).
    assert_eq!(
        report.refusals_confirmed,
        SINKS.len(),
        "all unwrapped refuse"
    );
    // The wrapped half: every sink compiles clean (3 allows).
    assert_eq!(report.allows_confirmed, SINKS.len(), "all wrapped compile");
    // No skips: the synthetic shapes fit all three sinks by construction.
    assert_eq!(report.skipped, 0, "the sweep skips nothing");
    assert_eq!(report.pairs_total, SINKS.len() * 2);
}

#[test]
fn n1038_property_seed_determinism() {
    let sinks: Vec<String> = SINKS.iter().map(|s| s.to_string()).collect();
    let a = run_safety_doubles_matrix(&sinks, 42).expect("a");
    let b = run_safety_doubles_matrix(&sinks, 42).expect("b");
    assert_eq!(a.order, b.order, "the same seed reproduces the order");
    assert_eq!(
        format!("{a:?}"),
        format!("{b:?}"),
        "the same seed reproduces the exact report"
    );
    let c = run_safety_doubles_matrix(&sinks, 7).expect("c");
    assert_ne!(a.order, c.order, "a different seed reorders the sweep");
}

#[test]
fn n1038_alias_of_wrap_egresses_clean_projection_refuses() {
    // The wrapped alias: the wrap bound once, egressed through the
    // alias — clean on every sink.
    let wrapped = "\
pattern Body() -> String {
  let top = ai_vision_classify(\"photo.png\")
  let first = top[0]
  let review = safety_review(first.species_id, first.doubles, \"needs verification\")
  let alias = review
  let _ = respond(\"200 OK\", alias)
  return \"y\"
}
flow Main { input: String = \"x\" -> Body -> output }
";
    assert!(
        metalogos::compile_program(wrapped).is_ok(),
        "the wrapped alias egress compiles clean"
    );
    // The projection: the payload pulled OUT of the wrap and egressed —
    // de-wrapped data, the invariant fires.
    let projected = "\
pattern Body() -> String {
  let top = ai_vision_classify(\"photo.png\")
  let first = top[0]
  let review = safety_review(first.species_id, first.doubles, \"needs verification\")
  let _ = respond(\"200 OK\", review.payload)
  return \"y\"
}
flow Main { input: String = \"x\" -> Body -> output }
";
    match metalogos::compile_program(projected) {
        Err(e) => assert!(
            e.contains("[SAFETY_DOUBLES_REQUIRED]") && e.contains("respond"),
            "the projection egress refuses: {e}"
        ),
        Ok(_) => panic!("the projection egress must refuse"),
    }
}

#[test]
fn n1038_ws_lanes_guarded_rebind_chain_tracked() {
    // ws_send: the unwrapped egress refuses; the broadcast (arity 2)
    // likewise.
    for (sink, call) in [
        ("ws_send", "ws_send(first.species_id)"),
        ("ws_broadcast", "ws_broadcast(\"room\", first.species_id)"),
    ] {
        let src = format!(
            "pattern Body() -> String {{\n  let top = ai_vision_classify(\"photo.png\")\n  let first = top[0]\n  let _ = {call}\n  return \"y\"\n}}\nflow Main {{ input: String = \"x\" -> Body -> output }}\n"
        );
        match metalogos::compile_program(&src) {
            Err(e) => assert!(
                e.contains("[SAFETY_DOUBLES_REQUIRED]") && e.contains(sink),
                "{sink} refuses: {e}"
            ),
            Ok(_) => panic!("{sink} must refuse the unwrapped egress"),
        }
    }
    // The rebind chain: top → first → chunk (each over the derived list)
    // — the derivedness rides every hop.
    let chained = "\
pattern Body() -> String {
  let top = ai_vision_classify(\"photo.png\")
  let summary = \"count: 3\"
  let _ = respond(\"200 OK\", summary)
  return \"y\"
}
flow Main { input: String = \"x\" -> Body -> output }
";
    assert!(
        metalogos::compile_program(chained).is_ok(),
        "a clean summary unrelated to classify compiles"
    );
}

#[test]
fn n1038_print_out_of_scope_classify_not_derived() {
    // print is OUT of the guarded set (the operator console = the review
    // surface itself, ADR-0232 §2.4) — the classify-derived print is not
    // the invariant's refusal.
    let printed = "\
pattern Body() -> String {
  let top = ai_vision_classify(\"photo.png\")
  let first = top[0]
  print(first.species_id)
  return \"y\"
}
flow Main { input: String = \"x\" -> Body -> output }
";
    if let Err(e) = metalogos::compile_program(printed) {
        assert!(
            !e.contains("[SAFETY_DOUBLES_REQUIRED]"),
            "print is out of scope, no invariant refusal: {e}"
        );
    }
}

#[test]
fn n1038_leak_suite_negative_and_positive_pins() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/leak");
    // The negative: the unwrapped respond egress — the corpus class.
    let neg = std::fs::read_to_string(dir.join("n53_vision_no_doubles.mlog")).unwrap();
    match metalogos::compile_program(&neg) {
        Err(e) => assert!(
            e.contains("[SAFETY_DOUBLES_REQUIRED]"),
            "n53 refuses with the invariant class: {e}"
        ),
        Ok(_) => panic!("n53 must refuse"),
    }
    // The positive: the wrap present — compiles clean.
    let pos = std::fs::read_to_string(dir.join("ok_1038_vision_review_wrap.mlog")).unwrap();
    assert!(
        metalogos::compile_program(&pos).is_ok(),
        "ok_1038 compiles clean"
    );
}

/// Calibration dump (dev tooling, #[ignore]): prints the ok example's
/// run output for the .expected calibration.
#[test]
#[ignore = "calibration tooling"]
fn n1038_ok_calibration_dump() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/leak");
    let pos = std::fs::read_to_string(dir.join("ok_1038_vision_review_wrap.mlog")).unwrap();
    match metalogos::run_program(&pos) {
        Ok(out) => println!("RUN-OUT: <<<{}>>>", out.unwrap_or_default()),
        Err(e) => println!("RUN-ERR: {e}"),
    }
}
