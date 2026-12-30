// ── Naryad №1095 (issue #2284, wave N-1, P2): the N2 conformance set ──
//
// conformance/replay/ — the machine-readable case battery of niche C8
// (the forensic ledger: the decision trace + the hash chain + the
// replay contract, docs/spec/forensic-ledger.md v0.1 + ADR-0210). The
// cases are DATA: this runner knows NO expectations outside the case
// files — every `expect` lives in the YAML, and a silent pass of a
// negative is the RUNNER'S failure (SILENT PASS — the fail-closed
// posture of the C1–C7 sets).
//
// The reference implementation driven here: the decision-trace kernel
// `src/decision_trace.rs` (№892 — the typed trace, the canonical
// \x1f row, the REPLAY_MATCH reconciliation, the №893 replay_gate) and
// the Action Ledger `src/ledger.rs` (№393 — the append-only Ed25519
// prev-hash chain: append, snapshot, the JSONL/in-toto export, the
// №415 structural verdict). The trace log is a pure in-memory struct;
// the Ledger is the process-global in-memory contour this test owns
// end to end. The live replay/verify pin is
// `tests/naryad_415_ledger_verify.rs` + the kernel_tests inside
// `src/decision_trace.rs` — this battery pins the FORMAT contract
// seams, not the runtime.
//
// The battery: 40 cases (20 positive/boundary + 20 negative) — the case
// count is only-up (the conformance/replay/README.md contract; the
// issue's target is 30 — exceeded by the first battery; the plan's
// ≥50-per-set metric is the year-scale N2 line).

#![allow(clippy::disallowed_methods)]

use metalogos::decision_trace::{
    canonical_trace, canonical_trace_digest, replay_gate, verify_replay, DecisionCarrier,
    DecisionTrace, DecisionTraceLog,
};
use metalogos::incident_report::{build_incident_report, verify_incident_report};
use metalogos::ledger::{
    args_hash_of, key_id_of, ledger_verify, records_from_jsonl, records_to_jsonl, verify_records,
    LedgerRecord, LedgerVerifySource, GENESIS_PREV_HASH,
};
use serde::Deserialize;
use serde_yaml::Value as Yaml;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};

/// The recorded only-up floor of the set (README v2: 44 cases —
/// №1166 grows the battery with the incident-report producer ops).
const CASE_FLOOR: usize = 44;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the spec_norm citation stays YAML-ONLY: the runner never reads it
    op: String,
    #[serde(default)]
    probes: Vec<Yaml>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
}

// ── the probe extraction ───────────────────────────────────────────────

fn probe_str(p: &Yaml, key: &str) -> String {
    p.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
        .to_string()
}

fn probe_usize(p: &Yaml, key: &str) -> usize {
    p.get(key)
        .and_then(|v| v.as_u64())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key)) as usize
}

fn probe_str_list(p: &Yaml, key: &str) -> Vec<String> {
    p.get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .map(|x| x.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
}

fn probe_opt_str_list(p: &Yaml, key: &str) -> Option<Vec<String>> {
    p.get(key).and_then(|v| v.as_sequence()).map(|seq| {
        seq.iter()
            .map(|x| x.as_str().unwrap_or_default().to_string())
            .collect()
    })
}

// ── the file seam ──────────────────────────────────────────────────────

fn read_repo_file(rel: &str) -> Result<String, String> {
    std::fs::read_to_string(rel).map_err(|e| format!("the file {} is unreadable: {}", rel, e))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

// ── the trace seam (the typed decision trace, ADR-0210 §2.1) ───────────

fn probe_trace(p: &Yaml) -> Result<DecisionTrace, String> {
    let carrier = match probe_str(p, "carrier").as_str() {
        "language" => DecisionCarrier::Language,
        "local" => DecisionCarrier::Local,
        other => return Err(format!("case bug: unknown carrier {}", other)),
    };
    DecisionTrace::new(
        &probe_str(p, "decision"),
        carrier,
        &probe_str_list(p, "inputs"),
        &probe_str(p, "contract_name"),
        &probe_str(p, "model_version"),
        &probe_str(p, "provider_version"),
        &probe_str_list(p, "grants"),
        &probe_str_list(p, "refusals"),
        &probe_str_list(p, "degradations"),
        &probe_str_list(p, "outputs"),
        p.get("ts")
            .and_then(|v| v.as_u64())
            .unwrap_or(1_700_000_000),
    )
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

// ── the ledger seam (the append-only Ed25519 chain, №393) ──────────────

/// The process-global Ledger, bootstrapped with probe records. This test
/// binary owns the process's ledger thread end to end (each test file is
/// its own process; the single #[test] runs sequentially).
fn ledger_bootstrap() -> Vec<LedgerRecord> {
    for i in 0..3 {
        metalogos::ledger::record(
            "conformance_probe",
            "conformance-runner",
            "c8",
            &format!("probe detail {}", i),
        );
    }
    let records = metalogos::ledger::all_records().expect("the ledger is readable");
    assert!(
        records.len() >= 3,
        "the exported chain needs content: {} records",
        records.len()
    );
    records
}

fn ledger_jsonl() -> String {
    metalogos::ledger::export_jsonl().expect("the ledger export succeeds")
}

/// Seed N decision-trace rows into the live contour through the №892
/// consumption API (`record_trace` — the journal of the decision is a
/// Ledger row keyed by the trace digest, never a parallel store). The
/// incident-report producer refuses a ZERO-trace contour (ADR-0246
/// §2.3), so the incident ops seed their rows first (the №1164 test
/// harness pattern).
fn seed_trace_rows(n: usize) {
    for i in 0..n {
        let t = DecisionTrace::new(
            "conformance.incident@replay",
            DecisionCarrier::Local,
            &[format!("{:064x}", 0xc8u64 + i as u64)],
            "",
            "",
            "",
            &[],
            &[],
            &[],
            &[format!("{:064x}", 0xd8u64 + i as u64)],
            1_700_000_500 + i as u64,
        )
        .expect("the seeded trace is constructible");
        metalogos::decision_trace::record_trace("conformance-runner", "c8", &t);
    }
}

/// Splice CHAIN B's bytes into the CHAIN (VERBATIM) section of a built
/// report (the substitution attack — the pin must catch it).
fn splice_chain(report: &str, chain_b: &str) -> Result<String, String> {
    let begin = metalogos::incident_report::CHAIN_BEGIN;
    let end = metalogos::incident_report::CHAIN_END;
    let start = report
        .find(begin)
        .ok_or("the report carries no CHAIN BEGIN marker")?
        + begin.len()
        + 1;
    let stop = report[start..]
        .find(end)
        .ok_or("the report carries no CHAIN END marker")?
        + start;
    Ok(report[..start].to_string() + chain_b + &report[stop..])
}

/// Delete the FIRST trace-row line from a built report (the §5-step-2
/// stripping attack — the pin must catch it).
fn strip_first_trace_row(report: &str) -> Result<String, String> {
    let begin = metalogos::incident_report::TRACE_BEGIN;
    let start = report
        .find(begin)
        .ok_or("the report carries no TRACE BEGIN marker")?
        + begin.len()
        + 1;
    let row_end = report[start..]
        .find('\n')
        .ok_or("the trace section carries no row")?
        + start;
    Ok(report[..start].to_string() + &report[row_end..])
}

// ── the op dispatch: Ok(detail) = the format answered as the case
// expects, Err(msg) = the format refused (or diverged). The VERDICT
// MATRIX at the bottom decides pass/fail. ──────────────────────────────

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // ── the positives ──────────────────────────────────────────────
        "construct_trace" => {
            for p in &case.probes {
                if !p.get("decision").is_some() {
                    continue; // the expectation probe (no decision field)
                }
                let trace = probe_trace(p)?;
                if canonical_trace_digest(&trace) != trace.trace_digest {
                    return Err("the constructed trace does not re-derive its digest".to_string());
                }
                if let Some(expect) = probe_opt_str_list(p, "expect_refusals_sorted_deduped") {
                    if trace.refusals != expect {
                        return Err(format!(
                            "the refusals ride {:?}, the case expects {:?} (sorted, deduped)",
                            trace.refusals, expect
                        ));
                    }
                }
                if let Some(expect) = probe_opt_str_list(p, "expect_degradations") {
                    if trace.degradations != expect {
                        return Err(format!(
                            "the degradations ride {:?}, the case expects {:?}",
                            trace.degradations, expect
                        ));
                    }
                }
            }
            Ok("the trace constructed, digest-pinned, the typed fields recorded".to_string())
        }
        "trace_digest_determinism" => {
            let mut digests: Vec<String> = Vec::new();
            for p in &case.probes {
                let trace = probe_trace(p)?;
                digests.push(trace.trace_digest.clone());
            }
            if digests.windows(2).any(|w| w[0] != w[1]) {
                return Err(format!(
                    "the digest is not deterministic over identical fields: {:?}",
                    digests
                ));
            }
            Ok(format!(
                "identical fields → identical digest {}",
                digests[0]
            ))
        }
        "canonical_row_form" => {
            for p in &case.probes {
                let trace = probe_trace(p)?;
                let row = canonical_trace(&trace);
                if !row.contains('\u{1f}') {
                    return Err("the canonical row carries no \\x1f separator".to_string());
                }
                if canonical_trace_digest(&trace) != sha256_hex(row.as_bytes()) {
                    return Err("the digest is not the SHA-256 over the canonical row".to_string());
                }
            }
            Ok("the canonical row is the \\x1f-joined form; the digest is its SHA-256".to_string())
        }
        "log_append" => {
            let mut log = DecisionTraceLog::new();
            let mut first_decision = String::new();
            for p in &case.probes {
                if p.get("decision").is_none() {
                    continue; // the expectation probe carries no trace
                }
                let trace = probe_trace(p)?;
                if first_decision.is_empty() {
                    first_decision = trace.decision.clone();
                }
                log.append(trace)
                    .map_err(|e| format!("the append refused: {}", e))?;
            }
            let expect_rows = case
                .probes
                .iter()
                .find_map(|p| p.get("expect_rows").and_then(|v| v.as_u64()))
                .unwrap_or(0) as usize;
            if log.len() != expect_rows {
                return Err(format!(
                    "the log carries {} rows, the case expects {}",
                    log.len(),
                    expect_rows
                ));
            }
            if let Some(rows_for) = case
                .probes
                .iter()
                .find_map(|p| p.get("rows_for").and_then(|v| v.as_str()))
            {
                let expect_count = case
                    .probes
                    .iter()
                    .find_map(|p| p.get("rows_for_count").and_then(|v| v.as_u64()))
                    .unwrap_or(0) as usize;
                let got = log.rows_for(rows_for).len();
                if got != expect_count {
                    return Err(format!(
                        "rows_for({}) = {}, the case expects {}",
                        rows_for, got, expect_count
                    ));
                }
            }
            let _ = first_decision;
            Ok(format!("{} rows appended; rows_for reconciles", log.len()))
        }
        "log_digest_determinism" => {
            // one log built twice from the SAME probes → the same digest
            let build = || -> Result<DecisionTraceLog, String> {
                let mut log = DecisionTraceLog::new();
                for p in &case.probes {
                    let trace = probe_trace(p)?;
                    log.append(trace)
                        .map_err(|e| format!("the append refused: {}", e))?;
                }
                Ok(log)
            };
            let d1 = build()?.digest();
            let d2 = build()?.digest();
            if d1 != d2 {
                return Err(format!(
                    "the log digest is not deterministic: {} vs {}",
                    d1, d2
                ));
            }
            Ok(format!("identical logs → identical digest {}", d1))
        }
        "replay_match_happy" => {
            for p in &case.probes {
                let trace = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(trace.clone())
                    .map_err(|e| format!("the append refused: {}", e))?;
                let row = verify_replay(&trace, &log)?;
                if row.trace_digest != trace.trace_digest {
                    return Err("the reconciled row is not the recorded claim".to_string());
                }
            }
            Ok(
                "verify(trace, log) MATCHES: the recorded row returned, the model never re-runs"
                    .to_string(),
            )
        }
        "replay_gate_ok" => {
            for p in &case.probes {
                let trace = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(trace.clone())
                    .map_err(|e| format!("the append refused: {}", e))?;
                replay_gate(&trace.decision, Some(&trace), &log)?;
            }
            Ok(
                "the №893 gate passes the verified claim — the happy path journals nothing"
                    .to_string(),
            )
        }
        "ledger_chain_verify" => {
            let records = ledger_bootstrap();
            let head = metalogos::ledger::head_hash()?;
            let report = verify_records(&records, Some(&head), None)?;
            if report.records != records.len() as u64 {
                return Err(format!(
                    "the report counts {} records, the chain carries {}",
                    report.records,
                    records.len()
                ));
            }
            if report.head_hash != head {
                return Err("the verified head is not the live head".to_string());
            }
            Ok(format!(
                "the {}-record chain verifies against the live head {}",
                records.len(),
                &head[..16]
            ))
        }
        "ledger_head_linkage" => {
            let records = ledger_bootstrap();
            for (i, r) in records.iter().enumerate() {
                if i == 0 {
                    if r.seq != 0 {
                        return Err(format!("the first record is seq {}, not genesis 0", r.seq));
                    }
                    if r.prev_hash != GENESIS_PREV_HASH {
                        return Err("the genesis prev-hash is not the documented zeros".to_string());
                    }
                } else if r.prev_hash != records[i - 1].hash {
                    return Err(format!("record {} does not link to its predecessor", r.seq));
                }
            }
            Ok(format!(
                "{} records link prev-hash → hash end to end",
                records.len()
            ))
        }
        "ledger_snapshot" => {
            let head_before = metalogos::ledger::head_hash()?;
            let pinned = metalogos::ledger::snapshot()?;
            let records = metalogos::ledger::all_records()?;
            let last = records.last().ok_or("the chain is empty")?;
            if last.kind != "snapshot" {
                return Err(format!(
                    "the last record kind is `{}`, not `snapshot`",
                    last.kind
                ));
            }
            if last.prev_hash != head_before {
                return Err(
                    "the snapshot record does not anchor the head at the moment of the call"
                        .to_string(),
                );
            }
            if pinned != last.hash {
                return Err("the snapshot returned a hash other than its own record".to_string());
            }
            let head_now = metalogos::ledger::head_hash()?;
            if head_now != pinned {
                return Err("the live head did not advance to the snapshot record".to_string());
            }
            verify_records(&records, Some(&head_now), None)?;
            Ok(format!(
                "the snapshot anchored {} and the chain still verifies",
                &head_before[..16]
            ))
        }
        "ledger_args_hash" => {
            let mut digests: Vec<String> = Vec::new();
            for p in &case.probes {
                let d = probe_str(p, "detail");
                let h = args_hash_of(&d);
                if !is_sha256_hex(&h) {
                    return Err(format!("the args_hash is not sha256 hex: {}", h));
                }
                digests.push(h);
            }
            if digests.len() == 2 && digests[0] == digests[1] {
                return Err("different args produced the same hash".to_string());
            }
            Ok("the args_hash is the sha256-hex identity of the detail".to_string())
        }
        "ledger_key_id_form" => {
            let records = ledger_bootstrap();
            let r = records.first().ok_or("the chain is empty")?;
            let key_id = key_id_of(&r.pubkey).ok_or("the pubkey builds no key_id")?;
            if key_id.len() != 16 || !key_id.bytes().all(|b| b.is_ascii_hexdigit()) {
                return Err(format!("the key_id is not 16 hex chars: {}", key_id));
            }
            let decoded = hex::decode(&r.pubkey)
                .map_err(|e| format!("case bug: the pubkey is not hex: {}", e))?;
            if key_id != sha256_hex(&decoded)[..16] {
                return Err("the key_id is not sha256(pubkey bytes)[..16]".to_string());
            }
            if key_id != r.key_id {
                return Err("the record's key_id disagrees with the re-derived one".to_string());
            }
            Ok(format!("the key_id {} is the pubkey fingerprint", key_id))
        }
        "ledger_jsonl_roundtrip" => {
            let records = ledger_bootstrap();
            let jsonl = ledger_jsonl();
            let parsed = records_from_jsonl(&jsonl)?;
            if parsed.len() != records.len() {
                return Err(format!(
                    "the parsed chain carries {} records, the export carried {}",
                    parsed.len(),
                    records.len()
                ));
            }
            for (a, b) in records.iter().zip(parsed.iter()) {
                if a.hash != b.hash || a.seq != b.seq {
                    return Err(format!("the roundtrip diverged at seq {}", a.seq));
                }
            }
            verify_records(&parsed, None, None)?;
            Ok(format!(
                "{} records round-trip through the JSONL stream",
                records.len()
            ))
        }
        "ledger_jsonl_verdict_ok" => {
            let _ = ledger_bootstrap();
            let jsonl = ledger_jsonl();
            let verdict = ledger_verify(LedgerVerifySource::Jsonl(&jsonl), None, None);
            if !verdict.ok {
                return Err(format!(
                    "the structural verdict is not ok: {:?}",
                    verdict.fault
                ));
            }
            if verdict.fault.is_some() {
                return Err("a green verdict carries a fault".to_string());
            }
            Ok(format!(
                "the structural verdict: ok over {} records (№415)",
                verdict.records
            ))
        }
        "ledger_intoto_export" => {
            let records = ledger_bootstrap();
            let intoto = metalogos::ledger::export_intoto()?;
            if !intoto.contains("https://in-toto.io/Statement/v0.1") {
                return Err("the export carries no in-toto Statement _type".to_string());
            }
            let lines = intoto.lines().count();
            if lines != records.len() {
                return Err(format!(
                    "the export carries {} statements, the chain carries {} records",
                    lines,
                    records.len()
                ));
            }
            Ok(format!("{} in-toto Statements (ADR-0157)", lines))
        }
        "ledger_verify_report_shape" => {
            let records = ledger_bootstrap();
            let head = metalogos::ledger::head_hash()?;
            let report = verify_records(&records, Some(&head), None)?;
            if report.anchored_start {
                return Err("a genesis start reported anchored_start=true".to_string());
            }
            if report.distinct_keys == 0 {
                return Err("the report counts zero distinct keys".to_string());
            }
            Ok(format!(
                "the report: {} records, {} distinct keys, genesis start",
                report.records, report.distinct_keys
            ))
        }
        "static_fact" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let token = probe_str(p, "contains");
                let text = read_repo_file(&file)?;
                if !text.contains(&token) {
                    return Err(format!("refused: {} carries no `{}`", file, token));
                }
            }
            Ok("the static facts hold".to_string())
        }
        // ── the negatives: Ok = the WRONG claim HOLDS (a SILENT PASS is
        // the runner's failure), Err = the claim is refused ─────────────
        "construct_refusal" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the refusal case carries no probes".to_string())?;
            {
                let scenario = probe_str(p, "scenario");
                let needle = probe_str(p, "expect_err_contains");
                let mut probe = serde_yaml::Mapping::new();
                let mut insert = |k: &str, v: Yaml| {
                    probe.insert(Yaml::String(k.to_string()), v);
                };
                let list = |items: &[&str]| {
                    Yaml::Sequence(items.iter().map(|s| Yaml::String(s.to_string())).collect())
                };
                insert(
                    "decision",
                    Yaml::String("invoke_db_execute_with_grant".into()),
                );
                insert("carrier", Yaml::String("language".into()));
                insert("contract_name", Yaml::String("local-roster".into()));
                insert("model_version", Yaml::String("mock-1".into()));
                insert("provider_version", Yaml::String("provider-1".into()));
                insert(
                    "ts",
                    Yaml::Number(serde_yaml::Number::from(1_700_000_000u64)),
                );
                let d = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
                let e = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
                // the FULL default probe first — the scenario arm then
                // overrides exactly one field (Mapping::insert replaces)
                insert("inputs", list(&[d]));
                insert("outputs", list(&[e]));
                insert("grants", list(&["grant-1"]));
                insert("refusals", Yaml::Sequence(vec![]));
                insert("degradations", Yaml::Sequence(vec![]));
                match scenario.as_str() {
                    "empty_decision" => insert("decision", Yaml::String("  ".into())),
                    "no_inputs" => insert("inputs", Yaml::Sequence(vec![])),
                    "raw_payload_input" => {
                        insert("inputs", list(&["raw prompt text, never a digest"]))
                    }
                    "language_no_contract" => insert("contract_name", Yaml::String("".into())),
                    "language_no_versions" => {
                        insert("model_version", Yaml::String("".into()));
                        insert("provider_version", Yaml::String("".into()));
                    }
                    "bad_refusal_word" => insert("refusals", list(&["NEW_COINED_CLASS"])),
                    "empty_grant" => insert("grants", list(&["  "])),
                    other => return Err(format!("case bug: unknown construct scenario {}", other)),
                }
                let yaml_p = Yaml::Mapping(probe);
                match probe_trace(&yaml_p) {
                    Ok(_) => Ok(format!(
                        "the claim holds — the constructor ACCEPTED the {} trace",
                        scenario
                    )),
                    Err(msg) => {
                        if !msg.contains(&needle) {
                            return Err(format!(
                                "refused, but the refusal does not name itself: expected `{}` in `{}`",
                                needle, msg
                            ));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "log_duplicate_append" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| format!("case bug: {} carries no probes", "log_duplicate_append"))?;
            {
                let trace = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(trace.clone())
                    .map_err(|e| format!("setup bug: the first append refused: {}", e))?;
                match log.append(trace) {
                    Ok(_) => Ok("the claim holds — the duplicate row was ACCEPTED".to_string()),
                    Err(msg) => {
                        if !msg.contains("already in the log") {
                            return Err(format!(
                                "refused, but the refusal does not name itself: {}",
                                msg
                            ));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "replay_claim_altered" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| format!("case bug: {} carries no probes", "replay_claim_altered"))?;
            {
                let trace = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(trace.clone())
                    .map_err(|e| format!("setup bug: {}", e))?;
                // the claim edited AFTER the write: the outputs swapped,
                // the digest NOT recomputed
                let mut claim = trace.clone();
                claim.outputs = vec![
                    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".to_string(),
                ];
                match verify_replay(&claim, &log) {
                    Ok(_) => Ok("the claim holds — the altered claim was ACCEPTED".to_string()),
                    Err(msg) => {
                        if !msg.contains("does not re-derive its digest") {
                            return Err(format!(
                                "refused, but not by the self-consistency step: {}",
                                msg
                            ));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "replay_output_swap" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| format!("case bug: {} carries no probes", "replay_output_swap"))?;
            {
                let recorded = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(recorded.clone())
                    .map_err(|e| format!("setup bug: {}", e))?;
                // the claim re-derives ITS OWN digest honestly — over a
                // DIFFERENT output set: the divergence is in the FIELD
                let mut claim = recorded.clone();
                claim.outputs = vec![
                    "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc".to_string(),
                ];
                claim.trace_digest = canonical_trace_digest(&claim);
                match verify_replay(&claim, &log) {
                    Ok(_) => Ok("the claim holds — the divergent claim was ACCEPTED".to_string()),
                    Err(msg) => {
                        if !msg.contains("on outputs") {
                            return Err(format!(
                                "refused, but the first diverging field is not named: {}",
                                msg
                            ));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "replay_unknown_decision" => {
            let p = case.probes.first().ok_or_else(|| {
                format!("case bug: {} carries no probes", "replay_unknown_decision")
            })?;
            {
                let trace = probe_trace(p)?;
                let log = DecisionTraceLog::new();
                match verify_replay(&trace, &log) {
                    Ok(_) => {
                        Ok("the claim holds — an unrecorded decision was ACCEPTED".to_string())
                    }
                    Err(msg) => {
                        if !msg.contains("no recorded trace covers decision") {
                            return Err(format!("refused by another step: {}", msg));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "replay_no_outputs" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| format!("case bug: {} carries no probes", "replay_no_outputs"))?;
            {
                let trace = probe_trace(p)?;
                let mut log = DecisionTraceLog::new();
                log.append(trace.clone())
                    .map_err(|e| format!("setup bug: {}", e))?;
                match verify_replay(&trace, &log) {
                    Ok(_) => Ok("the claim holds — an outputless trace was ACCEPTED".to_string()),
                    Err(msg) => {
                        if !msg.contains("no verifiable output") {
                            return Err(format!("refused by another step: {}", msg));
                        }
                        Err(format!("refused: {}", msg))
                    }
                }
            }
        }
        "replay_gate_none" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: replay_gate_none carries no probes".to_string())?;
            let decision = probe_str(p, "decision");
            let log = DecisionTraceLog::new();
            match replay_gate(&decision, None, &log) {
                Ok(_) => Ok("the claim holds — the gate allowed WITHOUT a trace".to_string()),
                Err(msg) => {
                    if !msg.contains("refuses BEFORE the effect") {
                        return Err(format!("refused by another step: {}", msg));
                    }
                    Err(format!("refused: {}", msg))
                }
            }
        }
        "ledger_altered_record" => {
            let _ = ledger_bootstrap();
            let mut records = records_from_jsonl(&ledger_jsonl())?;
            let position = case
                .probes
                .first()
                .map(|p| probe_usize(p, "expect_fault_position"))
                .unwrap_or(1);
            let target = records
                .get_mut(position - 1)
                .ok_or_else(|| format!("case bug: no record at position {}", position))?;
            target.scope = "tampered-scope".to_string();
            let jsonl = records_to_jsonl(&records);
            let verdict = ledger_verify(LedgerVerifySource::Jsonl(&jsonl), None, None);
            if verdict.ok {
                return Ok("the claim holds — the altered record was ACCEPTED".to_string());
            }
            match &verdict.fault {
                Some(fault) => {
                    if fault.record != Some(position as u64) {
                        return Err(format!(
                            "refused, but at {:?} not position {}",
                            fault.record, position
                        ));
                    }
                    Err(format!("refused: {}", fault.reason))
                }
                None => Err("refused without a structural fault position".to_string()),
            }
        }
        "ledger_truncated_chain" => {
            let records = ledger_bootstrap();
            let head = metalogos::ledger::head_hash()?;
            let truncated = &records[..records.len() - 1];
            match verify_records(truncated, Some(&head), None) {
                Ok(_) => {
                    Ok("the claim holds — the truncated chain passed the head anchor".to_string())
                }
                Err(msg) => {
                    if !msg.contains("head") && !msg.contains("expected") {
                        return Err(format!("refused by another step: {}", msg));
                    }
                    Err(format!("refused: {}", msg))
                }
            }
        }
        "ledger_substituted_record" => {
            let _ = ledger_bootstrap();
            let mut records = records_from_jsonl(&ledger_jsonl())?;
            let position = case
                .probes
                .first()
                .map(|p| probe_usize(p, "expect_fault_position"))
                .unwrap_or(2);
            if records.len() < position {
                return Err("case bug: the chain is too short for the substitution".to_string());
            }
            // the WHOLE record payload substituted (a foreign row spliced
            // in), its recorded hash/sig left untouched
            let foreign = records[position - 2].clone();
            records[position - 1] = LedgerRecord {
                seq: records[position - 1].seq,
                ..foreign
            };
            let jsonl = records_to_jsonl(&records);
            let verdict = ledger_verify(LedgerVerifySource::Jsonl(&jsonl), None, None);
            if verdict.ok {
                return Ok("the claim holds — the substituted record was ACCEPTED".to_string());
            }
            match &verdict.fault {
                Some(fault) => {
                    if fault.record != Some(position as u64) {
                        return Err(format!(
                            "refused, but at {:?} not position {}",
                            fault.record, position
                        ));
                    }
                    Err(format!("refused: {}", fault.reason))
                }
                None => Err("refused without a structural fault position".to_string()),
            }
        }
        "ledger_foreign_anchor" => {
            let records = ledger_bootstrap();
            match verify_records(&records, Some(GENESIS_PREV_HASH), None) {
                Ok(_) => Ok(
                    "the claim holds — the chain passed against the WRONG head anchor".to_string(),
                ),
                Err(msg) => {
                    if !msg.contains("head") && !msg.contains("expected") {
                        return Err(format!("refused by another step: {}", msg));
                    }
                    Err(format!("refused: {}", msg))
                }
            }
        }
        "absence_claim" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let forbidden = probe_str_list(p, "forbidden");
                let text = read_repo_file(&file)?;
                for t in &forbidden {
                    if text.contains(t.as_str()) {
                        return Ok(format!("the claim holds — {} carries `{}`", file, t));
                    }
                }
            }
            Err("refused: the spec makes no such claim — the honest limit holds".to_string())
        }
        "incident_report_assemble" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the assemble case carries no probes".to_string())?;
            let n = probe_usize(p, "trace_rows");
            seed_trace_rows(n);
            let chain = ledger_jsonl();
            let a = build_incident_report(&chain, None, None)?;
            let b = build_incident_report(&chain, None, None)?;
            if a.report != b.report {
                return Err("the double build DIVERGED — the determinism contract                             (ADR-0246 §2.2) is broken"
                    .to_string());
            }
            if a.traces as usize != n {
                return Err(format!(
                    "the report carries {} trace rows, the case seeded {}",
                    a.traces, n
                ));
            }
            verify_incident_report(&a.report)?;
            if a.report_digest.len() != 64
                || !a
                    .report_digest
                    .chars()
                    .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            {
                return Err(format!(
                    "the report digest is not the 64-hex form: {}",
                    a.report_digest
                ));
            }
            Ok(format!(
                "the double build is byte-identical, the pin re-verifies over {} trace                  rows, the digest rides the 64-hex form ({}…; ADR-0246 §2.2)",
                a.traces,
                &a.report_digest[..8]
            ))
        }
        "incident_report_tamper" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the tamper case carries no probes".to_string())?;
            let scenario = probe_str(p, "scenario");
            let needle = probe_str(p, "expect_err_contains");
            seed_trace_rows(1);
            let chain = ledger_jsonl();
            let (detail, accepted) = match scenario.as_str() {
                "chain_mismatch" => {
                    // the substitution: the report's CHAIN section is
                    // spliced with a DIFFERENT valid chain — the pin
                    // recomputation over the quoted parts must diverge
                    let rep = build_incident_report(&chain, None, None)
                        .map_err(|e| format!("setup bug: the honest build refused: {}", e))?;
                    metalogos::ledger::record(
                        "conformance_probe",
                        "conformance-runner",
                        "c8",
                        "the substitution chain-b marker",
                    );
                    let chain_b = ledger_jsonl();
                    let spliced = splice_chain(&rep.report, &chain_b)?;
                    match verify_incident_report(&spliced) {
                        Err(e) => (e, false),
                        Ok(()) => (
                            "the spliced report PASSED the pin recheck — the chain                              substitution is invisible"
                                .to_string(),
                            true,
                        ),
                    }
                }
                "traces_stripped" => {
                    // the §5-step-2 stripping: a trace-row line deleted from
                    // the built report — the pin must diverge
                    let rep = build_incident_report(&chain, None, None)
                        .map_err(|e| format!("setup bug: the honest build refused: {}", e))?;
                    let cut = strip_first_trace_row(&rep.report)?;
                    match verify_incident_report(&cut) {
                        Err(e) => (e, false),
                        Ok(()) => (
                            "the row-stripped report PASSED the pin recheck".to_string(),
                            true,
                        ),
                    }
                }
                "anchor_contradicts" => {
                    // the wholesale-rewrite catch at the report level: the
                    // head pin that does not match the chain refuses AT THE
                    // PRODUCER (the runbook §3 posture)
                    let wrong_head = "e".repeat(64);
                    match build_incident_report(&chain, Some(&wrong_head), None) {
                        Err(e) => (e, false),
                        Ok(_) => (
                            "the contradicting anchor pin was ACCEPTED".to_string(),
                            true,
                        ),
                    }
                }
                other => return Err(format!("case bug: unknown incident scenario {}", other)),
            };
            if accepted {
                return Ok(detail); // the SILENT PASS — the matrix fails the negative
            }
            if !detail.contains(&needle) {
                return Ok(format!(
                    "the refusal does not name the expected form «{}»: {}",
                    needle, detail
                )); // the wrong-form refusal — the case is RED
            }
            Err(format!("refused ({}): {}", scenario, detail))
        }
        other => Err(format!("case bug: unknown op {}", other)),
    }
}

// ── the walk + the verdict matrix ──────────────────────────────────────

fn load_cases(dir: &Path) -> Vec<(PathBuf, Case)> {
    let mut out = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} is unreadable: {}", dir.display(), e))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "yaml").unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let text = std::fs::read_to_string(e.path())
            .unwrap_or_else(|err| panic!("{} is unreadable: {}", e.path().display(), err));
        let case: Case = serde_yaml::from_str(&text)
            .unwrap_or_else(|err| panic!("{} is not a valid case: {}", e.path().display(), err));
        out.push((e.path(), case));
    }
    out
}

#[test]
fn n1095_the_replay_conformance_battery() {
    let base = Path::new("conformance/replay");
    let positives = load_cases(&base.join("cases"));
    let negatives = load_cases(&base.join("negative"));
    assert!(
        positives.len() + negatives.len() >= CASE_FLOOR,
        "the only-up floor: the set carries {} cases, the recorded floor is {}",
        positives.len() + negatives.len(),
        CASE_FLOOR
    );

    let mut failures: Vec<String> = Vec::new();
    for (path, case) in &positives {
        let outcome = run_case(case);
        match (outcome, case.expect.verdict.as_str()) {
            (Ok(detail), "ok") => println!("ok   {} — {}", case.id, detail),
            (Err(msg), "ok") => failures.push(format!(
                "{}: DIVERGED (the format refused a conforming input): {}",
                path.display(),
                msg
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }
    for (path, case) in &negatives {
        let outcome = run_case(case);
        match (outcome, case.expect.verdict.as_str()) {
            (Err(detail), "error") => println!("ref  {} — {}", case.id, detail),
            (Ok(_detail), "error") => failures.push(format!(
                "{}: SILENT PASS (the negative was accepted — the format must refuse)",
                path.display()
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }

    assert!(
        failures.is_empty(),
        "the conformance battery failed ({} divergences):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
