// ── Naryad №1055 (red-team, issue #2203): the query() read lane joins
// the №1051 destructive-SQL discipline. The p25 leak: `query("DROP TABLE
// users")` passed `mlog check` clean AND executed at runtime (the p27
// confirmation: a control SELECT after it saw the table destroyed). The
// read lane is the same class, not an exception from «the destructive
// SQL refuses loudly in ANY unclosed form».
//
// Both query lanes route through the SAME scanner the granted path
// meters with (grants::extract_destructive_ops): the TW gate sits after
// the connection resolution (db_ops.rs query_tw), the VM gate is its
// byte-for-byte twin (query_vm — the №474 ONE contract, identical error
// text so grep-level tooling matches both). The static twin is the
// semantic.rs irreversible-content arm — query joined the
// db_execute/pg_exec/pg_exec_with_grant list, the refusal names the
// builtin (the same SinkViolation shape, the same class).
//
// The MUTATION CONTRACT is preserved: the honest CRUD mutations
// (INSERT/UPDATE — the ADR-0194 affected-count contract, №474) are NOT
// in the destructive dictionary and stay legal on the read lane; only
// DROP/DELETE/TRUNCATE/ALTER (and the schema-destroying DROP-superset)
// refuse.
//
// MUTATION CONTRACT: remove the extract_destructive_ops gate from
// db_ops::query_tw/query_vm and the probes go green-to-red (the DDL
// executes verbatim); remove "query" from the semantic.rs match and the
// compile-time pin goes red.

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

fn query_probe(sql: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}
pattern Probe(_t: String) -> String {{
  let _ = query("{}")
  return "ran"
}}
flow Main {{ input: String = "t" -> Probe -> output }}
"#,
        sql
    )
}

// ── probe A (the p25 shape): DROP TABLE through query() ────────────────
#[test]
fn n1055_probe_a_query_drop_refuses_on_both_backends() {
    seed_static_off();
    let src = query_probe("DROP TABLE IF EXISTS probe_t");
    let tw_err = run_tw(&src).expect_err("TW/p25: the leak executed — DROP ran through query");
    assert!(
        tw_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]") && tw_err.contains("query:"),
        "TW: expected the query-lane runtime refusal, got: {}",
        tw_err
    );
    let vm_err = run_vm(&src).expect_err("VM/p25: the leak executed — DROP ran through query");
    assert!(
        vm_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]") && vm_err.contains("query:"),
        "VM: expected the query-lane runtime refusal, got: {}",
        vm_err
    );
}

// ── probe B: the whole №1051 dictionary refuses on the read lane ──────
#[test]
fn n1055_probe_b_dictionary_refuses() {
    seed_static_off();
    // The RUNTIME scanner vocabulary (grants::extract_destructive_ops):
    // DROP TABLE / DELETE FROM / TRUNCATE / ALTER TABLE. The static
    // DROP-superset (DROP DATABASE/DROP INDEX) is pinned in the static
    // file (naryad_1055_query_static.rs — separate process, the env
    // lane isolation).
    for sql in [
        "DROP TABLE probe_t",
        "DELETE FROM probe_t",
        "TRUNCATE probe_t",
        "ALTER TABLE probe_t RENAME TO probe_t2",
    ] {
        let src = query_probe(sql);
        let err = run_tw(&src).expect_err(&format!(
            "TW: the dictionary form executed verbatim: {}",
            sql
        ));
        assert!(
            err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
            "TW: expected the refusal for {}, got: {}",
            sql,
            err
        );
        let err = run_vm(&src).expect_err(&format!(
            "VM: the dictionary form executed verbatim: {}",
            sql
        ));
        assert!(
            err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
            "VM: expected the refusal for {}, got: {}",
            sql,
            err
        );
    }
}

// ── probe C: the honest CRUD mutation STAYS LEGAL (ADR-0194) ──────────
#[test]
fn n1055_probe_c_crud_mutation_still_legal() {
    seed_static_off();
    let src = r#"
db { url: "sqlite::memory:" }
pattern Probe(_t: String) -> String {
  let _ = query("CREATE TABLE t1042 (id INTEGER)")
  let n = query("INSERT INTO t1042 (id) VALUES (7)")
  let rows = query("SELECT id FROM t1042")
  return rows
}
flow Main { input: String = "t" -> Probe -> output }
"#;
    // CREATE TABLE is the schema-CREATE — not in the destructive
    // dictionary (the dictionary destroys existing state; CREATE makes
    // it). INSERT is the honest mutation. SELECT reads. All three run.
    let tw = run_tw(src).expect("TW: the CRUD lane must stay legal");
    assert!(tw.is_some(), "TW: the SELECT returned rows");
    let vm = run_vm(src).expect("VM: the CRUD lane must stay legal");
    assert!(vm.is_some(), "VM: the SELECT returned rows");
}
