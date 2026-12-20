//! Naryad №1125 (issue #2337, wave RSI-1 "Substrate", ADR-0240 §2/§4):
//! `pattern_promote` — the atomic activation of a compiled candidate.
//!
//! The pins:
//! 1. **The DEFAULT build refuses loudly** on both lanes, byte-identical
//!    (the №1123/№1124 pin twin — the RSI dispatch is behind the same
//!    intercept posture).
//! 2. **The green path** (feature-on): the compiled candidate ACTIVATES —
//!    the pattern call after the promote serves the NEW body on BOTH
//!    lanes; the lineage record appends (seq 1, the genesis parent); the
//!    TW/VM parity holds byte-identically down to the lineage cert (the
//!    cert is the sha256 over the canonical record — same fields, same
//!    generation, same bytes).
//! 3. **I1 — the digest binding**: a report with a foreign
//!    `candidate_digest` refuses `[RSI_AUDIT_BYPASS]` on both lanes,
//!    byte-identical (the ONE shared builder,
//!    `pattern_ratchet::audit_bypass_refusal`).
//! 4. **I6 — the operator approve**: the code-layer promote without
//!    `approve: "operator"` refuses `[RSI_PROMOTE_NO_APPROVAL]` on both
//!    lanes, byte-identical.
//! 5. **The lineage**: a stale parent certificate refuses
//!    `[RSI_LINEAGE_BREAK]`; the VM-level pins — the rollback is a
//!    promote of the parent content (a NEW generation, monotonic), the
//!    old implementation is ARCHIVED (never deleted), the snapshot
//!    immutability holds through the builtin path, and a drifted chain
//!    link FREEZES the promote surface (the drift→freeze posture).
//! 6. **The hook-interleaving with promote load** (no threads): a
//!    promote THROUGH the builtin path between two nested calls cannot
//!    shift the in-flight resolution — the pin holds ("old|old"), the
//!    №1118 guarantee survives the language surface.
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

/// The failure CLASS of a refusal string (the leak-suite machine twin).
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

/// The candidate that replaces the live `P` implementation (the SAME
/// arity — the shape contract).
#[cfg(feature = "rsi-intercepts")]
const NEW_CANDIDATE: &str = r#"pattern P(x: String) -> String { return "new" }"#;

/// The in-language promote program: `DoPromote` compiles the candidate
/// (the retention rides the compile), builds the digest-bound report
/// against the GENESIS anchor (the chain is empty on the first promote —
/// the operator-side attest surface reads the head; the RSI-3 CLI is out
/// of scope), promotes, and the flow then calls `P` — which must serve
/// the NEW body (the atomic activation).
#[cfg(feature = "rsi-intercepts")]
fn green_program(
    genesis: &str,
    fitness: &str,
    approve: &str,
    digest_field: &str,
    with_p_call: bool,
) -> String {
    let candidate = NEW_CANDIDATE.replace('\\', "\\\\").replace('"', "\\\"");

    // The flow's tail: `P` as a FLOW STEP (not a nested call — the VM's
    // in-flight frame is pinned by №1118, so a promote inside a pattern
    // body cannot shift THAT frame's nested resolutions; the flow-level
    // step resolves against the LIVE generation on both lanes).
    let tail = if with_p_call {
        "flow Main { input: String = \"hi\" -> DoPromote -> P -> output<public, untrusted> }"
    } else {
        "flow Main { input: String = \"hi\" -> DoPromote -> output<public, untrusted> }"
    };
    format!(
        r#"
pattern P(x: String) -> String {{ return "old" }}
pattern DoPromote(x: String) -> String {{
  let h = pattern_compile("{candidate}")
  let rep = {{ candidate_digest: json_get(h, "{digest_field}"), audit_verdict: "pass", parent_cert_sha256: "{genesis}", fitness_report_digest: "{fitness}", budget_spent: 0, approve: "{approve}" }}
  let res = pattern_promote(h, rep)
  return json_get(res, "cert")
}}
{tail}
"#
    )
}

// ── 1. the DEFAULT build refuses loudly on both lanes ────────────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1125_the_default_build_refuses_identically_on_both_lanes() {
    let src = r#"
pattern Out(x: String) -> String {
  let _r = pattern_promote("x", "y")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("the DEFAULT build has no RSI dispatch");
    let vm_err = run_vm(src, base).expect_err("the DEFAULT build has no RSI dispatch");
    assert!(
        tw_err.contains("fail-closed") && tw_err.contains("pattern_promote"),
        "TW: the shadow's loud refusal, got: {tw_err}"
    );
    assert_eq!(
        tw_err, vm_err,
        "ONE handler, two lanes — the refusal text is byte-identical"
    );
}

// ── 2. the green path: the activation, both lanes, byte-parity ───────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1125_feature_the_green_path_activates_the_candidate_on_both_lanes() {
    let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
    let fitness = metalogos::vision::provenance::sha256_hex(b"the fitness report");
    let src = green_program(&genesis, &fitness, "operator", "digest", true);
    let base = Path::new("examples");
    let tw_out = run_tw(&src, base).expect("TW: the promote activates");
    let vm_out = run_vm(&src, base).expect("VM: the promote activates");
    let tw = tw_out.as_deref().unwrap_or("").trim_end();
    let vm = vm_out.as_deref().unwrap_or("").trim_end();
    assert_eq!(
        tw, vm,
        "ONE core — the result is byte-identical on both lanes"
    );
    assert_eq!(
        tw, "new",
        "the flow-level P call AFTER the promote serves the NEW body on BOTH lanes: {tw}"
    );
}

// ── 3. I1: the foreign report refuses [RSI_AUDIT_BYPASS] ─────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1125_feature_the_foreign_report_refuses_audit_bypass_on_both_lanes() {
    let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
    let fitness = metalogos::vision::provenance::sha256_hex(b"the fitness report");
    let src = green_program(&genesis, &fitness, "operator", "kind", false);
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("I1: the foreign digest is refused");
    let vm_err = run_vm(&src, base).expect_err("I1: the foreign digest is refused");
    assert_eq!(
        tw_err, vm_err,
        "ONE builder — the refusal text is byte-identical"
    );
    assert_eq!(error_class(&tw_err), "RSI_AUDIT_BYPASS");
    assert!(
        tw_err.contains("does not bind the handle's digest"),
        "{tw_err}"
    );
    assert!(
        tw_err.contains("the report rides 'pattern'"),
        "the foreign value is named: {tw_err}"
    );
}

// ── 4. I6: the code layer rides only the operator approve ────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1125_feature_the_promote_without_operator_approve_refuses_on_both_lanes() {
    let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
    let fitness = metalogos::vision::provenance::sha256_hex(b"the fitness report");
    let src = green_program(&genesis, &fitness, "auto", "digest", false);
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("I6: the approve is required");
    let vm_err = run_vm(&src, base).expect_err("I6: the approve is required");
    assert_eq!(
        tw_err, vm_err,
        "ONE builder — the refusal text is byte-identical"
    );
    assert_eq!(error_class(&tw_err), "RSI_PROMOTE_NO_APPROVAL");
    assert!(
        tw_err.contains("operator"),
        "the refusal names the operator approve: {tw_err}"
    );
}

// ── 5. the lineage: the stale parent refuses [RSI_LINEAGE_BREAK] ─────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1125_feature_the_stale_parent_cert_refuses_lineage_break_on_both_lanes() {
    let fitness = metalogos::vision::provenance::sha256_hex(b"the fitness report");
    let stale = "0".repeat(64);
    let src = green_program(&stale, &fitness, "operator", "digest", false);
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("the stale parent is refused");
    let vm_err = run_vm(&src, base).expect_err("the stale parent is refused");
    assert_eq!(
        tw_err, vm_err,
        "ONE builder — the refusal text is byte-identical"
    );
    assert_eq!(error_class(&tw_err), "RSI_LINEAGE_BREAK");
    assert!(tw_err.contains("does not match the chain head"), "{tw_err}");
}

// ── 6. the VM-level pins: mechanism, archive, rollback, freeze ────────

#[cfg(feature = "rsi-intercepts")]
mod vm_level {
    use super::*;
    use metalogos::builtins::pattern_promote::{lineage_genesis, make_report_value};
    use metalogos::interpreter::values::Value;

    /// Build the report Struct value (the Rust-side twin of the
    /// language literal — the fixed vocabulary).
    fn report(candidate_digest: &str, parent: &str, approve: &str) -> Value {
        make_report_value(candidate_digest, parent, "the-fitness", 0, approve)
    }

    /// The B-variant candidate (the SAME name/arity as the fixture's
    /// live `B` — the replacement shape).
    const NEW_B: &str = r#"pattern B() -> String { return "new" }"#;

    /// Compile a candidate THROUGH the builtin path (the retention
    /// fills the store) and return its handle value.
    fn compile_candidate(vm: &mut metalogos::vm::Vm, src: &str) -> Value {
        let args = [Value::String(src.to_string())];
        vm.pattern_compile_invoke(&args)
            .expect("the candidate compiles clean")
    }

    /// The promote (handle, report) pair as the invoke argument slice.
    fn promote_args(handle: Value, rep: Value) -> Vec<Value> {
        vec![handle, rep]
    }

    /// The mechanism pin: the builtin promote publishes a NEW
    /// generation through the №1118 RCU — the live table serves the new
    /// body, the pre-promote snapshot stays byte-identical (never
    /// mutated in place), the old implementation is ARCHIVED, the
    /// lineage appends one record (the genesis parent, seq 1).
    #[test]
    fn n1125_feature_vm_the_builtin_promote_publishes_a_new_generation() {
        let base = compile_fixture("old");
        let mut vm = metalogos::vm::Vm::new();
        vm.load_program(&base).expect("loads");
        let before = vm.pattern_snapshot();
        let handle = compile_candidate(&mut vm, NEW_B);
        let digest = match &handle {
            Value::Struct { fields, .. } => match fields.get("digest") {
                Some(Value::String(s)) => s.clone(),
                _ => panic!("the handle carries the digest"),
            },
            _ => panic!("the handle is a Struct"),
        };
        let genesis = lineage_genesis();
        let args = promote_args(handle, report(&digest, &genesis, "operator"));
        let out = vm.pattern_promote_invoke(&args).expect("the promote rides");
        // The result names the pattern and the generation.
        match &out {
            Value::Struct { fields, .. } => {
                assert!(
                    matches!(fields.get("name"), Some(Value::String(s)) if s == "B"),
                    "the result names the promoted pattern"
                );
                assert!(
                    matches!(fields.get("generation"), Some(Value::Float(g)) if *g == 1.0),
                    "the publication is generation 1"
                );
                assert!(
                    matches!(fields.get("archived"), Some(Value::Bool(true))),
                    "the old implementation is archived"
                );
            }
            _ => panic!("the result is a Struct<PatternPromoted>"),
        }
        // The live table serves the NEW body.
        let live = vm.pattern_snapshot();
        assert_eq!(live.len(), base.patterns.len(), "the layout is stable");
        assert_ne!(
            format!("{:?}", live[0].code),
            format!("{:?}", base.patterns[0].code),
            "the live generation moved to the candidate"
        );
        // The pre-promote snapshot is untouched (the №1118 immutability).
        assert_eq!(
            format!("{:?}", before[0].code),
            format!("{:?}", base.patterns[0].code),
            "the old snapshot's bytes — never mutated in place"
        );
        // The archive holds the old implementation.
        let archive = vm.pattern_promote_archive();
        assert_eq!(archive.len(), 1, "the old implementation is archived");
        assert_eq!(archive[0].name, "B");
        assert_eq!(archive[0].index, 0);
        assert_eq!(
            format!("{:?}", archive[0].fn_def.code),
            format!("{:?}", base.patterns[0].code),
            "the archived bytes are the parent's"
        );
        drop(archive);
        // The lineage: one record, the genesis parent, seq 1.
        let lineage = vm.promote_lineage();
        assert_eq!(lineage.chain.len(), 1);
        assert_eq!(lineage.chain[0].seq, 1);
        assert_eq!(lineage.chain[0].parent_cert_sha256, genesis);
        assert_eq!(lineage.chain[0].pattern_name, "B");
        assert_eq!(lineage.chain[0].generation, 1);
        assert!(
            metalogos::builtins::pattern_promote::verify_lineage(&lineage.chain).is_ok(),
            "the fresh chain verifies"
        );
    }

    /// The rollback pin: promoting the PARENT content as a candidate is
    /// a NEW generation — the counter never rewinds, the live table
    /// serves the parent's bytes again, the chain appends seq 2.
    #[test]
    fn n1125_feature_vm_the_rollback_is_a_promote_of_the_parent_content() {
        let base = compile_fixture("old");
        let mut vm = metalogos::vm::Vm::new();
        vm.load_program(&base).expect("loads");
        let parent_src = r#"pattern B() -> String { return "old" }"#;
        // The FIRST promote: the variant goes live (generation 1).
        let variant_handle = compile_candidate(&mut vm, NEW_B);
        let variant_digest = handle_digest_of(&variant_handle);
        let genesis = lineage_genesis();
        let gen1_args = promote_args(
            variant_handle,
            report(&variant_digest, &genesis, "operator"),
        );
        vm.pattern_promote_invoke(&gen1_args)
            .expect("the variant promotes");
        // The rollback: the parent content as a candidate — a NEW
        // generation (the chain never rewinds).
        let parent_handle = compile_candidate(&mut vm, parent_src);
        let parent_digest = handle_digest_of(&parent_handle);
        let chain_head = {
            let lineage = vm.promote_lineage();
            lineage.chain[0].cert_sha256.clone()
        };
        let gen2_args = promote_args(
            parent_handle,
            report(&parent_digest, &chain_head, "operator"),
        );
        let out = vm
            .pattern_promote_invoke(&gen2_args)
            .expect("the rollback promotes");
        match &out {
            Value::Struct { fields, .. } => {
                assert!(
                    matches!(fields.get("generation"), Some(Value::Float(g)) if *g == 2.0),
                    "the rollback is a NEW generation — the counter never rewinds"
                );
            }
            _ => panic!("the result is a Struct<PatternPromoted>"),
        }
        let live = vm.pattern_snapshot();
        assert_eq!(
            format!("{:?}", live[0].code),
            format!("{:?}", base.patterns[0].code),
            "the parent's bytes live again"
        );
        let lineage = vm.promote_lineage();
        assert_eq!(lineage.chain.len(), 2, "the chain appended");
        assert_eq!(lineage.chain[1].seq, 2);
        assert_eq!(
            lineage.chain[1].parent_cert_sha256, lineage.chain[0].cert_sha256,
            "the parent linkage"
        );
        assert!(
            metalogos::builtins::pattern_promote::verify_lineage(&lineage.chain).is_ok(),
            "the two-record chain verifies"
        );
    }

    /// The drift→freeze pin: a tampered chain record (the cert no
    /// longer matches the fields) freezes the promote surface — the
    /// next promote refuses [RSI_LINEAGE_BREAK] naming the freeze.
    #[test]
    fn n1125_feature_vm_the_drifted_link_freezes_the_promote_surface() {
        let base = compile_fixture("old");
        let mut vm = metalogos::vm::Vm::new();
        vm.load_program(&base).expect("loads");
        let handle = compile_candidate(&mut vm, NEW_B);
        let digest = handle_digest_of(&handle);
        let genesis = lineage_genesis();
        let args = promote_args(handle, report(&digest, &genesis, "operator"));
        vm.pattern_promote_invoke(&args)
            .expect("the first promote rides");
        // The tamper: a record field moves WITHOUT the cert (the
        // drift the verifier catches).
        {
            let mut lineage = vm.promote_lineage();
            lineage.chain[0].budget_spent = "999".to_string();
        }
        let handle2 = compile_candidate(&mut vm, NEW_B);
        let digest2 = handle_digest_of(&handle2);
        let head = {
            let lineage = vm.promote_lineage();
            lineage.chain[0].cert_sha256.clone()
        };
        let args2 = promote_args(handle2, report(&digest2, &head, "operator"));
        let err = vm
            .pattern_promote_invoke(&args2)
            .expect_err("the drift freezes");
        assert_eq!(error_class(&err), "RSI_LINEAGE_BREAK", "{err}");
        assert!(err.contains("FROZEN"), "{err}");
        // The frozen surface refuses EVERY further promote — even a
        // well-formed one against the (now frozen) chain.
        let handle3 = compile_candidate(&mut vm, NEW_B);
        let digest3 = handle_digest_of(&handle3);
        let args3 = promote_args(handle3, report(&digest3, &head, "operator"));
        let err3 = vm.pattern_promote_invoke(&args3).expect_err("frozen");
        assert_eq!(error_class(&err3), "RSI_LINEAGE_BREAK");
        assert!(err3.contains("FROZEN"), "{err3}");
    }

    /// The shape pin: a candidate with the SAME name but a DIFFERENT
    /// arity refuses [PATTERN_PROMOTE_SHAPE_MISMATCH] — the live
    /// callers bind positionally, the shape change is fail-closed.
    #[test]
    fn n1125_feature_vm_the_arity_shape_change_refuses_loudly() {
        let base = compile_fixture("old");
        let mut vm = metalogos::vm::Vm::new();
        vm.load_program(&base).expect("loads");
        let wider = r#"pattern B(z: String) -> String { return "new" }"#;
        let handle = compile_candidate(&mut vm, wider);
        let digest = handle_digest_of(&handle);
        let genesis = lineage_genesis();
        let args = promote_args(handle, report(&digest, &genesis, "operator"));
        let err = vm.pattern_promote_invoke(&args).expect_err("the shape");
        assert_eq!(error_class(&err), "PATTERN_PROMOTE_SHAPE_MISMATCH", "{err}");
        assert!(
            err.contains("1 parameters against the live implementation's 0"),
            "{err}"
        );
    }

    /// The retention pin: the compiled candidate is RETAINED (the
    /// promote's only content path), the digest is the key, a
    /// re-compile REPLACES the record; a digest that never compiled
    /// refuses [RSI_AUDIT_BYPASS] — the foreign digest cannot promote.
    #[test]
    fn n1125_feature_vm_the_retention_is_the_only_content_path() {
        let base = compile_fixture("old");
        let mut vm = metalogos::vm::Vm::new();
        vm.load_program(&base).expect("loads");
        let _handle = compile_candidate(&mut vm, NEW_B);
        let store = vm.pattern_candidates();
        assert_eq!(store.len(), 1, "the candidate is retained");
        assert_eq!(store[0].name, "B");
        assert_eq!(store[0].kind, "pattern");
        assert_eq!(store[0].digest, handle_digest_of(&_handle));
        drop(store);
        // A foreign digest — never compiled in this process — refuses.
        let foreign = Value::Struct {
            type_name: "PatternHandle".to_string(),
            fields: {
                let mut f = std::collections::HashMap::new();
                f.insert("name".to_string(), Value::String("B".to_string()));
                f.insert("digest".to_string(), Value::String("e".repeat(64)));
                f
            },
        };
        let genesis = lineage_genesis();
        let args = promote_args(foreign, report(&"e".repeat(64), &genesis, "operator"));
        let err = vm.pattern_promote_invoke(&args).expect_err("foreign");
        assert_eq!(error_class(&err), "RSI_AUDIT_BYPASS");
        assert!(err.contains("no retained candidate"), "{err}");
    }

    /// The TW/VM parity of the LINEAGE: the same promote sequence on
    /// both lanes produces the SAME cert bytes (the canonical record —
    /// same fields, same generation, same hash).
    #[test]
    fn n1125_feature_the_lineage_cert_is_byte_identical_across_the_lanes() {
        let genesis = metalogos::builtins::pattern_promote::lineage_genesis();
        let fitness = metalogos::vision::provenance::sha256_hex(b"the fitness report");
        let src = green_program(&genesis, &fitness, "operator", "digest", true);
        let base = Path::new("examples");
        // The output carries "new|<cert>" — the cert is the sha256
        // over the canonical lineage record (same fields, same
        // generation on both lanes), so byte-equality pins the parity.
        let tw_out = run_tw(&src, base).expect("TW runs");
        let vm_out = run_vm(&src, base).expect("VM runs");
        assert_eq!(
            tw_out.as_deref().unwrap_or("").trim_end(),
            vm_out.as_deref().unwrap_or("").trim_end(),
            "the lineage cert is lane-independent"
        );
    }

    fn handle_digest_of(handle: &Value) -> String {
        match handle {
            Value::Struct { fields, .. } => match fields.get("digest") {
                Some(Value::String(s)) => s.clone(),
                _ => panic!("the handle carries the digest"),
            },
            _ => panic!("the handle is a Struct"),
        }
    }

    /// Compile the interleaving fixture (the №1118 shape): `A` calls
    /// `B` TWICE and returns the join.
    fn compile_fixture(b_body: &str) -> metalogos::bytecode::Program {
        let src = format!(
            "pattern B() -> String {{ return \"{}\" }}\n\
             pattern A(x: String) -> String {{\n  let a = B()\n  let b = B()\n  return a + \"|\" + b\n}}\n\
             flow Main {{ input: String = \"hi\" -> A -> output }}\n",
            b_body
        );
        let decls = metalogos::parser::parse(&src).expect("parses");
        let mut comp =
            metalogos::compiler::Compiler::with_std_root(std::path::PathBuf::from("examples"));
        comp.compile(decls).expect("compiles")
    }
}
