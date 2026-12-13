// ── Naryad №1088 (issue #2277, wave N-1, P2): the N2 conformance set ──
//
// conformance/attest/ — the machine-readable case battery of niche C1
// (the attestation-bundle format, docs/spec/compliance-evidence.md
// v0.1). The cases are DATA: this runner knows NO expectations outside
// the case files — every `expect` lives in the YAML, and a silent pass
// of a negative is the RUNNER'S failure (the fail-closed posture of the
// spec's refusal set).
//
// Honest scope correction vs the issue text: the reference
// implementation driven here is the C1 compliance kernel —
// `src/compliance.rs` + `src/compliance_pack.rs` (the bundle the spec
// fixes). `tests/naryad_825_attest.rs` / `mlog attest` is the C4
// Reflex-distillation domain — a DIFFERENT contract that shares a root
// word (the C1 spec §2 states this boundary explicitly, №832 froze it),
// so the set drives the compliance kernel, not nn::attest.
//
// The battery: 40 cases (20 positive/boundary + 20 negative) — the
// case count is only-up (the conformance/attest/README.md contract;
// the plan's ≥50-per-set metric is the year-scale N2 line, not this
// first battery).

#![allow(clippy::disallowed_methods)]

use metalogos::compliance::{subject_digest, Attestation, AttestationMap, Evidence, EvidenceKind};
use metalogos::compliance_pack::{
    compile_package, count_live_rows, count_raw_rows, package_digest_of, parse_row_line,
    verify_row_digests,
};
use metalogos::refusal_algebra::Verdict;
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the case's spec_norm citation (docs/spec/… §…) stays YAML-ONLY:
    // the runner never reads it, and the debt gate counts every
    // dead-code allow attribute — an unused field would move the fact up
    op: String,
    #[serde(default)]
    now: u64,
    #[serde(default)]
    verify_now: Option<u64>,
    #[serde(default)]
    claim: Option<String>,
    #[serde(default)]
    garbage: Option<String>,
    #[serde(default)]
    mutate: Option<Mutate>,
    #[serde(default)]
    rows: Vec<RowSpec>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Mutate {
    find: String,
    replace: String,
}

#[derive(Deserialize, Debug, Clone)]
struct RowSpec {
    actor: String,
    subject: String,
    parts: Vec<String>,
    claim: String,
    kind: String,
    reference: String,
    digest: String,
    #[serde(default = "default_true")]
    resolves: bool,
    #[serde(default)]
    live_digest: Option<String>,
    verifier: String,
    issued_at: u64,
    ttl: u64,
}

fn default_true() -> bool {
    true
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    rows_total: Option<usize>,
    #[serde(default)]
    rows_live: Option<usize>,
    #[serde(default)]
    contains: Option<String>,
}

/// The op outcome: `Ok` = the operation succeeded (the payload is the
/// report text; `package` carries the compiled text when the op
/// produces one), `Err` = the operation refused (the message is the
/// refusal text the case's `expect.code` may pin a substring of).
#[derive(Debug)]
struct Outcome {
    message: String,
    package: Option<String>,
}

fn ok(message: impl Into<String>) -> Result<Outcome, String> {
    Ok(Outcome {
        message: message.into(),
        package: None,
    })
}

fn ok_pkg(message: impl Into<String>, package: String) -> Result<Outcome, String> {
    Ok(Outcome {
        message: message.into(),
        package: Some(package),
    })
}

// ── the reference fixtures (the kernel drives; the runner only
//    translates the case data into constructor calls) ───────────────────

fn kind_of(s: &str) -> Result<EvidenceKind, String> {
    match s {
        "ledger" => Ok(EvidenceKind::Ledger),
        "mandate" => Ok(EvidenceKind::Mandate),
        "passport" => Ok(EvidenceKind::Passport),
        "capability" => Ok(EvidenceKind::Capability),
        "gateway" => Ok(EvidenceKind::Gateway),
        "artifact" => Ok(EvidenceKind::Artifact),
        other => Err(format!("case bug: the unknown evidence kind {other}")),
    }
}

/// The issue-time resolver stub: the case's `resolves: false` simulates
/// a dangling parent (the message carries `absent` — the negative pins
/// the substring).
fn build_row(rs: &RowSpec) -> Result<Attestation, String> {
    let kind = kind_of(&rs.kind)?;
    let evidence = Evidence {
        kind,
        reference: rs.reference.clone(),
        digest: rs.digest.clone(),
    };
    Attestation::issue(
        &rs.actor,
        &rs.subject,
        &rs.parts.iter().map(String::as_str).collect::<Vec<_>>(),
        &rs.claim,
        evidence,
        &rs.verifier,
        rs.issued_at,
        rs.ttl,
        &|ev: &Evidence| {
            if rs.resolves {
                Ok(())
            } else {
                Err(format!(
                    "the parent {}:{} is absent (stub)",
                    ev.kind.as_str(),
                    ev.reference
                ))
            }
        },
    )
}

fn build_map(rows: &[RowSpec]) -> Result<AttestationMap, String> {
    let mut map = AttestationMap::new();
    for rs in rows {
        let att = build_row(rs)?;
        map.issue(att)?;
    }
    Ok(map)
}

/// The compile-time live-digest resolver: a row whose pinned digest
/// diverges from the `live_digest` the case stages refuses (the
/// «the map never lies» negative).
fn live_resolver(rows: &[RowSpec]) -> impl Fn(&str, &str) -> Result<String, String> + '_ {
    move |kind: &str, reference: &str| {
        let rs = rows
            .iter()
            .find(|r| kind_of(&r.kind).map(|k| k.as_str()) == Ok(kind) && r.reference == reference);
        match rs {
            None => Err(format!(
                "the live source {kind}:{reference} is absent (stub)"
            )),
            Some(r) if !r.resolves => Err(format!(
                "the live source {kind}:{reference} is absent (stub)"
            )),
            Some(r) => Ok(r.live_digest.clone().unwrap_or_else(|| r.digest.clone())),
        }
    }
}

fn compile(rows: &[RowSpec], now: u64) -> Result<String, String> {
    let map = build_map(rows)?;
    compile_package(&map, now, &live_resolver(rows))
}

fn apply_mutate(text: &str, case: &Case) -> String {
    match &case.mutate {
        Some(m) => text.replace(&m.find, &m.replace),
        None => text.to_string(),
    }
}

/// The C1 consumer's mapping registry: the six mapped prefixes of the
/// spec's rule-mapping table (docs/spec/compliance-evidence.md §The
/// rule-mapping registry). A claim outside them consumes as
/// UNMAPPED_RULE — NOT-COVERED, never a silent «compliant».
const MAPPED_PREFIXES: [&str; 6] = [
    "vocabulary.frozen.",
    "ledger.golden.",
    "parent.adr-",
    "parent.ssot.",
    "gate.record.",
    "baseline.record.",
];

// ── the op interpreter ─────────────────────────────────────────────────

fn run_case(case: &Case) -> Result<Outcome, String> {
    match case.op.as_str() {
        "issue" => {
            let rs = case
                .rows
                .first()
                .ok_or_else(|| "case bug: op issue needs one row".to_string())?;
            let att = build_row(rs)?;
            ok(format!("issued row {}", att.row_digest))
        }
        "compile" => {
            let pkg = compile(&case.rows, case.now)?;
            ok_pkg(format!("compiled {} rows", count_raw_rows(&pkg)), pkg)
        }
        "determinism" => {
            let a = compile(&case.rows, case.now)?;
            let b = compile(&case.rows, case.now)?;
            if a != b {
                return Err(
                    "the two compilations diverge — the determinism contract is broken".to_string(),
                );
            }
            // the sorted-by-row_digest check over the compiled block
            let mut digests: Vec<&str> = a
                .lines()
                .filter(|l| l.starts_with("row "))
                .filter_map(|l| l.split_whitespace().nth(1))
                .collect();
            let sorted = {
                digests.sort_unstable();
                let compiled: Vec<&str> = a
                    .lines()
                    .filter(|l| l.starts_with("row "))
                    .filter_map(|l| l.split_whitespace().nth(1))
                    .collect();
                digests == compiled
            };
            if sorted {
                ok("byte-identical and sorted by row_digest")
            } else {
                Err("the compiled rows are NOT sorted by row_digest".to_string())
            }
        }
        "package_digest" => {
            let pkg = compile(&case.rows, case.now)?;
            let stamped = pkg
                .lines()
                .find(|l| l.starts_with("# package_digest: "))
                .and_then(|l| l.split_whitespace().last())
                .ok_or_else(|| "case bug: the package header carries no digest".to_string())?
                .to_string();
            let mutated = apply_mutate(&pkg, case);
            let recomputed = package_digest_of(&mutated)?;
            if recomputed == stamped {
                ok("package digest matches the stamp")
            } else {
                Err(format!(
                    "package digest diverges after the stamp: {stamped} vs {recomputed}"
                ))
            }
        }
        "row_digest_tamper" => {
            let pkg = compile(&case.rows, case.now)?;
            let mutated = apply_mutate(&pkg, case);
            let n = verify_row_digests(&mutated)?;
            ok(format!("{n} rows re-digest to their pins"))
        }
        "verify" => {
            let rs = case
                .rows
                .first()
                .ok_or_else(|| "case bug: op verify needs one row".to_string())?;
            let att = build_row(rs)?;
            let now = case
                .verify_now
                .ok_or_else(|| "case bug: op verify needs verify_now".to_string())?;
            match att.verify(now) {
                Verdict::Allow => ok("allow"),
                Verdict::Deny { code, .. } => Err(format!("deny: {code}")),
            }
        }
        "revoke_and_verify" => {
            let rs = case
                .rows
                .first()
                .ok_or_else(|| "case bug: op revoke_and_verify needs one row".to_string())?;
            let mut att = build_row(rs)?;
            att.revoke();
            let now = case
                .verify_now
                .ok_or_else(|| "case bug: op revoke_and_verify needs verify_now".to_string())?;
            match att.verify(now) {
                Verdict::Allow => ok("allow"),
                Verdict::Deny { code, .. } => Err(format!("deny: {code}")),
            }
        }
        "consumer_verdict" => {
            let claim = case
                .claim
                .as_deref()
                .ok_or_else(|| "case bug: op consumer_verdict needs claim".to_string())?;
            match MAPPED_PREFIXES.iter().find(|p| claim.starts_with(*p)) {
                Some(p) => ok(format!("covered by {p}")),
                None => Err(format!(
                    "UNMAPPED_RULE: the claim {claim} has no row in the C1 mapping registry — NOT-COVERED"
                )),
            }
        }
        "parse_row" => {
            let pkg = compile(&case.rows, case.now)?;
            let line = pkg
                .lines()
                .find(|l| l.starts_with("row "))
                .ok_or_else(|| "case bug: the package carries no row line".to_string())?;
            let att = parse_row_line(line)?;
            ok(format!("roundtrip ok: claim={}", att.claim))
        }
        "parse_garbage" => {
            let garbage = case
                .garbage
                .as_deref()
                .ok_or_else(|| "case bug: op parse_garbage needs garbage".to_string())?;
            let att = parse_row_line(garbage)?;
            ok(format!("parsed row {}", att.row_digest))
        }
        "revoke_and_compile" => {
            let rs = case
                .rows
                .first()
                .ok_or_else(|| "case bug: op revoke_and_compile needs one row".to_string())?;
            let mut att = build_row(rs)?;
            att.revoke();
            let mut map = AttestationMap::new();
            map.issue(att)?;
            let pkg = compile_package(&map, case.now, &live_resolver(std::slice::from_ref(rs)))?;
            ok_pkg("compiled with the revoked row kept", pkg)
        }
        "subject_digest_compare" => {
            let (a, b) = two_rows(case)?;
            let da = subject_digest(&a.parts.iter().map(String::as_str).collect::<Vec<_>>());
            let db = subject_digest(&b.parts.iter().map(String::as_str).collect::<Vec<_>>());
            if da == db {
                ok("equal")
            } else {
                ok("differ")
            }
        }
        "row_digest_compare" => {
            let (a, b) = two_rows(case)?;
            let da = build_row(&a)?.row_digest;
            let db = build_row(&b)?.row_digest;
            if da == db {
                ok("equal")
            } else {
                ok("differ")
            }
        }
        other => Err(format!("case bug: the unknown op {other}")),
    }
}

fn two_rows(case: &Case) -> Result<(RowSpec, RowSpec), String> {
    match (case.rows.first(), case.rows.get(1)) {
        (Some(a), Some(b)) => Ok((a.clone(), b.clone())),
        _ => Err("case bug: the op needs two rows".to_string()),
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

/// The generic expectation check. THE fail-closed rule: a silent pass
/// of a negative (expect.verdict = error, the op succeeded) is the
/// runner's failure, reported as such.
fn check(case: &Case, outcome: Result<Outcome, String>) -> Result<String, String> {
    let expect_verdict = case.expect.verdict.as_str();
    match (outcome, expect_verdict) {
        (Err(msg), "error") => {
            if let Some(code) = &case.expect.code {
                if !msg.contains(code.as_str()) {
                    return Err(format!(
                        "the refusal does not name the pinned code: expected {code:?} in {msg:?}"
                    ));
                }
            }
            Ok(format!("refused: {msg}"))
        }
        (Err(msg), "ok") => Err(format!("the positive case refuses: {msg}")),
        (Ok(out), "error") => Err(format!(
            "SILENT PASS of the negative — the op succeeded: {}",
            out.message
        )),
        (Ok(out), "ok") => {
            if let Some(needle) = &case.expect.contains {
                let haystack = out
                    .package
                    .as_deref()
                    .map(|p| format!("{} {p}", out.message))
                    .unwrap_or_else(|| out.message.clone());
                if !haystack.contains(needle.as_str()) {
                    return Err(format!("the payload lacks {needle:?}: {haystack:?}"));
                }
            }
            if let Some(pkg) = &out.package {
                if let Some(total) = case.expect.rows_total {
                    let raw = count_raw_rows(pkg);
                    if raw != total {
                        return Err(format!("rows_total {raw} != the expected {total}"));
                    }
                }
                if let Some(live) = case.expect.rows_live {
                    let got = count_live_rows(pkg);
                    if got != live {
                        return Err(format!("rows_live {got} != the expected {live}"));
                    }
                }
            } else if case.expect.rows_total.is_some() || case.expect.rows_live.is_some() {
                return Err("the case pins row counts but the op produced no package".to_string());
            }
            Ok(out.message)
        }
        (outcome, verdict) => Err(format!(
            "case bug: the expect verdict {verdict:?} is not ok|error (outcome {outcome:?})"
        )),
    }
}

#[test]
fn n1088_conformance_attest_battery() {
    let base = Path::new("conformance/attest");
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
            let verdict = check(&case, run_case(&case));
            if let Err(why) = verdict {
                failures.push(format!("[{}] {}: {}", sub, case.id, why));
            }
        }
    }
    // the only-up case counter: the battery must reach the recorded
    // goal (40) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 40,
        "the battery shrank below the recorded goal: {total} < 40 cases"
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
        "n1088 conformance/attest: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
