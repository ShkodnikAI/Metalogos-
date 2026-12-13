// ── Naryad №1089 (issue #2278, wave N-1, P2): the N2 conformance set ──
//
// conformance/grant/ — the machine-readable case battery of niche C2
// (the capability token + the grant algebra, docs/spec/
// capability-grant.md v0.1). The cases are DATA: this runner knows NO
// expectations outside the case files — every `expect` lives in the
// YAML, and a silent pass of a negative is the RUNNER'S failure
// (reported as SILENT PASS — the fail-closed posture of the spec's
// refusal set).
//
// Honest scope correction vs the issue text: the reference
// implementation driven here is the LIBRARY verb layer —
// `grants::issue/subgrant/revoke/grant_use` + the capability gate
// (`capability::authorize_call`, the ADR-0203 §2.3 choke point). The
// `mlog grant issue/verify/revoke` CLI named in the issue does NOT
// exist on main — the C2 spec says so explicitly (§The verb
// vocabulary: a CLI form is ABSENT, the N3 line owns the offline
// verifier binary) — so the set drives the library verbs, not a CLI.
// The replay contour: v0.1 carries NO nonce field (the spec's §The
// refusal set — the replay protection IS the once-linearity + the
// quota metering + the row identity), so the issue's «nonce reuse»
// cases are the GRANT_REUSED / GRANT_EXHAUSTED battery; the signature
// contour is the token-vs-ledger binding (the forged/tombstone handle
// refuses — the token is an untrusted cache), not a token signature.
//
// The battery: 35 cases (20 positive/boundary + 15 negative) — the
// case count is only-up (conformance/grant/README.md; the plan's
// ≥50-per-set metric is the year-scale N2 line, not this first
// battery).

#![allow(clippy::disallowed_methods)]

use metalogos::capability::{
    authorize_call, grant_from_value, is_capability, mint_view, state_view, CapabilityPermits,
};
use metalogos::grants::{
    events_for, grant_use, issue, record_of, revoke, scope_attenuates, scope_covers, state_of,
    subgrant, GrantClass, GrantHandle,
};
use metalogos::interpreter::values::Value;
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    scope: String,
    #[serde(default)]
    ttl: u64,
    #[serde(default)]
    class: String,
    #[serde(default)]
    uses: u64,
    #[serde(default)]
    issuer: String,
    #[serde(default)]
    class_words: Vec<String>,
    #[serde(default)]
    ledger_forms: Vec<String>,
    #[serde(default)]
    steps: Vec<String>,
    #[serde(default)]
    parent_scope: String,
    #[serde(default)]
    parent_ttl: u64,
    #[serde(default)]
    parent_class: String,
    #[serde(default)]
    parent_uses: u64,
    #[serde(default)]
    child_scope: String,
    #[serde(default)]
    child_ttl: u64,
    #[serde(default)]
    child_class: String,
    #[serde(default)]
    child_uses: u64,
    #[serde(default)]
    child2_scope: String,
    #[serde(default)]
    child2_ttl: u64,
    #[serde(default)]
    child2_class: String,
    #[serde(default)]
    fabricated_id: String,
    #[serde(default)]
    attenuates_parent: String,
    #[serde(default)]
    attenuates_child: String,
    #[serde(default)]
    grant_scope: String,
    #[serde(default)]
    op_name: String,
    #[serde(default)]
    table: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    mode: String,
    #[serde(default)]
    view_asserts: Option<ViewAsserts>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct ViewAsserts {
    scope: String,
    class: String,
    revoked: bool,
    state: String,
    quota: i64,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    stage: Option<String>,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    contains: Option<String>,
    #[serde(default)]
    remaining: Option<i64>,
    #[serde(default)]
    state: Option<String>,
    #[serde(default)]
    events: Option<usize>,
    #[serde(default)]
    revoked_count: Option<usize>,
    #[serde(default)]
    re_revoke_count: Option<usize>,
    #[serde(default)]
    parent_remaining: Option<i64>,
    #[serde(default)]
    child_remaining: Option<i64>,
    #[serde(default)]
    gate_remaining: Option<i64>,
    #[serde(default)]
    attenuates: Option<bool>,
    #[serde(default)]
    covers: Option<bool>,
    #[serde(default)]
    opaque_marker: Option<bool>,
}

// ── the scenario helpers ───────────────────────────────────────────────

fn class_of(word: &str, uses: u64) -> Result<GrantClass, String> {
    match GrantClass::parse(word)? {
        GrantClass::N(_) => Ok(GrantClass::N(uses)),
        other => Ok(other),
    }
}

fn do_issue(
    scope: &str,
    ttl: u64,
    class: &str,
    uses: u64,
    issuer: &str,
) -> Result<GrantHandle, String> {
    let parsed = class_of(class, uses)?;
    issue(scope, ttl, &parsed, issuer)
}

/// The state assertion helper: `state_of` returns None for an unknown id.
fn assert_state(
    id: &str,
    expect_state: Option<&str>,
    expect_remaining: Option<i64>,
) -> Result<(), String> {
    if expect_state.is_none() && expect_remaining.is_none() {
        return Ok(());
    }
    let (state, remaining) = state_of(id)
        .ok_or_else(|| format!("the ledger lost the row {id} — the introspection read failed"))?;
    if let Some(want) = expect_state {
        if state != want {
            return Err(format!("the state is {state}, the case expects {want}"));
        }
    }
    if let Some(want) = expect_remaining {
        if remaining != want {
            return Err(format!(
                "the remaining is {remaining}, the case expects {want}"
            ));
        }
    }
    Ok(())
}

/// The designated-stage check: the stage's actual outcome must match
/// the case's expect.verdict (+ the pinned refusal code). A silent pass
/// of the negative is the RUNNER'S failure.
fn stage_check(
    case: &Case,
    stage: &str,
    outcome: Result<String, String>,
) -> Result<String, String> {
    let want_verdict = case.expect.verdict.as_str();
    let designated = case.expect.stage.as_deref() == Some(stage) || case.expect.stage.is_none();
    if !designated {
        // a planned-positive step: any refusal diverges the scenario
        return outcome.map_err(|e| format!("the scenario diverged at {stage}: {e}"));
    }
    match (outcome, want_verdict) {
        (Err(msg), "error") => {
            if let Some(code) = &case.expect.code {
                if !msg.contains(code.as_str()) {
                    return Err(format!(
                        "the refusal does not name the pinned code: expected {code:?} in {msg:?}"
                    ));
                }
            }
            if let Some(needle) = &case.expect.contains {
                if !msg.contains(needle.as_str()) {
                    return Err(format!("the refusal lacks {needle:?}: {msg:?}"));
                }
            }
            Ok(format!("refused at {stage}: {msg}"))
        }
        (Ok(payload), "error") => Err(format!(
            "SILENT PASS of the negative at {stage} — the step succeeded: {payload}"
        )),
        (Err(msg), "ok") => Err(format!("the positive case refuses at {stage}: {msg}")),
        (Ok(payload), "ok") => Ok(payload),
        (outcome, verdict) => Err(format!(
            "case bug: the verdict {verdict:?} is not ok|error ({outcome:?})"
        )),
    }
}

// ── the op interpreter ─────────────────────────────────────────────────

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        "issue" => {
            let report = stage_check(
                case,
                "issue",
                do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                    .map(|h| format!("issued {}", h.grant_id)),
            )?;
            if case.expect.verdict == "ok" {
                let id = report
                    .split_whitespace()
                    .nth(1)
                    .ok_or_else(|| "case bug: the issued report lost the id".to_string())?;
                if let Some(want) = case.expect.remaining {
                    let got = record_of(id).map(|r| r.remaining);
                    if got != Ok(want) {
                        return Err(format!(
                            "the issued remaining is {got:?}, the case expects {want}"
                        ));
                    }
                }
            }
            Ok(report)
        }
        "class_dsl" => {
            let mut forms = Vec::new();
            for word in &case.class_words {
                match class_of(word, case.uses) {
                    Ok(c) => forms.push(c.as_ledger_str()),
                    Err(e) => return stage_check(case, "parse", Err(e)),
                }
            }
            if case.expect.verdict == "error" {
                return Err(format!(
                    "SILENT PASS of the negative at parse — every word parsed: {forms:?}"
                ));
            }
            if forms != case.ledger_forms {
                return Err(format!(
                    "the ledger forms {forms:?} diverge from the case {:#?}",
                    case.ledger_forms
                ));
            }
            Ok(format!("the class DSL roundtrip: {forms:?}"))
        }
        "issue_use" => {
            let handle = match do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
            {
                Ok(h) => h,
                Err(e) if case.expect.stage.as_deref() == Some("issue") => {
                    return stage_check(case, "issue", Err(e));
                }
                Err(e) => return Err(format!("the scenario diverged at issue: {e}")),
            };
            let outcome =
                grant_use(&handle, "conformance use").map(|r| format!("used, remaining {r}"));
            let outcome = match outcome {
                Err(e) if case.expect.stage.as_deref() == Some("use") => Err(e),
                Err(e) => return Err(format!("the scenario diverged at use: {e}")),
                ok => ok,
            };
            let report = stage_check(case, "use", outcome)?;
            assert_state(
                &handle.grant_id,
                case.expect.state.as_deref(),
                case.expect.remaining,
            )?;
            if let Some(want) = case.expect.events {
                let got = events_for(&handle.grant_id);
                if got != want {
                    return Err(format!(
                        "the ledger events are {got}, the case expects {want}"
                    ));
                }
            }
            Ok(report)
        }
        "use_sequence" => {
            let handle = do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let mut final_report = String::new();
            for (i, step) in case.steps.iter().enumerate() {
                let stage = format!("use_{}", i + 1);
                let outcome =
                    grant_use(&handle, "conformance use").map(|r| format!("used, remaining {r}"));
                let planned_err = step.strip_prefix("error:");
                match (&outcome, planned_err) {
                    (Ok(_), Some(code)) => {
                        return Err(format!(
                            "SILENT PASS of the negative at {stage} — the step succeeded, the plan pins {code}"
                        ));
                    }
                    (Err(e), Some(code)) if !e.contains(code) => {
                        return Err(format!(
                            "the scenario diverged at {stage}: refused {e:?}, the plan pins {code}"
                        ));
                    }
                    (Err(e), None) => {
                        return Err(format!("the scenario diverged at {stage}: {e}"));
                    }
                    _ => {}
                }
                if case.expect.stage.as_deref() == Some(stage.as_str()) {
                    final_report = stage_check(case, &stage, outcome)?;
                } else {
                    final_report = outcome.unwrap_or_else(|e| format!("refused as planned: {e}"));
                }
            }
            assert_state(
                &handle.grant_id,
                case.expect.state.as_deref(),
                case.expect.remaining,
            )?;
            if let Some(want) = case.expect.events {
                let got = events_for(&handle.grant_id);
                if got != want {
                    return Err(format!(
                        "the ledger events are {got}, the case expects {want}"
                    ));
                }
            }
            Ok(final_report)
        }
        "subgrant" | "subgrant_twice" => {
            let parent = do_issue(
                &case.parent_scope,
                case.parent_ttl,
                &case.parent_class,
                case.parent_uses,
                &case.issuer,
            )
            .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let derive =
                |scope: &str, ttl: u64, class: &str, uses: u64| -> Result<GrantHandle, String> {
                    let child_class = class_of(class, uses)?;
                    subgrant(&parent, scope, ttl, &child_class)
                };
            let child = match derive(
                &case.child_scope,
                case.child_ttl,
                &case.child_class,
                case.child_uses,
            ) {
                Ok(h) => h,
                Err(e) => return stage_check(case, "subgrant", Err(e)),
            };
            if case.op == "subgrant_twice" {
                // the amplification oracle: the Once parent is CONSUMED
                // by the first derivation — the second one must refuse
                let second = derive(&case.child2_scope, case.child2_ttl, &case.child2_class, 0);
                let second = second.map(|h| format!("derived {}", h.grant_id));
                if case.expect.stage.as_deref() == Some("subgrant_2") {
                    stage_check(case, "subgrant_2", second)?;
                } else {
                    second.map_err(|e| format!("the scenario diverged at subgrant_2: {e}"))?;
                }
            } else {
                stage_check(case, "subgrant", Ok(format!("derived {}", child.grant_id)))?;
            }
            if let Some(want) = case.expect.parent_remaining {
                let got = record_of(&parent.grant_id).map(|r| r.remaining);
                if got != Ok(want) {
                    return Err(format!(
                        "the parent remaining is {got:?}, the case expects {want}"
                    ));
                }
            }
            if let Some(want) = case.expect.child_remaining {
                let got = record_of(&child.grant_id).map(|r| r.remaining);
                if got != Ok(want) {
                    return Err(format!(
                        "the child remaining is {got:?}, the case expects {want}"
                    ));
                }
            }
            if let Some(want) = case.expect.state.as_deref() {
                let got = record_of(&parent.grant_id).map(|r| r.state);
                if got.as_deref() != Ok(want) {
                    return Err(format!(
                        "the parent state is {got:?}, the case expects {want:?}"
                    ));
                }
            }
            Ok(format!(
                "derived {} from {}",
                child.grant_id, parent.grant_id
            ))
        }
        "revoke_cascade" => {
            let parent = do_issue(
                &case.parent_scope,
                case.parent_ttl,
                &case.parent_class,
                case.parent_uses,
                &case.issuer,
            )
            .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let child_class = class_of(&case.child_class, case.child_uses)?;
            let child = subgrant(&parent, &case.child_scope, case.child_ttl, &child_class)
                .map_err(|e| format!("the scenario diverged at subgrant: {e}"))?;
            let count = revoke(&parent, "conformance cascade")
                .map_err(|e| format!("the scenario diverged at revoke: {e}"))?;
            if let Some(want) = case.expect.revoked_count {
                if count != want {
                    return Err(format!(
                        "the cascade revoked {count}, the case expects {want}"
                    ));
                }
            }
            // the designated refusal: the descendant never revives
            let child_use =
                grant_use(&child, "post-revoke use").map(|r| format!("used, remaining {r}"));
            if case.expect.stage.as_deref() == Some("child_use") {
                stage_check(case, "child_use", child_use)?;
            } else {
                child_use.map_err(|e| format!("the scenario diverged at child_use: {e}"))?;
            }
            let again = revoke(&parent, "the re-revoke is legal and revokes nothing")
                .map_err(|e| format!("the scenario diverged at the re-revoke: {e}"))?;
            if let Some(want) = case.expect.re_revoke_count {
                if again != want {
                    return Err(format!(
                        "the re-revoke moved {again}, the case expects {want}"
                    ));
                }
            }
            Ok(format!("cascade: {count} revoked, re-revoke {again}"))
        }
        "forged_handle" => {
            // a fabricated handle has NO ledger row — the token is an
            // untrusted cache, the ledger is the truth
            let forged = GrantHandle {
                grant_id: case.fabricated_id.clone(),
                scope: case.scope.clone(),
                class: GrantClass::Unlimited,
                expires_at: u64::MAX,
                issuer: "forger".to_string(),
            };
            let outcome =
                grant_use(&forged, "the forged use").map(|r| format!("used, remaining {r}"));
            stage_check(case, "use", outcome)
        }
        "serde_tombstone" => {
            let handle = do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let wire = serde_json::to_string(&handle)
                .map_err(|e| format!("the scenario diverged at serialize: {e}"))?;
            if let Some(true) = case.expect.opaque_marker {
                if !wire.contains("[GRANT]") {
                    return Err(format!(
                        "the serialized handle leaks the capability: {wire:?} (the dead marker expected)"
                    ));
                }
            }
            let tombstone: GrantHandle = serde_json::from_str(&wire)
                .map_err(|e| format!("the scenario diverged at deserialize: {e}"))?;
            let outcome =
                grant_use(&tombstone, "the tombstone use").map(|r| format!("used, remaining {r}"));
            stage_check(case, "use", outcome)
        }
        "scope_algebra" => {
            if let Some(want) = case.expect.attenuates {
                let got = scope_attenuates(&case.attenuates_parent, &case.attenuates_child);
                if got != want {
                    return Err(format!(
                        "scope_attenuates({:?}, {:?}) is {got}, the case expects {want}",
                        case.attenuates_parent, case.attenuates_child
                    ));
                }
            }
            if let Some(want) = case.expect.covers {
                let got = scope_covers(&case.grant_scope, &case.op_name, &case.table);
                if got != want {
                    return Err(format!(
                        "scope_covers({:?}, {:?}, {:?}) is {got}, the case expects {want}",
                        case.grant_scope, case.op_name, case.table
                    ));
                }
            }
            Ok("the scope algebra holds".to_string())
        }
        "authorize_gate" => {
            let permits = CapabilityPermits::default();
            match case.mode.as_str() {
                "baseline" => authorize_call(&case.carrier, &permits)
                    .map(|_| "the named standard baseline permits the carrier".to_string())
                    .map_err(|e| format!("the baseline carrier refuses: {e}")),
                "granted" => {
                    let handle = do_issue(
                        &format!("builtin:{}", case.carrier),
                        case.ttl,
                        &case.class,
                        case.uses,
                        &case.issuer,
                    )
                    .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
                    authorize_call(&case.carrier, &permits)
                        .map_err(|e| format!("the granted carrier refuses: {e}"))?;
                    if let Some(want) = case.expect.gate_remaining {
                        let got = record_of(&handle.grant_id).map(|r| r.remaining);
                        if got != Ok(want) {
                            return Err(format!(
                                "the gate consumed to {got:?}, the case expects remaining {want}"
                            ));
                        }
                    }
                    Ok("the gate authorized and consumed".to_string())
                }
                "refused" => {
                    let outcome =
                        authorize_call(&case.carrier, &permits).map(|_| "authorized".to_string());
                    stage_check(case, "authorize", outcome)
                }
                other => Err(format!("case bug: the unknown authorize mode {other}")),
            }
        }
        "state_view" => {
            let handle = do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let view = state_view(&handle)?;
            let Value::Struct { fields, .. } = &view else {
                return Err(format!("the state view is not a Struct: {view:?}"));
            };
            let asserts = case
                .view_asserts
                .as_ref()
                .ok_or_else(|| "case bug: the state_view op needs view_asserts".to_string())?;
            let field_str = |k: &str| -> Result<String, String> {
                match fields.get(k) {
                    Some(Value::String(s)) => Ok(s.clone()),
                    other => Err(format!(
                        "the view field {k} is {other:?}, a String expected"
                    )),
                }
            };
            let field_bool = |k: &str| -> Result<bool, String> {
                match fields.get(k) {
                    Some(Value::Bool(b)) => Ok(*b),
                    other => Err(format!("the view field {k} is {other:?}, a Bool expected")),
                }
            };
            let field_num = |k: &str| -> Result<i64, String> {
                match fields.get(k) {
                    Some(Value::Float(f)) => Ok(*f as i64),
                    other => Err(format!("the view field {k} is {other:?}, a Float expected")),
                }
            };
            if field_str("scope")? != asserts.scope {
                return Err(format!(
                    "the view scope is {:?}, the case expects {:?}",
                    field_str("scope")?,
                    asserts.scope
                ));
            }
            if field_str("class")? != asserts.class {
                return Err(format!(
                    "the view class is {:?}, the case expects {:?}",
                    field_str("class")?,
                    asserts.class
                ));
            }
            if field_bool("revoked")? != asserts.revoked {
                return Err("the view revoked flag diverges".to_string());
            }
            if field_str("state")? != asserts.state {
                return Err(format!(
                    "the view state is {:?}, the case expects {:?}",
                    field_str("state")?,
                    asserts.state
                ));
            }
            if field_num("quota")? != asserts.quota {
                return Err(format!(
                    "the view quota is {}, the case expects {}",
                    field_num("quota")?,
                    asserts.quota
                ));
            }
            Ok("the typed view matches the ledger row".to_string())
        }
        "mint_view" => {
            let handle = do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            let remaining = record_of(&handle.grant_id).map(|r| r.remaining)?;
            let view = mint_view(&handle, remaining);
            if !is_capability(&view) {
                return Err("the minted view is not a capability value".to_string());
            }
            if is_capability(&Value::String("a plain string".to_string())) {
                return Err(
                    "a String occupies a capability position — the opacity posture broken"
                        .to_string(),
                );
            }
            let back = grant_from_value(&view)
                .ok_or_else(|| "the minted view does not roundtrip to a handle".to_string())?;
            if back.grant_id != handle.grant_id {
                return Err(format!(
                    "the roundtrip id {} diverges from the minted {}",
                    back.grant_id, handle.grant_id
                ));
            }
            if let Some(true) = case.expect.opaque_marker {
                let wire = serde_json::to_string(&handle)
                    .map_err(|e| format!("the scenario diverged at serialize: {e}"))?;
                if !wire.contains("[GRANT]") {
                    return Err(format!(
                        "the serialized handle leaks the capability: {wire:?}"
                    ));
                }
            }
            Ok("the typed value roundtrip holds".to_string())
        }
        "ledger_events" => {
            let handle = do_issue(&case.scope, case.ttl, &case.class, case.uses, &case.issuer)
                .map_err(|e| format!("the scenario diverged at issue: {e}"))?;
            grant_use(&handle, "the journaled use")
                .map_err(|e| format!("the scenario diverged at use: {e}"))?;
            revoke(&handle, "the journaled revoke")
                .map_err(|e| format!("the scenario diverged at revoke: {e}"))?;
            if let Some(want) = case.expect.events {
                let got = events_for(&handle.grant_id);
                if got != want {
                    return Err(format!(
                        "the ledger events are {got}, the case expects {want}"
                    ));
                }
            }
            Ok("the lifecycle journaled".to_string())
        }
        other => Err(format!("case bug: the unknown op {other}")),
    }
}

// ── the battery driver ─────────────────────────────────────────────────

fn case_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} must exist: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("yaml"))
        .collect();
    files.sort();
    files
}

#[test]
fn n1089_conformance_grant_battery() {
    let base = Path::new("conformance/grant");
    let mut failures: Vec<String> = Vec::new();
    let mut total = 0usize;
    let mut negatives = 0usize;
    for sub in ["cases", "negative"] {
        for path in case_files(&base.join(sub)) {
            let raw = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("the case {} must read: {e}", path.display()));
            let case: Case = serde_yaml::from_str(&raw)
                .unwrap_or_else(|e| panic!("the case {} must parse: {e}", path.display()));
            total += 1;
            if case.expect.verdict == "error" {
                negatives += 1;
            }
            if let Err(why) = run_case(&case) {
                failures.push(format!("[{}] {}: {}", sub, case.id, why));
            }
        }
    }
    // the only-up case counter: the battery must reach the recorded
    // goal (35) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 35,
        "the battery shrank below the recorded goal: {total} < 35 cases"
    );
    if !failures.is_empty() {
        panic!(
            "the conformance battery FAILED ({} of {} cases):\n{}",
            failures.len(),
            total,
            failures.join("\n")
        );
    }
    eprintln!(
        "n1089 conformance/grant: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
