// ── Integration tests: mlog check (semantic analysis) ──────────────

#[test]
fn check_ok_program() {
    let source = r#"
        entity greeting: String = "Hello, Metalogos!"
        pattern SayHello(text: String) -> String { return text }
        flow Main { input: String = greeting -> SayHello -> output }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(result.is_ok());
    assert_eq!(result.error_count(), 0);
}

#[test]
fn check_undefined_type_error() {
    let source = r#"
        entity m: UnknownType = { text: "hi" }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok());
    assert!(result
        .errors
        .iter()
        .any(|e| e.message.contains("unknown type")));
}

#[test]
fn check_adapt_target_not_found() {
    let source = r#"
        adapt NonExistent add_example("in", "out")
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok());
    assert!(result
        .errors
        .iter()
        .any(|e| e.message.contains("not found")));
}

#[test]
fn check_duplicate_entity_type() {
    let source = r#"
        entity Message { text: String }
        entity Message { text: String, urgency: Float }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok());
    assert!(result
        .errors
        .iter()
        .any(|e| e.message.contains("duplicate entity type")));
}

#[test]
fn check_format_no_issues() {
    let source = r#"
        entity x: String = "test"
    "#;
    let result = metalogos::check_program(source).unwrap();
    let fmt = result.format();
    assert!(fmt.contains("OK"), "format should contain 'OK': {}", fmt);
}

// ── Наряд №98: Category A audit as compiler errors ────────────────
//
// These three checks are structural security invariants that have been
// promoted from `mlog audit` (advisory) to `mlog check` (compiler errors).
// A violation is never a legitimate false positive — the code IS insecure.

/// SQL_DYNAMIC: query() with non-literal SQL must be a compile-time error.
/// This is the core SQL injection prevention — only parameterized queries
/// with literal SQL strings are allowed.
#[test]
fn n98_sql_dynamic_rejected_by_check() {
    // query(variable) is SQL injection — must not pass mlog check
    let source = r#"
        pattern BadQuery(table: String) -> String {
            let result = query(table)
            return result
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok(), "query(variable) should fail check");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("SQL_DYNAMIC")),
        "error should mention SQL_DYNAMIC, got: {:?}",
        result.errors
    );
}

/// SQL_DYNAMIC: query() with literal SQL passes check.
#[test]
fn n98_sql_literal_passes_check() {
    let source = r#"
        pattern GoodQuery(id: String) -> String {
            let result = query("SELECT * FROM users WHERE id = $1", [id])
            return result
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        result.is_ok(),
        "query(literal) should pass check, got: {:?}",
        result.errors
    );
}

/// SECRET_LEAK: env() result passed to respond() must be a compile-time error.
/// There is no legitimate reason to include a secret in an HTTP response body.
#[test]
fn n98_secret_leak_rejected_by_check() {
    let source = r#"
        mlogserver {
            port: 8080
            route "/leak" method=GET {
                let key = env("API_KEY")
                respond(key)
            }
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok(), "env() to respond() should fail check");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("SECRET_LEAK")),
        "error should mention SECRET_LEAK, got: {:?}",
        result.errors
    );
}

/// SECRET_LEAK: env() used in non-sink context passes check.
#[test]
fn n98_secret_used_safely_passes_check() {
    let source = r#"
        entity api_key: Secret = env("API_KEY")
        pattern UseKey() -> String {
            let result = http_post("https://api.example.com", "", env("API_KEY"))
            return result
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    // http_post with secret in headers position (arg 3+) is allowed
    // This should not have SECRET_LEAK error
    assert!(
        !result
            .errors
            .iter()
            .any(|e| e.message.contains("SECRET_LEAK")),
        "env() in http_post headers should not be SECRET_LEAK, got: {:?}",
        result.errors
    );
}

/// HTML_INJECTION: LLM output passed to respond() without sanitization
/// must be a compile-time error. This is XSS prevention.
#[test]
fn n98_html_injection_rejected_by_check() {
    let source = r#"
        mlogserver {
            port: 8080
            route "/ask" method=POST {
                let data = form_data()
                let reply = call_llm(data.question)
                respond(reply)
            }
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok(), "LLM output to respond() should fail check");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("HTML_INJECTION")),
        "error should mention HTML_INJECTION, got: {:?}",
        result.errors
    );
}

/// HTML_INJECTION: LLM output via render() passes check (template auto-escaping).
#[test]
fn n98_html_injection_sanitized_passes_check() {
    let source = r#"
        template Page(content: String) -> Html {
            <div>{{ content }}</div>
        }
        mlogserver {
            port: 8080
            route "/ask" method=GET {
                let reply = call_llm("hello")
                let page = render(Page, reply)
                return page
            }
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        !result
            .errors
            .iter()
            .any(|e| e.message.contains("HTML_INJECTION")),
        "LLM output via render() should not be HTML_INJECTION, got: {:?}",
        result.errors
    );
}

/// Verify that mlog run also blocks on Category A violations.
#[test]
fn n98_run_blocks_on_sql_dynamic() {
    let source = r#"
        pattern BadQuery(table: String) -> String {
            let result = query(table)
            return result
        }
    "#;
    let result = metalogos::run_program(source);
    assert!(result.is_err(), "mlog run should block on SQL_DYNAMIC");
    assert!(
        result.unwrap_err().contains("SQL_DYNAMIC"),
        "error should mention SQL_DYNAMIC"
    );
}

// ── Наряд #157: TAINT_PERSISTENCE promoted to Category A ─────────

/// TAINT_PERSISTENCE: memorize(LLM) + respond(recall()) must fail mlog check.
#[test]
fn n157_taint_persistence_rejected_by_check() {
    let source = r#"
        memorize call_llm("store this") with priority=0.9
        pattern Handler() -> String {
            let ctx = recall("relevant")
            let r = respond("200 OK", ctx)
            return r
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        !result.is_ok(),
        "memorize(LLM) + respond(recall()) should fail check, got: {:?}",
        result.errors
    );
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("TAINT_PERSISTENCE")),
        "error should mention TAINT_PERSISTENCE, got: {:?}",
        result.errors
    );
}

// ── Наряд #157: TAINT_PASSTHROUGH promoted to Category A ────────

/// TAINT_PASSTHROUGH: respond(Wrap(call_llm(...))) must fail mlog check.
#[test]
fn n157_taint_passthrough_rejected_by_check() {
    let source = r#"
        pattern Wrap(x: String) -> String {
            return x
        }
        pattern Handler() -> String {
            let r = respond("200 OK", Wrap(call_llm("Tell me a joke")))
            return r
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        !result.is_ok(),
        "respond(Wrap(call_llm(...))) should fail check, got: {:?}",
        result.errors
    );
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("TAINT_PASSTHROUGH")),
        "error should mention TAINT_PASSTHROUGH, got: {:?}",
        result.errors
    );
}

// ── Наряд №99: Type-safe SQL parameters ────────────────────────────
//
// Bug A: query()/query_scalar()/query_row() used filter_map which
// silently dropped unsupported types from the param list, shifting
// $N positions. Now unsupported type → error.
//
// Bug B: db_execute() silently converted unsupported types to empty
// string. Now unsupported type → error.

/// Bug A: query() with struct element in param list must error,
/// not silently drop it (which would shift remaining $N positions).
#[test]
fn n99_query_rejects_struct_in_params() {
    let source = r#"
        db { url: "sqlite::memory:" }
        pattern BadQuery(trigger: String) -> String {
            query("CREATE TABLE t (id INTEGER, name TEXT)", [])
            let row = { id: 1, name: "test" }
            let result = query("SELECT * FROM t WHERE id = $1 AND name = $2", [row, "Alice"])
            return "ok"
        }
        flow Main { input: String = "x" -> BadQuery -> output }
    "#;
    let result = metalogos::run_program(source);
    assert!(result.is_err(), "query() with Struct param should error");
    let err = result.unwrap_err();
    assert!(
        err.contains("SQL parameter"),
        "error should mention SQL parameter, got: {}",
        err
    );
}

/// Bug B: db_execute() with struct element in param list must error,
/// not silently convert to empty string.
#[test]
fn n99_db_execute_rejects_struct_in_params() {
    let source = r#"
        db { url: "sqlite::memory:" }
        pattern BadInsert(trigger: String) -> String {
            query("CREATE TABLE t (id INTEGER, name TEXT)", [])
            let row = { id: 1, name: "test" }
            let result = db_execute("INSERT INTO t VALUES ($1, $2)", [row, "Alice"])
            return result
        }
        flow Main { input: String = "x" -> BadInsert -> output }
    "#;
    let result = metalogos::run_program(source);
    assert!(
        result.is_err(),
        "db_execute() with Struct param should error"
    );
    let err = result.unwrap_err();
    assert!(
        err.contains("SQL parameter"),
        "error should mention SQL parameter, got: {}",
        err
    );
}

/// Backward compat: String, Float, Bool, Unit params all work correctly.
#[test]
fn n99_supported_types_pass() {
    let source = r#"
        db { url: "sqlite::memory:" }
        pattern GoodQuery(trigger: String) -> String {
            query("CREATE TABLE t (id INTEGER, name TEXT, active INTEGER, score REAL)", [])
            let _r1 = db_execute("INSERT INTO t VALUES ($1, $2, $3, $4)", [1.0, "Alice", true, 4.5])
            let _r2 = db_execute("INSERT INTO t VALUES ($1, $2, $3, $4)", [2.0, "Bob", false, 3.7])
            let rows = query("SELECT name FROM t WHERE id = $1", [1.0])
            let first = get(rows, 0)
            return first.name
        }
        flow Main { input: String = "x" -> GoodQuery -> output }
    "#;
    let result = metalogos::run_program(source);
    assert!(
        result.is_ok(),
        "String/Float/Bool/Unit params should work, got: {:?}",
        result
    );
}

/// Bool true → Integer(1), Bool false → Integer(0) — idiomatic SQLite.
#[test]
fn n99_bool_maps_to_integer() {
    let source = r#"
        db { url: "sqlite::memory:" }
        pattern BoolTest(trigger: String) -> String {
            query("CREATE TABLE flags (id INTEGER, flag INTEGER)", [])
            let _r1 = db_execute("INSERT INTO flags VALUES ($1, $2)", [1.0, true])
            let _r2 = db_execute("INSERT INTO flags VALUES ($1, $2)", [2.0, false])
            let row1 = query_row("SELECT flag FROM flags WHERE id = $1", [1.0])
            let row2 = query_row("SELECT flag FROM flags WHERE id = $1", [2.0])
            return "ok"
        }
        flow Main { input: String = "x" -> BoolTest -> output }
    "#;
    let result = metalogos::run_program(source);
    assert!(
        result.is_ok(),
        "Bool→Integer mapping should work, got: {:?}",
        result
    );
}

// ── Наряд №152: db_execute() covered by SQL_DYNAMIC ─────────

/// SQL_DYNAMIC: db_execute() with non-literal SQL must be a compile-time error.
/// db_execute(format(...)) is a SQL injection vector — no safe path exists
/// without a literal SQL template (Наряд №152).
#[test]
fn n152_db_execute_dynamic_rejected_by_check() {
    let source = r#"
        pattern DeleteRow(id: String) -> String {
            let sql = format("DELETE FROM t WHERE id={}", id)
            db_execute(sql)
            return "ok"
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok(), "db_execute(variable) should fail check");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("SQL_DYNAMIC") && e.message.contains("db_execute")),
        "error should mention SQL_DYNAMIC + db_execute, got: {:?}",
        result.errors
    );
}

/// SQL_DYNAMIC: db_execute() with literal SQL passes check (parameterized).
/// The literal keeps the SQL_DYNAMIC guard out of the way — injection is
/// not the concern for a compile-known template. The IRREVERSIBLE content
/// contract is a DIFFERENT layer (wave 3): a destructive literal is routed
/// to the grant algebra — see n397 below.
#[test]
fn n152_db_execute_literal_passes_check() {
    let source = r#"
        pattern InsertRow(id: String) -> String {
            db_execute("INSERT INTO t (id) VALUES ($1)", [id])
            return "ok"
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        result.is_ok(),
        "db_execute(literal) should pass check, got: {:?}",
        result.errors
    );
}

/// Naryad #397 follow-up gate parity: a destructive literal in BARE
/// db_execute is a compile-time IRREVERSIBLE_NO_GRANT — the runtime grant
/// algebra meters DELETE/ALTER (grants.rs::extract_destructive_ops),
/// REFERENCE.md and the audit doc comment always claimed the static
/// coverage, and the bare runtime path trusts the static gate (no second
/// runtime gate). The parameterized form is no exception: destructiveness
/// does not depend on the parameters. The granted path
/// (db_execute_with_grant) is the legal route (examples/w2_grant_linear.mlog).
/// №1051 (АУД-3, gh#2192 — the external audit F-3) supersedes the «no
/// second runtime gate» clause: the bare path now refuses destructive SQL
/// at runtime too ([IRREVERSIBLE_NO_GRANT_RUNTIME] — the bare path has no
/// active grant by construction). The compile-time refusal this test
/// pins is unchanged.
#[test]
fn n397_destructive_literal_needs_a_grant() {
    let source = r#"
        pattern SafeDelete(id: String) -> String {
            db_execute("DELETE FROM t WHERE id = $1", [id])
            return "ok"
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        !result.is_ok(),
        "bare db_execute with a destructive literal must fail check (grant algebra), got: {:?}",
        result.errors
    );
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("IRREVERSIBLE_NO_GRANT")),
        "error should mention IRREVERSIBLE_NO_GRANT, got: {:?}",
        result.errors
    );
}

/// SQL_DYNAMIC: db_execute() with plain literal DDL passes check.
#[test]
fn n152_db_execute_literal_ddl_passes_check() {
    let source = r#"
        pattern CreateSchema() -> String {
            db_execute("CREATE TABLE IF NOT EXISTS items (id INTEGER PRIMARY KEY, name TEXT)")
            return "ok"
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(
        result.is_ok(),
        "db_execute(literal DDL) should pass check, got: {:?}",
        result.errors
    );
}

/// SQL_DYNAMIC: db_execute() with format() directly inlined also caught.
#[test]
fn n152_db_execute_format_inlined_rejected() {
    let source = r#"
        pattern DropTable(tbl: String) -> String {
            db_execute(format("DROP TABLE {}", tbl))
            return "ok"
        }
    "#;
    let result = metalogos::check_program(source).unwrap();
    assert!(!result.is_ok(), "db_execute(format(...)) should fail check");
    assert!(
        result
            .errors
            .iter()
            .any(|e| e.message.contains("SQL_DYNAMIC")),
        "error should mention SQL_DYNAMIC, got: {:?}",
        result.errors
    );
}

/// Verify that mlog run also blocks db_execute() with non-literal SQL.
#[test]
fn n152_run_blocks_db_execute_dynamic() {
    let source = r#"
        pattern BadExec(id: String) -> String {
            let sql = format("DELETE FROM t WHERE id={}", id)
            db_execute(sql)
            return "ok"
        }
        flow Main { input: String = "x" -> BadExec -> output }
    "#;
    let result = metalogos::run_program(source);
    assert!(
        result.is_err(),
        "mlog run should block on db_execute SQL_DYNAMIC"
    );
    assert!(
        result.unwrap_err().contains("SQL_DYNAMIC"),
        "error should mention SQL_DYNAMIC"
    );
}
