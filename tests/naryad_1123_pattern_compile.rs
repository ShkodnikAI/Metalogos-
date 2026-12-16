//! Naryad №1123 (issue #2335, wave RSI-1 "Substrate", ADR-0240 §2):
//! `pattern_compile(src: String, opts: Struct) -> Struct<PatternHandle>`
//! — the candidate compile inside the quarantine-sandbox posture.
//!
//! The pins:
//! 1. the registry/classification posture — the fail-closed shadow row
//!    (Source × Internal × Pure), the arity range 1..2, the intercept
//!    row riding the `rsi-intercepts` feature (None in the DEFAULT
//!    build — the №1116 pin twin);
//! 2. the label floors — the handle embeds CALLER-PROVIDED source, so
//!    BOTH label tables (the static `semantic::label_source` twin and
//!    the runtime `runtime_labels::source_return_label`) answer the №325
//!    ingress default `public, untrusted` (ONE rule, two lanes);
//! 3. the DEFAULT build refuses loudly on both lanes (byte-identical);
//! 4. WITH the feature: the full-audit refusal carries THE SAME class
//!    the `mlog check` circuit produces on the same candidate (the
//!    acceptance pin — ONE circuit, byte-identical text), the green
//!    path returns a deterministic digest (byte-equal across lanes and
//!    across calls), the candidate NEVER activates (the name does not
//!    resolve until promote — №1125), the sandbox contract must EXIST
//!    (the named-decl resolution both lanes), the gate name refuses
//!    (№1126 fail-closed), and the refused candidate is ARCHIVED (the
//!    §5 plan's stepping stone — both lanes' archives).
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

/// The candidate with a SECRET LEAK — the audit MUST refuse it with the
/// same class `mlog check` produces on the same source (the acceptance
/// pin: ONE check circuit).
#[cfg(feature = "rsi-intercepts")]
const LEAKY_CANDIDATE: &str =
    r#"pattern Bad() -> String { let _out = respond(env("API_KEY"))  return "y" }"#;

// ── 1. the registry/classification posture ───────────────────────────

#[test]
fn n1123_the_registry_row_is_the_fail_closed_shadow() {
    let row = metalogos::builtins::BUILTIN_REGISTRY
        .iter()
        .find(|s| s.name == "pattern_compile")
        .expect("the row exists (append-only, the last slot)");
    assert_eq!(row.arity, 1);
    assert_eq!(
        row.max_arity,
        Some(2),
        "1 arg = the empty opts (the grammar's struct literal carries at least one field)"
    );
    assert!(
        row.handler.is_some(),
        "the fail-closed shadow carries a loud refusal handler"
    );
}

#[test]
fn n1123_the_classification_is_source_internal_pure() {
    let c = metalogos::builtins_classification::classify("pattern_compile")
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

// ── 2. the intercept row rides the feature (the №1116 pin twin) ──────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1123_the_default_build_carries_no_intercept_row() {
    assert!(
        metalogos::intercept_registry::resolve("pattern_compile").is_none(),
        "ADR-0240 §2: the DEFAULT build answers None for every rsi name"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_the_feature_build_resolves_the_row() {
    assert!(matches!(
        metalogos::intercept_registry::resolve("pattern_compile"),
        Some(metalogos::intercept_registry::InterceptKind::RsiPatternCompile)
    ));
}

// ── 3. the taint floors: ONE rule, two tables, both lanes ────────────

#[test]
fn n1123_the_runtime_label_floor_is_public_untrusted() {
    // The handle embeds the caller-provided candidate source — external
    // data (the №325 ingress default; the static twin row in
    // semantic::label_source answers the same word).
    let l = metalogos::runtime_labels::source_return_label("pattern_compile", &[]);
    assert_eq!(l.to_string(), "public, untrusted", "taint = untrusted");
}

// ── 4. the DEFAULT build refuses loudly on both lanes ────────────────

#[test]
#[cfg(not(feature = "rsi-intercepts"))]
fn n1123_the_default_build_refuses_identically_on_both_lanes() {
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

// ── 5. feature-on: the green path — the deterministic digest ─────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_digest_is_byte_identical_across_lanes_and_deterministic() {
    // The candidate source rides pattern_source (the №1122 reification —
    // the wave's §4.4 shape): compile a declared learnable pattern.
    // The digest rides `untrusted` (the №325 ingress default) — the
    // observable route launders the INTEGRITY through escape_html (the
    // №765 A2 shape: the sanitizer restores trust only; hex digits are
    // HTML-inert, the text is unchanged).
    let src = r#"
learnable pattern LP(q: String) -> String { prompt: "echo {q}" }
pattern Out(x: String) -> String {
  let a = pattern_compile(pattern_source("LP"))
  let b = pattern_compile(pattern_source("LP"))
  return escape_html(json_get(a, "digest")) + "|" + escape_html(json_get(b, "digest"))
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
    assert_eq!(tw_out, vm_out, "TW/VM byte parity of the digest");
    let parts: Vec<&str> = vm_out.trim_end().split('|').collect();
    assert_eq!(parts.len(), 2);
    assert_eq!(parts[0], parts[1], "deterministic across calls");
    assert_eq!(parts[0].len(), 64, "sha256 hex");
    assert!(
        parts[0].chars().all(|c| c.is_ascii_hexdigit()),
        "lowercase hex discipline"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_handle_fields_carry_name_and_kind() {
    let src = r#"
learnable pattern LP(q: String) -> String { prompt: "echo {q}" }
pattern Out(x: String) -> String {
  let h = pattern_compile(pattern_source("LP"))
  return escape_html(json_get(h, "name")) + "|" + escape_html(json_get(h, "kind")) + "|" + escape_html(json_get(h, "sandbox"))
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
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    assert_eq!(vm_out.trim_end(), "LP|learnable|");
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_one_arg_form_is_the_empty_opts() {
    let src = r#"
pattern P(x: String) -> String { return "ok" }
pattern Out(x: String) -> String {
  return escape_html(json_get(pattern_compile("pattern P2() -> String { return \"ok\" }"), "kind"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let out = run_vm(src, base)
        .expect("VM: the compile answers")
        .expect("VM: the flow output");
    assert_eq!(out.trim_end(), "pattern");
}

// ── 6. feature-on: the SAME-CHECK-CIRCUIT refusal pin ────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_leaky_candidate_refuses_with_the_mlog_check_class() {
    // The acceptance pin: the candidate with a secret leak refuses with
    // THE SAME class `mlog check` produces on the equivalent program.
    let check = metalogos::check_program(LEAKY_CANDIDATE).expect("the check twin answers");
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
        LEAKY_CANDIDATE.replace('\\', "\\\\").replace('"', "\\\"")
    );
    let base = Path::new("examples");
    let tw_err = run_tw(&src, base).expect_err("the audit refuses the leaky candidate");
    let vm_err = run_vm(&src, base).expect_err("the audit refuses the leaky candidate");
    assert_eq!(
        tw_err, vm_err,
        "ONE circuit — the refusal text is byte-identical"
    );
    assert_eq!(
        error_class(&tw_err),
        check_class,
        "the SAME class as mlog check on the equivalent program"
    );
    assert!(tw_err.contains("[SECRET_LEAK]"), "{tw_err}");
}

// ── 7. feature-on: the candidate NEVER activates ─────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_compiled_candidate_does_not_resolve_by_name() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern Fresh() -> String { return \"ok\" }")
  return Fresh("x")
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("the candidate is NOT in the pattern table");
    let vm_err = run_vm(src, base).expect_err("the candidate is NOT in the pattern table");
    assert!(
        tw_err.contains("[UNDEFINED_FUNCTION]") && tw_err.contains("Fresh"),
        "TW: the quarantine holds until promote (№1125), got: {tw_err}"
    );
    assert!(
        vm_err.contains("[UNDEFINED_FUNCTION]") && vm_err.contains("Fresh"),
        "VM: the quarantine holds until promote (№1125), got: {vm_err}"
    );
    // NOTE: the undefined-function COMPILE-error prose differs across the
    // lanes (the pre-existing №523 TW wrapper vs the VM's one-line form —
    // the sanctioned compile-path divergence the crosscheck suite pins);
    // the QUARANTINE verdict (the class + the name) is what this pin
    // asserts, on both lanes.
}

// ── 8. feature-on: the sandbox contract must EXIST ───────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_the_named_sandbox_binds_the_contract_and_moves_the_digest() {
    let src = r#"
learnable pattern LP(q: String) -> String { prompt: "echo {q}" }
sandbox mybox { allowed: [read_file], forbidden: [], timeout: 10 }
pattern Out(x: String) -> String {
  let bare = pattern_compile(pattern_source("LP"))
  let boxed = pattern_compile(pattern_source("LP"), { sandbox: "mybox" })
  return escape_html(json_get(bare, "digest")) + "|" + escape_html(json_get(boxed, "digest"))
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_out = run_tw(src, base)
        .expect("TW: the named contract resolves")
        .expect("TW: the flow output");
    let vm_out = run_vm(src, base)
        .expect("VM: the named contract resolves (the Program carries the decls)")
        .expect("VM: the flow output");
    assert_eq!(tw_out, vm_out, "TW/VM byte parity");
    let parts: Vec<&str> = vm_out.trim_end().split('|').collect();
    assert_eq!(parts.len(), 2);
    assert_ne!(
        parts[0], parts[1],
        "the opts SIGNATURE rides the digest — a contract change moves it"
    );
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_an_unknown_sandbox_name_refuses_identically() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern P() -> String { return \"ok\" }", { sandbox: "ghost" })
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("the contract must exist");
    let vm_err = run_vm(src, base).expect_err("the contract must exist");
    assert!(
        tw_err.contains("[PATTERN_SANDBOX_NOT_FOUND]") && tw_err.contains("'ghost'"),
        "{tw_err}"
    );
    assert_eq!(tw_err, vm_err, "ONE builder, two lanes");
}

// ── 9. feature-on: the №1126 fail-closed gate ────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_a_gate_name_refuses_loudly_until_1126() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern P() -> String { return \"ok\" }", { gate: "strict" })
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("the gate surface is №1126");
    let vm_err = run_vm(src, base).expect_err("the gate surface is №1126");
    assert!(
        tw_err.contains("[PATTERN_GATE_UNAVAILABLE]") && tw_err.contains("'strict'"),
        "{tw_err}"
    );
    assert_eq!(tw_err, vm_err);
}

// ── 10. feature-on: the №281 opts posture ────────────────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_an_unknown_opts_field_refuses_loudly() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern P() -> String { return \"ok\" }", { wat: 1 })
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("№281");
    let vm_err = run_vm(src, base).expect_err("№281");
    assert!(tw_err.contains("unknown opts field 'wat'"), "{tw_err}");
    assert_eq!(tw_err, vm_err);
}

// ── 11. feature-on: the structural candidate contract ────────────────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_a_candidate_without_a_pattern_refuses_loudly() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("label alpha")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("no pattern — no candidate");
    let vm_err = run_vm(src, base).expect_err("no pattern — no candidate");
    assert!(
        tw_err.contains("[PATTERN_CANDIDATE_INVALID]") && tw_err.contains("no pattern"),
        "{tw_err}"
    );
    assert_eq!(tw_err, vm_err);
}

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_a_candidate_with_a_foreign_declaration_refuses_loudly() {
    let src = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("flow Sneak { input: String = \"x\" -> output }")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let base = Path::new("examples");
    let tw_err = run_tw(src, base).expect_err("a flow is not a pattern candidate");
    let vm_err = run_vm(src, base).expect_err("a flow is not a pattern candidate");
    assert!(
        tw_err.contains("[PATTERN_CANDIDATE_INVALID]") && tw_err.contains("flow"),
        "{tw_err}"
    );
    assert_eq!(tw_err, vm_err);
}

// ── 12. feature-on: the ARCHIVE (the §5 plan's stepping stone) ───────

#[test]
#[cfg(feature = "rsi-intercepts")]
fn n1123_feature_a_refused_candidate_is_archived_on_both_lanes() {
    use metalogos::interpreter::values::Value;

    let program_src = format!(
        r#"
pattern Out(x: String) -> String {{
  return pattern_compile("{}")
}}
flow Main {{ input: String = "hi" -> Out -> output }}
"#,
        LEAKY_CANDIDATE.replace('\\', "\\\\").replace('"', "\\\"")
    );

    // TW: the interpreter's own archive.
    let declarations = metalogos::parser::parse(&program_src).expect("parses");
    let mut interp = metalogos::interpreter::Interpreter::new();
    let run = interp.run(declarations);
    assert!(run.is_err(), "the audit refuses");
    let tw_archive = interp.pattern_compile_archive();
    assert_eq!(tw_archive.len(), 1, "the refused candidate is archived");
    assert_eq!(tw_archive[0].class, "SECRET_LEAK");
    assert!(tw_archive[0].src.contains("respond(env("), "the src rides");

    // VM: the same archive contract.
    let declarations = metalogos::parser::parse(&program_src).expect("parses");
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations).expect("compiles");
    let mut vm = metalogos::vm::Vm::new();
    let run = vm.run(program);
    assert!(run.is_err(), "the audit refuses");
    let vm_archive = vm.pattern_compile_archive();
    assert_eq!(vm_archive.len(), 1, "the refused candidate is archived");
    assert_eq!(vm_archive[0].class, "SECRET_LEAK");

    // A GREEN candidate is NOT archived (the archive is the refusal
    // ledger, never a success log).
    let green = r#"
pattern Out(x: String) -> String {
  let _h = pattern_compile("pattern P2() -> String { return \"ok\" }")
  return "ok"
}
flow Main { input: String = "hi" -> Out -> output }
"#;
    let declarations = metalogos::parser::parse(green).expect("parses");
    let mut interp = metalogos::interpreter::Interpreter::new();
    let run = interp.run(declarations);
    assert!(run.is_ok(), "the green candidate compiles");
    assert!(
        interp.pattern_compile_archive().is_empty(),
        "the archive is the refusal ledger"
    );
    let _ = Value::Unit;
}
