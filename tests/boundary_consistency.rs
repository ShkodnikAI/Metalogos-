// ── Naryad №1052 (АУД-4, gh#2193 — the external audit F-4/F-5, 04.12):
// the documented boundary must equal the ACTUAL boundary. The audit found
// three doc lines claiming holes the probes disprove (the 4-level
// secret-source nesting refuses [SECRET_LEAK + PII_EGRESS_OUTPUT]; the
// inline query_param in respond_html refuses [HTML_INJECTION]); the
// README «blocking jobs» number is machine-rendered (badge_sync) and now
// also pinned here. Every row this test reads is auditable in
// examples/boundaries/b15_*/b16_* — the fixture I/O is the leak-suite
// precedent (real filesystem reads by design).
//
// MUTATION CONTRACTS:
// - edit a doc line to re-claim a retired hole (or to name a class the
//   probe does not produce) → the doc-class comparison goes red;
// - change the behavior without touching the docs → the class-set
//   comparison goes red the same way («документированная граница ==
//   фактическая граница», one gate, both directions).
#![allow(clippy::disallowed_methods)]
use regex::Regex;
use std::fs;
use std::path::{Path, PathBuf};

fn repo_root() -> PathBuf {
    Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string()))
        .to_path_buf()
}

fn read(rel: &str) -> String {
    let p = repo_root().join(rel);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {:?}: {}", p, e))
}

/// All [CLASS] tokens in a check result's error messages.
fn check_classes(source: &str) -> Vec<String> {
    let result = metalogos::check_program(source).expect("program parses for the check lane");
    let re = Regex::new(r"\[([A-Z][A-Z_]+)\]").unwrap();
    let mut classes = Vec::new();
    for e in &result.errors {
        for cap in re.captures_iter(&e.message) {
            let c = cap[1].to_string();
            if !classes.contains(&c) {
                classes.push(c);
            }
        }
    }
    classes
}

/// Execute on the tree-walking reference backend directly (the №952 form —
/// the runtime refusal the audit's static-off configuration observes).
fn run_tw(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(declarations)
}

/// Execute via bytecode VM.
fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

// ── B15: the 4-level secret-source nesting — the DOCUMENTED classes are
// SECRET_LEAK + PII_EGRESS_OUTPUT; the runtime second line (static off) —
// [SINK_CLEARANCE_RUNTIME]. Doc row: «Nesting deeper than 3 levels».
#[test]
fn b15_nesting4_around_env_documented_classes_equal_actual() {
    let fixture = read("examples/boundaries/b15_nesting4_around_env.mlog");
    let actual = check_classes(&fixture);
    assert_eq!(
        actual,
        vec!["SECRET_LEAK".to_string(), "PII_EGRESS_OUTPUT".to_string()],
        "b15: the documented class set (SECRET_LEAK + PII_EGRESS_OUTPUT) must equal the \
         ACTUAL refusal — got: {:?}",
        actual
    );
    let tm = read("docs/threat-model.md");
    let row = tm
        .lines()
        .find(|l| l.contains("Nesting deeper than 3 levels"))
        .expect("the threat-model row exists (the №948 table)");
    assert!(
        row.contains("SECRET_LEAK") && row.contains("PII_EGRESS_OUTPUT"),
        "b15: the doc row must name the ACTUAL class set (SECRET_LEAK only; the audit's \
         extra class claim did not reproduce) — got: {}",
        row.chars().take(200).collect::<String>()
    );
}

#[test]
fn b15_runtime_second_line_refuses_with_static_off() {
    let fixture = read("examples/boundaries/b15_nesting4_around_env.mlog");
    // The direct executors bypass the static lane by construction (the
    // №952 form) — NO process-env flag here: the flag is process-global
    // and the parallel check-lane tests in this binary must keep the gate
    // ON (the CI round race of 05.12: the flag raced b16's check to a
    // false-green []).
    std::env::set_var("SP", "TOPSECRET123");
    for (backend, res) in [
        ("TW", run_tw(&fixture).err()),
        ("VM", run_vm(&fixture).err()),
    ] {
        let err =
            res.unwrap_or_else(|| panic!("{}: the audit F-4 leak executed at runtime", backend));
        assert!(
            err.contains("[SINK_CLEARANCE_RUNTIME]"),
            "{}: expected the runtime value-label refusal, got: {}",
            backend,
            err
        );
    }
}

// ── B16: the inline query_param — the RETIRED «variable-only» claim;
// the documented class is HTML_INJECTION. Doc row: «Inline nesting in
// open redirect».
#[test]
fn b16_inline_query_param_documented_class_equal_actual() {
    let fixture = read("examples/boundaries/b16_inline_query_param_html.mlog");
    let actual = check_classes(&fixture);
    assert!(
        actual.contains(&"HTML_INJECTION".to_string()),
        "b16: the documented class (HTML_INJECTION) must be the ACTUAL refusal — got: {:?}",
        actual
    );
    let tm = read("docs/threat-model.md");
    let row = tm
        .lines()
        .find(|l| l.contains("Inline nesting in open redirect"))
        .expect("the threat-model row exists");
    assert!(
        row.contains("HTML_INJECTION"),
        "b16: the doc row must name the actual class (the audit F-5 recheck) — got: {}",
        row.chars().take(200).collect::<String>()
    );
}

// ── The README claims belt (over badge_sync's render): the blocking-job
// count and the version line must match the machine facts.
#[test]
fn readme_blocking_count_matches_ci_and_version_matches_cargo() {
    let ci = read(".github/workflows/ci.yml");
    // Job-level names containing "(blocking" — the badge_sync semantics.
    let count = ci
        .lines()
        .filter(|l| l.trim_start().starts_with("name:") && l.contains("(blocking"))
        .count();
    let readme = read("README.md");
    let count_line = readme
        .lines()
        .find(|l| l.contains("blocking jobs on every push"))
        .expect("the README CI-badge count line exists");
    let num_re = Regex::new(r"(\d+)\s+blocking jobs").unwrap();
    let num = num_re
        .captures(count_line)
        .and_then(|c| c[1].parse::<usize>().ok())
        .expect("the README count line carries the number");
    assert_eq!(
        num, count,
        "README says {} blocking jobs, ci.yml has {} (badge_sync render drift)",
        num, count
    );
    let cargo = read("Cargo.toml");
    let ver = cargo
        .lines()
        .filter_map(|l| l.trim().strip_prefix("version = \""))
        .find(|v| !v.is_empty())
        .and_then(|v| v.strip_suffix('"'))
        .expect("the workspace version line")
        .to_string();
    let badge_line = readme
        .lines()
        .find(|l| l.contains("img.shields.io/badge/v"))
        .expect("the README version badge line exists");
    assert!(
        badge_line.contains(&format!("badge/v{}", ver)),
        "README badge {} must carry the Cargo version {}",
        badge_line.trim(),
        ver
    );
}
