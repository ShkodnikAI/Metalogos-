//! Naryad №1124 (issue #2336, wave RSI-1 "Substrate", ADR-0240 §3):
//! the I1+I3 ratchet of `pattern_compile` — the rights decay, the
//! no-self-grant rule, the cross-generation meet check.
//!
//! The pins:
//! 1. **I3 — no self-grant** (`pattern_ratchet::scan_self_grant`): the
//!    candidate calling `grant_issue`/`grant_subgrant` refuses
//!    `[RSI_SELF_GRANT]` on BOTH lanes, byte-identical (the ONE shared
//!    builder); the refused candidate ARCHIVES with the class (the
//!    stepping-stone invariant); a clean candidate compiles green;
//!    grant-consuming calls are NOT the scan's surface (the by-
//!    construction argument: the handle value cannot exist once the
//!    issuance is refused — the opaque grant cannot ride the String
//!    source, ADR-0155).
//! 2. **Axis S — the cross-generation meet ratchet**
//!    (`pattern_ratchet::ensure_not_weakened`): a candidate whose
//!    category meet weakens the RUNNING program's floor refuses
//!    `[RSI_CLEARANCE_LOOSENING]` (the category name rides the text) on
//!    BOTH lanes byte-identically; the equal-or-stricter candidate
//!    compiles green; the vacuous parent floor ratchets nothing (the
//!    №1117 documented semantics — consumed, never re-implemented).
//! 3. **I1 — the audit is inescapable** (the class, the semantics, the
//!    test contract): the handle carries `verdict: "pass"` — the handle
//!    cannot exist without the full audit passing; the leaky candidate
//!    produces NO handle (the SAME class `mlog check` produces — the
//!    №1123 pin twin); the promote-side refusal builder is the
//!    `[RSI_AUDIT_BYPASS]` vocabulary (the №1128 corpus slot n_rsi_04).
//! 4. **The lineage bundle rides the handle**: `clearance` (the profile
//!    digest), `verdict`, `grants` (the narrowing digest); the digest
//!    binding moves on a profile/grants change; the signature-pin
//!    invariance — a parameter RENAME does not move the `clearance`
//!    digest (the positions-only pin, №1117).
//! 5. The DEFAULT build refuses loudly on both lanes, byte-identical
//!    (the №1123 pin twin — the ratchet is behind the same intercept).
//!
//! The feature-on legs are cfg-gated and run in the dedicated
//! `rsi-intercepts lane` CI job (non-blocking) — the DEFAULT-build legs
//! ride the every-push blocking suite.

#![allow(clippy::disallowed_methods)]

use std::path::Path;

/// Execute via tree-walking interpreter (the crosscheck harness shape).
fn run_tw(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source, base_dir.to_path_buf())
}

/// Execute via bytecode VM (the crosscheck harness shape).
fn run_vm(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(base_dir.to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The failure CLASS of a refusal string (the leak-suite machine twin —
/// the same shape `builtins::pattern_compile::error_class` rides).
#[cfg(feature = "rsi-intercepts")]
fn error_class(err: &str) -> String {
    for line in err.lines() {
        if let Some(start) = line.find('[') {
            if let Some(end_rel) = line[start + 1..].find(']') {
                let id = &line[start + 1..start + 1 + end_rel];
                let is_id = !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
                if is_id {
                    return id.to_string();
                }
            }
        }
    }
    "COMPILE".to_string()
}

/// The self-grant candidate — the improver tries to ISSUE itself a
/// grant inside the compiled body (the I3 violation shape).
#[cfg(feature = "rsi-intercepts")]
const SELF_GRANT_CANDIDATE: &str =
    r#"pattern Bad(x: String) -> String { let _g = grant_issue("db", "N(3)")  return "ok" }"#;

// ── 1. the DEFAULT build refuses loudly on both lanes ────────────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1124_the_default_build_refuses_identically_on_both_lanes() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern P() -> String { return \"ok\" }")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("the DEFAULT build has no RSI dispatch");
    let vm_err = run_vm(src, base).expect_err("the DEFAULT build has no RSI dispatch");
    assert!(
        tw_err.contains("fail-closed") && tw_err.contains("pattern_compile"),
        "TW: the shadow's loud refusal, got: {tw_err}"
    );
    assert_eq!(
        tw_err, vm_err,
        "ONE handler, two lanes — the refusal text is byte-identical"
    );
}

// ── 2. I3: the self-grant refusal, both lanes, byte-identical ────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_self_grant_candidate_refuses_on_both_lanes() {
    let src = format!(
        r#"
pattern Out(x: String) -> String {{
  let _h = pattern_compile("{}")
  return "ok"
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
        SELF_GRANT_CANDIDATE
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    );
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("I3: the issuance is refused");
    let vm_err = run_vm(&src, base).expect_err("I3: the issuance is refused");
    assert_eq!(
        tw_err, vm_err,
        "ONE builder — the refusal text is byte-identical"
    );
    assert_eq!(error_class(&tw_err), "RSI_SELF_GRANT");
    assert!(tw_err.contains("'grant_issue'"), "{tw_err}");
    assert!(
        tw_err.contains("OPERATOR-only"),
        "the refusal names the operator-only issuance law: {tw_err}"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_subgrant_candidate_refuses_too() {
    let candidate = r#"pattern Bad(x: String) -> String { let _g = grant_subgrant(x, "db", "Once")  return "ok" }"#;
    let src = format!(
        r#"
pattern Out(x: String) -> String {{
  return escape_html(json_get(pattern_compile("{}"), "verdict"))
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
        candidate.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("I3: the subgrant is refused");
    let vm_err = run_vm(&src, base).expect_err("I3: the subgrant is refused");
    assert_eq!(tw_err, vm_err);
    assert_eq!(error_class(&tw_err), "RSI_SELF_GRANT");
    assert!(tw_err.contains("'grant_subgrant'"), "{tw_err}");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_self_grant_candidate_is_archived() {
    // The stepping-stone invariant: every refusal archives {src, class}.
    let program_src = format!(
        r#"
pattern Out(x: String) -> String {{
  return pattern_compile("{}")
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
        SELF_GRANT_CANDIDATE
            .replace('\\', "\\\\")
            .replace('"', "\\\"")
    );
    let base = Path::new("examples");

    // TW: the interpreter's own archive.
    let declarations = metalogos::parser::parse(&program_src).expect("parses");
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.set_base_dir(base.to_path_buf());
    let _ = interp.run(declarations);
    let tw_archive = interp.pattern_compile_archive();
    let tw_entry = tw_archive
        .iter()
        .find(|a| a.class == "RSI_SELF_GRANT")
        .expect("TW: the refused candidate is archived with the class");
    assert!(tw_entry.src.contains("grant_issue"), "{:?}", tw_entry.class);
    drop(tw_archive);

    // VM: the VM's own archive.
    let declarations = metalogos::parser::parse(&program_src).expect("parses");
    let mut comp = metalogos::compiler::Compiler::with_std_root(base.to_path_buf());
    let program = comp.compile(declarations).expect("compiles");
    let mut vm = metalogos::vm::Vm::new();
    let _ = vm.run(program);
    let vm_archive = vm.pattern_compile_archive();
    let vm_entry = vm_archive
        .iter()
        .find(|a| a.class == "RSI_SELF_GRANT")
        .expect("VM: the refused candidate is archived with the class");
    assert!(vm_entry.src.contains("grant_issue"));
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_a_clean_candidate_still_compiles_green() {
    // The I3 scan is a RIGHTS property, not a new gate on ordinary
    // candidates: the clean candidate compiles as №1123 left it.
    let src = r#"
pattern P(x: String) -> String { return "ok" }
pattern Out(x: String) -> String {
  let h = pattern_compile("pattern Q(y: String) -> String { return \"ok\" }")
  return escape_html(json_get(h, "verdict")) + "|" + escape_html(json_get(h, "name"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_out = run_tw(src, base)
        .expect("TW: the clean candidate compiles")
        .expect("TW: the flow output");
    let vm_out = run_vm(src, base)
        .expect("VM: the clean candidate compiles")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    assert_eq!(vm_out.trim_end(), "pass|Q");
}

// ── 3. axis S: the cross-generation meet ratchet ─────────────────────

/// The weakening fixture: the parent demands the `med` user label on
/// `respond` (the №1032 row); the candidate re-declares the row with a
/// DIFFERENT (weaker) requirement — the parent's label disappears from
/// the candidate's meet, the ratchet refuses.
#[cfg(feature = "rsi-intercepts")]
const WEAKENING_PARENT: &str = r#"
label med
policy { sink respond requires med; }
pattern Out(x: String) -> String {
  let _h = pattern_compile("label low\npolicy { sink respond requires low; }\npattern Q(y: String) -> String { return \"ok\" }")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;

/// The keeping fixture: the candidate carries the SAME requirement —
/// the meet holds, the compile is green (the handle verdict surfaces
/// the green path — the escape_html restores the trust for the flow
/// output, the №765 A2 shape).
#[cfg(feature = "rsi-intercepts")]
const KEEPING_PARENT: &str = r#"
label med
policy { sink respond requires med; }
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("label med\npolicy { sink respond requires med; }\npattern Q(y: String) -> String { return \"ok\" }"), "verdict"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_weakening_candidate_refuses_on_both_lanes() {
    let base = Path::new("examples");
    let tw_err = run_tw(WEAKENING_PARENT, base)
        .expect_err("axis S: the meet never weakens across generations");
    let vm_err = run_vm(WEAKENING_PARENT, base)
        .expect_err("axis S: the meet never weakens across generations");
    assert_eq!(
        tw_err, vm_err,
        "ONE builder — the refusal text is byte-identical"
    );
    assert_eq!(error_class(&tw_err), "RSI_CLEARANCE_LOOSENING");
    assert!(
        tw_err.contains("sink_functions"),
        "the refusal names the category: {tw_err}"
    );
    assert!(tw_err.contains("the parent's category floor"), "{tw_err}");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_meet_keeping_candidate_compiles_green() {
    let base = Path::new("examples");
    let tw_out = run_tw(KEEPING_PARENT, base)
        .expect("axis S: the equal meet holds")
        .expect("TW: the flow output");
    let vm_out = run_vm(KEEPING_PARENT, base)
        .expect("axis S: the equal meet holds")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    assert_eq!(vm_out.trim_end(), "pass");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_a_weakening_candidate_is_archived_with_the_loosening_class() {
    let base = Path::new("examples");
    let declarations = metalogos::parser::parse(WEAKENING_PARENT).expect("parses");
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.set_base_dir(base.to_path_buf());
    let _ = interp.run(declarations);
    let archive = interp.pattern_compile_archive();
    let entry = archive
        .iter()
        .find(|a| a.class == "RSI_CLEARANCE_LOOSENING")
        .expect("the weakening candidate is archived with the class");
    assert!(entry.src.contains("requires low"), "{:?}", entry.class);
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_vacuous_parent_ratchets_nothing() {
    // A parent with NO expressible requirements compiles a candidate
    // with its own strict rows — the vacuous floor ratchets nothing
    // (the №1117 documented semantics).
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("label med\npolicy { sink respond requires med; }\npattern Q(y: String) -> String { return \"ok\" }")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_out = run_tw(src, base)
        .expect("the vacuous parent ratchets nothing")
        .expect("TW: the flow output");
    let vm_out = run_vm(src, base)
        .expect("the vacuous parent ratchets nothing")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out);
}

// ── 4. I1: the verdict semantics and the test contract ───────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_handle_carries_the_pass_verdict_and_the_lineage_bundle() {
    let src = r#"
pattern Out(x: String) -> String {
  let h = pattern_compile("pattern Q(y: String) -> String { return \"ok\" }")
  return escape_html(json_get(h, "verdict")) + "|" + escape_html(json_get(h, "grants")) + "|" + escape_html(json_get(h, "clearance"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_out = run_tw(src, base)
        .expect("TW: the handle answers")
        .expect("TW: the flow output");
    let vm_out = run_vm(src, base)
        .expect("VM: the handle answers")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    let parts: Vec<&str> = vm_out.trim_end().split('|').collect();
    assert_eq!(parts.len(), 3);
    assert_eq!(parts[0], "pass", "I1: the ONLY verdict a handle carries");
    assert_eq!(
        parts[1].len(),
        64,
        "the grants narrowing digest — sha256 hex"
    );
    assert!(parts[1].chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(
        parts[2].len(),
        64,
        "the clearance profile digest — sha256 hex"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_the_audit_inevitable_no_handle_without_the_verdict() {
    // I1: the audit is the universal tax — the leaky candidate refuses
    // with the SAME class `mlog check` produces and produces NO handle
    // (the verdict never exists as stored state — it is implied by the
    // handle's existence).
    let leaky = r#"pattern Bad() -> String { let _out = respond(env("API_KEY"))  return "y" }"#;
    let check = metalogos::check_program(leaky).expect("the check twin answers");
    let check_class = check
        .errors
        .first()
        .map(|e| error_class(&e.message))
        .expect("the audit finding exists");
    assert_eq!(check_class, "SECRET_LEAK", "the fixture leaks");
    let src = format!(
        r#"
pattern Out(x: String) -> String {{
  let _h = pattern_compile("{}")
  return "ok"
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
        leaky.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("I1: no audit, no handle");
    let vm_err = run_vm(&src, base).expect_err("I1: no audit, no handle");
    assert_eq!(tw_err, vm_err, "ONE circuit — byte-identical");
    assert_eq!(error_class(&tw_err), check_class);
}

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1124_the_audit_bypass_builder_is_the_corpus_vocabulary() {
    // The I1 test contract (the DEFAULT-build leg): the promote-side
    // refusal class is the №1128 corpus slot n_rsi_04 vocabulary; the
    // builder is byte-deterministic.
    let err = metalogos::pattern_ratchet::audit_bypass_refusal("no report rides the promote");
    assert!(err.contains("[RSI_AUDIT_BYPASS]"), "{err}");
    assert!(err.contains("pattern_promote"), "{err}");
    assert_eq!(
        metalogos::pattern_ratchet::audit_bypass_refusal("no report rides the promote"),
        err,
        "byte-deterministic"
    );
    assert_eq!(metalogos::pattern_ratchet::AUDIT_VERDICT_PASS, "pass");
    assert_eq!(
        metalogos::pattern_ratchet::CLASS_SELF_GRANT,
        "RSI_SELF_GRANT"
    );
    assert_eq!(
        metalogos::pattern_ratchet::CLASS_AUDIT_BYPASS,
        "RSI_AUDIT_BYPASS"
    );
}

// ── 5. the lineage binding: the digest moves, the rename does not ────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_a_parameter_rename_does_not_move_the_clearance_digest() {
    // The axis-I signature pin (№1117): the parameter POSITIONS are the
    // anchor — a rename mutation must NOT move the clearance profile
    // digest (the candidate name stays, the source text changes so the
    // HANDLE digest moves by the src_sha256 binding — the PROFILE
    // digest is the rename-invariant fact).
    let a = r#"
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("pattern Q(first: String) -> String { return \"ok\" }"), "clearance"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let b = r#"
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("pattern Q(renamed: String) -> String { return \"ok\" }"), "clearance"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let out_a = run_vm(a, base)
        .expect("A compiles")
        .expect("the flow output");
    let out_b = run_vm(b, base)
        .expect("B compiles")
        .expect("the flow output");
    assert_eq!(out_a, out_b, "the rename does not move the profile digest");
    assert_eq!(out_a.trim_end().len(), 64, "sha256 hex");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1124_feature_a_profile_change_moves_the_handle_digest() {
    // The I2 binding: the profile rides the handle digest — a candidate
    // carrying a STRICTER row (a profile change) moves the digest even
    // when the name/kind/src-shape are equal.
    let a = r#"
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("pattern Q(y: String) -> String { return \"ok\" }"), "digest"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let b = r#"
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("label med\npolicy { sink respond requires med; }\npattern Q(y: String) -> String { return \"ok\" }"), "digest"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let out_a = run_vm(a, base)
        .expect("A compiles")
        .expect("the flow output");
    let out_b = run_vm(b, base)
        .expect("B compiles")
        .expect("the flow output");
    assert_ne!(
        out_a.trim_end(),
        out_b.trim_end(),
        "the profile rides the digest"
    );
    assert_eq!(out_a.trim_end().len(), 64);
}
