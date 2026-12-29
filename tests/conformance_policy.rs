// ── Naryad №1097 (issue #2286, wave N-1, P2): the N2 conformance set ──
//
// conformance/policy/ — the machine-readable case battery of niche
// C10 (the jurisdiction-aware policy pack FORMAT, docs/spec/
// policy-pack.md v0.1, ADR-0209). The cases are DATA: this runner
// knows NO expectations outside the case files — every `expect` lives
// in the YAML, and a silent pass of a negative is the RUNNER'S
// failure (reported as SILENT PASS — the fail-closed posture of the
// spec's refusal set).
//
// Honest scope corrections vs the issue text: the reference
// implementation driven here is the jurisdiction kernel —
// `src/jurisdiction.rs` (the issue's own anchor: `JurisdictionId`,
// `JurisdictionRule`, the append-only `JurisdictionMatrix`,
// `compile_jurisdiction_policy`, `jurisdiction_verdict`, the seed
// matrix №886; the `JURISDICTION_MATRIX` = 3 machine fact №888).
// The issue's case words map onto the spec v0.1 honestly:
// - «eu/us-ca/gov»: the LIVE seed set is EU/RU/US-CA — no `gov`
//   jurisdiction exists on main (the spec §The reference instances;
//   adding one is an append-only matrix transaction); the battery
//   drives the live three + the GOV-form refusal (GOV is not even a
//   valid code form).
// - UNMAPPED_RULE: no such code on main (the refusal vocabulary is
//   frozen, №385); the honest contour is the uncovered-carrier
//   refusal at the consumption point (`jurisdiction_verdict`, the
//   №845 fail-closed form).
// - «автогенерация декларации»: ABSENT in v0.1 (§Honest limits); the
//   honest contour is the compiled view's digest binding + the
//   recompile identity.
// - «byte-identical против SARIF/action-экспорта»: the canonical row
//   serialization (the №828 byte-deterministic form) + the
//   recompile-identical view; the policy-check Action (№856) rides
//   the frozen 14-word refusal vocabulary — its own surface.
//
// The battery: 40 cases (23 positive/boundary + 17 negative) — the
// case count is only-up (conformance/policy/README.md; the plan's
// ≥50-per-set metric is the year-scale N2 line, not this first
// battery).

#![allow(clippy::disallowed_methods)]

use metalogos::jurisdiction::{
    canonical_rule, canonical_rule_digest, compile_jurisdiction_policy, jurisdiction_verdict,
    seed_matrix, JurisdictionId, JurisdictionMatrix, JurisdictionRule, PolicyEffect,
};
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct RuleSpec {
    #[serde(default)]
    jurisdiction: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    effect: String,
    #[serde(default)]
    norm_ref: String,
    #[serde(default)]
    checked_at: String,
    #[serde(default)]
    source: String,
}

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    jurisdiction: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    effect: String,
    #[serde(default)]
    norm_ref: String,
    #[serde(default)]
    checked_at: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    id_words: Vec<String>,
    #[serde(default)]
    effect_words: Vec<String>,
    #[serde(default)]
    rules: Vec<RuleSpec>,
    #[serde(default)]
    raw_rule: String,
    #[serde(default)]
    raw_pack: String,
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
    effect: Option<String>,
    #[serde(default)]
    jurisdictions: Option<Vec<String>>,
    #[serde(default)]
    rows: Option<usize>,
    #[serde(default)]
    digest_len: Option<usize>,
    #[serde(default)]
    digest_stable: Option<bool>,
    #[serde(default)]
    digest_diverges: Option<bool>,
    #[serde(default)]
    sep_count: Option<usize>,
    #[serde(default)]
    deny: Option<Vec<String>>,
    #[serde(default)]
    limit: Option<Vec<String>>,
    #[serde(default)]
    allow: Option<Vec<String>>,
    #[serde(default)]
    digest_matches: Option<bool>,
    #[serde(default)]
    recompile_identical: Option<bool>,
}

// ── the scenario helpers ───────────────────────────────────────────────

fn parse_effect(word: &str) -> Result<PolicyEffect, String> {
    match word {
        "allow" => Ok(PolicyEffect::Allow),
        "deny" => Ok(PolicyEffect::Deny),
        "limit" => Ok(PolicyEffect::Limit),
        other => Err(format!(
            "case bug: '{other}' is not an effect of the closed vocabulary (allow/deny/limit)"
        )),
    }
}

fn rule_from_fields(
    jurisdiction: &str,
    carrier: &str,
    effect: &str,
    norm_ref: &str,
    checked_at: &str,
    source: &str,
) -> Result<JurisdictionRule, String> {
    let id = JurisdictionId::new(jurisdiction)?;
    let effect = parse_effect(effect)?;
    JurisdictionRule::new(id, carrier, effect, norm_ref, checked_at, source)
}

fn build_rule(spec: &RuleSpec) -> Result<JurisdictionRule, String> {
    rule_from_fields(
        &spec.jurisdiction,
        &spec.carrier,
        &spec.effect,
        &spec.norm_ref,
        &spec.checked_at,
        &spec.source,
    )
}

fn build_matrix(specs: &[RuleSpec]) -> Result<JurisdictionMatrix, String> {
    let mut matrix = JurisdictionMatrix::new();
    for spec in specs {
        let rule = build_rule(spec)?;
        matrix.issue(rule)?;
    }
    Ok(matrix)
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

fn codes_of(matrix: &JurisdictionMatrix) -> Vec<String> {
    matrix
        .jurisdictions()
        .into_iter()
        .map(String::from)
        .collect()
}

fn check_jurisdictions(case: &Case, got: &[String]) -> Result<(), String> {
    if let Some(want) = &case.expect.jurisdictions {
        if got != want {
            return Err(format!(
                "the jurisdictions are {got:?}, the case expects {want:?}"
            ));
        }
    }
    Ok(())
}

fn check_rows(case: &Case, got: usize) -> Result<(), String> {
    if let Some(want) = case.expect.rows {
        if got != want {
            return Err(format!(
                "the matrix holds {got} rows, the case expects {want}"
            ));
        }
    }
    Ok(())
}

// ── the scenario dispatcher ────────────────────────────────────────────

fn run_case(case: &Case) -> Result<(), String> {
    let outcome: Result<String, String> = match case.op.as_str() {
        "rule_new" => rule_from_fields(
            &case.jurisdiction,
            &case.carrier,
            &case.effect,
            &case.norm_ref,
            &case.checked_at,
            &case.source,
        )
        .map(|rule| format!("constructed with digest {}", rule.row_digest)),
        "rule_canonical" => {
            let rule = rule_from_fields(
                &case.jurisdiction,
                &case.carrier,
                &case.effect,
                &case.norm_ref,
                &case.checked_at,
                &case.source,
            )?;
            let canonical = canonical_rule(&rule);
            if let Some(want) = case.expect.sep_count {
                let got = canonical.matches('\u{1f}').count();
                if got != want {
                    return Err(format!(
                        "the canonical row carries {got} separators, the case expects {want}"
                    ));
                }
            }
            Ok(canonical)
        }
        "rule_digest" => {
            let mut digests = Vec::new();
            for spec in &case.rules {
                let rule = build_rule(spec)?;
                let digest = canonical_rule_digest(&rule);
                if let Some(want) = case.expect.digest_len {
                    if digest.len() != want {
                        return Err(format!(
                            "the digest width is {}, the case expects {want}",
                            digest.len()
                        ));
                    }
                }
                if case.expect.digest_stable == Some(true) {
                    let again = canonical_rule_digest(&rule);
                    if again != digest {
                        return Err("the digest is not stable across recomputation".to_string());
                    }
                }
                digests.push(digest);
            }
            if case.expect.digest_diverges == Some(true) {
                if digests.len() < 2 {
                    return Err("case bug: digest_diverges needs two rules".to_string());
                }
                if digests[0] == digests[1] {
                    return Err(
                        "the two rows share a digest — the changed field did not move it"
                            .to_string(),
                    );
                }
            }
            Ok(format!("{} row digest(s) verified", digests.len()))
        }
        "id_form" => {
            let mut built = Vec::new();
            let mut outcome = Ok(());
            for word in &case.id_words {
                match JurisdictionId::new(word) {
                    Ok(id) => built.push(id.as_str().to_string()),
                    Err(msg) => {
                        outcome = Err(msg);
                        break;
                    }
                }
            }
            outcome.map(|_| format!("constructed: {}", built.join(", ")))
        }
        "effect_vocab" => {
            let mut words = Vec::new();
            for word in &case.effect_words {
                words.push(parse_effect(word)?.as_str().to_string());
            }
            Ok(words.join(" "))
        }
        "matrix_append" => {
            let mut matrix = JurisdictionMatrix::new();
            let mut outcome = Ok(());
            for spec in &case.rules {
                match build_rule(spec).and_then(|rule| matrix.issue(rule).map(|_| ())) {
                    Ok(()) => {}
                    Err(msg) => {
                        outcome = Err(msg);
                        break;
                    }
                }
            }
            outcome.and_then(|_| {
                check_rows(case, matrix.len())?;
                check_jurisdictions(case, &codes_of(&matrix))?;
                Ok::<String, String>(format!("appended {} rows in issue order", matrix.len()))
            })
        }
        "conflict_effect" => {
            let matrix = build_matrix(&case.rules)?;
            let want = case
                .expect
                .effect
                .as_deref()
                .ok_or("case bug: conflict_effect expects an effect")?;
            match matrix.effect_for(&case.jurisdiction, &case.carrier) {
                Some(effect) if effect.as_str() == want => Ok(format!(
                    "the strictest effect over '{}' in {} is {}",
                    case.carrier,
                    case.jurisdiction,
                    effect.as_str()
                )),
                Some(effect) => Err(format!(
                    "the strictest effect is {}, the case expects {want}",
                    effect.as_str()
                )),
                None => Err(format!(
                    "no rule covers '{}' in {} — the case expects {want}",
                    case.carrier, case.jurisdiction
                )),
            }
        }
        "seed_facts" => {
            let matrix = seed_matrix();
            check_rows(case, matrix.len())?;
            check_jurisdictions(case, &codes_of(&matrix))?;
            Ok(format!(
                "seed: {} rows over {}",
                matrix.len(),
                matrix.jurisdictions().join("/")
            ))
        }
        "seed_compile" => {
            let matrix = seed_matrix();
            let policy = compile_jurisdiction_policy(&matrix, &case.jurisdiction)?;
            let verdict = jurisdiction_verdict(&policy, &case.carrier)?;
            let want = case
                .expect
                .effect
                .as_deref()
                .ok_or("case bug: seed_compile expects an effect")?;
            if verdict.as_str() != want {
                return Err(format!(
                    "the verdict over '{}' is {}, the case expects {want}",
                    case.carrier,
                    verdict.as_str()
                ));
            }
            Ok(format!(
                "{} over '{}' in {}",
                verdict.as_str(),
                case.carrier,
                case.jurisdiction
            ))
        }
        "compile_view" => {
            let matrix = build_matrix(&case.rules)?;
            let policy = compile_jurisdiction_policy(&matrix, &case.jurisdiction)?;
            let buckets = [
                ("deny", &case.expect.deny, &policy.deny),
                ("limit", &case.expect.limit, &policy.limit),
                ("allow", &case.expect.allow, &policy.allow),
            ];
            for (name, want, got) in buckets {
                if let Some(want) = want {
                    if got != want {
                        return Err(format!(
                            "the {name} bucket is {got:?}, the case expects {want:?}"
                        ));
                    }
                }
            }
            if case.expect.digest_matches == Some(true) && policy.matrix_digest != matrix.digest() {
                return Err("the compiled view's digest does not match its matrix".to_string());
            }
            if case.expect.recompile_identical == Some(true) {
                let again = compile_jurisdiction_policy(&matrix, &case.jurisdiction)?;
                if again != policy {
                    return Err("the recompiled view diverges from the first compile".to_string());
                }
            }
            Ok(format!(
                "view {}: deny {:?} / limit {:?} / allow {:?} — digest bound",
                policy.jurisdiction.as_str(),
                policy.deny,
                policy.limit,
                policy.allow
            ))
        }
        "compile_unknown" => {
            let matrix = build_matrix(&case.rules)?;
            match compile_jurisdiction_policy(&matrix, &case.jurisdiction) {
                Err(msg) => Err(msg),
                Ok(policy) => Ok(format!("compiled unexpectedly: deny {:?}", policy.deny)),
            }
        }
        "serde_incomplete" => {
            let rule: JurisdictionRule = serde_json::from_str(&case.raw_rule)
                .map_err(|e| format!("the forged payload does not even deserialize: {e}"))?;
            let mut matrix = JurisdictionMatrix::new();
            matrix.issue(rule)?;
            match compile_jurisdiction_policy(&matrix, &case.jurisdiction) {
                Err(msg) => Err(msg),
                Ok(policy) => Ok(format!("compiled unexpectedly: allow {:?}", policy.allow)),
            }
        }
        "verdict_uncovered" => {
            let matrix = build_matrix(&case.rules)?;
            let policy = compile_jurisdiction_policy(&matrix, &case.jurisdiction)?;
            match jurisdiction_verdict(&policy, &case.carrier) {
                Err(msg) => Err(msg),
                Ok(effect) => Ok(format!(
                    "resolved unexpectedly: {} over '{}'",
                    effect.as_str(),
                    case.carrier
                )),
            }
        }
        // №1159 (issue #2456, волна W-F, ADR-0245 §2.1): the pack
        // loader cases — the load-site refusals and the verified load.
        // The YAML cannot carry the raw \x1f byte — the cases mark the
        // separator with the visible `<US>` token, the runner unfolds
        // it into the REAL separator byte before the load (the same
        // bytes the pack file on disk carries).
        "pack_load" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            // NOTE: no `?` here — the loader's Err is the case OUTCOME
            // (the negative cases expect it); a `?` would short-circuit
            // run_case and bypass the verdict_check's negative handling.
            match metalogos::policy_pack::load_pack_document("case.pack", &pack_text) {
                Ok(pack) => Ok(format!(
                    "loaded {} rule row(s), digest {}",
                    pack.rules.len(),
                    pack.digest
                )),
                Err(msg) => Err(msg),
            }
        }
        // №1159 (ADR-0245 §2.2): the assembled-matrix case — the seed
        // (`code`) + the pack rows, the strictest-wins verdict over the
        // named carrier (the «last one wins» impossibility pin).
        "pack_assemble" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let sources = vec![
                metalogos::policy_pack::PolicySource::Code,
                metalogos::policy_pack::PolicySource::Pack {
                    name: "case.pack".to_string(),
                    text: pack_text,
                },
            ];
            // the outcome VALUE (no `?` — same reason as pack_load)
            metalogos::policy_pack::assemble_matrix(&sources)
                .and_then(|(matrix, _)| compile_jurisdiction_policy(&matrix, &case.jurisdiction))
                .and_then(|view| {
                    view.effect_of(&case.carrier)
                        .map(|e| {
                            format!(
                                "{} over '{}' in {} (strictest-wins)",
                                e.as_str(),
                                case.carrier,
                                case.jurisdiction
                            )
                        })
                        .ok_or_else(|| {
                            format!(
                                "the carrier '{}' is uncovered in {}",
                                case.carrier, case.jurisdiction
                            )
                        })
                })
        }
        // №1160 (ADR-0245 §2.1): the pack compiled-view DETERMINISM
        // case — the pack loads twice, the view compiles twice; the
        // digest and the compiled fingerprint must be byte-identical
        // (the W-C byte-identity family, no wall-clock anywhere).
        "pack_view_deterministic" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let fingerprint = |v: &metalogos::jurisdiction::JurisdictionPolicy| {
                format!(
                    "deny=[{}] limit=[{}] allow=[{}] digest={}",
                    v.deny.join(","),
                    v.limit.join(","),
                    v.allow.join(","),
                    v.matrix_digest
                )
            };
            let a = metalogos::policy_pack::load_pack_document("case.pack", &pack_text)?;
            let b = metalogos::policy_pack::load_pack_document("case.pack", &pack_text)?;
            if a.digest != b.digest {
                return Err(format!(
                    "the pack digest moved between two loads: {} vs {}",
                    a.digest, b.digest
                ));
            }
            let mut m = JurisdictionMatrix::new();
            for r in &a.rules {
                m.issue(r.clone())?;
            }
            let v1 = compile_jurisdiction_policy(&m, &case.jurisdiction)?;
            let v2 = compile_jurisdiction_policy(&m, &case.jurisdiction)?;
            if fingerprint(&v1) != fingerprint(&v2) {
                return Err("the compiled view moved between two compiles".to_string());
            }
            Ok(format!(
                "deterministic: digest {} view {}",
                a.digest,
                fingerprint(&v1)
            ))
        }
        // №1160 (ADR-0245 §2.1): the pack-vs-seed 1:1 equivalence case
        // — the pack's canonical row digests equal the seed matrix's
        // rows of the SAME jurisdiction (in issue order, `source`
        // included), and the pack-built and seed-built matrices carry
        // the SAME digest and compile to the SAME view (the
        // «расхождение = громкий отказ» form).
        "pack_seed_equivalence" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let pack = metalogos::policy_pack::load_pack_document("case.pack", &pack_text)?;
            let seed_rows: Vec<JurisdictionRule> = seed_matrix()
                .rows()
                .iter()
                .filter(|r| r.jurisdiction.as_str() == case.jurisdiction)
                .cloned()
                .collect();
            if pack.rules.len() != seed_rows.len() {
                return Err(format!(
                    "the pack carries {} row(s), the seed {} carries {} — the 1:1 contract refuses",
                    pack.rules.len(),
                    case.jurisdiction,
                    seed_rows.len()
                ));
            }
            for (i, (p, s)) in pack.rules.iter().zip(seed_rows.iter()).enumerate() {
                if canonical_rule_digest(p) != canonical_rule_digest(s) {
                    return Err(format!(
                        "the pack row {i} diverges from the seed {} row {i} — the 1:1 contract refuses",
                        case.jurisdiction
                    ));
                }
            }
            let mut from_pack = JurisdictionMatrix::new();
            for r in &pack.rules {
                from_pack.issue(r.clone())?;
            }
            let mut from_seed = JurisdictionMatrix::new();
            for r in seed_rows {
                from_seed.issue(r)?;
            }
            if from_pack.digest() != from_seed.digest() {
                return Err(format!(
                    "the matrix digests diverge: {} vs {} — the 1:1 contract refuses",
                    from_pack.digest(),
                    from_seed.digest()
                ));
            }
            let v1 = compile_jurisdiction_policy(&from_pack, &case.jurisdiction)?;
            let v2 = compile_jurisdiction_policy(&from_seed, &case.jurisdiction)?;
            let same = v1.deny == v2.deny
                && v1.limit == v2.limit
                && v1.allow == v2.allow
                && v1.matrix_digest == v2.matrix_digest;
            if !same {
                return Err("the compiled views diverge — the 1:1 contract refuses".to_string());
            }
            Ok(format!(
                "1:1 with the seed: {} row digest(s) match, matrix digest {}, views equal",
                pack.rules.len(),
                from_pack.digest()
            ))
        }
        // №1161 (ADR-0245 §2.3): the declaration build over ONE pack —
        // the rules compose, the pack digest binds, the views digest-pin.
        "declaration_build" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let sources = vec![metalogos::policy_pack::PolicySource::Pack {
                name: "case.pack".to_string(),
                text: pack_text,
            }];
            let entries = metalogos::attest_bundle::policy_packs::build_entries(&sources)?;
            let e = &entries[0];
            let text = metalogos::attest_bundle::policy_packs::declaration_json(e)?;
            if let Some(want) = case.expect.rows {
                if e.rules.len() != want {
                    return Err(format!(
                        "the declaration carries {} rule(s), the case expects {want}",
                        e.rules.len()
                    ));
                }
            }
            Ok(format!(
                "declaration: {} rule(s), pack digest {}, views {}, format {}, body {} bytes",
                e.rules.len(),
                e.pack_digest,
                e.views.len(),
                metalogos::attest_bundle::policy_packs::POLICY_PACK_DECLARATION_FORMAT,
                text.len()
            ))
        }
        // №1161: the byte-identity of the declaration — two builds, two
        // serializations, byte-equal (canonical sorting, no wall-clock).
        "declaration_deterministic" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let sources = vec![metalogos::policy_pack::PolicySource::Pack {
                name: "case.pack".to_string(),
                text: pack_text,
            }];
            let a = metalogos::attest_bundle::policy_packs::declaration_json(
                &metalogos::attest_bundle::policy_packs::build_entries(&sources)?[0],
            )?;
            let b = metalogos::attest_bundle::policy_packs::declaration_json(
                &metalogos::attest_bundle::policy_packs::build_entries(&sources)?[0],
            )?;
            if a != b {
                return Err("the declaration moved between two builds".to_string());
            }
            Ok(format!(
                "byte-identical: body {} bytes (canonical, no wall-clock)",
                a.len()
            ))
        }
        // №1161: the fail-closed form — --emit-declaration without a
        // policy source refuses (never an empty declaration).
        "declaration_no_sources" => metalogos::attest_bundle::policy_packs::build_entries(&[])
            .map(|_| "the empty source list built — the fail-closed posture is DEAD".to_string()),
        // №1161: the secret posture — a secret-shaped string in a
        // declaration field refuses the generation (the №858/№860 class).
        "declaration_secret_refuses" => {
            let pack_text = case.raw_pack.replace("<US>", "\u{1f}");
            let sources = vec![metalogos::policy_pack::PolicySource::Pack {
                name: "case.pack".to_string(),
                text: pack_text,
            }];
            metalogos::attest_bundle::policy_packs::build_entries(&sources)
                .map(|_| "the secret-shaped field built — the secret posture is DEAD".to_string())
        }
        other => Err(format!("case bug: the unknown op {other}")),
    };
    verdict_check(case, outcome)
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
fn n1097_conformance_policy_battery() {
    let base = Path::new("conformance/policy");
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
    // goal (40 — 25 of №1097 + 8 of №1159 + 3 of №1160 + 4 of №1161; the
    // README carries the same number) — a deletion is a red, never a
    // silent shrink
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
        "n1097 conformance/policy: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
