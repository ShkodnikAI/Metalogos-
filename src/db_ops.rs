//! №466 (gh#687) — the db transfer group: the shared live module.
//!
//! The second group of the TW/VM dedup (gate gh#680, decision 4-A, step 3;
//! the CI threshold gate is №462/gh#683, the diff-fuzzer is №465/gh#686).
//! The seven db builtin names — `db_execute`, `db_execute_with_grant`,
//! `db_insert`, `query`, `query_param`, `query_row`, `query_scalar` —
//! moved OUT of both backends: `src/vm.rs` and `src/interpreter/` keep
//! their exact per-site marshaling hooks (const-name checks in the SAME
//! dispatch order as before) and the bodies live here. After the move
//! the name literals appear only in this module, so the №462 counter
//! drops 56 → 49.
//!
//! The module is the shared HOME, not a full unification. №474 (the
//! audit 26.09 §3.2 High finding, issue #722) closed the two
//! correctness-affecting divergences: `db_execute` returns the
//! affected-row STRING on BOTH backends (the VM lane raised to the TW
//! contract), and `query_row` binds params TYPED on both backends
//! through the №381 `convert_params` SSOT — the old VM stringify lane
//! (Float/Bool via Display, unsupported values silently DROPPED by a
//! `filter_map` with `_ => None`, shifting the positional `$N`
//! placeholders) is gone; an unsupported param value is now a LOUD
//! error naming the 1-based parameter position. №540 (gh#850) collapses
//! the first two byte-identical pairs (`query_row`, `db_insert`) and
//! №553 (the audit 02.10 §3.3 position А) collapses the next two —
//! `db_execute`, `db_execute_with_grant` — into suffix-free functions
//! over the `DbAccess` trait; the ops-pair threshold 10 → 8 → 6. The
//! not-open / second-argument error texts unify on the RICHER form per
//! the №484 discipline — behavior-neutral. THE №553 FIX: a non-List
//! params argument is LOUD on BOTH backends now (the VM lane used to
//! treat it as no params — the audit's placeholder-unbound example).
//! The remaining pairs carry SEMANTIC divergences and STAY per №480, each
//! with the divergence named in its docstring (the parity-fix
//! candidates, the №474 class — never silently inside a transfer;
//! the memory pairs are documented PERMANENT by design — №554).
//! The `query_param` parse/return shape (injected context lookup) and
//! the grant-use note format remain the factored-once shared pieces.
//! The divergences the №465 fuzzer pinned stay pinned — fixes land as
//! separate owner-gated naryads, never silently inside a transfer.
//!
//! The live-contract requirement of the naryad (the owner's
//! "revive-or-delete" strengthening for the dead `RuntimeContext`) is
//! satisfied the same way as group 1: the dead stub is already gone
//! (№465) and the VM state is reached through the `DbAccess` trait
//! below — a live, mock-testable contract; `Vm` is one implementor.

use crate::interpreter::db::{convert_params, sql_err};

// ── №783 (audit-23.10 A4/S-3) — the params-argument SSOT ────────────────
//
// ONE binder for the optional params argument of the six db functions
// (query_tw, query_vm, query_row, query_scalar, db_execute,
// db_execute_with_grant). The pre-№783 query* family answered a
// non-List second argument with `Vec::new()` — SILENTLY: a
// `query("… WHERE id = ?1", user_id)` bound ZERO parameters and (when
// the SQL carried no mandatory placeholder) passed quietly with the
// caller's data never reaching the engine. `db_execute` (№553) and
// `db_execute_with_grant` were already loud — the same contract moves
// into the SSOT, the refusal NAMES the expected `[x, y]` shape.
pub(crate) fn bind_params(
    who: &str,
    args: &[Value],
    idx: usize,
) -> Result<Vec<rusqlite::types::Value>, String> {
    match args.get(idx) {
        None => Ok(Vec::new()),
        Some(Value::List(items)) => convert_params(items),
        Some(other) => Err(format!(
            "{who}() argument {} must be a List of parameters (the `[x, y]` form), got {}",
            idx + 1,
            other.type_name()
        )),
    }
}
use crate::interpreter::values::{coded_error, CODE_PRECISION_LOSS};
use crate::interpreter::Value;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

// ── №787 (gh#1503, Wave 63 P1 — audit-23.10 C6 I-c): the loud integer
// precision-loss boundary ─────────────────────────────────────────────
// The SQLite→Value row conversion used `ValueRef::Integer(n) =>
// Value::Float(n as f64)` at FOUR sites (query_tw, query_scalar,
// query_row, query_vm) — an integer f64 cannot represent exactly
// (|n| > 2^53: 64-bit ids, snowflakes) was SILENTLY distorted by the
// round-trip. The ONE shared conversion below refuses lossy integers
// LOUDLY with the `[PRECISION_LOSS]` code naming the column and the
// value; the exactly-representable integers (|n| ≤ 2^53 and the exact
// powers of two beyond it — the i128 round-trip is the exactness test,
// which the `as`-saturating i64 cast cannot get right at i64::MAX)
// ride the UNCHANGED Value::Float behavior. The carrier rides the
// rusqlite closure-error channel (query_map closures must return
// `rusqlite::Result`) and is unwrapped at the surfacing point so the
// position-0 `[PRECISION_LOSS]` stamp survives the trip.

/// The rusqlite-closure carrier for the already-coded
/// `[PRECISION_LOSS]` message (the position-0 stamp must survive
/// `query_map`'s error channel; the text-scan fallback in
/// `unwrap_precision_loss` covers any re-wrapping rusqlite adds).
#[derive(Debug)]
pub(crate) struct PrecisionLossCarrier(pub(crate) String);

impl std::fmt::Display for PrecisionLossCarrier {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for PrecisionLossCarrier {}

const PRECISION_LOSS_STAMP: &str = "[PRECISION_LOSS]";

/// The ONE SQLite integer→Value conversion (the №787 loud boundary).
pub(crate) fn sqlite_integer_to_value(n: i64, col: &str) -> Result<Value, String> {
    let f = n as f64;
    if (f as i128) == n as i128 {
        Ok(Value::Float(f))
    } else {
        Err(coded_error(
            CODE_PRECISION_LOSS,
            format!(
                "the SQLite column `{}` carries the integer {}, which f64 cannot represent exactly — returning it as Float would silently distort the value; store it as TEXT or CAST it in SQL",
                col, n
            ),
        ))
    }
}

/// The ONE ValueRef→Value row conversion — the four former
/// byte-identical match blocks (query_tw, query_scalar, query_row,
/// query_vm) collapse onto it; only the Integer arm is fallible.
pub(crate) fn value_ref_to_value(v: rusqlite::types::ValueRef, col: &str) -> Result<Value, String> {
    Ok(match v {
        rusqlite::types::ValueRef::Null => Value::Unit,
        rusqlite::types::ValueRef::Integer(n) => sqlite_integer_to_value(n, col)?,
        rusqlite::types::ValueRef::Real(f) => Value::Float(f),
        rusqlite::types::ValueRef::Text(s) => Value::String(String::from_utf8_lossy(s).to_string()),
        rusqlite::types::ValueRef::Blob(b) => {
            Value::String(b.iter().map(|byte| format!("{:02x}", byte)).collect())
        }
    })
}

/// The closure-side wrapper for the `query_map` sites: the coded message
/// rides the rusqlite error channel inside the carrier.
pub(crate) fn value_ref_to_value_rusqlite(
    v: rusqlite::types::ValueRef,
    col: &str,
) -> rusqlite::Result<Value> {
    value_ref_to_value(v, col)
        .map_err(|msg| rusqlite::Error::ToSqlConversionFailure(Box::new(PrecisionLossCarrier(msg))))
}

/// The surfacing-side unwrap: a carried `[PRECISION_LOSS]` keeps the
/// position-0 stamp verbatim; `None` rides the caller's default mapping
/// (the sql_err form the site had before).
pub(crate) fn unwrap_precision_loss(e: &rusqlite::Error) -> Option<String> {
    if let rusqlite::Error::ToSqlConversionFailure(be) = e {
        if let Some(p) = be.downcast_ref::<PrecisionLossCarrier>() {
            return Some(p.0.clone());
        }
    }
    let s = e.to_string();
    s.find(PRECISION_LOSS_STAMP).map(|idx| s[idx..].to_string())
}

/// The db-group names this module owns. The backends compare their
/// dispatch names against the constants below — the name strings are
/// spelled here and nowhere else outside the registry.
pub const NAME_QUERY: &str = "query";
pub const NAME_QUERY_PARAM: &str = "query_param";
pub const NAME_QUERY_ROW: &str = "query_row";
pub const NAME_QUERY_SCALAR: &str = "query_scalar";
pub const NAME_DB_EXECUTE: &str = "db_execute";
pub const NAME_DB_EXECUTE_WITH_GRANT: &str = "db_execute_with_grant";
pub const NAME_DB_INSERT: &str = "db_insert";

/// The deny-surface sink label for the granted destructive-SQL action
/// (`on_deny` arguments and the hooks write-builtin list): the same
/// string as the builtin name, named separately so the semantic role
/// survives future renames.
pub const SINK_DB_EXECUTE_WITH_GRANT: &str = NAME_DB_EXECUTE_WITH_GRANT;

/// The №393 irreversible-action ledger event (the success-path journal
/// entry of the granted destructive SQL).
pub const LEDGER_IRREVERSIBLE_DB_EXECUTE: &str = "irreversible.db_execute";

/// The grant-use audit note prefix (both backends).
pub fn grant_use_note(sql: &str) -> String {
    format!("{}: {}", NAME_DB_EXECUTE_WITH_GRANT, sql)
}

/// The seven db-group names this module owns, as a single hook.
pub fn handles(name: &str) -> bool {
    matches!(
        name,
        NAME_QUERY
            | NAME_QUERY_PARAM
            | NAME_QUERY_ROW
            | NAME_QUERY_SCALAR
            | NAME_DB_EXECUTE
            | NAME_DB_EXECUTE_WITH_GRANT
            | NAME_DB_INSERT
    )
}

// ─────────────────────────────────────────────────────────────────────
// The shared query_param shape.
//
// Both backends parse the first argument (non-String → empty name) and
// return the looked-up value or the empty string. The context access is
// injected: the TW passes its `get_server_query_param` accessor, the VM
// reads its own `server_query_params` map — the parse/return shape is
// the genuinely shared piece (the behavior is identical on both sides).
// ─────────────────────────────────────────────────────────────────────

/// `query_param(name)` — the server-context query parameter.
/// Missing context or a missed key yields the empty string (parity
/// contract since №40); a non-String first argument degrades to the
/// empty name (the historical shape on both backends).
pub fn query_param(
    args: &[Value],
    lookup: impl FnOnce(&str) -> Option<String>,
) -> Result<Value, String> {
    let param_name = args
        .first()
        .and_then(|v| match v {
            Value::String(s) => Some(s.clone()),
            _ => None,
        })
        .unwrap_or_default();
    if let Some(val) = lookup(&param_name) {
        return Ok(Value::String(val));
    }
    Ok(Value::String(String::new()))
}

// ─────────────────────────────────────────────────────────────────────
// The TW lane (tree-walking backend).
//
// Verbatim transplants of the former `Interpreter::invoke_*` methods
// (src/interpreter/db.rs) and the inline `db_insert` body
// (src/interpreter/execution.rs). The db connection is the
// interpreter's `Arc<Mutex<Option<Connection>>>` state passed by
// reference — no interpreter borrow escapes the call sites.
// ─────────────────────────────────────────────────────────────────────

/// `query(sql, params?)` — TW. THE SQL EXECUTOR: SELECT/PRAGMA → List
/// of Struct ("Row"), everything else → the affected-row count as a
/// String (Наряд №7; the №474 ONE contract — ADR-0194 packages
/// A(c)+B(i), №734: the loud-fail cell/row errors name the column —
/// the CONTRACT, not a lane-history accident).
pub fn query_tw(db: &Mutex<Option<rusqlite::Connection>>, args: &[Value]) -> Result<Value, String> {
    let sql = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "query() expected String SQL, got {}",
                other.type_name()
            ))
        }
        None => return Err("query() requires at least 1 argument (SQL string)".to_string()),
    };
    // Наряд №99: convert_params — type-safe, no silent shift/degradation.
    // №783: the SSOT binder — a non-List second argument is a LOUD refusal.
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_QUERY, args, 1)?;

    let guard = db.lock().map_err(|e| format!("db lock error: {}", e))?;
    let conn = guard.as_ref().ok_or_else(|| {
        "query() error: no database connection. Declare db { url: \"sqlite::memory:\" } first."
            .to_string()
    })?;
    // №1055 (red-team, issue #2203): the read lane is NOT exempt from
    // the №1051 discipline — destructive SQL refuses loudly in ANY
    // unclosed form. The SAME scanner the granted path meters with
    // (grants::extract_destructive_ops) runs here fail-closed on BOTH
    // query lanes; the honest CRUD mutations (INSERT/UPDATE, the
    // ADR-0194 contract) are NOT in the dictionary and stay legal.
    // The static twin is the semantic.rs irreversible-content arm
    // (query joined the db_execute/pg list). The gate sits AFTER the
    // connection resolution — the error order keeps its pins.
    let destructive = crate::grants::extract_destructive_ops(&sql);
    if !destructive.is_empty() {
        let ops: Vec<String> = destructive
            .iter()
            .map(|(op, table)| format!("{} {}", op, table))
            .collect();
        let message = crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_IRREVERSIBLE_NO_GRANT_RUNTIME,
            format!(
                "query: destructive SQL refused at runtime ({}) — the read lane executes SELECT/PRAGMA and CRUD mutations only; the destructive route is db_execute_with_grant (№390, ADR-0155); deny reason class: IRREVERSIBLE_NO_GRANT",
                ops.join(", ")
            ),
        );
        eprintln!("[IRREVERSIBLE_NO_GRANT][audit-event] {}", message);
        return Err(message);
    }

    let sql_upper = sql.trim().to_uppercase();
    if sql_upper.starts_with("SELECT") || sql_upper.starts_with("PRAGMA") {
        // SELECT/PRAGMA → List of Struct
        let mut stmt = conn
            .prepare(&sql)
            .map_err(|e| sql_err("query() SQL error", e))?;
        let col_names: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
        // ADR-0194 packages A(c)+B(i), №734: the TW SELECT loop MIRRORS
        // the VM lane (the loud-fail CONTRACT, the №523/№531 posture):
        // the cell error names the column (the db_ops.rs:773 mirror),
        // the row error propagates — the dead `Unit` lie and the silent
        // skip (`filter_map(|r| r.ok())`) are gone (№604). The paths
        // are practically unreachable (the ADR §2 probe: get_ref is
        // in-bounds by construction) — the batteries carry the
        // verification (tests/n194_query_parity.rs).
        let mut rows_iter = stmt
            .query(rusqlite::params_from_iter(params.iter()))
            .map_err(|e| sql_err("query() execution error", e))?;
        let mut results = Vec::new();
        while let Some(row) = rows_iter
            .next()
            .map_err(|e| sql_err("query() row error", e))?
        {
            let mut fields = std::collections::HashMap::new();
            for (i, col) in col_names.iter().enumerate() {
                let val: rusqlite::types::ValueRef = row
                    .get_ref(i)
                    .map_err(|e| format!("query() column {} error: {}", col, e))?;
                // №787: the loud integer precision-loss boundary — the
                // lossy integer refuses with the column named.
                let v = value_ref_to_value(val, col)?;
                fields.insert(col.clone(), v);
            }
            results.push(Value::Struct {
                type_name: "Row".to_string(),
                fields,
            });
        }
        Ok(Value::List(results))
    } else {
        // INSERT/UPDATE/DELETE/CREATE/ALTER/etc. → affected row count as String
        let affected = conn
            .execute(&sql, rusqlite::params_from_iter(params.iter()))
            .map_err(|e| sql_err("query() SQL error", e))?;
        Ok(Value::String(affected.to_string()))
    }
}

/// `db_execute(sql, params?)` — the ONE implementation for both backends
/// (№553, the №540 mechanics): the state arrives through the `DbAccess`
/// trait — the TW wraps its `Mutex<Option<Connection>>` in
/// `TwDbAccess`, the VM implements the trait on `Vm`. The two former
/// per-backend bodies were byte-identical from the statement execution
/// onward. THE AUDIT 02.10 §3.3 (position А) DIVERGENCE IS CLOSED: a
/// non-List second argument is LOUD on both lanes now ("second argument
/// must be List, got {}") — the VM lane used to treat it as no params
/// (silent `Vec::new()`), so `db_execute("UPDATE accounts SET frozen = 1
/// WHERE id = ?1", user_id)` silently executed with the placeholder
/// UNBOUND on the serve-default backend. The unified fn keeps the
/// RICHER error on each axis: the SQL-argument error carries the type
/// detail (the former TW text) and the not-open error keeps the №758
/// loud reason / named remedy (the former VM text — the TW lane gains
/// the remedy; behavior-neutral, the Err outcome is the same). Returns
/// the affected-row count as a String (ONE contract on both backends —
/// №474, issue #722). Lazy open (№409) fires on the VM lane and is a
/// no-op through the TW adapter (the TW materializes at the db
/// declaration).
pub fn db_execute(db: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    let sql = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "db_execute() expected String SQL, got {}",
                other.type_name()
            ))
        }
        None => return Err("db_execute() requires at least 1 argument (SQL string)".to_string()),
    };
    // №553: the loud non-List refusal — ONE contract on both backends
    // (the audit example: a placeholder SQL with a non-List second
    // argument must never degrade into a silent no-params execute).
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_DB_EXECUTE, args, 1)?;
    // №1149 (issue #2422, волна W-D — D3, ADR-0243 §4): the
    // unverified_provenance gate — bytes whose provenance verification
    // failed or whose label was absent do NOT reach db_execute
    // (fail-closed; the refusal rides the frozen SINK_CLEARANCE
    // semantics, no new deny word; the grant semantics untouched).
    crate::provenance::gate_unverified(NAME_DB_EXECUTE, args)?;
    // №409: the lazy open fires on the VM lane; a no-op through the TW
    // adapter.
    db.ensure_db_open();
    // №758: the loud reason is read BEFORE the &mut connection borrow.
    let loud = db.db_open_error();
    let conn = db
        .db_conn()
        .as_ref()
        .ok_or_else(|| db_not_open_error(loud, "db_execute"))?;
    // №1051 (АУД-3, gh#2192 — the external audit F-3, 04.12): the runtime
    // grant axis. DROP/DELETE/TRUNCATE/ALTER on the BARE db_execute path
    // executed verbatim once the static gate was off (the audit probe:
    // DROP TABLE executed, rc=0). The destructive-ops scanner
    // (grants::extract_destructive_ops — the same scanner the granted
    // path meters with) runs here fail-closed: the bare path has NO
    // active grant by construction — the legal destructive route is
    // db_execute_with_grant (№390, ADR-0155). The runtime twin of the
    // static [IRREVERSIBLE_NO_GRANT] («one rule, two lanes»); the №397
    // note «the bare runtime path trusts the static gate» is superseded
    // by the audit. The gate sits AFTER the connection resolution — the
    // exact per-axis error texts keep their order (the arg/params/
    // connection texts are the №553/№758 pins; the CI round-1 lesson:
    // the lib test pins the connection text for a destructive call on a
    // closed db, and nothing executed there to protect).
    let destructive = crate::grants::extract_destructive_ops(&sql);
    if !destructive.is_empty() {
        let ops: Vec<String> = destructive
            .iter()
            .map(|(op, table)| format!("{} {}", op, table))
            .collect();
        let message = crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_IRREVERSIBLE_NO_GRANT_RUNTIME,
            format!(
                "db_execute: destructive SQL refused at runtime ({}) — the grant route is db_execute_with_grant (№390, ADR-0155); deny reason class: IRREVERSIBLE_NO_GRANT",
                ops.join(", ")
            ),
        );
        eprintln!("[IRREVERSIBLE_NO_GRANT][audit-event] {}", message);
        return Err(message);
    }
    let affected = conn
        .execute(&sql, rusqlite::params_from_iter(params.iter()))
        .map_err(|e| sql_err("db_execute() SQL error", e))?;
    Ok(Value::String(affected.to_string()))
}

/// `db_execute_with_grant(g, sql, params?)` — the ONE implementation for
/// both backends (№553, the №540 mechanics): the state arrives through
/// the `DbAccess` trait (the TW rides `TwDbAccess`, the VM the `Vm`'s
/// own impl). Naryad #390 (ADR-0155 §3.3 rule 6): the granted
/// destructive-SQL action. Gates at runtime, in order: ledger state
/// (active / not-consumed / not-revoked), TTL, SCOPE coverage of the
/// SQL's destructive ops (GRANT_SCOPE_MISMATCH), then execute, then
/// consume (Once -> consumed, N(n) -> decrement, Unlimited -> audited
/// event). Non-destructive SQL under a grant executes WITHOUT
/// consumption (nothing irreversible happened) and still writes the
/// event. THE AUDIT 02.10 §3.3 (position А) DIVERGENCE IS CLOSED: a
/// non-List third argument is LOUD on both lanes now ("third argument
/// must be List, got {}") — the VM lane used to treat it as no params
/// (silent). The unified fn keeps the RICHER error on each axis: the
/// first/second-argument errors keep the `name()` prefix with the type
/// detail and the specific missing-argument texts (the former VM
/// texts), the not-open error gains the named remedy (the former TW
/// text — the VM lane gains the remedy; behavior-neutral, the Err
/// outcome is the same). The №393 journal record + the [GRANT_USE]
/// audit events ride the shared success path (the same one-process
/// ledger on both lanes).
pub fn db_execute_with_grant(db: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    // №844 (ADR-0203 §2.1, the migration 1:1 seam): the grant argument
    // accepts BOTH the opaque Value::Grant and the typed Capability view
    // (capability::grant_from_value) — existing programs keep working.
    // The historical refusal texts keep their exact wording (the №466
    // contract tests pin them verbatim).
    let handle = match args.first() {
        None => {
            return Err(format!(
                "{}() missing grant argument",
                NAME_DB_EXECUTE_WITH_GRANT
            ))
        }
        Some(v) => match crate::capability::grant_from_value(v) {
            Some(h) => h,
            None => {
                return Err(format!(
                    "{}() first argument must be a Grant, got {}",
                    NAME_DB_EXECUTE_WITH_GRANT,
                    v.type_name()
                ))
            }
        },
    };
    let sql = match args.get(1) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "{}() second argument must be String SQL, got {}",
                NAME_DB_EXECUTE_WITH_GRANT,
                other.type_name()
            ))
        }
        None => {
            return Err(format!(
                "{}() missing sql argument",
                NAME_DB_EXECUTE_WITH_GRANT
            ))
        }
    };
    // №1149 (ADR-0243 §4): the same unverified_provenance gate on the
    // grant path — the flag does not care which db_execute shape carried
    // the bytes (the SQL and the params both ride the check).
    crate::provenance::gate_unverified(NAME_DB_EXECUTE_WITH_GRANT, args)?;
    // №553: the loud non-List refusal — ONE contract on both backends.
    // №783: the refusal lives in the SSOT binder (the `[x, y]` shape named).
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_DB_EXECUTE_WITH_GRANT, args, 2)?;
    // Gate BEFORE execution: state/TTL (check_active) + scope coverage
    // of every destructive op in the statement.
    crate::grants::check_active(&handle)?;
    let ops = crate::grants::extract_destructive_ops(&sql);
    let destructive = !ops.is_empty();
    for (op, table) in &ops {
        if !crate::grants::scope_covers(&handle.scope, op, table) {
            return Err(format!(
                "GRANT_SCOPE_MISMATCH: grant {} ({}, scope '{}') does not cover {} {}",
                handle.grant_id, handle.class, handle.scope, op, table
            ));
        }
    }
    // №409: the lazy open fires on the VM lane; a no-op through the TW
    // adapter.
    db.ensure_db_open();
    let conn = db.db_conn().as_ref().ok_or_else(|| {
        format!(
            "{}() error: no database connection. Declare db {{ url: \"sqlite::memory:\" }} first.",
            NAME_DB_EXECUTE_WITH_GRANT
        )
    })?;
    let affected = conn
        .execute(&sql, rusqlite::params_from_iter(params.iter()))
        .map_err(|e| sql_err("db_execute_with_grant() SQL error", e))?;
    // Post-success consumption/audit (never on SQL failure). The TW
    // adapter's guard releases when the adapter drops at the call site —
    // nothing below touches the connection.
    if destructive {
        crate::grants::grant_use(&handle, &grant_use_note(&sql))?;
        // ── Naryad #393 (ADR-0167 §3.4): the irreversible action
        // SUCCEEDED — the journal entry is a side effect of the
        // success path itself (not a separate call the caller could
        // forget). Best-effort, loud on failure; the SQL preimage
        // never enters the journal — only its SHA-256.
        crate::ledger::record(
            LEDGER_IRREVERSIBLE_DB_EXECUTE,
            &handle.issuer,
            &handle.scope,
            &format!("{}|{}|{}", handle.grant_id, handle.scope, sql),
        );
        eprintln!(
            "[GRANT_USE] grant (scope '{}', class {}) executed {} (affected {}) — remaining {}",
            handle.scope,
            handle.class,
            sql.trim(),
            affected,
            crate::grants::state_of(&handle.grant_id)
                .map(|(_, r)| r)
                .unwrap_or(-1)
        );
    } else {
        eprintln!(
            "[GRANT_USE] grant (scope '{}') ran non-destructive SQL — no consumption",
            handle.scope
        );
    }
    Ok(Value::String(affected.to_string()))
}

/// The TW-side `DbAccess` adapter (№484): the interpreter's db state is
/// the `Mutex<Option<Connection>>` — the adapter locks it once and holds
/// the guard for the statement's duration. `ensure_db_open` is a no-op
/// (the TW materializes the connection at the db declaration — there is
/// nothing to open lazily) and `db_open_error` stays the default `None`
/// (the TW lane records no loud reason; the shared legacy text carries
/// the named remedy since the unification).
pub struct TwDbAccess<'a> {
    guard: MutexGuard<'a, Option<rusqlite::Connection>>,
}

impl<'a> TwDbAccess<'a> {
    /// Lock the TW db state (the shared "db lock error" text).
    pub fn lock(db: &'a Mutex<Option<rusqlite::Connection>>) -> Result<Self, String> {
        let guard = db.lock().map_err(|e| format!("db lock error: {}", e))?;
        Ok(TwDbAccess { guard })
    }
}

impl DbAccess for TwDbAccess<'_> {
    fn ensure_db_open(&mut self) {}
    fn db_conn(&mut self) -> &mut Option<rusqlite::Connection> {
        &mut self.guard
    }
    fn server_query_params(&self) -> Option<&HashMap<String, String>> {
        None
    }
}

/// `query_scalar(sql, params?)` — the ONE implementation for both
/// backends (№484): the state arrives through the `DbAccess` trait —
/// the TW wraps its `Mutex<Option<Connection>>` in `TwDbAccess`, the VM
/// implements the trait on `Vm`. The two former per-backend bodies were
/// byte-identical from the statement execution onward; the unification
/// keeps the RICHER error text on each axis: the SQL-argument error
/// carries the offending type name (the former TW text — the VM gains
/// the detail) and the not-open error carries the №758 loud reason /
/// the named remedy (the former VM text — the TW gains the remedy).
pub fn query_scalar(db: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    let sql = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "query_scalar() expected String SQL, got {}",
                other.type_name()
            ))
        }
        None => return Err("query_scalar() requires at least 1 argument (SQL string)".to_string()),
    };
    // Наряд №99 / №381 parity: convert_params — typed binds, no silent
    // shift (the old string binds degraded types behind sqlite affinity).
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_QUERY_SCALAR, args, 1)?;
    // №409: the lazy open fires on the VM lane; a no-op through the TW
    // adapter (the TW opens at the db declaration).
    db.ensure_db_open();
    // №758: the loud reason is read BEFORE the &mut connection borrow.
    let loud = db.db_open_error();
    let conn = db
        .db_conn()
        .as_ref()
        .ok_or_else(|| db_not_open_error(loud, "query_scalar"))?;

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| sql_err("query_scalar() SQL error", e))?;
    // №787: the lossy-integer refusal names the column — the scalar's
    // column name rides the same conversion as the row sites.
    let col0 = stmt.column_name(0).unwrap_or("scalar").to_string();
    let mut rows = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |row| {
            let v = row.get_ref(0)?;
            value_ref_to_value_rusqlite(v, &col0)
        })
        .map_err(|e| sql_err("query_scalar() execution error", e))?;

    match rows.next() {
        Some(Ok(val)) => Ok(val),
        Some(Err(e)) => match unwrap_precision_loss(&e) {
            Some(msg) => Err(msg),
            None => Err(sql_err("query_scalar() row error", e)),
        },
        None => Ok(Value::Unit),
    }
}

/// `query_row(sql, params?)` — the ONE implementation for both backends
/// (№540): the state arrives through the `DbAccess` trait — the TW wraps
/// its `Mutex<Option<Connection>>` in `TwDbAccess`, the VM implements the
/// trait on `Vm`. The two former per-backend bodies were byte-identical
/// from the argument parsing onward (the №381 typed binding already shared
/// the `convert_params` SSOT); the unification keeps the RICHER not-open
/// error on BOTH lanes (the №758 named remedy — the former VM text; the TW
/// lane gains the remedy — behavior-neutral, the Err outcome is the same).
/// Наряда-26 P1-7: executes a SELECT that returns exactly one row; a List
/// of column values (preserving column order). Params bind TYPED (the
/// №381 convert_params contract).
pub fn query_row(db: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    let sql = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "query_row() expected String SQL, got {}",
                other.type_name()
            ))
        }
        None => return Err("query_row() requires at least 1 argument (SQL string)".to_string()),
    };
    // №474 (issue #722): the typed binding via the convert_params SSOT —
    // the same contract on both lanes. Unit → Null keeps the placeholder
    // count (no positional shift); an unsupported value is a loud error
    // naming the 1-based parameter position — never a silent drop.
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_QUERY_ROW, args, 1)?;

    // №409: the lazy open fires on the VM lane; a no-op through the TW
    // adapter (the TW opens at the db declaration).
    db.ensure_db_open();
    // №758: the loud reason is read BEFORE the &mut connection borrow.
    let loud = db.db_open_error();
    let conn = db
        .db_conn()
        .as_ref()
        .ok_or_else(|| db_not_open_error(loud, "query_row"))?;

    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| sql_err("query_row() SQL error", e))?;
    let col_count = stmt.column_count();
    // №787: the lossy-integer refusal names the column — the row sites
    // carry the column names for the same conversion as query_tw.
    let col_names: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
    let mut rows = stmt
        .query_map(rusqlite::params_from_iter(params.iter()), |row| {
            let mut vals = Vec::with_capacity(col_count);
            for (i, col) in col_names.iter().enumerate() {
                let v = row.get_ref(i)?;
                vals.push(value_ref_to_value_rusqlite(v, col)?);
            }
            Ok(vals)
        })
        .map_err(|e| sql_err("query_row() execution error", e))?;

    match rows.next() {
        Some(Ok(vals)) => Ok(Value::List(vals)),
        Some(Err(e)) => match unwrap_precision_loss(&e) {
            Some(msg) => Err(msg),
            None => Err(sql_err("query_row() row error", e)),
        },
        None => Ok(Value::List(vec![])),
    }
}

/// №831 (H-2): the SQLite identifier quoting — the name goes into double
/// quotes, every `"` inside doubles (`"weird""name"`). The escaped
/// identifier cannot terminate its quoted position, so a quote-carrying
/// table/column name can no longer inject SQL text. The static gate
/// (audit.rs) is the first layer; this is the runtime second.
pub(crate) fn quote_identifier(name: &str) -> String {
    format!("\"{}\"", name.replace('"', "\"\""))
}

/// `db_insert(table, struct)` — the ONE implementation for both backends
/// (№540): the state arrives through the `DbAccess` trait — the №409 lazy
/// open fires on the VM lane and is a no-op through the TW adapter (the
/// TW materializes the connection at the db declaration). The two former
/// per-backend bodies were byte-identical from the INSERT construction
/// onward; the unification keeps the RICHER second-argument error on BOTH
/// lanes (the former TW text with the literal-shape suffix — the VM lane
/// gains the detail; behavior-neutral, an Err outcome with a fuller
/// message, the №484 richer-text discipline). Inserts the struct fields
/// as one row, returns the last-inserted rowid as a Float.
///
/// №831 (H-2): the table and column IDENTIFIERS are quoted with the
/// SQLite double-quote escaping (`"` → `""` inside `"..."`) — the
/// identifier that carries a quote character can no longer break out of
/// its position into the SQL text. The static gate (audit.rs, the
/// db_insert arm) refuses the non-literal table and the untrusted column
/// structure BEFORE the run; this runtime layer hardens the residual
/// trusted-dynamic shape. Quoting is behavior-neutral for the legal
/// identifiers (SQLite matches `"name"` case-insensitively — the office
/// forms run unchanged).
pub fn db_insert(db: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    let table = match args.first() {
        Some(Value::String(s)) => s.clone(),
        _ => {
            return Err(
                "db_insert() expects first argument to be a table name (String)".to_string(),
            )
        }
    };
    let fields = match args.get(1) {
        Some(Value::Struct { fields, .. }) => fields.clone(),
        _ => {
            return Err(
                "db_insert() expects second argument to be a Struct { field: value, ... }"
                    .to_string(),
            )
        }
    };
    // №409: the lazy open fires on the VM lane — the connection (in-memory
    // sqlite + schema DDL) materializes here, on first use; a no-op through
    // the TW adapter.
    db.ensure_db_open();
    // №758: the loud reason is read BEFORE the &mut connection borrow.
    let loud = db.db_open_error();
    let conn = db
        .db_conn()
        .as_mut()
        .ok_or_else(|| db_not_open_error(loud, "db_insert"))?;
    let col_names: Vec<String> = fields.keys().cloned().collect();
    let placeholders: Vec<String> = col_names.iter().map(|_| "?".to_string()).collect();
    // №831 (H-2): quote the identifiers — the SQLite double-quote escaping
    // (the `"` inside the name doubles); the VALUES stay parameterized (?).
    let quoted_table = quote_identifier(&table);
    let quoted_cols: Vec<String> = col_names.iter().map(|c| quote_identifier(c)).collect();
    let sql = format!(
        "INSERT INTO {} ({}) VALUES ({})",
        quoted_table,
        quoted_cols.join(", "),
        placeholders.join(", ")
    );
    let params: Vec<Box<dyn rusqlite::types::ToSql>> = fields
        .values()
        .map(|v| match v {
            Value::String(s) => Box::new(s.clone()) as Box<dyn rusqlite::types::ToSql>,
            Value::Float(f) => Box::new(*f) as Box<dyn rusqlite::types::ToSql>,
            Value::Bool(b) => Box::new(*b) as Box<dyn rusqlite::types::ToSql>,
            Value::Unit => Box::new(Option::<String>::None) as Box<dyn rusqlite::types::ToSql>,
            other => Box::new(format!("{}", other)) as Box<dyn rusqlite::types::ToSql>,
        })
        .collect();
    let param_refs: Vec<&dyn rusqlite::types::ToSql> = params.iter().map(|p| p.as_ref()).collect();
    conn.execute(&sql, param_refs.as_slice())
        .map_err(|e| sql_err("db_insert() SQL error", e))?;
    // Return last inserted rowid
    let rowid: i64 = conn
        .query_row("SELECT last_insert_rowid()", [], |row| row.get(0))
        .unwrap_or(0);
    Ok(Value::Float(rowid as f64))
}

// ─────────────────────────────────────────────────────────────────────
// The VM lane (register/bytecode backend).
//
// Verbatim transplants of the former inline vm.rs bodies. The VM state
// (the lazily-opened connection, the server query params) is reached
// through the `DbAccess` trait — the live contract that replaces the
// deleted dead `RuntimeContext` stub (№465); `Vm` implements it below
// in src/vm.rs. The №409 lazy open fires exactly where the inline
// bodies called it (every statement builtin, NOT query_param).
// ─────────────────────────────────────────────────────────────────────

/// The VM-side db contract: the lazy-open hook (№409), the live
/// connection, and the per-request server query params. Mock-testable
/// (the unit tests below drive every VM function through a mock).
pub trait DbAccess {
    /// №409: materialize the connection on first use (no-op when the
    /// connection is already open or a previous open attempt failed).
    fn ensure_db_open(&mut self);
    /// The live connection, if materialized.
    fn db_conn(&mut self) -> &mut Option<rusqlite::Connection>;
    /// The per-request server query params (`query_param`).
    fn server_query_params(&self) -> Option<&HashMap<String, String>>;
    /// №758: the LOUD reason the connection is not open (env denied /
    /// env unset / unsupported scheme) — preferred by the access sites
    /// over the legacy text so the failure is nameable, not a riddle.
    /// `None` = nothing loud recorded (the plain no-db case).
    fn db_open_error(&self) -> Option<String> {
        None
    }
}

/// №758: the not-open error for one access site — the loud stored
/// reason (when the lazy open recorded one) over the legacy text.
/// The reason is TAKEN BEFORE the connection borrow (db_conn holds
/// &mut vm) — hence the plain Option form.
fn db_not_open_error(loud: Option<String>, name: &str) -> String {
    let detail = loud.unwrap_or_else(|| {
        "no database connection. Declare db { url: \"sqlite::memory:\" } first.".to_string()
    });
    format!("{}() error: {}", name, detail)
}

/// `query_param(name)` — VM. Same parse/return shape as the TW; the
/// lookup goes through the VM's own `server_query_params` map.
pub fn query_param_vm(vm: &impl DbAccess, args: &[Value]) -> Result<Value, String> {
    query_param(args, |name| {
        vm.server_query_params()
            .and_then(|params| params.get(name))
            .cloned()
    })
}

// №540: the former `db_insert_vm` body collapsed into the suffix-free
// `db_insert` over the `DbAccess` trait (the shared section above); the
// call site passes `&mut Vm` unchanged.
/// `query_scalar(sql, params?)` — VM. TYPED param binding (the №381
/// parity fix); the connection is lazily opened (№409).
/// `query(sql, params?)` — VM. THE SQL EXECUTOR: SELECT/PRAGMA → List
/// of Struct ("Row"), everything else → the affected-row count as a
/// String (the №474 ONE contract — ADR-0194 packages A(c)+B(i), №734:
/// the mutation detect mirrors the TW byte-for-byte); the optional
/// params list binds TYPED (the №381 parity fix — the VM dropped it
/// entirely before that naryad).
/// №480/№540: this pair STAYED divergent until the ratification — the
/// success-path shapes were identical, but the error paths differed in
/// KIND (the TW silently SKIPPED an erroring row — `filter_map(r.ok())`,
/// cell errors → Unit — while the VM failed LOUDLY) and the mutation
/// result contract diverged (the TW String count vs the VM empty List).
/// ADR-0194 ACCEPTED 2026-10-20 — packages A(c)+B(i) (the landing —
/// №734): the loud-fail contract on BOTH lanes + the №474 ONE contract
/// String-count on mutations; the paths are practically unreachable
/// over embedded sqlite (the ADR §2 probe record remains the carrier).
pub fn query_vm(vm: &mut impl DbAccess, args: &[Value]) -> Result<Value, String> {
    let sql = match args.first() {
        Some(Value::String(s)) => s.clone(),
        _ => return Err("query() expected String SQL".to_string()),
    };
    // Naryad #381 parity fix: the VM dropped the optional params list
    // entirely (stmt.query([])) — any parameterized query failed with
    // "Wrong number of parameters passed to query. Got 0, needed N",
    // while the tree-walking backend binds them. The Stage 4
    // benchmark corpus (naryad #381, ADR-0141 §D5) caught the
    // divergence; both backends now share the typed convert_params.
    let params: Vec<rusqlite::types::Value> = bind_params(NAME_QUERY, args, 1)?;
    // №409: lazy db open on first use.
    vm.ensure_db_open();
    // №758: the loud reason is read BEFORE the &mut connection borrow.
    let loud = vm.db_open_error();
    let conn = vm
        .db_conn()
        .as_ref()
        .ok_or_else(|| db_not_open_error(loud, "query"))?;
    // №1055 (red-team, issue #2203): the runtime destructive-SQL gate
    // on the VM query lane — the byte-for-byte twin of the TW gate
    // above (the №474 ONE contract); the same scanner, the same
    // fail-closed posture, the same error text (modulo nothing — the
    // messages are identical so grep-level tooling matches both).
    let destructive = crate::grants::extract_destructive_ops(&sql);
    if !destructive.is_empty() {
        let ops: Vec<String> = destructive
            .iter()
            .map(|(op, table)| format!("{} {}", op, table))
            .collect();
        let message = crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_IRREVERSIBLE_NO_GRANT_RUNTIME,
            format!(
                "query: destructive SQL refused at runtime ({}) — the read lane executes SELECT/PRAGMA and CRUD mutations only; the destructive route is db_execute_with_grant (№390, ADR-0155); deny reason class: IRREVERSIBLE_NO_GRANT",
                ops.join(", ")
            ),
        );
        eprintln!("[IRREVERSIBLE_NO_GRANT][audit-event] {}", message);
        return Err(message);
    }
    // ADR-0194 packages A(c)+B(i), №734: the mutation detect MIRRORS the
    // TW byte-for-byte (`trim().to_uppercase()`; NOT SELECT/PRAGMA) —
    // the №474 ONE contract: mutations return the affected-row count as
    // a String on BOTH backends; errors ride the same `sql_err("query()
    // SQL error", e)` mapping as the TW mutation arm.
    let sql_upper = sql.trim().to_uppercase();
    if !(sql_upper.starts_with("SELECT") || sql_upper.starts_with("PRAGMA")) {
        let affected = conn
            .execute(&sql, rusqlite::params_from_iter(params.iter()))
            .map_err(|e| sql_err("query() SQL error", e))?;
        return Ok(Value::String(affected.to_string()));
    }
    let mut stmt = conn
        .prepare(&sql)
        .map_err(|e| sql_err("query() SQL error", e))?;
    let col_names: Vec<String> = stmt.column_names().map(|s| s.to_string()).collect();
    let mut rows = stmt
        .query(rusqlite::params_from_iter(params.iter()))
        .map_err(|e| sql_err("query() execution error", e))?;
    let mut results = Vec::new();
    while let Some(row) = rows.next().map_err(|e| sql_err("query() row error", e))? {
        let mut fields = std::collections::HashMap::new();
        for (i, col) in col_names.iter().enumerate() {
            let val: rusqlite::types::ValueRef = row
                .get_ref(i)
                .map_err(|e| format!("query() column {} error: {}", col, e))?;
            // №787: the loud integer precision-loss boundary — the same
            // shared conversion as the TW row loop (форма №762).
            let v = value_ref_to_value(val, col)?;
            fields.insert(col.clone(), v);
        }
        results.push(Value::Struct {
            type_name: "Row".to_string(),
            fields,
        });
    }
    Ok(Value::List(results))
}

// №540: the former `query_row_vm` body collapsed into the suffix-free
// `query_row` over the `DbAccess` trait (the shared section above); the
// call site passes `&mut Vm` unchanged.
#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::sync::Arc;

    // ── the mock VM: every VM function is driven through the trait ──

    struct MockVm {
        conn: Option<rusqlite::Connection>,
        opens: Cell<u32>,
        params: Option<HashMap<String, String>>,
    }

    impl MockVm {
        fn new() -> Self {
            MockVm {
                conn: None,
                opens: Cell::new(0),
                params: None,
            }
        }
        fn with_params(mut self, params: &[(&str, &str)]) -> Self {
            self.params = Some(
                params
                    .iter()
                    .map(|(k, v)| (k.to_string(), v.to_string()))
                    .collect(),
            );
            self
        }
    }

    impl DbAccess for MockVm {
        fn ensure_db_open(&mut self) {
            // The №409 lazy-open contract: materialize once, on first use —
            // repeated calls on an open connection are no-ops (the mock
            // mirrors the real Vm::ensure_db_open shape).
            if self.conn.is_none() {
                self.opens.set(self.opens.get() + 1);
                self.conn = Some(rusqlite::Connection::open_in_memory().unwrap());
            }
        }
        fn db_conn(&mut self) -> &mut Option<rusqlite::Connection> {
            &mut self.conn
        }
        fn server_query_params(&self) -> Option<&HashMap<String, String>> {
            self.params.as_ref()
        }
    }

    // ── the TW harness: a real Arc<Mutex<Option<Connection>>> ──

    fn tw_db() -> Arc<Mutex<Option<rusqlite::Connection>>> {
        Arc::new(Mutex::new(Some(
            rusqlite::Connection::open_in_memory().unwrap(),
        )))
    }

    fn tw_db_empty() -> Arc<Mutex<Option<rusqlite::Connection>>> {
        Arc::new(Mutex::new(None))
    }

    fn s(v: &str) -> Value {
        Value::String(v.to_string())
    }

    /// `Value` is Debug/Clone, deliberately not PartialEq — the contract
    /// assertions compare the Debug shapes (the same discipline the
    /// memory-group tests use).
    macro_rules! val_eq {
        ($a:expr, $b:expr) => {
            assert_eq!(format!("{:?}", $a), format!("{:?}", $b))
        };
        ($a:expr, $b:expr, $msg:literal) => {
            assert_eq!(format!("{:?}", $a), format!("{:?}", $b), $msg)
        };
    }

    fn table(db: &Arc<Mutex<Option<rusqlite::Connection>>>) {
        db_execute(
            &mut TwDbAccess::lock(db).unwrap(),
            &[s("CREATE TABLE t (a TEXT, b REAL)")],
        )
        .unwrap();
    }

    // ── handles(): the name set is spelled exactly once ──

    #[test]
    fn handles_covers_exactly_the_seven_db_names() {
        for name in [
            NAME_QUERY,
            NAME_QUERY_PARAM,
            NAME_QUERY_ROW,
            NAME_QUERY_SCALAR,
            NAME_DB_EXECUTE,
            NAME_DB_EXECUTE_WITH_GRANT,
            NAME_DB_INSERT,
        ] {
            assert!(handles(name), "{} must be owned by the module", name);
        }
        assert!(!handles("memorize"));
        assert!(!handles("exec"));
        assert!(!handles(""));
        assert!(!handles("db_execute_malformed"));
    }

    // ── the TW lane: exact texts and shapes, transplanted verbatim ──

    #[test]
    fn tw_query_select_returns_rows_of_structs_and_dml_returns_count() {
        let db = tw_db();
        table(&db);
        db_execute(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[s("INSERT INTO t VALUES ('x', 1.5)")],
        )
        .unwrap();
        let _ = db_insert(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[
                s("t"),
                Value::Struct {
                    type_name: "T".to_string(),
                    fields: [
                        ("a".to_string(), s("y")),
                        ("b".to_string(), Value::Float(2.0)),
                    ]
                    .into_iter()
                    .collect(),
                },
            ],
        )
        .unwrap();
        let out = query_tw(&db, &[s("SELECT a, b FROM t ORDER BY a")]).unwrap();
        match out {
            Value::List(rows) => {
                assert_eq!(rows.len(), 2);
                match &rows[0] {
                    Value::Struct { type_name, fields } => {
                        assert_eq!(type_name, "Row");
                        val_eq!(fields.get("a"), Some(&s("x")));
                        val_eq!(fields.get("b"), Some(&Value::Float(1.5)));
                    }
                    other => panic!("expected Row struct, got {}", other.type_name()),
                }
            }
            other => panic!("expected List, got {}", other.type_name()),
        }
        // №1055 (red-team, issue #2203): DELETE left the read lane — the
        // destructive dictionary refuses it (the ADR-0194 mutation
        // contract narrows to the honest CRUD: INSERT/UPDATE). The
        // affected-count shape stays pinned by the INSERT arm above and
        // the UPDATE probe below; the DELETE refusal is the same class
        // db_execute refuses at runtime.
        let cnt = query_tw(&db, &[s("UPDATE t SET b = 9.0 WHERE a = 'y'")]).unwrap();
        val_eq!(cnt, s("1"));
        let refused = query_tw(&db, &[s("DELETE FROM t WHERE a = 'y'")]).unwrap_err();
        assert!(
            refused.contains("[IRREVERSIBLE_NO_GRANT_RUNTIME]"),
            "the read lane must refuse the destructive form, got: {}",
            refused
        );
    }

    #[test]
    fn tw_query_error_texts_are_exact() {
        let db = tw_db();
        assert_eq!(
            query_tw(&db, &[]).unwrap_err(),
            "query() requires at least 1 argument (SQL string)"
        );
        assert_eq!(
            query_tw(&db, &[Value::Float(1.0)]).unwrap_err(),
            "query() expected String SQL, got Float"
        );
    }

    #[test]
    fn tw_db_execute_params_and_connection_texts_are_exact() {
        let db = tw_db_empty();
        assert_eq!(
            db_execute(&mut TwDbAccess::lock(&db).unwrap(), &[s("DELETE FROM t")]).unwrap_err(),
            "db_execute() error: no database connection. Declare db { url: \"sqlite::memory:\" } first."
        );
        let db = tw_db();
        assert_eq!(
            db_execute(&mut TwDbAccess::lock(&db).unwrap(), &[]).unwrap_err(),
            "db_execute() requires at least 1 argument (SQL string)"
        );
        assert_eq!(
            db_execute(&mut TwDbAccess::lock(&db).unwrap(), &[Value::Bool(true)]).unwrap_err(),
            "db_execute() expected String SQL, got Bool"
        );
        assert_eq!(
            db_execute(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[s("DELETE FROM t"), Value::Float(2.0)]
            )
            .unwrap_err(),
            "db_execute() argument 2 must be a List of parameters (the `[x, y]` form), got Float"
        );
        table(&db);
        let out = db_execute(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[s("INSERT INTO t VALUES ('x', 1.5)")],
        )
        .unwrap();
        val_eq!(out, s("1"));
    }

    #[test]
    fn tw_query_scalar_and_query_row_shapes() {
        let db = tw_db();
        table(&db);
        db_execute(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[s("INSERT INTO t VALUES ('a', 7.0)")],
        )
        .unwrap();
        val_eq!(
            query_scalar(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[s("SELECT b FROM t LIMIT 1")]
            )
            .unwrap(),
            Value::Float(7.0)
        );
        val_eq!(
            query_scalar(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[s("SELECT b FROM t WHERE a='zz'")]
            )
            .unwrap(),
            Value::Unit
        );
        let row = query_row(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[s("SELECT a, b FROM t LIMIT 1")],
        )
        .unwrap();
        match row {
            Value::List(vals) => val_eq!(vals, vec![s("a"), Value::Float(7.0)]),
            other => panic!("expected List row, got {}", other.type_name()),
        }
        val_eq!(
            query_row(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[s("SELECT a FROM t WHERE a='zz'")]
            )
            .unwrap(),
            Value::List(vec![])
        );
        // Typed bind (the №381 contract): Float → REAL, not text.
        let bind = query_scalar(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[s("SELECT typeof(?)"), Value::List(vec![Value::Float(3.0)])],
        )
        .unwrap();
        val_eq!(bind, s("real"));
    }

    #[test]
    fn tw_db_insert_rowid_and_error_texts() {
        let db = tw_db_empty();
        assert_eq!(
            db_insert(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[s("t"), Value::Float(1.0)]
            )
            .unwrap_err(),
            "db_insert() expects second argument to be a Struct { field: value, ... }"
        );
        let db = tw_db();
        table(&db);
        let id = db_insert(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[
                s("t"),
                Value::Struct {
                    type_name: "T".to_string(),
                    fields: [
                        ("a".to_string(), s("v")),
                        ("b".to_string(), Value::Float(1.0)),
                    ]
                    .into_iter()
                    .collect(),
                },
            ],
        )
        .unwrap();
        val_eq!(id, Value::Float(1.0));
        assert_eq!(
            db_insert(&mut TwDbAccess::lock(&db).unwrap(), &[Value::Float(1.0)]).unwrap_err(),
            "db_insert() expects first argument to be a table name (String)"
        );
    }

    #[test]
    fn tw_db_execute_with_grant_arity_type_and_scope_texts() {
        let db = tw_db();
        // №553: the unified texts — the VM `name()` form with the
        // specific missing-argument texts (the richer axis, kept on
        // both lanes; the former TW arity text is subsumed).
        assert_eq!(
            db_execute_with_grant(&mut TwDbAccess::lock(&db).unwrap(), &[s("db:delete:users")])
                .unwrap_err(),
            "db_execute_with_grant() first argument must be a Grant, got String"
        );
        assert_eq!(
            db_execute_with_grant(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[Value::Float(1.0), s("DELETE FROM t")]
            )
            .unwrap_err(),
            "db_execute_with_grant() first argument must be a Grant, got Float"
        );
        let class = crate::grants::GrantClass::parse("unlimited").unwrap();
        let handle =
            crate::grants::issue("n466-tw-unrelated:table", 3600, &class, "n466-test").unwrap();
        assert!(
            db_execute_with_grant(
                &mut TwDbAccess::lock(&db).unwrap(),
                &[Value::Grant(handle), s("DROP TABLE t")]
            )
            .unwrap_err()
            .starts_with("GRANT_SCOPE_MISMATCH:"),
            "an out-of-scope destructive statement must refuse with the stable code"
        );
    }

    #[test]
    fn tw_db_execute_with_grant_consumes_only_destructive_sql() {
        let db = tw_db();
        table(&db);
        let class = crate::grants::GrantClass::parse("once").unwrap();
        let handle = crate::grants::issue("db:delete:t:n466", 3600, &class, "n466-test").unwrap();
        // Non-destructive SQL under the grant: executes, does NOT consume.
        let out = db_execute_with_grant(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[
                Value::Grant(handle.clone()),
                s("INSERT INTO t VALUES ('a', 1.0)"),
            ],
        )
        .unwrap();
        val_eq!(out, s("1"));
        // The same Once grant still covers the destructive statement…
        let out = db_execute_with_grant(
            &mut TwDbAccess::lock(&db).unwrap(),
            &[Value::Grant(handle.clone()), s("DELETE FROM t")],
        )
        .unwrap();
        val_eq!(out, s("1"));
        // …and consumption happens exactly on the destructive success.
        let (_, remaining) = crate::grants::state_of(&handle.grant_id).unwrap();
        assert_eq!(
            remaining, 0,
            "a Once grant is consumed by the destructive use"
        );
    }

    // ── the VM lane: the trait contract and the divergent forms ──

    #[test]
    fn vm_db_execute_returns_affected_count_and_lazily_opens_once() {
        let mut vm = MockVm::new();
        let out = db_execute(&mut vm, &[s("CREATE TABLE t (a TEXT)")]).unwrap();
        val_eq!(
            out,
            s("0"),
            "the affected-row count as a String — ONE contract on both backends (№474, issue #722)"
        );
        assert_eq!(vm.opens.get(), 1, "the lazy open fires exactly once");
        let ins = db_execute(&mut vm, &[s("INSERT INTO t VALUES ('x')")]).unwrap();
        val_eq!(ins, s("1"), "one row inserted → \"1\"");
        assert_eq!(vm.opens.get(), 1, "an open connection is not re-opened");
        assert_eq!(
            db_execute(&mut vm, &[Value::Unit]).unwrap_err(),
            "db_execute() expected String SQL, got Unit"
        );
    }

    #[test]
    fn vm_missing_connection_text_is_exact() {
        struct FailedVm {
            none: Option<rusqlite::Connection>,
            loud: Option<String>,
        }
        impl DbAccess for FailedVm {
            fn ensure_db_open(&mut self) {}
            fn db_conn(&mut self) -> &mut Option<rusqlite::Connection> {
                &mut self.none
            }
            fn server_query_params(&self) -> Option<&HashMap<String, String>> {
                None
            }
            // №758: the loud reason override (when the lazy open recorded
            // one, e.g. env denied / unsupported scheme).
            fn db_open_error(&self) -> Option<String> {
                self.loud.clone()
            }
        }
        // ── the plain no-db case: the unified legacy fallback (the full
        // hint, identical for every access site) ──
        let mut failed = FailedVm {
            none: None,
            loud: None,
        };
        let legacy = "no database connection. Declare db { url: \"sqlite::memory:\" } first.";
        assert_eq!(
            query_row(&mut failed, &[s("SELECT 1")]).unwrap_err(),
            format!("query_row() error: {}", legacy)
        );
        assert_eq!(
            query_scalar(&mut failed, &[s("SELECT 1")]).unwrap_err(),
            format!("query_scalar() error: {}", legacy)
        );
        assert_eq!(
            query_vm(&mut failed, &[s("SELECT 1")]).unwrap_err(),
            format!("query() error: {}", legacy)
        );
        assert_eq!(
            db_execute(&mut failed, &[s("SELECT 1")]).unwrap_err(),
            format!("db_execute() error: {}", legacy)
        );
        // ── the №758 loud case: the stored reason REPLACES the legacy
        // text — the failure is nameable, not a riddle ──
        let mut loud = FailedVm {
            none: None,
            loud: Some(
                "unsupported DB URL scheme 'postgres://...' — the VM opens only sqlite: \
                 (sqlite::memory: or sqlite:path); use the interpreter backend \
                 (METALOGOS_SERVE_BACKEND=interpreter) for other providers"
                    .to_string(),
            ),
        };
        let err = query_row(&mut loud, &[s("SELECT 1")]).unwrap_err();
        assert!(
            err.starts_with("query_row() error: unsupported DB URL scheme"),
            "the loud reason must surface: {}",
            err
        );
        assert!(err.contains("METALOGOS_SERVE_BACKEND=interpreter"));
    }

    #[test]
    fn vm_query_row_binds_params_typed_and_rejects_unsupported_loudly() {
        let mut vm = MockVm::new();
        db_execute(&mut vm, &[s("CREATE TABLE t (a REAL)")]).unwrap();
        // The typed lane on BOTH backends now (№474, issue #722 — the
        // №381 convert_params contract): Float → REAL, not the Display
        // string "3".
        let bind = query_scalar(
            &mut vm,
            &[s("SELECT typeof(?)"), Value::List(vec![Value::Float(3.0)])],
        )
        .unwrap();
        val_eq!(bind, s("real"));
        db_execute(&mut vm, &[s("INSERT INTO t VALUES (3.0)")]).unwrap();
        // Positions do NOT shift: Unit → Null keeps the placeholder count,
        // so BOTH `?` are bound (a = 3.0 AND ? IS NULL). Under the removed
        // stringify lane the Unit was silently dropped → 2 placeholders, 1
        // parameter → InvalidParameterCount (or, with the Unit first, a
        // silently WRONG-SHAPE match — the audit's worst case).
        let row = query_row(
            &mut vm,
            &[
                s("SELECT a FROM t WHERE a = ? AND ? IS NULL"),
                Value::List(vec![Value::Float(3.0), Value::Unit]),
            ],
        )
        .unwrap();
        val_eq!(row, Value::List(vec![Value::Float(3.0)]));
        // An unsupported param value is a LOUD error naming the 1-based
        // position — never a silent filter_map drop.
        let err = query_row(
            &mut vm,
            &[
                s("SELECT a FROM t WHERE a = ?"),
                Value::List(vec![Value::List(vec![s("x")])]),
            ],
        )
        .unwrap_err();
        assert!(
            err.contains("SQL parameter $1"),
            "loud, positioned error expected, got: {}",
            err
        );
    }

    #[test]
    fn vm_query_shapes_and_error_texts() {
        let mut vm = MockVm::new();
        assert_eq!(
            query_vm(&mut vm, &[]).unwrap_err(),
            "query() expected String SQL"
        );
        db_execute(&mut vm, &[s("CREATE TABLE t (a TEXT, b REAL)")]).unwrap();
        db_execute(&mut vm, &[s("INSERT INTO t VALUES ('x', 1.5)")]).unwrap();
        let out = query_vm(&mut vm, &[s("SELECT a, b FROM t")]).unwrap();
        match out {
            Value::List(rows) => {
                assert_eq!(rows.len(), 1);
                match &rows[0] {
                    Value::Struct { type_name, fields } => {
                        assert_eq!(type_name, "Row");
                        val_eq!(fields.get("a"), Some(&s("x")));
                        val_eq!(fields.get("b"), Some(&Value::Float(1.5)));
                    }
                    other => panic!("expected Row struct, got {}", other.type_name()),
                }
            }
            other => panic!("expected List, got {}", other.type_name()),
        }
        val_eq!(
            query_scalar(&mut vm, &[s("SELECT b FROM t LIMIT 1")]).unwrap(),
            Value::Float(1.5)
        );
        assert_eq!(
            query_scalar(&mut vm, &[Value::Float(9.0)]).unwrap_err(),
            "query_scalar() expected String SQL, got Float"
        );
    }

    #[test]
    fn vm_db_insert_rowid_and_error_texts() {
        let mut vm = MockVm::new();
        db_execute(&mut vm, &[s("CREATE TABLE t (a TEXT)")]).unwrap();
        let id = db_insert(
            &mut vm,
            &[
                s("t"),
                Value::Struct {
                    type_name: "T".to_string(),
                    fields: [("a".to_string(), s("v"))].into_iter().collect(),
                },
            ],
        )
        .unwrap();
        val_eq!(id, Value::Float(1.0));
        assert_eq!(
            db_insert(&mut vm, &[s("t"), Value::Float(1.0)]).unwrap_err(),
            "db_insert() expects second argument to be a Struct { field: value, ... }",
            "№540: the unified body keeps the RICHER TW text on both lanes (the VM gains the shape suffix)"
        );
        assert_eq!(
            db_insert(&mut vm, &[Value::Float(1.0)]).unwrap_err(),
            "db_insert() expects first argument to be a table name (String)"
        );
    }

    #[test]
    fn vm_db_execute_with_grant_texts_and_scope_gate() {
        let mut vm = MockVm::new();
        assert_eq!(
            db_execute_with_grant(&mut vm, &[]).unwrap_err(),
            "db_execute_with_grant() missing grant argument"
        );
        assert_eq!(
            db_execute_with_grant(&mut vm, &[Value::Float(1.0)]).unwrap_err(),
            "db_execute_with_grant() first argument must be a Grant, got Float"
        );
        let class = crate::grants::GrantClass::parse("unlimited").unwrap();
        let handle =
            crate::grants::issue("n466-vm-unrelated:table", 3600, &class, "n466-test").unwrap();
        assert!(
            db_execute_with_grant(&mut vm, &[Value::Grant(handle), s("DROP TABLE t")])
                .unwrap_err()
                .starts_with("GRANT_SCOPE_MISMATCH:"),
            "the scope gate fires before the connection is even opened"
        );
        assert_eq!(
            vm.opens.get(),
            0,
            "the lazy open does not fire on a gate refusal"
        );
    }

    // ── the shared query_param shape ──

    #[test]
    fn query_param_shared_shape_hit_miss_and_non_string() {
        let hit = query_param(&[s("lang")], |k| {
            if k == "lang" {
                Some("ru".to_string())
            } else {
                None
            }
        })
        .unwrap();
        val_eq!(hit, s("ru"));
        let miss = query_param(&[s("nope")], |_| None).unwrap();
        val_eq!(miss, s(""));
        let non_string = query_param(&[Value::Float(1.0)], |k| {
            // the degraded EMPTY name reaches the lookup — a real map misses it
            if k.is_empty() {
                None
            } else {
                Some("x".to_string())
            }
        })
        .unwrap();
        val_eq!(
            non_string,
            s(""),
            "a non-String argument degrades to the empty name"
        );
    }

    #[test]
    fn vm_query_param_uses_its_own_map() {
        let vm = MockVm::new().with_params(&[("lang", "en")]);
        let out = query_param_vm(&vm, &[s("lang")]).unwrap();
        val_eq!(out, s("en"));
        let miss = query_param_vm(&vm, &[s("zzz")]).unwrap();
        val_eq!(miss, s(""));
    }
}
