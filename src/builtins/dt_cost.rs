// ── Naryad №1071 (DR-1 wave, issue #2232, P2, [std][decision-trace]
// [telemetry]): the search-call economics counter in the decision trace ──
//
// The DR Tulu 2 study (R55, arXiv 2612.02821 §6.1) names the ENVIRONMENT
// ECONOMICS as a first-class observable: the cost of the search API calls
// per unit of training — $17.52 in the simulated environment vs $4 548 on
// the live web (259.6×, R55). Metalogos traced decisions but not their
// economics: no cost fields, no cost events (src/decision_trace.rs, the
// v1 canonical form).
//
// Contract (issue #2232):
// 1. `dt_cost(label, calls, unit_cost)` — writes ONE DecisionTrace row
//    (decision = "cost") with the SHA-256 digests of (label, calls,
//    unit_cost) as inputs and the digest of the total as the output. The
//    canonical form v1 is NOT touched: cost rides as its own row — the
//    same shape every fact rides (the issue's non-BREAKING line), the
//    digests of the existing rows do not move.
// 2. `dt_cost_total(label)` — the per-session aggregate by label, read
//    from the cost contour (the accumulate side, not the trace digests —
//    the №892 privacy boundary forbids re-deriving a payload from its
//    digest, so the aggregate rides the contour's own ledger).
// 3. The write is a loud-stderr side record, NEVER the call's outcome
//    (ADR-0167 §3.4 — the grade.rs №1069 discipline): a failed trace
//    append must not flip the returned cost record.
//
// Honest posture: the unit of accounting is ARBITRARY (the acceptance
// choice) — `unit_cost` is any non-negative number in whatever unit the
// caller keeps (dollars per call, credits, tokens-per-second); the
// aggregate is per-session by construction (the process contour), the
// readout is builtin-reading, not the MCP contour (the acceptance choice,
// the issue's решение-приёмки item).

use crate::decision_trace::{DecisionCarrier, DecisionTrace, DecisionTraceLog};
use crate::interpreter::Value;
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// The in-process decision-trace log the cost counter appends to (the
/// №1069 grade.rs shape: the shared append contour, the read-only view is
/// what the decision-trace-verify contour consumes).
static COST_LOG: LazyLock<Mutex<DecisionTraceLog>> =
    LazyLock::new(|| Mutex::new(DecisionTraceLog::new()));

/// The per-session aggregate the readout reads. The trace rows carry
/// DIGESTS only (№892), so the aggregate cannot be re-derived from the
/// log — it rides its own ledger keyed by the raw label.
static COST_TOTALS: LazyLock<Mutex<HashMap<String, CostEntry>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct CostEntry {
    calls: f64,
    total: f64,
    events: usize,
}

/// The read-only view of the cost trace rows (the verifier's input; the
/// contract tests and the decision-trace contour read through here).
pub fn cost_trace_rows() -> Vec<DecisionTrace> {
    COST_LOG
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .rows()
        .to_vec()
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Append the cost row to the decision trace. A failure here is LOUD
/// stderr and NEVER flips the returned record (ADR-0167 §3.4, the №1069
/// discipline). The №892 duplicate rule is honored: the same cost event
/// in the same second is a construction error of the log, named on
/// stderr, not a silent drop of a DIFFERENT row.
fn append_cost_trace(inputs: &[String], outputs: &[String]) {
    let trace = DecisionTrace::new(
        "cost",
        DecisionCarrier::Local,
        inputs,
        "",
        "",
        "",
        &[],
        &[],
        &[],
        outputs,
        now_secs(),
    );
    let trace = match trace {
        Ok(t) => t,
        Err(e) => {
            eprintln!("dt_cost: the decision-trace row refused loudly (the record stands): {e}");
            return;
        }
    };
    let mut log = COST_LOG.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = log.append(trace) {
        eprintln!("dt_cost: the decision-trace append refused loudly (the record stands): {e}");
    }
}

/// The numeric-argument seam: the language numbers arrive as Float; a
/// whole-number requirement is checked on the VALUE, not the type.
fn expect_nonnegative_number(caller: &str, args: &[Value], index: usize) -> Result<f64, String> {
    let v = match args.get(index) {
        Some(Value::Float(f)) => *f,
        Some(other) => {
            return Err(format!(
                "{caller}() expected a number as argument {}, got {}",
                index + 1,
                other.type_name()
            ))
        }
        None => {
            return Err(format!(
                "{caller}() is missing argument {} (it takes (label, calls, unit_cost))",
                index + 1
            ))
        }
    };
    if !v.is_finite() || v < 0.0 {
        return Err(format!(
            "{caller}(): argument {} must be a finite non-negative number, got {v}",
            index + 1
        ));
    }
    Ok(v)
}

/// `dt_cost(label, calls, unit_cost)` →
/// `{label: String, calls: Float, unit_cost: Float, total: Float}`.
///
/// Writes the cost event: one DecisionTrace row (decision = "cost", the
/// Local carrier — no model is consumed) with the digests of the label,
/// the call count and the unit cost as inputs and the digest of the
/// total as the output. `calls` must be a whole number of calls — a
/// fractional call count is a loud refusal, not a rounded event. The
/// canonical trace form v1 does not change: cost rides as its own row.
///
/// ```mlog
/// rec = dt_cost("web.search", 12, 0.01)   # → {label, calls, unit_cost, total: 0.12}
/// ```
pub(crate) fn builtin_dt_cost(args: &[Value]) -> Result<Value, String> {
    let label = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "dt_cost() expected String as argument 1 (label), got {}",
                other.type_name()
            ))
        }
        None => return Err("dt_cost() is missing argument 1 (label)".to_string()),
    };
    if label.trim().is_empty() {
        return Err(
            "dt_cost(): the label is empty — a cost event names what was paid for".to_string(),
        );
    }
    let calls = expect_nonnegative_number("dt_cost", args, 1)?;
    if calls.fract() != 0.0 {
        return Err(format!(
            "dt_cost(): calls must be a whole number of calls, got {calls} — a fractional call count is not a cost event"
        ));
    }
    let unit_cost = expect_nonnegative_number("dt_cost", args, 2)?;
    let total = calls * unit_cost;

    let mut ledger = COST_TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    let entry = ledger.entry(label.clone()).or_default();
    entry.calls += calls;
    entry.total += total;
    entry.events += 1;

    append_cost_trace(
        &[
            sha256_hex(&label),
            sha256_hex(&calls.to_string()),
            sha256_hex(&unit_cost.to_string()),
        ],
        &[sha256_hex(&total.to_string())],
    );

    let mut fields = HashMap::new();
    fields.insert("label".to_string(), Value::String(label));
    fields.insert("calls".to_string(), Value::Float(calls));
    fields.insert("unit_cost".to_string(), Value::Float(unit_cost));
    fields.insert("total".to_string(), Value::Float(total));
    Ok(Value::Struct {
        type_name: "CostRecord".to_string(),
        fields,
    })
}

/// №1127 (issue #2339, plan RSI §5): the governor's digest-only charge —
/// the improvement-loop spend lands on the SAME dt_cost contour (the
/// №1071 ledger + the cost trace row), so `dt_cost_total` reads the
/// governor's economics back. The label is the governor's
/// `gate:<name>:<dimension>` form; a trace failure is loud stderr and
/// never flips the charge (the append_cost_trace discipline).
pub(crate) fn record_governor_charge(label: &str, calls: f64, unit_cost: f64) {
    let total = calls * unit_cost;
    let mut ledger = COST_TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    let entry = ledger.entry(label.to_string()).or_default();
    entry.calls += calls;
    entry.total += total;
    entry.events += 1;
    drop(ledger);
    append_cost_trace(
        &[
            sha256_hex(label),
            sha256_hex(&calls.to_string()),
            sha256_hex(&unit_cost.to_string()),
        ],
        &[sha256_hex(&total.to_string())],
    );
}

/// `dt_cost_total(label)` →
/// `{label: String, calls: Float, events: Float, total: Float}`.
///
/// The per-session aggregate by label over the cost contour: the summed
/// call count, the number of events and the summed total. A label never
/// written refuses LOUDLY — a zero total for a typo'd label would look
/// like free usage, which is exactly the lie this naryad exists to
/// prevent.
pub(crate) fn builtin_dt_cost_total(args: &[Value]) -> Result<Value, String> {
    let label = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "dt_cost_total() expected String as argument 1 (label), got {}",
                other.type_name()
            ))
        }
        None => return Err("dt_cost_total() is missing argument 1 (label)".to_string()),
    };
    let ledger = COST_TOTALS.lock().unwrap_or_else(|e| e.into_inner());
    let entry = ledger.get(&label).ok_or_else(|| {
        format!(
            "[DT_COST_UNKNOWN_LABEL] dt_cost_total(): no cost events for {:?} in this session — a total for a label never written refuses loudly",
            label
        )
    })?;
    let mut fields = HashMap::new();
    fields.insert("label".to_string(), Value::String(label));
    fields.insert("calls".to_string(), Value::Float(entry.calls));
    fields.insert("events".to_string(), Value::Float(entry.events as f64));
    fields.insert("total".to_string(), Value::Float(entry.total));
    Ok(Value::Struct {
        type_name: "CostTotal".to_string(),
        fields,
    })
}
