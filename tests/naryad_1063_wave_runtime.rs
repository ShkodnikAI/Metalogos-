// ── tests/naryad_1063_wave_runtime.rs ─────────────────────────────────
// Naryad №1063 (MX-003, issue #2213, ADR-0235): the wave runtime —
// `wave_plan` / `wave_report`.
//
// THE CONTRACTS (the «сделано, когда» pins of the naryad):
//  (a) DAG: a `requires` cycle is the loud `[WAVE_CYCLE]` refusal naming
//      the path; a ticket whose `requires` are not done is BLOCKED — it
//      never reaches `ready`, and an attempt on it is refused.
//  (b) Anti-heroism: the attempt limit (the default is three) and the
//      budget limit PAUSE the ticket and raise the escalation — the
//      positive control; below the ceiling nothing pauses — the negative
//      control; with the limits off (`set_limits_enforced(false)`) the
//      positive control goes RED — the polygon (the №1037 discipline).
//  (c) `wave_report` is Markdown: the statuses, the evidence, the order,
//      the escalations and the NAMED violations.
//  (d) Both lanes: the rows agree on TW and VM; the three codes classify
//      in `try` on both; a Pure row does not launder a label.
//
// MUTATION CONTRACTS (each pin names the change that turns it red):
//  - delete the `find_cycle` call in `WaveDocument::validate` → the cycle
//    tests go red (the document is accepted; the level pass never ends or
//    the levels are wrong);
//  - drop the `waiting_for.is_empty()` guard on `ready` → the blocked
//    tests go red (a blocked ticket reaches `ready`);
//  - drop the `Paused`/ceiling refusals in `apply_attempt` → the paused
//    tests go red (the fourth attempt is recorded);
//  - make `exhausted` return `None` unconditionally → the positive
//    control goes red (that IS the polygon fixture below, by the seam);
//  - classify `wave_report` with a public output label in the
//    classification table → the label test goes red.
//
// The file is serialized whole: `plan()` reads the process-global seam.

use std::path::Path;
use std::sync::{Mutex, MutexGuard};

use metalogos::waves::{
    TicketStatus, WaveAttempt, WaveDocument, WavePlan, WaveTicket, PAUSE_ATTEMPTS, PAUSE_BUDGET,
    PAUSE_MANUAL, VERDICT_DONE, VERDICT_IN_PROGRESS, VERDICT_PAUSED,
};

static FILE_LOCK: Mutex<()> = Mutex::new(());

fn lock_file() -> MutexGuard<'static, ()> {
    FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A four-ticket wave: core → {a (P1), b (P0)} → c.
const WAVE: &str = r#"[
  {"id": "core", "title": "Core", "priority": "P0"},
  {"id": "a", "title": "A", "requires": ["core"], "priority": "P1"},
  {"id": "b", "title": "B", "requires": ["core"], "priority": "P0"},
  {"id": "c", "title": "C", "requires": ["a", "b"]}
]"#;

fn doc(json: &str) -> WaveDocument {
    WaveDocument::from_json_str(json).expect("the wave document parses")
}

fn plan(json: &str) -> WavePlan {
    doc(json).plan().expect("the wave document plans")
}

/// The document AND the event are judged here: a refusal of either one
/// is the caller's `[WAVE_*]` error (the helpers never panic on a refusal).
fn apply_value(json: &str, event: &serde_json::Value) -> Result<WavePlan, String> {
    let current = WaveDocument::from_json_str(json)?;
    let event = WaveAttempt::from_json_value(event)?;
    current.plan_with_attempt(Some(&event))
}

fn apply(json: &str, attempt_json: &str) -> Result<WavePlan, String> {
    apply_value(
        json,
        &serde_json::from_str(attempt_json).expect("the attempt is JSON"),
    )
}

fn ticket<'a>(plan: &'a WavePlan, id: &str) -> &'a WaveTicket {
    plan.tickets
        .iter()
        .find(|t| t.id == id)
        .unwrap_or_else(|| panic!("ticket '{}' is in the plan", id))
}

fn strs(items: &[String]) -> Vec<&str> {
    items.iter().map(String::as_str).collect()
}

fn strs2(levels: &[Vec<String>]) -> Vec<Vec<&str>> {
    levels.iter().map(|l| strs(l)).collect()
}

fn fail() -> &'static str {
    r#"{"ticket": "t", "outcome": "fail"}"#
}

// ── (a) The DAG contract ───────────────────────────────────────────────

#[test]
fn n1063_plan_orders_the_dag_and_bans_the_parallel_pairs() {
    let _lock = lock_file();
    let p = plan(WAVE);
    // The order: one level = the parallel-safe batch; inside a level the
    // ranked tickets first (b is P0, a is P1), then the input order.
    assert_eq!(
        strs2(&p.levels),
        vec![vec!["core"], vec!["b", "a"], vec!["c"]]
    );
    assert_eq!(strs(&p.ready), vec!["core"]);
    // The no-parallel pairs, built BEFORE any execution decision.
    assert_eq!(
        strs(&p.edges),
        vec!["core -> a", "core -> b", "a -> c", "b -> c"]
    );
    assert_eq!(p.verdict, VERDICT_IN_PROGRESS);
    assert!(p.escalations.is_empty(), "nothing is paused yet");
    assert!(p.violations.is_empty(), "nothing is done yet");
    // Blocked is DERIVED from the unmet requires, never a stored status.
    let blocked: Vec<(&str, Vec<&str>)> = p
        .blocked
        .iter()
        .map(|b| (b.id.as_str(), strs(&b.waiting_for)))
        .collect();
    assert_eq!(
        blocked,
        vec![
            ("a", vec!["core"]),
            ("b", vec!["core"]),
            ("c", vec!["a", "b"])
        ]
    );
    let c = p.counts;
    assert_eq!(
        (c.total, c.done, c.open, c.doing, c.blocked, c.paused),
        (4, 0, 1, 0, 3, 0)
    );
}

#[test]
fn n1063_unmet_requires_block_the_ticket_until_they_are_done() {
    let _lock = lock_file();
    // An attempt on a blocked ticket is refused: the order is the plan's.
    let err = apply(
        WAVE,
        r#"{"ticket": "c", "outcome": "ok", "evidence": "PR #9"}"#,
    )
    .expect_err("an attempt on a blocked ticket must refuse");
    assert!(err.starts_with("[WAVE_ATTEMPT] "), "{}", err);
    assert!(err.contains("is BLOCKED"), "{}", err);
    assert!(
        err.contains("a, b"),
        "the unmet requires are named: {}",
        err
    );
    // core done → it leaves the levels; a and b are ready; c is still blocked.
    let p = apply(
        WAVE,
        r#"{"ticket": "core", "outcome": "ok", "evidence": "PR #1, run 11, merge 41c0de"}"#,
    )
    .expect("core is ready — the attempt records");
    assert_eq!(ticket(&p, "core").status, TicketStatus::Done);
    assert_eq!(strs2(&p.levels), vec![vec!["b", "a"], vec!["c"]]);
    assert_eq!(strs(&p.ready), vec!["b", "a"]);
    assert_eq!(strs(&p.edges), vec!["a -> c", "b -> c"]);
    let blocked: Vec<(&str, Vec<&str>)> = p
        .blocked
        .iter()
        .map(|b| (b.id.as_str(), strs(&b.waiting_for)))
        .collect();
    assert_eq!(blocked, vec![("c", vec!["a", "b"])]);
    let c = p.counts;
    assert_eq!((c.done, c.open, c.blocked), (1, 2, 1));
}

#[test]
fn n1063_the_levels_follow_the_updated_carrier_to_the_done_verdict() {
    let _lock = lock_file();
    // The state carrier is the ticket list: each call feeds the next.
    let mut carrier = serde_json::to_value(doc(WAVE).tickets).unwrap_or_default();
    for (id, _n) in [("core", 1), ("a", 2), ("b", 3), ("c", 4)] {
        let event =
            serde_json::json!({"ticket": id, "outcome": "ok", "evidence": format!("PR #{_n}")});
        let current = WaveDocument::from_json_value(&carrier).expect("the carrier parses");
        let p = current
            .plan_with_attempt(Some(
                &WaveAttempt::from_json_value(&event).expect("the event parses"),
            ))
            .expect("the in-order attempt records");
        carrier = serde_json::to_value(&p.tickets).unwrap_or_default();
    }
    let p = WaveDocument::from_json_value(&carrier)
        .expect("the carrier parses")
        .plan()
        .expect("the finished wave plans");
    assert_eq!(p.verdict, VERDICT_DONE);
    // A finished wave has NO levels left — never one empty batch.
    assert!(p.levels.is_empty(), "levels: {:?}", p.levels);
    assert!(p.ready.is_empty());
    assert!(p.blocked.is_empty() && p.edges.is_empty() && p.violations.is_empty());
    assert_eq!((p.counts.total, p.counts.done), (4, 4));
    // The JSON form and the carrier form are ONE schema.
    let again = WaveDocument::from_json_value(&carrier).expect("the carrier parses");
    assert_eq!(again.tickets, p.tickets);
}

#[test]
fn n1063_cycle_is_the_loud_refusal_naming_the_path() {
    let _lock = lock_file();
    // A three-node cycle: the path is named from the first repeated node.
    let three = r#"[
      {"id": "a", "requires": ["b"]},
      {"id": "b", "requires": ["c"]},
      {"id": "c", "requires": ["a"]}
    ]"#;
    let err = WaveDocument::from_json_str(three).expect_err("a cycle must refuse");
    assert!(err.starts_with("[WAVE_CYCLE] "), "{}", err);
    assert!(
        err.contains("a -> b -> c -> a"),
        "the path is named: {}",
        err
    );
    // A two-node cycle.
    let two = r#"[{"id": "x", "requires": ["y"]}, {"id": "y", "requires": ["x"]}]"#;
    let err = WaveDocument::from_json_str(two).expect_err("a two-node cycle must refuse");
    assert!(
        err.starts_with("[WAVE_CYCLE] ") && err.contains("x -> y -> x"),
        "{}",
        err
    );
    // A self-require.
    let err = WaveDocument::from_json_str(r#"[{"id": "me", "requires": ["me"]}]"#)
        .expect_err("a self-require must refuse");
    assert!(
        err.starts_with("[WAVE_CYCLE] ") && err.contains("me -> me"),
        "{}",
        err
    );
    // The cycle is refused from EVERY entry point — the attempt path too.
    let err = apply(
        three,
        r#"{"ticket": "a", "outcome": "ok", "evidence": "PR #1"}"#,
    )
    .expect_err("the attempt path judges the document by the same rule");
    assert!(err.starts_with("[WAVE_CYCLE] "), "{}", err);
    // Negative control: the same edges without the closing edge plan.
    let open = r#"[
      {"id": "a", "requires": ["b"]},
      {"id": "b", "requires": ["c"]},
      {"id": "c"}
    ]"#;
    assert_eq!(
        strs2(&plan(open).levels),
        vec![vec!["c"], vec!["b"], vec!["a"]]
    );
    // A diamond is not a cycle (the shared leaf is visited, not stacked).
    let diamond = r#"[
      {"id": "top", "requires": ["left", "right"]},
      {"id": "left", "requires": ["base"]},
      {"id": "right", "requires": ["base"]},
      {"id": "base"}
    ]"#;
    assert_eq!(
        strs2(&plan(diamond).levels),
        vec![vec!["base"], vec!["left", "right"], vec!["top"]]
    );
}

// ── The closed ticket schema ───────────────────────────────────────────

#[test]
fn n1063_the_ticket_schema_is_closed() {
    let _lock = lock_file();
    let refused = |json: &str, what: &str| {
        let err = WaveDocument::from_json_str(json)
            .err()
            .unwrap_or_else(|| panic!("{} must refuse", what));
        assert!(err.starts_with("[WAVE_CONTRACT] "), "{}: {}", what, err);
        err
    };
    // A typo in the ceiling key must not silently remove the limit.
    assert!(
        refused(r#"[{"id": "t", "max_attempt": 9}]"#, "an unknown key").contains("max_attempt")
    );
    refused(r#"[{"id": "t"}, {"id": "t"}]"#, "a repeated id");
    assert!(refused(
        r#"[{"id": "t", "requires": ["ghost"]}]"#,
        "an unknown requires"
    )
    .contains("ghost"));
    refused(r#"[{"id": "t", "max_attempts": 0}]"#, "max_attempts 0");
    refused(
        r#"[{"id": "t", "priority": "high"}]"#,
        "a priority outside P0..P9",
    );
    refused(
        r#"[{"id": "t", "status": "finished"}]"#,
        "a status outside the vocabulary",
    );
    refused(
        r#"[{"id": "t", "attempts": -1}]"#,
        "a negative attempt count",
    );
    refused(r#"[{"id": "t", "budget_limit": -5}]"#, "a negative budget");
    refused(r#"[{"id": ""}]"#, "an empty id");
    refused(r#"[{"title": "no id"}]"#, "a missing id");
    refused("[]", "an empty wave");
    refused(r#"{"id": "t"}"#, "an object instead of an array");
    refused(r#"["t"]"#, "a string instead of a ticket object");
    refused("not json at all", "not JSON");
    // The pause vocabulary is closed too, and only a paused ticket carries it.
    assert!(refused(
        r#"[{"id": "t", "status": "paused", "pause_reason": "ATTEMPTS_EXAUSTED"}]"#,
        "a pause_reason typo"
    )
    .contains("ATTEMPTS_EXAUSTED"));
    refused(
        r#"[{"id": "t", "status": "open", "pause_reason": "MANUAL"}]"#,
        "a reason on a working ticket",
    );
    // The attempt event is closed as well.
    for (event, what) in [
        (
            r#"{"ticket": "t", "outcome": "success"}"#,
            "an unknown outcome",
        ),
        (r#"{"ticket": "t"}"#, "a missing outcome"),
        (
            r#"{"ticket": "t", "outcome": "fail", "cost": -1}"#,
            "a negative cost",
        ),
        (
            r#"{"ticket": "t", "outcome": "fail", "evidnce": "PR #1"}"#,
            "an unknown attempt key",
        ),
    ] {
        let err = apply(r#"[{"id": "t"}]"#, event)
            .err()
            .unwrap_or_else(|| panic!("{}", what));
        assert!(err.starts_with("[WAVE_CONTRACT] "), "{}: {}", what, err);
    }
    let err = apply(
        r#"[{"id": "t"}]"#,
        r#"{"ticket": "ghost", "outcome": "fail"}"#,
    )
    .expect_err("an unknown ticket");
    assert!(
        err.starts_with("[WAVE_ATTEMPT] ") && err.contains("ghost"),
        "{}",
        err
    );
    // A document that does not parse refuses before the event is judged.
    let err =
        apply(r#"[{"id": "a", "requires": ["ghost"]}]"#, fail()).expect_err("the document refuses");
    assert!(err.starts_with("[WAVE_CONTRACT] "), "{}", err);
}

/// The MCP surface test found this one (naryad_1063_wave_surfaces): the
/// plan went out as `json_encode(plan.tickets)` and did not come back —
/// Metalogos numbers are f64, so the language writes `0.0` where the
/// library writes `0`, and a strict `u32` refused the carrier. A count is
/// a WHOLE NUMBER in either JSON spelling; a fraction still refuses.
#[test]
fn n1063_a_count_is_a_whole_number_in_either_json_spelling() {
    let _lock = lock_file();
    // `3.0` and `3` are one number: both spellings read the same.
    let document = doc(r#"[{"id": "t", "attempts": 2.0, "max_attempts": 3.0, "status": "doing"}]"#);
    assert_eq!(document.tickets[0].attempts, 2);
    assert_eq!(document.tickets[0].max_attempts, 3);
    let round = |json: &str| -> (u32, u32) {
        let t = &doc(json).tickets[0];
        (t.attempts, t.max_attempts)
    };
    assert_eq!(
        round(r#"[{"id": "t", "attempts": 7, "max_attempts": 9}]"#),
        (7, 9)
    );
    assert_eq!(
        round(r#"[{"id": "t", "attempts": 7.0, "max_attempts": 9}]"#),
        (7, 9)
    );
    // A resume names its new ceiling in either spelling too.
    let resumed = apply_value(
        r#"[{"id": "t", "status": "paused", "pause_reason": "MANUAL"}]"#,
        &serde_json::json!({"ticket": "t", "outcome": "resume", "max_attempts": 5.0}),
    )
    .expect("a whole-number ceiling resumes the ticket");
    assert_eq!(resumed.tickets[0].max_attempts, 5);
    // A fraction, a negative, an out-of-range number and a non-number refuse —
    // the leniency is about the SPELLING, never about the value.
    for (json, what) in [
        (r#"[{"id": "t", "attempts": 2.5}]"#, "a fractional count"),
        (r#"[{"id": "t", "attempts": -1.0}]"#, "a negative count"),
        (r#"[{"id": "t", "attempts": 1e10}]"#, "a count beyond u32"),
        (
            r#"[{"id": "t", "attempts": 4294967296.0}]"#,
            "2^32 — one past u32::MAX",
        ),
        (
            r#"[{"id": "t", "attempts": "3"}]"#,
            "a string where a count belongs",
        ),
        (
            r#"[{"id": "t", "attempts": true}]"#,
            "a boolean where a count belongs",
        ),
        (
            r#"[{"id": "t", "max_attempts": 2.5}]"#,
            "a fractional ceiling",
        ),
    ] {
        let err = WaveDocument::from_json_str(json)
            .err()
            .unwrap_or_else(|| panic!("{} must refuse", what));
        assert!(err.starts_with("[WAVE_CONTRACT] "), "{}: {}", what, err);
        assert!(err.contains("expected a whole number"), "{}: {}", what, err);
    }
    assert_eq!(
        round(r#"[{"id": "t", "attempts": 4294967295}]"#),
        (u32::MAX, 3),
        "u32::MAX itself is a whole number"
    );
    let err = apply(
        r#"[{"id": "t"}]"#,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 2.5}"#,
    )
    .expect_err("a fractional ceiling on resume refuses");
    assert!(
        err.starts_with("[WAVE_CONTRACT] ") && err.contains("expected a whole number"),
        "{}",
        err
    );
    // The library's own spelling still wins: what it serializes reads back.
    let text = serde_json::to_string(&doc(WAVE).tickets).unwrap_or_default();
    assert_eq!(doc(&text), doc(WAVE));
}

// ── (b) The anti-heroism contract ──────────────────────────────────────

/// The positive control as a verdict, not a panic: `Ok(())` when the
/// limit pauses the ticket on the third failed attempt, `Err(what
/// diverged)` otherwise. The polygon fixture runs the SAME body with the
/// limits off and reads the divergence.
fn positive_control() -> Result<(), String> {
    let mut carrier = serde_json::to_value(doc(r#"[{"id": "t"}]"#).tickets).unwrap_or_default();
    for n in 1..=3u32 {
        let current =
            WaveDocument::from_json_value(&carrier).map_err(|e| format!("attempt {n}: {e}"))?;
        let p = current
            .plan_with_attempt(Some(&WaveAttempt::from_json_value(
                &serde_json::from_str(fail()).expect("the event is JSON"),
            )?))
            .map_err(|e| format!("attempt {n} refused: {e}"))?;
        let t = ticket(&p, "t");
        if t.attempts != n {
            return Err(format!("attempt {n}: the counter reads {}", t.attempts));
        }
        if n < 3 {
            if t.status == TicketStatus::Paused {
                return Err(format!("attempt {n} (below the ceiling) paused the ticket"));
            }
        } else if t.status != TicketStatus::Paused || t.pause_reason != PAUSE_ATTEMPTS {
            return Err(format!(
                "the third failed attempt left the ticket {} ({}) — the limit did not pause it",
                t.status.as_str(),
                t.pause_reason
            ));
        }
        carrier = serde_json::to_value(&p.tickets).unwrap_or_default();
    }
    Ok(())
}

#[test]
fn n1063_attempt_limit_pauses_and_escalates_the_positive_control() {
    let _lock = lock_file();
    positive_control().expect("the limit pauses the ticket on the third failed attempt");
    // The escalation is the owner's item: raised by THIS call, with the numbers.
    let p = apply(
        r#"[{"id": "t", "attempts": 2, "max_attempts": 3, "status": "doing"}]"#,
        fail(),
    )
    .expect("the third attempt records");
    assert_eq!(p.verdict, VERDICT_PAUSED);
    assert_eq!(p.escalations.len(), 1);
    let e = &p.escalations[0];
    assert_eq!(
        (e.ticket.as_str(), e.reason.as_str()),
        ("t", PAUSE_ATTEMPTS)
    );
    assert_eq!((e.attempts, e.max_attempts, e.raised_now), (3, 3, true));
    // A paused ticket is not ready — and what is paused is named in the order.
    assert!(p.ready.is_empty(), "ready: {:?}", p.ready);
    assert_eq!(strs2(&p.levels), vec![vec!["t"]]);
    assert_eq!((p.counts.paused, p.counts.open, p.counts.doing), (1, 0, 0));
    // The same document planned again: still an escalation, no longer a new one.
    let again = WaveDocument {
        tickets: p.tickets.clone(),
    }
    .plan()
    .expect("plans");
    // The re-plan of an ALREADY paused carrier does not raise again: the
    // escalation is standing, its edge was the call that paused the ticket.
    assert!(
        !again.escalations[0].raised_now,
        "a re-plan must not re-raise: {:?}",
        again.escalations[0]
    );
    assert_eq!(again.verdict, VERDICT_PAUSED);
}

#[test]
fn n1063_below_the_ceiling_nothing_pauses_the_negative_control() {
    let _lock = lock_file();
    // One failed attempt of three.
    let p = apply(r#"[{"id": "t"}]"#, fail()).expect("the first attempt records");
    assert_eq!(ticket(&p, "t").status, TicketStatus::Doing);
    assert_eq!(ticket(&p, "t").attempts, 1);
    assert_eq!(
        ticket(&p, "t").max_attempts,
        3,
        "the default ceiling is three"
    );
    assert!(p.escalations.is_empty(), "no escalation below the ceiling");
    assert_eq!(p.verdict, VERDICT_IN_PROGRESS);
    // A failed ticket stays takeable: it IS the ready set.
    assert_eq!(strs(&p.ready), vec!["t"]);
    assert_eq!((p.counts.doing, p.counts.paused), (1, 0));
    // Two of three.
    let p2 = apply(
        r#"[{"id": "t", "attempts": 1, "max_attempts": 3, "status": "doing"}]"#,
        fail(),
    )
    .expect("the second attempt records");
    assert_eq!(ticket(&p2, "t").status, TicketStatus::Doing);
    assert!(p2.escalations.is_empty());
    assert_eq!(p2.verdict, VERDICT_IN_PROGRESS);
    // A raised ceiling moves the pause: the owner's decision, recorded.
    let p3 = apply(
        r#"[{"id": "t", "attempts": 2, "max_attempts": 5, "status": "doing"}]"#,
        fail(),
    )
    .expect("the third attempt under a raised ceiling records");
    assert_eq!(ticket(&p3, "t").status, TicketStatus::Doing);
    assert_eq!(
        (ticket(&p3, "t").attempts, ticket(&p3, "t").max_attempts),
        (3, 5)
    );
}

#[test]
fn n1063_a_paused_ticket_refuses_every_further_attempt() {
    let _lock = lock_file();
    let paused = r#"[{"id": "t", "attempts": 3, "max_attempts": 3, "status": "paused", "pause_reason": "ATTEMPTS_EXHAUSTED"}]"#;
    for event in [
        r#"{"ticket": "t", "outcome": "fail"}"#,
        r#"{"ticket": "t", "outcome": "ok", "evidence": "PR #1"}"#,
    ] {
        let err = apply(paused, event).expect_err("a paused ticket refuses the attempt");
        assert!(err.starts_with("[WAVE_ATTEMPT] "), "{}", err);
        assert!(err.contains("is paused (ATTEMPTS_EXHAUSTED)"), "{}", err);
        assert!(err.contains("the owner's decision is required"), "{}", err);
    }
    // A STALE carrier (from before the pause) is judged on the numbers.
    let stale = r#"[{"id": "t", "attempts": 3, "max_attempts": 3, "status": "doing"}]"#;
    let err = apply(stale, fail()).expect_err("a ticket at its ceiling refuses the attempt");
    assert!(
        err.starts_with("[WAVE_ATTEMPT] ")
            && err.contains("is at its ceiling (ATTEMPTS_EXHAUSTED)"),
        "{}",
        err
    );
    // A done ticket is settled.
    let err = apply(
        r#"[{"id": "t", "status": "done", "evidence": ["PR #1"]}]"#,
        fail(),
    )
    .expect_err("a done ticket refuses the attempt");
    assert!(
        err.starts_with("[WAVE_ATTEMPT] ") && err.contains("is done"),
        "{}",
        err
    );
    // The refusal changes nothing: the carrier is the caller's, untouched.
    let before = doc(paused);
    let event = WaveAttempt::from_json_value(&serde_json::from_str(fail()).expect("JSON"))
        .expect("the event parses");
    assert!(before.apply_attempt(&event).is_err());
    assert_eq!(before, doc(paused));
}

#[test]
fn n1063_budget_limit_pauses_and_escalates() {
    let _lock = lock_file();
    let limited = r#"[{"id": "t", "budget_limit": 10}]"#;
    let p = apply(limited, r#"{"ticket": "t", "outcome": "fail", "cost": 4}"#)
        .expect("the first attempt records");
    assert_eq!(ticket(&p, "t").budget_spent, 4.0);
    assert_eq!(ticket(&p, "t").status, TicketStatus::Doing);
    assert!(p.escalations.is_empty());
    let p = apply(
        r#"[{"id": "t", "budget_limit": 10, "budget_spent": 4, "attempts": 1, "status": "doing"}]"#,
        r#"{"ticket": "t", "outcome": "fail", "cost": 6}"#,
    )
    .expect("the budget-crossing attempt records");
    assert_eq!(ticket(&p, "t").status, TicketStatus::Paused);
    assert_eq!(ticket(&p, "t").pause_reason, PAUSE_BUDGET);
    let e = &p.escalations[0];
    assert_eq!(
        (
            e.reason.as_str(),
            e.budget_spent,
            e.budget_limit,
            e.raised_now
        ),
        (PAUSE_BUDGET, 10.0, 10.0, true)
    );
    assert_eq!(p.verdict, VERDICT_PAUSED);
    // Negative control: no budget limit (0) — the same cost never pauses.
    let p = apply(
        r#"[{"id": "t"}]"#,
        r#"{"ticket": "t", "outcome": "fail", "cost": 100}"#,
    )
    .expect("the attempt records");
    assert_eq!(ticket(&p, "t").status, TicketStatus::Doing);
    assert!(p.escalations.is_empty());
    // A cost is spent only by a recorded attempt.
    let err = apply(
        r#"[{"id": "t"}]"#,
        r#"{"ticket": "ghost", "outcome": "fail", "cost": 50}"#,
    )
    .expect_err("the unknown ticket refuses");
    assert!(err.starts_with("[WAVE_ATTEMPT] "), "{}", err);
}

#[test]
fn n1063_resume_needs_a_real_decision() {
    let _lock = lock_file();
    let paused = r#"[{"id": "t", "attempts": 3, "max_attempts": 3, "status": "paused", "pause_reason": "ATTEMPTS_EXHAUSTED"}]"#;
    // A resume that changes nothing is the heroism in its polite form.
    for event in [
        r#"{"ticket": "t", "outcome": "resume"}"#,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 3}"#,
        r#"{"ticket": "t", "outcome": "resume", "budget_limit": 1}"#,
    ] {
        let err = apply(paused, event).expect_err("a resume without a new ceiling refuses");
        assert!(
            err.starts_with("[WAVE_ATTEMPT] ") && err.contains("changes nothing"),
            "{}",
            err
        );
    }
    // max_attempts 0 would be an unlimited ticket.
    let err = apply(
        paused,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 0}"#,
    )
    .expect_err("max_attempts 0 refuses");
    assert!(err.starts_with("[WAVE_CONTRACT] "), "{}", err);
    // A negative budget ceiling refuses by the document rule.
    let err = apply(
        paused,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 5, "budget_limit": -1}"#,
    )
    .expect_err("a negative budget_limit refuses");
    assert!(err.starts_with("[WAVE_CONTRACT] "), "{}", err);
    // resume names a PAUSED ticket.
    let err = apply(
        r#"[{"id": "t"}]"#,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 5}"#,
    )
    .expect_err("a resume on an open ticket refuses");
    assert!(
        err.starts_with("[WAVE_ATTEMPT] ") && err.contains("is not paused"),
        "{}",
        err
    );
    // The owner's decision: a ceiling above the spent attempts reopens the ticket.
    let p = apply(
        paused,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 5}"#,
    )
    .expect("the resume with a new ceiling records");
    let t = ticket(&p, "t");
    assert_eq!(t.status, TicketStatus::Open);
    assert_eq!(
        (t.attempts, t.max_attempts, t.pause_reason.as_str()),
        (3, 5, "")
    );
    assert_eq!(strs(&p.ready), vec!["t"]);
    assert!(p.escalations.is_empty());
    assert_eq!(p.verdict, VERDICT_IN_PROGRESS);
    // A budget pause: raising only the attempt ceiling changes nothing for it.
    let budget = r#"[{"id": "t", "budget_limit": 10, "budget_spent": 10, "status": "paused", "pause_reason": "BUDGET_EXHAUSTED"}]"#;
    let err = apply(
        budget,
        r#"{"ticket": "t", "outcome": "resume", "max_attempts": 9}"#,
    )
    .expect_err("the attempt ceiling does not lift a budget pause");
    assert!(
        err.contains("changes nothing") && err.contains("BUDGET_EXHAUSTED"),
        "{}",
        err
    );
    let p = apply(
        budget,
        r#"{"ticket": "t", "outcome": "resume", "budget_limit": 25}"#,
    )
    .expect("the budget resume records");
    assert_eq!(ticket(&p, "t").status, TicketStatus::Open);
    assert_eq!(ticket(&p, "t").budget_limit, 25.0);
}

#[test]
fn n1063_a_manual_pause_is_an_escalation_and_blocks_only_its_own_ticket() {
    let _lock = lock_file();
    let p =
        plan(r#"[{"id": "a", "status": "paused"}, {"id": "b"}, {"id": "c", "requires": ["a"]}]"#);
    assert_eq!(p.verdict, VERDICT_PAUSED);
    assert_eq!(
        ticket(&p, "a").pause_reason,
        PAUSE_MANUAL,
        "an empty reason is the manual pause"
    );
    assert_eq!(
        (p.escalations.len(), p.escalations[0].raised_now),
        (1, false)
    );
    // The pause of one ticket is not the pause of the wave's other work.
    assert_eq!(strs(&p.ready), vec!["b"]);
    // The unranked tickets keep the input order inside their level.
    assert_eq!(strs2(&p.levels), vec![vec!["a", "b"], vec!["c"]]);
    // c waits for a — a paused ticket is an unmet require like any other.
    let blocked: Vec<(&str, Vec<&str>)> = p
        .blocked
        .iter()
        .map(|b| (b.id.as_str(), strs(&b.waiting_for)))
        .collect();
    assert_eq!(blocked, vec![("c", vec!["a"])]);
    assert_eq!(
        (p.counts.paused, p.counts.open, p.counts.blocked),
        (1, 1, 1)
    );
    // The manual pause ends by the same resume.
    let p = apply(
        r#"[{"id": "a", "status": "paused"}, {"id": "b"}]"#,
        r#"{"ticket": "a", "outcome": "resume"}"#,
    )
    .expect("the manual pause resumes without a new ceiling");
    assert_eq!(strs(&p.ready), vec!["a", "b"]);
    assert_eq!(p.verdict, VERDICT_IN_PROGRESS);
}

#[test]
fn n1063_polygon_limits_off_turns_the_positive_control_red() {
    let _lock = lock_file();
    // The seam the production code never calls: with the limits off, the
    // SAME positive control body must report the divergence.
    metalogos::waves::set_limits_enforced(false);
    let mutated = positive_control();
    metalogos::waves::set_limits_enforced(true);
    let divergence = mutated.expect_err(
        "the polygon: with the limits off the third failed attempt must NOT pause the ticket — a green run here means the battery observes nothing",
    );
    assert!(divergence.contains("did not pause"), "{}", divergence);
    // The fourth attempt is then recordable — the heroism the limit stops.
    metalogos::waves::set_limits_enforced(false);
    let unbounded = apply(
        r#"[{"id": "t", "attempts": 3, "max_attempts": 3, "status": "doing"}]"#,
        fail(),
    );
    metalogos::waves::set_limits_enforced(true);
    let p = unbounded.expect("with the limits off the ceiling does not refuse");
    assert_eq!(ticket(&p, "t").attempts, 4);
    assert_eq!(ticket(&p, "t").status, TicketStatus::Doing);
    // The language surface reads the same seam (the TW lane): the limits
    // off — the third failure leaves the ticket takeable, no pause.
    let source = carrier_program();
    metalogos::waves::set_limits_enforced(false);
    let tw = run_tw(&source);
    metalogos::waves::set_limits_enforced(true);
    let tw = tw.expect("the program runs").unwrap_or_default();
    assert_eq!(tw.trim(), "in_progress|doing||3", "TW with the limits off");
    // Restored: the same program is green again.
    positive_control().expect("the limits are back on");
    let tw = run_tw(&source)
        .expect("the program runs")
        .unwrap_or_default();
    assert_eq!(
        tw.trim(),
        "paused|paused|ATTEMPTS_EXHAUSTED|3",
        "TW with the limits on"
    );
}

// ── (c) The evidence and the report ────────────────────────────────────

#[test]
fn n1063_done_without_evidence_is_a_named_violation() {
    let _lock = lock_file();
    // A hand-edited `done` without the fact evidence is named, not trusted.
    let p = plan(
        r#"[{"id": "a", "status": "done"}, {"id": "b", "status": "done", "requires": ["a"], "evidence": ["PR #1"]}, {"id": "c"}]"#,
    );
    assert_eq!(
        p.verdict, VERDICT_IN_PROGRESS,
        "a violation does not change the verdict"
    );
    assert_eq!(p.violations.len(), 1, "{:?}", p.violations);
    assert!(
        p.violations[0].starts_with("a: done without evidence"),
        "{}",
        p.violations[0]
    );
    assert!(
        p.violations[0].contains("issue #2184"),
        "{}",
        p.violations[0]
    );
    // Done BEFORE its requires were done.
    let p = plan(
        r#"[{"id": "a"}, {"id": "b", "status": "done", "requires": ["a"], "evidence": ["PR #1"]}]"#,
    );
    assert_eq!(
        p.violations,
        vec!["b: done before its requires were done: a".to_string()]
    );
    // The attempt path attaches the evidence (trimmed, once).
    let p = apply(
        WAVE,
        r#"{"ticket": "core", "outcome": "ok", "evidence": "  PR #1, run 11  "}"#,
    )
    .expect("the attempt records");
    assert_eq!(
        ticket(&p, "core").evidence,
        vec!["PR #1, run 11".to_string()]
    );
    assert!(p.violations.is_empty(), "{:?}", p.violations);
    let p = apply(
        r#"[{"id": "core", "status": "open", "evidence": ["PR #1"]}, {"id": "d", "requires": ["core"]}]"#,
        r#"{"ticket": "core", "outcome": "ok", "evidence": "PR #1"}"#,
    )
    .expect("the attempt records");
    assert_eq!(
        ticket(&p, "core").evidence,
        vec!["PR #1".to_string()],
        "the evidence line is not repeated"
    );
}

#[test]
fn n1063_report_is_markdown_with_the_named_sections() {
    let _lock = lock_file();
    let md = doc(WAVE)
        .report_markdown("ZG-12")
        .expect("the report renders");
    for line in [
        "# Wave report — ZG-12",
        "**Verdict:** IN PROGRESS",
        "Tickets: 4 — done 0 · doing 0 · open 1 · blocked 3 · paused 0",
        "## Status",
        "| Ticket | Title | Status | Attempts | Budget | Requires | Evidence |",
        "| core | Core | open | 0/3 | 0 | — | 0 |",
        "| a | A | open | 0/3 | 0 | core | 0 |",
        "## Order",
        "- level 0 (take now): core",
        "- level 1 (after the previous level): b (blocked: waiting for core), a (blocked: waiting for core)",
        "- level 2 (after the previous level): c (blocked: waiting for a, b)",
        "## Escalations",
        "_none_",
        "## Evidence",
        "## Violations",
    ] {
        assert!(md.contains(line), "the report lacks {:?}:\n{}", line, md);
    }
    // The paused wave: the escalation is the owner's item, RAISED NOW by this call.
    let p = apply(
        r#"[{"id": "t", "attempts": 2, "max_attempts": 3, "status": "doing", "title": "T|itle"}]"#,
        fail(),
    )
    .expect("the third attempt records");
    let md = metalogos::waves::render_markdown(&p, "ZG-13");
    assert!(
        md.contains(
            "**Verdict:** PAUSED — 1 escalation(s) outstanding; the owner's decision is required"
        ),
        "{}",
        md
    );
    assert!(
        md.contains("| t | T\\|itle | paused (ATTEMPTS_EXHAUSTED) | 3/3 | 0 | — | 0 |"),
        "{}",
        md
    );
    assert!(
        md.contains("- level 0 (take now): t (paused: ATTEMPTS_EXHAUSTED)"),
        "{}",
        md
    );
    assert!(md.contains("## Escalations\n\n- t — ATTEMPTS_EXHAUSTED (attempts 3/3, budget 0) RAISED NOW — paused; the owner's decision is required: resume with a new ceiling, or re-scope"), "{}", md);
    // The done wave with the evidence lines.
    let done = r#"[{"id": "a", "status": "done", "evidence": ["PR #1", "run 11"]}, {"id": "b", "status": "done", "requires": ["a"], "evidence": ["PR #2"]}]"#;
    let md = doc(done)
        .report_markdown("ZG-14")
        .expect("the report renders");
    assert!(md.contains("**Verdict:** DONE"), "{}", md);
    assert!(
        md.contains("## Order\n\n_none_ — every ticket is done"),
        "{}",
        md
    );
    assert!(
        md.contains("- a:\n  - PR #1\n  - run 11\n- b:\n  - PR #2\n"),
        "{}",
        md
    );
    // A done-without-evidence ticket is named in the report.
    let md = doc(r#"[{"id": "a", "status": "done"}]"#)
        .report_markdown("x")
        .expect("renders");
    assert!(
        md.contains("## Violations\n\n- a: done without evidence"),
        "{}",
        md
    );
    // The plan refused = the report refused (the report IS the plan).
    let err = WaveDocument::from_json_str(r#"[{"id": "a", "requires": ["a"]}]"#)
        .and_then(|d| d.report_markdown("x"))
        .expect_err("the report refuses a cycle");
    assert!(err.starts_with("[WAVE_CYCLE] "), "{}", err);
}

// ── (d) The language surface: both lanes ───────────────────────────────

fn compact(value: &serde_json::Value) -> String {
    serde_json::to_string(value).unwrap_or_default()
}

/// A JSON text as an .mlog string LITERAL (quotes included; no raw
/// quotes, no newlines inside).
fn mlog_string(text: &str) -> String {
    let mut out = String::from("\"");
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' | '\r' | '\t' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out.push('"');
    out
}

fn wave_literal() -> String {
    let value: serde_json::Value = serde_json::from_str(WAVE).expect("WAVE is JSON");
    mlog_string(&compact(&value))
}

fn flow(body: &str) -> String {
    format!(
        "pattern Plan(tickets: String) -> String {{\n{}\n}}\nflow Main {{ input: String = {} -> Plan -> output<public, untrusted> }}\n",
        body,
        wave_literal()
    )
}

fn run_tw(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program(source)
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The probe rule of AGENTS.md §7: a probe that did not PARSE is not
/// evidence. Every program below is checked for a parse error FIRST, then
/// run on BOTH lanes and compared to the same expected string.
fn assert_both(source: &str, expected: &str) {
    metalogos::parser::parse(source)
        .expect("the probe parses — a probe that does not parse is not evidence");
    let tw = run_tw(source)
        .expect("the TW lane runs the probe")
        .unwrap_or_default();
    assert_eq!(tw.trim(), expected, "TW mismatch");
    let vm = run_vm(source)
        .expect("the VM lane runs the probe")
        .unwrap_or_default();
    assert_eq!(vm.trim(), expected, "VM mismatch — parity broken");
}

/// The state carrier through three failing attempts: the returned
/// `tickets` feed the next call (the in-language List form). The readout
/// is `verdict|status|pause_reason|attempts` — robust in BOTH modes of
/// the polygon seam (with the limits off there is no escalation to read).
fn carrier_program() -> String {
    let body = format!(
        concat!(
            "  let plan = wave_plan(tickets, {})\n",
            "  let plan = wave_plan(plan.tickets, {})\n",
            "  let plan = wave_plan(plan.tickets, {})\n",
            "  let t = plan.tickets[0]\n",
            "  return plan.verdict + \"|\" + t.status + \"|\" + t.pause_reason + \"|\" + to_string(t.attempts)"
        ),
        mlog_string(fail()),
        mlog_string(fail()),
        mlog_string(fail())
    );
    format!(
        "pattern Carrier(tickets: String) -> String {{\n{}\n}}\nflow Main {{ input: String = {} -> Carrier -> output<public, untrusted> }}\n",
        body,
        mlog_string(r#"[{"id": "t"}]"#)
    )
}

#[test]
fn n1063_wave_plan_reads_the_same_on_tw_and_vm() {
    let _lock = lock_file();
    let source = flow(concat!(
        "  let plan = wave_plan(tickets)\n",
        "  return plan.verdict + \"|\" + to_string(plan.ready) + \"|\" + to_string(plan.levels) + \"|\" + to_string(plan.edges) + \"|\" + to_string(plan.blocked[0].waiting_for) + \"|\" + to_string(plan.counts.total) + \"|\" + to_string(plan.counts.blocked)"
    ));
    // The exact readout — one string, both lanes (a lane that prints the
    // order, the edges or the blocked set differently goes red).
    assert_both(
        &source,
        "in_progress|[core]|[[core], [b, a], [c]]|[core -> a, core -> b, a -> c, b -> c]|[core]|4|3",
    );
}

#[test]
fn n1063_the_state_carrier_round_trips_in_the_language_on_both_lanes() {
    let _lock = lock_file();
    let source = carrier_program();
    // The List<Struct> form IS the carrier: three failures → paused.
    assert_both(&source, "paused|paused|ATTEMPTS_EXHAUSTED|3");
    // The escalation is a value too: the owner's item, raised by THIS call.
    let source = format!(
        concat!(
            "pattern Escalation(tickets: String) -> String {{\n",
            "  let plan = wave_plan(tickets, {})\n",
            "  let e = plan.escalations[0]\n",
            "  return e.ticket + \"|\" + e.reason + \"|\" + to_string(e.attempts) + \"/\" + to_string(e.max_attempts) + \"|\" + to_string(e.raised_now) + \"|\" + to_string(plan.counts.paused)\n",
            "}}\n",
            "flow Main {{ input: String = {} -> Escalation -> output<public, untrusted> }}\n"
        ),
        mlog_string(fail()),
        mlog_string(r#"[{"id": "t", "attempts": 2, "max_attempts": 3, "status": "doing"}]"#)
    );
    assert_both(&source, "t|ATTEMPTS_EXHAUSTED|3/3|true|1");
    // The JSON String form and the List form are ONE schema: the same
    // document gives the same readout whichever form carries it.
    let via_json = format!(
        concat!(
            "pattern Form(tickets: String) -> String {{\n",
            "  let plan = wave_plan(tickets)\n",
            "  let again = wave_plan(plan.tickets)\n",
            "  return again.verdict + \"|\" + to_string(again.ready) + \"|\" + to_string(again.levels)\n",
            "}}\n",
            "flow Main {{ input: String = {} -> Form -> output<public, untrusted> }}\n"
        ),
        wave_literal()
    );
    assert_both(&via_json, "in_progress|[core]|[[core], [b, a], [c]]");
    // The JSON String form as the LANGUAGE spells it: `json_encode` writes
    // the counts as f64 (`0.0`), and that carrier must read back (the MCP
    // tools take a String — this is their round trip).
    let encoded = format!(
        concat!(
            "pattern Encoded(tickets: String) -> String {{\n",
            "  let plan = wave_plan(tickets, {})\n",
            "  let plan = wave_plan(json_encode(plan.tickets), {})\n",
            "  let plan = wave_plan(json_encode(plan.tickets), {})\n",
            "  let t = plan.tickets[0]\n",
            "  return plan.verdict + \"|\" + t.status + \"|\" + t.pause_reason + \"|\" + to_string(t.attempts)\n",
            "}}\n",
            "flow Main {{ input: String = {} -> Encoded -> output<public, untrusted> }}\n"
        ),
        mlog_string(fail()),
        mlog_string(fail()),
        mlog_string(fail()),
        mlog_string(r#"[{"id": "t"}]"#)
    );
    assert_both(&encoded, "paused|paused|ATTEMPTS_EXHAUSTED|3");
    // The refusal keeps its code on both lanes: a fraction is not a count.
    let fraction = flow(concat!(
        "  let r = try wave_plan(\"[{\\\"id\\\": \\\"t\\\", \\\"attempts\\\": 2.5}]\")\n",
        "  if r.ok == false {\n",
        "    return \"failed/\" + r.error.code\n",
        "  }\n",
        "  return \"planned\"\n"
    ));
    assert_both(&fraction, "failed/WAVE_CONTRACT");
    // And `to_string` of the report is a String on both lanes.
    let source = format!(
        concat!(
            "pattern Report(tickets: String) -> String {{\n",
            "  return wave_report(tickets, \"ZG-12\")\n",
            "}}\n",
            "flow Main {{ input: String = {} -> Report -> output<public, untrusted> }}\n"
        ),
        wave_literal()
    );
    let tw = run_tw(&source).expect("TW runs").unwrap_or_default();
    let vm = run_vm(&source).expect("VM runs").unwrap_or_default();
    assert_eq!(tw, vm, "the report diverges between the lanes");
    assert!(
        tw.starts_with("# Wave report — ZG-12\n\n**Verdict:** IN PROGRESS"),
        "{}",
        tw
    );
    assert!(
        tw.contains("| core | Core | open | 0/3 | 0 | — | 0 |"),
        "{}",
        tw
    );
}

#[test]
fn n1063_the_three_codes_classify_in_try_on_both_lanes() {
    let _lock = lock_file();
    let probe = |tickets: &str, call: &str| {
        format!(
            "pattern Probe(tickets: String) -> String {{\n  let r = try wave_plan(tickets{})\n  return r.error.code\n}}\nflow Main {{ input: String = {} -> Probe -> output<public, untrusted> }}\n",
            call,
            mlog_string(tickets)
        )
    };
    // (1) The cycle.
    assert_both(
        &probe(
            r#"[{"id": "a", "requires": ["b"]}, {"id": "b", "requires": ["a"]}]"#,
            "",
        ),
        "WAVE_CYCLE",
    );
    // (2) The closed schema.
    assert_both(
        &probe(r#"[{"id": "a", "max_attempt": 9}]"#, ""),
        "WAVE_CONTRACT",
    );
    // (3) The attempt refusals — blocked, paused, unknown ticket.
    assert_both(
        &probe(WAVE, r#", "{\"ticket\": \"c\", \"outcome\": \"ok\"}""#),
        "WAVE_ATTEMPT",
    );
    assert_both(
        &probe(
            r#"[{"id": "t", "attempts": 3, "max_attempts": 3, "status": "paused"}]"#,
            r#", "{\"ticket\": \"t\", \"outcome\": \"fail\"}""#,
        ),
        "WAVE_ATTEMPT",
    );
    // The success side of the SAME try result: a value, read behind the
    // proven `.ok` guard (the №802 rule), on both lanes.
    let source = format!(
        concat!(
            "pattern Probe(tickets: String) -> String {{\n",
            "  let r = try wave_plan(tickets)\n",
            "  if r.ok == false {{\n",
            "    return \"failed/\" + r.error.code\n",
            "  }}\n",
            "  return to_string(r.ok) + \"|\" + r.value.verdict + \"|\" + to_string(r.value.ready)\n",
            "}}\n",
            "flow Main {{ input: String = {} -> Probe -> output<public, untrusted> }}\n"
        ),
        wave_literal()
    );
    assert_both(&source, "true|in_progress|[core]");
    // The classifier whitelist: the three codes are origin-stamped (the
    // ONE classification point of `try.error.code`).
    for code in ["WAVE_CYCLE", "WAVE_CONTRACT", "WAVE_ATTEMPT"] {
        let err = metalogos::interpreter::values::coded_error(code, "probe");
        assert_eq!(
            metalogos::interpreter::values::split_origin_stamp(&err),
            Some((code, "probe"))
        );
    }
}

#[test]
fn n1063_a_pure_row_does_not_launder_a_label() {
    let _lock = lock_file();
    // The static lane (the №544 form): the env source is Secret-labelled;
    // the ONLY path to the print sink runs through the Pure row.
    let with_body = |body: &str| {
        format!(
            "pattern Leak(x: String) -> String {{\n{}\n  return \"x\"\n}}\nflow Main {{ input: String = \"x\" -> Leak -> output }}\n",
            body
        )
    };
    let check = |source: &str| {
        let declarations = metalogos::parser::parse(source).expect("parses");
        let result = metalogos::semantic::check_program(&declarations);
        result
            .errors
            .iter()
            .any(|e| e.message.contains("[SECRET_LEAK]"))
    };
    // Baseline: the direct env → print leak is refused (the sink is seen).
    assert!(check(&with_body(
        "  let _ = print(env(\"N1063_NEVER_SET\"))"
    )));
    // Through the row: the FnCall label is the join of its arguments.
    assert!(
        check(&with_body(
            "  let _ = print(wave_report(env(\"N1063_NEVER_SET\")))"
        )),
        "wave_report laundered the env label on the way to the print sink"
    );
    assert!(
        check(&with_body(
            "  let _ = print(to_string(wave_plan(env(\"N1063_NEVER_SET\"))))"
        )),
        "wave_plan laundered the env label on the way to the print sink"
    );
    // Negative control: a public literal through the same rows is clean.
    let clean = with_body("  let _ = print(wave_report(\"[{\\\"id\\\": \\\"a\\\"}]\"))");
    let declarations = metalogos::parser::parse(&clean).expect("parses");
    let result = metalogos::semantic::check_program(&declarations);
    assert!(
        result.is_ok(),
        "the public literal must pass: {:?}",
        result.errors
    );
}

#[test]
fn n1063_the_registry_rows_carry_the_contract() {
    let _lock = lock_file();
    use metalogos::builtins::BUILTIN_REGISTRY;
    let row = |name: &str| {
        BUILTIN_REGISTRY
            .iter()
            .find(|s| s.name == name)
            .unwrap_or_else(|| panic!("{} is registered", name))
    };
    let plan_row = row("wave_plan");
    assert_eq!(
        (plan_row.arity, plan_row.max_arity, plan_row.category),
        (1, Some(2), "waves")
    );
    assert_eq!(plan_row.tier, "stable");
    assert!(plan_row.handler.is_some(), "the row has a handler");
    let report_row = row("wave_report");
    assert_eq!(
        (report_row.arity, report_row.max_arity, report_row.category),
        (1, Some(2), "waves")
    );
    assert_eq!(report_row.tier, "stable");
    assert!(report_row.handler.is_some(), "the row has a handler");
    // The attempt refusals are loud at the handler too (no silent Unit).
    let builtins = metalogos::builtins::Builtins::new();
    let handler = builtins
        .get("wave_plan")
        .expect("the dispatcher knows wave_plan");
    let err = handler(&[metalogos::interpreter::Value::String(
        r#"[{"id": "a", "requires": ["a"]}]"#.to_string(),
    )])
    .expect_err("the cycle refuses at the handler");
    assert!(err.starts_with("[WAVE_CYCLE] "), "{}", err);
}
