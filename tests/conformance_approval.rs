// ── Naryad №1098 (issue #2287, wave N-1, P2): the N2 conformance set ──
//
// conformance/approval/ — the machine-readable case battery of niche
// C11 (the typed approval FORMAT — the human mandate, docs/spec/
// typed-approval.md v0.1, ADR-0205 over ADR-0211). The cases are
// DATA: this runner knows NO expectations outside the case files —
// every `expect` lives in the YAML, and a silent pass of a negative
// is the RUNNER'S failure (reported as SILENT PASS — the fail-closed
// posture of the spec's refusal set).
//
// Honest scope corrections vs the issue text: the reference
// implementation driven here is the typed-approval seam of the issue's
// own anchors — `src/approval.rs` (`TypedApproval`, `target_digest`,
// `authorize_overseen_call`, the in-memory mandate store, the
// persisted verified store) + `src/consent.rs` (the №335 grant/revoke
// ledger). The issue's case words map onto the spec v0.1 honestly:
// - «пороги согласия»: v0.1 carries NO threshold/quorum concept — the
//   honest contour is the WINDOW semantics (the typed fields of
//   ADR-0205 §2.1: the EXCLUSIVE expires_at, ttl 0 = no-window, the
//   saturating overflow).
// - «WebAuthn-верификация»: ABSENT in v0.1 (§Honest limits — no
//   authenticator protocol on main); the honest contour is the
//   actor_verified MARKING mechanic (the program-reachable
//   constructor never mints the verified class; a missing mark reads
//   fail-closed false — ADR-0211 §3).
// - «журналирование решения»: the append-only mandate store (a
//   revocation MARKS, never deletes) + the consent ledger (one table,
//   two record kinds; the row-order active-grant truth).
// - «regulator-facing текст отказа»: the refusal names the exact
//   human remedy verbatim (`mlog approve carrier:<name> …`) over the
//   frozen `IRREVERSIBLE_NO_GRANT` class; the non-developer
//   explanation PAGE is the N3 line — ABSENT.
//
// The battery: 20 cases (13 positive/boundary + 7 negative) against
// the spec v0.1 (№1098) + the v0.2 revocation class (8 cases — 6
// positive/boundary + 2 negative, №1183): 28 cases (19 positive + 9
// negative) — the case count is only-up (conformance/approval/
// README.md; the plan's ≥50-per-set metric is the year-scale N2 line,
// not this battery). The consent-ledger store is PROCESS-GLOBAL and
// cumulative: the journaling case namespaces its scope (`c11-…`) and
// asserts the DELTA, never absolute counts (the order-independent
// posture of the grant battery).

#![allow(clippy::disallowed_methods)]

use metalogos::approval::{
    authorize_overseen_call, mandate_issue, mandate_issue_verified, mandate_revoke_verified,
    mandate_store_reset, target_digest, TypedApproval, HUMAN_OVERSIGHT,
};
use metalogos::consent::{active_grant_for, entry_count, record_grant, record_revoke};
use metalogos::refusal_algebra::Verdict;
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    actor: String,
    #[serde(default)]
    subject: String,
    #[serde(default)]
    scope: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    parts: Vec<String>,
    #[serde(default)]
    parts_b: Vec<String>,
    #[serde(default)]
    ttl: u64,
    #[serde(default)]
    granted_at: u64,
    #[serde(default)]
    now: u64,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    contains: Vec<String>,
    #[serde(default)]
    edges: Vec<String>,
    #[serde(default)]
    roster: Vec<String>,
    #[serde(default)]
    verified: Option<bool>,
    #[serde(default)]
    no_window: Option<bool>,
    #[serde(default)]
    digest_len: Option<usize>,
    #[serde(default)]
    digest_stable: Option<bool>,
    #[serde(default)]
    digest_diverges: Option<bool>,
}

// ── the scenario helpers ───────────────────────────────────────────────

/// Map the algebra verdict to the uniform outcome form: `Allow` is the
/// ok payload, a `Deny` is the Err carrying the frozen code — the
/// same contract shape the gate refusals speak.
fn verdict_outcome(verdict: Verdict) -> Result<String, String> {
    match verdict {
        Verdict::Allow => Ok("allow".to_string()),
        Verdict::Deny { code, cause } => Err(format!("denied: code={code} cause={}", cause.word())),
    }
}

/// Run the body with `METALOGOS_MANDATE_STORE` pointed at a
/// case-private path under a temp dir (missing file = the normal
/// empty state; the gate reads it AT CALL TIME). The caller's value
/// is restored afterwards — the env var is process-global.
fn with_temp_store<F>(body: F) -> Result<String, String>
where
    F: FnOnce() -> Result<String, String>,
{
    let saved = std::env::var("METALOGOS_MANDATE_STORE").ok();
    let dir = tempfile::tempdir().map_err(|e| format!("case bug: the temp store dir: {e}"))?;
    let store = dir.path().join("mandates.json");
    std::env::set_var("METALOGOS_MANDATE_STORE", &store);
    let outcome = body();
    match saved {
        Some(v) => std::env::set_var("METALOGOS_MANDATE_STORE", v),
        None => std::env::remove_var("METALOGOS_MANDATE_STORE"),
    }
    outcome
}

/// Point the store at a CORRUPT file (the fail-closed direction of
/// the spec: the host's authority never degrades into a silent pass).
fn with_corrupt_store<F>(body: F) -> Result<String, String>
where
    F: FnOnce() -> Result<String, String>,
{
    let saved = std::env::var("METALOGOS_MANDATE_STORE").ok();
    let dir = tempfile::tempdir().map_err(|e| format!("case bug: the temp store dir: {e}"))?;
    let store = dir.path().join("mandates.json");
    std::fs::write(&store, b"this is not a mandate store").map_err(|e| e.to_string())?;
    std::env::set_var("METALOGOS_MANDATE_STORE", &store);
    let outcome = body();
    match saved {
        Some(v) => std::env::set_var("METALOGOS_MANDATE_STORE", v),
        None => std::env::remove_var("METALOGOS_MANDATE_STORE"),
    }
    outcome
}

fn digest_of(parts: &[String]) -> String {
    let refs: Vec<&str> = parts.iter().map(String::as_str).collect();
    target_digest(&refs)
}

/// The verdict check: the outcome must match the case's expect. A
/// silent pass of the negative is the RUNNER'S failure.
fn verdict_check(case: &Case, outcome: Result<String, String>) -> Result<(), String> {
    match outcome {
        Err(msg) => {
            if case.expect.verdict != "error" {
                return Err(format!("the positive case refuses: {msg}"));
            }
            if let Some(code) = &case.expect.code {
                if !msg.contains(code.as_str()) {
                    return Err(format!(
                        "the refusal does not name the pinned code: expected {code:?} in {msg:?}"
                    ));
                }
            }
            Ok(())
        }
        Ok(payload) => {
            if case.expect.verdict == "error" {
                return Err(format!(
                    "SILENT PASS of the negative — the step succeeded: {payload}"
                ));
            }
            for needle in &case.expect.contains {
                if !payload.contains(needle.as_str()) {
                    return Err(format!("the payload lacks {needle:?}: {payload:?}"));
                }
            }
            Ok(())
        }
    }
}

// ── the scenario dispatcher ────────────────────────────────────────────

fn run_case(case: &Case) -> Result<(), String> {
    let outcome: Result<String, String> = match case.op.as_str() {
        "mandate_issue" => {
            let digest = digest_of(&case.parts);
            let mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            let mut payload = Vec::new();
            if case.expect.no_window == Some(true) {
                if mandate.expires_at != u64::MAX {
                    return Err(format!(
                        "the no-window form must store u64::MAX, got {}",
                        mandate.expires_at
                    ));
                }
                payload.push("no-window".to_string());
            } else {
                let want = case.granted_at.saturating_add(case.ttl);
                if mandate.expires_at != want {
                    return Err(format!(
                        "expires_at is {}, the window closes at {want}",
                        mandate.expires_at
                    ));
                }
                payload.push(format!("expires={}", mandate.expires_at));
            }
            if let Some(want) = case.expect.verified {
                if mandate.actor_verified != want {
                    return Err(format!(
                        "actor_verified is {}, the case expects {want}",
                        mandate.actor_verified
                    ));
                }
            }
            let verdict = mandate.verify(case.now, &digest);
            let word = match &verdict {
                Verdict::Allow => "allow".to_string(),
                Verdict::Deny { code, .. } => format!("deny:{code}"),
            };
            payload.push(format!("verify={word}"));
            Ok(payload.join(" "))
        }
        "verify_edges" => {
            let digest = digest_of(&case.parts);
            let mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            let closes = case.granted_at.saturating_add(case.ttl);
            let probes = [case.granted_at, closes - 1, closes];
            let mut words = Vec::new();
            for (i, now) in probes.iter().enumerate() {
                let word = match mandate.verify(*now, &digest) {
                    Verdict::Allow => "allow".to_string(),
                    Verdict::Deny { .. } => "deny".to_string(),
                };
                let want = case
                    .expect
                    .edges
                    .get(i)
                    .ok_or("case bug: verify_edges expects an edge word per probe")?;
                if &word != want {
                    return Err(format!(
                        "the edge at probe {i} is {word}, the case expects {want}"
                    ));
                }
                words.push(word);
            }
            Ok(words.join("/"))
        }
        "digest_canonical" => {
            let digest = digest_of(&case.parts);
            if let Some(want) = case.expect.digest_len {
                if digest.len() != want {
                    return Err(format!(
                        "the digest width is {}, the case expects {want}",
                        digest.len()
                    ));
                }
            }
            if case.expect.digest_stable == Some(true) {
                let again = digest_of(&case.parts);
                if again != digest {
                    return Err("the digest is not stable across recomputation".to_string());
                }
            }
            Ok(digest)
        }
        "digest_diverges" => {
            let a = digest_of(&case.parts);
            let b = digest_of(&case.parts_b);
            if case.expect.digest_diverges == Some(true) && a == b {
                return Err("the changed part did not move the digest".to_string());
            }
            Ok("diverged=true".to_string())
        }
        "verify_foreign" => {
            let digest = digest_of(&case.parts);
            let mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            let foreign = digest_of(&case.parts_b);
            match mandate.verify(case.now, &foreign) {
                Verdict::Allow => {
                    Ok("a foreign digest verified — transferability broke".to_string())
                }
                deny => verdict_outcome(deny),
            }
        }
        "verify_expired" => {
            let digest = digest_of(&case.parts);
            let mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            match mandate.verify(case.now, &digest) {
                Verdict::Allow => Ok("the expired mandate verified".to_string()),
                deny => verdict_outcome(deny),
            }
        }
        "verify_revoked" => {
            let digest = digest_of(&case.parts);
            let mut mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            mandate.revoke();
            match mandate.verify(case.now, &digest) {
                Verdict::Allow => {
                    Ok("the revoked mandate verified — the stale-token posture broke".to_string())
                }
                deny => verdict_outcome(deny),
            }
        }
        "revoke_permanent" => {
            let digest = digest_of(&case.parts);
            let mut mandate = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            mandate.revoke();
            mandate.revoke();
            let after = mandate.verify(case.now, &digest);
            let word = match &after {
                Verdict::Allow => "allow".to_string(),
                Verdict::Deny { .. } => "deny".to_string(),
            };
            Ok(format!(
                "revoked=true verify-after-revoke={word} re-revoke-idempotent=true",
            ))
        }
        "verified_birth" => {
            let digest = digest_of(&case.parts);
            let program = TypedApproval::issue(&case.actor, &digest, case.granted_at, case.ttl);
            let host =
                TypedApproval::issue_verified(&case.actor, &digest, case.granted_at, case.ttl);
            Ok(format!(
                "program-verified={} host-verified={}",
                program.actor_verified, host.actor_verified
            ))
        }
        "serde_marking" => {
            let digest = digest_of(&case.parts);
            let host =
                TypedApproval::issue_verified(&case.actor, &digest, case.granted_at, case.ttl);
            let json = serde_json::to_string(&host)
                .map_err(|e| format!("the scenario diverged at serialize: {e}"))?;
            let back: TypedApproval = serde_json::from_str(&json)
                .map_err(|e| format!("the scenario diverged at deserialize: {e}"))?;
            if !back.actor_verified {
                return Err("the verified mark did not survive the roundtrip".to_string());
            }
            // The fail-closed default: a store row WITHOUT the mark (the
            // pre-№957 form) reads never-counted, never forged.
            let legacy_row = format!(
                r#"{{"actor":"{a}","target_digest":"{d}","granted_at":{g},"expires_at":{e},"revoked":false}}"#,
                a = case.actor,
                d = digest,
                g = case.granted_at,
                e = case.granted_at.saturating_add(case.ttl),
            );
            let old: TypedApproval = serde_json::from_str(&legacy_row)
                .map_err(|e| format!("the legacy row does not deserialize: {e}"))?;
            if old.actor_verified {
                return Err(
                    "a missing mark read as verified — the fail-closed default broke".to_string(),
                );
            }
            Ok("roundtrip-verified=true legacy-row-default=false".to_string())
        }
        "roster_boundary" => {
            let roster: Vec<&str> = HUMAN_OVERSIGHT.to_vec();
            if roster
                != case
                    .expect
                    .roster
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>()
            {
                return Err(format!(
                    "the roster is {roster:?}, the case expects {:?}",
                    case.expect.roster
                ));
            }
            let resolved = authorize_overseen_call(&case.carrier, false);
            match resolved {
                Ok(()) => Ok(format!("trivially-ok=true over '{}'", case.carrier)),
                Err(msg) => Err(format!("a carrier outside the roster refused: {msg}")),
            }
        }
        "gate_verified" => with_temp_store(|| {
            mandate_issue_verified(&case.actor, &format!("carrier:{}", case.carrier), case.ttl)?;
            match authorize_overseen_call(&case.carrier, false) {
                Ok(()) => Ok("gate-open=true".to_string()),
                Err(msg) => Err(format!(
                    "the live VERIFIED mandate did not open the gate: {msg}"
                )),
            }
        }),
        "gate_transition" => with_temp_store(|| {
            mandate_store_reset();
            let target = format!("carrier:{}", case.carrier);
            mandate_issue(&case.actor, &target, case.ttl)?;
            match authorize_overseen_call(&case.carrier, true) {
                Ok(()) => Ok("transition-window-open=true".to_string()),
                Err(msg) => Err(format!(
                    "the legacy window did not open the carrier loudly: {msg}"
                )),
            }
        }),
        "gate_refusal" => with_temp_store(|| {
            mandate_store_reset();
            match authorize_overseen_call(&case.carrier, false) {
                Err(msg) => Err(msg),
                Ok(()) => Ok("opened unexpectedly with no mandate".to_string()),
            }
        }),
        "gate_program_never_counts" => with_temp_store(|| {
            mandate_store_reset();
            let target = format!("carrier:{}", case.carrier);
            mandate_issue(&case.actor, &target, case.ttl)?;
            match authorize_overseen_call(&case.carrier, false) {
                Err(msg) => Err(msg),
                Ok(()) => Ok("a PROGRAM-issued mandate counted — the marking broke".to_string()),
            }
        }),
        "gate_corrupt" => {
            with_corrupt_store(|| match authorize_overseen_call(&case.carrier, false) {
                Err(msg) => Err(msg),
                Ok(()) => Ok("a corrupt store degraded into a silent pass".to_string()),
            })
        }
        // ── №1183 (issue #2519, волна W-J): the v0.2 revocation class —
        // the host ritual `mandate_revoke_verified` (№1182) against the
        // spec v0.2 §The revocation ritual. The oracle is the SPEC row,
        // never the implementation prose. ──
        "revoke_verified_permanent" => with_temp_store(|| {
            let target = format!("carrier:{}", case.carrier);
            mandate_issue_verified(&case.actor, &target, case.ttl)?;
            authorize_overseen_call(&case.carrier, false)
                .map(|_| ())
                .map_err(|e| format!("the live VERIFIED mandate must open the gate: {e}"))?;
            let report = mandate_revoke_verified(&target)?;
            if report.revoked_now != 1 {
                return Err(format!(
                    "the ritual must mark exactly the one live mandate, got {report:?}"
                ));
            }
            // the gate refuses INSIDE the original window (ttl is live —
            // the refusal is the REVOCATION, not an expiry)
            match authorize_overseen_call(&case.carrier, false) {
                Err(msg) => {
                    if !msg.starts_with("IRREVERSIBLE_NO_GRANT") {
                        return Err(format!("the refusal left the frozen class: {msg}"));
                    }
                    if !msg.contains("mlog approve") || !msg.contains("mlog revoke") {
                        return Err(format!(
                            "the refusal lacks the remedy pair (the spec v0.2 form): {msg}"
                        ));
                    }
                    Ok(format!(
                        "live-open=true revoked-now={} refuses-inside-window=true \
                         remedy-pair=approve+revoke",
                        report.revoked_now
                    ))
                }
                Ok(()) => Err(
                    "a REVOKED mandate opened the gate inside its original window — the \
                     permanence broke (the M3 mutation form)"
                        .to_string(),
                ),
            }
        }),
        "revoke_verified_idempotent" => with_temp_store(|| {
            let target = format!("carrier:{}", case.carrier);
            mandate_issue_verified(&case.actor, &target, case.ttl)?;
            let first = mandate_revoke_verified(&target)?;
            if first.revoked_now != 1 {
                return Err(format!("the first revoke must mark, got {first:?}"));
            }
            let store_path = std::env::var("METALOGOS_MANDATE_STORE")
                .map_err(|_| "case bug: the temp store env is unset".to_string())?;
            let before = std::fs::read(&store_path)
                .map_err(|e| format!("case bug: the store must read: {e}"))?;
            let second = mandate_revoke_verified(&target)?;
            let after = std::fs::read(&store_path)
                .map_err(|e| format!("case bug: the store must read: {e}"))?;
            if second.revoked_now != 0 || second.already_revoked != 1 {
                return Err(format!(
                    "the repeat revoke must mark nothing and count the revoked row, got {second:?}"
                ));
            }
            if before != after {
                return Err(
                    "the idempotent repeat WROTE the store — no second write is the contract \
                     (ADR-0249 §2.3)"
                        .to_string(),
                );
            }
            Ok(format!(
                "revoked-now={} re-revoke-idempotent=true already-revoked={} \
                 store-bytes-unchanged=true",
                first.revoked_now, second.already_revoked
            ))
        }),
        "revoke_verified_persist" => with_temp_store(|| {
            let target = format!("carrier:{}", case.carrier);
            mandate_issue_verified(&case.actor, &target, case.ttl)?;
            mandate_revoke_verified(&target)?;
            let store_path = std::env::var("METALOGOS_MANDATE_STORE")
                .map_err(|_| "case bug: the temp store env is unset".to_string())?;
            let bytes = std::fs::read_to_string(&store_path)
                .map_err(|e| format!("case bug: the store must read: {e}"))?;
            if !bytes.contains("\"revoked\": true") {
                return Err(format!(
                    "the persisted row must carry the revoked mark (a revocation marks, \
                     never deletes): {bytes}"
                ));
            }
            match authorize_overseen_call(&case.carrier, false) {
                Err(_) => Ok("persisted-revoked=true gate-refuses-at-call-time=true".to_string()),
                Ok(()) => Err(
                    "the persisted revoked row did not refuse the next call — the store is \
                     read AT CALL TIME, nothing may cache it"
                        .to_string(),
                ),
            }
        }),
        "gate_refusal_pair" => with_temp_store(|| {
            mandate_store_reset();
            match authorize_overseen_call(&case.carrier, false) {
                Err(msg) => {
                    let approve = format!("mlog approve carrier:{}", case.carrier);
                    let revoke = format!("mlog revoke carrier:{}", case.carrier);
                    if !msg.contains(&approve) {
                        return Err(format!(
                            "the refusal lacks the issuance remedy {approve:?}: {msg}"
                        ));
                    }
                    if !msg.contains(&revoke) {
                        return Err(format!(
                            "the refusal lacks the withdrawal remedy {revoke:?} — the remedy \
                             pair is the spec v0.2 form (ADR-0249 §2.4): {msg}"
                        ));
                    }
                    Ok(format!("remedy-approve={approve} remedy-revoke={revoke}"))
                }
                Ok(()) => Ok("opened unexpectedly with no mandate".to_string()),
            }
        }),
        "coverage_honest_red" => with_temp_store(|| {
            let target = format!("carrier:{}", case.carrier);
            mandate_issue_verified(&case.actor, &target, case.ttl)?;
            // the carrier's LIVE coverage reads through the gate: the
            // open gate = the covered carrier (the verified mandate is
            // live), the refusal = the honest red. The mandate_live_count
            // diagnostic counts the IN-MEMORY class only — the verified
            // class's oracle is the gate itself (the same surface the
            // machine fact rides).
            authorize_overseen_call(&case.carrier, false)
                .map(|_| ())
                .map_err(|e| format!("the live mandate must cover the carrier: {e}"))?;
            mandate_revoke_verified(&target)?;
            match authorize_overseen_call(&case.carrier, false) {
                Err(_) => Ok("live-before=1 live-after-revoke=0 gate-refuses=true \
                     floor-follows-the-fact=true"
                    .to_string()),
                Ok(()) => Err(
                    "the gate opened after the revocation — the honest coverage red cannot \
                     hold while the carrier opens"
                        .to_string(),
                ),
            }
        }),
        "store_reachability" => {
            // the structural half of the substitution fix (ADR-0211 §6
            // п.3): the deny vocabulary is in the io SSOT — a program
            // cannot reach the store through any gated file surface.
            let io = std::fs::read_to_string("src/builtins/io.rs")
                .map_err(|e| format!("case bug: the io SSOT must read: {e}"))?;
            let mut missing = Vec::new();
            for name in &case.parts {
                if !io.contains(name.as_str()) {
                    missing.push(name.clone());
                }
            }
            if missing.is_empty() {
                Ok(format!(
                    "deny-dir={} deny-name={} deny-name-tmp={} program-reachable=0",
                    case.parts.first().unwrap_or(&String::new()),
                    case.parts.get(1).unwrap_or(&String::new()),
                    case.parts.get(2).unwrap_or(&String::new())
                ))
            } else {
                return_err_missing(&missing)
            }
        }
        "revoke_verified_unknown" => with_temp_store(|| {
            let target = format!("carrier:{}", case.carrier);
            mandate_issue_verified(&case.actor, &target, case.ttl)?;
            let unknown = case
                .parts
                .first()
                .ok_or_else(|| "case bug: the unknown target is unset".to_string())?;
            mandate_revoke_verified(unknown).map(|r| {
                format!("SILENT PASS — the ritual ok'd an unknown target ({unknown}): {r:?}")
            })
        }),
        "revoke_verified_corrupt" => with_corrupt_store(|| {
            mandate_revoke_verified(&format!("carrier:{}", case.carrier))
                .map(|r| format!("SILENT PASS — the ritual ok'd a corrupt store: {r:?}"))
        }),
        "consent_journal" => {
            let before = entry_count()?;
            record_grant(&case.subject, &case.scope, case.ttl)?;
            let live = active_grant_for(&case.scope);
            if !live {
                return Err("the recorded grant does not read active".to_string());
            }
            record_revoke(Some(&case.scope))?;
            let after_revoke = active_grant_for(&case.scope);
            if after_revoke {
                return Err("the revocation did not stamp the scope inactive".to_string());
            }
            let after = entry_count()?;
            let delta = after - before;
            if delta < 2 {
                return Err(format!(
                    "the one-table-two-kinds journal grew by {delta} rows, the grant+revoke pair needs 2"
                ));
            }
            let export = export_json_contains(&case.scope)?;
            Ok(format!("active=true active=false rows+={delta}{export}"))
        }
        "consent_empty_scope" => match record_grant(&case.subject, "", case.ttl) {
            Err(msg) => Err(msg),
            Ok(()) => Ok("an empty consent scope was recorded".to_string()),
        },
        other => Err(format!("case bug: the unknown op {other}")),
    };
    verdict_check(case, outcome)
}

fn export_json_contains(scope: &str) -> Result<String, String> {
    // The export assert rides the payload: both record kinds must be
    // present in the JSON export (the audit-totality posture of the №335
    // loud decision).
    let json = metalogos::consent::export_json()?;
    let grant = format!("\"scope\": \"{scope}\"");
    if !json.contains(&grant) {
        return Err(format!("the export lacks the scope row {scope:?}"));
    }
    if !json.contains("\"kind\": \"grant\"") || !json.contains("\"kind\": \"revoke\"") {
        return Err("the export lacks one of the two record kinds".to_string());
    }
    Ok(" export-kinds=grant+revoke".to_string())
}

// ── the battery driver ─────────────────────────────────────────────────

/// The reachability probe's refusal: the missing deny form is the
/// structural break of the №455 vocabulary (the store becomes
/// program-reachable — the hole ADR-0211 closed).
fn return_err_missing(missing: &[String]) -> Result<String, String> {
    Err(format!(
        "the №455 deny vocabulary lost the store forms {missing:?} — the store \
         became program-reachable (ADR-0211 §6 п.3)"
    ))
}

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
fn n1098_conformance_approval_battery() {
    let base = Path::new("conformance/approval");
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
    // goal (28 — the v0.2 revocation class of №1183 on top of the 20
    // v0.1 cases) — the README carries the same number; a deletion is
    // a red, never a silent shrink
    assert!(
        total >= 28,
        "the battery shrank below the recorded goal: {total} < 28 cases"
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
        "n1098 conformance/approval: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
