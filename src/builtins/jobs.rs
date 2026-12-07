// ── №1037 (ZG-6, issue #2142, ADR-0229) + №1058 (ZG-10, issue #2206,
// ADR-0234): the durable job queue — the DUAL STORAGE RUNG with the
// lease-based reclaim and the at-least-once ack. ─────────────────────
//
// job_enqueue(name, payload, opts?) / job_poll(name) / job_ack(job_id, ok,
// lease?) / on_job(name, handler) / job_list(name?) / job_reap(name,
// stale_after_ms?) — the reliable background operations surface (the
// k-anon aggregate rebuild story: the opt-out must re-enqueue the
// aggregate rebuild even when the process dies mid-run).
//
// THE EXPLICIT RUNG (№1058, the owner decision of 07.12): the storage
// rung is the CLOSED `mlogserver { jobs_backend: "kv" | "pg" }` selector.
// The default is the deterministic KV rung; the ADR-0229 §3 implicit
// pg_live() probe is RETIRED — the rung changes ONLY by declaration
// (install_jobs_state at every program entry; the parse-time
// JOBS_BACKEND_ARG refusal keeps the dict closed). With `jobs_backend:
// "pg"` and no live connection the ops refuse the loud [PG_NOT_CONNECTED]
// — the №1034 semantics, no new DSN code.
//
// THE STORAGE:
//   * the KV rung — the process KV store under `jobs:<name>` (the cron
//     shape, cron.rs: the JSON array) — the DETERMINISTIC default; the
//     tests and the offline runs ride it; the mutation now goes through
//     the memory::kv_update RMW primitive — parse-mutate-serialize inside
//     ONE store-lock hold, so two threads racing on the same queue never
//     double-claim (the №1058 two-thread contract);
//   * the pg rung — the DECLARED `schema jobs { table job { … } }` table
//     rides Postgres (the owner decision D-1(a): the declaration IS the
//     DDL contract; the rung creates it additively — CREATE SCHEMA/TABLE
//     IF NOT EXISTS + the idempotency unique index, never ALTER/DROP).
//     The claim is the single-transaction `SELECT … FOR UPDATE SKIP
//     LOCKED` → `UPDATE` unit (two parallel workers never get one task);
//     the duplicate enqueue reconciles at the DB level (`INSERT … ON
//     CONFLICT (name, idempotency_key) DO NOTHING RETURNING id`).
//
// THE OFFLINE PG MOCK: under the EXPLICIT METALOGOS_MOCK_PG=1 (№898) the
// pg rung executes the SAME state machine over an in-process store
// (`PG_MOCK_JOBS`) — the one-battery-two-rungs contract runs without a
// socket; the live road (METALOGOS_PG_TEST_DSN) proves the SQL.
//
// THE LEASE (№1058): the claim stamps `claimed_at` + a monotonic `lease`
// token. The sweeping pass (job_reap(name, stale_after_ms?) and the boot
// sweep) returns the expired claims to pending with the loud per-job
// `[JOB_LEASE_EXPIRED][audit-event]`. The settle by a GONE lease refuses
// LOUD: `[JOB_ACK_STALE]` — the owner decision D-2(a): the at-least-once
// is VISIBLE, never silent; the token-carrying ack is the branchable
// `try`-path (ORIGIN_STAMPED_CODES), the token-less ack keeps the
// legacy best-effort receipt (the KV behavior does not change — the
// naryad is NOT breaking by the wave contract).
//
// THE IDEMPOTENCY RECONCILIATION: a duplicate enqueue under the SAME
// idempotency key returns the EXISTING job id and fires the loud
// `[JOB_DUPLICATE][audit-event]` — the reconciliation is OBSERVABLE, never
// a silent drop. THE POLYGON SEAM (`set_reconcile`): the mutated mode
// (the reconciliation disabled) diverges deterministically on the KV
// rung (a SECOND job) — on the pg rung the mutated mode dies on the
// unique index (the constraint-backed reconcile refuses loudly — a
// stronger red proof: a broken reconciliation cannot hide on either
// rung).
//
// THE PAYLOAD GATE: the durable store is a PERSISTENCE lane — job_enqueue
// carries sink_kind "memory" (the taint-persistence vocabulary): the
// confidential labels refuse `[CLEARANCE]`, the UNTRUSTED integrity
// refuses (the payload persists beyond the process). The №1032 rows judge
// the user dimension. No implicit redact. On the pg rung the READ-BACK
// rows (job_poll/job_list/job_reap) carry the db_private row posture via
// the pg_row_flow_label compile twin (№1034) — the fail-closed whole-
// value label; the payload VALUE survives the round trip unchanged (what
// the gate admitted comes back, never weakened).
//
// THE DLQ: the attempts exceed the retries budget → the status `dlq` +
// the loud `[JOB_DLQ][audit-event]` — the dead letter is NAMED, never
// silently dropped (the DLQ NAME rides opts.dlq as a String; the legacy
// Bool form stays legal). THE METRICS: the enqueue/poll/ack/dlq ride the
// №1036 counters (the process journal) + the new `jobs_reaped`.
//
// THE HANDLER: on_job(name, handler) records the binding (the loud audit
// event; the re-registration replaces with the event). The DISPATCH
// contract is the program's explicit driver cycle — the background
// auto-dispatch (the server-runtime loop) is the owner's separate
// decision (ADR-0229 §5).

use crate::ast::SchemaDecl;
use crate::builtins::memory;
use crate::builtins::pg::{self, SlotLane};
use crate::builtins::telemetry;
use crate::interpreter::values::{coded_error, Value};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Mutex;

pub const CODE_JOB_ARG: &str = "JOB_ARG";
/// №1058: the jobs-schema contract refusal — the pg rung reads the
/// DECLARED `schema jobs { table job { … } }` (the owner decision D-1(a));
/// a missing/malformed declaration refuses with the named remedy. NOT in
/// ORIGIN_STAMPED_CODES: the remedy is a declaration edit, not a runtime
/// branch.
pub const CODE_JOBS_SCHEMA: &str = "JOBS_SCHEMA";

static JOB_SEQ: AtomicU64 = AtomicU64::new(0);
/// THE POLYGON SEAM: the idempotency reconciliation switch. `true` (the
/// production default) = the duplicate enqueue reconciles to the existing
/// job; `false` = the MUTATED mode (the fixture's red proof).
static RECONCILE: AtomicBool = AtomicBool::new(true);
/// The handler registry: name → the handler pattern name.
static HANDLERS: Mutex<BTreeMapLike> = Mutex::new(BTreeMapLike::new());
type BTreeMapLike = std::collections::BTreeMap<String, String>;

/// №1058: the EXPLICIT storage rung (0 = Kv, 1 = Pg). The closed-dict
/// value is validated at parse; this global is only the install mirror.
static RUNG: AtomicU8 = AtomicU8::new(0);
/// №1058: the DECLARED jobs schema (the DDL source of the pg rung, the
/// owner decision D-1(a)). Reset at every program entry; the `schema
/// jobs` declaration walk re-asserts it.
static JOBS_SCHEMA: Mutex<Option<SchemaDecl>> = Mutex::new(None);
/// №1058: the injected-clock seam (the deterministic available_at /
/// claimed_at tests). `None` = the wall clock.
static CLOCK_MS: Mutex<Option<u64>> = Mutex::new(None);
/// №1058: the offline pg-mock store — the SAME `Job` state machine over
/// an in-process map (the one-battery-two-rungs contract, no socket).
static PG_MOCK_JOBS: Mutex<BTreeMap<String, Vec<Job>>> = Mutex::new(BTreeMap::new());
/// №1058: the additive DDL ran once for this process (CREATE … IF NOT
/// EXISTS is idempotent; the flag just skips the repeat round-trips).
static PG_DDL_ENSURED: AtomicBool = AtomicBool::new(false);

/// The test seam: flip the idempotency reconciliation. The production
/// code never calls this — the polygon fixture does (the mutated mode).
pub fn set_reconcile(on: bool) {
    RECONCILE.store(on, Ordering::SeqCst);
}

/// The test seam: freeze the clock (the deterministic available_at /
/// claimed_at tests). The production code never calls this.
#[doc(hidden)]
pub fn set_jobs_clock(frozen_ms: Option<u64>) {
    *CLOCK_MS.lock().unwrap_or_else(|e| e.into_inner()) = frozen_ms;
}

fn now_ms() -> u64 {
    if let Ok(g) = CLOCK_MS.lock() {
        if let Some(frozen) = *g {
            return frozen;
        }
    }
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// №1058: the monotonic lease token (the claim echo — the ack-by-token
/// contract of the owner decision D-2). Shares the JOB_SEQ ladder (a
/// single monotonic counter; uniqueness is all the token needs).
fn next_lease_token() -> String {
    let n = JOB_SEQ.fetch_add(1, Ordering::SeqCst);
    format!("lease-{n}")
}

/// №1058: the deterministic retry backoff — 1 s doubled per attempt
/// (capped by the shift ceiling; no wall-clock jitter — the tests pin
/// the exact values). The PG rung writes it into `available_at`; the KV
/// rung retries immediately (the process-local lane — the naryad is NOT
/// breaking), the ATTEMPT BUDGET is the same contract on both rungs.
fn backoff_ms(attempts: u64) -> u64 {
    let shift = attempts.saturating_sub(1).min(30);
    1000u64.saturating_mul(1u64 << shift)
}

// ── the rung install (№1058) ────────────────────────────────────────────

/// The program-entry reset: the KV default + no jobs-schema snapshot.
/// Every lane (TW run, VM run, REPL chunk) re-asserts from its own
/// declarations — the rung NEVER leaks across programs. The CLOCK is
/// deliberately NOT reset here: it is the test seam set OUTSIDE the run
/// (the injected-clock contract — the battery freezes it across several
/// program runs and unfreezes explicitly).
pub(crate) fn reset_jobs_state() {
    RUNG.store(0, Ordering::SeqCst);
    *JOBS_SCHEMA.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

/// The declaration-walk hook: the explicit `jobs_backend` snapshot (the
/// closed-dict value was validated at parse; `None` → the KV default).
pub(crate) fn set_rung_from_backend(backend: Option<&str>) {
    RUNG.store(if backend == Some("pg") { 1 } else { 0 }, Ordering::SeqCst);
}

/// The declaration-walk hook: the `schema jobs` snapshot (the pg rung's
/// DDL source — the owner decision D-1(a)). Other schemas are ignored.
pub(crate) fn note_jobs_schema(schema: &SchemaDecl) {
    if schema.name == "jobs" {
        *JOBS_SCHEMA.lock().unwrap_or_else(|e| e.into_inner()) = Some(schema.clone());
    }
}

/// №1058: the one-call install from the PARSED declarations — both
/// executor lanes (TW and VM) ride this at every program entry; the VM
/// lanes never walk the TW declaration store, so the install is the
/// single cross-lane contract.
pub fn install_jobs_state(declarations: &[crate::ast::Declaration]) {
    reset_jobs_state();
    for d in declarations {
        match d {
            crate::ast::Declaration::MlogServer(srv) => {
                set_rung_from_backend(srv.jobs_backend.as_deref());
            }
            crate::ast::Declaration::Schema(schema) => note_jobs_schema(schema),
            _ => {}
        }
    }
}

/// The boot print seam (the server states the rung like the rate limit).
pub fn rung_is_pg() -> bool {
    RUNG.load(Ordering::SeqCst) == 1
}

fn rung() -> u8 {
    RUNG.load(Ordering::SeqCst)
}

// ── the jobs-schema contract (the pg rung's DDL source) ────────────────

const JOBS_TABLE: &str = "job";
/// The required column → declared-type contract of the jobs table (the
/// ADR-0234 §schema list). Extra declared columns are allowed (the
/// additive ADR-0060 posture; the rung addresses only its own).
const JOBS_REQUIRED: [(&str, &str); 11] = [
    ("id", "String"),
    ("name", "String"),
    ("idempotency_key", "String"),
    ("state", "String"),
    ("attempts", "Int"),
    ("max_attempts", "Int"),
    ("available_at", "Int"),
    ("claimed_at", "Int"),
    ("lease", "String"),
    ("payload", "Text"),
    ("dlq_name", "String"),
];

struct JobsSpec {
    qualified: String,
    create_sql: String,
    index_sql: String,
}

/// Validate the DECLARED jobs schema and render the additive DDL from it
/// (the declaration IS the contract — the language creates the table
/// itself, never accepts manual edits). The column names are grammar
/// IDENT tokens (no quote/space injection surface by construction).
fn jobs_schema_spec() -> Result<JobsSpec, String> {
    let guard = JOBS_SCHEMA.lock().unwrap_or_else(|e| e.into_inner());
    let Some(schema) = guard.as_ref() else {
        return Err(coded_error(
            CODE_JOBS_SCHEMA,
            "the jobs pg rung requires the DECLARED jobs schema — add `schema jobs { table job { … } }` per ADR-0060 (the owner decision D-1(a): the declaration IS the DDL contract; the required columns: id, name, idempotency_key, state, attempts, max_attempts, available_at, claimed_at, lease, payload, dlq_name)",
        ));
    };
    let table = schema
        .tables
        .iter()
        .find(|t| t.name == JOBS_TABLE)
        .ok_or_else(|| {
            coded_error(
                CODE_JOBS_SCHEMA,
                format!(
                    "the schema `jobs` must declare the table `{JOBS_TABLE}` (ADR-0234 §schema)"
                ),
            )
        })?;
    for (col, ty) in JOBS_REQUIRED {
        let c = table
            .columns
            .iter()
            .find(|c| c.name == col)
            .ok_or_else(|| {
                coded_error(
                    CODE_JOBS_SCHEMA,
                    format!("the jobs table `{JOBS_TABLE}` misses the required column `{col}: {ty}` (ADR-0234 §schema)"),
                )
            })?;
        if c.col_type != ty {
            return Err(coded_error(
                CODE_JOBS_SCHEMA,
                format!(
                    "the jobs column `{col}` must be `{ty}`, got `{}` (ADR-0234 §schema)",
                    c.col_type
                ),
            ));
        }
    }
    let qualified = format!("jobs.{JOBS_TABLE}");
    Ok(JobsSpec {
        create_sql: crate::ast::schema_table_ddl_pg(&qualified, table),
        index_sql: format!(
            "CREATE UNIQUE INDEX IF NOT EXISTS jobs_job_idem_idx ON {qualified} (name, idempotency_key)"
        ),
        qualified,
    })
}

// ── the shared state machines (the KV and the pg-mock storages) ────────

/// The lease-expiry machine: the expired `running` claims return to
/// pending (the sweeping pass — the at-least-once reclaim). Returns the
/// reaped ids.
fn reap_machine(jobs: &mut [Job], cutoff: u64) -> Vec<String> {
    let mut ids = Vec::new();
    for j in jobs.iter_mut() {
        let expired = j.status == "running" && j.claimed_at.map(|c| c <= cutoff).unwrap_or(false);
        if expired {
            j.status = "pending".to_string();
            j.claimed_at = None;
            j.lease = None;
            ids.push(j.id.clone());
        }
    }
    ids
}

/// The claim machine: the oldest available pending job (the insertion
/// order on the KV lane; `available_at ASC, id ASC` on the pg lane) →
/// running + attempts+1 + the lease stamp. `None` = the honest empty
/// read.
fn claim_machine(jobs: &mut [Job], now: u64) -> Option<(String, serde_json::Value, u64, String)> {
    let idx = jobs
        .iter()
        .position(|j| j.status == "pending" && j.available_at <= now)?;
    let job = &mut jobs[idx];
    job.status = "running".to_string();
    job.attempts += 1;
    job.claimed_at = Some(now);
    let token = next_lease_token();
    job.lease = Some(token.clone());
    Some((job.id.clone(), job.payload.clone(), job.attempts, token))
}

/// The duplicate-reconcile lookup (the polygon's real mode).
fn dup_machine(jobs: &[Job], idem: &str) -> Option<String> {
    jobs.iter()
        .find(|j| j.idem.as_deref() == Some(idem) && j.status != "dlq")
        .map(|j| j.id.clone())
}

/// The settle machine (the ack): `Some(true)` = settled, `Some(false)` =
/// the id is not held here (the legacy false receipt), `Err` = the loud
/// `[JOB_ACK_STALE]` (the owner decision D-2(a): the token-carrying ack
/// of a gone lease refuses). The KV lane retries immediately
/// (`available_at = 0` — the naryad is NOT breaking); the pg lane writes
/// the deterministic backoff — the ATTEMPT BUDGET is the same contract
/// on both rungs (ADR-0229 §5.3).
enum RetryTiming {
    Immediate,
    Backoff,
}

fn settle_machine(
    jobs: &mut [Job],
    job_id: &str,
    ok: bool,
    lease: Option<&str>,
    timing: RetryTiming,
    now: u64,
) -> Result<Option<bool>, String> {
    let mut changed = false;
    for j in jobs.iter_mut() {
        if j.id != job_id {
            continue;
        }
        if j.status != "running" {
            // The claim is gone (reaped or re-claimed): the token-carrying
            // ack refuses LOUD; the token-less legacy path keeps the
            // historical false receipt (the KV rung does not change).
            if lease.is_some() {
                eprintln!(
                    "[JOB_ACK_STALE][audit-event] job_ack job={job_id} state={} — the lease is gone (reaped or re-claimed): the at-least-once settle refuses loudly",
                    j.status
                );
                return Err(coded_error(
                    crate::interpreter::values::CODE_JOB_ACK_STALE,
                    format!("job_ack: the job `{job_id}` is not held under this lease (state={}) — the claim was reaped or re-claimed; re-poll the queue (the №758 named-remedy form)", j.status),
                ));
            }
            continue;
        }
        if let Some(tok) = lease {
            if j.lease.as_deref() != Some(tok) {
                eprintln!(
                    "[JOB_ACK_STALE][audit-event] job_ack job={job_id} — the lease token does not match the held claim: the at-least-once settle refuses loudly"
                );
                return Err(coded_error(
                    crate::interpreter::values::CODE_JOB_ACK_STALE,
                    format!("job_ack: the lease token does not match the held claim of `{job_id}` — the claim was re-claimed or reaped; re-poll the queue (the №758 named-remedy form)"),
                ));
            }
        }
        if ok {
            j.status = "done".to_string();
            metric("done", 1.0);
        } else if j.attempts > j.max_retries {
            j.status = "dlq".to_string();
            eprintln!(
                "[JOB_DLQ][audit-event] job_ack name={} job={} attempts={} dlq={} — the retries budget exhausted; the dead letter is named",
                j.name,
                j.id,
                j.attempts,
                j.dlq_name.as_deref().unwrap_or("-")
            );
            metric("dlq", 1.0);
        } else {
            j.status = "pending".to_string();
            j.available_at = match timing {
                RetryTiming::Immediate => 0,
                RetryTiming::Backoff => now.saturating_add(backoff_ms(j.attempts.max(1))),
            };
            metric("retry", 1.0);
        }
        j.claimed_at = None;
        j.lease = None;
        changed = true;
    }
    Ok(if changed { Some(true) } else { None })
}

fn jobs_key(name: &str) -> String {
    format!("jobs:{name}")
}

fn next_job_id() -> String {
    let n = JOB_SEQ.fetch_add(1, Ordering::SeqCst);
    format!("job-{n}")
}

/// №1058: the pg-rung job id — the process prefix keeps the ids unique
/// across the servers that share the declared table (the KV rung keeps
/// the historical `job-N` shape).
fn next_pg_job_id() -> String {
    let n = JOB_SEQ.fetch_add(1, Ordering::SeqCst);
    format!("job-{}-{n}", std::process::id())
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
    // №1058: the lease fields — the serde defaults keep the pre-№1058
    // persisted JSON loadable (the additive-store discipline).
    #[serde(default)]
    available_at: u64,
    #[serde(default)]
    claimed_at: Option<u64>,
    #[serde(default)]
    lease: Option<String>,
    #[serde(default)]
    dlq_name: Option<String>,
}

fn metric(name: &str, delta: f64) {
    let _ = telemetry::metric_counter_impl(&[
        Value::String(format!("jobs_{name}")),
        Value::Float(delta),
    ]);
}

// ── the storage adapters (one machine, two storages) ───────────────────

/// The KV storage: the RMW rides the memory::kv_update primitive — the
/// parse-mutate-serialize inside ONE store-lock hold (the two-thread
/// claim contract).
fn kv_queue_update<T, F>(name: &str, f: F) -> Result<T, String>
where
    F: FnOnce(&mut Vec<Job>) -> Result<(T, bool), String>,
{
    let key = jobs_key(name);
    memory::kv_update(&key, |raw| {
        let mut jobs: Vec<Job> = match raw {
            Some(text) => serde_json::from_str(text).unwrap_or_default(),
            None => Vec::new(),
        };
        let (out, changed) = f(&mut jobs)?;
        let next = if changed {
            serde_json::to_string(&jobs).unwrap_or_else(|_| "[]".to_string())
        } else {
            raw.unwrap_or_default().to_string()
        };
        Ok((next, out))
    })
}

/// The pg-mock storage: the same machine over the in-process map.
fn mock_queue_update<T, F>(name: &str, f: F) -> Result<T, String>
where
    F: FnOnce(&mut Vec<Job>) -> Result<(T, bool), String>,
{
    let mut map = PG_MOCK_JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let jobs = map.entry(name.to_string()).or_default();
    let (out, _changed) = f(jobs)?;
    Ok(out)
}

/// The test seam: the pg-mock store snapshot — the battery asserts the
/// pg-rung state machine deterministically (the payload round trip, the
/// lease stamps) without any value egress. The production code never
/// calls this.
#[doc(hidden)]
pub fn mock_jobs_snapshot(name: &str) -> Vec<(String, String, u64, Option<String>, String)> {
    let map = PG_MOCK_JOBS.lock().unwrap_or_else(|e| e.into_inner());
    map.get(name)
        .map(|jobs| {
            jobs.iter()
                .map(|j| {
                    (
                        j.id.clone(),
                        j.status.clone(),
                        j.attempts,
                        j.lease.clone(),
                        j.payload.to_string(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

// ── job_enqueue(name, payload, opts?) ───────────────────────────────────

/// `job_enqueue(name, payload, opts?) -> Struct{job_id, duplicate}` — the
/// durable enqueue. The opts Struct: `{idempotency: String?, retries:
/// Float?, dlq: Bool|String?}`. The duplicate idempotency key reconciles
/// to the EXISTING job (the loud [JOB_DUPLICATE] event) — unless the
/// polygon mutation disabled the reconciliation (the KV rung diverges:
/// the fixture's red proof; the pg rung dies on the unique index — the
/// constraint-backed red proof).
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
    let (mut idem, mut max_retries, mut dlq_wanted, mut dlq_name) =
        (None::<String>, 3u64, false, None::<String>);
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
                match fields.get("dlq") {
                    Some(Value::Bool(d)) => dlq_wanted = *d,
                    // №1058: the NAMED dead letter (the issue task 5: the
                    // dlq name rides opts.dlq); the legacy Bool stays legal.
                    Some(Value::String(s)) => {
                        dlq_wanted = true;
                        dlq_name = Some(s.clone());
                    }
                    _ => {}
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

    // THE EXPLICIT RUNG (№1058): the closed mlogserver selector decides —
    // never the implicit pg_live() probe.
    if rung() == 1 {
        return job_enqueue_pg(
            fn_name,
            &name,
            payload,
            idem.as_deref(),
            max_retries,
            dlq_wanted,
            dlq_name,
        );
    }

    // THE KV RUNG (the deterministic default).
    let payload_json = value_to_json(payload);
    let idem2 = idem.clone();
    kv_queue_update(&name, |jobs| {
        let reconcile = RECONCILE.load(Ordering::SeqCst);
        if let (Some(k), true) = (idem2.as_deref(), reconcile) {
            if let Some(existing_id) = dup_machine(jobs, k) {
                eprintln!(
                    "[JOB_DUPLICATE][audit-event] job_enqueue name={name} idem={k} — reconciled to the existing job {existing_id}"
                );
                metric("duplicate", 1.0);
                let handle = job_handle(&existing_id, true);
                return Ok((handle, true));
            }
        }
        let id = next_job_id();
        jobs.push(Job {
            id: id.clone(),
            name: name.clone(),
            payload: payload_json.clone(),
            idem: idem2.clone(),
            attempts: 0,
            max_retries,
            dlq_wanted,
            status: "pending".to_string(),
            available_at: 0,
            claimed_at: None,
            lease: None,
            dlq_name: dlq_name.clone(),
        });
        metric("enqueued", 1.0);
        Ok((job_handle(&id, false), true))
    })
}

fn job_handle(job_id: &str, duplicate: bool) -> Value {
    Value::Struct {
        type_name: "JobHandle".to_string(),
        fields: [
            ("job_id".to_string(), Value::String(job_id.to_string())),
            ("duplicate".to_string(), Value::Bool(duplicate)),
        ]
        .into_iter()
        .collect(),
    }
}

// ── the pg rung (the live SQL + the offline mock) ──────────────────────

fn job_enqueue_pg(
    fn_name: &str,
    name: &str,
    payload: &Value,
    idem: Option<&str>,
    max_retries: u64,
    dlq_wanted: bool,
    dlq_name: Option<String>,
) -> Result<Value, String> {
    let _ = fn_name;
    let spec = jobs_schema_spec()?;
    let payload_json = value_to_json(payload).to_string();
    let reconcile = RECONCILE.load(Ordering::SeqCst);
    pg::with_jobs_lane(|lane| match lane {
        SlotLane::Mock => {
            let now = now_ms();
            let idem2 = idem.map(str::to_string);
            mock_queue_update(name, |jobs| {
                if let (Some(k), true) = (idem, reconcile) {
                    if let Some(existing_id) = dup_machine(jobs, k) {
                        eprintln!(
                            "[JOB_DUPLICATE][audit-event] job_enqueue name={name} idem={k} — reconciled to the existing job {existing_id}"
                        );
                        metric("duplicate", 1.0);
                        return Ok((job_handle(&existing_id, true), true));
                    }
                }
                let id = next_pg_job_id();
                jobs.push(Job {
                    id: id.clone(),
                    name: name.to_string(),
                    payload: value_to_json(payload),
                    idem: idem2.clone(),
                    attempts: 0,
                    max_retries,
                    dlq_wanted,
                    status: "pending".to_string(),
                    available_at: now,
                    claimed_at: None,
                    lease: None,
                    dlq_name: dlq_name.clone(),
                });
                metric("enqueued", 1.0);
                Ok((job_handle(&id, false), true))
            })
        }
        SlotLane::Live(client) => {
            ensure_jobs_ddl(client, &spec)?;
            let now = now_ms() as i64;
            let id = next_pg_job_id();
            // The mutated polygon mode (the reconciliation disabled) dies
            // on the unique index — the constraint-backed red proof.
            let sql = if reconcile && idem.is_some() {
                format!(
                    "INSERT INTO {} (id, name, idempotency_key, state, attempts, max_attempts, available_at, claimed_at, lease, payload, dlq_name) VALUES ($1,$2,$3,'pending',0,$4,$5,NULL,NULL,$6,$7) ON CONFLICT (name, idempotency_key) DO NOTHING RETURNING id",
                    spec.qualified
                )
            } else {
                format!(
                    "INSERT INTO {} (id, name, idempotency_key, state, attempts, max_attempts, available_at, claimed_at, lease, payload, dlq_name) VALUES ($1,$2,$3,'pending',0,$4,$5,NULL,NULL,$6,$7)",
                    spec.qualified
                )
            };
            let idem_param = idem.map(str::to_string);
            if reconcile && idem.is_some() {
                // The reconcile form: RETURNING id speaks for the insert —
                // an EMPTY result is the DB-level duplicate (the row that
                // was already there), never a plain insert (the plain form
                // returns no rows at all, which this branch must not
                // misread as a conflict).
                let rows = client
                    .query(
                        &sql,
                        &[
                            &id,
                            &name,
                            &idem_param,
                            &(max_retries as i64),
                            &now,
                            &payload_json,
                            &dlq_name,
                        ],
                    )
                    .map_err(|e| {
                        format!("[JOB_PG_FAILED] job_enqueue: {e} (the №758 named-remedy form)")
                    })?;
                if rows.is_empty() {
                    // The DB-level reconcile: the existing id comes back.
                    let existing: String = client
                        .query_one(
                            &format!(
                                "SELECT id FROM {} WHERE name = $1 AND idempotency_key = $2",
                                spec.qualified
                            ),
                            &[&name, &idem_param],
                        )
                        .map_err(|e| format!("[JOB_PG_FAILED] job_enqueue reconcile: {e}"))?
                        .get(0);
                    let idem_disp = idem.unwrap_or("-");
                    eprintln!(
                        "[JOB_DUPLICATE][audit-event] job_enqueue name={name} idem={idem_disp} — reconciled to the existing job {existing}"
                    );
                    metric("duplicate", 1.0);
                    return Ok(job_handle(&existing, true));
                }
            } else {
                // The plain form (no idempotency, or the mutated polygon
                // mode): no RETURNING — execute, and a real uniqueness
                // violation surfaces as the loud JOB_PG_FAILED (the
                // constraint-backed red proof survives).
                client
                    .execute(
                        &sql,
                        &[
                            &id,
                            &name,
                            &idem_param,
                            &(max_retries as i64),
                            &now,
                            &payload_json,
                            &dlq_name,
                        ],
                    )
                    .map_err(|e| {
                        format!("[JOB_PG_FAILED] job_enqueue: {e} (the №758 named-remedy form)")
                    })?;
            }
            metric("enqueued", 1.0);
            Ok(job_handle(&id, false))
        }
    })
}

/// The additive DDL (the owner decision D-1(a)): CREATE SCHEMA/TABLE IF
/// NOT EXISTS from the DECLARED contract + the idempotency unique index.
/// Never ALTER/DROP — the ADR-0060 additive-only discipline.
fn ensure_jobs_ddl(client: &mut postgres::Client, spec: &JobsSpec) -> Result<(), String> {
    if PG_DDL_ENSURED.load(Ordering::SeqCst) {
        return Ok(());
    }
    client
        .batch_execute("CREATE SCHEMA IF NOT EXISTS jobs")
        .map_err(|e| format!("[JOB_PG_FAILED] the jobs schema namespace: {e}"))?;
    client
        .batch_execute(&spec.create_sql)
        .map_err(|e| format!("[JOB_PG_FAILED] the additive jobs DDL: {e}"))?;
    client
        .batch_execute(&spec.index_sql)
        .map_err(|e| format!("[JOB_PG_FAILED] the idempotency index: {e}"))?;
    PG_DDL_ENSURED.store(true, Ordering::SeqCst);
    Ok(())
}

// ── job_poll(name) ──────────────────────────────────────────────────────

/// `job_poll(name) -> Struct{job_id, payload, attempts, lease}|Unit` —
/// claim the OLDEST available job: the status flips to running, the
/// attempts increment, the lease stamps. The empty queue reads Unit (the
/// honest empty read, not an error). The pg rung claims inside ONE
/// transaction (`FOR UPDATE SKIP LOCKED`) — two parallel workers never
/// get one task.
pub(crate) fn builtin_job_poll(args: &[Value]) -> Result<Value, String> {
    let name = job_name_arg(args, "job_poll")?;
    if rung() == 1 {
        return job_poll_pg(&name);
    }
    kv_queue_update(&name, |jobs| {
        let now = now_ms();
        match claim_machine(jobs, now) {
            None => {
                metric("poll_empty", 1.0);
                Ok((Value::Unit, true))
            }
            Some((id, payload, attempts, token)) => {
                metric("polled", 1.0);
                Ok((job_claim(&id, &payload, attempts, &token), true))
            }
        }
    })
}

fn job_claim(job_id: &str, payload: &serde_json::Value, attempts: u64, lease: &str) -> Value {
    Value::Struct {
        type_name: "JobClaim".to_string(),
        fields: [
            ("job_id".to_string(), Value::String(job_id.to_string())),
            ("payload".to_string(), json_to_value(payload)),
            ("attempts".to_string(), Value::Float(attempts as f64)),
            ("lease".to_string(), Value::String(lease.to_string())),
        ]
        .into_iter()
        .collect(),
    }
}

fn job_poll_pg(name: &str) -> Result<Value, String> {
    let spec = jobs_schema_spec()?;
    pg::with_jobs_lane(|lane| match lane {
        SlotLane::Mock => {
            let now = now_ms();
            mock_queue_update(name, |jobs| match claim_machine(jobs, now) {
                None => {
                    metric("poll_empty", 1.0);
                    Ok((Value::Unit, true))
                }
                Some((id, payload, attempts, token)) => {
                    metric("polled", 1.0);
                    Ok((job_claim(&id, &payload, attempts, &token), true))
                }
            })
        }
        SlotLane::Live(client) => {
            ensure_jobs_ddl(client, &spec)?;
            let now = now_ms() as i64;
            let mut txn = client
                .transaction()
                .map_err(|e| format!("[JOB_PG_FAILED] job_poll BEGIN: {e}"))?;
            // The claim unit: the row lock + the skip-locked probe — two
            // parallel workers never get one task (the №1058 contract).
            // The rollback-on-error form: a map_err closure would MOVE
            // the txn (rollback(self)) — the explicit match keeps it
            // alive (the pg_txn precedent shape).
            let row = match txn.query_opt(
                &format!(
                    "SELECT id, payload, attempts FROM {} WHERE name = $1 AND state = 'pending' AND available_at <= $2 ORDER BY available_at ASC, id ASC LIMIT 1 FOR UPDATE SKIP LOCKED",
                    spec.qualified
                ),
                &[&name, &now],
            ) {
                Ok(v) => v,
                Err(e) => {
                    let _ = txn.rollback();
                    return Err(format!("[JOB_PG_FAILED] job_poll claim: {e}"));
                }
            };
            let row = match row {
                None => {
                    txn.commit()
                        .map_err(|e| format!("[JOB_PG_FAILED] job_poll COMMIT: {e}"))?;
                    metric("poll_empty", 1.0);
                    return Ok(Value::Unit);
                }
                Some(r) => r,
            };
            let id: String = row.get(0);
            let payload_text: String = row.get(1);
            let attempts: i64 = row.get(2);
            let token = next_lease_token();
            if let Err(e) = txn.execute(
                &format!(
                    "UPDATE {} SET state = 'running', attempts = attempts + 1, claimed_at = $1, lease = $2 WHERE id = $3",
                    spec.qualified
                ),
                &[&now, &token, &id],
            ) {
                let _ = txn.rollback();
                return Err(format!("[JOB_PG_FAILED] job_poll claim-stamp: {e}"));
            }
            txn.commit()
                .map_err(|e| format!("[JOB_PG_FAILED] job_poll COMMIT: {e}"))?;
            metric("polled", 1.0);
            let payload: serde_json::Value =
                serde_json::from_str(&payload_text).unwrap_or(serde_json::Value::Null);
            Ok(job_claim(&id, &payload, attempts as u64 + 1, &token))
        }
    })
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

// ── job_ack(job_id, ok, lease?) ────────────────────────────────────────

/// `job_ack(job_id, ok, lease?) -> Bool` — settle the claimed job: ok →
/// done; !ok → the retry (the attempts vs the retries budget) → the DLQ
/// when exhausted (the loud [JOB_DLQ] event). The optional lease token
/// (the poll's echo) makes the settle at-least-once-VISIBLE: a gone lease
/// (reaped or re-claimed) refuses the loud `[JOB_ACK_STALE]` — the owner
/// decision D-2(a) — and the refusal is `try`-branchable. The
/// claim-handle args ride the №729 read-back pair with `job_poll` (the
/// sanctioned settle loop); a foreign id keeps the generic sink gate.
/// Returns true when the job was found and settled.
pub(crate) fn builtin_job_ack(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() || args.len() > 3 {
        return Err(coded_error(
            CODE_JOB_ARG,
            format!(
                "job_ack() error: expects 2..=3 argument(s), got {}",
                args.len()
            ),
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
    let lease: Option<String> = match args.get(2) {
        None | Some(Value::Unit) => None,
        Some(Value::String(s)) => Some(s.clone()),
        Some(other) => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "job_ack: the lease token must be a String, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    if rung() == 1 {
        return job_ack_pg(&job_id, ok, lease.as_deref());
    }
    // The KV rung: scan every queue (the job id is globally unique); the
    // settle runs under the per-queue RMW lock (the two-thread contract).
    let keys: Vec<String> = {
        let store = memory::kv_store().lock().unwrap_or_else(|e| e.into_inner());
        store
            .keys()
            .filter(|k| k.starts_with("jobs:"))
            .cloned()
            .collect()
    };
    for key in keys {
        let name = key.strip_prefix("jobs:").unwrap_or(&key).to_string();
        let settled = kv_queue_update(&name, |jobs| {
            // The KV lane retries immediately (the naryad is NOT
            // breaking); the attempt budget is the shared contract.
            let v = settle_machine(
                jobs,
                &job_id,
                ok,
                lease.as_deref(),
                RetryTiming::Immediate,
                now_ms(),
            )?;
            Ok((v, v == Some(true)))
        })?;
        if settled == Some(true) {
            return Ok(Value::Bool(true));
        }
    }
    Ok(Value::Bool(false))
}

fn job_ack_pg(job_id: &str, ok: bool, lease: Option<&str>) -> Result<Value, String> {
    let spec = jobs_schema_spec()?;
    pg::with_jobs_lane(|lane| match lane {
        SlotLane::Mock => {
            // The pg lane spaces the retries with the deterministic
            // backoff (the shared-table courtesy). The scan walks the
            // in-process queues (the job id is globally unique across
            // the mock map) and stops at the queue that settles.
            mock_queue_scan(
                |_name, jobs| {
                    settle_machine(jobs, job_id, ok, lease, RetryTiming::Backoff, now_ms())
                        .map(|opt| opt.map(|_| Value::Bool(true)))
                },
                Value::Bool(false),
            )
        }
        SlotLane::Live(client) => {
            ensure_jobs_ddl(client, &spec)?;
            let mut txn = client
                .transaction()
                .map_err(|e| format!("[JOB_PG_FAILED] job_ack BEGIN: {e}"))?;
            // The rollback-on-error form: a map_err closure would MOVE
            // the txn (rollback(self)) — the explicit match/if-let keeps
            // it alive for the commit (the pg_txn precedent shape).
            let row = match txn.query_opt(
                &format!(
                    "SELECT name, state, lease, attempts, max_attempts, dlq_name FROM {} WHERE id = $1 FOR UPDATE",
                    spec.qualified
                ),
                &[&job_id],
            ) {
                Ok(v) => v,
                Err(e) => {
                    let _ = txn.rollback();
                    return Err(format!("[JOB_PG_FAILED] job_ack read: {e}"));
                }
            };
            let row = match row {
                None => {
                    txn.commit()
                        .map_err(|e| format!("[JOB_PG_FAILED] job_ack COMMIT: {e}"))?;
                    return Ok(Value::Bool(false));
                }
                Some(r) => r,
            };
            let name: String = row.get(0);
            let state: String = row.get(1);
            let cur_lease: Option<String> = row.get(2);
            let attempts: i64 = row.get(3);
            let max_attempts: i64 = row.get(4);
            let dlq_name: Option<String> = row.get(5);
            // The D-2 gate: a gone lease (reaped or re-claimed) refuses
            // LOUD — the token-carrying settle is the at-least-once eye.
            if state != "running" || lease.is_some() && cur_lease.as_deref() != lease {
                let _ = txn.rollback();
                eprintln!(
                    "[JOB_ACK_STALE][audit-event] job_ack job={job_id} state={state} — the lease is gone (reaped or re-claimed): the at-least-once settle refuses loudly"
                );
                return Err(coded_error(
                    crate::interpreter::values::CODE_JOB_ACK_STALE,
                    format!("job_ack: the job `{job_id}` is not held under this lease (state={state}) — the claim was reaped or re-claimed; re-poll the queue (the №758 named-remedy form)"),
                ));
            }
            if ok {
                if let Err(e) = txn.execute(
                    &format!("UPDATE {} SET state = 'done', claimed_at = NULL, lease = NULL WHERE id = $1", spec.qualified),
                    &[&job_id],
                ) {
                    let _ = txn.rollback();
                    return Err(format!("[JOB_PG_FAILED] job_ack done: {e}"));
                }
                metric("done", 1.0);
            } else if attempts > max_attempts {
                if let Err(e) = txn.execute(
                    &format!("UPDATE {} SET state = 'dlq', claimed_at = NULL, lease = NULL WHERE id = $1", spec.qualified),
                    &[&job_id],
                ) {
                    let _ = txn.rollback();
                    return Err(format!("[JOB_PG_FAILED] job_ack dlq: {e}"));
                }
                eprintln!(
                    "[JOB_DLQ][audit-event] job_ack name={name} job={job_id} attempts={attempts} dlq={} — the retries budget exhausted; the dead letter is named",
                    dlq_name.as_deref().unwrap_or("-")
                );
                metric("dlq", 1.0);
            } else {
                let retry_at = (now_ms().saturating_add(backoff_ms(attempts.max(1) as u64))) as i64;
                if let Err(e) = txn.execute(
                    &format!("UPDATE {} SET state = 'pending', available_at = $1, claimed_at = NULL, lease = NULL WHERE id = $2", spec.qualified),
                    &[&retry_at, &job_id],
                ) {
                    let _ = txn.rollback();
                    return Err(format!("[JOB_PG_FAILED] job_ack retry: {e}"));
                }
                metric("retry", 1.0);
            }
            txn.commit()
                .map_err(|e| format!("[JOB_PG_FAILED] job_ack COMMIT: {e}"))?;
            Ok(Value::Bool(true))
        }
    })
}

/// The mock ack scans the in-process queues (the job id is globally
/// unique across the mock map) and stops at the first queue that
/// produces a verdict; an empty map answers the caller's empty value.
fn mock_queue_scan<T, F>(mut f: F, empty: T) -> Result<T, String>
where
    F: FnMut(&str, &mut Vec<Job>) -> Result<Option<T>, String>,
{
    let mut map = PG_MOCK_JOBS.lock().unwrap_or_else(|e| e.into_inner());
    let names: Vec<String> = map.keys().cloned().collect();
    for name in names {
        if let Some(jobs) = map.get_mut(&name) {
            if let Some(out) = f(&name, jobs)? {
                return Ok(out);
            }
        }
    }
    Ok(empty)
}

// ── job_reap(name, stale_after_ms?) ────────────────────────────────────

const DEFAULT_STALE_MS: u64 = 300_000;

/// `job_reap(name, stale_after_ms?) -> List<String>` — the sweeping pass:
/// the `running` claims older than the stale window return to pending
/// (the at-least-once reclaim), each with the loud
/// `[JOB_LEASE_EXPIRED][audit-event]`; the ack by a reaped claim then
/// refuses `[JOB_ACK_STALE]`. The default window is 5 minutes. Returns
/// the reaped job ids.
pub(crate) fn builtin_job_reap(args: &[Value]) -> Result<Value, String> {
    let name = job_name_arg(args, "job_reap")?;
    let stale_ms = match args.get(1) {
        None | Some(Value::Unit) => DEFAULT_STALE_MS,
        Some(Value::Float(r)) => {
            if *r < 0.0 || !r.is_finite() {
                return Err(coded_error(
                    CODE_JOB_ARG,
                    format!("job_reap: the stale window must be a finite non-negative number of ms, got {r}"),
                ));
            }
            *r as u64
        }
        Some(other) => {
            return Err(coded_error(
                CODE_JOB_ARG,
                format!(
                    "job_reap: the stale window must be a number of ms, got {}",
                    other.type_name()
                ),
            ))
        }
    };
    if rung() == 1 {
        return job_reap_pg(&name, stale_ms);
    }
    let cutoff = now_ms().saturating_sub(stale_ms);
    kv_queue_update(&name, |jobs| {
        let ids = reap_machine(jobs, cutoff);
        for id in &ids {
            eprintln!(
                "[JOB_LEASE_EXPIRED][audit-event] job_reap name={name} job={id} — the lease expired; the claim returns to pending (at-least-once)"
            );
        }
        if !ids.is_empty() {
            metric("reaped", ids.len() as f64);
        }
        Ok((
            Value::List(ids.into_iter().map(Value::String).collect()),
            true,
        ))
    })
}

fn job_reap_pg(name: &str, stale_ms: u64) -> Result<Value, String> {
    let spec = jobs_schema_spec()?;
    let cutoff = now_ms().saturating_sub(stale_ms);
    pg::with_jobs_lane(|lane| match lane {
        SlotLane::Mock => mock_queue_update(name, |jobs| {
            let ids = reap_machine(jobs, cutoff);
            for id in &ids {
                eprintln!(
                    "[JOB_LEASE_EXPIRED][audit-event] job_reap name={name} job={id} — the lease expired; the claim returns to pending (at-least-once)"
                );
            }
            if !ids.is_empty() {
                metric("reaped", ids.len() as f64);
            }
            Ok((
                Value::List(ids.into_iter().map(Value::String).collect()),
                true,
            ))
        }),
        SlotLane::Live(client) => {
            ensure_jobs_ddl(client, &spec)?;
            let cutoff = cutoff as i64;
            let rows = client
                .query(
                    &format!(
                        "UPDATE {} SET state = 'pending', claimed_at = NULL, lease = NULL WHERE name = $1 AND state = 'running' AND claimed_at IS NOT NULL AND claimed_at <= $2 RETURNING id",
                        spec.qualified
                    ),
                    &[&name, &cutoff],
                )
                .map_err(|e| format!("[JOB_PG_FAILED] job_reap: {e}"))?;
            let ids: Vec<String> = rows.iter().map(|r| r.get(0)).collect();
            for id in &ids {
                eprintln!(
                    "[JOB_LEASE_EXPIRED][audit-event] job_reap name={name} job={id} — the lease expired; the claim returns to pending (at-least-once)"
                );
            }
            if !ids.is_empty() {
                metric("reaped", ids.len() as f64);
            }
            Ok(Value::List(ids.into_iter().map(Value::String).collect()))
        }
    })
}

/// №1058: the boot lease sweep — ONE call at the server boot (the
/// spawn_scheduler constructor, the №522 one-constructor rule): the
/// current rung's storage returns the expired claims to pending with the
/// loud per-job event. The default window applies (5 minutes).
pub fn boot_lease_sweep() {
    let stale_ms = DEFAULT_STALE_MS;
    let cutoff = now_ms().saturating_sub(stale_ms);
    if rung() == 1 {
        // The pg rung: one additive UPDATE across the declared table.
        // The boot sweep NEVER aborts the boot — a failure is loud on
        // stderr, never silent (the honest-boundary form).
        if let Err(e) = pg::with_jobs_lane(|lane| -> Result<(), String> {
            match lane {
                SlotLane::Mock => {
                    let mut map = PG_MOCK_JOBS.lock().unwrap_or_else(|e| e.into_inner());
                    for (name, jobs) in map.iter_mut() {
                        let ids = reap_machine(jobs, cutoff);
                        for id in &ids {
                            eprintln!(
                                "[JOB_LEASE_EXPIRED][audit-event] boot sweep name={name} job={id} — the lease expired; the claim returns to pending"
                            );
                        }
                        if !ids.is_empty() {
                            metric("reaped", ids.len() as f64);
                        }
                    }
                    Ok(())
                }
                SlotLane::Live(client) => {
                    let spec = jobs_schema_spec()?;
                    let cutoff = cutoff as i64;
                    let rows = client
                        .query(
                            &format!(
                                "UPDATE {} SET state = 'pending', claimed_at = NULL, lease = NULL WHERE state = 'running' AND claimed_at IS NOT NULL AND claimed_at <= $1 RETURNING name, id",
                                spec.qualified
                            ),
                            &[&cutoff],
                        )
                        .map_err(|e| format!("[JOB_PG_FAILED] boot sweep: {e}"))?;
                    for r in &rows {
                        let name: String = r.get(0);
                        let id: String = r.get(1);
                        eprintln!(
                            "[JOB_LEASE_EXPIRED][audit-event] boot sweep name={name} job={id} — the lease expired; the claim returns to pending"
                        );
                    }
                    if !rows.is_empty() {
                        metric("reaped", rows.len() as f64);
                    }
                    Ok(())
                }
            }
        }) {
            eprintln!("[JOBS_BOOT_SWEEP][audit-event] the pg lease sweep failed: {e} — the boot continues; the claims stay until the next sweep (the honest boundary)");
        }
        return;
    }
    // The KV rung: the persisted queues (the SQLite mirror when open)
    // ride the same machine per queue.
    let keys: Vec<String> = {
        let store = memory::kv_store().lock().unwrap_or_else(|e| e.into_inner());
        store
            .keys()
            .filter(|k| k.starts_with("jobs:"))
            .cloned()
            .collect()
    };
    for key in keys {
        let name = key.strip_prefix("jobs:").unwrap_or(&key).to_string();
        if let Err(e) = kv_queue_update(&name, |jobs| {
            let ids = reap_machine(jobs, cutoff);
            for id in &ids {
                eprintln!(
                    "[JOB_LEASE_EXPIRED][audit-event] boot sweep name={name} job={id} — the lease expired; the claim returns to pending"
                );
            }
            if !ids.is_empty() {
                metric("reaped", ids.len() as f64);
            }
            Ok(((), !ids.is_empty()))
        }) {
            eprintln!("[JOBS_BOOT_SWEEP][audit-event] the KV lease sweep failed on `{name}`: {e} — the boot continues");
        }
    }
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
    if rung() == 1 {
        return job_list_pg(filter.as_deref());
    }
    let store = memory::kv_store().lock().unwrap_or_else(|e| e.into_inner());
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
        let jobs: Vec<Job> = {
            let store = memory::kv_store().lock().unwrap_or_else(|e| e.into_inner());
            store
                .get(&jobs_key(&name))
                .and_then(|text| serde_json::from_str(text).ok())
                .unwrap_or_default()
        };
        for j in jobs {
            rows.push(job_row(&j.id, &j.name, &j.status, j.attempts));
        }
    }
    Ok(Value::List(rows))
}

fn job_row(job_id: &str, name: &str, status: &str, attempts: u64) -> Value {
    Value::Struct {
        type_name: "JobRow".to_string(),
        fields: [
            ("job_id".to_string(), Value::String(job_id.to_string())),
            ("name".to_string(), Value::String(name.to_string())),
            ("status".to_string(), Value::String(status.to_string())),
            ("attempts".to_string(), Value::Float(attempts as f64)),
        ]
        .into_iter()
        .collect(),
    }
}

fn job_list_pg(filter: Option<&str>) -> Result<Value, String> {
    let spec = jobs_schema_spec()?;
    pg::with_jobs_lane(|lane| match lane {
        SlotLane::Mock => {
            let map = PG_MOCK_JOBS.lock().unwrap_or_else(|e| e.into_inner());
            let mut rows = Vec::new();
            for (name, jobs) in map.iter() {
                if filter.map(|f| f != name).unwrap_or(false) {
                    continue;
                }
                for j in jobs {
                    rows.push(job_row(&j.id, &j.name, &j.status, j.attempts));
                }
            }
            Ok(Value::List(rows))
        }
        SlotLane::Live(client) => {
            ensure_jobs_ddl(client, &spec)?;
            let rows = match filter {
                Some(n) => client
                    .query(
                        &format!(
                            "SELECT id, name, state, attempts FROM {} WHERE name = $1 ORDER BY available_at ASC, id ASC",
                            spec.qualified
                        ),
                        &[&n],
                    )
                    .map_err(|e| format!("[JOB_PG_FAILED] job_list: {e}"))?,
                None => client
                    .query(
                        &format!(
                            "SELECT id, name, state, attempts FROM {} ORDER BY available_at ASC, id ASC",
                            spec.qualified
                        ),
                        &[],
                    )
                    .map_err(|e| format!("[JOB_PG_FAILED] job_list: {e}"))?,
            };
            let mut out = Vec::new();
            for r in &rows {
                let id: String = r.get(0);
                let name: String = r.get(1);
                let state: String = r.get(2);
                let attempts: i64 = r.get(3);
                out.push(job_row(&id, &name, &state, attempts.max(0) as u64));
            }
            Ok(Value::List(out))
        }
    })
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
