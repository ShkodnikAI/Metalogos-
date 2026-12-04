//! AI vision classification (Наряд №1038, ADR-0232).
//!
//! The typed top-k classifier over the vision canon weights, with the
//! SAFETY half held by the language: the passport declares the confidence
//! threshold (fail-closed when undeclared), rows below it carry the
//! mandatory doubles, and the compile invariant (semantic.rs
//! `check_safety_doubles`) demands the `safety_review` wrap on the
//! classify-derived egress (`respond` family, `ws_send`, `ws_broadcast`).
//!
//! The call contract mirrors the vision_understand donor (№334):
//! mock-first (deterministic golden path), real mode refuses loudly
//! naming the weights artifact — PARKED by hardware (№294).

use crate::interpreter::values::Value;

/// The canon weights id (the same vision canon as vision_understand —
/// the classify rides the SAME weights store, the №838 1:1 holds).
pub(crate) const CLASSIFY_CANON_WEIGHTS: &str = "molmoact2";

/// `ai_vision_classify(image, model?)` — the typed top-k classification
/// (№1038, ADR-0232 §2.1). Returns
/// `List<Struct<Classification{species_id, confidence, doubles}>>`:
/// rows at confidence < the passport threshold carry a NON-EMPTY
/// `doubles` list (the alternative candidates); rows at or above carry
/// the empty list. The threshold reads THROUGH the passport key (the
/// №838 posture — one source of truth): no passport, or a passport
/// without the calibration, refuses LOUDLY (fail-closed — the program
/// cannot classify with an uncalibrated model).
pub(crate) fn builtin_ai_vision_classify(args: &[Value]) -> Result<Value, String> {
    let fn_name = "ai_vision_classify";
    if args.is_empty() || args.len() > 2 {
        return Err(format!(
            "{}: expects 1..2 arguments (image, model?), got {}",
            fn_name,
            args.len()
        ));
    }
    let image = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: image must be String, got {}",
                fn_name,
                other.type_name()
            ))
        }
    };
    let model = match args.get(1) {
        Some(Value::String(s)) => s.to_lowercase(),
        None => CLASSIFY_CANON_WEIGHTS.to_string(),
        Some(other) => {
            return Err(format!(
                "{}: model must be String, got {}",
                fn_name,
                other.type_name()
            ))
        }
    };
    let entry = crate::backends::find_by_weights_id(&model).ok_or_else(|| {
        format!(
            "{}: model '{}' has no registry record (the №333 registry is the SSOT)",
            fn_name, model
        )
    })?;
    if entry.class != crate::backends::BackendClass::VisionUnderstanding {
        return Err(format!(
            "{}: backend '{}' is class '{}', not vision-understanding",
            fn_name,
            entry.name,
            entry.class.as_str()
        ));
    }
    // №1038 (ADR-0232 §2.2): the passport read-THROUGH, fail-closed on
    // BOTH misses. The threshold is the passport's calibration fact —
    // the call cannot override it (the override would let the caller
    // silence the doubles).
    let passport = crate::model_passport::passport_for(&model).ok_or_else(|| {
        format!(
            "{}: model '{}' has no model passport (the №838 table is the SSOT) — refusing",
            fn_name, model
        )
    })?;
    let threshold = passport.confidence_threshold().ok_or_else(|| {
        format!(
            "{}: the passport for '{}' declares no confidence threshold \
             (SAFETY_DOUBLES_THRESHOLD_UNDECLARED, ADR-0232 §2.2) — classification \
             without the safety calibration is refused (fail-closed)",
            fn_name, model
        )
    })?;
    // №478: the SSOT mock predicate (№454) — explicit opt-in only; the
    // real-path refusal without weights stays loud (№294, the donor
    // posture: the loud Err IS the exhaustion form of this op).
    let mock_mode = crate::llm::mock_llm_requested();
    if !mock_mode {
        let artifact = crate::backends_weights::first_manifest_file(&model)
            .map(|f| f.path.to_string())
            .unwrap_or_else(|| "<no manifest>".to_string());
        return Err(format!(
            "{}: real backend '{}' requires its weights ({}) fetched and SHA-verified \
             first (MLOG_BACKEND_WEIGHTS_ALLOWLIST + backends::fetch_weights); real \
             inference is PARKED by hardware (№294) in this environment — no weights \
             on disk, refusing honestly (mock mode is explicit: METALOGOS_MOCK_LLM)",
            fn_name, model, artifact
        ));
    }
    // Deterministic mock: the canned top-k straddling the passport
    // threshold (both branches of the doubles rule exercised; no
    // randomness, no time). The doubles fill rule (ADR-0232 §2.1):
    // confidence < threshold ⇒ NON-EMPTY doubles.
    let rows: [(&str, f64, &[&str]); 3] = [
        ("sp_auratus", 0.91, &[]),
        ("sp_lugens", 0.62, &["sp_auratus", "sp_merula"]),
        ("sp_merula", 0.44, &["sp_lugens", "sp_auratus"]),
    ];
    let _ = &image; // the mock shape is image-independent (the golden contract)
    let items = rows
        .iter()
        .map(|(id, conf, doubles)| {
            let mut f = std::collections::HashMap::new();
            f.insert("species_id".to_string(), Value::String((*id).to_string()));
            f.insert("confidence".to_string(), Value::Float(*conf));
            let below = *conf < threshold;
            let dlist: Vec<Value> = if below {
                doubles
                    .iter()
                    .map(|d| Value::String((*d).to_string()))
                    .collect()
            } else {
                Vec::new()
            };
            if below && dlist.is_empty() {
                // Unreachable by construction (every below-threshold mock
                // row carries candidates) — the loud guard, not a silent
                // empty (the №717 posture applied to the fill rule).
                return Err(format!(
                    "{}: the mock row '{}' is below the passport threshold {:.2} \
                     but carries no doubles — the fill rule is broken",
                    fn_name, id, threshold
                ));
            }
            f.insert("doubles".to_string(), Value::List(dlist));
            Ok(Value::Struct {
                type_name: "Classification".to_string(),
                fields: f,
            })
        })
        .collect::<Result<Vec<Value>, String>>()?;
    Ok(Value::List(items))
}

/// `safety_review(payload, doubles, note)` — the typed review wrap
/// (№1038, ADR-0232 §2.3): the compile-observable carry the invariant
/// demands on classify-derived egress. `needs_review` is ALWAYS true at
/// construction — the wrap exists to mark the low-confidence egress; a
/// false marker would be the fictitious form (the №717 posture).
/// Pure: deterministic compute on in-program values.
pub(crate) fn builtin_safety_review(args: &[Value]) -> Result<Value, String> {
    let fn_name = "safety_review";
    if args.len() != 3 {
        return Err(format!(
            "{}: expects 3 arguments (payload, doubles, note), got {}",
            fn_name,
            args.len()
        ));
    }
    let doubles = match &args[1] {
        Value::List(items) => items
            .iter()
            .map(|v| match v {
                Value::String(s) => Ok(s.clone()),
                other => Err(format!(
                    "{}: doubles must be List<String>, found a {} element",
                    fn_name,
                    other.type_name()
                )),
            })
            .collect::<Result<Vec<String>, String>>()?,
        other => {
            return Err(format!(
                "{}: doubles must be List<String>, got {}",
                fn_name,
                other.type_name()
            ))
        }
    };
    let note = match &args[2] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: note must be String, got {}",
                fn_name,
                other.type_name()
            ))
        }
    };
    let mut f = std::collections::HashMap::new();
    f.insert("payload".to_string(), args[0].clone());
    f.insert(
        "doubles".to_string(),
        Value::List(doubles.into_iter().map(Value::String).collect()),
    );
    f.insert("needs_review".to_string(), Value::Bool(true));
    f.insert("note".to_string(), Value::String(note));
    Ok(Value::Struct {
        type_name: "Reviewable".to_string(),
        fields: f,
    })
}

// ── Tests (the house density: the contract pins, the fail-closed pins,
// the determinism pin) ─────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_args() -> Vec<Value> {
        vec![Value::String("photo.png".to_string())]
    }

    fn classifications(v: &Value) -> &Vec<Value> {
        match v {
            Value::List(items) => items,
            other => panic!("expected a List, got {}", other.type_name()),
        }
    }

    fn field<'a>(s: &'a Value, name: &str) -> &'a Value {
        match s {
            Value::Struct { fields, .. } => &fields[name],
            other => panic!("expected a Struct, got {}", other.type_name()),
        }
    }

    // №376 lesson: env is process-global — the mock-mode tests take the
    // shared lock, set the explicit opt-in, and RESTORE the ambient value
    // (the №334 mock-contract posture; the default = no variable = the
    // real-mode loudness contract).
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn with_mock_mode<T>(f: impl FnOnce() -> T) -> T {
        let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ambient = std::env::var("METALOGOS_MOCK_LLM").ok();
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let out = f();
        match ambient {
            Some(v) => std::env::set_var("METALOGOS_MOCK_LLM", v),
            None => std::env::remove_var("METALOGOS_MOCK_LLM"),
        }
        out
    }

    #[test]
    fn n1038_mock_topk_deterministic() {
        let (a, b) = with_mock_mode(|| {
            (
                builtin_ai_vision_classify(&mock_args()).expect("the mock runs"),
                builtin_ai_vision_classify(&mock_args()).expect("the mock runs"),
            )
        });
        // The HashMap field order is per-instance (Debug is NOT stable
        // across instances) — compare the CONTENT canonically: the rows
        // in order, each row's fields sorted by key.
        let canon = |v: &Value| {
            let mut parts = Vec::new();
            for row in classifications(v) {
                let f = |name: &str| match field(row, name) {
                    Value::String(s) => s.clone(),
                    Value::Float(f) => format!("{f}"),
                    Value::List(items) => items
                        .iter()
                        .map(|i| match i {
                            Value::String(s) => s.clone(),
                            other => format!("{other:?}"),
                        })
                        .collect::<Vec<_>>()
                        .join(","),
                    other => format!("{other:?}"),
                };
                parts.push(format!(
                    "{}|{}|{}",
                    f("species_id"),
                    f("confidence"),
                    f("doubles")
                ));
            }
            parts.join(";")
        };
        assert_eq!(canon(&a), canon(&b), "the mock is deterministic");
        let items = classifications(&a);
        assert_eq!(items.len(), 3, "the canned top-k");
        let first = field(&items[0], "species_id");
        assert!(
            matches!(first, Value::String(s) if s == "sp_auratus"),
            "the first species is the canon mock id"
        );
    }

    #[test]
    fn n1038_doubles_fill_rule_follows_the_passport_threshold() {
        // molmoact2 = Some(0.80) — the calibration map is the SSOT.
        let threshold = crate::model_passport::passport_for(CLASSIFY_CANON_WEIGHTS)
            .expect("the canon has a passport")
            .confidence_threshold()
            .expect("the canon passport is calibrated");
        assert!((threshold - 0.80).abs() < f64::EPSILON);
        let result = with_mock_mode(|| builtin_ai_vision_classify(&mock_args()).expect("ok"));
        let items = classifications(&result);
        for row in items {
            let conf = match field(row, "confidence") {
                Value::Float(f) => *f,
                other => panic!("confidence is a Float, got {}", other.type_name()),
            };
            let doubles = match field(row, "doubles") {
                Value::List(l) => l.len(),
                other => panic!("doubles is a List, got {}", other.type_name()),
            };
            if conf < threshold {
                assert!(doubles > 0, "below threshold ⇒ non-empty doubles");
            } else {
                assert_eq!(doubles, 0, "at or above threshold ⇒ empty doubles");
            }
        }
    }

    #[test]
    fn n1038_fail_closed_no_calibration() {
        // A passport WITHOUT the threshold: pick a VISION-UNDERSTANDING
        // weights id outside the calibration map (the handler checks the
        // №333 class BEFORE the passport gate — a non-vision uncalibrated
        // passport would refuse with the class error instead). The
        // threshold refusal precedes the mock gate — env-independent.
        let uncalibrated = crate::model_passport::all_passports()
            .iter()
            .find(|p| {
                p.confidence_threshold().is_none()
                    && crate::backends::find_by_weights_id(&p.identity)
                        .map(|e| e.class == crate::backends::BackendClass::VisionUnderstanding)
                        .unwrap_or(false)
            })
            .map(|p| p.identity.clone());
        if let Some(id) = uncalibrated {
            let err = builtin_ai_vision_classify(&[
                Value::String("photo.png".to_string()),
                Value::String(id.clone()),
            ])
            .expect_err("fail-closed without the calibration");
            assert!(
                err.contains("SAFETY_DOUBLES_THRESHOLD_UNDECLARED"),
                "the refusal names the posture: {err}"
            );
        }
        // A weights id OUTSIDE the №333 registry refuses as well.
        let err = builtin_ai_vision_classify(&[
            Value::String("photo.png".to_string()),
            Value::String("no-such-weights".to_string()),
        ])
        .expect_err("no registry record");
        assert!(err.contains("no registry record"), "{err}");
    }

    #[test]
    fn n1038_real_mode_refuses_loudly_donor_parity() {
        // The mock predicate is process-global — take the env lock and
        // REMOVE the opt-in for this test (restore afterwards; the №376
        // lesson: parallel tests must not race the env).
        let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let ambient = std::env::var("METALOGOS_MOCK_LLM").ok();
        std::env::remove_var("METALOGOS_MOCK_LLM");
        let out = builtin_ai_vision_classify(&mock_args()).expect_err("the real path");
        match ambient {
            Some(v) => std::env::set_var("METALOGOS_MOCK_LLM", v),
            None => std::env::remove_var("METALOGOS_MOCK_LLM"),
        }
        drop(_g);
        assert!(out.contains("PARKED by hardware"), "{out}");
    }

    #[test]
    fn n1038_arity_and_shape_refusals() {
        assert!(builtin_ai_vision_classify(&[]).is_err(), "0 args");
        assert!(
            builtin_ai_vision_classify(&[
                Value::String("a".into()),
                Value::String("m".into()),
                Value::String("x".into())
            ])
            .is_err(),
            "3 args"
        );
        assert!(
            builtin_ai_vision_classify(&[Value::Float(1.0)]).is_err(),
            "image must be String"
        );
        let err = builtin_safety_review(&[
            Value::String("payload".into()),
            Value::List(vec![Value::Float(1.0)]),
            Value::String("note".into()),
        ])
        .expect_err("doubles must be List<String>");
        assert!(err.contains("List<String>"), "{err}");
    }

    #[test]
    fn n1038_safety_review_wrap_contract() {
        let v = builtin_safety_review(&[
            Value::String("sp_lugens".to_string()),
            Value::List(vec![
                Value::String("sp_auratus".to_string()),
                Value::String("sp_merula".to_string()),
            ]),
            Value::String("needs verification".to_string()),
        ])
        .expect("the wrap builds");
        match v {
            Value::Struct { type_name, fields } => {
                assert_eq!(type_name, "Reviewable");
                assert_eq!(fields.len(), 4);
                assert!(
                    matches!(fields.get("needs_review"), Some(Value::Bool(true))),
                    "needs_review is ALWAYS true at construction"
                );
                assert!(matches!(fields.get("payload"), Some(Value::String(_))));
            }
            other => panic!("expected a Struct, got {}", other.type_name()),
        }
    }
}
