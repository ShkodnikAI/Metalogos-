// ── Naryad №1069 (DR-1 wave, P1, [std][eval][decision-trace]): the
// grader-verifiers — grade_exact / grade_rubric with the verdict written
// into the decision trace (the ADR-0210 append contour) ──
//
// The DR Tulu 2 study (R55, arXiv 2612.02821 §3.1–3.2) names TWO grader
// kinds a DR agent is verified by: the exact answer and the rubric.
// Metalogos had neither (0 spec! rows before this naryad) while the
// decision-trace contour already existed as a write-only append shape
// (DecisionTraceLog::append, the №892 ledger discipline).
//
// Contract (issue #2230):
// 1. `grade_exact(given, expected)` — a DETERMINISTIC normalized
//    comparison (case, whitespace runs, numeric equivalence "12.0"/"12");
//    no LLM on the path.
// 2. `grade_rubric(answer, rubric[])` — the rubric judge over the LLM
//    lane via the schema verdict (the call_llm_schema contour, ADR-0048):
//    a structured `{pass, score, reason}` verdict, and an UNAVAILABLE
//    provider refuses LOUDLY — never a silent false.
// 3. Both return the Struct verdict and append a DecisionTrace row
//    (decision = "grade", the verdict digest in outputs). The trace write
//    is a loud-stderr side record, NEVER the verdict's outcome: the
//    ADR-0167 §3.4 ledger discipline — a failed trace write must not flip
//    a computed grade.
//
// Honest posture: the exact grader is deterministic and the rubric one is
// a model OPINION (docs/limitations.md LIM-GR-1) — the verdict carries the
// reason and the trace carries the digests so the row can be audited and,
// later (№1072), attest-linked; the trace digests, never the raw payloads
// (the №892 privacy discipline).

use crate::decision_trace::{DecisionCarrier, DecisionTrace, DecisionTraceLog};
use crate::interpreter::Value;
use sha2::{Digest, Sha256};
use std::sync::{LazyLock, Mutex};

/// The in-process decision-trace log the graders append to. Not a parallel
/// store of decisions: the trace rides the ADR-0167 Ledger ACTION contour,
/// and this log is the shared DecisionTraceLog append shape (№892) that the
/// decision-trace-verify contour reads.
static GRADE_LOG: LazyLock<Mutex<DecisionTraceLog>> =
    LazyLock::new(|| Mutex::new(DecisionTraceLog::new()));

/// The read-only view of the grader trace rows (the verifier's input;
/// the contract tests and the decision-trace contour read through here).
pub fn grade_trace_rows() -> Vec<DecisionTrace> {
    GRADE_LOG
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

/// The verdict struct shared by both graders. `score` is 1.0/0.0 for the
/// exact grader and the model's score for the rubric one.
fn verdict_value(pass: bool, score: f64, reason: &str) -> Value {
    let mut fields = std::collections::HashMap::new();
    fields.insert("pass".to_string(), Value::Bool(pass));
    fields.insert("score".to_string(), Value::Float(score));
    fields.insert("reason".to_string(), Value::String(reason.to_string()));
    Value::Struct {
        type_name: "GradeVerdict".to_string(),
        fields,
    }
}

/// The canonical verdict JSON — the digest source for the trace row.
fn verdict_json(pass: bool, score: f64, reason: &str) -> String {
    serde_json::json!({"pass": pass, "score": score, "reason": reason}).to_string()
}

fn normalize_text(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Numeric equivalence: "12" and "12.0" and " 12 " are the same answer.
/// A value that does not parse as a number never compares numerically.
fn numeric_eq(a: &str, b: &str) -> bool {
    match (a.trim().parse::<f64>(), b.trim().parse::<f64>()) {
        (Ok(x), Ok(y)) => x == y,
        _ => false,
    }
}

/// Append the grade row to the decision trace. A failure here is LOUD
/// stderr and NEVER flips the verdict (ADR-0167 §3.4 — the ledger write
/// is a side record of the action, not its gate). The №892 duplicate rule
/// is honored: the same grade in the same second is a construction error
/// of the log, named on stderr, not a silent drop of a DIFFERENT row.
fn append_grade_trace(
    decision: &str,
    carrier: DecisionCarrier,
    inputs: &[String],
    contract_name: &str,
    model_version: &str,
    provider_version: &str,
    outputs: &[String],
) {
    let trace = DecisionTrace::new(
        decision,
        carrier,
        inputs,
        contract_name,
        model_version,
        provider_version,
        &[],
        &[],
        &[],
        outputs,
        now_secs(),
    );
    let trace = match trace {
        Ok(t) => t,
        Err(e) => {
            eprintln!("grade: the decision-trace row refused loudly (the verdict stands): {e}");
            return;
        }
    };
    let mut log = GRADE_LOG.lock().unwrap_or_else(|e| e.into_inner());
    if let Err(e) = log.append(trace) {
        eprintln!("grade: the decision-trace append refused loudly (the verdict stands): {e}");
    }
}

/// `grade_exact(given, expected)` → `{pass: Bool, score: Float, reason: String}`.
///
/// The comparison is deterministic: both sides are normalized (trim, the
/// whitespace runs collapse to one space, lowercase), and a numeric pair
/// compares by VALUE ("12.0" vs "12" passes). No LLM is consulted, so the
/// verdict is reproducible bit-for-bit for the same inputs.
///
/// ```mlog
/// verdict = grade_exact(" 12.0 ", "12")   # → {pass: true, score: 1.0, ...}
/// ```
pub(crate) fn builtin_grade_exact(args: &[Value]) -> Result<Value, String> {
    let given = expect_string_arg("grade_exact", args, 0)?;
    let expected = expect_string_arg("grade_exact", args, 1)?;
    let pass = normalize_text(&given) == normalize_text(&expected) || numeric_eq(&given, &expected);
    // №1127 (issue #2339, plan RSI §5): a PASSING exact verdict mints the
    // governor's verification stamp for the graded string — the digest-only
    // ledger (the payload never rides it). The unverified-training guard
    // (adapt add_example / mutate pairs, feature-gated) reads the stamps
    // back: a verified trajectory may enter training, an unverified
    // self-generated one refuses [RSI_UNVERIFIED_TRAINING].
    if pass {
        crate::governor::mark_verified(&given);
    }
    let reason = if pass {
        "exact match after normalization (case, whitespace, numeric value)".to_string()
    } else {
        format!(
            "no match after normalization: given {:?}, expected {:?}",
            given, expected
        )
    };
    let verdict_json_text = verdict_json(pass, if pass { 1.0 } else { 0.0 }, &reason);
    append_grade_trace(
        "grade",
        DecisionCarrier::Local,
        &[sha256_hex(&given), sha256_hex(&expected)],
        "",
        "",
        "",
        &[sha256_hex(&verdict_json_text)],
    );
    Ok(verdict_value(pass, if pass { 1.0 } else { 0.0 }, &reason))
}

const RUBRIC_SCHEMA: &str = r#"{"type":"object","properties":{"pass":{"type":"boolean"},"score":{"type":"number"},"reason":{"type":"string"}},"required":["pass","score","reason"]}"#;

/// `grade_rubric(answer, rubric[])` → `{pass: Bool, score: Float, reason: String}`.
///
/// The rubric judge runs over the LLM lane (the schema verdict contour —
/// the same SmartRouter slot and mock seam as call_llm_schema): the answer
/// and the rubric items form the judged input, the verdict must parse into
/// `{pass, score, reason}` and a provider failure is a LOUD
/// `[LLM_PROVIDER_UNAVAILABLE]` refusal — never a silent false. The trace
/// row rides the Language carrier (the model was consumed), digests only.
pub(crate) fn builtin_grade_rubric(args: &[Value]) -> Result<Value, String> {
    let answer = expect_string_arg("grade_rubric", args, 0)?;
    let rubric = match args.get(1) {
        Some(Value::List(items)) => {
            let mut items_text = Vec::with_capacity(items.len());
            for item in items {
                match item {
                    Value::String(s) => items_text.push(s.clone()),
                    other => {
                        return Err(format!(
                            "grade_rubric() expected the rubric items to be Strings, got {}",
                            other.type_name()
                        ))
                    }
                }
            }
            items_text
        }
        Some(other) => {
            return Err(format!(
                "grade_rubric() expected List as rubric, got {}",
                other.type_name()
            ))
        }
        None => return Err("grade_rubric() requires 2 arguments (answer, rubric)".to_string()),
    };
    if rubric.is_empty() {
        return Err(
            "grade_rubric(): the rubric is empty — a grade with no criteria is not a grade"
                .to_string(),
        );
    }

    let prompt = format!(
        "You are a strict grader. Judge the answer against EVERY rubric item. \
         Then output the verdict JSON object exactly in the requested schema.\n\
         RUBRIC:\n{}",
        rubric
            .iter()
            .enumerate()
            .map(|(i, r)| format!("{}. {}", i + 1, r))
            .collect::<Vec<_>>()
            .join("\n")
    );

    // The schema verdict contour (№269/№1062): the SmartRouter slot, the
    // SSOT mock seam, the retries and the loud transport refusals.
    let verdict = crate::builtins::llm_schema::builtin_call_llm_schema(&[
        Value::String(prompt),
        Value::String(answer.clone()),
        Value::String(RUBRIC_SCHEMA.to_string()),
    ])?;
    let (pass, score, reason) = verdict_fields("grade_rubric", &verdict)?;

    let model_version =
        std::env::var("METALOGOS_LLM_MODEL").unwrap_or_else(|_| "default".to_string());
    let verdict_json_text = verdict_json(pass, score, &reason);
    append_grade_trace(
        "grade",
        DecisionCarrier::Language,
        &[sha256_hex(&answer), sha256_hex(&rubric.join("\n"))],
        "grade_rubric",
        &model_version,
        "metalogos-smart-router",
        &[sha256_hex(&verdict_json_text)],
    );
    Ok(verdict_value(pass, score, &reason))
}

/// Pull `{pass, score, reason}` out of the schema verdict (the Dict
/// convention of json_to_mlog). A field of the wrong type is a LOUD
/// refusal — a grader that guesses silently would forge verdicts.
fn verdict_fields(caller: &str, verdict: &Value) -> Result<(bool, f64, String), String> {
    let fields = match verdict {
        Value::Struct { fields, .. } => fields,
        other => {
            return Err(format!(
                "{caller}(): the judge verdict must be a Struct, got {}",
                other.type_name()
            ))
        }
    };
    let pass = match fields.get("pass") {
        Some(Value::Bool(b)) => *b,
        Some(other) => {
            return Err(format!(
                "{caller}(): the verdict field pass must be Bool, got {}",
                other.type_name()
            ))
        }
        None => return Err(format!("{caller}(): the verdict misses the pass field")),
    };
    let score = match fields.get("score") {
        Some(Value::Float(f)) => *f,
        Some(other) => {
            return Err(format!(
                "{caller}(): the verdict field score must be a number, got {}",
                other.type_name()
            ))
        }
        None => return Err(format!("{caller}(): the verdict misses the score field")),
    };
    let reason = match fields.get("reason") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "{caller}(): the verdict field reason must be String, got {}",
                other.type_name()
            ))
        }
        None => return Err(format!("{caller}(): the verdict misses the reason field")),
    };
    Ok((pass, score, reason))
}

/// The String-argument seam (the call_llm family form): the missing
/// argument and the wrong type are named loudly.
fn expect_string_arg(caller: &str, args: &[Value], index: usize) -> Result<String, String> {
    match args.get(index) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Err(format!(
            "{caller}() expected String as argument {}, got {}",
            index + 1,
            other.type_name()
        )),
        None => Err(format!(
            "{caller}() is missing argument {} (it takes 2 String arguments in the documented order)",
            index + 1
        )),
    }
}
