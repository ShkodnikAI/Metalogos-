// ── tests/naryad_1023_snapshot_empty_journal.rs ──────────────────────
// №1023 (issue #2125, пакет M1-3): the empty-journal refusal, ISOLATED
// in its own file — cargo test runs one process per test file, so this
// single test sees a FRESH (empty) in-memory ledger deterministically.
// (Tests inside one file share the ledger_state and run in parallel —
// the empty-ness would be racy there.)
#![allow(clippy::disallowed_methods)]

use metalogos::ledger;

/// The empty-journal snapshot refuses LOUDLY with the remediation
/// (the fixed behavior — no more self-refusing chains).
#[test]
fn n1023_snapshot_on_empty_journal_refuses_loudly() {
    // The fresh-process ledger is empty (in-memory per process).
    let err = ledger::snapshot()
        .expect_err("the snapshot on the EMPTY journal must refuse loudly (№1023)");
    assert!(
        err.contains("ledger_snapshot")
            && err.contains("EMPTY")
            && err.contains("ledger_rotate()")
            && err.contains("ledger_snapshot()"),
        "the refusal carries the remediation (rotate first): {}",
        err
    );
    // The refusal left no row behind — the journal stays empty.
    assert_eq!(
        ledger::count().unwrap_or(u64::MAX),
        0,
        "the failed snapshot does not append anything"
    );
}
