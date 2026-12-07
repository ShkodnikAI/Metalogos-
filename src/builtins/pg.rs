// ── №1034 (issue #2139, ZG-3 «ЗАГРИБАЛКА», P0, [std][db][security][geo],
// ADR-0225): the external Postgres/PostGIS client — the constant-SQL lane,
// the server-side $n parameters, the column labels.
//
// Design pins (ADR-0225):
// - The sync `postgres` stack (pure Rust, no libpq, no tokio at the call
//   sites — the №278 dep-graph criterion holds; the root crate pulls no
//   async runtime for the db lane).
// - The DSN never enters the source text: the builtin takes the ENV NAME
//   from the allowlist (PG_DSN / METALOGOS_PG_DSN) and reads the value
//   itself. The value rides the secret lane — `respond(env("PG_DSN"))`
//   refuses at compile time (the n50 negative).
// - The column-label schema binds DECLARED №1032 labels to columns; the
//   row results carry the joined user labels + db_private (the
//   whole-value fail-closed posture — the `pg_row_flow_label` arm in
//   semantic.rs; the matrix enforces on both lanes, the n51 negative).
// - The SQL arguments ride the typed literal lane (SQL_ARG_POSITIONS —
//   the №831 SSOT): a non-literal template refuses at compile time
//   (SQL_DYNAMIC, n49); a destructive literal refuses at compile time on
//   the ungranted write lane (IRREVERSIBLE_NO_GRANT, n52) and at run time
//   on every lane except the granted one (the [PG_DESTRUCTIVE_SQL] named
//   remedy — the read lane has no sink walk, the runtime scan closes it).
// - The offline deterministic rung: METALOGOS_MOCK_PG=1 (№898) — no
//   socket, the schema still binds, every read returns the fixture row,
//   every write returns the fixed count `1`. The golden cycle and the
//   battery ride it; the live road is the CI service container.
// - One connection slot per process (the REPL/CLI shape): pg_connect
//   replaces the slot wholesale, every other builtin reads it.

use std::collections::{BTreeMap, HashMap};
use std::sync::{Mutex, OnceLock};

use postgres::types::ToSql;

use super::core::expect_string_arg;
use crate::interpreter::values::Value;

/// The live connection slot. `client: None` is the MOCK rung shape
/// (installed only by pg_connect under METALOGOS_MOCK_PG=1): the schema
/// still binds and the lanes stay deterministic without a socket.
struct PgSlot {
    client: Option<postgres::Client>,
    /// column → declared №1032 label word (the pg_connect schema literal;
    /// flat — one projection). The semantic mirror lives in
    /// `semantic::install_pg_schemas` (the compile-time twin).
    schema: BTreeMap<String, String>,
}

static PG_SLOT: OnceLock<Mutex<Option<PgSlot>>> = OnceLock::new();

fn pg_slot() -> &'static Mutex<Option<PgSlot>> {
    PG_SLOT.get_or_init(|| Mutex::new(None))
}

/// The explicit offline rung: the var must EQUAL "1" — a stray value
/// (METALOGOS_MOCK_PG=yes) is NOT a mock (the №898 explicitness form).
fn mock_enabled() -> bool {
    matches!(
        std::env::var("METALOGOS_MOCK_PG").ok().as_deref(),
        Some("1")
    )
}

/// The DSN env-name allowlist (ADR-0225 §dsn): the credential VALUE is
/// read from the process environment at connect time, the source text
/// carries only the NAME.
const DSN_ENV_ALLOWLIST: [&str; 2] = ["PG_DSN", "METALOGOS_PG_DSN"];

fn arity_err(fn_name: &str, spec: &str, got: usize) -> String {
    format!("{fn_name}() error: expects {spec} argument(s), got {got}")
}

/// `pg_connect(dsn_env, schema?) -> Struct<Pg>` — open (or replace) the
/// process slot. The schema literal binds DECLARED №1032 labels to
/// columns: `{ geom: "exact_geo", owner: "pii" }` (flat — one
/// projection; the undeclared-word and the shape refusals are loud).
pub(crate) fn builtin_pg_connect(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_connect";
    if args.is_empty() || args.len() > 2 {
        return Err(arity_err(fn_name, "1..=2", args.len()));
    }
    let dsn_env = expect_string_arg(fn_name, args, 0)?;
    if !DSN_ENV_ALLOWLIST.contains(&dsn_env.as_str()) {
        return Err(format!(
            "[PG_DSN_ENV] {fn_name}: the DSN env name `{dsn_env}` is not on the allowlist (PG_DSN | METALOGOS_PG_DSN) — the credential value never enters the source text (ADR-0225 §dsn); set the value in the environment and name the variable here (the №758 named-remedy form)"
        ));
    }
    let schema = parse_schema_arg(fn_name, args.get(1))?;

    // The handle facts are computed BEFORE the slot move — no guard
    // borrow survives to the Ok sites (the unwrap-free discipline).
    let columns: Vec<Value> = schema.keys().map(|c| Value::String(c.clone())).collect();
    let mut fields = HashMap::new();
    fields.insert("dsn_env".to_string(), Value::String(dsn_env.clone()));
    fields.insert("columns".to_string(), Value::List(columns));
    let handle = Value::Struct {
        type_name: "Pg".to_string(),
        fields,
    };

    let mut guard = pg_slot().lock().unwrap_or_else(|e| e.into_inner());
    if mock_enabled() {
        *guard = Some(PgSlot {
            client: None,
            schema,
        });
        return Ok(handle);
    }
    let dsn = std::env::var(&dsn_env).map_err(|_| {
        format!(
            "[PG_DSN_MISSING] {fn_name}: env var `{dsn_env}` is not set — set it (the №758 named-remedy form); the offline deterministic rung is the EXPLICIT METALOGOS_MOCK_PG=1 (№898)"
        )
    })?;
    let client = postgres::Client::connect(dsn.as_str(), postgres::NoTls).map_err(|e| {
        format!(
            "[PG_CONNECT_FAILED] {fn_name}: {e} (the №758 named-remedy form — check the DSN value, the network reachability and the server state)"
        )
    })?;
    *guard = Some(PgSlot {
        client: Some(client),
        schema,
    });
    Ok(handle)
}

/// The schema argument: a flat struct literal `{ column: "label" }`.
/// The labels were validated against the DECLARED №1032 vocabulary at
/// compile time (the [PG_SCHEMA_LABEL] check) — the runtime trusts the
/// gate (the compiler is the SSOT).
fn parse_schema_arg(
    fn_name: &str,
    arg: Option<&Value>,
) -> Result<BTreeMap<String, String>, String> {
    let Some(arg) = arg else {
        return Ok(BTreeMap::new());
    };
    let Value::Struct { fields, .. } = arg else {
        return Err(format!(
            "[PG_SCHEMA_SHAPE] {fn_name}: the schema argument must be a struct literal {{ column: \"label\" }} (ADR-0225 §schema)"
        ));
    };
    let mut out = BTreeMap::new();
    for (col, v) in fields {
        let Value::String(word) = v else {
            return Err(format!(
                "[PG_SCHEMA_SHAPE] {fn_name}: the column `{col}` must map to a label STRING (the declared №1032 word), got a non-string"
            ));
        };
        out.insert(col.clone(), word.clone());
    }
    Ok(out)
}

/// The $n parameters: a list of String|Float|Bool. The SQL text never
/// interpolates them — the server binds server-side (ADR-0225 §params).
fn parse_params(fn_name: &str, arg: Option<&Value>) -> Result<Vec<String>, String> {
    let Some(Value::List(items)) = arg else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (i, it) in items.iter().enumerate() {
        match it {
            Value::String(s) => out.push(s.clone()),
            Value::Float(f) => out.push(format!("{f}")),
            Value::Bool(b) => out.push(b.to_string()),
            other => {
                return Err(format!(
                    "[PG_PARAMS] {fn_name}: parameter {i} must be String|Float|Bool, got {other:?} (the №758 named-remedy form)"
                ))
            }
        }
    }
    Ok(out)
}

/// The runtime destructive scan — the LAST net behind the compile gates
/// (the sink walk screens the ungranted write lane statically; the read
/// lane has no sink walk, so this closes the gap at run time). The
/// GRANTED write lane (pg_exec_with_grant) deliberately skips it: the
/// covering grant IS the destructive license (the db_execute_with_grant
/// contract).
fn refuse_destructive(fn_name: &str, sql: &str) -> Result<(), String> {
    let ops = crate::grants::extract_destructive_ops(sql);
    if ops.is_empty() {
        return Ok(());
    }
    let named = ops
        .iter()
        .map(|(op, obj)| format!("{op} {obj}"))
        .collect::<Vec<_>>()
        .join(", ");
    Err(format!(
        "[PG_DESTRUCTIVE_SQL] {fn_name}: the destructive SQL ({named}) refuses on the pg lane — issue a grant and use pg_exec_with_grant(g, sql), or drop the statement (ADR-0225 §destructive; the №758 named-remedy form)"
    ))
}

/// The shared slot reader: the live client runs `f`, the mock rung runs
/// the deterministic `f_mock`. The refusals name the remedy (№758).
fn with_client(
    fn_name: &'static str,
    f: impl FnOnce(&mut postgres::Client, &BTreeMap<String, String>) -> Result<Value, String>,
) -> Result<Value, String> {
    let mut guard = pg_slot().lock().unwrap_or_else(|e| e.into_inner());
    let s = guard.as_mut().ok_or_else(|| {
        format!(
            "[PG_NOT_CONNECTED] {fn_name}: no live pg connection — open one first with pg_connect(dsn_env, schema?) (the №758 named-remedy form); the offline deterministic rung is the EXPLICIT METALOGOS_MOCK_PG=1 (№898)"
        )
    })?;
    match &mut s.client {
        Some(client) => f(client, &s.schema),
        // The mock rung: `client: None` is the pg_connect-under-MOCK
        // shape, and the flag must STILL be set — a stale slot whose
        // flag was torn down mid-process is NO live connection
        // (fail-closed: the fixture rows never masquerade as real).
        None if mock_enabled() => f_mock(fn_name, &s.schema),
        None => Err(format!(
            "[PG_NOT_CONNECTED] {fn_name}: no live pg connection — open one first with pg_connect(dsn_env, schema?) (the №758 named-remedy form); the offline deterministic rung is the EXPLICIT METALOGOS_MOCK_PG=1 (№898)"
        )),
    }
}

/// The mock statement executor — every read returns the deterministic
/// fixture row (the schema's columns; a schema-less slot returns the
/// single `id` column), every write returns the fixed count `1`.
fn f_mock(fn_name: &'static str, schema: &BTreeMap<String, String>) -> Result<Value, String> {
    match fn_name {
        "pg_query" => Ok(Value::List(vec![mock_row(schema)])),
        "pg_query_one" => Ok(mock_row(schema)),
        "pg_exec" | "pg_exec_with_grant" => Ok(Value::String("1".to_string())),
        "pg_txn" => Ok(Value::List(vec![Value::String("1".to_string())])),
        _ => Err(format!("[PG_MOCK_GAP] {fn_name}: no mock arm")),
    }
}

/// The slot lane handed to the jobs rung's internal caller (№1058):
/// `Live` = a real socket-backed client, `Mock` = the explicit
/// METALOGOS_MOCK_PG=1 offline rung (the slot exists with `client: None`).
pub(crate) enum SlotLane<'a> {
    Live(&'a mut postgres::Client),
    Mock,
}

/// №1058 (ZG-10, issue #2206, ADR-0234): the internal jobs-lane seam —
/// the slot discipline of `with_client` for a NON-builtin caller. The
/// live client hands `SlotLane::Live`, the explicit mock rung hands
/// `SlotLane::Mock` (the caller runs its deterministic emulation), and a
/// missing/stale slot is the loud `[PG_NOT_CONNECTED]` named remedy —
/// exactly the fail-closed posture the builtin lanes keep. The closure
/// MUST NOT re-enter pg.rs (the slot lock is held for its duration).
pub(crate) fn with_jobs_lane<T>(
    f: impl FnOnce(SlotLane<'_>) -> Result<T, String>,
) -> Result<T, String> {
    let not_connected = || {
        "[PG_NOT_CONNECTED] jobs: the pg rung has no live pg connection — open one first with pg_connect(dsn_env) (the №758 named-remedy form); the offline deterministic rung is the EXPLICIT METALOGOS_MOCK_PG=1 (№898)".to_string()
    };
    let mut guard = pg_slot().lock().unwrap_or_else(|e| e.into_inner());
    let s = guard.as_mut().ok_or_else(not_connected)?;
    match &mut s.client {
        Some(client) => f(SlotLane::Live(client)),
        // The mock rung: `client: None` is the pg_connect-under-MOCK
        // shape, and the flag must STILL be set — a stale slot whose
        // flag was torn down mid-process is NO live connection
        // (fail-closed: the fixture rows never masquerade as real).
        None if mock_enabled() => f(SlotLane::Mock),
        None => Err(not_connected()),
    }
}

fn mock_row(schema: &BTreeMap<String, String>) -> Value {
    let mut fields = HashMap::new();
    if schema.is_empty() {
        fields.insert("id".to_string(), Value::String("mock-1".to_string()));
    } else {
        for col in schema.keys() {
            fields.insert(col.clone(), Value::String(format!("mock-{col}")));
        }
    }
    Value::Struct {
        type_name: "Row".to_string(),
        fields,
    }
}

/// One row → `Struct<Row>` — the cell ladder (ADR-0225 §rows): BOOL →
/// Bool; INT2/4/8, FLOAT4/8 → Float; TEXT/VARCHAR/NAME → String; NULL →
/// Unit; EVERYTHING ELSE (NUMERIC/JSON/arrays/…) refuses loudly — cast
/// the column in SQL (`::float8`, `::text`). Fail-closed: no silent
/// stringification of an untyped blob.
fn row_to_value(row: &postgres::Row) -> Result<Value, String> {
    let mut fields = HashMap::new();
    for (i, col) in row.columns().iter().enumerate() {
        let name = col.name().to_string();
        let cell_err = |e: &str| {
            format!(
                "[PG_ROW_CELL] {name}: {e} (cast the column in SQL to a supported type — bool/int/float/text; the №758 named-remedy form)"
            )
        };
        use postgres::types::Type;
        let v: Value = match col.type_() {
            &Type::BOOL => row
                .try_get::<usize, Option<bool>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(Value::Bool)
                .unwrap_or(Value::Unit),
            &Type::INT2 => row
                .try_get::<usize, Option<i16>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(|n| Value::Float(n as f64))
                .unwrap_or(Value::Unit),
            &Type::INT4 => row
                .try_get::<usize, Option<i32>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(|n| Value::Float(n as f64))
                .unwrap_or(Value::Unit),
            &Type::INT8 => row
                .try_get::<usize, Option<i64>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(|n| Value::Float(n as f64))
                .unwrap_or(Value::Unit),
            &Type::FLOAT4 => row
                .try_get::<usize, Option<f32>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(|n| Value::Float(n as f64))
                .unwrap_or(Value::Unit),
            &Type::FLOAT8 => row
                .try_get::<usize, Option<f64>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(Value::Float)
                .unwrap_or(Value::Unit),
            &Type::TEXT | &Type::VARCHAR | &Type::NAME => row
                .try_get::<usize, Option<String>>(i)
                .map_err(|e| cell_err(&e.to_string()))?
                .map(Value::String)
                .unwrap_or(Value::Unit),
            other => {
                return Err(format!(
                    "[PG_ROW_CELL] {name}: the column type {other} is not in the cell ladder (bool/int/float/text) — cast it in SQL (`::float8`, `::text`); the ladder refuses fail-closed (ADR-0225 §rows)"
                ))
            }
        };
        fields.insert(name, v);
    }
    Ok(Value::Struct {
        type_name: "Row".to_string(),
        fields,
    })
}

fn sql_refs(params: &[String]) -> Vec<&(dyn ToSql + Sync)> {
    params.iter().map(|p| p as &(dyn ToSql + Sync)).collect()
}

/// `pg_query(sql, params?) -> List<Struct<Row>>` — the READ lane. The
/// row VALUES are plain data; the LABELS ride the type system: the
/// result carries db_private + the schema-joined user labels
/// (semantic::pg_row_flow_label — the compile-time twin of this lane).
pub(crate) fn builtin_pg_query(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_query";
    if args.is_empty() || args.len() > 2 {
        return Err(arity_err(fn_name, "1..=2", args.len()));
    }
    let sql = expect_string_arg(fn_name, args, 0)?;
    let params = parse_params(fn_name, args.get(1))?;
    refuse_destructive(fn_name, &sql)?;
    with_client(fn_name, |c, schema| {
        let refs = sql_refs(&params);
        let rows = c
            .query(sql.as_str(), &refs)
            .map_err(|e| format!("[PG_QUERY_FAILED] pg_query: {e} (the №758 named-remedy form — check the SQL and the schema)"))?;
        let mut out = Vec::new();
        for r in &rows {
            out.push(row_to_value(r).map_err(|e| format!("pg_query: {e}"))?);
        }
        let _ = schema; // the labels ride the semantic twin, not the values
        Ok(Value::List(out))
    })
}

/// `pg_query_one(sql, params) -> Struct<Row>` — the FIRST row; an empty
/// result is the loud [PG_QUERY_EMPTY] (a missing row is a decision
/// point, never a silent Unit).
pub(crate) fn builtin_pg_query_one(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_query_one";
    if args.len() != 2 {
        return Err(arity_err(fn_name, "2", args.len()));
    }
    let sql = expect_string_arg(fn_name, args, 0)?;
    let params = parse_params(fn_name, args.get(1))?;
    refuse_destructive(fn_name, &sql)?;
    with_client(fn_name, |c, _schema| {
        let refs = sql_refs(&params);
        let rows = c
            .query(sql.as_str(), &refs)
            .map_err(|e| format!("[PG_QUERY_FAILED] pg_query_one: {e}"))?;
        let first = rows
            .first()
            .ok_or("[PG_QUERY_EMPTY] pg_query_one: the query returned no rows — narrow the predicate or use pg_query (the №758 named-remedy form)")?;
        row_to_value(first).map_err(|e| format!("pg_query_one: {e}"))
    })
}

/// `pg_exec(sql, params?) -> String` — the UNGRANTED write lane; the
/// affected count as a String (the №474 ONE contract, the db_execute
/// form). Destructive literals refuse at compile time (the n52 pin) and
/// again here (defense in depth).
pub(crate) fn builtin_pg_exec(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_exec";
    if args.is_empty() || args.len() > 2 {
        return Err(arity_err(fn_name, "1..=2", args.len()));
    }
    let sql = expect_string_arg(fn_name, args, 0)?;
    let params = parse_params(fn_name, args.get(1))?;
    refuse_destructive(fn_name, &sql)?;
    with_client(fn_name, |c, _schema| {
        let refs = sql_refs(&params);
        let n = c
            .execute(sql.as_str(), &refs)
            .map_err(|e| format!("[PG_EXEC_FAILED] pg_exec: {e}"))?;
        Ok(Value::String(n.to_string()))
    })
}

/// `pg_exec_with_grant(g, sql, params?) -> String` — the GRANTED write
/// lane: the ledger consumption at the call (post-success semantics per
/// ADR-0203 §2.1), the destructive license IS the grant.
pub(crate) fn builtin_pg_exec_with_grant(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_exec_with_grant";
    if args.len() < 2 || args.len() > 3 {
        return Err(arity_err(fn_name, "2..=3", args.len()));
    }
    let handle = crate::builtins::grants::expect_grant_arg(fn_name, args, 0)?;
    let _remaining = crate::grants::grant_use(&handle, "pg_exec_with_grant()")?;
    let sql = expect_string_arg(fn_name, args, 1)?;
    let params = parse_params(fn_name, args.get(2))?;
    with_client(fn_name, |c, _schema| {
        let refs = sql_refs(&params);
        let n = c
            .execute(sql.as_str(), &refs)
            .map_err(|e| format!("[PG_EXEC_FAILED] pg_exec_with_grant: {e}"))?;
        Ok(Value::String(n.to_string()))
    })
}

/// `pg_txn(sqls: List<String>) -> List<String>` — the transaction unit:
/// BEGIN … per-statement execute … COMMIT; a mid-way failure rolls back
/// and names the failing statement index. The destructive scan runs per
/// element (the list lane is not compile-screened — the runtime scan is
/// THE gate here; a grant lane for txns is not taken in №1034).
pub(crate) fn builtin_pg_txn(args: &[Value]) -> Result<Value, String> {
    let fn_name = "pg_txn";
    if args.len() != 1 {
        return Err(arity_err(fn_name, "1", args.len()));
    }
    let Value::List(items) = &args[0] else {
        return Err(format!(
            "[PG_TXN_SHAPE] {fn_name}: the argument must be a LIST of SQL string literals (ADR-0225 §txn; the №758 named-remedy form)"
        ));
    };
    let mut sqls = Vec::new();
    for (i, it) in items.iter().enumerate() {
        let Value::String(s) = it else {
            return Err(format!(
                "[PG_TXN_SHAPE] {fn_name}: element {i} must be a SQL string, got {it:?}"
            ));
        };
        refuse_destructive(fn_name, s)?;
        sqls.push(s.clone());
    }
    with_client(fn_name, |c, _schema| {
        let mut txn = c
            .transaction()
            .map_err(|e| format!("[PG_TXN_FAILED] pg_txn: BEGIN failed: {e}"))?;
        let mut counts = Vec::new();
        for (i, s) in sqls.iter().enumerate() {
            // The rollback-on-error form: a map_err closure would MOVE the
            // txn into the error path — the explicit match keeps it alive
            // for the rollback.
            let n = match txn.execute(s.as_str(), &[]) {
                Ok(n) => n,
                Err(e) => {
                    let _ = txn.rollback();
                    return Err(format!(
                        "[PG_TXN_FAILED] pg_txn: statement {i} failed: {e} — the transaction rolled back (atomic per ADR-0225 §txn)"
                    ));
                }
            };
            counts.push(Value::String(n.to_string()));
        }
        txn.commit().map_err(|e| {
            format!("[PG_TXN_FAILED] pg_txn: COMMIT failed: {e} — the transaction rolled back")
        })?;
        Ok(Value::List(counts))
    })
}
