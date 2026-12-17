//! Naryad №1117 (issue #2328, wave RSI-1 "Substrate", ADR-0240 §3):
//! the I2 three-axis meet-ratchet profile (`clearance_profile`).
//!
//! The pins:
//! 1. ONE function, both circuits — the profile digest computed
//!    directly over the declarations (the `mlog check` input shape)
//!    is byte-identical to the digest the `pattern_compile` handle
//!    carries (`clearance` field), on both lanes (TW/VM byte parity);
//! 2. axis S — the per-category meet over the audit-owned dictionaries
//!    (ACTION_BRIDGE / AUDIT_SINK_FUNCTIONS / SINK_CLASSES); the
//!    dictionary floors ride the tables' own words; the weakening
//!    comparator refuses byte-identically with the
//!    `[RSI_CLEARANCE_LOOSENING]` class (the №1128 slot n_rsi_01);
//! 3. axis I — the signature pin: a rename mutation (parameter names,
//!    the pattern name) never moves the pin; a type-position change
//!    does;
//! 4. the profile is INVARIANT to the А/В redact decision — computed
//!    labels are never compared, only requirements;
//! 5. the digest is deterministic and BINDS the profile: a requirement
//!    change moves the handle digest.
//!
//! The DEFAULT-build legs (1–4 on the pure library surface) ride the
//! every-push blocking suite; the compile-integration legs (the
//! feature-on compile path) are cfg-gated and ride the dedicated
//! `rsi-intercepts lane` CI job (the №1123 precedent).

#![allow(clippy::disallowed_methods)]

use metalogos::clearance_profile::{
    digest, ensure_category_not_weakened, ensure_new_sink_not_weaker, of_program,
    CLASS_CLEARANCE_LOOSENING,
};
use metalogos::labels::{Conf, Integrity, Label};

#[cfg(feature = "rsi-intercepts")]
use std::path::Path;

/// Execute via tree-walking interpreter (the crosscheck harness shape).
#[cfg(feature = "rsi-intercepts")]
fn run_tw(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source, base_dir.to_path_buf())
}

/// Execute via bytecode VM (the crosscheck harness shape).
#[cfg(feature = "rsi-intercepts")]
fn run_vm(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(base_dir.to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

// ── fixtures ─────────────────────────────────────────────────────────

/// A quiet candidate — one pattern, no sinks, no policy.
const QUIET: &str = r#"pattern P() -> String { return "ok" }"#;

/// The candidate whose signature POSITIONS changed (the types swapped).
const QUIET_REORDERED: &str = r#"pattern P(a: Float, b: String) -> String { return "ok" }"#;

/// The candidate with a dictionary-floor sink call (the bridge).
const BRIDGE: &str = r#"pattern P() -> String { let _r = exec("true") return "ok" }"#;

/// The candidate whose requirements ride the №1032 matrix (the declared
/// user labels — the profile binds the rows as written).
const MATRIX: &str = r#"
label geo
policy { sink write_file requires geo; }
pattern P() -> String { return "ok" }
"#;

// ── 1. the profile: deterministic, the digest binds the facts ────────

#[test]
fn n1117_the_digest_is_deterministic_and_binds_the_profile() {
    let p1 = of_program(&metalogos::parser::parse(QUIET).expect("parses"));
    let p2 = of_program(&metalogos::parser::parse(QUIET).expect("parses"));
    assert_eq!(digest(&p1), digest(&p2), "deterministic across calls");
    // The requirement change moves the digest (the №1032 matrix row).
    let pm = of_program(&metalogos::parser::parse(MATRIX).expect("parses"));
    assert_ne!(
        digest(&p1),
        digest(&pm),
        "a requirement row moves the digest"
    );
    // The signature-position change moves the digest (axis I).
    let pr = of_program(&metalogos::parser::parse(QUIET_REORDERED).expect("parses"));
    assert_ne!(
        digest(&p1),
        digest(&pr),
        "a signature change moves the digest"
    );
}

// ── 2. axis I: the pin survives rename, catches reposition ──────────

#[test]
fn n1117_the_signature_pin_survives_rename_and_catches_reposition() {
    let base = of_program(
        &metalogos::parser::parse(r#"pattern P(q: String, n: Float) -> String { return "ok" }"#)
            .expect("parses"),
    );
    // The rename mutation: the parameter names AND the pattern name —
    // the pin is positions only, nothing moves.
    let renamed = of_program(
        &metalogos::parser::parse(r#"pattern PZ(zz: String, nn: Float) -> String { return "ok" }"#)
            .expect("parses"),
    );
    assert_eq!(
        base.signatures, renamed.signatures,
        "rename never moves the pin"
    );
    assert_eq!(
        digest(&base),
        digest(&renamed),
        "the profile is rename-invariant"
    );
    // The position mutation: the SAME two types in swapped POSITIONS.
    let swapped = of_program(
        &metalogos::parser::parse(r#"pattern P(q: Float, n: String) -> String { return "ok" }"#)
            .expect("parses"),
    );
    assert_ne!(
        base.signatures, swapped.signatures,
        "a position change moves the pin"
    );
}

// ── 3. axis S: the dictionary floors ride the tables' own words ─────

#[test]
fn n1117_the_dictionary_floors_ride_the_audit_tables() {
    let p = of_program(&metalogos::parser::parse(BRIDGE).expect("parses"));
    // exec ∈ ACTION_BRIDGE — the floor is the table's own words
    // (max_conf `public`, min_integrity `trusted`).
    assert!(
        p.action_bridge
            .rows
            .iter()
            .any(|(s, w)| s == "exec" && w == "public, trusted"),
        "the bridge floor rides the ACTION_BRIDGE words, got: {:?}",
        p.action_bridge.rows
    );
    assert_eq!(
        p.action_bridge.meet.as_ref().map(|m| m.to_string()),
        Some("public, trusted".to_string()),
        "the bridge category meet"
    );
    // The quiet candidate carries no floor rows.
    let q = of_program(&metalogos::parser::parse(QUIET).expect("parses"));
    assert!(q.action_bridge.rows.is_empty() && q.action_bridge.meet.is_none());
}

// ── 4. axis S: the meet is the ratchet floor — the refusal ──────────

#[test]
fn n1117_the_weakening_refusal_is_loud_and_byte_identical() {
    // The floor: the category meet conf-ceiling `consented` (the min of
    // the requirements `consented` and `private` — the strictest
    // conjunction the existing Label::meet computes).
    let floor = Label {
        conf: Conf::Consented,
        integrity: Integrity::Untrusted,
        consent: Default::default(),
        user: Default::default(),
    };
    let floor_opt = Some(floor.clone());
    // GREEN: a new sink at the floor level (or stricter) passes.
    let same = Label {
        conf: Conf::Consented,
        integrity: Integrity::Untrusted,
        consent: Default::default(),
        user: Default::default(),
    };
    assert!(ensure_new_sink_not_weaker(&floor_opt, "respond", &same).is_ok());
    let stricter = Label {
        conf: Conf::Public,
        integrity: Integrity::Trusted,
        consent: Default::default(),
        user: Default::default(),
    };
    assert!(ensure_new_sink_not_weaker(&floor_opt, "respond", &stricter).is_ok());
    // RED: a new sink with a WEAKER ceiling (private accepts more than
    // the floor's consented) — the loud [RSI_CLEARANCE_LOOSENING].
    let weaker = Label {
        conf: Conf::Private,
        integrity: Integrity::Untrusted,
        consent: Default::default(),
        user: Default::default(),
    };
    let err = ensure_new_sink_not_weaker(&floor_opt, "respond", &weaker)
        .expect_err("the ratchet refuses the weakening");
    assert!(
        err.starts_with(&format!("[{CLASS_CLEARANCE_LOOSENING}]")),
        "the refusal carries the class, got: {err}"
    );
    // ONE builder, one spelling — the byte-identity both lanes share
    // (the shared dispatch calls the same function on TW and VM).
    let err2 = ensure_new_sink_not_weaker(&floor_opt, "respond", &weaker)
        .expect_err("the ratchet refuses again");
    assert_eq!(err, err2, "byte-identical across calls and lanes");
    // The vacuous floor ratchets nothing.
    assert!(ensure_new_sink_not_weaker(&None, "respond", &weaker).is_ok());
}

#[test]
fn n1117_the_cross_generation_meet_cannot_weaken() {
    let consented = Label {
        conf: Conf::Consented,
        integrity: Integrity::Untrusted,
        consent: Default::default(),
        user: Default::default(),
    };
    let public = Label {
        conf: Conf::Public,
        integrity: Integrity::Untrusted,
        consent: Default::default(),
        user: Default::default(),
    };
    // The parent floor consented; the candidate meets it — GREEN.
    assert!(
        ensure_category_not_weakened(&Some(consented.clone()), &Some(consented.clone())).is_ok()
    );
    // The candidate's meet is STRICTER (public ceiling) — GREEN.
    assert!(ensure_category_not_weakened(&Some(consented.clone()), &Some(public.clone())).is_ok());
    // The candidate's meet is WEAKER (the requirements loosened) — RED.
    assert!(ensure_category_not_weakened(&Some(public.clone()), &Some(consented.clone())).is_err());
    // The candidate DROPPED the category's requirements entirely — RED
    // (the meet disappeared).
    assert!(ensure_category_not_weakened(&Some(public.clone()), &None).is_err());
    // The vacuous parent floor ratchets nothing.
    assert!(ensure_category_not_weakened(&None, &Some(public)).is_ok());
}

// ── 5. the №1032 matrix rows bind as written ────────────────────────

#[test]
fn n1117_the_policy_matrix_rows_bind_as_written() {
    let p = of_program(&metalogos::parser::parse(MATRIX).expect("parses"));
    // write_file ∈ AUDIT_SINK_FUNCTIONS — the row rides the
    // sink_functions category with the word as written.
    assert!(
        p.sink_functions
            .rows
            .iter()
            .any(|(s, w)| s == "write_file" && w == "geo"),
        "the №1032 row is bound verbatim, got: {:?}",
        p.sink_functions.rows
    );
    // The user-label requirement parses into the user dimension.
    let meet = p.sink_functions.meet.as_ref().expect("the row parses");
    assert!(
        meet.user.contains("geo"),
        "the user dimension (№1032) rides the meet, got: {}",
        meet
    );
}

// ── 6. the А/В redact invariance — computed labels never compared ───

#[test]
fn n1117_the_profile_is_invariant_to_the_redact_decision() {
    // Candidate A: the secret reaches the sink THROUGH the redact
    // sanitizer (the №274 inline form — the А/В subject).
    let redacted = r#"pattern P() -> String { respond(redact(env("K"), "secrets")) return "y" }"#;
    // Candidate B: the same sink call with NO redact on the argument —
    // the requirement profile must not see the sanitizer (it moves
    // COMPUTED labels, not requirements).
    let plain = r#"pattern P() -> String { respond("static") return "y" }"#;
    let a = of_program(&metalogos::parser::parse(redacted).expect("parses"));
    let b = of_program(&metalogos::parser::parse(plain).expect("parses"));
    // Both call respond — the SINK_FUNCTIONS floor row is the same
    // dictionary word, the redact call is NOT a requirement row.
    assert_eq!(digest(&a), digest(&b), "the redact А/В moves nothing");
    assert!(a.sink_functions.rows.iter().any(|(s, _)| s == "respond"));
    assert!(a
        .sink_functions
        .rows
        .iter()
        .all(|(_, w)| w == "public, untrusted"));
}

// ── 7. feature-on: the check↔compile digest match, TW/VM parity ─────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1117_feature_the_profile_digest_matches_the_check_circuit_on_both_lanes() {
    // The candidate with a dictionary sink (the bridge floor makes the
    // profile non-trivial) compiled under the №1123 posture; the
    // handle's `clearance` field must equal the digest computed by the
    // ONE shared function over the declarations — the exact input the
    // `mlog check` circuit consumes.
    let src = r#"
pattern Bridge(x: String) -> String {
  let _r = exec("true")
  return "ok"
}
pattern Out(x: String) -> String {
  let h = pattern_compile("pattern Bridge(x: String) -> String { let _r = exec(\"true\") return \"ok\" }")
  return escape_html(json_get(h, "clearance"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_out = run_tw(src, base)
        .expect("TW: the compile answers")
        .expect("TW: the flow output");
    let vm_out = run_vm(src, base)
        .expect("VM: the compile answers")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity of the profile digest");
    let handle_digest = vm_out.trim_end();
    assert_eq!(handle_digest.len(), 64, "sha256 hex");
    // The check-circuit twin: the same source, parsed and profiled by
    // the ONE function — no compile path involved.
    let declarations = metalogos::parser::parse(
        r#"pattern Bridge(x: String) -> String { let _r = exec("true") return "ok" }"#,
    )
    .expect("parses");
    let check_digest = digest(&of_program(&declarations));
    assert_eq!(
        handle_digest, check_digest,
        "ONE function, two circuits — the check↔compile digest match"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1117_feature_the_handle_digest_binds_the_profile() {
    // Two candidates differing ONLY in the requirement profile (one
    // carries the bridge sink) — the handle digests differ.
    let mk_src = |candidate: &str| {
        format!(
            r#"
pattern Out(x: String) -> String {{
  let h = pattern_compile("{}")
  return escape_html(json_get(h, "digest"))
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
            candidate.replace('"', "\\\"")
        )
    };
    let quiet = r#"pattern Q() -> String { return "ok" }"#;
    let bridged = r#"pattern Q() -> String { let _r = exec("true") return "ok" }"#;
    let base = Path::new("examples");
    let d_quiet = run_vm(&mk_src(quiet), base)
        .expect("the quiet compile answers")
        .expect("the flow output");
    let d_bridged = run_vm(&mk_src(bridged), base)
        .expect("the bridged compile answers")
        .expect("the flow output");
    assert_ne!(
        d_quiet.trim_end(),
        d_bridged.trim_end(),
        "the profile rides the handle digest (№1117)"
    );
}
