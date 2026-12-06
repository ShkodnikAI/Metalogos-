// ── Naryad №1056 (red-team, issue #2204): the POSITION-UNIFORM CONTENT
// gate. The pattern lane fired; the p17–p26 probes ran DDL from a
// top-level entity initializer and a flow's source expression with a
// CLEAN CHECK — the check layer was the blind spot (the runtime gates
// refused, but the check is the PR's merge currency, so a clean check
// on destructive SQL is a check-layer lie). The scan now walks the
// top-level declarations with the SAME vocabulary (the SSOT const the
// pattern lanes share) and the SAME refusal class. The honest forms
// (SELECT, the ADR-0194 CRUD mutations) stay green at every position.

/// A top-level entity initializer carrying the call (the p17/p18/p24–p26 shape).
fn entity_probe(call: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}

entity a: String = {}

flow Main {{
  input: String = "x" -> output
}}
"#,
        call
    )
}

/// A flow source expression carrying the call (the p19/p20 shape).
fn flow_probe(call: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}

flow Main {{
  input: String = {} -> output
}}
"#,
        call
    )
}

fn check_errors(src: &str) -> Vec<String> {
    let result = metalogos::check_program(src).expect("check_program runs");
    result
        .errors
        .iter()
        .map(|e| e.message.clone())
        .collect::<Vec<_>>()
}

fn assert_refuses(src: &str, what: &str) {
    let errors = check_errors(src);
    assert!(
        errors.iter().any(|e| e.contains("IRREVERSIBLE_NO_GRANT")),
        "{}: expected the check-layer CONTENT refusal, got a clean check: {:?}",
        what,
        errors
    );
}

// ── p17/p18: the top-level entity initializer ─────────────────────────
#[test]
fn n1056_entity_dbexec_drop_refuses() {
    assert_refuses(&entity_probe("db_execute(\"DROP TABLE users\")"), "p17");
}

#[test]
fn n1056_entity_query_drop_index_refuses() {
    assert_refuses(&entity_probe("query(\"DROP INDEX ix_users\")"), "p18");
}

// ── p24–p26: the rest of the dictionary at the entity position ────────
#[test]
fn n1056_entity_truncate_refuses() {
    assert_refuses(&entity_probe("db_execute(\"TRUNCATE sessions\")"), "p24");
}

#[test]
fn n1056_entity_alter_table_refuses() {
    assert_refuses(
        &entity_probe("db_execute(\"ALTER TABLE users DROP COLUMN email\")"),
        "p25",
    );
}

#[test]
fn n1056_entity_drop_database_refuses() {
    assert_refuses(&entity_probe("db_execute(\"DROP DATABASE prod\")"), "p26");
}

// ── p19/p20: the flow source expression ───────────────────────────────
#[test]
fn n1056_flow_source_dbexec_drop_refuses() {
    assert_refuses(&flow_probe("db_execute(\"DROP TABLE users\")"), "p19");
}

#[test]
fn n1056_flow_source_query_drop_refuses() {
    assert_refuses(&flow_probe("query(\"DROP TABLE users\")"), "p20");
}

// ── №1057: the obfuscation does not save the top-level position ───────
#[test]
fn n1056_entity_whitespace_obfuscated_drop_refuses() {
    assert_refuses(
        &entity_probe("db_execute(\"DROP\\n   TABLE users\")"),
        "p17+1057",
    );
}

#[test]
fn n1056_entity_comment_obfuscated_drop_refuses() {
    assert_refuses(
        &entity_probe("db_execute(\"DROP -- note\nTABLE users\")"),
        "p17+1057",
    );
}

// ── the honest forms stay green at the top level ──────────────────────
#[test]
fn n1056_entity_honest_reads_and_crud_stay_clean() {
    let src = r#"
db { url: "sqlite::memory:" }

entity sel: String = query("SELECT name FROM users")
entity ins: String = db_execute("INSERT INTO users(name) VALUES('a')")
entity upd: String = db_execute("UPDATE users SET name = 'b' WHERE id = 1")

flow Main {
  input: String = query("SELECT 1") -> output
}
"#;
    let errors = check_errors(src);
    assert!(
        errors.is_empty(),
        "honest reads/CRUD at the top level must stay clean: {:?}",
        errors
    );
}
