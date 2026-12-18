// ── tests/naryad_1120_shadow_source.rs ───────────────────────────────
// Naryad №1120 (issue #2331, P2, [testing][feature]; the RSI-1 wave
// «Субстрат», Shadow G6): honesty in the TYPE, not in a comment.
//
// The contracts pinned here:
// 1. THE TYPED SOURCE: `shadow { source: sim_env | battery | production }`
//    parses on both lanes; the words are the grammar's OWN vocabulary.
// 2. THE REPORT CARRIES THE LITERAL: the typed declaration emits
//    `[AUDIT] shadow.declared: source=<word>` — the SAME bytes on both
//    lanes (the TW declaration walk and the VM `load_program` wire path;
//    the «uncalibrated» precedent — the honest field travels with the
//    report, never a comment).
// 3. THE MISSING SOURCE REFUSES LOUDLY AT THE PARSE (the RED/GREEN pin:
//    the typed source is the contract, its absence is not a default).
// 4. `production` PARSES BUT REFUSES LOUDLY `LIM-RSI-6` at the shared
//    semantic check — byte-identical on both lanes by construction (the
//    owner's verbatim directive; the honest production contour opens in
//    RSI-3, not here).
// 5. `mock` IS NOT A WORD (the ADR-0112 pin): a mock run is not a
//    measurement source — sim_env/battery are the real deterministic
//    measurements (the DR-1 posture); the type itself keeps the lie out.
// 6. THE FREE-ORDER BODY: duplicates refuse loudly (the №508 shape).
// 7. THE WIRE: `program.shadow_sources` carries the words in declaration
//    order (the VM lane's only sight of the declaration — the parity
//    surface), `#[serde(default)]` keeps the .mbc wire unchanged.
// 8. THE INERT POSTURE: the declaration changes nothing about the
//    program value — both lanes produce the same output.

use metalogos::ast::ShadowSource;
use metalogos::interpreter::Interpreter;
use std::path::Path;

/// The TW lane driver (the reference walk — the audit log drained after).
fn run_tw(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = Interpreter::new();
    interp.run(declarations)
}

/// The TW lane audit drain (the declaration walk's report channel).
fn tw_audit(source: &str) -> Vec<String> {
    let declarations = metalogos::parser::parse(source).expect("parse");
    let mut interp = Interpreter::new();
    let _ = interp.run(declarations).expect("run");
    interp.take_audit_log()
}

/// The VM lane driver (the crosscheck harness shape — the №1123 posture).
fn run_vm(source: &str, _base: &Path) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The VM lane audit drain (the wire path: pass1 words → load_program).
fn vm_audit(source: &str) -> Vec<String> {
    let declarations = metalogos::parser::parse(source).expect("parse");
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("compile");
    let mut vm = metalogos::vm::Vm::new();
    let _ = vm.run(program).expect("run");
    vm.take_audit_log()
}

/// The minimal program carrying one shadow declaration (the №1120 green
/// shape — the declaration is top-level, the flow keeps the program
/// runnable).
fn shadow_program(word: &str) -> String {
    format!(
        "shadow {{ source: {} }}\n\
         pattern __t(input: String) -> String {{ return \"ok\" }}\n\
         flow Main {{ input: String = \"x\" -> __t -> output }}",
        word
    )
}

const SIM_ENV_LINE: &str = "[AUDIT] shadow.declared: source=sim_env";
const BATTERY_LINE: &str = "[AUDIT] shadow.declared: source=battery";

// ── 1+2: the green report — byte-identical on both lanes ────────────

#[test]
fn n1120_green_sim_env_report_is_byte_identical_on_both_lanes() {
    let src = shadow_program("sim_env");

    // Both lanes run the program green, the same output value.
    let tw = run_tw(&src).expect("tw ok");
    let vm = run_vm(&src, Path::new(".")).expect("vm ok");
    assert_eq!(tw, vm, "№1120: the lanes agree on the program value");
    assert_eq!(tw.as_deref(), Some("ok"), "№1120: the shadow is inert");

    // The typed report: the SAME bytes on both lanes — the TW walk and
    // the VM wire path.
    let tw_lines = tw_audit(&src);
    let vm_lines = vm_audit(&src);
    assert!(
        tw_lines.iter().any(|l| l == SIM_ENV_LINE),
        "№1120: the TW audit carries the typed report, got: {:?}",
        tw_lines
    );
    assert!(
        vm_lines.iter().any(|l| l == SIM_ENV_LINE),
        "№1120: the VM audit carries the typed report, got: {:?}",
        vm_lines
    );
}

#[test]
fn n1120_green_battery_report_is_byte_identical_on_both_lanes() {
    let src = shadow_program("battery");
    let tw_lines = tw_audit(&src);
    let vm_lines = vm_audit(&src);
    assert!(
        tw_lines.iter().any(|l| l == BATTERY_LINE),
        "№1120: the TW audit carries the battery report, got: {:?}",
        tw_lines
    );
    assert!(
        vm_lines.iter().any(|l| l == BATTERY_LINE),
        "№1120: the VM audit carries the battery report, got: {:?}",
        vm_lines
    );
}

// ── 3: the missing source refuses loudly at the parse ───────────────

#[test]
fn n1120_missing_source_refuses_loudly_at_the_parse() {
    let src = "shadow { }\n\
               pattern __t(input: String) -> String { return \"ok\" }\n\
               flow Main { input: String = \"x\" -> __t -> output }";

    // The RED pin: no default source exists — the absence is a refusal.
    assert!(
        metalogos::parser::parse(src).is_err(),
        "№1120: the empty shadow body must refuse at the parse"
    );
    let tw_err = run_tw(src).unwrap_err();
    let vm_err = run_vm(src, Path::new(".")).unwrap_err();
    assert!(
        tw_err.contains("shadow requires a 'source'"),
        "№1120: the loud required-field refusal, got: {}",
        tw_err
    );
    assert_eq!(
        tw_err, vm_err,
        "№1120: the parse refusal is byte-identical on both lanes"
    );
}

// ── 4: production refuses LIM-RSI-6, byte-identical ─────────────────

#[test]
fn n1120_production_refuses_lim_rsi_6_byte_identically_on_both_lanes() {
    let src = shadow_program("production");

    // It PARSES (the word is in the grammar — the type is honest about
    // what exists), then the shared semantic check refuses LOUDLY.
    let parsed = metalogos::parser::parse(&src);
    assert!(
        parsed.is_ok(),
        "№1120: production parses — the refusal is the semantic check's, not the grammar's"
    );

    let tw_err = metalogos::run_program(&src).unwrap_err();
    let vm_err = metalogos::run_program_on_vm(&src).unwrap_err();
    assert!(
        tw_err.contains("LIM-RSI-6"),
        "№1120: the LIM-RSI-6 limit code in the refusal, got: {}",
        tw_err
    );
    assert!(
        tw_err.contains("production"),
        "№1120: the refusal names the refused word, got: {}",
        tw_err
    );
    assert_eq!(
        tw_err, vm_err,
        "№1120: the LIM-RSI-6 refusal is byte-identical on both lanes"
    );
}

// ── 5: mock is not a word (the ADR-0112 pin) ────────────────────────

#[test]
fn n1120_word_vocabulary_pin_mock_is_not_a_source() {
    // The typed words — EXACTLY the grammar's vocabulary, byte-pinned.
    assert_eq!(ShadowSource::SimEnv.as_word(), "sim_env");
    assert_eq!(ShadowSource::Battery.as_word(), "battery");
    assert_eq!(ShadowSource::Production.as_word(), "production");

    // The parse-side inverse is total and fail-closed.
    for (w, want) in [
        ("sim_env", Some(ShadowSource::SimEnv)),
        ("battery", Some(ShadowSource::Battery)),
        ("production", Some(ShadowSource::Production)),
    ] {
        assert_eq!(ShadowSource::parse_word(w), want, "№1120: word {}", w);
    }

    // THE ADR-0112 POSTURE: a mock run is not a measurement source.
    // The type keeps the lie out by construction — there is no word
    // that could dress a mock up as evidence.
    for not_a_word in ["mock", "prod", "live", "staging", "simulated", ""] {
        assert_eq!(
            ShadowSource::parse_word(not_a_word),
            None,
            "№1120: '{}' is not a shadow source word",
            not_a_word
        );
    }

    // And the unknown word cannot sneak through the parser either.
    let src = shadow_program("mock");
    assert!(
        metalogos::parser::parse(&src).is_err(),
        "№1120: 'mock' must not parse as a shadow source"
    );
}

// ── 6: the free-order body — duplicates refuse loudly ───────────────

#[test]
fn n1120_duplicate_source_refuses_loudly() {
    let src = "shadow { source: sim_env, source: battery }\n\
               pattern __t(input: String) -> String { return \"ok\" }\n\
               flow Main { input: String = \"x\" -> __t -> output }";
    let err = run_tw(&src).unwrap_err();
    assert!(
        err.contains("source"),
        "№1120: the duplicate-field refusal names the field, got: {}",
        err
    );
}

// ── 7: the wire — declaration order, empty default ──────────────────

#[test]
fn n1120_wire_carries_the_words_in_declaration_order() {
    let src = "shadow { source: battery }\n\
               shadow { source: sim_env }\n\
               pattern __t(input: String) -> String { return \"ok\" }\n\
               flow Main { input: String = \"x\" -> __t -> output }";
    let declarations = metalogos::parser::parse(&src).expect("parse");
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("compile");
    assert_eq!(
        program.shadow_sources,
        vec!["battery".to_string(), "sim_env".to_string()],
        "№1120: the wire keeps declaration order"
    );

    // The absent slot: no shadow declarations — the empty vec (the
    // golden posture: absent = none, never a default source).
    let plain = "pattern __t(input: String) -> String { return \"ok\" }\n\
                 flow Main { input: String = \"x\" -> __t -> output }";
    let declarations = metalogos::parser::parse(plain).expect("parse");
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("compile");
    assert!(
        program.shadow_sources.is_empty(),
        "№1120: the absent slot is EMPTY — no implicit shadow"
    );
}

// ── 8: the report order follows the declaration order (both lanes) ──

#[test]
fn n1120_report_lines_follow_declaration_order_on_both_lanes() {
    let src = "shadow { source: battery }\n\
               shadow { source: sim_env }\n\
               pattern __t(input: String) -> String { return \"ok\" }\n\
               flow Main { input: String = \"x\" -> __t -> output }";
    let tw_lines = tw_audit(&src);
    let vm_lines = vm_audit(&src);

    let tw_shadow: Vec<&String> = tw_lines
        .iter()
        .filter(|l| l.starts_with("[AUDIT] shadow.declared:"))
        .collect();
    let vm_shadow: Vec<&String> = vm_lines
        .iter()
        .filter(|l| l.starts_with("[AUDIT] shadow.declared:"))
        .collect();

    assert_eq!(
        tw_shadow,
        vec![&BATTERY_LINE.to_string(), &SIM_ENV_LINE.to_string()],
        "№1120: the TW report order = the declaration order"
    );
    assert_eq!(
        vm_shadow, tw_shadow,
        "№1120: the VM report bytes and order = the TW's"
    );
}
