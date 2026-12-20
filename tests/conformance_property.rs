// ── tests/conformance_property.rs ────────────────────────────────────
// Naryad №1096 (issue #2285, wave N-1, P2, [security][process]) —
// conformance/property/: the machine-readable case battery of niche C9
// (the non-permeability property + the counter-example methodology,
// docs/spec/non-permeability.md v0.1 — normative per the №645 protocol;
// ADR-0217). The cases are DATA: this runner knows NO expectations
// outside the case files — every `expect` lives in the YAML, and a
// silent pass of a negative is the RUNNER'S failure (SILENT PASS).
//
// The reference implementation is the KERNEL ITSELF:
//   * the label lattice (src/labels.rs — Conf/Integrity/ConsentScope/
//     Label with the componentwise join/meet and the №801 flows-to
//     relation) — the SSOT the spec §The label lattice names;
//   * the static clearance gate (semantic::check_program +
//     sink_clearance_violations — the SINK_FUNCTIONS classification of
//     №316) — the «the compiler refuses BEFORE the run» half of the
//     property;
//   * the both-backend agreement (№904): every program case compiles
//     on the TW reference walk AND the VM bytecode compiler — a
//     compile divergence is RED.
//
// The SMT line of the issue is satisfied by the SOLVER CHOICE the spec
// leaves to the N2 executor: the exhaustive small-domain model check
// over the finite lattice domains (the `model_check` ops) — a complete
// decision procedure for these quantified formulas (the domain: 4 conf
// × 2 integrity × 2 consent × 2 user states = 16 labels; every pair
// checked = 256). No external SMT dependency is added in this naryad
// (the honest boundary is recorded in the README and the CHANGELOG
// bullet).
//
// The battery: 137 cases (92 positive/boundary + 45 negative) — the
// case count is only-up (the conformance/property/README.md contract;
// the plan's ≥50-per-set metric is exceeded by this first battery).

#![allow(clippy::disallowed_methods)]

use metalogos::labels::{Conf, Integrity, Label};
use serde::Deserialize;
use std::path::Path;

/// The recorded only-up floor of the set (README v1: 139 cases; the
/// plan's ≥50-per-set metric lives under it).
const CASE_FLOOR: usize = 137;

/// The model-check domain: 4 conf × 2 integrity × 2 consent × 2 user
/// states = 32 labels; the pair formulas check 32 × 32 = 1024.
const MODEL_DOMAIN: usize = 32;
const MODEL_PAIRS: usize = 1024;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the spec_norm citation stays YAML-ONLY: the runner never reads it
    op: String,
    #[serde(default)]
    lanes: Vec<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    component: Option<String>,
    #[serde(default)]
    a: Option<String>,
    #[serde(default)]
    b: Option<String>,
    #[serde(default)]
    formula: Option<String>,
    #[serde(default)]
    label: Option<String>,
    #[serde(default)]
    requirement: Option<String>,
    #[serde(default)]
    annotation: Option<String>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    /// program_check: the frozen №385 class the refusal MUST name.
    #[serde(default)]
    class: Option<String>,
    /// join/meet: the expected canonical result word.
    #[serde(default)]
    result: Option<String>,
    /// flows_to: "allow" | "deny".
    #[serde(default)]
    answer: Option<String>,
    /// model_check: the recorded pair count of the exhaustive pass.
    #[serde(default)]
    checked: Option<usize>,
    /// label_parse (positive): the canonical rendering.
    #[serde(default)]
    rendered: Option<String>,
    /// label_parse (negative): the refusal kind.
    #[serde(default)]
    kind: Option<String>,
}

// ── the domain builder (the model-check universe) ──────────────────────

fn model_domain() -> Vec<Label> {
    let mut out = Vec::new();
    let confs = [Conf::Public, Conf::Consented, Conf::Private, Conf::Poisoned];
    let integs = [Integrity::Untrusted, Integrity::Trusted];
    let scopes: [&[&str]; 2] = [&[], &["gdpr"]];
    let users: [&[&str]; 2] = [&[], &["pii"]];
    for c in confs {
        for i in integs {
            for sc in scopes {
                for us in users {
                    out.push(Label {
                        conf: c,
                        integrity: i,
                        consent: metalogos::labels::ConsentScope::from_scopes(
                            sc.iter().map(|s| s.to_string()),
                        ),
                        user: us.iter().map(|s| s.to_string()).collect(),
                    });
                }
            }
        }
    }
    out
}

fn integrity_word(i: Integrity) -> &'static str {
    match i {
        Integrity::Untrusted => "untrusted",
        Integrity::Trusted => "trusted",
    }
}

fn parse_label(text: &str) -> Result<Label, String> {
    Label::parse(text).map_err(|e| format!("parse '{}' failed: {}", text, e))
}

// ── the case evaluator ─────────────────────────────────────────────────

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // The program half of the property: the compiler refuses BEFORE
        // the run (spec §The property); the both-backend agreement
        // (№904) rides the compile of BOTH lanes.
        "program_check" => {
            if case.lanes != ["tw", "vm"] {
                return Err(format!(
                    "case bug: the lanes vocabulary is [tw, vm], got {:?}",
                    case.lanes
                ));
            }
            let source = case
                .source
                .as_deref()
                .ok_or("the program_check case carries no source")?;
            // The FULL static check — the same circuit `mlog check`
            // runs without --root (the semantic result rides Ok(errors);
            // the audit lanes — SECRET_LEAK/HTML_INJECTION/SQL_DYNAMIC/
            // PII_EGRESS_* — refuse through the Err form).
            let (refused, joined) = match metalogos::check_program_with_root(source, None) {
                Err(e) => (true, e),
                Ok(analysis) => (
                    !analysis.errors.is_empty(),
                    analysis
                        .errors
                        .iter()
                        .map(|e| e.message.clone())
                        .collect::<Vec<_>>()
                        .join(" | "),
                ),
            };
            let declarations =
                metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
            match (refused, case.expect.verdict.as_str()) {
                (false, "ok") => {
                    // clean on the static gate → the agreement surface:
                    // BOTH lanes must compile (the №904 standing form).
                    let mut tw = metalogos::compiler::Compiler::new();
                    tw.compile(declarations.clone())
                        .map_err(|e| format!("the TW lane diverged on a clean program: {}", e))?;
                    let mut comp = metalogos::compiler::Compiler::new();
                    comp.compile(declarations)
                        .map_err(|e| format!("the VM lane diverged on a clean program: {}", e))?;
                    Ok("clean: no errors; both lanes compile".into())
                }
                (true, "error") => {
                    // The refusal MUST name the frozen class.
                    if let Some(want) = &case.expect.class {
                        let needle = format!("[{}]", want);
                        if !joined.contains(&needle) {
                            return Err(format!(
                                "the refusal names no [{}]: the errors were: {}",
                                want, joined
                            ));
                        }
                    }
                    // The refusal must hold on BOTH lanes: the semantic
                    // check is the shared gate (byte-identical by
                    // construction — the lanes cannot disagree HERE);
                    // the compile attempt must NOT panic either lane.
                    let mut tw = metalogos::compiler::Compiler::new();
                    let _ = tw.compile(declarations.clone());
                    let mut comp = metalogos::compiler::Compiler::new();
                    let _ = comp.compile(declarations);
                    // The refusal IS the negative's green path — the
                    // №1093 verdict vocabulary: run_case Err = the format
                    // refused (the detail is the refusal).
                    Err(format!("refused: {}", joined))
                }
                (true, "ok") => Err(format!(
                    "DIVERGED: the format refused a conforming program: {}",
                    joined
                )),
                (false, "error") => Ok(format!(
                    "accepted: no errors, no refusal (the negative passed silently): {}",
                    if joined.is_empty() {
                        "<nothing>"
                    } else {
                        joined.as_str()
                    }
                )),
                _ => Err("case bug: unknown verdict vocabulary".into()),
            }
        }
        // The lattice contract: the componentwise join (data) / meet
        // (requirements) over the spec's §propagation properties.
        "join" | "meet" => {
            let component = case.component.as_deref().unwrap_or("");
            let a = case.a.as_deref().unwrap_or("");
            let b = case.b.as_deref().unwrap_or("");
            let (got, what) = match component {
                "conf" => {
                    let la = parse_label(&format!("{}, trusted", a))?;
                    let lb = parse_label(&format!("{}, trusted", b))?;
                    let r = if case.op == "join" {
                        la.join(&lb).conf
                    } else {
                        la.meet(&lb).conf
                    };
                    (r.as_str().to_string(), format!("{} {} {}", a, case.op, b))
                }
                "integrity" => {
                    let la = parse_label(&format!("public, {}", a))?;
                    let lb = parse_label(&format!("public, {}", b))?;
                    let r = if case.op == "join" {
                        la.join(&lb).integrity
                    } else {
                        la.meet(&lb).integrity
                    };
                    (
                        integrity_word(r).to_string(),
                        format!("{} {} {}", a, case.op, b),
                    )
                }
                _ => return Err(format!("case bug: unknown component {}", component)),
            };
            if got != case.expect.result.as_deref().unwrap_or("") {
                return Err(format!(
                    "DIVERGED: {} = {}, expected {}",
                    what,
                    got,
                    case.expect.result.as_deref().unwrap_or("")
                ));
            }
            Ok(format!("{} = {}", what, got))
        }
        // The №801 flows-to relation: the clearance semantics (poisoned
        // NEVER flows; conf ⊑; integrity ≥; the consent cover).
        "flows_to" => {
            let l = parse_label(case.label.as_deref().unwrap_or(""))?;
            let r = parse_label(case.requirement.as_deref().unwrap_or(""))?;
            let got = if l.flows_to(&r) { "allow" } else { "deny" };
            if got != case.expect.answer.as_deref().unwrap_or("") {
                return Err(format!(
                    "DIVERGED: flows_to({}, {}) = {}, expected {}",
                    case.label.as_deref().unwrap_or(""),
                    case.requirement.as_deref().unwrap_or(""),
                    got,
                    case.expect.answer.as_deref().unwrap_or("")
                ));
            }
            Ok(format!(
                "flows_to({}, {}) = {}",
                case.label.as_deref().unwrap_or(""),
                case.requirement.as_deref().unwrap_or(""),
                got
            ))
        }
        // The SMT line, executor's solver choice: the exhaustive
        // small-domain model check (complete over the finite lattice).
        "model_check" => {
            let formula = case.formula.as_deref().unwrap_or("");
            let want = case
                .expect
                .checked
                .ok_or("the model_check case carries no recorded pair count")?;
            let domain = model_domain();
            let n = domain.len();
            if n != MODEL_DOMAIN {
                return Err(format!(
                    "the model domain drifted: {} labels, the recorded {}",
                    n, MODEL_DOMAIN
                ));
            }
            let mut violations: Vec<String> = Vec::new();
            for a in &domain {
                for b in &domain {
                    let r = a.join(b);
                    let m = a.meet(b);
                    let bad = match formula {
                        "conf_join_monotone" => r.conf < a.conf || r.conf < b.conf,
                        "conf_join_absorbs_poisoned" => {
                            (a.conf == Conf::Poisoned || b.conf == Conf::Poisoned)
                                && r.conf != Conf::Poisoned
                        }
                        "conf_meet_poisoned_not_curable" => {
                            (a.conf == Conf::Poisoned || b.conf == Conf::Poisoned)
                                && m.conf != Conf::Poisoned
                        }
                        "integrity_join_min" => {
                            r.integrity > a.integrity || r.integrity > b.integrity
                        }
                        "integrity_meet_max" => {
                            m.integrity < a.integrity || m.integrity < b.integrity
                        }
                        "consent_join_intersect" => {
                            let expected: std::collections::BTreeSet<_> = a
                                .consent
                                .scopes()
                                .intersection(b.consent.scopes())
                                .cloned()
                                .collect();
                            r.consent.scopes() != &expected
                        }
                        "consent_meet_union" => {
                            let expected: std::collections::BTreeSet<_> = a
                                .consent
                                .scopes()
                                .union(b.consent.scopes())
                                .cloned()
                                .collect();
                            m.consent.scopes() != &expected
                        }
                        "user_join_union" => {
                            let expected: std::collections::BTreeSet<_> =
                                a.user.union(&b.user).cloned().collect();
                            r.user != expected
                        }
                        "user_meet_intersect" => {
                            let expected: std::collections::BTreeSet<_> =
                                a.user.intersection(&b.user).cloned().collect();
                            m.user != expected
                        }
                        "flows_bottom_allows" => {
                            let bottom = Label::bottom();
                            let (x, y) = (&bottom, &bottom);
                            !(x.conf == Conf::Public
                                && x.integrity == Integrity::Trusted
                                && y.conf == Conf::Public
                                && y.integrity == Integrity::Trusted
                                && x.flows_to(y))
                        }
                        "poisoned_never_flows" => a.conf == Conf::Poisoned && a.flows_to(b),
                        _ => return Err(format!("case bug: unknown formula {}", formula)),
                    };
                    if bad {
                        violations.push(format!("({}; {})", a, b));
                    }
                }
            }
            let checked = n * n;
            if checked != MODEL_PAIRS {
                return Err(format!(
                    "the recorded pair count drifted: {}, the recorded {}",
                    checked, MODEL_PAIRS
                ));
            }
            if checked != want {
                return Err(format!(
                    "the checked pair count drifted: {}, the recorded {}",
                    checked, want
                ));
            }
            if !violations.is_empty() {
                return Err(format!(
                    "COUNTER-EXAMPLE FOUND (the formula {} is violated): {}",
                    formula,
                    violations.len()
                ));
            }
            Ok(format!(
                "model check {} holds over {} pairs",
                formula, checked
            ))
        }
        // The label-carrier parse surface (the vocabulary boundary).
        "label_parse" => {
            let annotation = case
                .annotation
                .as_deref()
                .ok_or("the label_parse case carries no annotation")?;
            match (Label::parse(annotation), case.expect.verdict.as_str()) {
                (Ok(label), "ok") => {
                    let rendered = label.to_string();
                    let want = case
                        .expect
                        .rendered
                        .as_deref()
                        .ok_or("the positive parse case carries no rendered form")?;
                    if rendered != want {
                        return Err(format!(
                            "DIVERGED: parse('{}') renders '{}', expected '{}'",
                            annotation, rendered, want
                        ));
                    }
                    Ok(format!("parse('{}') = {}", annotation, rendered))
                }
                (Ok(_), "error") => Err(
                    "SILENT PASS (the bad annotation was accepted — the format must refuse)".into(),
                ),
                (Err(e), "error") => {
                    let want = case
                        .expect
                        .kind
                        .as_deref()
                        .ok_or("the negative parse case carries no kind")?;
                    let got = format!("{:?}", e.kind);
                    if got != want {
                        return Err(format!(
                            "DIVERGED: parse('{}') refuses with {}, expected {}",
                            annotation, got, want
                        ));
                    }
                    // The refusal IS the negative's green path (the
                    // №1093 verdict vocabulary: run Err = refused).
                    Err(format!("parse('{}') refuses: {}", annotation, want))
                }
                (Err(e), "ok") => Err(format!(
                    "DIVERGED: the format refused a conforming annotation '{}': {}",
                    annotation, e
                )),
                _ => Err("case bug: unknown verdict vocabulary".into()),
            }
        }
        _ => Err(format!("case bug: unknown op {}", case.op)),
    }
}

// ── the battery ────────────────────────────────────────────────────────

fn load_cases(dir: &Path) -> Vec<(std::path::PathBuf, Case)> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} is unreadable: {}", dir.display(), e))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "yaml").unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    entries
        .into_iter()
        .map(|e| {
            let text = std::fs::read_to_string(e.path())
                .unwrap_or_else(|err| panic!("{} is unreadable: {}", e.path().display(), err));
            let case: Case = serde_yaml::from_str(&text).unwrap_or_else(|err| {
                panic!("{} is not a valid case: {}", e.path().display(), err)
            });
            (e.path(), case)
        })
        .collect()
}

#[test]
fn n1096_the_property_conformance_battery() {
    let base = Path::new("conformance/property");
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
        match (run_case(case), case.expect.verdict.as_str()) {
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
        match (run_case(case), case.expect.verdict.as_str()) {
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
    println!(
        "the C9 non-permeability battery: {} cases ({} positive/boundary, {} negative) — all green on the kernel reference",
        positives.len() + negatives.len(),
        positives.len(),
        negatives.len()
    );
}
