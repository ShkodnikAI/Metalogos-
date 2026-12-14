// ── Naryad №1091 (issue #2280, wave N-1, P2): the N2 conformance set ──
//
// conformance/model-passport/ — the machine-readable case battery of
// niche C4 (the model passport, docs/spec/model-passport.md v0.1).
// The cases are DATA: this runner knows NO expectations outside the
// case files — every `expect` lives in the YAML, and a silent pass of
// a negative is the RUNNER'S failure (reported as SILENT PASS — the
// fail-closed posture of the spec's refusal set).
//
// The reference implementation driven here is the LIVE contour the
// spec names: `src/model_passport.rs` (the validating constructor —
// a passport without a mandatory field does not construct; the
// record-digest integrity anchor; the 180-day freshness window; the
// №842 hygiene — consume/re-pin/revoke; the static 1:1 passport
// table) and `src/backends.rs` (the ADR-0163 license classes, the
// real BACKEND_REGISTRY rows, the №975 TEACHER_REGISTRY overlay and
// the pure `DISTILL_TEACHER_UNLICENSED` rule) plus the №839 profile
// permit predicate (`profile::ResolvedProfiles::license_allows` — the
// single decision point of `LICENSE_CLASS_NOT_ALLOWED`).
//
// Honest contour mapping (the issue's case words → the spec v0.1):
// the «real licenses MIT/Apache/Llama/RAIL/custom» family — the
// battery pins the LIVE registry rows: MIT (whisper-large-v3-turbo,
// chatterbox), Apache-2.0 (qwen2.5-vl-7b-instruct, molmoact2), the
// Llama Community License (llama3 — non-osi), the NVIDIA Open Model
// License (nemotron — non-osi), the closed commercial custom terms
// (gpt-4o — restrictive) and the UNVERIFIED custom row (wall-oss-0.5
// — restrictive by default-deny). RAIL is ABSENT from the tree — no
// registry row carries it (chatterbox records MIT); a RAIL-class row
// lands through the explicit registry transaction, not the battery
// (the honest correction is recorded in the README). The
// «неизвестная лицензия → fail-closed» case words map to the
// default-deny posture: the unverified registry row IS restrictive
// (case 008) and the default profile predicate refuses non-osi/
// restrictive (029/030 — the LICENSE_CLASS_NOT_ALLOWED contract).
// The «просроченный паспорт» case is the 180-day window boundary
// (011/012 fresh, 028 stale — the honest finding, never a silent
// pass). The «distill от непермиссивного учителя» is the №975 rule
// (034/035/036). The serialization/FILES forms are ABSENT — вне спеки
// v0.1 — the battery versions the LIVE typed forms only.
//
// The battery: 36 cases (22 positive/boundary + 14 negative) — the
// case count is only-up (conformance/model-passport/README.md; the
// plan's ≥50-per-set metric is the year-scale N2 line, not this first
// battery; the issue's own target was 25).

#![allow(clippy::disallowed_methods)]

use metalogos::backends::{
    distill_teacher_gate_for, teacher_record, LicenseClass, BACKEND_REGISTRY,
};
use metalogos::model_passport::{
    all_passports, passport_for, today_utc, ModelPassport, NewPassport, PassportPinKind,
    PASSPORT_FRESHNESS_DAYS, PASSPORT_STALENESS_MODE,
};
use metalogos::profile::ResolvedProfiles;
use serde::Deserialize;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    identity: String,
    #[serde(default)]
    license: String,
    #[serde(default)]
    license_note: String,
    #[serde(default)]
    digest: String,
    #[serde(default)]
    pin_kind: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    source: String,
    #[serde(default)]
    verified_at: String,
    #[serde(default)]
    origin: String,
    #[serde(default)]
    weights_id: String,
    #[serde(default)]
    age_days: i64,
    #[serde(default)]
    profile_mode: String,
    #[serde(default)]
    class: String,
    #[serde(default)]
    backend: String,
    #[serde(default)]
    new_digest: String,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    contains: Option<String>,
    #[serde(default)]
    license: Option<String>,
    #[serde(default)]
    note_contains: Option<String>,
    #[serde(default)]
    pin_kind: Option<String>,
    #[serde(default)]
    fresh: Option<bool>,
    #[serde(default)]
    allows: Option<bool>,
}

// ── the assertion helpers ──────────────────────────────────────────────

fn class_of(word: &str) -> Result<LicenseClass, String> {
    match word {
        "osi" => Ok(LicenseClass::Osi),
        "non-osi" => Ok(LicenseClass::NonOsi),
        "restrictive" => Ok(LicenseClass::Restrictive),
        other => Err(format!("case bug: unknown license class word {other:?}")),
    }
}

fn pin_kind_of(word: &str) -> Result<PassportPinKind, String> {
    match word {
        "artifact" => Ok(PassportPinKind::Artifact),
        "record" => Ok(PassportPinKind::Record),
        other => Err(format!("case bug: unknown pin kind {other:?}")),
    }
}

/// "today" resolves to the consumption date of the compile path (the
/// G5 «дата сверки» form — the passport carries no clock, the case
/// supplies the moment).
fn resolve_date(word: &str) -> String {
    if word == "today" {
        today_utc()
    } else {
        word.to_string()
    }
}

fn check_license(got: LicenseClass, want: Option<&str>) -> Result<(), String> {
    if let Some(want) = want {
        if got.as_str() != want {
            return Err(format!(
                "the license class is {:?}, the case expects {want:?}",
                got.as_str()
            ));
        }
    }
    Ok(())
}

/// The days-since-epoch civil-date arithmetic (the std-only twin of the
/// passport module's own forms — the runner computes the relative
/// verified_at so the freshness boundaries hold on ANY run date).
fn days_from_civil(y: i32, m: i32, d: i32) -> i64 {
    let y = i64::from(y);
    let m = i64::from(m);
    let d = i64::from(d);
    let (y, m) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = y - era * 400;
    let doy = (153 * (m - 3) + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

fn civil_from_days(z: i64) -> (i32, i32, i32) {
    let z = z + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    ((y + i64::from(m <= 2)) as i32, m as i32, d as i32)
}

/// `today - days` as a `YYYY-MM-DD` date (the relative anchor the
/// freshness cases pin their boundaries against).
fn date_minus(days: i64) -> String {
    let today = today_utc();
    let y: i32 = today[..4].parse().expect("the today year");
    let m: i32 = today[5..7].parse().expect("the today month");
    let d: i32 = today[8..10].parse().expect("the today day");
    let (y2, m2, d2) = civil_from_days(days_from_civil(y, m, d) - days);
    format!("{y2:04}-{m2:02}-{d2:02}")
}

/// A valid minimal NewPassport from the case's license word (the base
/// for the consume/hygiene ops — every mandatory field filled).
fn construct_min(case: &Case) -> Result<NewPassport, String> {
    Ok(NewPassport {
        identity: if case.identity.is_empty() {
            "c4-conformance-model".to_string()
        } else {
            case.identity.clone()
        },
        digest: if case.digest.is_empty() {
            "ab".repeat(32)
        } else {
            case.digest.clone()
        },
        pin_kind: if case.pin_kind.is_empty() {
            PassportPinKind::Artifact
        } else {
            pin_kind_of(&case.pin_kind)?
        },
        license: class_of(&case.license)?,
        license_note: if case.license_note.is_empty() {
            "MIT — osi (the conformance construct)".to_string()
        } else {
            case.license_note.clone()
        },
        version: if case.version.is_empty() {
            "v1".to_string()
        } else {
            case.version.clone()
        },
        source: if case.source.is_empty() {
            "conformance-c4".to_string()
        } else {
            case.source.clone()
        },
        verified_at: resolve_date(&case.verified_at),
        origin: if case.origin.is_empty() {
            "conformance-c4: the case-provided origin link".to_string()
        } else {
            case.origin.clone()
        },
    })
}

/// The STRICT field pass-through for the `construct` op: the case
/// fields go to the constructor VERBATIM — the negative cases carry
/// their empty/malformed field on purpose (a defaulted field would
/// silently repair the negative — the SILENT PASS class).
fn construct_strict(case: &Case) -> Result<NewPassport, String> {
    Ok(NewPassport {
        identity: case.identity.clone(),
        digest: case.digest.clone(),
        pin_kind: if case.pin_kind.is_empty() {
            PassportPinKind::Artifact
        } else {
            pin_kind_of(&case.pin_kind)?
        },
        license: class_of(&case.license)?,
        license_note: case.license_note.clone(),
        version: case.version.clone(),
        source: case.source.clone(),
        verified_at: resolve_date(&case.verified_at),
        origin: case.origin.clone(),
    })
}

/// The negative verdict check: the step must refuse, the refusal must
/// name the pinned code/word. A silent pass of the negative is the
/// RUNNER'S failure (`SILENT PASS` — the fail-closed posture).
fn refusal_check(case: &Case, outcome: Result<String, String>) -> Result<String, String> {
    match outcome {
        Err(msg) => {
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
            Ok(format!("refused as pinned: {msg}"))
        }
        Ok(payload) => Err(format!(
            "SILENT PASS of the negative — the step succeeded: {payload}"
        )),
    }
}

// ── the op interpreter ─────────────────────────────────────────────────

fn run_op(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        "construct" => {
            let fields = construct_strict(case)?;
            let p = ModelPassport::new(fields.clone()).map_err(|e| e.to_string())?;
            let p2 = ModelPassport::new(fields).map_err(|e| e.to_string())?;
            // the record digest is deterministic over the same fields
            if p.record_digest() != p2.record_digest() {
                return Err("the record digest is not deterministic over the same fields".into());
            }
            if p.revoked {
                return Err("a fresh passport is born revoked".into());
            }
            Ok(format!(
                "constructed {} ({})",
                p.identity,
                p.license.as_str()
            ))
        }
        "registry_license" => {
            let p = passport_for(&case.weights_id)
                .ok_or_else(|| format!("case bug: no passport for {}", case.weights_id))?;
            check_license(p.license, case.expect.license.as_deref())?;
            if let Some(want) = &case.expect.note_contains {
                if !p.license_note.contains(want.as_str()) {
                    return Err(format!(
                        "the basis note lacks {want:?}: {} (the class is only as honest as its note)",
                        p.license_note
                    ));
                }
            }
            if let Some(want) = &case.expect.pin_kind {
                if p.pin_kind.as_str() != want {
                    return Err(format!(
                        "the pin kind is {:?}, the case expects {want:?}",
                        p.pin_kind.as_str()
                    ));
                }
            }
            Ok(format!("{} — {}", p.identity, p.license.as_str()))
        }
        "registry_self_consistent" => {
            for p in all_passports() {
                if let Err(e) = p.verify_integrity() {
                    return Err(format!("{}: the integrity check failed: {e}", p.identity));
                }
                if p.pin_kind == PassportPinKind::Record && p.digest != p.record_digest() {
                    return Err(format!(
                        "{}: the Record-kind digest does not match the passport's own fields",
                        p.identity
                    ));
                }
            }
            Ok(format!(
                "{} passports self-consistent",
                all_passports().len()
            ))
        }
        "registry_arity" => {
            let n = all_passports().len();
            if n != BACKEND_REGISTRY.len() {
                return Err(format!(
                    "the passport table carries {n}, the registry carries {} — the 1:1 is broken",
                    BACKEND_REGISTRY.len()
                ));
            }
            for p in all_passports() {
                if passport_for(&p.identity).is_none() {
                    return Err(format!(
                        "the registry key {} has no passport_for row",
                        p.identity
                    ));
                }
            }
            Ok(format!(
                "1:1 — {n} passports over {} registry rows",
                BACKEND_REGISTRY.len()
            ))
        }
        "freshness" => {
            let verified = date_minus(case.age_days);
            let mut fields = construct_min(case)?;
            fields.verified_at = verified.clone();
            let p = ModelPassport::new(fields).map_err(|e| e.to_string())?;
            let today = today_utc();
            let age = p
                .age_days(&today)
                .ok_or("the age arithmetic failed (the fail-closed reading)")?;
            if age != case.age_days {
                return Err(format!(
                    "the age is {age}, the case expects {}",
                    case.age_days
                ));
            }
            let fresh = p.is_fresh(&today);
            if let Some(want) = case.expect.fresh {
                if fresh != want {
                    return Err(format!(
                        "is_fresh is {fresh}, the case expects {want} (the age {age} against the window {PASSPORT_FRESHNESS_DAYS})"
                    ));
                }
            }
            if case.expect.verdict == "error" && !fresh {
                return Err(format!(
                    "passport stale — verified_at {verified} is older than the freshness window ({PASSPORT_FRESHNESS_DAYS} days)"
                ));
            }
            if case.expect.verdict == "error" && fresh {
                return Err(
                    "SILENT PASS of the negative — the passport inside the window reads fresh"
                        .into(),
                );
            }
            Ok(format!("age {age} — fresh {fresh}"))
        }
        "consume_flag_stale" => {
            let verified = date_minus(case.age_days);
            let mut fields = construct_min(case)?;
            fields.verified_at = verified;
            let p = ModelPassport::new(fields).map_err(|e| e.to_string())?;
            let digest_self = p.digest.clone();
            let verdict = p.consume(&digest_self, &today_utc());
            match verdict {
                Ok(()) => Ok(format!(
                    "consumed in the {:?} staleness mode — the stale passport is the honest flag, not a refusal",
                    PASSPORT_STALENESS_MODE
                )),
                Err(e) => Err(e.to_string()),
            }
        }
        "re_pin_act" => {
            // an OLD passport (past the window), revoked; the explicit
            // re-pin transaction lands the new digest AND the new date
            // in ONE act and clears the revocation
            let mut fields = construct_min(case)?;
            fields.verified_at = date_minus(200);
            let mut p = ModelPassport::new(fields).map_err(|e| e.to_string())?;
            p.revoke("the conformance revocation".to_string());
            let digest_self = p.digest.clone();
            let refused = p.consume(&digest_self, &today_utc());
            if refused.is_ok() {
                return Err("SILENT PASS of the negative — the revoked passport consumed".into());
            }
            let new_digest = if case.new_digest.is_empty() {
                "cd".repeat(32)
            } else {
                case.new_digest.clone()
            };
            p.re_pin(new_digest.clone(), resolve_date(&case.verified_at))
                .map_err(|e| e.to_string())?;
            if p.revoked {
                return Err(
                    "the re-pin did not clear the revocation (the explicit-transaction contract)"
                        .into(),
                );
            }
            if p.digest != new_digest {
                return Err("the re-pin did not land the new digest".into());
            }
            if !p.is_fresh(&today_utc()) {
                return Err("the re-pin did not refresh the verification window".into());
            }
            p.verify_integrity().map_err(|e| e.to_string())?;
            p.consume(&new_digest, &today_utc())
                .map(|_| "re-pinned and consumed — one act, anchors re-captured".to_string())
                .map_err(|e| e.to_string())
        }
        "profile_permit" => {
            let class = class_of(&case.class)?;
            let profiles = match case.profile_mode.as_str() {
                "default" => ResolvedProfiles::default(),
                "nonosi" => ResolvedProfiles {
                    license_allow_nonosi: true,
                    ..Default::default()
                },
                "restrictive" => ResolvedProfiles {
                    license_allow_restrictive: true,
                    ..Default::default()
                },
                "bridge" => ResolvedProfiles {
                    backend_license_permissive_with_audit: true,
                    ..Default::default()
                },
                other => return Err(format!("case bug: unknown profile mode {other:?}")),
            };
            if profiles.license_allows(class) {
                Ok(format!(
                    "the {} posture allows {}",
                    case.profile_mode,
                    class.as_str()
                ))
            } else {
                Err(format!(
                    "LICENSE_CLASS_NOT_ALLOWED: the {} posture refuses {} — the named unlock is \
                     profile licensing {{ allow_license_class: \"{}\" }}",
                    case.profile_mode,
                    class.as_str(),
                    class.as_str()
                ))
            }
        }
        "teacher_gate" => distill_teacher_gate_for(&case.backend).map(|t| {
            format!(
                "teacher {} — {} (outputs {})",
                t.backend,
                t.license_class.as_str(),
                if t.training_on_output_allowed {
                    "allowed"
                } else {
                    "forbidden"
                }
            )
        }),
        "teacher_declaration" => {
            let t = teacher_record(&case.backend)
                .ok_or_else(|| format!("case bug: no teacher record for {}", case.backend))?;
            check_license(t.license_class, case.expect.license.as_deref())?;
            if let Some(want) = case.expect.allows {
                if t.training_on_output_allowed != want {
                    return Err(format!(
                        "the honest flag is {}, the case expects {want}",
                        t.training_on_output_allowed
                    ));
                }
            }
            if t.note.trim().is_empty() {
                return Err(
                    "the declaration lost its named basis (the ADR-0163 §2.1 claims discipline)"
                        .into(),
                );
            }
            Ok(format!(
                "declaration {} — class {} re-stated with a named basis",
                t.backend,
                t.license_class.as_str()
            ))
        }
        "consume_mismatch" => {
            let p = ModelPassport::new(construct_min(case)?).map_err(|e| e.to_string())?;
            let wrong = if case.new_digest.is_empty() {
                "0".repeat(64)
            } else {
                case.new_digest.clone()
            };
            p.consume(&wrong, &today_utc())
                .map(|_| "consumed".to_string())
                .map_err(|e| e.to_string())
        }
        "consume_revoked" => {
            let mut p = ModelPassport::new(construct_min(case)?).map_err(|e| e.to_string())?;
            p.revoke("the conformance revocation".to_string());
            let digest_self = p.digest.clone();
            p.consume(&digest_self, &today_utc())
                .map(|_| "consumed".to_string())
                .map_err(|e| e.to_string())
        }
        "tampered" => {
            let mut p = ModelPassport::new(construct_min(case)?).map_err(|e| e.to_string())?;
            // the post-construction mutation of a record field — the
            // detempo-guard's fail-closed class
            p.license_note = format!("{} (tampered)", p.license_note);
            p.verify_integrity()
                .map(|_| "integrity ok".to_string())
                .map_err(|e| e.to_string())
        }
        other => Err(format!("case bug: the unknown op {other}")),
    }
}

fn run_case(case: &Case) -> Result<String, String> {
    // The op body's refusals — INCLUDING the early `?` returns inside an
    // arm — land in `outcome`: the negative-verdict tail must see EVERY
    // refusal to check the pinned code (an early function return would
    // bypass the SILENT PASS check and mark the correct refusal a fail).
    let outcome = run_op(case);
    if case.expect.verdict == "error" {
        refusal_check(case, outcome)
    } else {
        outcome.map_err(|e| format!("the case refuses: {e}"))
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
fn n1091_conformance_model_passport_battery() {
    let base = Path::new("conformance/model-passport");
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
    // goal (36) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 36,
        "the battery shrank below the recorded goal: {total} < 36 cases"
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
        "n1091 conformance/model-passport: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
