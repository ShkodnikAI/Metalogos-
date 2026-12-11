//! №1073 (волна AN-1, issue #2241, P2, [std][skills][verify]): the live
//! skill-index verifier — `skill_index_verify(corpus_dir)` proves the
//! program's `skill_index` declarations against the REAL skill corpus
//! (the R57 principle: a registry entry is proven by a live check, not
//! by metadata). Every name of every tier must resolve to
//! `<corpus_dir>/<name>.md` in the read sandbox; the per-index token
//! estimate of the resolved corpus must fit the declared `budget`
//! (the documented chars/4 heuristic — an honest estimate, NOT a
//! tokenizer); a `when_matches` tier carries non-empty triggers; a name
//! seen in more than one tier is a warning, not a refusal.
//!
//! The refusals ride the №1065 coded-error form on BOTH lanes (the
//! `try` classifier ADR-0169 reads the `[SKILLV_*]` markers):
//! `[SKILLV_NO_CORPUS]` — the corpus dir is missing/not a directory;
//! `[SKILLV_NAME]` — a declared name cannot form a safe corpus path
//! (path separators, a `..` component, a leading dot);
//! `[SKILLV_MISSING]` — a declared name with no corpus file;
//! `[SKILLV_TRIGGER]` — a when_matches rule with empty triggers;
//! `[SKILLV_BUDGET]` — the resolved corpus exceeds the declared budget.
//!
//! №1074 (wave AN-1, issue #2242): the contract pass rides the SAME
//! report — every RESOLVED unit is checked against the skill-unit
//! contract (docs/skill-unit-contract.md: the h1 identity, the
//! required `Описание`/`Description` and `Для агента`/`For the agent`
//! sections — the bilingual header list is the recorded owner-acceptance
//! default). The check is PERMISSIVE: violations ride the `contract`
//! report field and the warnings list, never a refusal (the strict
//! `[SKILLV_CONTRACT]` form is the recorded owner-acceptance question).
//!
//! The dispatch is ONE shared function on both lanes (the sim_env
//! `run_core` shape): the TW and the VM intercepts pass their own
//! compiled `skill_indices` in — the parity is by construction.
//! Corpus reads are READ-ONLY through the existing fs gate
//! (`io::sandbox_path` — the №131 three-layer defense, the №252
//! canonical path, the №455 file-ingest gate posture).

use crate::bytecode::CompiledSkillIndex;
use crate::interpreter::values::{
    split_origin_stamp, Value, CODE_SANDBOX_SENSITIVE_PATH, CODE_SANDBOX_VIOLATION,
};
use std::collections::{BTreeMap, HashMap};

pub const NAME_SKILL_INDEX_VERIFY: &str = "skill_index_verify";

/// The flat lane-neutral view of ONE compiled/declared skill_index —
/// the TW lane converts from the AST `SkillIndexDecl`, the VM lane from
/// the `CompiledSkillIndex`, so the verifier body is ONE shared function
/// (the parity is by construction, the sim_env `run_core` shape).
pub struct VerifyIndex {
    pub name: String,
    pub budget: Option<f64>,
    pub tiers: Vec<VerifyTier>,
}

pub struct VerifyTier {
    pub level: u32,
    pub skills: Vec<String>,
    /// (skill, triggers) — the when_matches rules.
    pub rules: Vec<(String, Vec<String>)>,
}

impl VerifyIndex {
    /// The TW-lane conversion (the AST declaration the interpreter keeps).
    pub fn from_ast(d: &crate::ast::SkillIndexDecl) -> Self {
        VerifyIndex {
            name: d.name.clone(),
            budget: d.budget,
            tiers: d
                .tiers
                .iter()
                .map(|t| VerifyTier {
                    level: t.level,
                    skills: t.skills.clone(),
                    rules: t
                        .rules
                        .iter()
                        .map(|r| (r.skill.clone(), r.triggers.clone()))
                        .collect(),
                })
                .collect(),
        }
    }

    /// The VM-lane conversion (the compiled bytecode form).
    pub fn from_compiled(c: &CompiledSkillIndex) -> Self {
        VerifyIndex {
            name: c.name.clone(),
            budget: c.budget,
            tiers: c
                .tiers
                .iter()
                .map(|t| VerifyTier {
                    level: t.level,
                    skills: t.skills.clone(),
                    rules: t
                        .rules
                        .iter()
                        .map(|r| (r.skill.clone(), r.triggers.clone()))
                        .collect(),
                })
                .collect(),
        }
    }
}

/// The documented token heuristic: chars/4, ROUNDED UP (the
/// conservative side — the estimate may only OVER-report the budget).
fn estimate_tokens(text: &str) -> f64 {
    let chars = text.chars().count();
    (chars as f64 / 4.0).ceil()
}

/// Whether a declared skill name can form a safe corpus path component
/// (no separators, no `..`, no leading dot — the alphanumeric/`_`/`-`
/// alphabet, Cyrillic names included via `is_alphanumeric`).
fn is_safe_skill_name(name: &str) -> bool {
    !name.is_empty()
        && !name.starts_with('.')
        && !name.contains("..")
        && !name.contains('/')
        && !name.contains('\\')
        && name
            .chars()
            .all(|c| c.is_alphanumeric() || c == '_' || c == '-')
}

/// №1074 (wave AN-1, issue #2242): the REQUIRED section headers of the
/// skill-unit contract (docs/skill-unit-contract.md) — the Russian
/// canonical form and the English alias, matched case-insensitively on
/// the h2 headers of the unit (the language of a unit's BODY is the
/// author's choice; the HEADER forms are the contract — the recorded
/// owner-acceptance default of №1074).
pub const SKILL_UNIT_DESC_HEADERS: [&str; 2] = ["описание", "description"];
pub const SKILL_UNIT_AGENT_HEADERS: [&str; 2] = ["для агента", "for the agent"];

/// The h2 headers of a markdown document (lines of the form `## ...`,
/// NOT `### ...` — `## x` does not start with `# ` either, so a single
/// `## ` prefix check selects the level-2 set exactly), trimmed and
/// lowercased for the contract match.
fn markdown_h2_headers(text: &str) -> Vec<String> {
    text.lines()
        .map(|l| l.trim())
        .filter(|l| l.starts_with("## "))
        .map(|l| l[3..].trim().to_lowercase())
        .collect()
}

/// The h1 title of a markdown document (the FIRST line of the form
/// `# ...` — `## x` does not match the `# ` prefix, so the same single
/// check is safe), trimmed.
fn markdown_h1(text: &str) -> Option<&str> {
    text.lines()
        .map(|l| l.trim())
        .find(|l| l.starts_with("# "))
        .map(|l| l[2..].trim())
}

/// №1074: the contract check of ONE resolved unit (docs/skill-unit-
/// contract.md). Returns the ordered missing list — `описание`,
/// `для агента` (the required sections) and `h1` (the h1 title must be
/// the skill name exactly: the host resolves by the FILE name, the
/// agent sees the H1 — a mismatch is how drift starts). The check is
/// PERMISSIVE in the MVP: the caller turns the result into report
/// fields and warnings, never into a refusal (the strict
/// `[SKILLV_CONTRACT]` form is the recorded owner-acceptance question
/// of issue #2242).
pub fn contract_missing_items(name: &str, text: &str) -> Vec<String> {
    let mut missing = Vec::new();
    let headers = markdown_h2_headers(text);
    if !headers
        .iter()
        .any(|h| SKILL_UNIT_DESC_HEADERS.contains(&h.as_str()))
    {
        missing.push("описание".to_string());
    }
    if !headers
        .iter()
        .any(|h| SKILL_UNIT_AGENT_HEADERS.contains(&h.as_str()))
    {
        missing.push("для агента".to_string());
    }
    match markdown_h1(text) {
        Some(h1) if h1 == name => {}
        _ => missing.push("h1".to_string()),
    }
    missing
}

/// The ONE shared verifier body (both lanes call this with their own
/// flat index view). Deterministic: indices and names are walked in
/// sorted order, so the report and the refusal text are stable.
pub fn skill_index_verify_dispatch(
    indices: &[VerifyIndex],
    args: &[Value],
) -> Result<Value, String> {
    let fn_name = NAME_SKILL_INDEX_VERIFY;
    if args.len() != 1 {
        return Err(format!(
            "{fn_name}() expects 1 argument (the corpus directory), got {}",
            args.len()
        ));
    }
    let corpus_dir = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{fn_name}: corpus_dir must be a String path, got {}",
                other.type_name()
            ))
        }
    };

    // The fs gate BEFORE any per-name work: the corpus dir rides the
    // same read sandbox as `read_file` (relative path, no `..`, inside
    // the base dir — the №131/№252/№455 posture). The gate is the
    // loud-form one: a path-traversal attempt is a [SANDBOX_VIOLATION],
    // a missing/unreadable dir is the honest [SKILLV_NO_CORPUS].
    let dir = match crate::builtins::io::sandbox_path(&corpus_dir) {
        Ok(p) => p,
        Err(e) => {
            if crate::builtins::io::sandbox_path_missing(&corpus_dir) {
                return Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_SKILLV_NO_CORPUS,
                    format!(
                        "{fn_name}: the corpus directory '{corpus_dir}' does not exist \
                         (create it and put the `<name>.md` files there)"
                    ),
                ));
            }
            return Err(e);
        }
    };
    if !dir.is_dir() {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_SKILLV_NO_CORPUS,
            format!("{fn_name}: the corpus path '{corpus_dir}' is not a directory"),
        ));
    }

    // Deterministic walk: indices sorted by name.
    let mut sorted: Vec<&VerifyIndex> = indices.iter().collect();
    sorted.sort_by(|a, b| a.name.cmp(&b.name));

    // The corpus file cache: one read per unique name per call.
    let mut file_cache: HashMap<String, Option<String>> = HashMap::new();
    let mut warnings: Vec<Value> = Vec::new();
    let mut checked_names: usize = 0;
    let mut missing: Vec<String> = Vec::new();
    let mut trigger_violations: Vec<String> = Vec::new();
    let mut budget_violations: Vec<String> = Vec::new();
    // №1074: the contract rows — ONE entry per RESOLVED unit (a unit
    // that failed to resolve is already the missing-file lane), in the
    // deterministic walk order.
    let mut contract_rows: Vec<Value> = Vec::new();

    for idx in &sorted {
        // The duplicate pass: one name across several tiers (or twice in
        // one tier) is a WARNING (the declaration stays executable), not
        // a refusal. Reported once per name with the tier count.
        let mut name_tiers: BTreeMap<&str, Vec<u32>> = BTreeMap::new();
        for tier in &idx.tiers {
            for s in &tier.skills {
                name_tiers.entry(s.as_str()).or_default().push(tier.level);
            }
            for (skill, triggers) in &tier.rules {
                name_tiers
                    .entry(skill.as_str())
                    .or_default()
                    .push(tier.level);
                if triggers.is_empty() {
                    trigger_violations.push(format!(
                        "{}: skill '{}' has a when_matches rule with EMPTY triggers",
                        idx.name, skill
                    ));
                }
            }
        }
        for (name, tiers) in &name_tiers {
            if tiers.len() > 1 {
                warnings.push(Value::String(format!(
                    "{}: skill '{}' appears in {} tiers ({}) — the tiers \
                     duplicate the skill",
                    idx.name,
                    name,
                    tiers.len(),
                    tiers
                        .iter()
                        .map(|t| t.to_string())
                        .collect::<Vec<_>>()
                        .join(",")
                )));
            }
        }

        // The corpus pass: every declared name must resolve to a file.
        let mut total_tokens: f64 = 0.0;
        for name in name_tiers.keys() {
            checked_names += 1;
            if !is_safe_skill_name(name) {
                return Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_SKILLV_NAME,
                    format!(
                        "{fn_name}: index '{}' declares the skill name '{}' that \
                         cannot form a safe corpus path (only alphanumeric/`_`/`-` \
                         names without path separators are allowed)",
                        idx.name, name
                    ),
                ));
            }
            let content = match file_cache.get(*name) {
                Some(c) => c.clone(),
                None => {
                    // №475/№455/№873: the corpus read rides the read_file
                    // facade — the sandbox, the file-ingest gate, the
                    // fs_gate handle and the provenance record are the
                    // EXISTING №131 lane, not a new one (a raw
                    // std::fs::read here would bypass the fs_gate
                    // ratchet and the №455 deny-list).
                    let path = format!("{corpus_dir}/{name}.md");
                    let read = match crate::builtins::io::builtin_read_file(&[Value::String(path)])
                    {
                        Ok(Value::String(text)) => Some(text),
                        Ok(_) => None,
                        Err(e) => {
                            // A sandbox/sensitive refusal stays LOUD
                            // (the №254 class — read by the ORIGIN
                            // stamp, never by the message prose): a
                            // corpus name escaping the sandbox is a
                            // program defect, never a "missing file".
                            let stamped = split_origin_stamp(&e).map(|(c, _)| c);
                            if stamped == Some(CODE_SANDBOX_VIOLATION)
                                || stamped == Some(CODE_SANDBOX_SENSITIVE_PATH)
                            {
                                return Err(e);
                            }
                            None
                        }
                    };
                    file_cache.insert((*name).to_string(), read.clone());
                    read
                }
            };
            match content {
                Some(text) => {
                    total_tokens += estimate_tokens(&text);
                    // №1074: the contract pass (docs/skill-unit-contract.md)
                    // — the required sections and the h1 identity. The
                    // permissive MVP form: the violation rides the
                    // `contract` report row AND the warnings list, never
                    // a refusal (a pre-contract corpus degrades to
                    // warnings, not to a broken program).
                    let missing_items = contract_missing_items(name, &text);
                    let row = if missing_items.is_empty() {
                        format!("{name}: ok")
                    } else {
                        warnings.push(Value::String(format!(
                            "{}: skill '{}' violates the skill-unit contract \
                             (missing: [{}])",
                            idx.name,
                            name,
                            missing_items.join(", ")
                        )));
                        format!("{name}: missing [{}]", missing_items.join(", "))
                    };
                    contract_rows.push(Value::String(row));
                }
                None => missing.push(format!("{}: '{}' (no {} .md)", idx.name, name, name)),
            }
        }

        // The budget pass (the №1 problem the declaration cannot self-check:
        // `budget: 25000 tokens` never measured anything before №1073).
        if let Some(budget) = idx.budget {
            if total_tokens > budget {
                budget_violations.push(format!(
                    "{}: the resolved corpus is ~{} tokens (chars/4 estimate) \
                     over the declared budget of {} tokens",
                    idx.name, total_tokens as u64, budget as u64
                ));
            }
        }
    }

    // The refusal order: the corpus, then the names, then the missing
    // files, then the triggers, then the budget — the most structural
    // failure class reports first.
    if !trigger_violations.is_empty() {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_SKILLV_TRIGGER,
            format!(
                "{fn_name}: {} when_matches trigger violation(s): {}",
                trigger_violations.len(),
                trigger_violations.first().cloned().unwrap_or_default()
            ),
        ));
    }
    if !missing.is_empty() {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_SKILLV_MISSING,
            format!(
                "{fn_name}: {} declared skill name(s) missing from the corpus: {}",
                missing.len(),
                missing.first().cloned().unwrap_or_default()
            ),
        ));
    }
    if !budget_violations.is_empty() {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_SKILLV_BUDGET,
            format!(
                "{fn_name}: {} budget violation(s): {}",
                budget_violations.len(),
                budget_violations.first().cloned().unwrap_or_default()
            ),
        ));
    }

    // The report: the stable six-field shape (the missing/over_budget
    // lists are part of the CONTRACT for the future permissive mode —
    // the strict №1073 form refuses instead of reporting them; №1074
    // adds `contract` — the per-resolved-unit contract rows, the
    // permissive form of docs/skill-unit-contract.md).
    let mut fields = std::collections::HashMap::new();
    fields.insert("ok".to_string(), Value::Bool(true));
    fields.insert("checked".to_string(), Value::Float(checked_names as f64));
    fields.insert("missing".to_string(), Value::List(Vec::new()));
    fields.insert("over_budget".to_string(), Value::List(Vec::new()));
    fields.insert("contract".to_string(), Value::List(contract_rows));
    fields.insert("warnings".to_string(), Value::List(warnings));
    Ok(Value::Struct {
        type_name: "SkillIndexVerifyReport".to_string(),
        fields,
    })
}
