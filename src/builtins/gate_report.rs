// ── Naryad №1126 (issue #2338, plan RSI §4.1): the gate-report — the
// typed verdict surface of a declared gate block ────────────────────
//
// `gate_report(gate, candidate_digest, parent_cert_sha256,
//               fitness_report_digest, budget_spent) -> Struct<GateReport>`
//
// The bridge between the DECLARED improvement contract (the `gate`
// block) and the promote chain: the report carries the gate's typed
// fields (the operator approve word from the promote block — the I6
// unlock vocabulary of №1125; the №1120 shadow source word; the budget
// caps) PLUS the runtime digest inputs (the digest binding — the
// №1125 contract shape: the report's candidate_digest is transported
// verbatim and the promote independently re-verifies it against the
// handle). The quality block pins the №485 majority baseline (the
// margin default 0.05 — the runtime site's own default).
//
// Fail-closed posture (the №748 discipline, the №1122/№1123/№1125
// precedent): the registry row is the LOUD shadow — the DEFAULT build
// refuses byte-identically on both lanes; with the `rsi-intercepts`
// feature the TW and the VM intercept BEFORE the row. An undeclared
// gate name refuses `[GATE_NOT_FOUND]`. The execution of the budget
// (degradation, rollback) is №1127 — this surface transports the
// declared caps, it does not enforce them.

use crate::bytecode::CompiledGateDecl;
#[cfg(any(test, feature = "rsi-intercepts"))]
use crate::interpreter::values::Value;

pub const NAME_GATE_REPORT: &str = "gate_report";

/// The typed report line — the SAME bytes on both lanes (the TW
/// declaration walk and the VM `load_program` wire path).
pub(crate) fn gate_audit_line(g: &CompiledGateDecl) -> String {
    format!(
        "[AUDIT] gate.declared: name={} target={} security={}",
        g.name,
        g.target.as_deref().unwrap_or("-"),
        g.security.as_deref().unwrap_or("-"),
    )
}

/// №1119's deferred slot closes HERE: the gate block's heldout paths
/// harvest into the seal-set (the ONE shared install — the replaceable
/// process facts slot; the holdout is written before the seal, the
/// unresolvable path refuses loudly). Both lanes call this with their
/// own compiled records — the SAME set.
pub(crate) fn install_gate_seals(gates: &[CompiledGateDecl]) -> Result<(), String> {
    let heldouts: Vec<String> = gates
        .iter()
        .filter_map(|g| g.quality.as_ref().and_then(|q| q.heldout.clone()))
        .collect();
    if heldouts.is_empty() {
        return Ok(());
    }
    crate::seal_set::install_seal_paths(&heldouts)
}

/// The DEFAULT-build fail-closed shadow row (№748) — loud on both
/// lanes, byte-identical.
pub(crate) fn builtin_gate_report_stub(
    _args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    Err(
        "gate_report: the RSI dispatch is compiled out (the `rsi-intercepts` feature \
         is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture"
            .to_string(),
    )
}

#[cfg(any(test, feature = "rsi-intercepts"))]
fn as_string(v: &Value, what: &str) -> Result<String, String> {
    match v {
        Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "gate_report: {} must be a String — got {}",
            what, other
        )),
    }
}

#[cfg(any(test, feature = "rsi-intercepts"))]
fn as_float(v: &Value, what: &str) -> Result<f64, String> {
    match v {
        Value::Float(f) => Ok(*f),
        Value::String(s) => s
            .parse()
            .map_err(|_| format!("gate_report: {} must be a number — got '{}'", what, s)),
        other => Err(format!(
            "gate_report: {} must be a number — got {}",
            what, other
        )),
    }
}

/// The shared core — ONE validation path for both lanes (the №1125
/// posture). Stateless over the DECLARED contracts: the gates ride in
/// from the lane's own store (the interpreter's declaration walk on
/// the TW; `program.gate_decls` on the VM — the SAME compiled records).
#[cfg(any(test, feature = "rsi-intercepts"))]
pub(crate) fn gate_report_core(
    gates: &[CompiledGateDecl],
    args: &[Value],
) -> Result<Value, String> {
    if args.len() != 5 {
        return Err(format!(
            "gate_report: exactly 5 arguments (gate, candidate_digest, parent_cert_sha256, fitness_report_digest, budget_spent) — got {}",
            args.len()
        ));
    }
    let name = as_string(&args[0], "the gate name")?;
    let candidate_digest = as_string(&args[1], "the candidate digest")?;
    let parent_cert = as_string(&args[2], "the parent cert digest")?;
    let fitness_digest = as_string(&args[3], "the fitness report digest")?;
    let budget_spent = as_float(&args[4], "the spent budget")?;

    let gate = gates.iter().find(|g| g.name == name).ok_or_else(|| {
        format!(
            "gate_report: gate '{}' is not declared — [GATE_NOT_FOUND] (declare the gate block first, №1126)",
            name
        )
    })?;

    // The promote facts (the I6 unlock vocabulary lives here — the
    // semantic pin already forces approve == "operator"; an absent
    // promote block carries the honest empty word and the promote
    // refuses [RSI_PROMOTE_NO_APPROVAL] downstream).
    let (approve, shadow_source, requests, min_delta) = gate
        .promote
        .as_ref()
        .map(|p| {
            (
                p.approve.clone().unwrap_or_default(),
                p.source.clone().unwrap_or_default(),
                p.requests.unwrap_or(0),
                p.min_delta.unwrap_or(0.0),
            )
        })
        .unwrap_or_default();

    let (q_metric, q_op, q_threshold, q_heldout) = gate
        .quality
        .as_ref()
        .map(|q| {
            (
                q.metric.clone(),
                q.op.clone(),
                q.threshold,
                q.heldout.clone().unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    let (r_suite, r_max_drop) = gate
        .regression
        .as_ref()
        .map(|r| (r.suite.clone(), r.max_drop))
        .unwrap_or_default();

    let (c_label, c_op, c_bound) = gate
        .cost
        .as_ref()
        .map(|c| (c.label.clone(), c.op.clone(), c.bound))
        .unwrap_or_default();

    let (b_llm_calls, b_epochs, b_wall) = gate
        .budget
        .as_ref()
        .map(|b| {
            (
                b.llm_calls.unwrap_or(0),
                b.epochs.unwrap_or(0),
                b.wall.clone().unwrap_or_default(),
            )
        })
        .unwrap_or_default();

    // №485: the majority baseline is MANDATORY on the quality gate —
    // the report pins the baseline word and the margin (the runtime
    // site's default 0.05; the declared distill_margin may sharpen it).
    Ok(crate::builtins::core::make_struct(
        "GateReport",
        vec![
            ("gate", Value::String(gate.name.clone())),
            (
                "target",
                Value::String(gate.target.clone().unwrap_or_default()),
            ),
            (
                "security",
                Value::String(gate.security.clone().unwrap_or_default()),
            ),
            ("approve", Value::String(approve)),
            ("shadow_source", Value::String(shadow_source)),
            ("requests", Value::Float(requests as f64)),
            ("min_delta", Value::Float(min_delta)),
            ("candidate_digest", Value::String(candidate_digest)),
            ("digest_bound", Value::Bool(true)),
            ("parent_cert_sha256", Value::String(parent_cert)),
            ("fitness_report_digest", Value::String(fitness_digest)),
            ("budget_spent", Value::Float(budget_spent)),
            ("quality_metric", Value::String(q_metric)),
            ("quality_op", Value::String(q_op)),
            ("quality_threshold", Value::Float(q_threshold)),
            ("quality_heldout", Value::String(q_heldout)),
            ("quality_baseline", Value::String("majority".to_string())),
            ("quality_margin", Value::Float(0.05)),
            ("regression_suite", Value::String(r_suite)),
            ("regression_max_drop", Value::Float(r_max_drop)),
            ("cost_label", Value::String(c_label)),
            ("cost_op", Value::String(c_op)),
            ("cost_bound", Value::Float(c_bound)),
            ("budget_llm_calls", Value::Float(b_llm_calls as f64)),
            ("budget_epochs", Value::Float(b_epochs as f64)),
            ("budget_wall", Value::String(b_wall)),
        ],
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n1126_stub_is_the_loud_shadow() {
        let err = builtin_gate_report_stub(&[]).unwrap_err();
        assert!(err.contains("fail-closed shadow"));
        assert!(err.contains("№748"));
    }

    #[test]
    fn n1126_core_refuses_wrong_arity() {
        let err = gate_report_core(&[], &[]).unwrap_err();
        assert!(err.contains("exactly 5 arguments"));
    }

    #[test]
    fn n1126_core_refuses_undeclared_gate() {
        let args = vec![
            Value::String("Nope".into()),
            Value::String("d".into()),
            Value::String("p".into()),
            Value::String("f".into()),
            Value::Float(0.0),
        ];
        let err = gate_report_core(&[], &args).unwrap_err();
        assert!(err.contains("[GATE_NOT_FOUND]"));
    }
}
