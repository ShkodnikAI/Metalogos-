#![allow(clippy::disallowed_methods)]

// ── Naryad №1184 (issue #2520, волна W-J, P2, [process]): the review ──
// test of the blocking CI approval-surface-drill (the №1178 review-test
// form): the drill's structure is pinned HERE — removing any of its
// legs turns this test red. The drill itself runs as the blocking CI
// job `approval-surface-drill` over the LIVE tree on every push; this
// test pins the wiring so the lifecycle contract cannot rot silently.
//
// The drill (the №957/№1182/№1178 posture): the FULL lifecycle of the
// VERIFIED human-oversight mandate driven by the REAL binary on FRESH
// processes with the ISOLATED store (METALOGOS_MANDATE_STORE): refuse
// (the c05 negative — a PROGRAM-issued mandate NEVER counts) → `mlog
// approve` → pass → `mlog revoke` → refuse (permanence — the revoked
// mandate never revives, ADR-0249 §2.3); the migration window opens
// LOUDLY ([APPROVAL_ACTOR_UNVERIFIED] on stderr); a CORRUPT store
// refuses loud (a silent pass IS the red drill). Every step prints its
// command + the verdict into the log (the №1178 repro form).
//
// The consumption posture: the drill CONSUMES the CLI and the gate —
// it does not duplicate the №1183 conformance battery (the FORMAT
// evidence) or the №957 Rust pins (the library seam).

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn ci_text() -> String {
    let path = repo_root().join(".github").join("workflows").join("ci.yml");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"))
}

/// The job's own YAML slice (from the job key to the next top-level
/// key) — the posture probes must not mistake another job's lines
/// for this drill's. A top-level key is `\n  ` followed by a
/// NON-space (nested lines carry 4+ spaces).
fn drill_slice() -> String {
    let ci = ci_text();
    let start = ci
        .find("  approval-surface-drill:")
        .unwrap_or_else(|| panic!("the approval-surface-drill job is missing from ci.yml"));
    let rest = &ci[start + 2..];
    let bytes = rest.as_bytes();
    let mut end = rest.len();
    let mut i = 1;
    while i + 2 < bytes.len() {
        if bytes[i] == b'\n' && bytes[i + 1] == b' ' && bytes[i + 2] == b' ' {
            let next = bytes.get(i + 3).copied().unwrap_or(b' ');
            if next != b' ' {
                end = i + 1;
                break;
            }
        }
        i += 1;
    }
    rest[..end].to_string()
}

#[test]
fn the_approval_surface_drill_job_is_wired_blocking() {
    let ci = ci_text();
    assert!(
        ci.contains("  approval-surface-drill:")
            && ci.contains("name: approval-surface-drill (blocking)"),
        "the approval-surface-drill job is missing from ci.yml or lost its \
         blocking name (the №1184 contract)"
    );
    // the build leg: the REAL binary is compiled in the job (the drill
    // is a PROCESS drill, not a unit test)
    assert!(
        drill_slice().contains("cargo build -p metalogos-server --bin mlog"),
        "the drill lost the real-binary build leg (the №1184 contract)"
    );
}

#[test]
fn the_drill_pins_the_full_lifecycle_stages() {
    let job = drill_slice();
    // the isolated store (no real host system — ADR-0211 §6 п.2)
    assert!(
        job.contains("METALOGOS_MANDATE_STORE"),
        "the drill lost the isolated-store override (ADR-0211 §6 п.2 — the \
         drill must never touch a real host store)"
    );
    // stage 1: the c05 negative — the program-issued mandate never
    // counts; the drill's program carries the in-program issuance
    assert!(
        job.contains("approval_issue(\"owner\", \"carrier:cron_run\", 60)"),
        "the drill lost the c05 program shape (the in-program issuance — the \
         negative that must never open the carrier)"
    );
    for needle in [
        "IRREVERSIBLE_NO_GRANT",
        "mlog approve",
        "mlog revoke",
        "a program approved itself",
    ] {
        assert!(
            job.contains(needle),
            "the drill lost the stage-1 negative probe «{needle}» (the c05 \
             negative — a program-issued mandate never counts)"
        );
    }
    // the lifecycle commands on the REAL binary (fresh processes)
    for needle in [
        "$MLOG approve carrier:cron_run --actor drill-owner --ttl 600",
        "$MLOG run /tmp/n1184-c05.mlog",
        "$MLOG revoke carrier:cron_run",
    ] {
        assert!(
            job.contains(needle),
            "the drill lost the lifecycle stage «{needle}» (the refuse → \
             approve → pass → revoke → refuse contract, №1184)"
        );
    }
    // stage 5/6: the revocation verdict + the permanence refusal
    assert!(
        job.contains("revoked: target='carrier:cron_run'"),
        "the drill lost the revocation verdict probe (the honest record of №1182)"
    );
    assert!(
        job.contains("the permanence broke")
            || job.contains("the REVOKED mandate opened the carrier"),
        "the drill lost the permanence refusal probe (ADR-0249 §2.3 — the \
         revoked mandate never revives)"
    );
}

#[test]
fn the_drill_pins_the_fail_closed_negatives() {
    let job = drill_slice();
    // the migration window is LOUD (the №957 §6 п.4 form)
    assert!(
        job.contains("profile legacy { approval: warn }")
            && job.contains("APPROVAL_ACTOR_UNVERIFIED"),
        "the drill lost the loud migration-window leg (the №957 §6 п.4 form — \
         the §12.5 key opens the carrier with [APPROVAL_ACTOR_UNVERIFIED] on \
         stderr)"
    );
    // the corrupt store is a loud refusal — a silent pass IS the red drill
    assert!(
        job.contains("this is not a mandate store") && job.contains("degraded into a silent pass"),
        "the drill lost the corrupt-store negative (the SILENT PASS exclusion — \
         a silent pass must fail the drill)"
    );
    // every step prints its command + verdict (the №1178 repro form)
    assert!(
        job.contains("step() { echo") && job.contains("   PASS"),
        "the drill lost the per-step repro printing (the №1178 form — every \
         step prints the command + the verdict into the log)"
    );
}

#[test]
fn the_drill_consumes_the_surfaces_it_does_not_duplicate() {
    let job = drill_slice();
    // the drill drives the REAL binary — it must not run the conformance
    // battery or the Rust pins (the FORMAT evidence lives in №1183, the
    // seam pins in №957/№1182 — complementary, not redundant)
    assert!(
        !job.contains("conformance_approval") && !job.contains("naryad_1182_revoke_verified"),
        "the drill must not duplicate the battery/pins (the №1184 consumption \
         posture — the drill drives the REAL binary only)"
    );
    assert!(
        !job.contains("cargo test"),
        "the drill is a process drill — it must not run cargo test (the №1178 \
         posture: the drill consumes the compiled binary)"
    );
}
