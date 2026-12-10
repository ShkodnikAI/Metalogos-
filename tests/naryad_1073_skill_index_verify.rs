// ── №1073 (wave AN-1, issue #2241): skill_index_verify — the live
// verifier of the program's skill_index declarations against the real
// corpus ──────────────────────────────────────────────────────────────
//
// The contract pins (both lanes, the run_tw/run_vm parity harness):
//   1. the valid pair (index + corpus) → the report
//      {ok: true, checked: N, warnings: []} — the green path;
//   2. a dead name → the loud [SKILLV_MISSING] refusal carrying the
//      skill name;
//   3. the budget breach → the loud [SKILLV_BUDGET] refusal (the
//      chars/4 estimate — the documented heuristic, LIM-SKV-1);
//   4. an empty when_matches trigger list → the loud [SKILLV_TRIGGER];
//   5. a cross-tier duplicate → NOT a refusal: the report carries the
//      warning (ok stays true);
//   6. a missing corpus dir → [SKILLV_NO_CORPUS];
//   7. a path-unsafe declared name → [SKILLV_NAME] (BEFORE any file
//      read — the name check precedes the corpus join);
//   8. the try-classification: the refusal keeps the typed code across
//      the `try` boundary (r.error.code == "SKILLV_*" — the ADR-0169
//      posture, the №1065 form).
//
// The corpus fixtures live in tests/fixtures/n1073_corpus/ (committed:
// the verifier needs REAL files — the R57 principle — and the paths are
// relative literals resolved by the №131 read sandbox from the crate
// root, which is the cargo-test cwd).
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn run_tw(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source.trim(), repo_root())
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source.trim()).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(repo_root());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

fn corpus_dir_lit() -> &'static str {
    "tests/fixtures/n1073_corpus"
}

// ── 1. the green path: every name resolves, the budget fits ──────────

#[test]
fn n1073_valid_pair_reports_ok_on_both_lanes() {
    let src = format!(
        r#"
skill_index demo {{
  tier 1 always {{
    ["core_skill_a", "core_skill_b"]
  }}
  tier 2 when_matches {{
    [{{ skill: "market_skill", triggers: ["рынок", "актив"] }}]
  }}
  budget: 25000 tokens,
  truncation: whole_skill_only
}}

pattern Verify(x: String) -> String {{
  let r = skill_index_verify("{dir}")
  return "ok=" + str(r.ok) + " checked=" + str(r.checked) + " warns=" + str(len(r.warnings))
}}

flow Main {{ input: String = Verify("") -> output }}
"#,
        dir = corpus_dir_lit()
    );
    let expected = "ok=true checked=3 warns=0";
    let tw = run_tw(&src)
        .unwrap_or_else(|e| panic!("TW run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(tw.trim_end(), expected, "TW output mismatch\n{src}");
    let vm = run_vm(&src)
        .unwrap_or_else(|e| panic!("VM run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(vm.trim_end(), expected, "VM output mismatch\n{src}");
}

// ── 2. the dead name: the loud refusal carries the skill name ────────

#[test]
fn n1073_dead_name_refuses_with_the_name_on_both_lanes() {
    let src = format!(
        r#"
skill_index demo {{
  tier 1 always {{
    ["core_skill_a", "ghost_skill"]
  }}
}}

pattern Verify(x: String) -> String {{
  let r = skill_index_verify("{dir}")
  return "unreachable"
}}

flow Main {{ input: String = Verify("") -> output }}
"#,
        dir = corpus_dir_lit()
    );
    for (lane, res) in [("TW", run_tw(&src)), ("VM", run_vm(&src))] {
        let err = res.expect_err(&format!("{lane} must refuse the dead name\n{src}"));
        assert!(
            err.contains("[SKILLV_MISSING]"),
            "{lane}: the typed code is gone: {err}"
        );
        assert!(
            err.contains("ghost_skill"),
            "{lane}: the name is gone: {err}"
        );
    }
}

// ── 3. the budget breach: the chars/4 estimate exceeds the declared ──

#[test]
fn n1073_budget_breach_refuses_on_both_lanes() {
    let src = format!(
        r#"
skill_index demo {{
  tier 1 always {{
    ["core_skill_a"]
  }}
  budget: 10 tokens,
  truncation: whole_skill_only
}}

pattern Verify(x: String) -> String {{
  let r = skill_index_verify("{dir}")
  return "unreachable"
}}

flow Main {{ input: String = Verify("") -> output }}
"#,
        dir = corpus_dir_lit()
    );
    for (lane, res) in [("TW", run_tw(&src)), ("VM", run_vm(&src))] {
        let err = res.expect_err(&format!("{lane} must refuse the budget breach\n{src}"));
        assert!(
            err.contains("[SKILLV_BUDGET]"),
            "{lane}: the typed code is gone: {err}"
        );
        assert!(
            err.contains("10 tokens"),
            "{lane}: the declared budget is gone from the text: {err}"
        );
    }
}

// ── 4. the empty trigger list: the loud refusal ──────────────────────

#[test]
fn n1073_empty_triggers_refuse_on_both_lanes() {
    let src = format!(
        r#"
skill_index demo {{
  tier 2 when_matches {{
    [{{ skill: "core_skill_a", triggers: [] }}]
  }}
}}

pattern Verify(x: String) -> String {{
  let r = skill_index_verify("{dir}")
  return "unreachable"
}}

flow Main {{ input: String = Verify("") -> output }}
"#,
        dir = corpus_dir_lit()
    );
    for (lane, res) in [("TW", run_tw(&src)), ("VM", run_vm(&src))] {
        let err = res.expect_err(&format!("{lane} must refuse the empty triggers\n{src}"));
        assert!(
            err.contains("[SKILLV_TRIGGER]"),
            "{lane}: the typed code is gone: {err}"
        );
    }
}

// ── 5. the cross-tier duplicate: a WARNING, not a refusal ────────────

#[test]
fn n1073_cross_tier_duplicate_is_a_warning_on_both_lanes() {
    let src = format!(
        r#"
skill_index demo {{
  tier 1 always {{
    ["core_skill_a"]
  }}
  tier 2 when_matches {{
    [{{ skill: "core_skill_a", triggers: ["дубль"] }}]
  }}
}}

pattern Verify(x: String) -> String {{
  let r = skill_index_verify("{dir}")
  return "ok=" + str(r.ok) + " warns=" + str(len(r.warnings))
}}

flow Main {{ input: String = Verify("") -> output }}
"#,
        dir = corpus_dir_lit()
    );
    let expected = "ok=true warns=1";
    let tw = run_tw(&src)
        .unwrap_or_else(|e| panic!("TW run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(tw.trim_end(), expected, "TW output mismatch\n{src}");
    let vm = run_vm(&src)
        .unwrap_or_else(|e| panic!("VM run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(vm.trim_end(), expected, "VM output mismatch\n{src}");
}

// ── 6. the missing corpus dir ─────────────────────────────────────────

#[test]
fn n1073_missing_corpus_dir_refuses_on_both_lanes() {
    let src = r#"
skill_index demo {
  tier 1 always {
    ["core_skill_a"]
  }
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("tests/fixtures/n1073_no_such_corpus")
  return "unreachable"
}

flow Main { input: String = Verify("") -> output }
"#;
    for (lane, res) in [("TW", run_tw(src)), ("VM", run_vm(src))] {
        let err = res.expect_err(&format!("{lane} must refuse the missing corpus\n{src}"));
        assert!(
            err.contains("[SKILLV_NO_CORPUS]"),
            "{lane}: the typed code is gone: {err}"
        );
    }
}

// ── 7. the path-unsafe declared name: [SKILLV_NAME] BEFORE the read ──

#[test]
fn n1073_path_unsafe_name_refuses_before_the_read() {
    let src = r#"
skill_index demo {
  tier 1 always {
    ["../escape"]
  }
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("tests/fixtures/n1073_corpus")
  return "unreachable"
}

flow Main { input: String = Verify("") -> output }
"#;
    for (lane, res) in [("TW", run_tw(src)), ("VM", run_vm(src))] {
        let err = res.expect_err(&format!("{lane} must refuse the unsafe name\n{src}"));
        assert!(
            err.contains("[SKILLV_NAME]"),
            "{lane}: the typed code is gone: {err}"
        );
        assert!(
            !err.contains("[SANDBOX_VIOLATION]"),
            "{lane}: the NAME gate must fire before the fs gate: {err}"
        );
    }
}

// ── 8. the try-classification: the code survives the try boundary ────

#[test]
fn n1073_try_classifies_the_code_on_both_lanes() {
    let src = r#"
skill_index demo {
  tier 1 always {
    ["ghost_skill"]
  }
}

pattern Probe(x: String) -> String {
  let r = try skill_index_verify("tests/fixtures/n1073_corpus")
  if r.ok == false {
    return r.error.code
  }
  return "OK"
}

flow Main { input: String = Probe("") -> output }
"#;
    let expected = "SKILLV_MISSING";
    let tw = run_tw(src)
        .unwrap_or_else(|e| panic!("TW run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(tw.trim_end(), expected, "TW output mismatch\n{src}");
    let vm = run_vm(src)
        .unwrap_or_else(|e| panic!("VM run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(vm.trim_end(), expected, "VM output mismatch\n{src}");
}
