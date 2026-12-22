// ── tests/naryad_1138_docs_line_gate.rs ────────────────────────────
// №1138 (gh#2388, P2, [docs]): A3 of the external audit 19.12.2026
// (REPORT.md, pin d0ca14a) — the readability of the honest index.
//
// THE FACT: docs/limitations.md carried 34 lines longer than 1000 chars
// (10 over 2000; the record-holder was the 3480-char interprocedural
// taint row) — the «cell = mini article» format let the honest-index
// numbers drift (the S4 README split drift was one consequence, fixed
// in №1135). The owner's word 20.12.2026 («Принимаю твои рекомендации,
// заводи»): the auditor's mechanical 400-char limit is REJECTED (the
// format is a deliberate design choice); the re-topology is targeted
// and loss-free.
//
// THE FORM: every over-1000 row is rebuilt as «short in-cell summary +
// row-note footnote» — the FULL original cell text lives verbatim in
// the row-notes block under its table (facts, refusal classes, naryad
// numbers and links unchanged; only the topology moved). The machine
// fact after the re-topology: ZERO lines over 1000 in limitations.md.
//
// THE GATE: scripts/ci/docs_line_length_gate.py (the blocking
// `docs-line-length` job) — the baseline
// scripts/ci/docs_line_length_baseline.txt records the over-1000 counts
// per scoped file (limitations.md 0, threat-model.md 27,
// advisory-2026-11-12.md 0 — the fact at the landing, main c545254) and
// must EQUAL the measured fact in BOTH directions: a new over-threshold
// line is a violation (the only-down ratchet — growth is forbidden), a
// stale-high baseline is a drift too (the fact is synced: when the fact
// improves, the baseline is lowered IN THE SAME PR).
//
// THE MUTATION CONTRACT (all three branches proven — the probes run
// LIVE in this test against a temp-tree copy via the gate's --root
// harness): planting a >1000-char line → red; a stale-high baseline →
// red; the untouched tree → green.

#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

fn read(path: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

const THRESHOLD: usize = 1000;
const SCOPE: [&str; 3] = [
    "docs/limitations.md",
    "docs/threat-model.md",
    "docs/security/advisory-2026-11-12.md",
];

fn over_threshold(path: &Path) -> usize {
    fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
        .lines()
        .filter(|l| l.chars().count() > THRESHOLD)
        .count()
}

#[test]
fn a3_limitations_has_zero_lines_over_1000_chars() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let n = over_threshold(&root.join("docs/limitations.md"));
    assert_eq!(
        n, 0,
        "docs/limitations.md must carry ZERO lines over {THRESHOLD} chars after the №1138 re-topology (got {n})"
    );
}

#[test]
fn a3_the_rebuilt_rows_keep_their_verbatim_text_in_the_row_notes() {
    let text = read("docs/limitations.md");
    // Three fragments that now live ONLY in the row-note footnotes (the
    // verbatim continuation of the summarised cells): the facts stay,
    // only the topology moved.
    let verbatim_fragments = [
        // the interprocedural-taint row (the 3480-char record-holder)
        "What the lattice STILL does not catch, each with its minimal example",
        // the runtime value-label second line (№952)
        "The static-off silencer `METALOGOS_STATIC_LABEL_GATE_OFF=1` is TEST-ONLY",
    ];
    for frag in verbatim_fragments {
        assert!(
            text.contains(frag),
            "the verbatim cell text was lost in the re-topology: {frag}"
        );
    }
    // the row-notes blocks are present and labelled
    let notes = text.matches("№1138 (gh#2388) row-notes").count();
    assert!(
        notes >= 8,
        "the row-notes blocks are missing (got {notes} labels; every rebuilt table needs one)"
    );
    // every in-cell footnote reference has its definition
    for line in text.lines() {
        for cap in line.match_indices("[^L").map(|(i, _)| &line[i..]) {
            let end = cap.find(']').expect("a footnote ref must close");
            let ref_id = &cap[..=end];
            if ref_id.starts_with("[^L") && ref_id.len() > 4 {
                let def = format!("{ref_id}:");
                assert!(
                    text.contains(&def),
                    "the footnote reference {ref_id} has no row-note definition in limitations.md"
                );
            }
        }
    }
}

#[test]
fn a3_the_baseline_records_the_landing_fact_per_scoped_file() {
    let baseline = read("scripts/ci/docs_line_length_baseline.txt");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let expected = [
        ("docs/limitations.md", 0),
        ("docs/threat-model.md", 27),
        ("docs/security/advisory-2026-11-12.md", 0),
    ];
    for (rel, want) in expected {
        let actual = over_threshold(&root.join(rel));
        assert_eq!(
            actual, want,
            "{rel}: the measured fact {actual} must equal the pinned baseline {want} (the fact is synced)"
        );
        let row = format!("{rel} {want}");
        assert!(
            baseline.contains(&row),
            "the baseline must carry the landing fact as `{row}`"
        );
    }
}

#[test]
fn a3_the_gate_implements_the_exact_sync_ratchet() {
    let gate = read("scripts/ci/docs_line_length_gate.py");
    assert!(
        gate.contains("docs_line_length_baseline.txt"),
        "the gate must read the checked-in baseline"
    );
    assert!(
        gate.contains("only-down"),
        "the gate must state the only-down ratchet"
    );
    assert!(
        gate.contains("--root"),
        "the gate must expose the --root mutation-probe harness"
    );
    // the CI job exists and is blocking
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("docs-line-length (blocking)")
            && ci.contains("python3 scripts/ci/docs_line_length_gate.py"),
        "the blocking docs-line-length CI job must invoke the gate"
    );
}

// ── the live mutation probes (the issue's mutation contract) ────────

fn run_gate(root: &Path) -> (bool, String) {
    let gate =
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("scripts/ci/docs_line_length_gate.py");
    let out = Command::new("python3")
        .arg(&gate)
        .arg("--root")
        .arg(root)
        .output()
        .expect("the gate subprocess must start");
    (
        out.status.success(),
        String::from_utf8_lossy(&out.stdout).to_string() + &String::from_utf8_lossy(&out.stderr),
    )
}

fn temp_root(tag: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("n1138_{}_{}", tag, std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("docs/security")).expect("temp docs/security");
    fs::create_dir_all(base.join("scripts/ci")).expect("temp scripts/ci");
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    for rel in SCOPE {
        let src = root.join(rel);
        let dst = base.join(rel);
        fs::copy(&src, &dst).unwrap_or_else(|e| panic!("copy {rel}: {e}"));
    }
    fs::copy(
        root.join("scripts/ci/docs_line_length_baseline.txt"),
        base.join("scripts/ci/docs_line_length_baseline.txt"),
    )
    .expect("copy baseline");
    base
}

#[test]
fn a3_mutation_the_gate_is_green_on_the_untouched_tree() {
    let root = temp_root("green");
    let (ok, out) = run_gate(&root);
    assert!(ok, "the untouched tree must be green, got: {out}");
    assert!(
        out.contains("the fact is synced"),
        "the green line must state the synced fact, got: {out}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a3_mutation_a_planted_over_threshold_line_is_red() {
    let root = temp_root("planted");
    let p = root.join("docs/limitations.md");
    let mut text = fs::read_to_string(&p).expect("read limitations copy");
    text.push_str(&format!("| planted {} |\n", "x".repeat(1100)));
    fs::write(&p, &text).expect("plant the line");
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "a planted >1000-char line MUST turn the gate red — the only-down ratchet failed: {out}"
    );
    assert!(
        out.contains("new violation") && out.contains("docs/limitations.md"),
        "the red report must name the file and the violation, got: {out}"
    );
    let _ = fs::remove_dir_all(&root);
}

#[test]
fn a3_mutation_a_stale_high_baseline_is_red() {
    let root = temp_root("stale");
    let p = root.join("scripts/ci/docs_line_length_baseline.txt");
    let text = fs::read_to_string(&p).expect("read baseline copy");
    fs::write(
        &p,
        text.replace("docs/threat-model.md 27", "docs/threat-model.md 26"),
    )
    .expect("desync the baseline");
    let (ok, out) = run_gate(&root);
    assert!(
        !ok,
        "a stale-high baseline MUST turn the gate red (the fact is synced): {out}"
    );
    assert!(
        out.contains("docs/threat-model.md"),
        "the red report must name the desynced file, got: {out}"
    );
    let _ = fs::remove_dir_all(&root);
}
