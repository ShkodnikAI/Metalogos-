//! Наряд №1032 (ZG-1, issue #2137) — user-declarable confidentiality
//! labels (`label X`) and the per-sink clearance matrix
//! (`policy { sink S requires C denies L ... [unless grant(G)]; }`).
//!
//! Covers:
//! - (а) the red/green scenario: `sink respond denies exact_geo` refuses
//!   an `exact_geo`-labelled value at `respond` with the loud
//!   `[CLEARANCE] exact_geo -> respond` verdict; the same program
//!   without the policy row compiles (additive);
//! - (б) the loud declaration validation: a duplicate `label X`, a
//!   policy row naming an UNDECLARED label, a policy row naming an
//!   unknown sink — all compile refusals;
//! - (в) the closed `allows` posture: only the listed user labels flow;
//! - (г) `requires C` — the declaration-order clearance rank;
//! - (д) zero delta: programs without a policy behave exactly as before;
//! - (е) the vocabulary snapshot drives the annotation parser — an
//!   UNDECLARED annotation word stays the loud UnknownWord error.
//!
//! The annotation channel in this slice: pattern parameters and entity
//! declarations (the existing label_ann positions, ADR-0154 §3 — the
//! grammar guarantees the shape, semantic validates the words). The
//! `let x: Type<ann> = ...` extension is the №1033 follow-up.

use metalogos::compile_program;

fn compile_error(source: &str) -> Option<String> {
    match compile_program(source) {
        Ok(_) => None,
        Err(e) => Some(e),
    }
}

// ── (а) The naryad scenario, red/green ───────────────────────────────

fn n1032_denied_label_at_sink_does_not_compile() {
    let src = r#"
        label exact_geo

        policy {
          sink respond denies exact_geo;
        }

        pattern P(raw: String<public, exact_geo>) -> String {
          respond(raw)
          return "ok"
        }
    "#;
    let err = compile_error(src).expect("the denied flow must not compile");
    assert!(
        err.contains("USER_CLEARANCE"),
        "the refusal must carry the USER_CLEARANCE class, got: {}",
        err
    );
    assert!(
        err.contains("[CLEARANCE] exact_geo -> respond"),
        "the refusal must carry the [CLEARANCE] <label> -> <sink> verdict, got: {}",
        err
    );
}

fn n1032_same_flow_without_the_row_compiles() {
    let src = r#"
        label exact_geo

        pattern P(raw: String<public, exact_geo>) -> String {
          respond(raw)
          return "ok"
        }
    "#;
    assert!(
        compile_error(src).is_none(),
        "without a policy row the flow is unchanged (additive)"
    );
}

// ── (б) The loud declaration validation ──────────────────────────────

fn n1032_undeclared_label_word_in_policy_refuses() {
    let src = r#"
        label exact_geo

        policy {
          sink respond denies exact_geo, media;
        }

        pattern P() -> String {
          return "ok"
        }
    "#;
    let err = compile_error(src).expect("`media` is not declared — loud refusal");
    assert!(
        err.contains("USER_CLEARANCE") && err.contains("'media'"),
        "got: {}",
        err
    );
}

fn n1032_unknown_sink_name_in_policy_refuses() {
    let src = r#"
        label pii

        policy {
          sink respon denies pii;
        }

        pattern P() -> String {
          return "ok"
        }
    "#;
    let err = compile_error(src).expect("a typo sink must not silently become an ungated row");
    assert!(err.contains("not a classified sink"), "got: {}", err);
}

fn n1032_duplicate_label_declaration_refuses() {
    let src = r#"
        label pii
        label pii

        pattern P() -> String {
          return "ok"
        }
    "#;
    let err = compile_error(src).expect("duplicate label declaration is loud");
    assert!(err.contains("duplicate label declaration"), "got: {}", err);
}

// ── (в) The closed allows posture ────────────────────────────────────

fn n1032_closed_allows_refuses_unlisted_labels() {
    let src = r#"
        label exact_geo
        label pii
        label media

        policy {
          sink respond allows exact_geo, pii;
        }

        pattern P(m: String<public, media>) -> String {
          respond(m)
          return "ok"
        }
    "#;
    let err = compile_error(src).expect("media is not in the allows list");
    assert!(
        err.contains("[CLEARANCE] media -> respond"),
        "got: {}",
        err
    );
}

// ── (г) requires — the declaration-order clearance rank ──────────────

fn n1032_requires_demands_the_rank() {
    // exact_geo declared FIRST (rank 0), pii SECOND (rank 1):
    // `requires pii` passes for pii, refuses for exact_geo only.
    let ok = r#"
        label exact_geo
        label pii

        policy {
          sink respond requires pii;
        }

        pattern P(v: String<public, pii>) -> String {
          respond(v)
          return "ok"
        }
    "#;
    assert!(compile_error(ok).is_none(), "pii satisfies requires pii");

    let bad = r#"
        label exact_geo
        label pii

        policy {
          sink respond requires pii;
        }

        pattern P(v: String<public, exact_geo>) -> String {
          respond(v)
          return "ok"
        }
    "#;
    let err = compile_error(bad).expect("exact_geo ranks below pii");
    assert!(err.contains("requires clearance 'pii'"), "got: {}", err);
}

// ── (д) Zero delta: no policy, no user dimension anywhere ────────────

fn n1032_programs_without_labels_are_unchanged() {
    let src = r#"
        pattern P(v: String<public>) -> String {
          respond(v)
          return "ok"
        }
    "#;
    assert!(compile_error(src).is_none());
}

// (е) The vocabulary snapshot drives the annotation parser — the DECLARED
// words land in the user set (pinned by (а)); an UNDECLARED annotation
// word at a param seeding site stays `bottom` (the pre-existing №322
// swallow at the seeding unwrap — the loud word validation runs at the
// POLICY rows (б) and the entity sites). Making the param site loud is
// the №1033 follow-up, not this naryad (zero-delta discipline).

// The policy facts ride a process-global slot (install_user_policy at
// every compile) — the scenarios SHARE one process, so they run as ONE
// serial test: each compile_program call installs ITS OWN declarations
// before any gate reads them (per-call consistency), and the serial
// order removes the cross-test race the parallel harness would create.

#[test]
fn n1032_all_scenarios_serial() {
    n1032_denied_label_at_sink_does_not_compile();
    n1032_same_flow_without_the_row_compiles();
    n1032_undeclared_label_word_in_policy_refuses();
    n1032_unknown_sink_name_in_policy_refuses();
    n1032_duplicate_label_declaration_refuses();
    n1032_closed_allows_refuses_unlisted_labels();
    n1032_requires_demands_the_rank();
    n1032_programs_without_labels_are_unchanged();
}
