// ── Naryad №1055 (red-team, issue #2203): the STATIC twin of the
// query() destructive-SQL gate. Separate process from the runtime file
// (naryad_1055_query_gate.rs runs with METALOGOS_STATIC_LABEL_GATE_OFF=1
// — the env is per-process, so the static pins live here).
//
// The static vocabulary is the №1034 superset (drop table/drop database/
// drop index/truncate/delete from/alter table — the semantic.rs
// irreversible-content arm); `query` joined the db_execute/pg list, the
// refusal names the builtin and the class. The honest forms (SELECT,
// the ADR-0194 CRUD mutations) stay green — the CONTENT gate does not
// touch them.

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

fn check_errors(src: &str) -> Vec<String> {
    let result = metalogos::check_program(src).expect("check_program runs");
    result
        .errors
        .iter()
        .map(|e| e.message.clone())
        .collect::<Vec<_>>()
}

#[test]
fn n1055_static_drop_table_refuses_naming_query() {
    let errors = check_errors(&query_probe("DROP TABLE users"));
    assert!(
        errors.iter().any(|e| e.contains("IRREVERSIBLE_NO_GRANT")),
        "static: the p25 shape must refuse at check time (it compiled clean before №1055), got: {:?}",
        errors
    );
    assert!(
        errors.iter().any(|e| e.contains("query")),
        "static: the refusal names the builtin, got: {:?}",
        errors
    );
}

#[test]
fn n1055_static_dictionary_refuses() {
    // The full static vocabulary: every destructive form refuses at
    // check time through query, exactly as through db_execute.
    for sql in [
        "DROP TABLE probe_t",
        "DROP DATABASE probe_db",
        "DROP INDEX probe_idx",
        "DELETE FROM probe_t",
        "TRUNCATE probe_t",
        "ALTER TABLE probe_t RENAME TO probe_t2",
    ] {
        let errors = check_errors(&query_probe(sql));
        assert!(
            errors.iter().any(|e| e.contains("IRREVERSIBLE_NO_GRANT")),
            "static: expected the class for {}, got: {:?}",
            sql,
            errors
        );
    }
}

#[test]
fn n1055_static_honest_forms_stay_green() {
    // The read form and the honest CRUD mutation compile clean.
    for sql in [
        "SELECT * FROM users",
        "INSERT INTO t (id) VALUES (7)",
        "PRAGMA table_info(t)",
    ] {
        let errors = check_errors(&query_probe(sql));
        assert!(
            !errors.iter().any(|e| e.contains("IRREVERSIBLE_NO_GRANT")),
            "static: the honest form {} must stay legal (ADR-0194), got: {:?}",
            sql,
            errors
        );
    }
}

#[test]
fn n1055_grant_route_delete_stays_legal() {
    // The legal destructive route — the one the compat fixture moved to
    // (examples/compat/p6_full_app.mlog, the delete-user demo): a live
    // grant meters the DELETE through db_execute_with_grant; the read
    // lane keeps CREATE (not destructive) and stays out of DELETE.
    let src = r#"
db { url: "sqlite::memory:" }
pattern Probe(_t: String) -> String {
  let _ = query("CREATE TABLE users (id TEXT)")
  let g = grant_issue("db:delete:users", 60, "n", 1)
  let _ = db_execute_with_grant(g, "DELETE FROM users WHERE id = $1", ["u1"])
  return "deleted"
}
flow Main { input: String = "t" -> Probe -> output }
"#;
    let errors = check_errors(src);
    assert!(
        !errors.iter().any(|e| e.contains("IRREVERSIBLE_NO_GRANT")),
        "the grant route must stay legal, got: {:?}",
        errors
    );
}
