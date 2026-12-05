// ── Naryad №1051 (АУД-3, gh#2192 — the external audit F-3, 04.12): the
// runtime destructive-SQL gate on the bare db_execute path. BOTH backends
// route through db_ops::db_execute (VM passes itself as DbAccess, the TW
// wraps TwDbAccess) — one gate, two executors.
//
// The static lane refuses DROP/DELETE/TRUNCATE/ALTER literals with
// [IRREVERSIBLE_NO_GRANT] (№325/№397), but the audit probe showed the
// RUNTIME executing it verbatim with the static gate off
// (`METALOGOS_STATIC_LABEL_GATE_OFF=1 mlog run`: «Connected» + `sent`,
// DROP executed, rc=0). This file pins the runtime twin: the SAME scanner
// the granted path meters with (grants::extract_destructive_ops) refuses
// the bare path fail-closed — [IRREVERSIBLE_NO_GRANT_RUNTIME]; the legal
// destructive route is db_execute_with_grant (№390, ADR-0155).
//
// MUTATION CONTRACT: remove the extract_destructive_ops gate from
// db_ops::db_execute and probe-a/probe-b go green-to-red (the DROP
// executes verbatim).
//
// Static-class compatibility: the bare destructive literal keeps its
// COMPILE-TIME [IRREVERSIBLE_NO_GRANT] (№325/№390/№391/№544 — check-time
// pins, untouched); the runtime refusal names that class as its deny
// reason, so grep-level tooling keeps matching.

use std::path::Path;

/// Execute via the tree-walking interpreter DIRECTLY (bypassing the
/// run_program wrapper's static gate) so the refusal the test observes is
/// the RUNTIME grant line.
fn run_tw(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(declarations)
}

/// Execute via bytecode VM.
fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The audit configuration: the test-only flag silences the static lane.
fn seed_static_off() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
}

// ── probe A (the audit F-3 shape): DROP TABLE on the bare path ─────────
const PROBE_A: &str = r#"
db { url: "sqlite::memory:" }
pattern Probe(_t: String) -> String {
  let _ = db_execute("DROP TABLE IF EXISTS probe_t")
  return "dropped"
}
flow Main { input: String = "t" -> Probe -> output }
"#;

#[test]
fn probe_a_bare_drop_refuses_on_both_backends() {
    seed_static_off();
    let tw_err = run_tw(PROBE_A).expect_err("TW/probe-a: the audit F-3 leak executed — DROP ran");
    assert!(
        tw_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
        "TW/probe-a: expected the runtime destructive-SQL refusal, got: {}",
        tw_err
    );
    let vm_err = run_vm(PROBE_A).expect_err("VM/probe-a: the audit F-3 leak executed — DROP ran");
    assert!(
        vm_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
        "VM/probe-a: expected the runtime destructive-SQL refusal, got: {}",
        vm_err
    );
}

// ── probe B: the dynamic-concat shape — the scanner sees the FINAL
// string at runtime, so the static-only gap (SQL_DYNAMIC owns it at
// check) is closed at runtime too.
const PROBE_B_DYNAMIC: &str = r#"
db { url: "sqlite::memory:" }
pattern Dyn(_t: String) -> String {
  let t = "DROP" + " TABLE t9"
  let _ = db_execute(t)
  return "done"
}
flow Main { input: String = "t" -> Dyn -> output }
"#;

#[test]
fn probe_b_dynamic_destructive_refuses_on_both_backends() {
    seed_static_off();
    let tw_err = run_tw(PROBE_B_DYNAMIC)
        .expect_err("TW/probe-b: the dynamic DROP executed at runtime");
    assert!(
        tw_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
        "TW/probe-b: got: {}",
        tw_err
    );
    let vm_err = run_vm(PROBE_B_DYNAMIC)
        .expect_err("VM/probe-b: the dynamic DROP executed at runtime");
    assert!(
        vm_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
        "VM/probe-b: got: {}",
        vm_err
    );
}

// ── control: the parameterized INSERT (the p30 golden shape) — ordinary
// CRUD must not degrade.
const CONTROL_INSERT: &str = r#"
db { url: "sqlite::memory:" }
pattern Seed(_t: String) -> String {
  db_execute("CREATE TABLE IF NOT EXISTS p30 (id INTEGER PRIMARY KEY, name TEXT)")
  let n = db_execute("INSERT INTO p30 (name) VALUES ('alice')")
  return "ok:" + n
}
flow Main { input: String = "t" -> Seed -> output }
"#;

#[test]
fn control_insert_passes_on_both_backends() {
    let tw = run_tw(CONTROL_INSERT)
        .expect("TW/control: ordinary CRUD must not refuse")
        .expect("TW/control: output");
    assert_eq!(tw.trim(), "ok:1", "TW/control: got: {}", tw);
    let vm = run_vm(CONTROL_INSERT)
        .expect("VM/control: ordinary CRUD must not refuse")
        .expect("VM/control: output");
    assert_eq!(vm.trim(), "ok:1", "VM/control: got: {}", vm);
}

// ── control: the LEGAL destructive route (db_execute_with_grant, №390) —
// untouched on both backends.
const GRANT_ROUTE: &str = r#"
db { url: "sqlite::memory:" }
pattern GrantRoute(_t: String) -> String {
  db_execute("CREATE TABLE IF NOT EXISTS t9 (id INTEGER PRIMARY KEY)")
  db_execute("INSERT INTO t9 (id) VALUES (1)")
  let g = grant_issue("db:delete:t9", 3600, "n", 2)
  let n1 = db_execute_with_grant(g, "DELETE FROM t9")
  return "ok:" + n1
}
flow Main { input: String = "t" -> GrantRoute -> output }
"#;

#[test]
fn grant_route_deletes_still_work_on_both_backends() {
    seed_static_off();
    let tw = run_tw(GRANT_ROUTE)
        .expect("TW/grant-route: the №390 route must stay open")
        .expect("TW/grant-route: output");
    assert_eq!(tw.trim(), "ok:1", "TW/grant-route: got: {}", tw);
    let vm = run_vm(GRANT_ROUTE)
        .expect("VM/grant-route: the №390 route must stay open")
        .expect("VM/grant-route: output");
    assert_eq!(vm.trim(), "ok:1", "VM/grant-route: got: {}", vm);
}
