#![allow(clippy::disallowed_methods)]

// ── Naryad №1182 (issue #2518, волна W-J, P1, [core]): the pins of ─────
// the HOST revocation ritual — `mlog revoke` / `mandate_revoke_verified`
// (ADR-0249 §2.2–2.3, the spec typed-approval.md v0.2 §The revocation
// ritual). The №957 pin form (tests/naryad_957_verified_mandate.rs):
// the contract is pinned HERE, not in prose, and the mutation target is
// named — the revoked-counting mutation (M3 of
// scripts/mutation_verify_957.sh) edits the verified-store gate line so
// a revoked mandate verifies again; THIS file must go red under it
// (`n1182_the_revoked_verified_mandate_refuses_inside_its_window`).
//
// The contract pinned:
// - the revoked verified mandate refuses INSIDE its original window
//   (permanence — the existing verify() branch, the gate semantics
//   unchanged) on BOTH lanes;
// - the ritual is IDEMPOTENT — the repeat revoke is the quiet ok, no
//   second write (the store bytes stay untouched);
// - the revocation PERSISTS — the store row carries revoked=true after
//   the ritual (the gate reads the store AT CALL TIME — every later
//   call refuses);
// - the ritual is LOUD on the unknown target and on a corrupt store —
//   never a silent pass;
// - NO builtin reaches the revoke path (program-reachable surface = 0 —
//   the structural probe over the registry and the builtin module);
// - the remedy text carries BOTH lifecycle commands (the remedy pair,
//   the spec v0.2 form — ADR-0249 §2.4).
//
// The env-var discipline: the store tests set `METALOGOS_MANDATE_STORE`
// to a tempdir and RESTORE the caller's value — serialized (the env is
// process-global, the №957 serial harness form).

use std::path::Path;

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

fn run_tw(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source.trim(), Path::new(MANIFEST).to_path_buf())
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source.trim()).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(Path::new(MANIFEST).to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

type LaneRunner = fn(&str) -> Result<Option<String>, String>;

fn runners() -> [(&'static str, LaneRunner); 2] {
    [("tw", run_tw), ("vm", run_vm)]
}

/// The store isolation helper (the №957 form): point the verified store
/// at a FILE inside a held tempdir and restore the caller's env value.
struct StoreEnv {
    _dir: tempfile::TempDir,
    saved: Option<String>,
}

impl StoreEnv {
    fn fresh() -> Self {
        let saved = std::env::var("METALOGOS_MANDATE_STORE").ok();
        let dir = tempfile::tempdir().expect("tempdir");
        let store = dir.path().join("mandates.json");
        std::env::set_var("METALOGOS_MANDATE_STORE", &store);
        Self { _dir: dir, saved }
    }

    fn store_path(&self) -> std::path::PathBuf {
        self._dir.path().join("mandates.json")
    }
}

impl Drop for StoreEnv {
    fn drop(&mut self) {
        match self.saved.take() {
            Some(v) => std::env::set_var("METALOGOS_MANDATE_STORE", v),
            None => std::env::remove_var("METALOGOS_MANDATE_STORE"),
        }
    }
}

fn cron_program(name: &str) -> String {
    format!(
        r#"
pattern {n}(_x: String) -> String {{
  return ""
}}

pattern T(_t: String) -> String {{
  let job = cron_add("0 0 * * *", "{n}")
  let r = cron_run(job.id)
  return r.status
}}
flow Main {{ input: String = "t" -> T -> output<public, untrusted> }}
"#,
        n = name
    )
}

/// THE MUTATION TARGET (M3, the revoked-counting form): a REVOKED
/// verified mandate refuses INSIDE its original window on BOTH lanes —
/// the permanence half of ADR-0249 §2.3 (the gate semantics do not
/// change: the existing `verify()` branch refuses the revoked row). The
/// remedy names BOTH lifecycle commands (the remedy pair).
#[test]
#[serial_test::serial]
fn n1182_the_revoked_verified_mandate_refuses_inside_its_window() {
    let _store = StoreEnv::fresh();
    metalogos::approval::mandate_issue_verified("owner", "carrier:cron_run", 600)
        .expect("the host seam issues the verified mandate");
    // the live mandate opens the carrier (the verified path — the №957
    // contract re-checked so the refusal below is attributable to the
    // revocation, not to a missing mandate)
    let out = run_tw(&cron_program("N1182Revoke"))
        .expect("the live verified mandate opens the carrier")
        .expect("the program runs");
    assert!(out.contains("queued"), "the carrier ran live: {out}");
    // the ritual: the host withdraws the verified class
    let report = metalogos::approval::mandate_revoke_verified("carrier:cron_run")
        .expect("the revoke ritual succeeds on a live target");
    assert_eq!(
        (report.revoked_now, report.already_revoked),
        (1, 0),
        "the ritual marks exactly the one live mandate: {report:?}"
    );
    // the SAME program inside the ORIGINAL window (ttl 600s) now
    // refuses — permanence, not expiry
    for (name, runner) in runners() {
        let err = runner(&cron_program("N1182Revoke")).unwrap_err();
        assert!(
            err.starts_with("IRREVERSIBLE_NO_GRANT"),
            "{name}: the revoked mandate must refuse through the frozen class, got: {err}"
        );
        assert!(
            err.contains("mlog approve") && err.contains("mlog revoke"),
            "{name}: the refusal carries the remedy PAIR (approve + revoke — the \
             spec v0.2 form, ADR-0249 §2.4), got: {err}"
        );
    }
}

/// The idempotence half (ADR-0249 §2.3): a repeated revoke over an
/// already-revoked target is the QUIET OK — no error, NO second write
/// (the store bytes stay untouched between the two calls).
#[test]
#[serial_test::serial]
fn n1182_the_revoke_ritual_is_idempotent_and_writes_nothing_twice() {
    let store = StoreEnv::fresh();
    metalogos::approval::mandate_issue_verified("owner", "carrier:cron_run", 600)
        .expect("the host seam issues the verified mandate");
    let first = metalogos::approval::mandate_revoke_verified("carrier:cron_run")
        .expect("the first revoke marks the live mandate");
    assert_eq!(first.revoked_now, 1, "the first call marks: {first:?}");
    let before = std::fs::read(store.store_path()).expect("the store is readable");
    let second = metalogos::approval::mandate_revoke_verified("carrier:cron_run")
        .expect("the repeat revoke is the quiet ok — never an error");
    assert_eq!(
        (second.revoked_now, second.already_revoked),
        (0, 1),
        "the repeat call marks nothing and counts the revoked row: {second:?}"
    );
    let after = std::fs::read(store.store_path()).expect("the store is readable");
    assert_eq!(
        before, after,
        "the idempotent repeat must NOT write the store (no second write — \
         ADR-0249 §2.3)"
    );
}

/// The persistence half (№957 §6 п.2 carried into the revocation): the
/// revoked row is a PERSISTED store fact — the file carries
/// `revoked: true` after the ritual, and every later gate call refuses
/// (the store is read AT CALL TIME — there is nothing to lose across a
/// restart, because the mandate never lived in the process).
#[test]
#[serial_test::serial]
fn n1182_the_revocation_persists_in_the_store_row() {
    let store = StoreEnv::fresh();
    metalogos::approval::mandate_issue_verified("owner", "carrier:cron_run", 600)
        .expect("the host seam issues the verified mandate");
    metalogos::approval::mandate_revoke_verified("carrier:cron_run")
        .expect("the ritual marks the live mandate");
    let bytes = std::fs::read_to_string(store.store_path()).expect("the store is readable");
    assert!(
        bytes.contains("\"revoked\": true"),
        "the persisted row carries the revoked mark (the append-only store — a \
         revocation marks, never deletes): {bytes}"
    );
    // the gate reads the store AT CALL TIME — a fresh call refuses with
    // no in-process state to reset
    let err = run_tw(&cron_program("N1182Persist")).unwrap_err();
    assert!(
        err.starts_with("IRREVERSIBLE_NO_GRANT"),
        "the gate refuses the persisted revoked row at call time: {err}"
    );
}

/// The loud refusals (ADR-0249 §2.3): an UNKNOWN target and a CORRUPT
/// store refuse — never a silent pass. The unknown-target refusal names
/// the target and the nothing-to-revoke fact; the corrupt-store refusal
/// is the store-unavailable error of the same fail-closed posture the
/// gate speaks.
#[test]
#[serial_test::serial]
fn n1182_the_revoke_ritual_is_loud_on_the_unknown_target_and_the_corrupt_store() {
    // (1) the unknown target: the store exists, the digest is foreign
    let _store = StoreEnv::fresh();
    metalogos::approval::mandate_issue_verified("owner", "carrier:cron_run", 600)
        .expect("the host seam issues the verified mandate");
    let err = metalogos::approval::mandate_revoke_verified("carrier:never_heard_of")
        .expect_err("an unknown target must refuse loudly");
    assert!(
        err.contains("nothing to revoke") && err.contains("carrier:never_heard_of"),
        "the unknown-target refusal names the target and the fact: {err}"
    );
    // the live mandate over cron_run is UNTOUCHED by the failed ritual
    let out = run_tw(&cron_program("N1182Unknown"))
        .expect("the failed ritual must not touch the live mandate")
        .expect("the program runs");
    assert!(
        out.contains("queued"),
        "the live mandate still opens: {out}"
    );
    // (2) the corrupt store: the ritual refuses — never a silent pass
    let corrupt = StoreEnv::fresh();
    std::fs::write(corrupt.store_path(), b"this is not a mandate store")
        .expect("write the corrupt store");
    let err = metalogos::approval::mandate_revoke_verified("carrier:cron_run")
        .expect_err("a corrupt store must refuse loudly");
    assert!(
        err.contains("corrupt"),
        "the corrupt-store refusal is the loud store error: {err}"
    );
}

/// The program-reachable surface of the revoke path is ZERO (ADR-0249
/// §2.2, the №455 structural posture): no builtin reaches
/// `mandate_revoke_verified` — the structural probe over the registry
/// SSOT and the builtin modules (a name here would be a program-
/// reachable revocation — the hole ADR-0211 closed for the issuance).
#[test]
fn n1182_no_builtin_reaches_the_revoke_path() {
    let registry = std::fs::read_to_string(
        Path::new(MANIFEST)
            .join("src")
            .join("builtins")
            .join("registry.rs"),
    )
    .expect("the registry SSOT is readable");
    assert!(
        !registry.contains("mandate_revoke"),
        "the registry SSOT must not name a mandate-revoke builtin — the revoke \
         path is HOST-only (ADR-0249 §2.2, program-reachable surface = 0)"
    );
    let builtin = std::fs::read_to_string(
        Path::new(MANIFEST)
            .join("src")
            .join("builtins")
            .join("approval.rs"),
    )
    .expect("the approval builtin module is readable");
    assert!(
        !builtin.contains("mandate_revoke_verified") && !builtin.contains("verified_store_write"),
        "the in-language approval builtins must not reach the verified store — \
         the classes do not cross (ADR-0249 §2.4)"
    );
}
