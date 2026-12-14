// ── №1063 (MX-003, issue #2213, ADR-0235): the wave runtime builtins ──
//
// wave_plan(tickets, attempt?) -> Struct<WavePlan>
// wave_report(tickets, name?)  -> String (the Markdown wave report)
//
// The `tickets` argument is the wave document in either of its two forms —
// a JSON String (the file carrier: what `mlog wave plan <file>` reads) or a
// List of Structs (the in-language form: what a previous plan returned in
// `tickets`). Both deserialize through the ONE schema parser
// (`waves::WaveDocument::from_json_value`), so the forms cannot drift.
//
// The rows are Pure (the №316 role): the handlers write nothing — the
// escalation and the violations are VALUES the caller routes itself.

use std::collections::HashMap;

use crate::builtins::json::value_to_json;
use crate::interpreter::values::{coded_error, CODE_WAVE_CONTRACT};
use crate::interpreter::Value;
use crate::waves::{Escalation, WaveAttempt, WaveCounts, WaveDocument, WavePlan, WaveTicket};

fn doc_from_arg(builtin: &str, args: &[Value]) -> Result<WaveDocument, String> {
    match args.first() {
        Some(Value::String(text)) => WaveDocument::from_json_str(text),
        Some(Value::List(items)) => {
            let mut arr = Vec::with_capacity(items.len());
            for (i, item) in items.iter().enumerate() {
                match item {
                    Value::Struct { .. } => arr.push(value_to_json(item)?),
                    other => {
                        return Err(coded_error(
                            CODE_WAVE_CONTRACT,
                            format!(
                                "{}: ticket #{} of the List form is a Struct (the JSON String form carries the same schema) — got {}",
                                builtin,
                                i,
                                other.type_name()
                            ),
                        ));
                    }
                }
            }
            WaveDocument::from_json_value(&serde_json::Value::Array(arr))
        }
        Some(other) => Err(coded_error(
            CODE_WAVE_CONTRACT,
            format!(
                "{}: the tickets are a JSON String or a List of Structs — got {}",
                builtin,
                other.type_name()
            ),
        )),
        None => Err(coded_error(
            CODE_WAVE_CONTRACT,
            format!("{}: the tickets argument is required", builtin),
        )),
    }
}

/// The optional second argument of `wave_plan`: the attempt event.
fn attempt_from_arg(args: &[Value]) -> Result<Option<WaveAttempt>, String> {
    match args.get(1) {
        None | Some(Value::Unit) => Ok(None),
        Some(Value::String(text)) => {
            let value: serde_json::Value = serde_json::from_str(text).map_err(|e| {
                coded_error(
                    CODE_WAVE_CONTRACT,
                    format!("the attempt is not JSON: {}", e),
                )
            })?;
            WaveAttempt::from_json_value(&value).map(Some)
        }
        Some(Value::Struct { .. }) => {
            WaveAttempt::from_json_value(&value_to_json(&args[1])?).map(Some)
        }
        Some(other) => Err(coded_error(
            CODE_WAVE_CONTRACT,
            format!(
                "wave_plan: the attempt is a JSON String or a Struct {{ticket, outcome: ok|fail|resume, cost?, evidence?, max_attempts?, budget_limit?}} — got {}",
                other.type_name()
            ),
        )),
    }
}

fn string_list(items: &[String]) -> Value {
    Value::List(items.iter().map(|s| Value::String(s.clone())).collect())
}

fn ticket_value(t: &WaveTicket) -> Value {
    let fields: Vec<(&str, Value)> = vec![
        ("id", Value::String(t.id.clone())),
        ("title", Value::String(t.title.clone())),
        ("status", Value::String(t.status.as_str().to_string())),
        ("requires", string_list(&t.requires)),
        ("attempts", Value::Float(t.attempts as f64)),
        ("max_attempts", Value::Float(t.max_attempts as f64)),
        ("budget_spent", Value::Float(t.budget_spent)),
        ("budget_limit", Value::Float(t.budget_limit)),
        ("priority", Value::String(t.priority.clone())),
        ("evidence", string_list(&t.evidence)),
        ("pause_reason", Value::String(t.pause_reason.clone())),
    ];
    Value::Struct {
        type_name: "WaveTicket".to_string(),
        fields: fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    }
}

fn escalation_value(e: &Escalation) -> Value {
    let fields: Vec<(&str, Value)> = vec![
        ("ticket", Value::String(e.ticket.clone())),
        ("reason", Value::String(e.reason.clone())),
        ("attempts", Value::Float(e.attempts as f64)),
        ("max_attempts", Value::Float(e.max_attempts as f64)),
        ("budget_spent", Value::Float(e.budget_spent)),
        ("budget_limit", Value::Float(e.budget_limit)),
        ("raised_now", Value::Bool(e.raised_now)),
    ];
    Value::Struct {
        type_name: "WaveEscalation".to_string(),
        fields: fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    }
}

fn counts_value(c: &WaveCounts) -> Value {
    let fields: Vec<(&str, Value)> = vec![
        ("total", Value::Float(c.total as f64)),
        ("done", Value::Float(c.done as f64)),
        ("open", Value::Float(c.open as f64)),
        ("doing", Value::Float(c.doing as f64)),
        ("blocked", Value::Float(c.blocked as f64)),
        ("paused", Value::Float(c.paused as f64)),
    ];
    Value::Struct {
        type_name: "WaveCounts".to_string(),
        fields: fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect(),
    }
}

/// The plan as the language sees it (`Struct<WavePlan>`).
pub(crate) fn plan_value(plan: &WavePlan) -> Value {
    let mut fields: HashMap<String, Value> = HashMap::new();
    fields.insert("verdict".to_string(), Value::String(plan.verdict.clone()));
    fields.insert("ready".to_string(), string_list(&plan.ready));
    fields.insert(
        "levels".to_string(),
        Value::List(plan.levels.iter().map(|l| string_list(l)).collect()),
    );
    fields.insert(
        "blocked".to_string(),
        Value::List(
            plan.blocked
                .iter()
                .map(|b| Value::Struct {
                    type_name: "WaveBlock".to_string(),
                    fields: vec![
                        ("id".to_string(), Value::String(b.id.clone())),
                        ("waiting_for".to_string(), string_list(&b.waiting_for)),
                    ]
                    .into_iter()
                    .collect(),
                })
                .collect(),
        ),
    );
    fields.insert(
        "escalations".to_string(),
        Value::List(plan.escalations.iter().map(escalation_value).collect()),
    );
    fields.insert("edges".to_string(), string_list(&plan.edges));
    fields.insert("violations".to_string(), string_list(&plan.violations));
    fields.insert(
        "tickets".to_string(),
        Value::List(plan.tickets.iter().map(ticket_value).collect()),
    );
    fields.insert("counts".to_string(), counts_value(&plan.counts));
    Value::Struct {
        type_name: "WavePlan".to_string(),
        fields,
    }
}

/// `wave_plan(tickets, attempt?) -> Struct<WavePlan>` — plan the wave over
/// the caller's ticket document: the topological `levels` of the not-done
/// tickets (one level = the parallel-safe batch), the `ready` set a worker
/// may take now (priority order), the `blocked` tickets with their unmet
/// `requires`, the `escalations` (every paused ticket), the no-parallel
/// `edges`, the named `violations` and the updated `tickets` — the state
/// carrier: pass it to the next call. The optional attempt
/// `{ticket, outcome: ok|fail|resume, cost?, evidence?, max_attempts?,
/// budget_limit?}` is recorded FIRST: a failed attempt that reaches
/// `max_attempts` or `budget_limit` pauses the ticket and raises the
/// escalation (the anti-heroism contract — the owner's decision, not another
/// retry). The attempt's `evidence` is a STRING — one fact link or the
/// joined text of one attempt's facts; the ticket's own `evidence` stays
/// the accumulated list (the asymmetry is deliberate, ADR-0235 §2.2) —
/// the sequence form refuses `[WAVE_CONTRACT] … invalid type: sequence,
/// expected a string`. Refusals: `[WAVE_CYCLE]` (the requires cycle, the
/// path named), `[WAVE_CONTRACT]` (the closed ticket schema),
/// `[WAVE_ATTEMPT]` (a blocked, paused or done ticket; a resume that
/// changes nothing).
pub(crate) fn builtin_wave_plan(args: &[Value]) -> Result<Value, String> {
    let doc = doc_from_arg("wave_plan", args)?;
    let attempt = attempt_from_arg(args)?;
    let plan = doc.plan_with_attempt(attempt.as_ref())?;
    Ok(plan_value(&plan))
}

/// `wave_report(tickets, name?) -> String` — the wave report as Markdown:
/// the verdict, the per-ticket status table (status, attempts/ceiling,
/// budget, requires, the evidence count), the order (the levels with the
/// blocked and the paused marks), the escalations for the owner, the
/// evidence lines and the named process violations (a `done` ticket
/// without evidence; done before its requires). The second argument is the
/// wave name (the title); the same refusals as `wave_plan` apply.
pub(crate) fn builtin_wave_report(args: &[Value]) -> Result<Value, String> {
    let doc = doc_from_arg("wave_report", args)?;
    let name = match args.get(1) {
        None | Some(Value::Unit) => "wave".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(coded_error(
                CODE_WAVE_CONTRACT,
                format!(
                    "wave_report: the wave name is a String — got {}",
                    other.type_name()
                ),
            ));
        }
    };
    doc.report_markdown(&name).map(Value::String)
}
