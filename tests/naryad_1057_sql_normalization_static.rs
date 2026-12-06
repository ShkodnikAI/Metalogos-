// ── Naryad №1057 (red-team, issue #2205): the STATIC twin of the SQL
// normalization. Separate process from the runtime file
// (naryad_1057_sql_normalization.rs runs with METALOGOS_STATIC_LABEL_GATE_OFF=1
// — the env is per-process, so the static pins live here). The
// normalization (grants.rs::normalize_sql_for_scan — the SSOT) feeds the
// static vocabulary (semantic.rs, three arms: db/pg/pg_txn + query) and
// the runtime scanner (extract_destructive_ops).

fn sql_call_probe(lane: &str, sql: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}
pattern W(_t: String) -> String {{
  let _ = {}("{}")
  return "x"
}}
flow Main {{ input: String = "t" -> W -> output }}
"#,
        lane,
        sql.replace('"', "\"")
    )
}

// ── The pass's most severe finding: the line-comment DELETE completed
// with exit 0 and an emptied table — the static layer must refuse it.
#[test]
fn n1057_static_line_comment_delete_refuses() {
    let result = metalogos::check_program(&sql_call_probe("db_execute", "DELETE--x\nFROM users"))
        .expect("check_program runs");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("IRREVERSIBLE_NO_GRANT")),
        "static: the comment-obfuscated DELETE must refuse at check time, got: {:?}",
        result.errors.iter().map(|e| &e.message).collect::<Vec<_>>()
    );
}

// ── The static layer: the obfuscated spellings refuse at check time
// through BOTH lanes (db_execute and query).
#[test]
fn n1057_static_obfuscated_spellings_refuse() {
    for (shape, sql) in [
        ("newline", "DROP\nTABLE users"),
        ("double-space", "DROP  TABLE users"),
        ("block-comment", "DROP/*x*/TABLE users"),
        ("line-comment", "DELETE--x\nFROM users"),
        ("crlf", "DROP\r\nTABLE users"),
        ("tab", "DROP\tTABLE users"),
    ] {
        for lane in ["db_execute", "query"] {
            let src = sql_call_probe(lane, sql);
            let result = metalogos::check_program(&src).expect("check_program runs");
            assert!(
                result
                    .errors
                    .iter()
                    .any(|e| e.message.contains("IRREVERSIBLE_NO_GRANT")),
                "static/{}/{}: expected the class, got: {:?}",
                shape,
                lane,
                result.errors.iter().map(|e| &e.message).collect::<Vec<_>>()
            );
        }
    }
}

// ── The honest SQL with comments/whitespace STAYS legal: a SELECT
// carrying a comment is data-shaped the same way; the normalization
// must not over-refuse it. The string literals are protected — a `--`
// inside quotes is DATA, not a comment.
#[test]
fn n1057_honest_commented_sql_stays_legal() {
    for sql in [
        "SELECT id FROM users -- fetch the users",
        "SELECT /* the block note */ id FROM users",
        "SELECT id FROM t WHERE name = 'a--b' -- the quotes protect",
        "SELECT   id\n  FROM users",
    ] {
        let src = format!(
            r#"
db {{ url: "sqlite::memory:" }}
pattern R(_t: String) -> String {{
  let r = query("{}")
  return r
}}
flow Main {{ input: String = "t" -> R -> output }}
"#,
            sql.replace('\\', "\\\\").replace('"', "\\\"")
        );
        let result = metalogos::check_program(&src).expect("check_program runs");
        assert!(
            !result
                .errors
                .iter()
                .any(|e| e.message.contains("IRREVERSIBLE_NO_GRANT")),
            "static: the honest commented SELECT must stay legal, got: {:?}",
            result.errors.iter().map(|e| &e.message).collect::<Vec<_>>()
        );
    }
}

// ── The unit twin: the SSOT normalizer itself (the string protection
// and the comment shapes, tested directly).
#[test]
fn n1057_normalizer_unit_contract() {
    use metalogos::grants::normalize_sql_for_scan;
    // The keyword pairs normalize to the plain forms the scanner knows.
    assert_eq!(
        normalize_sql_for_scan("DROP\nTABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DROP  TABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DROP\tTABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DROP\r\nTABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DROP/*x*/TABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DROP--x\nTABLE users"),
        "DROP TABLE users"
    );
    assert_eq!(
        normalize_sql_for_scan("DELETE--x\nFROM users"),
        "DELETE FROM users"
    );
    // The string literal is PROTECTED: the dashes inside quotes survive.
    assert_eq!(
        normalize_sql_for_scan("SELECT 'a--b' FROM t"),
        "SELECT 'a--b' FROM t"
    );
    assert_eq!(
        normalize_sql_for_scan("SELECT 'x/*y*/z' FROM t"),
        "SELECT 'x/*y*/z' FROM t"
    );
    // The trailing whitespace collapses; the ends keep their shape.
    assert_eq!(normalize_sql_for_scan("  SELECT 1  "), " SELECT 1 ");
}
