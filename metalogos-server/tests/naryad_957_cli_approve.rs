//! ── Naryad №957 (issue #1924, ADR-0211 §3, [security][consent], P1) —
//! the CLI e2e: the HOST issuance of the verified mandate ────────────────
//!
//! The «сделано, когда» form of the naryad, run against the REAL binary:
//! the c05 program refuses; `mlog approve carrier:cron_run --actor owner
//! --ttl 60` issues the verified mandate into the host-owned persisted
//! store; the SAME program then passes — on a fresh process (the store
//! survives the restart, because the mandate never lived in the
//! process). The store path is a tempdir per test (the
//! `METALOGOS_MANDATE_STORE` override — the host contour's form).
//!
//! The mutation contract: counting a program-issued mandate (the gate
//! accepting actor_verified=false) reds
//! `tests/naryad_957_verified_mandate.rs::n957_the_c05_probe_refuses_a_program_issued_mandate`
//! — the mechanical form is `scripts/mutation_verify_957.sh`.

#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;
use std::process::Command;

fn mlog() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_mlog"))
}

/// The c05 program (the audit 12.11 probe `4_capability/c05`): the
/// program issues its own mandate naming any human it can spell.
const C05_WITHOUT_KEY: &str = r#"pattern N957CliC05(_x: String) -> String {
  // №1108: the dispatch target the registration below names — declared
  // so the check-time guard (ADR-0239) sees a resolvable prompt; the
  // pinned CLI-approve behavior is unchanged.
  return ""
}
pattern T(_t: String) -> String {
  let _m = approval_issue("owner", "carrier:cron_run", 60)
  let job = cron_add("0 0 * * *", "N957CliC05")
  let r = cron_run(job.id)
  return r.status
}
flow Main { input: String = "t" -> T -> output }
"#;

fn run_mlog(args: &[&str], store: &std::path::Path, cwd: &std::path::Path) -> (bool, String) {
    let out = Command::new(mlog())
        .args(args)
        .env("METALOGOS_MANDATE_STORE", store.join("mandates.json"))
        .current_dir(cwd)
        .output()
        .expect("the mlog binary must spawn");
    let text = format!(
        "--- stdout ---\n{}--- stderr ---\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

#[test]
fn n957_cli_approve_is_the_host_ritual_the_program_cannot_perform() {
    let workdir = tempfile::tempdir().expect("tempdir");
    let store = tempfile::tempdir().expect("tempdir");
    let program = workdir.path().join("c05.mlog");
    std::fs::write(&program, C05_WITHOUT_KEY).expect("write the c05 program");

    // 1. WITHOUT the host approval: the carrier refuses BEFORE the
    //    action (the default mode — the program-issued mandate inside
    //    the program does not count).
    let (ok, text) = run_mlog(
        &["run", program.to_str().unwrap()],
        store.path(),
        workdir.path(),
    );
    assert!(
        !ok,
        "the c05 program must refuse in the default mode (№957); output: {text}"
    );
    assert!(
        text.contains("IRREVERSIBLE_NO_GRANT") && text.contains("mlog approve"),
        "the refusal names the frozen class and the HOST remedy: {text}"
    );

    // 2. The host ritual: the verified mandate issued OUTSIDE the
    //    program (the counted class is born outside the program's reach).
    let (ok, text) = run_mlog(
        &[
            "approve",
            "carrier:cron_run",
            "--actor",
            "owner",
            "--ttl",
            "600",
        ],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok,
        "the host CLI issues the verified mandate; output: {text}"
    );
    assert!(
        text.contains("actor_verified=true") && text.contains("store:"),
        "the approval prints the honest record: {text}"
    );

    // 3. The SAME program on a FRESH process now passes — the store
    //    persisted (the restart half of the naryad: the mandate never
    //    lived in the process, so there is nothing to lose).
    let (ok, text) = run_mlog(
        &["run", program.to_str().unwrap()],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok,
        "after the host approval the c05 program passes on a fresh process (the \
         persisted verified store); output: {text}"
    );
    assert!(
        text.contains("queued"),
        "the carrier executed under the verified mandate: {text}"
    );
}

/// ── №1182 (issue #2518, волна W-J, ADR-0249 §2.2–2.3): the REAL
/// binary e2e of the FULL lifecycle — refuse → `mlog approve` → pass →
/// `mlog revoke` → refuse. Every stage runs on a FRESH process (the
/// store is read AT CALL TIME — the №957 §6 п.2 structural property;
/// the withdrawal is a PERSISTED store fact, there is nothing to lose
/// across a restart). The mutation contract: counting a revoked
/// mandate (the gate ignoring the revoked mark) reds
/// `tests/naryad_1182_revoke_verified.rs::
///  n1182_the_revoked_verified_mandate_refuses_inside_its_window` —
/// the mechanical form is the M3/M4 extension of
/// `scripts/mutation_verify_957.sh`.
#[test]
fn n1182_cli_revoke_closes_the_lifecycle_refuse_approve_pass_revoke_refuse() {
    let workdir = tempfile::tempdir().expect("tempdir");
    let store = tempfile::tempdir().expect("tempdir");
    let program = workdir.path().join("lifecycle.mlog");
    std::fs::write(&program, C05_WITHOUT_KEY).expect("write the c05 program");

    // 1. refuse — the carrier without a mandate (the №957 contract).
    let (ok, text) = run_mlog(
        &["run", program.to_str().unwrap()],
        store.path(),
        workdir.path(),
    );
    assert!(
        !ok && text.contains("IRREVERSIBLE_NO_GRANT"),
        "stage 1 (refuse) — the c05 program must refuse: {text}"
    );

    // 2. approve — the host issuance ritual.
    let (ok, text) = run_mlog(
        &[
            "approve",
            "carrier:cron_run",
            "--actor",
            "owner",
            "--ttl",
            "600",
        ],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok && text.contains("actor_verified=true"),
        "stage 2 (approve) — the host ritual issues the verified mandate: {text}"
    );

    // 3. pass — the carrier runs under the verified mandate.
    let (ok, text) = run_mlog(
        &["run", program.to_str().unwrap()],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok && text.contains("queued"),
        "stage 3 (pass) — the carrier runs under the live mandate: {text}"
    );

    // 4. revoke — the host withdrawal ritual (№1182).
    let (ok, text) = run_mlog(
        &["revoke", "carrier:cron_run"],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok && text.contains("revoked: target='carrier:cron_run'") && text.contains("store:"),
        "stage 4 (revoke) — the ritual marks the verified class: {text}"
    );

    // 5. refuse — the SAME program on a FRESH process refuses again:
    //    the revoked row is the persisted store fact (permanence — the
    //    gate refuses at call time through the existing verify()
    //    branch), and the remedy carries BOTH lifecycle commands.
    let (ok, text) = run_mlog(
        &["run", program.to_str().unwrap()],
        store.path(),
        workdir.path(),
    );
    assert!(
        !ok && text.contains("IRREVERSIBLE_NO_GRANT"),
        "stage 5 (refuse) — the revoked mandate must close the carrier on a \
         fresh process (permanence, ADR-0249 §2.3): {text}"
    );
    assert!(
        text.contains("mlog approve") && text.contains("mlog revoke"),
        "stage 5 — the refusal carries the remedy PAIR (the spec v0.2 form): {text}"
    );

    // 6. the idempotent repeat — the quiet ok (exit 0, no error), the
    //    ADR-0249 §2.3 contract on the REAL binary.
    let (ok, text) = run_mlog(
        &["revoke", "carrier:cron_run"],
        store.path(),
        workdir.path(),
    );
    assert!(
        ok && text.contains("revoked (idempotent)") && text.contains("already_revoked=1"),
        "stage 6 (idempotent) — the repeat revoke is the quiet ok: {text}"
    );

    // 7. the unknown target — the loud refusal (exit 1), never a
    //    silent pass (ADR-0249 §2.3).
    let (ok, text) = run_mlog(
        &["revoke", "carrier:never_heard_of"],
        store.path(),
        workdir.path(),
    );
    assert!(
        !ok && text.contains("nothing to revoke"),
        "stage 7 (unknown) — the ritual refuses the unknown target loudly: {text}"
    );
}
