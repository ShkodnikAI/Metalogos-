// ── tests/naryad_1022_consent_action_ledger.rs ───────────────────────
// №1022 (issue #2124, пакет M1-2, внешний аудит «Проба» 28.11.2026):
// the consent events reach the SIGNED chain. The audit reproduced on
// the release binary: `consent_grant: 0 → 0 | ledger_rotate: 0 → 1`
// — `ledger_count()` did not see the grant; the REFERENCE wording
// («record the grant in the ledger») read as the signed chain while
// the row landed only in the UNSIGNED consent SQLite.
//
// The fix pinned here (ADDITIVE — the naryad's ban):
//   - the consent-ledger SQLite STAYS (the revoked-semantics store,
//     src/consent.rs — the active-grant read is untouched);
//   - `consent_grant`/`consent_revoke` additionally journal the FACT
//     rows into the signed action ledger (consent.grant / consent.revoke,
//     the ADR-0167 action-path convention, best-effort);
//   - the signed chain carries the grant FACTS only — the personal
//     value content and the note never enter it;
//   - after the fix the grant is visible to `ledger_count()` AND the
//     chain passes the external verify (export → verify_file).
#![allow(clippy::disallowed_methods)]

use metalogos::consent;

/// The audit's reproduction: the grant FACT visible to the signed
/// chain's counter (the release binary showed 0 → 0; the fix shows
/// the row).
#[test]
fn n1022_grant_revoke_rows_reach_the_action_ledger() {
    let before = metalogos::ledger::count().unwrap_or(0);
    consent::record_grant("patient-42", "camera.face_match", 3600).expect("the grant lands");
    let after_grant = metalogos::ledger::count().unwrap_or(0);
    assert!(
        after_grant > before,
        "the grant journals a consent.grant row into the signed action ledger"
    );
    consent::record_revoke(Some("camera.face_match")).expect("the revoke lands");
    let after_revoke = metalogos::ledger::count().unwrap_or(0);
    assert!(
        after_revoke > after_grant,
        "the revoke journals a consent.revoke row"
    );
}

/// The revoke-all form journals too (the `<all>` scope fact).
#[test]
fn n1022_revoke_all_journals() {
    let before = metalogos::ledger::count().unwrap_or(0);
    consent::record_revoke(None).expect("the revoke-all lands");
    let after = metalogos::ledger::count().unwrap_or(0);
    assert!(
        after > before,
        "the revoke-ALL journals a consent.revoke row (the <all> scope)"
    );
}

/// The signed chain VERIFIES after the consent rows (the Done-criterion
/// 3: the chain passes `mlog ledger verify` — here the pure external
/// check: export_jsonl → verify_file, hash + Ed25519 over the re-parsed
/// JSONL).
#[test]
fn n1022_signed_chain_verifies_after_consent_rows() {
    consent::record_grant("patient-7", "voice.transcribe", 0).expect("the grant lands");
    let jsonl = metalogos::ledger::export_jsonl().expect("the export");
    let path = std::env::temp_dir().join(format!("n1022_chain_{}.jsonl", std::process::id()));
    std::fs::write(&path, &jsonl).expect("the temp export");
    // `Ok(report)` IS the valid verdict (№415: Err = the structural
    // fault with the position); the report carries the shape facts.
    let report = metalogos::ledger::verify_file(&path, None, None)
        .expect("the exported chain verifies externally (Err = a fault)");
    std::fs::remove_file(&path).ok();
    // `anchored_start` is the out-of-band anchor fact (a fresh
    // in-process chain has none — §7); the VERIFY verdict itself is the
    // `Ok(...)` above (№415: Err = the structural fault with position).
    assert!(
        report.records > 0,
        "the signed chain verifies after the consent rows: {} records",
        report.records
    );
}

/// The ban's positive half: the consent-ledger SQLite semantics are
/// UNTOUCHED — the active-grant read still answers (grant then revoke
/// deactivates; the store rows survive).
#[test]
fn n1022_consent_store_semantics_untouched() {
    consent::record_grant("patient-9", "camera.snapshot", 0).expect("the grant lands");
    assert!(
        consent::active_grant_for("camera.snapshot"),
        "the active-grant read answers on the consent ledger (the SSOT store)"
    );
    consent::record_revoke(Some("camera.snapshot")).expect("the revoke lands");
    assert!(
        !consent::active_grant_for("camera.snapshot"),
        "the revoke deactivates the grant (the revoked semantics live in the store)"
    );
}
