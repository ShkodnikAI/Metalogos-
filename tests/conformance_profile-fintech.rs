// ── Naryad №1100 (issue #2289, wave N-1, P2): the N2 conformance set ──
//
// conformance/profile-fintech/ — the machine-readable case battery of
// niche C13 (the vertical-profile FORMAT — the typed configuration of
// limits over the six mandatory contours, docs/spec/vertical-profiles.md
// v0.1, ADR-0220 over ADR-0219). The cases are DATA: this runner knows
// NO expectations outside the case files — every `expect` lives in the
// YAML, and a silent pass of a negative is the RUNNER'S failure
// (reported as SILENT PASS — the fail-closed posture of the spec's
// consumption contract).
//
// Honest scope corrections vs the issue text: the reference
// implementation driven here is the vertical kernel of the issue's own
// anchor — `src/vertical.rs` (`VerticalProfile`, `VerticalId`,
// `VerticalContour`, `canonical_anchor`, `vertical_registry`,
// `vertical_verdict`; the VERTICAL_PROFILES 12/12 fact of №921, the
// pin tests/naryad_921_vertical_profiles.rs). The issue's case words
// map onto the spec v0.1 honestly:
// - «расширение решётки метками профиля»: ABSENT in v0.1 (§What this
//   means for labels and sinks, honestly — a profile-scoped label/sink
//   vocabulary is ABSENT, verified); the honest contour is the
//   BY-REFERENCE composition — each of the six contours names its live
//   parent module (ADR-0209/0205/0210/0217/0202/№385) and never
//   re-derives it.
// - «добавка sink'ов»: the same ABSENT contour — a profile adds NO
//   sink of its own; the №316 classification stays the language's SSOT
//   surface. The battery pins the live surface: the profile object
//   carries exactly id + the six contours + the anchor literals + the
//   version-pin + the carrier digest.
// - «конфликт профиль↔ядро»: the never-widens boundaries — the
//   machine form is the fail-closed construction (a partial contour
//   set, a drifted anchor literal and an empty version-pin refuse AT
//   CONSTRUCTION) and the digest binding (the carrier digest moves
//   when any bound field moves), not a runtime conflict resolver.
// - «изоляция профиля»: the no-default-attach negative control —
//   `vertical_verdict(None)` is `Ok(None)`: no `[vertical]`
//   declaration attaches NOTHING, the undeclared path carries ZERO
//   behavioral mutations.
//
// The battery: 20 cases (13 positive/boundary + 7 negative) — the
// case count is only-up (conformance/profile-fintech/README.md; the
// plan's ≥50-per-set metric is the year-scale N2 line, not this first
// battery).

#![allow(clippy::disallowed_methods)]

use metalogos::vertical::{
    canonical_anchor, vertical_registry, vertical_verdict, VerticalContour, VerticalDeclaration,
    VerticalId, VerticalProfile,
};
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    profile: String,
    #[serde(default)]
    version: String,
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
    names: Vec<String>,
    #[serde(default)]
    roster: Vec<String>,
    #[serde(default)]
    parents: Vec<String>,
    #[serde(default)]
    digest_len: Option<usize>,
    #[serde(default)]
    digest_stable: Option<bool>,
    #[serde(default)]
    digest_diverges: Option<bool>,
}

// ── the scenario helpers ───────────────────────────────────────────────

/// The live six-contour set (the same order the seeds use — the
/// roster order of ADR-0220 §2).
fn live_contours() -> [VerticalContour; 6] {
    [
        VerticalContour::JurisdictionCoverage,
        VerticalContour::HumanOversightApproval,
        VerticalContour::DecisionTraceVerify,
        VerticalContour::TaintFloor,
        VerticalContour::LicenseClass,
        VerticalContour::RefusalVocabularyPin,
    ]
}

/// The canonical anchor literals for (id, position, contour) over the
/// live contour set — the derivation the seeds and the constructor
/// speak.
fn canonical_literals(id: &VerticalId, contours: &[VerticalContour; 6]) -> Vec<String> {
    (0..6)
        .map(|i| canonical_anchor(id, i, &contours[i]))
        .collect()
}

fn refs_of(literals: &[String]) -> [&str; 6] {
    [
        &literals[0],
        &literals[1],
        &literals[2],
        &literals[3],
        &literals[4],
        &literals[5],
    ]
}

/// The registry profile the case names (the scenario bug is a runner
/// failure, not a case verdict).
fn reg_profile(id_str: &str) -> Result<&'static VerticalProfile, String> {
    vertical_registry()
        .iter()
        .find(|p| p.id.as_str() == id_str)
        .ok_or_else(|| {
            format!(
                "case bug: the registry carries no profile {id_str:?} — the case names a foreign id"
            )
        })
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
        "profile_construct" => {
            let target = reg_profile(&case.profile)?;
            let contours = live_contours();
            let canonical = canonical_literals(&target.id, &contours);
            let refs = refs_of(&canonical);
            // A refusal here IS the divergence (positive case): the
            // early return lands in the failures list either way.
            let fresh = VerticalProfile::new(
                target.id.clone(),
                contours,
                refs,
                &target.refusal_vocabulary_version,
            )?;
            if fresh != *target {
                return Err(
                    "the freshly constructed profile differs from the registry seed".to_string(),
                );
            }
            if let Some(want) = case.expect.digest_len {
                if fresh.carrier_digest.len() != want {
                    return Err(format!(
                        "the carrier digest width is {}, the case expects {want}",
                        fresh.carrier_digest.len()
                    ));
                }
            }
            Ok(format!(
                "fresh-equals-registry=true contours={} digest_len={}",
                fresh.mandatory_contours.len(),
                fresh.carrier_digest.len()
            ))
        }
        "registry_roster" => {
            let reg = vertical_registry();
            let ids: Vec<&str> = reg.iter().map(|p| p.id.as_str()).collect();
            let want: Vec<&str> = case.expect.roster.iter().map(String::as_str).collect();
            if ids != want {
                return Err(format!("the roster is {ids:?}, the case expects {want:?}"));
            }
            if reg.iter().any(|p| p.mandatory_contours.len() != 6) {
                return Err("a registry profile lost part of the full six contours".to_string());
            }
            Ok(format!("len={} order-fixed=true", reg.len()))
        }
        "contour_set_full" => {
            let target = reg_profile(&case.profile)?;
            let names: Vec<&str> = target.mandatory_contours.iter().map(|c| c.name()).collect();
            let want: Vec<&str> = case.expect.names.iter().map(String::as_str).collect();
            if names != want {
                return Err(format!(
                    "the contour set is {names:?}, the case expects {want:?}"
                ));
            }
            Ok(format!("contours={} full-six=true", names.join(",")))
        }
        "parents_by_reference" => {
            let contours = live_contours();
            for (i, c) in contours.iter().enumerate() {
                let needle =
                    case.expect.parents.get(i).ok_or(
                        "case bug: parents_by_reference needs a parent needle per contour",
                    )?;
                if !c.parents().contains(needle) {
                    return Err(format!(
                        "contour {} ({}) does not reference {needle:?}: {}",
                        i + 1,
                        c.name(),
                        c.parents()
                    ));
                }
            }
            Ok("by-reference=true".to_string())
        }
        "anchor_canonical" => {
            let target = reg_profile(&case.profile)?;
            let contours = live_contours();
            let canonical = canonical_literals(&target.id, &contours);
            // The seed literals equal the derivation (the fail-closed
            // literal contract — the roster needle can never lie).
            for i in 0..6 {
                if target.contour_anchor_literals[i] != canonical[i] {
                    return Err(format!(
                        "the seed literal at position {} does not equal the canonical derivation",
                        i + 1
                    ));
                }
            }
            if case.expect.digest_stable == Some(true) {
                let again = canonical_literals(&target.id, &contours);
                if again != canonical {
                    return Err("the derivation is not stable across recomputation".to_string());
                }
            }
            Ok(format!(
                "literals-equal-canonical=true first={}",
                canonical[0]
            ))
        }
        "digest_pin" => {
            let target = reg_profile(&case.profile)?;
            let recomputed = target.derive_digest();
            if recomputed != target.carrier_digest {
                return Err("the carrier digest pin is not self-describing".to_string());
            }
            if let Some(want) = case.expect.digest_len {
                if recomputed.len() != want {
                    return Err(format!(
                        "the digest width is {}, the case expects {want}",
                        recomputed.len()
                    ));
                }
            }
            if case.expect.digest_stable == Some(true) && target.derive_digest() != recomputed {
                return Err("the pin is not stable across recomputation".to_string());
            }
            Ok(format!("pin=recomputed len={}", recomputed.len()))
        }
        "digest_discriminates" => {
            let reg = vertical_registry();
            if reg.len() < 2 {
                return Err(
                    "the registry needs both verticals for the discrimination probe".to_string(),
                );
            }
            if case.expect.digest_diverges == Some(true)
                && reg[0].carrier_digest == reg[1].carrier_digest
            {
                return Err("the id did not move the carrier digest".to_string());
            }
            Ok("discriminates=true".to_string())
        }
        "digest_field_sensitive" => {
            let target = reg_profile(&case.profile)?;
            let contours = live_contours();
            let canonical = canonical_literals(&target.id, &contours);
            let refs = refs_of(&canonical);
            // A valid non-empty version must construct (positive case):
            // the early return lands in the failures list either way.
            let alt = VerticalProfile::new(target.id.clone(), contours, refs, &case.version)?;
            if case.expect.digest_diverges == Some(true)
                && alt.carrier_digest == target.carrier_digest
            {
                return Err("the moved version-pin did not move the carrier digest".to_string());
            }
            Ok(format!(
                "field-sensitive=true alt_len={}",
                alt.carrier_digest.len()
            ))
        }
        "canonical_serialization" => {
            let target = reg_profile(&case.profile)?;
            let canon = target.canonical_serialization();
            let parts: Vec<&str> = canon.split('\u{1f}').collect();
            if parts.len() != 8 {
                return Err(format!(
                    "the canonical serialization has {} parts, the contract binds id + six anchors + the version-pin = 8",
                    parts.len()
                ));
            }
            if parts[0] != target.id.as_str() {
                return Err(format!(
                    "the first part is {:?}, the id is {:?}",
                    parts[0],
                    target.id.as_str()
                ));
            }
            if case.expect.digest_stable == Some(true) {
                let again = target.canonical_serialization();
                if again != canon {
                    return Err("the canonical serialization is not stable".to_string());
                }
            }
            Ok(format!("parts={} stable=true", parts.len()))
        }
        "verdict_live_pin" => {
            let target = reg_profile(&case.profile)?;
            let decl = VerticalDeclaration {
                id: case.profile.clone(),
                digest: target.carrier_digest.clone(),
            };
            match vertical_verdict(Some(&decl)) {
                Ok(Some(p)) => {
                    if p.id.as_str() != case.profile {
                        return Err(format!(
                            "the verdict attached {:?}, the case declared {:?}",
                            p.id.as_str(),
                            case.profile
                        ));
                    }
                    Ok(format!("verdict=attached id={}", p.id.as_str()))
                }
                Ok(None) => Err("the live pin attached nothing".to_string()),
                Err(e) => Err(e), // the divergence IS the refusal (positive case fails loudly)
            }
        }
        "verdict_no_declaration" => match vertical_verdict(None) {
            Ok(None) => Ok("attach=none mutations=zero".to_string()),
            Ok(Some(_)) => Err(
                "a default profile attached itself — the no-default-attach contract broke"
                    .to_string(),
            ),
            Err(e) => Err(format!("the undeclared path refused: {e}")),
        },
        "parse_live_ids" => {
            let mut got = Vec::new();
            for want in &case.expect.roster {
                // The live ids must parse (positive case): the early
                // return lands in the failures list either way.
                let id = VerticalId::parse(want)?;
                if id.as_str() != want {
                    return Err(format!(
                        "the roundtrip broke: parsed {:?}, the case asked {want:?}",
                        id.as_str()
                    ));
                }
                got.push(id.as_str().to_string());
            }
            let roundtrip = got.iter().map(String::as_str).collect::<Vec<_>>()
                == case
                    .expect
                    .roster
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();
            Ok(format!(
                "parse=ok roundtrip={} ids={}",
                roundtrip,
                got.join(",")
            ))
        }
        "parse_unknown_id" => match VerticalId::parse(&case.profile) {
            Ok(_) => Ok(format!("{} parsed unexpectedly", case.profile)),
            Err(e) => Err(e), // the named refusal IS the contract
        },
        "verdict_unknown_id" => {
            let decl = VerticalDeclaration {
                id: case.profile.clone(),
                digest: "00".repeat(32),
            };
            match vertical_verdict(Some(&decl)) {
                Ok(_) => Ok(format!("{} attached unexpectedly", case.profile)),
                Err(e) => Err(e), // the named refusal IS the contract
            }
        }
        "verdict_digest_mismatch" => {
            let target = reg_profile(&case.profile)?;
            // The OTHER live profile's pin: a real cross-generation
            // declaration (the honest mismatch — both digests are live
            // derivations, they just pin different profile generations).
            let other = vertical_registry()
                .iter()
                .find(|p| p.id != target.id)
                .ok_or("case bug: the registry needs the second vertical for the mismatch probe")?;
            let decl = VerticalDeclaration {
                id: case.profile.clone(),
                digest: other.carrier_digest.clone(),
            };
            match vertical_verdict(Some(&decl)) {
                Ok(_) => Ok("the foreign pin attached unexpectedly".to_string()),
                Err(e) => Err(e), // the named refusal IS the contract
            }
        }
        "profile_partial_set" => {
            let target = reg_profile(&case.profile)?;
            let mut contours = live_contours();
            contours[5] = VerticalContour::JurisdictionCoverage; // the duplicate → the partial set
            let canonical = canonical_literals(&target.id, &contours);
            let refs = refs_of(&canonical);
            match VerticalProfile::new(
                target.id.clone(),
                contours,
                refs,
                &target.refusal_vocabulary_version,
            ) {
                Ok(_) => Ok("the partial contour set constructed unexpectedly".to_string()),
                Err(e) => Err(e), // the named refusal IS the contract
            }
        }
        "profile_drifted_anchor" => {
            let target = reg_profile(&case.profile)?;
            let contours = live_contours();
            let mut drifted = canonical_literals(&target.id, &contours);
            drifted[0] = "payments contour (1) A COMPLETELY DIFFERENT CLAIM".to_string();
            let refs = refs_of(&drifted);
            match VerticalProfile::new(
                target.id.clone(),
                contours,
                refs,
                &target.refusal_vocabulary_version,
            ) {
                Ok(_) => Ok("the drifted anchor literal constructed unexpectedly".to_string()),
                Err(e) => Err(e), // the named refusal IS the contract
            }
        }
        "profile_empty_version" => {
            let target = reg_profile(&case.profile)?;
            let contours = live_contours();
            let canonical = canonical_literals(&target.id, &contours);
            let refs = refs_of(&canonical);
            match VerticalProfile::new(target.id.clone(), contours, refs, "   ") {
                Ok(_) => Ok("the empty version-pin constructed unexpectedly".to_string()),
                Err(e) => Err(e), // the named refusal IS the contract
            }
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
fn n1100_conformance_profile_fintech_battery() {
    let base = Path::new("conformance/profile-fintech");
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
    // goal (20) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 20,
        "the battery shrank below the recorded goal: {total} < 20 cases"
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
        "n1100 conformance/profile-fintech: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
