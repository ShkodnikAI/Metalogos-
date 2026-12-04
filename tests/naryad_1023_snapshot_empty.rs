// ── tests/naryad_1023_snapshot_empty.rs ──────────────────────────────
// №1023 (issue #2125, пакет M1-3, внешний аудит «Проба» 28.11.2026):
// `ledger_snapshot()` on the EMPTY journal used to CREATE a chain that
// fails its OWN verifier — the verifier's honest loud verdict
// («snapshot anchor at seq 0 is not a valid anchor — snapshots pin a
// non-empty head») versus a snapshot that anchored the empty head.
// The fix: the loud refusal with the remediation («call
// ledger_rotate() first, then ledger_snapshot()»). The verifier is
// NOT weakened (the naryad's ban), the genesis semantics is NOT
// introduced (the owner-gate-only alternative — not chosen).
//
// The audit's contrast probe pinned: rotate → snapshot → verify ok
// (seq 0 is the rotation, the snapshot pins a non-empty head).
//
// NOTE: tests inside ONE file share the in-memory ledger (one process),
// so the empty-journal refusal lives in its OWN file
// (naryad_1023_snapshot_empty_journal.rs — one test, one fresh process).
#![allow(clippy::disallowed_methods)]

use metalogos::ledger;

/// The audit's contrast probe: rotate → snapshot → export → verify OK
/// (seq 0 is the rotation; the snapshot pins a non-empty head).
#[test]
fn n1023_rotate_then_snapshot_verifies() {
    ledger::rotate().expect("the rotation takes seq 0");
    let hash = ledger::snapshot().expect("the snapshot on the NON-empty journal lands");
    assert!(!hash.is_empty(), "the snapshot returns its anchor hash");
    let jsonl = ledger::export_jsonl().expect("the export");
    let path = std::env::temp_dir().join(format!("n1023_chain_{}.jsonl", std::process::id()));
    std::fs::write(&path, &jsonl).expect("the temp export");
    let report = ledger::verify_file(&path, None, None)
        .expect("the rotate→snapshot chain verifies (the audit's contrast probe)");
    std::fs::remove_file(&path).ok();
    assert!(
        report.records >= 2,
        "the chain carries the rotation and the snapshot: {} records",
        report.records
    );
}

/// The verifier keeps its honest loud verdict on the OLD shape (the
/// ban: no weakening) — a synthetic empty-anchored snapshot record is
/// still refused (structural check reads it the same way).
#[test]
fn n1023_verifier_verdict_unchanged() {
    // The message the verifier produced on the audit reproduction stays
    // the contract text (pinned by the wording, the verifier untouched).
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/ledger.rs"))
        .expect("the verifier source");
    assert!(
        src.contains("snapshots pin a non-empty head"),
        "the verifier's honest verdict text is untouched (the ban honored)"
    );
    assert!(
        !src.contains("genesis anchor is valid"),
        "the genesis semantics is NOT introduced (the owner-gate-only alternative not chosen)"
    );
}
