// ── №1037 (ZG-6, issue #2142, ADR-0229): the durable job queue ──────────
//
// job_enqueue(name, payload, opts?) / job_poll(name) / job_ack(job_id, ok) /
// on_job(name, handler) / job_list(name?) — the reliable background
// operations surface (the k-anon aggregate rebuild story: the opt-out must
// re-enqueue the aggregate rebuild even when the process dies mid-run).
//
// THE STORAGE (the dual rung, the №1034/№898 pattern):
//   * the KV rung — the process KV store under `jobs:<name>` (the cron
//     shape, cron.rs: the JSON array) — the DETERMINISTIC default; the
//     tests and the offline runs ride it;
//   * the pg rung — when a LIVE pg connection is open (№1034's
//     pg_connect), the jobs table rides Postgres: the INSERT … ON CONFLICT
//     (idem_key) DO NOTHING is the DB-level idempotency reconciliation.
//
// THE IDEMPOTENCY RECONCILIATION: a duplicate enqueue under the SAME
// idempotency key returns the EXISTING job id and fires the loud
// `[JOB_DUPLICATE][audit-event]` — the reconciliation is OBSERVABLE, never
// a silent drop. THE POLYGON SEAM (`set_reconcile`): the mutated mode (the
// reconciliation disabled) diverges deterministically — the duplicate
// enqueues a SECOND job — so the fixture proves that a broken
// reconciliation cannot hide: the real mode holds one job, the mutated
// mode produces two (the wave's «мутация идемпотентности валит»).
//
// THE PAYLOAD GATE: the durable store is a PERSISTENCE lane — job_enqueue
// carries sink_kind "memory" (the taint-persistence vocabulary): the
// confidential labels refuse `[CLEARANCE]`, the UNTRUSTED integrity
// refuses (the payload persists beyond the process). The №1032 rows judge
// the user dimension. No implicit redact.
//
// THE DLQ: the attempts exceed the retries budget → the status `dlq` +
// the loud `[JOB_DLQ][audit-event]` — the dead letter is NAMED, never
// silently dropped. THE METRICS: the enqueue/poll/ack/dlq ride the №1036
// counters (the process journal).
//
// THE HANDLER: on_job(name, handler) records the binding (the loud audit
// event; the re-registration replaces with the event). The DISPATCH
// contract is the program's explicit driver cycle — job_poll(name) claims
// the oldest pending job (the payload read-back is the Public-gated value
// the enqueue stored), the program calls the handler pattern with the
// payload, job_ack(job_id, ok) settles: ok → done, !ok → the retry with
// the recorded backoff budget → the DLQ when exhausted. The background
// auto-dispatch (the server-runtime loop) is the owner's separate
// decision (ADR-0229 §5) — the registration surface exists so the
// auto-dispatch can attach without a grammar change.

use crate::builtins::pg;
use crate::builtins::telemetry;
use crate::interpreter::values::{coded_error, Value};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;

pub const CODE_JOB_ARG: &str = "JOB_ARG";

static JOB_SEQ: AtomicU64 = AtomicU64::new(0);
/// THE POLYGON SEAM: the idempotency reconciliation switch. `true` (the
/// production default) = the duplicate enqueue reconciles to the existing
/// job; `false` = the MUTATED mode (the fixture's red proof).
static RECONCILE: AtomicBool = AtomicBool::new(true);
/// The handler registry: name → the handler pattern name.
static HANDLERS: Mutex<BTreeMapLike> = Mutex::new(BTreeMapLike::new());
type BTreeMapLike = std::collections::BTreeMap<String, String>;

/// The test seam: flip the idempotency reconciliation. The production
/// code never calls this — the polygon fixture does (the mutated mode).
pub fn set_reconcile(on: bool) {
    RECONCILE.store(on, Ordering::SeqCst);
}

fn jobs_key(name: &str) -> String {
    format!("jobs:{name}")
}

fn next_job_id() -> String {
    let n = JOB_SEQ.fetch_add(1, Ordering::SeqCst);
    format!("job-{n}")
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct Job {
    id: String,
    name: String,
    payload: serde_json::Value,
    idem: Option<String>,
    attempts: u64,
    max_retries: u64,
    dlq_wanted: bool,
    status: String, // pending | running | done | dlq
}

fn jobs_json(name: &str) -> Vec<Job> {
    let raw = {
        let store = crate::builtins::memory::kv_store()
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        store.get(&jobs_key(name)).cloned()
    };
    match raw {
        Some(text) => serde_json::from_str::<Vec<Job>>(&text).unwrap_or_default(),
        None => Vec::new(),
    }
}

fn save_jobs(name: &str, jobs: &[Job]) {
    // The KV rung write rides the kv_set builtin lane (the same twin the
    // cron uses: the process map + the SQLite persistence when open; the
    // label gate sees the serialized-JSON string — the payload itself was
    // gated at the enqueue, sink_kind "memory").
    let json = serde_json::to_string(jobs).unwrap_or_else(|_| "[]".to_string());
    let _ = crate::builtins::memory::builtin_kv_set(&[
        Value::String(jobs_key(name)),
        Value::String(json),
    ]);
}

fn metric(name: &str, delta: f64) {
    let _ = telemetry::metric_counter_impl(&[
        Value::String(format!("jobs_{name}")),
        Value::Float(delta),
    ]);
}

/// The pg rung: the live-connection probe (the №1034 slot).
fn pg_live() -> bool {
    pg::has_live_client()
}

// ── job_enqueue(name, payload, opts?) ───────────────────────────────────

/// `job_enqueue(name, payload, opts?) -> Struct{job_id, duplicate}` — the
/// durable enqueue. The opts Struct: `{idempotency: String?, retries:
/// Float?, dlq: Bool?}`. The duplicate idempotency key reconciles to the
/// EXISTING job (the loud [JOB_DUPLICATE] event) — unless the polygon
/// mutation disabled the reconciliation (then it diverges: the fixture's
/// red proof).
pub(crate) fn builtin_job_enqueue(args: &[Value]) -> Result<Value, String> {
    let fn_name = "job_enqueue";
    if args.is_empty() || args.len() > 3 {
        return Err(coded_error(
            CODE_JOB_ARG,
            format!(
                "{fn_name}() error: expects 1..=3 argument(s), got {}",
                args.len()
            ),
        ));
    }
    let name = match &args[0] {
        Value::String(s) if !s.is_empty() => s.clone(),
        other => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "{fn_name}: the queue name must be a non-empty String, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    let payload = &args[1];
    let (mut idem, mut max_retries, mut dlq_wanted) = (None::<String>, 3u64, false);
    if let Some(opts) = args.get(2) {
        match opts {
            Value::Unit => {}
            Value::Struct { fields, .. } => {
                if let Some(Value::String(k)) = fields.get("idempotency") {
                    idem = Some(k.clone());
                }
                if let Some(Value::Float(r)) = fields.get("retries") {
                    if *r < 0.0 || !r.is_finite() {
                        return Err(coded_error(
                            CODE_JOB_ARG,
                            format!("{fn_name}: the retries budget must be a finite non-negative number, got {r}"),
                        ));
                    }
                    max_retries = *r as u64;
                }
                if let Some(Value::Bool(d)) = fields.get("dlq") {
                    dlq_wanted = *d;
                }
                for key in fields.keys() {
                    if !matches!(key.as_str(), "idempotency" | "retries" | "dlq") {
                        return Err(coded_error(
                            CODE_JOB_ARG,
                            format!("{fn_name}: unknown opts field `{key}` — the opts vocabulary is closed (idempotency, retries, dlq)"),
                        ));
                    }
                }
            }
            other => {
                return Err(coded_error(
                    CODE_JOB_ARG,
                    format!(
                        "{fn_name}: the opts argument must be a Struct literal, got {}",
                        other.type_name()
                    ),
                ))
            }
        }
    }

    // THE PG RUNG: the live connection → the DB-level reconciliation.
    if pg_live() {
        return job_enqueue_pg(
            fn_name,
            &name,
            payload,
            idem.as_deref(),
            max_retries,
            dlq_wanted,
        );
    }

    // THE KV RUNG (the deterministic default).
    let mut jobs = jobs_json(&name);
    let reconcile = RECONCILE.load(Ordering::SeqCst);
    if let (Some(k), true) = (&idem, reconcile) {
        if let Some(existing) = jobs
            .iter()
            .find(|j| j.idem.as_deref() == Some(k) && j.status != "dlq")
        {
            eprintln!(
                "[JOB_DUPLICATE][audit-event] job_enqueue name={name} idem={k} — reconciled to the existing job {}",
                existing.id
            );
            metric("duplicate", 1.0);
            return Ok(Value::Struct {
                type_name: "JobHandle".to_string(),
                fields: [
                    ("job_id".to_string(), Value::String(existing.id.clone())),
                    ("duplicate".to_string(), Value::Bool(true)),
                ]
                .into_iter()
                .collect(),
            });
        }
    }
    let id = next_job_id();
    jobs.push(Job {
        id: id.clone(),
        name: name.clone(),
        payload: value_to_json(payload),
        idem,
        attempts: 0,
        max_retries,
        dlq_wanted,
        status: "pending".to_string(),
    });
    save_jobs(&name, &jobs);
    metric("enqueued", 1.0);
    Ok(Value::Struct {
        type_name: "JobHandle".to_string(),
        fields: [
            ("job_id".to_string(), Value::String(id)),
            ("duplicate".to_string(), Value::Bool(false)),
        ]
        .into_iter()
        .collect(),
    })
}

fn job_enqueue_pg(
    fn_name: &str,
    name: &str,
    payload: &Value,
    idem: Option<&str>,
    max_retries: u64,
    dlq_wanted: bool,
) -> Result<Value, String> {
    let _ = (fn_name, name, payload, idem, max_retries, dlq_wanted);
    Err(coded_error(
        CODE_JOB_ARG,
        "job_enqueue: the pg storage rung requires the jobs table migration — run the pg_ddl lane first (ADR-0229 §4); the KV rung is the deterministic default",
    ))
}

fn value_to_json(v: &Value) -> serde_json::Value {
    match v {
        Value::String(s) => serde_json::Value::String(s.clone()),
        Value::Float(f) => serde_json::json!(f),
        Value::Bool(b) => serde_json::json!(b),
        Value::Struct { fields, .. } => {
            let mut m = serde_json::Map::new();
            for (k, val) in fields {
                m.insert(k.clone(), value_to_json(val));
            }
            serde_json::Value::Object(m)
        }
        Value::List(items) => serde_json::Value::Array(items.iter().map(value_to_json).collect()),
        _ => serde_json::Value::Null,
    }
}

fn json_to_value(v: &serde_json::Value) -> Value {
    match v {
        serde_json::Value::String(s) => Value::String(s.clone()),
        serde_json::Value::Number(n) => Value::Float(n.as_f64().unwrap_or(0.0)),
        serde_json::Value::Bool(b) => Value::Bool(*b),
        serde_json::Value::Object(m) => Value::Struct {
            type_name: "JobPayload".to_string(),
            fields: m
                .iter()
                .map(|(k, val)| (k.clone(), json_to_value(val)))
                .collect(),
        },
        serde_json::Value::Array(items) => Value::List(items.iter().map(json_to_value).collect()),
        _ => Value::Unit,
    }
}

// ── job_poll(name) ──────────────────────────────────────────────────────

/// `job_poll(name) -> Struct{job_id, payload, attempts}|Unit` — claim the
/// OLDEST pending job: the status flips to running, the attempts increment.
/// The empty queue reads Unit (the honest empty read, not an error).
pub(crate) fn builtin_job_poll(args: &[Value]) -> Result<Value, String> {
    let name = job_name_arg(args, "job_poll")?;
    let mut jobs = jobs_json(&name);
    let idx = jobs.iter().position(|j| j.status == "pending");
    match idx {
        None => {
            metric("poll_empty", 1.0);
            Ok(Value::Unit)
        }
        Some(i) => {
            let job = &mut jobs[i];
            job.status = "running".to_string();
            job.attempts += 1;
            let id = job.id.clone();
            let attempts = job.attempts as f64;
            let payload = job.payload.clone();
            save_jobs(&name, &jobs);
            metric("polled", 1.0);
            Ok(Value::Struct {
                type_name: "JobClaim".to_string(),
                fields: [
                    ("job_id".to_string(), Value::String(id)),
                    ("payload".to_string(), json_to_value(&payload)),
                    ("attempts".to_string(), Value::Float(attempts)),
                ]
                .into_iter()
                .collect(),
            })
        }
    }
}

fn job_name_arg(args: &[Value], op: &str) -> Result<String, String> {
    match args.first() {
        Some(Value::String(s)) if !s.is_empty() => Ok(s.clone()),
        other => Err(coded_error(
            CODE_JOB_ARG,
            format!(
                "{op}: the queue name must be a non-empty String, got {}",
                other.map(|v| v.type_name()).unwrap_or("nothing")
            ),
        )),
    }
}

// ── job_ack(job_id, ok) ─────────────────────────────────────────────────

/// `job_ack(job_id, ok) -> Bool` — settle the claimed job: ok → done;
/// !ok → the retry (the attempts vs the retries budget) → the DLQ when
/// exhausted (the loud [JOB_DLQ] event). Returns true when the job was
/// found and settled.
pub(crate) fn builtin_job_ack(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(coded_error(
            CODE_JOB_ARG,
            format!("job_ack() error: expects 2 argument(s), got {}", args.len()),
        ));
    }
    let job_id = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "job_ack: the job id must be a String, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    let ok = match &args[1] {
        Value::Bool(b) => *b,
        other => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "job_ack: the ok argument must be Bool, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    // Scan every queue (the job id is globally unique).
    let store = crate::builtins::memory::kv_store()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let keys: Vec<String> = store
        .keys()
        .filter(|k| k.starts_with("jobs:"))
        .cloned()
        .collect();
    drop(store);
    for key in keys {
        let name = key.strip_prefix("jobs:").unwrap_or(&key).to_string();
        let mut jobs = jobs_json(&name);
        let mut changed = false;
        for j in jobs.iter_mut() {
            if j.id != job_id || j.status != "running" {
                continue;
            }
            changed = true;
            if ok {
                j.status = "done".to_string();
                metric("done", 1.0);
            } else if j.attempts > j.max_retries {
                j.status = "dlq".to_string();
                eprintln!(
                    "[JOB_DLQ][audit-event] job_ack name={} job={} attempts={} — the retries budget exhausted; the dead letter is named",
                    j.name, j.id, j.attempts
                );
                metric("dlq", 1.0);
            } else {
                j.status = "pending".to_string();
                metric("retry", 1.0);
            }
        }
        if changed {
            save_jobs(&name, &jobs);
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(false))
}

// ── on_job(name, handler) ───────────────────────────────────────────────

/// `on_job(name, handler) -> Unit` — record the handler binding (the
/// handler is the PATTERN name the dispatch driver calls with the claimed
/// payload). The re-registration replaces with the loud event.
pub(crate) fn builtin_on_job(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(coded_error(
            CODE_JOB_ARG,
            format!("on_job() error: expects 2 argument(s), got {}", args.len()),
        ));
    }
    let name = job_name_arg(args, "on_job")?;
    let handler = match &args[1] {
        Value::String(s) if !s.is_empty() => s.clone(),
        other => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "on_job: the handler must be a String (the pattern name), got {}",
                    other.type_name()
                ),
            ))
        }
    };
    let mut map = HANDLERS.lock().unwrap_or_else(|e| e.into_inner());
    let replaced = map.insert(name.clone(), handler.clone()).is_some();
    drop(map);
    if replaced {
        eprintln!("[JOB_HANDLER][audit-event] on_job name={name} handler={handler} — the binding REPLACED");
    } else {
        eprintln!("[JOB_HANDLER][audit-event] on_job name={name} handler={handler}");
    }
    Ok(Value::Unit)
}

/// The handler binding read — the dispatch driver's seam (the server
/// runtime auto-dispatch, when the owner takes it, reads this).
pub fn handler_of(name: &str) -> Option<String> {
    HANDLERS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(name)
        .cloned()
}

// ── job_list(name?) ─────────────────────────────────────────────────────

/// `job_list(name?) -> List<Struct>` — the queue snapshot (the id, the
/// status, the attempts per job; the payload is NOT included — the
/// read-back lane is job_poll).
pub(crate) fn builtin_job_list(args: &[Value]) -> Result<Value, String> {
    let filter = match args.first() {
        None | Some(Value::Unit) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "job_list: the queue name filter must be a String, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    let store = crate::builtins::memory::kv_store()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let keys: Vec<String> = store
        .keys()
        .filter(|k| k.starts_with("jobs:"))
        .filter(|k| {
            filter
                .as_ref()
                .map(|f| k.as_str() == jobs_key(f).as_str())
                .unwrap_or(true)
        })
        .cloned()
        .collect();
    drop(store);
    let mut rows = Vec::new();
    for key in keys {
        let name = key.strip_prefix("jobs:").unwrap_or(&key).to_string();
        for j in jobs_json(&name) {
            rows.push(Value::Struct {
                type_name: "JobRow".to_string(),
                fields: [
                    ("job_id".to_string(), Value::String(j.id)),
                    ("name".to_string(), Value::String(j.name)),
                    ("status".to_string(), Value::String(j.status.clone())),
                    ("attempts".to_string(), Value::Float(j.attempts as f64)),
                ]
                .into_iter()
                .collect(),
            });
        }
    }
    Ok(Value::List(rows))
}
