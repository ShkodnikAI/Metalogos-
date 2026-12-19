// ── Naryad №1127 (issue #2339, wave RSI-1 "Substrate", plan RSI §5) ────
//
//! `gate_charge(gate, spend) -> Struct<GateCharged>` — the improvement
//! loop's budget charge surface: the loop reports its consumption
//! (`{ llm_calls: n, epochs: n }`) against the DECLARED gate budget
//! (№1126); the governor (src/governor.rs) enforces the caps and
//! refuses `[RSI_BUDGET_ESCAPE]` on the crossing.
//!
//! Dispatch posture (the №748 fail-closed stub shape — the №1122/
//! №1123/№1125/№1126 precedent): the TW and the VM intercept BEFORE
//! the registry stub — ONLY when the `rsi-intercepts` compile feature
//! is on; the DEFAULT build falls to the stub's loud refusal. The
//! intercept row `RsiGateCharge` rides `RSI_ROWS` (the №1116 mandatory
//! seam — no per-lane anchors).

/// The registry name (the exact row in `src/builtins/registry.rs`; the
/// intercept row `RsiGateCharge` rides `RSI_ROWS` — feature-gated).
pub const NAME_GATE_CHARGE: &str = "gate_charge";

/// The DEFAULT-build fail-closed shadow row (№748) — loud on both
/// lanes, byte-identical.
pub(crate) fn builtin_gate_charge_stub(
    _args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    Err(
        "gate_charge: the RSI dispatch is compiled out (the `rsi-intercepts` feature \
         is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture"
            .to_string(),
    )
}

/// The take-name + take-spend parse — ONE validation path for both
/// lanes. The spend struct carries the optional `llm_calls` / `epochs`
/// fields (whole non-negative numbers); an unknown field is a loud
/// refusal (the fixed-vocabulary discipline, the №1125 report-keys
/// precedent).
#[cfg(any(test, feature = "rsi-intercepts"))]
pub(crate) fn take_gate_and_spend(
    args: &[crate::interpreter::values::Value],
) -> Result<(String, u64, u64), String> {
    use crate::interpreter::values::Value;
    if args.len() != 2 {
        return Err(format!(
            "gate_charge: exactly 2 arguments (gate, spend) — got {}",
            args.len()
        ));
    }
    let gate = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "gate_charge: the gate name must be a String — got {}",
                other.type_name()
            ))
        }
    };
    let Value::Struct { fields, .. } = &args[1] else {
        return Err(format!(
            "gate_charge: the spend must be a Struct {{ llm_calls, epochs }} — got {}",
            args[1].type_name()
        ));
    };
    let mut llm_calls = 0u64;
    let mut epochs = 0u64;
    for (key, value) in fields {
        match key.as_str() {
            "llm_calls" => llm_calls = spend_number("llm_calls", value)?,
            "epochs" => epochs = spend_number("epochs", value)?,
            other => {
                return Err(format!(
                    "gate_charge: unknown spend field '{other}' — the spend carries \
                     only llm_calls and epochs (the vocabulary is fixed)"
                ))
            }
        }
    }
    Ok((gate, llm_calls, epochs))
}

#[cfg(any(test, feature = "rsi-intercepts"))]
fn spend_number(key: &str, v: &crate::interpreter::values::Value) -> Result<u64, String> {
    match v {
        crate::interpreter::values::Value::Float(f) => {
            if !f.is_finite() || *f < 0.0 || f.fract() != 0.0 {
                return Err(format!(
                    "gate_charge: spend.{key} must be a whole non-negative number — got {f}"
                ));
            }
            Ok(*f as u64)
        }
        other => Err(format!(
            "gate_charge: spend.{key} must be a number — got {}",
            other.type_name()
        )),
    }
}

/// The shared charge dispatch — ONE validation path for both lanes (the
/// №1125 posture): parse → the governor's charge core (the caps, the
/// Degraded(t) rows, the dt_cost charges).
#[cfg(feature = "rsi-intercepts")]
pub(crate) fn gate_charge_core(
    gates: &[crate::bytecode::CompiledGateDecl],
    args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    let (gate, llm_calls, epochs) = take_gate_and_spend(args)?;
    crate::governor::charge_gate(gates, &gate, llm_calls, epochs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn n1127_stub_is_the_loud_shadow() {
        let err = builtin_gate_charge_stub(&[]).unwrap_err();
        assert!(err.contains("fail-closed shadow"));
        assert!(err.contains("№748"));
    }

    #[test]
    fn n1127_core_refuses_wrong_arity() {
        let err = take_gate_and_spend(&[]).unwrap_err();
        assert!(err.contains("exactly 2 arguments"));
    }

    #[test]
    fn n1127_spend_refuses_unknown_field() {
        use crate::interpreter::values::Value;
        let mut fields = std::collections::HashMap::new();
        fields.insert("secret_sauce".to_string(), Value::Float(1.0));
        let args = vec![
            Value::String("G".into()),
            Value::Struct {
                type_name: "spend".into(),
                fields,
            },
        ];
        let err = take_gate_and_spend(&args).unwrap_err();
        assert!(err.contains("unknown spend field"));
    }

    #[test]
    fn n1127_spend_refuses_fraction() {
        use crate::interpreter::values::Value;
        let mut fields = std::collections::HashMap::new();
        fields.insert("llm_calls".to_string(), Value::Float(1.5));
        let args = vec![
            Value::String("G".into()),
            Value::Struct {
                type_name: "spend".into(),
                fields,
            },
        ];
        let err = take_gate_and_spend(&args).unwrap_err();
        assert!(err.contains("whole non-negative"));
    }
}
