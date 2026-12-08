// ── №1063 (MX-003, issue #2213, ADR-0235): the wave runtime ────────────
//
// Waves and naryads in Metalogos are a GOVERNANCE process (docs/GOVERNANCE.md,
// the naryad issue form, the CHANGELOG tape). Until this module the runtime
// had NO planner: a worker read the wave by eye and retried by stamina. This
// is the runtime twin — a PURE planner over a wave document the caller owns.
//
// THE STATE CARRIER (the acceptance decision the naryad left open): the
// ticket list itself — JSON text or a List of Structs. Every call returns
// the updated list (`WavePlan::tickets`); the module keeps NO process state,
// so two workers cannot race a hidden store and a document can be diffed,
// pinned and replayed like any other artifact.
//
// THE PLAN (`wave_plan`): the order and the parallelism bans are built from
// the `requires` DAG BEFORE any separate execution decision — a cycle is the
// loud [WAVE_CYCLE] refusal naming the path; a ticket with an unmet
// `requires` is BLOCKED (it never reaches `ready`, and an attempt on it is
// refused); one level is the parallel-safe batch; every remaining edge is a
// no-parallel pair.
//
// THE ANTI-HEROISM CONTRACT: a ticket carries `max_attempts` (the default is
// three) and an optional `budget_limit`. A ticket at either ceiling is
// PAUSED and raises an ESCALATION — the owner's decision, not another retry.
// A paused ticket refuses every further attempt until the explicit `resume`,
// and a resume that leaves the ticket at its ceiling refuses too.
//
// THE REPORT (`wave_report`): the statuses, the evidence and the plan as
// Markdown. A `done` ticket without evidence, or done before its requires,
// is a NAMED process violation — the wave DoD (issue #2184) counts a naryad
// done only with its fact evidence.
//
// The builtins over this module stay Pure (the №316 role): no stderr line,
// no ledger record — the escalation is a VALUE the caller routes through the
// gated sinks itself (a caller-controlled string on stderr from a Pure row
// would be a clearance bypass by construction).
//
// THE POLYGON (the №1037 `set_reconcile` discipline): `set_limits_enforced`
// flips the anti-heroism enforcement off. The production code never calls
// it — the mutated mode exists so the battery can prove it observes the
// real behavior: with the limits off, the pause tests go RED.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::interpreter::values::{
    coded_error, CODE_WAVE_ATTEMPT, CODE_WAVE_CONTRACT, CODE_WAVE_CYCLE,
};

/// The anti-heroism default: a ticket without `max_attempts` gets three.
pub const DEFAULT_MAX_ATTEMPTS: u32 = 3;

/// The pause reasons (the closed vocabulary of `pause_reason`).
pub const PAUSE_ATTEMPTS: &str = "ATTEMPTS_EXHAUSTED";
pub const PAUSE_BUDGET: &str = "BUDGET_EXHAUSTED";
pub const PAUSE_MANUAL: &str = "MANUAL";

/// The wave verdicts (the closed vocabulary of `WavePlan::verdict`).
pub const VERDICT_DONE: &str = "done";
pub const VERDICT_PAUSED: &str = "paused";
pub const VERDICT_IN_PROGRESS: &str = "in_progress";

static LIMITS_ENFORCED: AtomicBool = AtomicBool::new(true);

/// The test seam (the №1037 `set_reconcile` form): flip the anti-heroism
/// enforcement. The production code never calls this — the polygon fixture
/// does (the mutated mode).
pub fn set_limits_enforced(on: bool) {
    LIMITS_ENFORCED.store(on, Ordering::SeqCst);
}

fn limits_enforced() -> bool {
    LIMITS_ENFORCED.load(Ordering::SeqCst)
}

/// The stored status vocabulary — CLOSED. `blocked` is not a status: it is
/// what the plan derives from an unmet `requires`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TicketStatus {
    #[default]
    Open,
    Doing,
    Done,
    Paused,
}

impl TicketStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            TicketStatus::Open => "open",
            TicketStatus::Doing => "doing",
            TicketStatus::Done => "done",
            TicketStatus::Paused => "paused",
        }
    }
}

/// One ticket (a naryad) of the wave. Unknown keys refuse: a typo in
/// `max_attempts` must not silently remove the limit.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveTicket {
    /// The wave-unique key (`requires`, attempts and reports name tickets by it).
    pub id: String,
    #[serde(default)]
    pub title: String,
    #[serde(default)]
    pub status: TicketStatus,
    /// The ids that must be `done` before this ticket may be worked on.
    #[serde(default)]
    pub requires: Vec<String>,
    #[serde(default, deserialize_with = "whole_number")]
    pub attempts: u32,
    /// The attempt ceiling; >= 1 (there is no unlimited ticket).
    #[serde(default = "default_max_attempts", deserialize_with = "whole_number")]
    pub max_attempts: u32,
    /// The budget spent by the recorded attempts (the unit is the caller's).
    #[serde(default)]
    pub budget_spent: f64,
    /// The budget ceiling; `0` (or absent) = no budget limit.
    #[serde(default)]
    pub budget_limit: f64,
    /// `""` (unranked) or `P0`..`P9` — the order inside one level.
    #[serde(default)]
    pub priority: String,
    /// The fact evidence: the PR, the CI run, the merge commit.
    #[serde(default)]
    pub evidence: Vec<String>,
    /// Why the ticket is paused: `ATTEMPTS_EXHAUSTED` | `BUDGET_EXHAUSTED`
    /// (the runtime sets these) | `MANUAL` (paused by hand); `""` otherwise.
    #[serde(default)]
    pub pause_reason: String,
}

fn default_max_attempts() -> u32 {
    DEFAULT_MAX_ATTEMPTS
}

/// A count reads a WHOLE NUMBER in either JSON spelling. Metalogos numbers
/// are f64, so `json_encode` writes `3.0` where the library writes `3` — and
/// a carrier that has crossed a JSON-speaking boundary (the MCP tools take
/// Strings) comes back in that spelling. The schema promises a whole number
/// of attempts, not a token for it; a fraction still refuses.
fn whole_number<'de, D>(deserializer: D) -> Result<u32, D::Error>
where
    D: serde::Deserializer<'de>,
{
    let raw = serde_json::Value::deserialize(deserializer)?;
    whole_u32(&raw).ok_or_else(|| not_whole(&raw))
}

/// The same reading for an optional count (`null` or an absent key = none).
fn optional_whole_number<'de, D>(deserializer: D) -> Result<Option<u32>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match serde_json::Value::deserialize(deserializer)? {
        serde_json::Value::Null => Ok(None),
        raw => whole_u32(&raw).map(Some).ok_or_else(|| not_whole(&raw)),
    }
}

fn whole_u32(raw: &serde_json::Value) -> Option<u32> {
    let number = raw.as_number()?;
    if let Some(u) = number.as_u64() {
        return u32::try_from(u).ok();
    }
    // `u32::MAX as f64` rounds UP to 2^32, hence the try_from on the tail.
    let f = number.as_f64()?;
    if f.fract() != 0.0 || !(0.0..=u32::MAX as f64).contains(&f) {
        return None;
    }
    u32::try_from(f as u64).ok()
}

fn not_whole<E: serde::de::Error>(raw: &serde_json::Value) -> E {
    serde::de::Error::custom(format!(
        "expected a whole number from 0 to {}, got {}",
        u32::MAX,
        raw
    ))
}

/// One recorded attempt — the ONLY way the runtime moves a ticket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WaveAttempt {
    pub ticket: String,
    pub outcome: AttemptOutcome,
    /// The budget this attempt spent (`ok` and `fail`).
    #[serde(default)]
    pub cost: f64,
    /// The fact evidence to attach (`ok`).
    #[serde(default)]
    pub evidence: String,
    /// The new attempt ceiling (`resume`).
    #[serde(default, deserialize_with = "optional_whole_number")]
    pub max_attempts: Option<u32>,
    /// The new budget ceiling (`resume`).
    #[serde(default)]
    pub budget_limit: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AttemptOutcome {
    /// The attempt succeeded: the ticket is `done`.
    Ok,
    /// The attempt failed: the attempts (and the budget) advance.
    Fail,
    /// The owner's decision that ends a pause.
    Resume,
}

/// A ticket whose `requires` are not all `done`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BlockedTicket {
    pub id: String,
    pub waiting_for: Vec<String>,
}

/// A paused ticket, as the owner sees it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Escalation {
    pub ticket: String,
    pub reason: String,
    pub attempts: u32,
    pub max_attempts: u32,
    pub budget_spent: f64,
    pub budget_limit: f64,
    /// THIS call is the one that paused the ticket (the loud edge).
    pub raised_now: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct WaveCounts {
    pub total: u32,
    pub done: u32,
    pub open: u32,
    pub doing: u32,
    pub blocked: u32,
    pub paused: u32,
}

/// The plan: the updated document plus everything derived from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WavePlan {
    /// The state carrier — the updated ticket list (the input order).
    pub tickets: Vec<WaveTicket>,
    /// `done` | `paused` | `in_progress`.
    pub verdict: String,
    /// The tickets a worker may take NOW (priority order inside the level).
    pub ready: Vec<String>,
    /// The topological levels of the not-done tickets; one level is the
    /// parallel-safe batch, level N waits for level N-1.
    pub levels: Vec<Vec<String>>,
    pub blocked: Vec<BlockedTicket>,
    /// Every paused ticket; `raised_now` marks the pause of THIS call.
    pub escalations: Vec<Escalation>,
    /// The no-parallel pairs among the not-done tickets: `A -> B`.
    pub edges: Vec<String>,
    /// The named process violations (done without evidence, done before
    /// its requires).
    pub violations: Vec<String>,
    pub counts: WaveCounts,
}

/// The wave document: the ordered ticket list, validated once at the edge.
#[derive(Debug, Clone, PartialEq)]
pub struct WaveDocument {
    pub tickets: Vec<WaveTicket>,
}

/// `P0`..`P9` → the rank; `""` → unranked; anything else is a contract fault.
fn priority_rank(priority: &str) -> Option<u8> {
    if priority.is_empty() {
        return None;
    }
    let bytes = priority.as_bytes();
    if bytes.len() == 2 && bytes[0] == b'P' && bytes[1].is_ascii_digit() {
        Some(bytes[1] - b'0')
    } else {
        Some(u8::MAX)
    }
}

/// The sort key inside one level: the ranked tickets first, then the input order.
fn level_key(ticket: &WaveTicket, position: usize) -> (u8, usize) {
    (priority_rank(&ticket.priority).unwrap_or(10), position)
}

fn id_index(tickets: &[WaveTicket]) -> HashMap<&str, usize> {
    tickets
        .iter()
        .enumerate()
        .map(|(i, t)| (t.id.as_str(), i))
        .collect()
}

/// The ceiling a not-done ticket has reached, if any.
fn exhausted(ticket: &WaveTicket) -> Option<&'static str> {
    if !limits_enforced() {
        return None;
    }
    if ticket.attempts >= ticket.max_attempts {
        Some(PAUSE_ATTEMPTS)
    } else if ticket.budget_limit > 0.0 && ticket.budget_spent >= ticket.budget_limit {
        Some(PAUSE_BUDGET)
    } else {
        None
    }
}

/// The reason a paused ticket is shown with: an empty one IS the manual
/// pause (the plan normalizes it the same way).
fn reason_text(ticket: &WaveTicket) -> &str {
    if ticket.pause_reason.is_empty() {
        PAUSE_MANUAL
    } else {
        ticket.pause_reason.as_str()
    }
}

/// The cycle walk over the WHOLE document (a cycle among done tickets is
/// still an order no wave can have had). Names the path, not the leftover.
fn find_cycle(tickets: &[WaveTicket]) -> Result<(), String> {
    let index = id_index(tickets);
    // 0 = unvisited, 1 = on the stack, 2 = finished
    let mut state = vec![0u8; tickets.len()];
    for start in 0..tickets.len() {
        if state[start] != 0 {
            continue;
        }
        state[start] = 1;
        let mut frames: Vec<(usize, usize)> = vec![(start, 0)];
        while let Some(&(node, k)) = frames.last() {
            if k < tickets[node].requires.len() {
                let next = index[tickets[node].requires[k].as_str()];
                if let Some(frame) = frames.last_mut() {
                    frame.1 += 1;
                }
                match state[next] {
                    0 => {
                        state[next] = 1;
                        frames.push((next, 0));
                    }
                    1 => {
                        let from = frames.iter().position(|(n, _)| *n == next).unwrap_or(0);
                        let mut path: Vec<String> = frames[from..]
                            .iter()
                            .map(|(n, _)| tickets[*n].id.clone())
                            .collect();
                        path.push(tickets[next].id.clone());
                        return Err(coded_error(
                            CODE_WAVE_CYCLE,
                            format!(
                                "the wave is not a DAG — the requires cycle: {}",
                                path.join(" -> ")
                            ),
                        ));
                    }
                    _ => {}
                }
            } else {
                state[node] = 2;
                frames.pop();
            }
        }
    }
    Ok(())
}

impl WaveDocument {
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        let value: serde_json::Value = serde_json::from_str(text).map_err(|e| {
            coded_error(
                CODE_WAVE_CONTRACT,
                format!("the wave document is not JSON: {}", e),
            )
        })?;
        Self::from_json_value(&value)
    }

    /// The one parser of the ticket schema: the JSON text form and the
    /// in-language List-of-Structs form both deserialize through here.
    pub fn from_json_value(value: &serde_json::Value) -> Result<Self, String> {
        let items = value.as_array().ok_or_else(|| {
            coded_error(
                CODE_WAVE_CONTRACT,
                "the wave document is a JSON ARRAY of ticket objects",
            )
        })?;
        let mut tickets = Vec::with_capacity(items.len());
        for (i, item) in items.iter().enumerate() {
            let name = item
                .get("id")
                .and_then(|v| v.as_str())
                .map(|id| format!(" '{}'", id))
                .unwrap_or_else(|| format!(" #{}", i));
            let ticket: WaveTicket = serde_json::from_value(item.clone())
                .map_err(|e| coded_error(CODE_WAVE_CONTRACT, format!("ticket{}: {}", name, e)))?;
            tickets.push(ticket);
        }
        let doc = WaveDocument { tickets };
        doc.validate()?;
        Ok(doc)
    }

    pub fn to_json_value(&self) -> serde_json::Value {
        serde_json::to_value(&self.tickets).unwrap_or(serde_json::Value::Null)
    }

    /// The schema and the DAG checks every entry point repeats (the plan
    /// and the attempt both start here — a hand-edited document is judged
    /// by the same rules).
    pub fn validate(&self) -> Result<(), String> {
        if self.tickets.is_empty() {
            return Err(coded_error(
                CODE_WAVE_CONTRACT,
                "the wave document is empty — a wave carries at least one ticket",
            ));
        }
        let mut seen: HashMap<&str, usize> = HashMap::with_capacity(self.tickets.len());
        for (i, t) in self.tickets.iter().enumerate() {
            if t.id.trim().is_empty() {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!("ticket #{}: the id is required (a non-empty string)", i),
                ));
            }
            if seen.insert(t.id.as_str(), i).is_some() {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': the id repeats — ids are the wave's keys (requires, attempts)",
                        t.id
                    ),
                ));
            }
            if t.max_attempts == 0 {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': max_attempts must be >= 1 — there is no unlimited ticket",
                        t.id
                    ),
                ));
            }
            if !t.budget_spent.is_finite()
                || !t.budget_limit.is_finite()
                || t.budget_spent < 0.0
                || t.budget_limit < 0.0
            {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': budget_spent and budget_limit are non-negative finite numbers",
                        t.id
                    ),
                ));
            }
            if priority_rank(&t.priority) == Some(u8::MAX) {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': priority '{}' is not in the closed vocabulary — \"\" or P0..P9",
                        t.id, t.priority
                    ),
                ));
            }
            // The pause vocabulary is CLOSED, and only a paused ticket
            // carries a reason: a typo must not invent a third limit, and a
            // stale reason on a working ticket must not read as a pause.
            let reason_known = t.pause_reason.is_empty()
                || t.pause_reason == PAUSE_MANUAL
                || t.pause_reason == PAUSE_ATTEMPTS
                || t.pause_reason == PAUSE_BUDGET;
            if !reason_known {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': pause_reason '{}' is not in the closed vocabulary — \"\", MANUAL, ATTEMPTS_EXHAUSTED or BUDGET_EXHAUSTED",
                        t.id, t.pause_reason
                    ),
                ));
            }
            if !t.pause_reason.is_empty() && t.status != TicketStatus::Paused {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': pause_reason '{}' is carried only by a paused ticket — the status is {}",
                        t.id,
                        t.pause_reason,
                        t.status.as_str()
                    ),
                ));
            }
        }
        for t in &self.tickets {
            for r in &t.requires {
                if !seen.contains_key(r.as_str()) {
                    return Err(coded_error(
                        CODE_WAVE_CONTRACT,
                        format!(
                            "ticket '{}' requires unknown ticket '{}' — every requires entry names a ticket of the same wave",
                            t.id, r
                        ),
                    ));
                }
            }
        }
        find_cycle(&self.tickets)
    }

    /// Record one attempt; returns the updated document, or refuses without
    /// changing anything (the caller's document is never mutated in place).
    pub fn apply_attempt(&self, attempt: &WaveAttempt) -> Result<WaveDocument, String> {
        self.validate()?;
        if !(attempt.cost.is_finite() && attempt.cost >= 0.0) {
            return Err(coded_error(
                CODE_WAVE_CONTRACT,
                "the attempt cost is a non-negative finite number",
            ));
        }
        let index = id_index(&self.tickets);
        let position = index.get(attempt.ticket.as_str()).copied();
        let mut tickets = self.tickets.clone();
        let i = position.ok_or_else(|| {
            coded_error(
                CODE_WAVE_ATTEMPT,
                format!(
                    "unknown ticket '{}' — the attempt names a ticket of the wave",
                    attempt.ticket
                ),
            )
        })?;
        let id = attempt.ticket.clone();
        if matches!(attempt.outcome, AttemptOutcome::Ok | AttemptOutcome::Fail) {
            if tickets[i].status == TicketStatus::Paused {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "ticket '{}' is paused ({}): the owner's decision is required — resume it explicitly; another attempt is the heroism the limit exists to stop",
                        id,
                        reason_text(&tickets[i])
                    ),
                ));
            }
            if tickets[i].status == TicketStatus::Done {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "ticket '{}' is done — a further attempt would rewrite a settled ticket",
                        id
                    ),
                ));
            }
            // A caller holding a STALE carrier (the document from before
            // the pause) reaches this line: the ceiling is judged on the
            // numbers, not on the status the caller may not have taken.
            if let Some(reason) = exhausted(&tickets[i]) {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "ticket '{}' is at its ceiling ({}) — the owner's decision is required: resume it with a new ceiling; another attempt is the heroism the limit exists to stop",
                        id, reason
                    ),
                ));
            }
            let unmet: Vec<String> = tickets[i]
                .requires
                .iter()
                .filter(|r| tickets[index[r.as_str()]].status != TicketStatus::Done)
                .cloned()
                .collect();
            if !unmet.is_empty() {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "ticket '{}' is BLOCKED — its requires are not done: {} (the order is the plan's, not the worker's)",
                        id,
                        unmet.join(", ")
                    ),
                ));
            }
            let t = &mut tickets[i];
            t.attempts += 1;
            t.budget_spent += attempt.cost;
            match attempt.outcome {
                AttemptOutcome::Ok => {
                    t.status = TicketStatus::Done;
                    let evidence = attempt.evidence.trim();
                    if !evidence.is_empty() && !t.evidence.iter().any(|e| e == evidence) {
                        t.evidence.push(evidence.to_string());
                    }
                }
                AttemptOutcome::Fail => t.status = TicketStatus::Doing,
                AttemptOutcome::Resume => {}
            }
        } else {
            if tickets[i].status != TicketStatus::Paused {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "ticket '{}' is not paused — resume names a paused ticket",
                        id
                    ),
                ));
            }
            let t = &mut tickets[i];
            if let Some(max_attempts) = attempt.max_attempts {
                t.max_attempts = max_attempts;
            }
            if let Some(budget_limit) = attempt.budget_limit {
                t.budget_limit = budget_limit;
            }
            if t.max_attempts == 0 {
                return Err(coded_error(
                    CODE_WAVE_CONTRACT,
                    format!(
                        "ticket '{}': max_attempts must be >= 1 — there is no unlimited ticket",
                        id
                    ),
                ));
            }
            t.status = TicketStatus::Open;
            t.pause_reason.clear();
            // The limits re-judge the ticket: a resume that changes nothing
            // is the heroism in its polite form.
            if let Some(reason) = exhausted(t) {
                return Err(coded_error(
                    CODE_WAVE_ATTEMPT,
                    format!(
                        "the resume of '{}' changes nothing — the ticket is still at its ceiling ({}): raise max_attempts above the spent attempts ({}) or the budget_limit above the spent budget ({})",
                        id, reason, t.attempts, t.budget_spent
                    ),
                ));
            }
        }
        let doc = WaveDocument { tickets };
        doc.validate()?;
        Ok(doc)
    }

    /// The plan over the document (after the optional attempt).
    pub fn plan_with_attempt(&self, attempt: Option<&WaveAttempt>) -> Result<WavePlan, String> {
        let doc = match attempt {
            Some(a) => self.apply_attempt(a)?,
            None => self.clone(),
        };
        doc.plan()
    }

    pub fn plan(&self) -> Result<WavePlan, String> {
        self.validate()?;
        let mut tickets = self.tickets.clone();
        let mut raised_now = vec![false; tickets.len()];
        for (i, t) in tickets.iter_mut().enumerate() {
            match t.status {
                TicketStatus::Done => {}
                TicketStatus::Paused => {
                    if t.pause_reason.is_empty() {
                        t.pause_reason = PAUSE_MANUAL.to_string();
                    }
                }
                TicketStatus::Open | TicketStatus::Doing => {
                    if let Some(reason) = exhausted(t) {
                        t.status = TicketStatus::Paused;
                        t.pause_reason = reason.to_string();
                        raised_now[i] = true;
                    }
                }
            }
        }
        let index = id_index(&tickets);
        // The finish order of the DFS: a ticket lands AFTER every ticket it
        // requires, so one forward pass settles the levels (no recursion —
        // a long chain cannot touch the stack).
        let mut state = vec![0u8; tickets.len()];
        let mut order: Vec<usize> = Vec::with_capacity(tickets.len());
        for start in 0..tickets.len() {
            if state[start] != 0 {
                continue;
            }
            state[start] = 1;
            let mut frames: Vec<(usize, usize)> = vec![(start, 0)];
            while let Some(&(node, k)) = frames.last() {
                if k < tickets[node].requires.len() {
                    let next = index[tickets[node].requires[k].as_str()];
                    if let Some(frame) = frames.last_mut() {
                        frame.1 += 1;
                    }
                    if state[next] == 0 {
                        state[next] = 1;
                        frames.push((next, 0));
                    }
                } else {
                    state[node] = 2;
                    order.push(node);
                    frames.pop();
                }
            }
        }
        let mut depth = vec![0u32; tickets.len()];
        for &i in &order {
            depth[i] = tickets[i]
                .requires
                .iter()
                .filter(|r| tickets[index[r.as_str()]].status != TicketStatus::Done)
                .map(|r| depth[index[r.as_str()]] + 1)
                .max()
                .unwrap_or(0);
        }
        // The levels are the NOT-done tickets' — a finished wave has no
        // levels left (never one empty batch).
        let level_count = tickets
            .iter()
            .enumerate()
            .filter(|(_, t)| t.status != TicketStatus::Done)
            .map(|(i, _)| depth[i])
            .max()
            .map(|d| d as usize + 1)
            .unwrap_or(0);
        let mut levels: Vec<Vec<usize>> = vec![Vec::new(); level_count];
        for (i, t) in tickets.iter().enumerate() {
            if t.status != TicketStatus::Done {
                levels[depth[i] as usize].push(i);
            }
        }
        for level in &mut levels {
            level.sort_by_key(|&i| level_key(&tickets[i], i));
        }

        let mut blocked = Vec::new();
        let mut escalations = Vec::new();
        let mut edges = Vec::new();
        let mut violations = Vec::new();
        let mut counts = WaveCounts {
            total: tickets.len() as u32,
            ..WaveCounts::default()
        };
        for (i, t) in tickets.iter().enumerate() {
            let waiting_for: Vec<String> = t
                .requires
                .iter()
                .filter(|r| tickets[index[r.as_str()]].status != TicketStatus::Done)
                .cloned()
                .collect();
            for r in &waiting_for {
                edges.push(format!("{} -> {}", r, t.id));
            }
            match t.status {
                TicketStatus::Done => {
                    counts.done += 1;
                    if t.evidence.is_empty() {
                        violations.push(format!(
                            "{}: done without evidence — the wave DoD (issue #2184) counts a naryad done only with its fact evidence (the PR, the CI run, the merge commit)",
                            t.id
                        ));
                    }
                    if !waiting_for.is_empty() {
                        violations.push(format!(
                            "{}: done before its requires were done: {}",
                            t.id,
                            waiting_for.join(", ")
                        ));
                    }
                }
                TicketStatus::Paused => {
                    counts.paused += 1;
                    escalations.push(Escalation {
                        ticket: t.id.clone(),
                        reason: t.pause_reason.clone(),
                        attempts: t.attempts,
                        max_attempts: t.max_attempts,
                        budget_spent: t.budget_spent,
                        budget_limit: t.budget_limit,
                        raised_now: raised_now[i],
                    });
                }
                TicketStatus::Open | TicketStatus::Doing => {
                    if waiting_for.is_empty() {
                        if t.status == TicketStatus::Open {
                            counts.open += 1;
                        } else {
                            counts.doing += 1;
                        }
                    } else {
                        counts.blocked += 1;
                        blocked.push(BlockedTicket {
                            id: t.id.clone(),
                            waiting_for,
                        });
                    }
                }
            }
        }
        let ready = levels
            .first()
            .map(|first| {
                first
                    .iter()
                    .filter(|&&i| {
                        matches!(tickets[i].status, TicketStatus::Open | TicketStatus::Doing)
                    })
                    .map(|&i| tickets[i].id.clone())
                    .collect()
            })
            .unwrap_or_default();
        let verdict = if counts.done == counts.total {
            VERDICT_DONE
        } else if counts.paused > 0 {
            VERDICT_PAUSED
        } else {
            VERDICT_IN_PROGRESS
        };
        let level_names: Vec<Vec<String>> = levels
            .iter()
            .map(|level| level.iter().map(|&i| tickets[i].id.clone()).collect())
            .collect();
        Ok(WavePlan {
            tickets,
            verdict: verdict.to_string(),
            ready,
            levels: level_names,
            blocked,
            escalations,
            edges,
            violations,
            counts,
        })
    }

    /// The Markdown wave report (the plan refused = the report refused).
    pub fn report_markdown(&self, name: &str) -> Result<String, String> {
        let plan = self.plan()?;
        Ok(render_markdown(&plan, name))
    }
}

impl WaveAttempt {
    pub fn from_json_value(value: &serde_json::Value) -> Result<Self, String> {
        serde_json::from_value(value.clone()).map_err(|e| {
            coded_error(
                CODE_WAVE_CONTRACT,
                format!(
                    "the attempt is an object {{ticket, outcome: ok|fail|resume, cost?, evidence?, max_attempts?, budget_limit?}}: {}",
                    e
                ),
            )
        })
    }
}

/// A Markdown table cell / list item: one line, no raw pipes.
fn md_cell(text: &str) -> String {
    let flat: String = text
        .split(['\n', '\r'])
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ");
    flat.replace('|', "\\|")
}

/// `12` for a whole number, `12.5` otherwise (attempts and budgets read as
/// counts, not floats).
fn num(value: f64) -> String {
    if value.is_finite() && value == value.trunc() && value.abs() < 9.0e15 {
        format!("{}", value as i64)
    } else {
        format!("{}", value)
    }
}

fn budget_text(spent: f64, limit: f64) -> String {
    if limit > 0.0 {
        format!("{}/{}", num(spent), num(limit))
    } else {
        num(spent)
    }
}

/// The order section lines: one level = the parallel-safe batch, each
/// ticket marked when it is paused or blocked.
fn order_lines(plan: &WavePlan) -> Vec<String> {
    let by_id: HashMap<&str, &WaveTicket> =
        plan.tickets.iter().map(|t| (t.id.as_str(), t)).collect();
    plan.levels
        .iter()
        .enumerate()
        .map(|(n, level)| {
            let names: Vec<String> = level
                .iter()
                .map(|id| {
                    let paused = by_id
                        .get(id.as_str())
                        .copied()
                        .filter(|t| t.status == TicketStatus::Paused)
                        .map(|t| format!(" (paused: {})", t.pause_reason));
                    let blocked =
                        plan.blocked.iter().find(|b| &b.id == id).map(|b| {
                            format!(" (blocked: waiting for {})", b.waiting_for.join(", "))
                        });
                    format!("{}{}", md_cell(id), paused.or(blocked).unwrap_or_default())
                })
                .collect();
            format!(
                "- level {} ({}): {}",
                n,
                if n == 0 {
                    "take now"
                } else {
                    "after the previous level"
                },
                names.join(", ")
            )
        })
        .collect()
}

/// The escalation lines (one per paused ticket): the owner's item.
fn escalation_lines(plan: &WavePlan) -> Vec<String> {
    plan.escalations
        .iter()
        .map(|e| {
            format!(
                "{} — {} (attempts {}/{}, budget {}){} — paused; the owner's decision is required: resume with a new ceiling, or re-scope",
                md_cell(&e.ticket),
                e.reason,
                e.attempts,
                e.max_attempts,
                budget_text(e.budget_spent, e.budget_limit),
                if e.raised_now { " RAISED NOW" } else { "" }
            )
        })
        .collect()
}

/// A labelled list: `label: none` when empty, else `label:` + the
/// indented items (one per line — an item is a sentence, not a word).
fn item_list(label: &str, items: &[String]) -> String {
    if items.is_empty() {
        return format!("{label}: none\n");
    }
    let mut out = format!("{label}:\n");
    for item in items {
        out.push_str(&format!("  - {}\n", item));
    }
    out
}

impl WavePlan {
    /// The human summary the `mlog wave plan` CLI prints: the verdict,
    /// the counts, the ready set, the order and what needs the owner.
    pub fn summary(&self) -> String {
        let c = self.counts;
        let mut out = format!(
            "verdict: {}\ntickets: {} — done {} · doing {} · open {} · blocked {} · paused {}\n",
            self.verdict, c.total, c.done, c.doing, c.open, c.blocked, c.paused
        );
        out.push_str(&item_list("ready", &self.ready));
        if self.levels.is_empty() {
            out.push_str("order: every ticket is done\n");
        }
        for line in order_lines(self) {
            out.push_str(&line);
            out.push('\n');
        }
        out.push_str(&item_list("escalations", &escalation_lines(self)));
        out.push_str(&item_list("violations", &self.violations));
        out
    }
}

/// Render the plan as the wave report.
pub fn render_markdown(plan: &WavePlan, name: &str) -> String {
    let title = md_cell(name);
    let mut out = String::new();
    out.push_str(&format!("# Wave report — {}\n\n", title));
    match plan.verdict.as_str() {
        VERDICT_DONE => out.push_str("**Verdict:** DONE\n\n"),
        VERDICT_PAUSED => out.push_str(&format!(
            "**Verdict:** PAUSED — {} escalation(s) outstanding; the owner's decision is required\n\n",
            plan.escalations.len()
        )),
        _ => out.push_str("**Verdict:** IN PROGRESS\n\n"),
    }
    let c = plan.counts;
    out.push_str(&format!(
        "Tickets: {} — done {} · doing {} · open {} · blocked {} · paused {}\n\n",
        c.total, c.done, c.doing, c.open, c.blocked, c.paused
    ));

    out.push_str("## Status\n\n");
    out.push_str("| Ticket | Title | Status | Attempts | Budget | Requires | Evidence |\n");
    out.push_str("|---|---|---|---|---|---|---|\n");
    for t in &plan.tickets {
        let status = if t.status == TicketStatus::Paused {
            format!("{} ({})", t.status.as_str(), t.pause_reason)
        } else {
            t.status.as_str().to_string()
        };
        out.push_str(&format!(
            "| {} | {} | {} | {}/{} | {} | {} | {} |\n",
            md_cell(&t.id),
            md_cell(&t.title),
            md_cell(&status),
            t.attempts,
            t.max_attempts,
            budget_text(t.budget_spent, t.budget_limit),
            if t.requires.is_empty() {
                "—".to_string()
            } else {
                md_cell(&t.requires.join(", "))
            },
            t.evidence.len()
        ));
    }
    out.push('\n');

    out.push_str("## Order\n\n");
    if plan.levels.is_empty() {
        out.push_str("_none_ — every ticket is done\n");
    }
    for line in order_lines(plan) {
        out.push_str(&line);
        out.push('\n');
    }
    out.push('\n');

    out.push_str("## Escalations\n\n");
    if plan.escalations.is_empty() {
        out.push_str("_none_\n");
    }
    for line in escalation_lines(plan) {
        out.push_str(&format!("- {}\n", line));
    }
    out.push('\n');

    out.push_str("## Evidence\n\n");
    let evidenced: Vec<(String, Vec<String>)> = plan
        .tickets
        .iter()
        .filter(|t| !t.evidence.is_empty())
        .map(|t| (t.id.clone(), t.evidence.clone()))
        .collect();
    if evidenced.is_empty() {
        out.push_str("_none_\n");
    }
    for (id, items) in &evidenced {
        out.push_str(&format!("- {}:\n", md_cell(id)));
        for item in items {
            out.push_str(&format!("  - {}\n", md_cell(item)));
        }
    }
    out.push('\n');

    out.push_str("## Violations\n\n");
    if plan.violations.is_empty() {
        out.push_str("_none_\n");
    }
    for v in &plan.violations {
        out.push_str(&format!("- {}\n", md_cell(v)));
    }
    out
}
