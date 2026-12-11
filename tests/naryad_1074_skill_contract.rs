// ── №1074 (wave AN-1, issue #2242): the skill-unit contract — the
// verifier integration ────────────────────────────────────────────────
//
// The contract pins (both lanes, the run_tw/run_vm parity harness):
//   1. the contract-compliant corpus (examples/skills/, the REAL repo
//      example units) verifies with contract rows all-ok and zero
//      warnings — the green path of docs/skill-unit-contract.md;
//   2. a unit with NO required sections → NOT a refusal: the permissive
//      MVP form — ok stays true, ONE warning carries the missing list
//      ([описание, для агента] — the bilingual header set missed), and
//      the contract row spells the same;
//   3. a unit whose h1 does not match the skill name → the `h1` missing
//      item (the sections themselves pass through the EN aliases —
//      Description/For the agent are accepted, the recorded
//      owner-acceptance default);
//   4. the EN-alias headers verify ALL-OK (the language of a unit's
//      body is the author's choice; the header forms are the contract).
//
// The negative fixtures live in tests/fixtures/n1074_bad_unit/ and
// tests/fixtures/n1074_h1_mismatch/ (committed: the verifier needs REAL
// files — the R57 principle). The №1073 corpus fixtures were brought to
// the contract form in the same naryad (the green path of №1073 stays
// warns=0 — now because the units comply, not because the check was
// absent).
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

fn assert_both_lanes(src: &str, expected: &str) {
    let tw = run_tw(src)
        .unwrap_or_else(|e| panic!("TW run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(tw.trim_end(), expected, "TW output mismatch\n{src}");
    let vm = run_vm(src)
        .unwrap_or_else(|e| panic!("VM run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(vm.trim_end(), expected, "VM output mismatch\n{src}");
}

// ── 1. the repo examples comply: contract rows all-ok, no warnings ───

#[test]
fn n1074_examples_skills_verify_all_ok_on_both_lanes() {
    let src = r#"
skill_index dept {
  tier 1 always {
    ["core_skill_a", "core_skill_b"]
  }
  tier 2 when_matches {
    [{ skill: "market_skill", triggers: ["рынок", "актив", "товар"] }]
  }
  budget: 25000 tokens,
  truncation: whole_skill_only
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("examples/skills")
  return "ok=" + str(r.ok) + " checked=" + str(r.checked) + " warns=" + str(len(r.warnings)) + " rows=" + str(len(r.contract)) + " c0=" + get(r.contract, 0)
}

flow Main { input: String = Verify("") -> output }
"#;
    assert_both_lanes(
        src,
        "ok=true checked=3 warns=0 rows=3 c0=core_skill_a: ok",
    );
}

// ── 2. the no-sections unit: the permissive warning, never a refusal ─

#[test]
fn n1074_missing_sections_are_a_warning_not_a_refusal_on_both_lanes() {
    let src = r#"
skill_index demo {
  tier 1 always {
    ["bad_unit"]
  }
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("tests/fixtures/n1074_bad_unit")
  return "ok=" + str(r.ok) + " warns=" + str(len(r.warnings)) + " c0=" + get(r.contract, 0) + " w0=" + get(r.warnings, 0)
}

flow Main { input: String = Verify("") -> output }
"#;
    assert_both_lanes(
        src,
        "ok=true warns=1 c0=bad_unit: missing [описание, для агента] w0=demo: skill 'bad_unit' violates the skill-unit contract (missing: [описание, для агента])",
    );
}

// ── 3. the drifted h1: the `h1` missing item, EN aliases accepted ────

#[test]
fn n1074_h1_mismatch_rides_the_contract_row_on_both_lanes() {
    let src = r#"
skill_index demo {
  tier 1 always {
    ["h1_mismatch"]
  }
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("tests/fixtures/n1074_h1_mismatch")
  return "ok=" + str(r.ok) + " warns=" + str(len(r.warnings)) + " c0=" + get(r.contract, 0)
}

flow Main { input: String = Verify("") -> output }
"#;
    assert_both_lanes(src, "ok=true warns=1 c0=h1_mismatch: missing [h1]");
}

// ── 4. the EN-alias headers are the contract too: all-ok ─────────────

#[test]
fn n1073_corpus_brought_to_the_contract_stays_all_ok_on_both_lanes() {
    // The №1073 corpus fixtures now carry the EN-alias headers (the
    // recorded owner-acceptance default of №1074): the SAME corpus that
    // pinned warns=0 for №1073 keeps warns=0 — now through the contract
    // pass, not in its absence.
    let src = r#"
skill_index demo {
  tier 1 always {
    ["core_skill_a", "core_skill_b"]
  }
}

pattern Verify(x: String) -> String {
  let r = skill_index_verify("tests/fixtures/n1073_corpus")
  return "ok=" + str(r.ok) + " warns=" + str(len(r.warnings)) + " c1=" + get(r.contract, 1)
}

flow Main { input: String = Verify("") -> output }
"#;
    assert_both_lanes(src, "ok=true warns=0 c1=core_skill_b: ok");
}
