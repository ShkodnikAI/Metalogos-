// ── tests/naryad_1137_perimeter_hygiene.rs ─────────────────────────
// №1137 (gh#2387, P2, [security]): the perimeter-hygiene naryad from the
// 19.12 external audit (REPORT.md, pin d0ca14a) — S6 + S8; the S9 lane
// lives in metalogos-server/tests/naryad_1137_csp_pin.rs (the wire-level
// CSP pin, the №892 discipline).
//
// S6 — THE REVISIT IS DATED AND GATED: the imap 3.0-alpha comment carried
// «Revisit when imap 3.0 stable ships» with NO date and NO mechanism —
// a pre-release dependency could sit in production unnoticed for years.
// The marker is now REVISIT(YYYY-MM-DD) and the gate
// (scripts/ci/dependency_revisit_gate.py, the blocking
// `dependency-revisit` job) fails on an expired or undated marker (the
// deny-ignore-expiry semantics, №1134: an exception lives, while its
// term lives).
//
// S8 — THE PANIC-SITE RATCHET ON THE MACHINE FACT: the audit's six
// leader files (server.rs 79, io.rs 66, db_ops.rs 63, pdf.rs 48,
// audit.rs 48, memory_store.rs 46) measured on 2026-12-21 carry ZERO
// non-test unwraps — every counted site lives in a #[cfg(test)] module
// or a tests unit-test file (the audit counted test code; the same
// prose-vs-machine class as the 25.09 ignore=112 reconciliation). The
// MACHINE fact was 7 (src/nn/dense.rs 4 + src/nn/serde_weights.rs 3 —
// the run-reachable weights-loading path), ALL TYPED into the existing
// Result<(), String> protocol in this naryad; the debt ratchet
// (scripts/ci/debt_counters.py `unwrap` counter + the `unwrap: 0`
// baseline floor, the №675 only-down rule) makes any NEW panic site a
// blocking failure.
//
// THE MUTATION CONTRACT: dropping the REVISIT marker (or dating it in
// the past) → red; a planted .unwrap() in nn → both this pin and the
// debt gate red; the gates' own mutations were proven locally
// (the expired/undated marker and the planted unwrap each turned their
// gate red before the restore).

#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

fn read(path: &str) -> String {
    let p = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(path);
    fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}

#[test]
fn s6_the_imap_revisit_marker_is_dated_in_the_future() {
    let cargo = read("Cargo.toml");
    let line = cargo
        .lines()
        .find(|l| l.contains("REVISIT("))
        .expect("the imap REVISIT marker must exist in Cargo.toml");
    let start = line.find("REVISIT(").unwrap() + "REVISIT(".len();
    let date = &line[start..start + 10];
    let parsed = chrono_like_parse(date).expect("the marker date must be YYYY-MM-DD");
    let today = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("the clock is sane")
        .as_secs()
        / 86_400;
    assert!(
        parsed > today,
        "the REVISIT date {date} must be in the future (the expired marker is a stale commitment)"
    );
    // The gate that makes the date machine-checked is present.
    let gate = read("scripts/ci/dependency_revisit_gate.py");
    assert!(
        gate.contains("REVISIT(") && gate.contains("STALE revisit commitment"),
        "the dependency_revisit_gate.py must implement the dated-marker contract"
    );
}

// A minimal calendar-aware check (days-since-epoch arithmetic, the leap
// years included via the civil-from-days form) — no external crates in
// the test harness.
fn chrono_like_parse(date: &str) -> Option<u64> {
    let mut parts = date.split('-');
    let y: i64 = parts.next()?.parse().ok()?;
    let m: i64 = parts.next()?.parse().ok()?;
    let d: i64 = parts.next()?.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    // Howard Hinnant's civil_from_days, signed — exact for 1970..9999.
    let y_adj = if m <= 2 { y - 1 } else { y };
    let era = if y_adj >= 0 { y_adj } else { y_adj - 399 } / 400;
    let yoe = y_adj - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    if days < 0 {
        return None;
    }
    Some(days as u64)
}

#[test]
fn s8_the_nn_weights_path_carries_no_panic_sites() {
    // The run-reachable weights-loading path is typed end-to-end (the
    // Result<(), String> protocol); a planted .unwrap() here is a NEW
    // panic site in production code — the ratchet refuses it.
    for path in ["src/nn/dense.rs", "src/nn/serde_weights.rs"] {
        let text = read(path);
        assert!(
            !text.contains(".unwrap()"),
            "{path} must carry zero .unwrap() sites (the №1137 S8 typization); \
             a new one must land as a typed error"
        );
    }
}

#[test]
fn s8_the_debt_baseline_pins_the_zero_unwrap_floor() {
    let baseline = read("scripts/ci/debt_baseline.txt");
    assert!(
        baseline.contains("unwrap: 0"),
        "the debt baseline must pin the unwrap floor at 0 (the №1137 fact: \
             the machine fact 7 was typed down to 0 in the same PR)"
    );
    let counter = read("scripts/ci/debt_counters.py");
    assert!(
        counter.contains("'unwrap'") && counter.contains("unwrap_inventory"),
        "debt_counters.py must carry the unwrap counter (the blocking \
             debt-gate enforces the floor)"
    );
}

#[test]
fn s8_the_six_audit_leaders_carry_no_new_unwraps_in_production() {
    // The honest S8 reconciliation: the audit's per-file numbers counted
    // test code. The production parts of the six leader files stay at
    // zero — a new non-test unwrap lands as debt the gate refuses.
    for path in [
        "src/builtins/io.rs",
        "src/db_ops.rs",
        "src/builtins/pdf.rs",
        "src/audit.rs",
        "src/memory_store.rs",
    ] {
        let text = read(path);
        let prod = text.split("#[cfg(test)]").next().unwrap_or(&text);
        assert!(
            !prod.contains(".unwrap()"),
            "{path}: the production (pre-#[cfg(test)]) region must stay unwrap-free"
        );
    }
}
