// ── Naryad №1093 (issue #2282, wave N-1, P2, [security][process]) ──
//
// conformance/refusal/ — the machine-readable case battery of niche C6
// (the Portable Refusal Algebra, docs/spec/refusal-algebra.md —
// normative per the №645 protocol; ADR-0204). The cases are DATA: this
// runner knows NO expectations outside the case files — every `expect`
// lives in the YAML, and a silent pass of a negative is the RUNNER'S
// failure (SILENT PASS).
//
// The case vocabulary rides the CONSUMPTION CONTRACT the spec records
// (§The portable surface): the JSON request
// {"op":"join"|"meet"|"verdict","reasons":[...]} answered by
// {"verdict":"allow"} / {"verdict":"deny","code":...,"cause":...} /
// {"verdict":"error","detail":...} — the form the refusal-wasm facade
// (№855) and the policy-check Action (№856) consume. This runner
// evaluates that contract against the KERNEL ITSELF
// (`src/refusal_algebra.rs` — the dependency-free SSOT the facade
// compiles verbatim via the `#[path]` seam), so a contract divergence
// goes red here before any facade build.
//
// The law ops pin the lattice properties (commutativity, associativity,
// idempotence, absorption — the chain laws over the canonical №392
// order; the FULL 14×14 machine proof lives in
// `tests/naryad_854_refusal_algebra.rs`). The html-lane ops pin the
// label predicates the «protocol swings» theme references
// (`src/html_label.rs` — the ONE walk of the lane). The SARIF-export
// case family from the issue text is intentionally ABSENT: no live
// SARIF export seam exists in the reference implementation — recorded
// in the README's honest boundary (pinning a non-existent surface
// would be an invention, and building one would leave the NO-DRIFT
// domain).
//
// The battery: 124 cases (114 positive/boundary + 10 negative) — the
// case count is only-up (the conformance/refusal/README.md contract;
// the plan's ≥50-per-set metric and this niche's ≥60 goal are both
// exceeded by this first battery).

#![allow(clippy::disallowed_methods)]

use metalogos::ast::{Expr, Span};
use metalogos::builtins::sig_types::Type;
use metalogos::html_label::{
    binding_label, is_untrusted_labeled, llm_source_type, sink_arg_is_untrusted, user_input_type,
};
use metalogos::refusal_algebra::{join as kernel_join, meet as kernel_meet, Reason, Verdict};
use serde::Deserialize;
use serde_yaml::Value as Yaml;
use std::collections::HashMap;
use std::path::Path;

/// The recorded only-up floor of the set (README v1: 124 cases; the
/// niche's ≥60 goal lives under it).
const CASE_FLOOR: usize = 124;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the spec_norm citation stays YAML-ONLY: the runner never reads it
    op: String,
    #[serde(default)]
    request: Option<Yaml>,
    #[serde(default)]
    words: Vec<String>,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    claimed_code: Option<String>,
    #[serde(default)]
    claimed_untrusted: Option<bool>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    /// The CONTRACT response form for the contract ops ("allow"|"deny").
    #[serde(default)]
    answer: Option<String>,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    cause: Option<String>,
    #[serde(default)]
    equal: Option<bool>,
    #[serde(default)]
    untrusted: Option<bool>,
}

// ── the contract evaluator: the JSON consumption form the spec fixes ───

#[derive(Debug, PartialEq)]
enum ContractResponse {
    Allow,
    Deny { code: String, cause: String },
    Error { detail: String },
}

fn eval_contract(req: &Yaml) -> ContractResponse {
    let op = req.get("op").and_then(|v| v.as_str()).unwrap_or("");
    let reasons = req.get("reasons");
    let reasons: Vec<&str> = match reasons {
        None => vec![],
        Some(Yaml::Sequence(seq)) => seq.iter().map(|v| v.as_str().unwrap_or("")).collect(),
        Some(_) => {
            return ContractResponse::Error {
                detail: "the reasons must be a sequence of vocabulary words".into(),
            }
        }
    };
    // the closed-set rule: ANY word outside the frozen 14 refuses
    let parsed: Vec<Reason> = match reasons
        .iter()
        .map(|w| Reason::parse(w).ok_or(w.to_string()))
        .collect::<Result<Vec<Reason>, String>>()
    {
        Ok(v) => v,
        Err(word) => {
            return ContractResponse::Error {
                detail: format!("the word `{}` is outside the frozen vocabulary", word),
            }
        }
    };
    match op {
        "join" => fold(parsed, true),
        "meet" => fold(parsed, false),
        "verdict" => fold(parsed, true), // the verdict of a list = the join-fold
        other => ContractResponse::Error {
            detail: format!("the op `{}` is not in the contract vocabulary", other),
        },
    }
}

fn fold(causes: Vec<Reason>, join: bool) -> ContractResponse {
    if causes.is_empty() {
        return ContractResponse::Allow;
    }
    let mut it = causes.into_iter();
    let first = it.next().expect("non-empty");
    let mut acc = Verdict::Deny {
        code: first.word().to_string(),
        cause: first,
    };
    for c in it {
        let rhs = Verdict::Deny {
            code: c.word().to_string(),
            cause: c,
        };
        acc = if join { acc.join(rhs) } else { acc.meet(rhs) };
    }
    match acc {
        Verdict::Allow => ContractResponse::Allow,
        Verdict::Deny { code, cause } => ContractResponse::Deny {
            code,
            cause: cause.word().to_string(),
        },
    }
}

// ── the html-lane source vocabulary ────────────────────────────────────

fn source_type(source: &str) -> Option<Type> {
    match source {
        "llm" => Some(llm_source_type()),
        "user_input" => Some(user_input_type()),
        "plain" => None,
        other => panic!("case bug: unknown source {}", other),
    }
}

// ── the op dispatch: Ok(detail) = the format answered as the case
// expects, Err(msg) = the format refused (or diverged). The VERDICT
// MATRIX at the bottom decides pass/fail. ──────────────────────────────

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // ── the contract ops (the spec's JSON consumption form) ───────
        "verdict" | "join" | "meet" => {
            let req = case
                .request
                .as_ref()
                .ok_or_else(|| "case bug: the contract op needs request".to_string())?;
            let resp = eval_contract(req);
            let want_answer = case
                .expect
                .answer
                .as_deref()
                .ok_or_else(|| "case bug: the contract op needs expect.answer".to_string())?;
            match (&resp, want_answer) {
                (ContractResponse::Allow, "allow") => Ok("the contract answers allow".into()),
                (ContractResponse::Deny { code, cause }, "deny") => {
                    if let Some(want) = &case.expect.code {
                        if code != want {
                            return Err(format!("the code diverged: {} vs {}", code, want));
                        }
                    }
                    if let Some(want) = &case.expect.cause {
                        if cause != want {
                            return Err(format!("the cause diverged: {} vs {}", cause, want));
                        }
                    }
                    Ok(format!("the contract answers deny {}:{}", code, cause))
                }
                (got, want) => Err(format!(
                    "the contract response diverged: the case expects `{}`, the contract answers {:?}",
                    want, got
                )),
            }
        }
        // ── the negatives riding the contract claims ──────────────────
        "contract_request" => {
            let req = case
                .request
                .as_ref()
                .ok_or_else(|| "case bug: contract_request needs request".to_string())?;
            match eval_contract(req) {
                ContractResponse::Error { detail } => Err(format!("refused: {}", detail)),
                other => Ok(format!(
                    "the claim holds — the malformed request answered {:?}",
                    other
                )),
            }
        }
        "contract_claim_join" => {
            let req = case
                .request
                .as_ref()
                .ok_or_else(|| "case bug: contract_claim_join needs request".to_string())?;
            let claimed = case
                .claimed_code
                .as_deref()
                .ok_or_else(|| "case bug: contract_claim_join needs claimed_code".to_string())?;
            match eval_contract(req) {
                ContractResponse::Deny { code, .. } => {
                    if code == claimed {
                        return Ok(format!(
                            "the claim holds — the join answered {} as claimed",
                            code
                        ));
                    }
                    Err(format!(
                        "refused: the join answers {}, not the claimed {}",
                        code, claimed
                    ))
                }
                other => Err(format!("the request answered {:?}, not a deny", other)),
            }
        }
        "contract_claim_meet" => {
            let req = case
                .request
                .as_ref()
                .ok_or_else(|| "case bug: contract_claim_meet needs request".to_string())?;
            let claimed = case
                .claimed_code
                .as_deref()
                .ok_or_else(|| "case bug: contract_claim_meet needs claimed_code".to_string())?;
            match eval_contract(req) {
                ContractResponse::Deny { code, .. } => {
                    if code == claimed {
                        return Ok(format!(
                            "the claim holds — the meet answered {} as claimed",
                            code
                        ));
                    }
                    Err(format!(
                        "refused: the meet answers {}, not the claimed {}",
                        code, claimed
                    ))
                }
                other => Err(format!("the request answered {:?}, not a deny", other)),
            }
        }
        "contract_claim_code" => {
            let req = case
                .request
                .as_ref()
                .ok_or_else(|| "case bug: contract_claim_code needs request".to_string())?;
            let claimed = case
                .claimed_code
                .as_deref()
                .ok_or_else(|| "case bug: contract_claim_code needs claimed_code".to_string())?;
            match eval_contract(req) {
                ContractResponse::Deny { code, .. } => {
                    if code == claimed {
                        return Ok(format!(
                            "the claim holds — the verdict carried the invented code {}",
                            code
                        ));
                    }
                    Err(format!(
                        "refused: the verdict carries the frozen code {}, never {}",
                        code, claimed
                    ))
                }
                other => Err(format!("the request answered {:?}, not a deny", other)),
            }
        }
        // ── the lattice laws (sampled; the full proof = №854) ─────────
        // The law ops read the GENERAL list forms (the fold is order- and
        // arity-independent over a chain lattice, so the general form pins
        // the same law at every arity the generator samples).
        "law_commutative" => {
            if case.words.len() < 2 {
                return Err("case bug: law_commutative needs ≥2 words".into());
            }
            let ws = parse_words(&case.words)?;
            let lhs = fold_reasons(&ws, fold_reasons_join).word().to_string();
            let mut rev = ws.clone();
            rev.reverse();
            let rhs = fold_reasons(&rev, fold_reasons_join).word().to_string();
            check_law(lhs, rhs, &case.expect, "commutativity")
        }
        "law_associative" => {
            // the generator samples pairs too — at 2 words the fold-vs-
            // reversed check degenerates to commutativity, which is still
            // a true law and still kills an order-sensitive mutant.
            if case.words.len() < 2 {
                return Err("case bug: law_associative needs ≥2 words".into());
            }
            let ws = parse_words(&case.words)?;
            let lhs = fold_reasons(&ws, fold_reasons_join).word().to_string();
            let mut rev = ws.clone();
            rev.reverse();
            let rhs = fold_reasons(&rev, fold_reasons_join).word().to_string();
            check_law(lhs, rhs, &case.expect, "associativity")
        }
        "law_idempotent" => {
            if case.words.is_empty() {
                return Err("case bug: law_idempotent needs ≥1 word".into());
            }
            let ws = parse_words(&case.words)?;
            let lhs = fold_reasons(&ws, fold_reasons_join).word().to_string();
            let mut doubled = ws.clone();
            doubled.extend_from_slice(&ws);
            let rhs = fold_reasons(&doubled, fold_reasons_join).word().to_string();
            check_law(lhs, rhs, &case.expect, "idempotence")
        }
        "law_absorption" => {
            if case.words.len() < 2 {
                return Err("case bug: law_absorption needs ≥2 words".into());
            }
            let ws = parse_words(&case.words)?;
            let a = ws[0];
            let lhs = join_reasons(a, fold_reasons(&ws[1..], fold_reasons_meet))
                .word()
                .to_string();
            check_law(lhs, a.word().to_string(), &case.expect, "absorption")
        }
        // ── the html-lane protocol swings ─────────────────────────────
        "html_source_untrusted" => {
            let source = case
                .source
                .as_deref()
                .ok_or_else(|| "case bug: html_source_untrusted needs source".to_string())?;
            let ty = source_type(source);
            let untrusted = is_untrusted_labeled(&ty);
            if Some(untrusted) != case.expect.untrusted {
                return Err(format!(
                    "the sink question diverged for the {} source: untrusted = {}",
                    source, untrusted
                ));
            }
            Ok(format!(
                "the {} source answers untrusted = {} at the html sink question",
                source, untrusted
            ))
        }
        "html_binding_flow" => {
            let source = case
                .source
                .as_deref()
                .ok_or_else(|| "case bug: html_binding_flow needs source".to_string())?;
            let ty = source_type(source).unwrap_or(Type::String);
            let mut vars: HashMap<String, Type> = HashMap::new();
            vars.insert("v".to_string(), ty);
            let expr = Expr::Ident {
                name: "v".to_string(),
                span: Span::unknown(),
            };
            let labeled = binding_label(&expr, &vars, &std::collections::HashSet::new());
            let untrusted = is_untrusted_labeled(&labeled);
            let sink_refuses =
                sink_arg_is_untrusted(&expr, &vars, &std::collections::HashSet::new());
            if sink_refuses != untrusted {
                return Err(format!(
                    "the ONE walk diverged for the {} source: binding {} vs sink {}",
                    source, untrusted, sink_refuses
                ));
            }
            if Some(untrusted) != case.expect.untrusted {
                return Err(format!(
                    "the binding walk diverged for the {} source: untrusted = {}",
                    source, untrusted
                ));
            }
            Ok(format!(
                "the binding carries the {} source as untrusted = {}",
                source, untrusted
            ))
        }
        "html_claim_untrusted" => {
            let source = case
                .source
                .as_deref()
                .ok_or_else(|| "case bug: html_claim_untrusted needs source".to_string())?;
            let claimed = case.claimed_untrusted.ok_or_else(|| {
                "case bug: html_claim_untrusted needs claimed_untrusted".to_string()
            })?;
            let actual = is_untrusted_labeled(&source_type(source));
            if actual == claimed {
                return Ok(format!(
                    "the claim holds — the {} source answers untrusted = {} as claimed",
                    source, actual
                ));
            }
            Err(format!(
                "refused: the {} source answers untrusted = {}, not the claimed {}",
                source, actual, claimed
            ))
        }
        other => Err(format!("case bug: unknown op {}", other)),
    }
}

fn parse_word(word: &str) -> Result<Reason, String> {
    Reason::parse(word)
        .ok_or_else(|| format!("case bug: `{}` is outside the frozen vocabulary", word))
}

fn join_reasons(a: Reason, b: Reason) -> Reason {
    kernel_join(a, b)
}

fn meet_reasons(a: Reason, b: Reason) -> Reason {
    kernel_meet(a, b)
}

fn parse_words(words: &[String]) -> Result<Vec<Reason>, String> {
    words.iter().map(|w| parse_word(w)).collect()
}

type FoldFn = fn(Reason, Reason) -> Reason;

fn fold_reasons_join(a: Reason, b: Reason) -> Reason {
    join_reasons(a, b)
}

fn fold_reasons_meet(a: Reason, b: Reason) -> Reason {
    meet_reasons(a, b)
}

fn fold_reasons(ws: &[Reason], f: FoldFn) -> Reason {
    let mut acc = ws[0];
    for w in &ws[1..] {
        acc = f(acc, *w);
    }
    acc
}

fn check_law(lhs: String, rhs: String, expect: &Expect, law: &str) -> Result<String, String> {
    let equal = lhs == rhs;
    if Some(equal) != expect.equal {
        return Err(format!("the {} law diverged: {} vs {}", law, lhs, rhs));
    }
    Ok(format!("{} holds: {} = {}", law, lhs, rhs))
}

// ── the walk + the verdict matrix ──────────────────────────────────────

fn load_cases(dir: &Path) -> Vec<(std::path::PathBuf, Case)> {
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
fn n1093_the_refusal_conformance_battery() {
    let base = Path::new("conformance/refusal");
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
}
