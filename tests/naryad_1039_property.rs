// ── tests/naryad_1039_property.rs ───────────────────────────────────────
// Наряд №1039 (ZG-8, gh#2144, P2, [core][security][testing]): the
// clearance-matrix property harness — the №1032 matrix held by PROPERTY.
//
// THE WAVE CONTRACT: «мутация policy валит прогон» — the mutation is
// demonstrated HERE by the fixture pair: the POSITIVE fixture (the deny
// row declared) confirms the row on the machine; the MUTATED fixture (the
// row dropped) confirms ZERO refusals — the positive's assertion turns
// red, i.e. the mutation breaks the run. THE SEED: the pair visit order is
// a deterministic function of the seed (the same seed ⇒ the same order;
// the report is reproducible).

use metalogos::property::{property_holds, run_clearance_matrix_property};

const POSITIVE: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/property/clearance_matrix_positive.mlog"
));
const MUTATED: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/examples/property/clearance_matrix_mutated.mlog"
));

#[test]
fn n1039_positive_fixture_holds_and_confirms_row() {
    let report = run_clearance_matrix_property(POSITIVE, &[], &[], 1).expect("the sweep runs");
    assert!(
        property_holds(&report),
        "the positive fixture must hold: {report:?}"
    );
    assert_eq!(report.pairs_total, 1, "one declared label × one row sink");
    assert_eq!(
        report.refusals_confirmed, 1,
        "the deny row's verdict is machine-confirmed — THE assertion the mutation breaks"
    );
    assert_eq!(report.allows_confirmed, 0, "no rowless pairs in the vocab");
    assert_eq!(report.counterexamples.len(), 0);
}

#[test]
fn n1039_mutated_fixture_breaks_the_run() {
    let report = run_clearance_matrix_property(MUTATED, &[], &[], 1).expect("the sweep runs");
    assert!(
        property_holds(&report),
        "the mutated policy itself is consistent (nothing declared — nothing to break)"
    );
    assert_eq!(
        report.refusals_confirmed, 0,
        "THE MUTATION PROOF: zero refusals confirmed — the positive's assertion \
         (refusals >= 1) turns RED on this fixture, i.e. the mutation of the \
         policy breaks the run (the wave contract)"
    );
    assert_eq!(report.pairs_total, 0, "no rows — no vocabulary, no pairs");
}

#[test]
fn n1039_seed_determinism_same_seed_same_order() {
    let a = run_clearance_matrix_property(POSITIVE, &[], &[], 42).expect("a");
    let b = run_clearance_matrix_property(POSITIVE, &[], &[], 42).expect("b");
    assert_eq!(a.order, b.order, "the same seed pins the same visit order");
    assert_eq!(a.pairs_total, b.pairs_total);
}

#[test]
fn n1039_seed_reorders_pairs_and_overrides_narrow_vocab() {
    // The wider synthetic vocabulary: two labels × two sinks via the
    // overrides — the seed shuffles deterministically; a different seed
    // reorders (the pairs >= 4 make a same-order collision unlikely and
    // the test asserts on the ORDER VECTOR, not on a lucky match).
    let src = r#"
label alpha
label beta

policy {
  sink respond denies alpha;
  sink print denies beta;
}
"#;
    let labels = vec!["alpha".to_string(), "beta".to_string()];
    let sinks = vec!["respond".to_string(), "print".to_string()];
    let a = run_clearance_matrix_property(src, &labels, &sinks, 7).expect("a");
    let b = run_clearance_matrix_property(src, &labels, &sinks, 8).expect("b");
    assert_eq!(a.pairs_total, 4, "2 labels × 2 sinks");
    assert_eq!(a.order.len(), 4);
    assert_ne!(a.order, b.order, "a different seed reorders the pairs");
    // The property holds on the well-formed matrix (both deny rows
    // machine-confirmed; the rowless pairs allow).
    assert!(property_holds(&a), "the well-formed matrix holds: {a:?}");
    assert_eq!(a.refusals_confirmed, 2, "both deny rows confirmed");
    assert_eq!(a.allows_confirmed, 2, "the rowless pairs allow");
}
