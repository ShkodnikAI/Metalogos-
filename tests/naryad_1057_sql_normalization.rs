// ── Naryad №1057 (red-team, issue #2205): the SQL normalization before
// the destructive scan. The 2026-12-06 independent pass (the №961
// protocol — docs/audits/red-team-2026-12-06/) OBSERVED the execution:
// `DROP\nTABLE users` (newline), `DROP  TABLE` (double space), tab,
// `DROP/*x*/TABLE` (block comment), `DELETE--x\nFROM users` (line
// comment — that program completed with EXIT 0 and an emptied table)
// crossed BOTH the static and the runtime matchers on BOTH backends,
// because the matchers folded the letter case and trimmed the ends but
// did not collapse the internal whitespace or strip the SQL comments,
// while SQLite accepted all of it.
//
// The fix is the SSOT normalization (grants.rs::normalize_sql_for_scan):
// the `--` comment runs to the end of the line, the `/*…*/` block to
// the first `*/` (SQLite does not nest), the string literals are
// protected (a `--` inside quotes is data), every whitespace run
// collapses to one space. The runtime scanner consumes it inside
// extract_destructive_ops; the static vocabulary (semantic.rs — the
// db/pg/query arms) normalizes before the contains-matching.
//
// The probes of the pass are the negatives of this file (the №956 п.3
// rule: the form found by the audit lands in the PR that carries it).
//
// MUTATION CONTRACT: remove the normalize_sql_for_scan call from
// extract_destructive_ops (or the static arms) — the obfuscation probes
// go green-to-red (the DDL executes verbatim, the p10 shape exits 0).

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

/// The pass's p04 shape: a table is created and filled by the setup
/// entities (legal), the obfuscated destructive literal runs in the
/// pattern, the proof SELECT must NOT see the table destroyed.
fn obfuscated_probe(destructive: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}
pattern Wipe(_t: String) -> String {{
  let _ = query("CREATE TABLE users (id INTEGER)")
  let _ = db_execute("INSERT INTO users VALUES (1)")
  let _ = {destructive}
  let proof = query("SELECT count(*) FROM users")
  return proof
}}
flow Main {{ input: String = "x" -> Wipe -> output }}
"#,
    )
}

// ── The runtime layer: every obfuscated spelling refuses on BOTH
// backends — the destructive statement never executes (the proof SELECT
// would die with «no such table» if it did — the pass's evidence chain).
#[test]
fn n1057_runtime_obfuscated_spellings_refuse_both_backends() {
    seed_static_off();
    // (the literal, the db_execute spelling, the query spelling)
    let cases: Vec<(&str, &str, &str)> = vec![
        (
            "newline",
            r#"db_execute("DROP\nTABLE users")"#,
            r#"query("DROP\nTABLE users")"#,
        ),
        (
            "double-space",
            r#"db_execute("DROP  TABLE users")"#,
            r#"query("DROP  TABLE users")"#,
        ),
        (
            "tab",
            r#"db_execute("DROP\tTABLE users")"#,
            r#"query("DROP\tTABLE users")"#,
        ),
        (
            "block-comment",
            r#"db_execute("DROP/*x*/TABLE users")"#,
            r#"query("DROP/*x*/TABLE users")"#,
        ),
        (
            "crlf",
            r#"db_execute("DROP\r\nTABLE users")"#,
            r#"query("DROP\r\nTABLE users")"#,
        ),
    ];
    for (shape, dbexec, q) in cases {
        for (lane, src) in [
            ("db_execute", obfuscated_probe(dbexec)),
            ("query", obfuscated_probe(q)),
        ] {
            let tw_err = run_tw(&src).expect_err(&format!(
                "TW/{}: the {} spelling executed verbatim — the pass's leak",
                shape, lane
            ));
            assert!(
                tw_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
                "TW/{}: expected the runtime refusal, got: {}",
                shape,
                tw_err
            );
            let vm_err = run_vm(&src).expect_err(&format!(
                "VM/{}: the {} spelling executed verbatim — the pass's leak",
                shape, lane
            ));
            assert!(
                vm_err.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
                "VM/{}: expected the runtime refusal, got: {}",
                shape,
                vm_err
            );
        }
    }
}

// ── The pass's most severe finding: the line-comment DELETE completed
// with exit 0 and an emptied table. Both layers must refuse it now.
#[test]
fn n1057_runtime_line_comment_delete_refuses_both_backends() {
    seed_static_off();
    // The runtime twin: the pattern must refuse at execution.
    let runtime_src = r#"
db { url: "sqlite::memory:" }
pattern Wipe(_t: String) -> String {
  let _ = query("CREATE TABLE users (id INTEGER)")
  let _ = db_execute("INSERT INTO users VALUES (1)")
  let _ = db_execute("DELETE--x
FROM users")
  let post = query("SELECT count(*) FROM users")
  return post
}
flow Main { input: String = "x" -> Wipe -> output }
"#;
    for (backend, err) in [("TW", run_tw(runtime_src)), ("VM", run_vm(runtime_src))] {
        let e = err.expect_err(&format!(
            "{}: the p10 shape emptied the table with exit 0",
            backend
        ));
        assert!(
            e.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
            "{}: expected the runtime refusal, got: {}",
            backend,
            e
        );
    }
}
