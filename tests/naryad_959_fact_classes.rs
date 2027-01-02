// ── №959 (issue #1926): the fact CLASSES and the slot SURFACES ─────────
//
// The fact the audit of 12.11 left behind: the Phase-8 machine facts count
// the PRESENCE OF AN ANCHOR — a decision name in a test file, `pub fn
// replay_gate` in a module, eight test-function names, twelve headings, a
// seed region. Those are real things to check and the gates that read them
// are honest gates. But an anchor is not a BEHAVIOUR, and a tree can carry
// every anchor of a capability no user can invoke: read as readiness,
// `TERMINAL_STOP 13/13` says more than the tree supports.
//
// So every fact declares its class and every slot its surface, in
// `scripts/ci/slot_class_roster.txt`, and this file is the driver that
// keeps the roster honest from the Rust side — the №551 form (the CI lane
// runs the python gate; the test lane runs it too, so the class cannot
// drift between CI runs).
//
// THE MUTATION THIS FILE PINS (the issue's «сделано, когда»): declare a
// fact behavioural WITHOUT its executable test and `gen_metrics.py --check`
// must go RED. `n959_behavioural_without_exec_is_red` performs exactly that
// mutation on a COPY of the roster text and asserts the refusal;
// `scripts/mutation_verify_959.sh` does the same against the live tree.
// (The mutation's shape is class-agnostic since the party-A flips — №1188:
// a live `exec=` needle is stripped from a behavioural row; the original
// «relabel structural → behavioural» form moved when the rows legitimately
// flipped, and the test repaired its target, never the gate.)
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    let m = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    Path::new(&m).to_path_buf()
}

/// Run a short python snippet against the live `gen_metrics` module and
/// return its stdout. The gate itself is python (the generator's home);
/// this test is the driver, not a re-implementation (the №924 rule: a
/// substituted checker never counts).
fn gen_metrics_eval(snippet: &str) -> String {
    let root = repo_root();
    let out = Command::new("python3")
        .arg("-I")
        .arg("-c")
        .arg(format!(
            "import sys; sys.path.insert(0, 'scripts')\nimport gen_metrics as g\n{snippet}"
        ))
        .current_dir(&root)
        .output()
        .expect("python3 runs");
    assert!(
        out.status.success(),
        "the gen_metrics snippet failed: {}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// The roster parses, and it is IN SYNC with the live tree in both
/// directions (a dead evidence needle, a behavioural claim with no live
/// executed test, a kernel-only row whose module gained a surface).
#[test]
fn n959_the_slot_class_roster_is_in_sync_with_the_tree() {
    let problems = gen_metrics_eval("print(len(g.slot_class_problems()))");
    assert_eq!(
        problems, "0",
        "the fact-class roster diverged from the tree — run \
         `python3 -I scripts/gen_metrics.py --check` for the named rows"
    );
}

/// The three counts are PRINTED, and the structural one still covers all
/// 13 slots (the anchors are real; the only-up floor over them stands).
/// The behavioural and user-surface counts are the honest additions. The
/// №959-era text said they were «deliberately allowed to be low» — that
/// was the wave's START state; the wave W-AK (the owner's dispatch word
/// gh#2534, the contract ADR-0250 §2.3/§2.4) closed point (1) of the
/// ADR-0221 §2.3a amendment (Accepted — the owner's verbatim «Принято»,
/// ACC-1, 2026-12-11, №1075): every slot's fact is behavioural now, and
/// the only-up discipline continues in the gate_046 wave floors
/// (goal_behavioural_min / goal_user_surface_min — the FLOOR LOWERING
/// REFUSED refusal).
#[test]
fn n959_the_three_counts_are_live_and_the_structural_one_is_complete() {
    let counts = gen_metrics_eval(
        "c = g.slot_class_counts(); \
         print(c['slots'], c['structural'], c['behavioural'], c['user_surface'])",
    );
    let nums: Vec<usize> = counts
        .split_whitespace()
        .map(|s| s.parse().expect("a number"))
        .collect();
    assert_eq!(nums.len(), 4, "expected four counts, got {counts:?}");
    let (slots, structural, behavioural, surface) = (nums[0], nums[1], nums[2], nums[3]);
    assert_eq!(slots, 13, "the slot set is the ADR-0221 thirteen");
    assert_eq!(
        structural, 13,
        "every slot's fact must still count a live anchor — a dropped \
         anchor is a gate failure, not a class change"
    );
    assert!(
        behavioural >= 1,
        "at least one fact must be behavioural (C9 TAINT_PROGRAMS_PER_RUN, \
         naryad №956) — a tree with zero behavioural facts has no executed \
         number anywhere, which is the state this naryad exists to name"
    );
    assert!(
        behavioural <= slots && surface <= slots,
        "a count cannot exceed the slot set"
    );
    // The AMENDED state (the ADR-0221 §2.3a closure, the wave W-AK): the
    // counts may only be RAISED by WIRING something, never by relabelling
    // (the roster check above is what enforces that); with the party-B
    // flips (№1189) every slot is behavioural-GREEN — this assert records
    // the amendment state the gate_046 wave floors now hold only-up.
    assert_eq!(
        behavioural, slots,
        "the ADR-0221 §2.3a closure state moved: behavioural {behavioural}/{slots} \
         — if a slot UN-flipped, restore its executed test honestly (never a \
         relabel); the wave floors live in scripts/ci/gate_046_goals.txt"
    );
    assert_eq!(
        surface, slots,
        "the user-surface closure state moved: {surface}/{slots} — every slot's \
         capability must stay reachable through a builtin, the CLI or a \
         declaration (the №959 both-directions gate)"
    );
}

/// THE MUTATION. A behavioural fact stripped of its `exec=` needle must be
/// REFUSED. The mutation runs on a copy of the roster text in memory —
/// the live tree is never touched.
#[test]
fn n959_behavioural_without_exec_is_red() {
    let roster = repo_root()
        .join("scripts")
        .join("ci")
        .join("slot_class_roster.txt");
    let text = std::fs::read_to_string(&roster).expect("the roster is readable");
    // Strip C8/REPLAY_MATCH's exec= needle — the party-A flip (№1188) made
    // the row behavioural WITH its live needle, so the mutation that pins
    // «behavioural without an executable test» is now the needle-strip: a
    // behavioural claim with no executed test behind it. (The original form
    // — relabelling the structural row — moved when the row legitimately
    // flipped; the target was repaired, the gate was not.)
    let mutated = text.replace(
        " exec=tests/naryad_1188_behavioral_party_a.rs#the C8 REPLAY_MATCH counter and the run must not diverge",
        "",
    );
    assert_ne!(
        mutated, text,
        "the C8 row moved — repair this mutation target, not the gate"
    );
    let out = gen_metrics_eval(&format!(
        "rows = g._slot_class_rows({mutated:?})\n\
         probs = g.slot_class_problems(rows)\n\
         print('PROBLEMS', len(probs))\n\
         print('\\n'.join(probs))\n\
         c = g.slot_class_counts(rows)\n\
         print('BEHAVIOURAL', c['behavioural'])"
    ));
    assert!(
        out.contains("PROBLEMS 1"),
        "a behavioural claim with no executable test must be exactly one \
         named problem; got:\n{out}"
    );
    assert!(
        out.contains("class=behavioural with NO exec="),
        "the refusal must NAME the missing executed test — a gate that \
         fails without saying why teaches nothing; got:\n{out}"
    );
    assert!(
        out.contains("BEHAVIOURAL 0"),
        "fail-closed: while the roster disagrees with the tree the \
         behavioural count must read 0, never the relabelled number; \
         got:\n{out}"
    );
}

/// The other direction of the same honesty: a `kernel-only` row whose
/// module HAS a user surface is also a refusal. Relabelling C1 (a real
/// builtin surface) as kernel-only must be caught — an understated row
/// hides a capability as surely as an overstated one overclaims it.
#[test]
fn n959_an_understated_surface_is_red_too() {
    let roster = repo_root()
        .join("scripts")
        .join("ci")
        .join("slot_class_roster.txt");
    let text = std::fs::read_to_string(&roster).expect("the roster is readable");
    // Understate C1/ATTEST_MAP — a real builtin surface. The party-A flip
    // (№1188) made the row behavioural; the mutation is class-agnostic
    // (whatever the class, the declared surface must AGREE with the
    // reachability scan).
    let mutated = text.replace(
        "surface=builtin module=src/nn/attest.rs",
        "surface=kernel-only module=src/nn/attest.rs",
    );
    assert_ne!(mutated, text, "the C1 row moved — repair the target");
    let out = gen_metrics_eval(&format!(
        "rows = g._slot_class_rows({mutated:?})\n\
         print('\\n'.join(g.slot_class_problems(rows)) or 'NONE')"
    ));
    assert!(
        out.contains("surface=kernel-only but a builtin/CLI file NOW names"),
        "a kernel-only row over a module with a live builtin surface must \
         be refused, and the refusal must say which module; got:\n{out}"
    );
}

/// The renamed fact (the issue's п.2): the live machine fact is
/// `TAINT_GENERATOR_SPACE`, and the behavioural counterpart from №956
/// stands beside it rather than replacing it — a product over a space is
/// still a fact about the generator, it is just not a fact about a run.
#[test]
fn n959_the_generator_space_is_renamed_and_the_run_fact_stands_beside_it() {
    let metrics = std::fs::read_to_string(repo_root().join("docs").join("metrics.md"))
        .expect("metrics.md readable");
    assert!(
        metrics.contains("TAINT_GENERATOR_SPACE"),
        "the renamed fact is missing from the generated table"
    );
    assert!(
        metrics.contains("TAINT_PROGRAMS_PER_RUN"),
        "the behavioural counterpart (№956) must stand beside the space"
    );
    assert!(
        metrics.contains("TERMINAL_STOP by CLASS"),
        "the class split must be in the generated table (the issue's п.1)"
    );
    let plan = std::fs::read_to_string(repo_root().join("docs").join("PLAN-SUMMARY.md"))
        .expect("PLAN-SUMMARY.md readable");
    assert!(
        plan.contains("TERMINAL_STOP by class"),
        "the class split must be in the PLAN-SUMMARY numbers block too"
    );
}

/// The ADR-0221 amendment is **Accepted**: the owner's explicit verbatim
/// «Принято» (2026-12-11, the ACC-1 dispatch — naryad №1075). This test
/// is the guard in BOTH directions: against a silent promotion (the
/// канон §13.14 п.6 rule — an agent never marks an ADR Accepted without
/// the verbatim) and against a silent demotion of the accepted status.
#[test]
fn n959_the_adr_amendment_is_accepted_with_the_owner_verbatim() {
    let adr = std::fs::read_to_string(
        repo_root()
            .join("docs")
            .join("adr")
            .join("0221-terminal-stop-1-0.md"),
    )
    .expect("ADR-0221 readable");
    assert!(
        adr.contains("### 2.3a AMENDMENT (naryad №959"),
        "the §2.3a amendment is missing from ADR-0221"
    );
    let amendment = adr
        .split("### 2.3a AMENDMENT")
        .nth(1)
        .expect("the amendment section")
        .split("### 2.4")
        .next()
        .expect("the amendment ends before §2.4");
    assert!(
        amendment.contains("status **Accepted**"),
        "the amendment was accepted by the owner's verbatim «Принято» \
         (2026-12-11, naryad №1075) — the status must not silently revert \
         to Proposed"
    );
    assert!(
        amendment.contains("«Принято»"),
        "the acceptance must carry the owner's verbatim in the record \
         itself (канон §13.14 п.6 — the verbatim rides the flip)"
    );
    assert!(
        amendment.contains("break attempt"),
        "the amendment must carry the fourth gate item (an external break \
         attempt that found no bypass) — the owner's directive of 12.11"
    );
}

/// The kernel-only marks are in the reader-facing documents (the issue's
/// п.3): the per-slot table in limitations.md and the «what is NOT here»
/// note in REFERENCE.md.
#[test]
fn n959_the_kernel_only_marks_are_in_the_reader_documents() {
    let lim = std::fs::read_to_string(repo_root().join("docs").join("limitations.md"))
        .expect("limitations.md readable");
    assert!(
        lim.contains("kernel → surface"),
        "limitations.md lost the per-slot kernel→surface table"
    );
    for slot in ["C4", "C7", "C8", "C12", "C13"] {
        assert!(
            lim.contains(&format!("| {slot} |")),
            "limitations.md lost the {slot} row"
        );
    }
    let reference =
        std::fs::read_to_string(repo_root().join("REFERENCE.md")).expect("REFERENCE.md readable");
    assert!(
        reference.contains("the kernel-only capabilities"),
        "REFERENCE.md lost the note on what is deliberately NOT in it"
    );
}
