//! Naryad №1122 (issue #2334, wave RSI-1 "Substrate", ADR-0240 §2):
//! `pattern_source(name: String) -> String` — the READ-ONLY reification
//! of a declared learnable pattern's source text.
//!
//! The pins:
//! 1. the AST capture (parse-time, ONE fill point) — the declaration's
//!    exact source slice + the pattern's own label (the join of the
//!    parameter annotations, ADR-0154);
//! 2. the registry/classification posture — the fail-closed shadow row
//!    (Source × Internal × Pure), the arity export line, the intercept
//!    row riding the `rsi-intercepts` feature (None in the DEFAULT
//!    build — the №1116 pin twin);
//! 3. the DEFAULT build refuses LOUDLY on both lanes (the shadow's
//!    refusal text is byte-identical — one handler, two lanes);
//! 4. WITH the feature: TW/VM byte-parity of the reified source, the
//!    determinism pin, the loud `[PATTERN_NOT_FOUND]` twin refusal, and
//!    the label pin (the reified string carrying `private` refuses the
//!    print sink on BOTH lanes — the taint of the source is not lost).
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

const LP_PROGRAM: &str = r#"
learnable pattern LP(q: String) -> String { prompt: "echo {q}" }
pattern Out(x: String) -> String {
  return pattern_source("LP")
}
flow Main { input: String = "hi" -> Out -> output }
"#;

// ── 1. the AST capture (the reification SSOT) ────────────────────────

#[test]
fn n1122_the_parser_captures_the_declaration_source_verbatim() {
    let src = "learnable pattern LP(q: String) -> String { prompt: \"echo {q}\" }";
    let decls = metalogos::parser::parse(src).expect("parses");
    let mut found = None;
    for d in &decls {
        if let metalogos::ast::Declaration::LearnablePattern(lp) = d {
            found = Some(lp.clone());
        }
    }
    let lp = found.expect("the learnable pattern is parsed");
    assert_eq!(lp.source, src, "the capture is the EXACT source slice");
    // The bottom label — no annotations anywhere (the shared fn the
    // lanes run at their declaration sites).
    assert_eq!(
        metalogos::ast::learnable_pattern_label(&lp.params),
        "public, trusted"
    );
}

#[test]
fn n1122_the_pattern_label_joins_the_parameter_annotations() {
    let src = "learnable pattern PQ(t: String<private>) -> String { prompt: \"p\" }";
    let decls = metalogos::parser::parse(src).expect("parses");
    for d in &decls {
        if let metalogos::ast::Declaration::LearnablePattern(lp) = d {
            assert_eq!(
                metalogos::ast::learnable_pattern_label(&lp.params),
                "private, trusted",
                "ADR-0154 join over params"
            );
        }
    }
}

// ── 2. the registry/classification posture ───────────────────────────

#[test]
fn n1122_the_registry_row_is_the_fail_closed_shadow() {
    let row = metalogos::builtins::BUILTIN_REGISTRY
        .iter()
        .find(|s| s.name == "pattern_source")
        .expect("the row exists (append-only, the last slot)");
    assert_eq!(row.arity, 1);
    assert!(
        row.handler.is_some(),
        "the fail-closed shadow carries a loud refusal handler"
    );
}

#[test]
fn n1122_the_classification_is_source_internal_pure() {
    let c = metalogos::builtins_classification::classify("pattern_source")
        .expect("every registered builtin is classified");
    assert!(matches!(
        c.role,
        metalogos::builtins_classification::Role::Source
    ));
    assert!(matches!(
        c.default_label,
        metalogos::builtins_classification::Label::Internal
    ));
    assert!(matches!(
        c.reversibility,
        metalogos::builtins_classification::Reversibility::Pure
    ));
}

// ── 3. the intercept row rides the feature (the №1116 pin twin) ──────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1122_the_default_build_carries_no_intercept_row() {
    assert!(
        metalogos::intercept_registry::resolve("pattern_source").is_none(),
        "ADR-0240 §2: the DEFAULT build answers None for every rsi name"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1122_the_feature_build_resolves_the_row() {
    assert!(matches!(
        metalogos::intercept_registry::resolve("pattern_source"),
        Some(metalogos::intercept_registry::InterceptKind::RsiPatternSource)
    ));
}

// ── 4. the DEFAULT build refuses loudly on both lanes ────────────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1122_the_default_build_refuses_identically_on_both_lanes() {
    let base = Path::new("examples");
    let tw = run_tw(LP_PROGRAM, base);
    let vm = run_vm(LP_PROGRAM, base);
    let tw_err = tw.expect_err("the DEFAULT build has no RSI dispatch");
    let vm_err = vm.expect_err("the DEFAULT build has no RSI dispatch");
    assert!(
        tw_err.contains("fail-closed") && tw_err.contains("pattern_source"),
        "TW: the shadow's loud refusal, got: {tw_err}"
    );
    assert_eq!(
        tw_err, vm_err,
        "ONE handler, two lanes — the refusal text is byte-identical"
    );
}

// ── 5. feature-on: the behavior pins ─────────────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1122_feature_the_reified_source_is_byte_identical_on_both_lanes() {
    let base = Path::new("examples");
    let tw = run_tw(LP_PROGRAM, base).expect("TW: the reification answers");
    let vm = run_vm(LP_PROGRAM, base).expect("VM: the reification answers");
    let tw_out = tw.expect("TW: the flow output");
    let vm_out = vm.expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity by construction");
    assert!(
        vm_out.trim_end().starts_with("learnable pattern LP("),
        "the capture is the declaration's own source: {vm_out}"
    );
    assert!(
        vm_out.contains("prompt: \"echo {q}\""),
        "the body rides the capture too: {vm_out}"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1122_feature_the_reification_is_deterministic_across_calls() {
    // TWO calls inside one pattern — the concatenated return carries the
    // capture twice; the halves must be byte-identical (determinism) and
    // the whole byte-identical across the lanes and across runs.
    let src = r#"
learnable pattern LP(q: String) -> String { prompt: "echo {q}" }
pattern Out(x: String) -> String {
  let a = pattern_source("LP")
  let b = pattern_source("LP")
  return a + b
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let vm_out = run_vm(src, base)
        .expect("VM: the reification answers")
        .expect("VM: the flow output");
    let tw_out = run_tw(src, base)
        .expect("TW: the reification answers")
        .expect("TW: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    let len = vm_out.trim_end().chars().count();
    assert_eq!(len % 2, 0, "two identical halves");
    let half: String = vm_out.trim_end().chars().take(len / 2).collect();
    let rest: String = vm_out.trim_end().chars().skip(len / 2).collect();
    assert_eq!(
        half, rest,
        "deterministic: both calls returned the SAME capture"
    );
    assert!(half.starts_with("learnable pattern LP("), "{half}");
    // And across program runs (a fresh interpreter each time).
    let again = run_vm(src, base)
        .expect("VM: the reification answers")
        .expect("VM: the flow output");
    assert_eq!(again, vm_out, "deterministic across runs");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1122_feature_the_unknown_name_refuses_identically_on_both_lanes() {
    let src = r#"
pattern Out(x: String) -> String { return pattern_source("NOPE") }
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw = run_tw(src, base);
    let vm = run_vm(src, base);
    let tw_err = tw.expect_err("TW: the loud refusal");
    let vm_err = vm.expect_err("VM: the loud refusal");
    let expected =
        "[PATTERN_NOT_FOUND] pattern_source: no learnable pattern named 'NOPE' is declared";
    assert_eq!(tw_err, expected, "TW: the one shared builder's text");
    assert_eq!(vm_err, expected, "VM: the one shared builder's text");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1122_feature_the_reified_string_rides_the_pattern_label_on_both_lanes() {
    // The pattern consumes `String<private>` → its label is the join
    // `private, trusted` → the reified string refuses the print sink on
    // BOTH lanes (the taint of the source is not lost — ADR-0154).
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let src = r#"
learnable pattern PQ(t: String<private>) -> String { prompt: "p" }
pattern Out(x: String) -> String {
  let _ = print(pattern_source("PQ"))
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw = run_tw(src, base);
    let vm = run_vm(src, base);
    let tw_err = tw.expect_err("TW: private does not reach the print sink");
    let vm_err = vm.expect_err("VM: private does not reach the print sink");
    assert!(
        tw_err.contains("[SINK_CLEARANCE_RUNTIME]") && tw_err.contains("private"),
        "TW: the label floor held, got: {tw_err}"
    );
    assert!(
        vm_err.contains("[SINK_CLEARANCE_RUNTIME]") && vm_err.contains("private"),
        "VM: the label floor held, got: {vm_err}"
    );
}
