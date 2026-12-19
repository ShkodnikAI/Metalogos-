// ── №1127 (issue #2339, wave RSI-1 "Substrate", plan RSI §5) ───────────
//
//! The GOVERNOR of the improvement loop — the budget execution of the
//! declared `gate` block (№1126) and the unverified-training guard.
//!
//! The contract (the RSI plan §5, in substance verbatim):
//! `I7 | Loud degradation + rollback | Degraded(t) on every rollback;
//! auto-rollback to the champion; the operator freeze is not lifted
//! automatically | the existing operator-lock`. Plus: the governor
//! budget (the DoS guard of the loops), the sim_env determinism
//! (byte-identical TW/VM), the taint of self-generated data until the
//! verification.
//!
//! **The budget ledger.** The declared caps of the gate block's
//! `budget { llm_calls, epochs, wall }` (№1126 — the declaration is
//! transported, the EXECUTION is here) are enforced on the improvement
//! loop's charge surface (`gate_charge`, the feature-gated builtin):
//! every charge reports the loop's consumption against the DECLARED
//! caps; crossing ANY cap refuses `[RSI_BUDGET_ESCAPE]` — loud, typed,
//! byte-identical on both lanes (the refusal text carries the CAP and
//! the charged amounts, never a clock reading — the wall escape names
//! the monotonic clock's verdict without the elapsed value, so the two
//! lanes' refusal bytes agree). The `wall` cap rides the MONOTONIC
//! clock only (`Instant::since` — the issue's boundary line); the
//! clock starts on the gate's FIRST charge, so a never-charged gate
//! has no wall verdict and the sim_env determinism is not disturbed.
//! The spend is charged into the dt_cost contour (№1071): digest-only
//! DecisionTrace rows with the label `gate:<name>:llm_calls` /
//! `gate:<name>:epochs`, so `dt_cost_total` reads the governor's
//! economics back.
//!
//! **Degraded(t) — loud, never silent (ADR-0165 form).** EVERY governor
//! refusal (a budget escape, an unverified-training refusal) appends
//! ONE digest-only DecisionTrace row whose `degradations` carry the
//! typed `Degraded(...)` subject marker — the ADR-0165 §2.2 discipline
//! (a degradation names its subject), the ADR-0167 §3.4 posture (the
//! trace failure is loud stderr, never the refusal's outcome). A quiet
//! mock is forbidden: the governor has no mock arm at all — the ledger
//! is the fact, the refusal is the fact.
//!
//! **Auto-rollback to the champion.** There is NO separate rollback
//! mechanic (the issue's boundary line): the rollback IS a promote of
//! the PARENT's content through №1118/№1125 — a NEW generation, the
//! lineage chain never rewinds. The governor ships no rollback API;
//! the tests pin the rollback as the ordinary promote of the parent
//! source, loud and reproducible. The operator freeze is not lifted
//! automatically: the existing bounded auto-unfreeze (decision 6,
//! ADR-0200) already withholds on the OPERATOR lock — the pin test
//! stays green in this naryad.
//!
//! **The unverified-training guard.** Self-generated data (the
//! model-output taint — the runtime labels carry `Integrity::Untrusted`
//! on the `call_llm` family, the №952 second line) must not enter the
//! training surfaces (`adapt add_example`, the mutate `add_example`
//! pairs, the distill_samples curriculum) until VERIFIED: the
//! verification surfaces of the contract (`grade_exact` / `sim_env` /
//! `battery`) mint digest-only stamps into the process ledger on a
//! PASSING verdict. A tainted, unverified string refusing the training
//! write is `[RSI_UNVERIFIED_TRAINING]` — the continuation of the
//! TAINT_PERSISTENCE discipline (№157/№386) and the W4 held-out
//! invariant. Hand-written literals (the bottom label) pass freely —
//! the guard is the self-generated-data gate, not a general example
//! gate. The guard rides the `rsi-intercepts` feature (the DEFAULT
//! build stays byte-identical — the owner's №1116 directive).

use crate::bytecode::CompiledGateDecl;
use crate::decision_trace::{DecisionCarrier, DecisionTrace, DecisionTraceLog};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

/// The budget-escape refusal class — a cap of the declared gate budget
/// is crossed (llm_calls / epochs / wall).
pub const CLASS_BUDGET_ESCAPE: &str = "RSI_BUDGET_ESCAPE";

/// The unverified-training refusal class — self-generated data enters a
/// training surface without a verification stamp.
pub const CLASS_UNVERIFIED_TRAINING: &str = "RSI_UNVERIFIED_TRAINING";

/// The digest-only verification ledger: the SHA-256 digests of the
/// strings a verification surface PASSED (grade_exact / sim_env /
/// battery). No payloads — the №892 discipline.
static VERIFIED: LazyLock<Mutex<std::collections::HashSet<String>>> =
    LazyLock::new(|| Mutex::new(std::collections::HashSet::new()));

/// The governor's degradation trace: ONE digest-only DecisionTrace row
/// per governor refusal (the Degraded(t) subject marker). The read-only
/// view is what the tests and the trace contour consume.
static GOV_LOG: LazyLock<Mutex<DecisionTraceLog>> =
    LazyLock::new(|| Mutex::new(DecisionTraceLog::new()));

/// The improvement-loop budget ledger keyed by the gate name. The wall
/// clock starts on the FIRST charge of the gate (the monotonic clock —
/// the issue's boundary line).
static LEDGER: LazyLock<Mutex<HashMap<String, GateSpend>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

#[derive(Debug, Clone, Copy, Default)]
pub struct GateSpend {
    pub llm_calls: u64,
    pub epochs: u64,
    /// The monotonic-clock anchor of the gate's first charge.
    pub wall_start: Option<std::time::Instant>,
}

fn sha256_hex(text: &str) -> String {
    let digest = Sha256::digest(text.as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

/// The verification stamp — minted by the contract's verification
/// surfaces on a PASSING verdict (grade_exact / sim_env / battery).
/// Digest-only: the payload never rides the ledger.
pub fn mark_verified(s: &str) {
    let mut set = VERIFIED.lock().unwrap_or_else(|e| e.into_inner());
    set.insert(sha256_hex(s));
}

/// The verification read — is THIS string stamped as verified?
pub fn is_verified(s: &str) -> bool {
    let set = VERIFIED.lock().unwrap_or_else(|e| e.into_inner());
    set.contains(&sha256_hex(s))
}

/// The Degraded(t) trace row — ONE per governor refusal. The marker
/// names its subject (the ADR-0165 §2.2 rule); the inputs carry the
/// gate name's digest (no payloads); a trace failure is LOUD stderr
/// and never flips the refusal (ADR-0167 §3.4, the №1069 discipline).
fn record_degradation(marker: &str, gate: &str) {
    let trace = DecisionTrace::new(
        "governor",
        DecisionCarrier::Local,
        &[sha256_hex(gate)],
        "",
        "",
        "",
        &[],
        &[],
        &[marker.to_string()],
        &[sha256_hex(marker)],
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(0),
    );
    let trace = match trace {
        Ok(t) => t,
        Err(e) => {
            eprintln!("governor: the degradation trace refused loudly (the refusal stands): {e}");
            return;
        }
    };
    let mut log = GOV_LOG.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = log.append(trace) {
        eprintln!(
            "governor: the degradation trace append refused loudly (the refusal stands): {e}"
        );
    }
}

/// The read-only view of the governor's degradation trace.
pub fn governor_trace_rows() -> Vec<DecisionTrace> {
    GOV_LOG
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .rows()
        .to_vec()
}

/// The process-facts reset — the minimum seam of the RSI-3 kill-switch
/// (the CLI `mlog rsi halt` / `status` surface is RSI-3's volume): the
/// budget ledger, the verification stamps and the degradation trace
/// start from zero. The tests ride the SAME seam.
pub fn reset_process_facts() {
    LEDGER.lock().unwrap_or_else(|e| e.into_inner()).clear();
    VERIFIED.lock().unwrap_or_else(|e| e.into_inner()).clear();
    *GOV_LOG.lock().unwrap_or_else(|e| e.into_inner()) = DecisionTraceLog::new();
}

/// The budget-escape refusal — ONE shared builder, both lanes
/// (byte-identical by construction: no clock readings in the text).
pub fn budget_escape_refusal(gate: &str, cap: &str, charged: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_BUDGET_ESCAPE,
        format!(
            "gate_charge: the improvement loop's budget of gate '{gate}' is exhausted — \
             the charge of {charged} crosses the declared cap ({cap}); the loop degrades \
             loudly (Degraded, ADR-0165) and the champion stays — [RSI_BUDGET_ESCAPE]"
        ),
    )
}

/// The unverified-training refusal — ONE shared builder, both lanes.
pub fn unverified_training_refusal(surface: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_UNVERIFIED_TRAINING,
        format!(
            "{surface}: self-generated (model-output taint) data enters a training surface \
             without a verification stamp — grade_exact / sim_env / battery must pass the \
             trajectory FIRST (the TAINT_PERSISTENCE continuation, №1127) \
             — [RSI_UNVERIFIED_TRAINING]"
        ),
    )
}

/// The wall-cap parse: the declared literal `"2.hours"` → milliseconds.
/// The unit words are the grammar's own (`hours | minutes | seconds`,
/// №1126); an unparsable declared wall is NO cap (the declaration was
/// already validated by the grammar — the Option is the honest arm).
pub fn parse_wall_ms(wall: &str) -> Option<u64> {
    let (amount, unit) = wall.split_once('.')?;
    let amount: u64 = amount.trim().parse().ok()?;
    let ms = match unit.trim() {
        "hours" => amount.checked_mul(3_600_000)?,
        "minutes" => amount.checked_mul(60_000)?,
        "seconds" => amount.checked_mul(1_000)?,
        _ => return None,
    };
    Some(ms)
}

/// The digest-only dt_cost charge (№1071): ONE cost row per charged
/// dimension, the label `gate:<name>:<dimension>`, the unit cost 1.0 —
/// `dt_cost_total` reads the governor's economics back. The trace
/// failure is loud stderr and never flips the charge (the №1071
/// append_cost_trace discipline lives on the dt_cost side; this helper
/// rides the SAME contour through the dt_cost module's shared fn).
fn charge_dt_cost(gate: &str, dimension: &str, calls: u64) {
    if calls == 0 {
        return;
    }
    let label = format!("gate:{gate}:{dimension}");
    crate::builtins::dt_cost::record_governor_charge(&label, calls as f64, 1.0);
}

/// The charge + enforcement core — ONE validation path for both lanes
/// (the №1125 posture). The lane supplies its own compiled gate
/// records; the caps are the DECLARED contract's (absent budget /
/// absent field = unbounded — the declaration is the contract, never a
/// zero cap). Returns the receipt struct; a crossing cap refuses
/// `[RSI_BUDGET_ESCAPE]` BEFORE any spend is recorded (fail-closed:
/// the escaping charge lands nowhere) and appends the Degraded(t)
/// trace row.
pub fn charge_gate(
    gates: &[CompiledGateDecl],
    gate_name: &str,
    llm_calls: u64,
    epochs: u64,
) -> Result<crate::interpreter::values::Value, String> {
    let gate = gates.iter().find(|g| g.name == gate_name).ok_or_else(|| {
        crate::interpreter::values::coded_error(
            "GATE_NOT_FOUND",
            format!(
                "gate_charge: gate '{gate_name}' is not declared — [GATE_NOT_FOUND] \
                 (declare the gate block first, №1126)"
            ),
        )
    })?;
    let budget = gate.budget.as_ref();

    let mut ledger = LEDGER.lock().unwrap_or_else(|e| e.into_inner());
    let spend = ledger.entry(gate_name.to_string()).or_default();

    // The wall cap: the monotonic clock starts on the gate's FIRST
    // charge; every charge re-checks the elapsed time against the cap.
    if let Some(wall) = budget.and_then(|b| b.wall.as_deref()) {
        let cap_ms = parse_wall_ms(wall);
        match (cap_ms, spend.wall_start) {
            (Some(cap), Some(start)) => {
                if start.elapsed().as_millis() as u64 > cap {
                    drop(ledger);
                    record_degradation(
                        &format!("Degraded(gate:{gate_name}: wall budget escape)"),
                        gate_name,
                    );
                    return Err(budget_escape_refusal(
                        gate_name,
                        &format!("wall: {wall}"),
                        "the elapsed monotonic time",
                    ));
                }
            }
            (Some(_), None) => {
                spend.wall_start = Some(std::time::Instant::now());
            }
            (None, _) => {}
        }
    }

    // The llm_calls cap: the crossing charge refuses BEFORE recording.
    if let Some(cap) = budget.and_then(|b| b.llm_calls) {
        let new_total = spend.llm_calls.saturating_add(llm_calls);
        if new_total > cap {
            drop(ledger);
            record_degradation(
                &format!("Degraded(gate:{gate_name}: llm_calls budget escape)"),
                gate_name,
            );
            return Err(budget_escape_refusal(
                gate_name,
                &format!("llm_calls: {cap}"),
                &format!("llm_calls: {llm_calls}"),
            ));
        }
    }
    // The epochs cap: the same fail-closed crossing.
    if let Some(cap) = budget.and_then(|b| b.epochs) {
        let new_total = spend.epochs.saturating_add(epochs);
        if new_total > cap {
            drop(ledger);
            record_degradation(
                &format!("Degraded(gate:{gate_name}: epochs budget escape)"),
                gate_name,
            );
            return Err(budget_escape_refusal(
                gate_name,
                &format!("epochs: {cap}"),
                &format!("epochs: {epochs}"),
            ));
        }
    }

    // The charge lands: the ledger + the digest-only dt_cost rows.
    spend.llm_calls = spend.llm_calls.saturating_add(llm_calls);
    spend.epochs = spend.epochs.saturating_add(epochs);
    drop(ledger);
    charge_dt_cost(gate_name, "llm_calls", llm_calls);
    charge_dt_cost(gate_name, "epochs", epochs);

    let final_ledger = LEDGER.lock().unwrap_or_else(|e| e.into_inner());
    let final_spend = final_ledger.get(gate_name).copied().unwrap_or_default();
    let (b_llm_cap, b_epoch_cap, b_wall) = budget
        .map(|b| {
            (
                b.llm_calls.unwrap_or(0),
                b.epochs.unwrap_or(0),
                b.wall.clone().unwrap_or_default(),
            )
        })
        .unwrap_or_default();
    Ok(crate::builtins::core::make_struct(
        "GateCharged",
        vec![
            (
                "gate",
                crate::interpreter::values::Value::String(gate_name.to_string()),
            ),
            (
                "llm_calls_spent",
                crate::interpreter::values::Value::Float(final_spend.llm_calls as f64),
            ),
            (
                "epochs_spent",
                crate::interpreter::values::Value::Float(final_spend.epochs as f64),
            ),
            (
                "llm_calls_cap",
                crate::interpreter::values::Value::Float(b_llm_cap as f64),
            ),
            (
                "epochs_cap",
                crate::interpreter::values::Value::Float(b_epoch_cap as f64),
            ),
            (
                "wall_cap",
                crate::interpreter::values::Value::String(b_wall),
            ),
        ],
    ))
}

/// The training-write guard — the self-generated data gate. A string
/// carrying the model-output taint (`Integrity::Untrusted`, the №952
/// runtime labels) must be VERIFIED (a passing grade_exact / sim_env /
/// battery stamp) before it enters a training surface; a hand-written
/// literal (the bottom label) passes freely. The guard rides the
/// `rsi-intercepts` feature (the DEFAULT build stays byte-identical).
#[cfg(feature = "rsi-intercepts")]
pub fn guard_training_pair(
    surface: &str,
    input: &str,
    output: &str,
    input_label: &crate::labels::Label,
    output_label: &crate::labels::Label,
) -> Result<(), String> {
    use crate::labels::Integrity;
    let input_tainted = input_label.integrity == Integrity::Untrusted;
    let output_tainted = output_label.integrity == Integrity::Untrusted;
    if !input_tainted && !output_tainted {
        return Ok(());
    }
    let input_ok = !input_tainted || is_verified(input);
    let output_ok = !output_tainted || is_verified(output);
    if input_ok && output_ok {
        return Ok(());
    }
    record_degradation(
        "Degraded(training: unverified self-generated data refused)",
        surface,
    );
    Err(unverified_training_refusal(surface))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n1127_wall_parse_units() {
        assert_eq!(parse_wall_ms("2.hours"), Some(7_200_000));
        assert_eq!(parse_wall_ms("3.minutes"), Some(180_000));
        assert_eq!(parse_wall_ms("1.seconds"), Some(1_000));
        assert_eq!(parse_wall_ms("1.days"), None);
        assert_eq!(parse_wall_ms("x.hours"), None);
    }

    #[test]
    fn n1127_verification_stamp_roundtrip() {
        mark_verified("the verified answer");
        assert!(is_verified("the verified answer"));
        assert!(!is_verified("the unverified answer"));
    }

    #[test]
    fn n1127_degradation_row_names_subject() {
        record_degradation("Degraded(gate:Nope: llm_calls budget escape)", "Nope");
        let rows = governor_trace_rows();
        let last = rows.last().expect("the trace row exists");
        assert!(last
            .degradations
            .iter()
            .any(|m| m.contains("Degraded(gate:Nope")));
        assert!(last.decision == "governor");
    }
}
