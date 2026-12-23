#![allow(clippy::disallowed_methods)]

// ── Naryad №1141 (the W-C wave «Комплаенс-вертикаль C1», P1,
// [process][security]): the rule-mapping registry — the audit rules onto
// the external norms (docs/spec/compliance-evidence.md, the rule-mapping
// registry section and the UNMAPPED_RULE section; ADR-0242) ───────────────
//
// The done-when, pinned here:
//   - policy/mapping/audit-rules.yaml parses and is well-formed: every
//     row names a rule that EXISTS in src/audit.rs (the check_id literal
//     universe); a dangling row is a desync — a RED test;
//   - every mapping entry names a DECLARED norm and resolves to a
//     canonical basis quote with the verification date (fail-closed — a
//     citation without a quote refuses);
//   - the registry covers the WHOLE audit.rs check_id universe (the
//     two-way enumeration) and holds the >=30-rules threshold of the
//     naryad, the count computed as fact from the tree;
//   - the rendered mapping report is byte-identical to the checked-in
//     policy/mapping/audit-mapping-report.txt (the №868 determinism form);
//   - the fail-closed negative control: a rule dropped from a synthetic
//     registry consumes as UNMAPPED_RULE — the NOT-COVERED verdict, never
//     a silent pass (the UNMAPPED_RULE section of the spec).
//
// REGENERATION (the №863 ride form — «the map follows the fact»): when
// the src/audit.rs check_id universe changes, the report is re-rendered
// in the SAME PR:
//   METALOGOS_GEN_MAPPING=1 cargo test --test naryad_1141_mapping_registry
// then commit the refreshed policy/mapping/audit-mapping-report.txt.

use serde_yaml::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

const AUDIT_RS: &str = "src/audit.rs";
const REGISTRY_YAML: &str = "policy/mapping/audit-rules.yaml";
const REPORT_TXT: &str = "policy/mapping/audit-mapping-report.txt";
const GEN_ENV: &str = "METALOGOS_GEN_MAPPING";
/// The naryad №1141 threshold — «>=30 rules», computed as fact from the
/// tree, never carried from the plan's stale counter.
const MIN_RULES: usize = 30;

fn repo_path(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)
}

/// The rule universe: every `check_id: "NAME"` literal in src/audit.rs.
fn tree_check_ids() -> BTreeSet<String> {
    let src = fs::read_to_string(repo_path(AUDIT_RS))
        .expect("src/audit.rs must exist — the rule universe source");
    let re = regex::Regex::new(r#"check_id:\s*"([A-Z0-9_]+)""#).unwrap();
    re.captures_iter(&src)
        .map(|c| c[1].to_string())
        .collect::<BTreeSet<String>>()
}

fn load_registry() -> Value {
    let text = fs::read_to_string(repo_path(REGISTRY_YAML))
        .expect("policy/mapping/audit-rules.yaml must exist");
    serde_yaml::from_str(&text).expect("the registry must parse as YAML")
}

fn mapping_of(row: &Value) -> Vec<(String, String)> {
    row.get("mapping")
        .expect("every registry row carries a mapping")
        .as_sequence()
        .expect("the mapping must be a YAML sequence")
        .iter()
        .map(|e| {
            let norm = e
                .get("norm")
                .and_then(|v| v.as_str())
                .expect("the entry norm must be a string")
                .to_string();
            let item = e
                .get("item")
                .and_then(|v| v.as_str())
                .expect("the entry item must be a string")
                .to_string();
            (norm, item)
        })
        .collect()
}

/// The fail-closed well-formedness of the registry: norms declared, every
/// citation resolving to a canonical quote with the verification date.
fn validate_registry(reg: &Value, tree: &BTreeSet<String>) {
    let norms = reg
        .get("norms")
        .and_then(|v| v.as_mapping())
        .expect("the norms catalog must be a non-empty mapping");
    assert!(!norms.is_empty(), "the norms catalog must be non-empty");
    let date_re = regex::Regex::new(r"^\d{4}-\d{2}-\d{2}$").unwrap();
    let rule_name_re = regex::Regex::new(r"^[A-Z0-9_]+$").unwrap();
    for (nid, n) in norms {
        let nid = nid
            .as_str()
            .expect("the norm id must be a string")
            .to_string();
        assert!(n.get("name").and_then(|v| v.as_str()).is_some(), "norm {nid}: the name is missing");
        assert!(n.get("source").and_then(|v| v.as_str()).is_some(), "norm {nid}: the source is missing");
        let kind = n
            .get("quote_kind")
            .and_then(|v| v.as_str())
            .expect("norm {nid}: quote_kind must be a string");
        assert!(
            kind == "verbatim" || kind == "area-name",
            "norm {nid}: quote_kind must be verbatim or area-name, got {kind}"
        );
        let items = n
            .get("items")
            .and_then(|v| v.as_mapping())
            .unwrap_or_else(|| panic!("norm {nid}: the items catalog is missing"));
        assert!(
            !items.is_empty(),
            "norm {nid}: the items catalog must be non-empty"
        );
        for (item, it) in items {
            let item = item.as_str().expect("the item key must be a string");
            assert!(
                it.get("quote").and_then(|v| v.as_str()).is_some_and(|q| !q.is_empty()),
                "norm {nid} item {item}: the canonical quote is missing (fail-closed)"
            );
            let verified = it
                .get("verified")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| panic!("norm {nid} item {item}: the verified date is missing"));
            assert!(
                date_re.is_match(verified),
                "norm {nid} item {item}: the verified date must be YYYY-MM-DD, got {verified}"
            );
        }
    }
    // the rows: no dangling references, no duplicates, well-formed entries
    let rows = reg
        .get("rules")
        .and_then(|v| v.as_sequence())
        .expect("the rules must be a YAML sequence");
    assert!(!rows.is_empty(), "the registry must carry at least one row");
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for row in rows {
        let rule = row
            .get("rule")
            .and_then(|v| v.as_str())
            .expect("the row rule must be a string")
            .to_string();
        assert!(
            rule_name_re.is_match(&rule),
            "the rule name is malformed: {rule}"
        );
        assert!(
            tree.contains(&rule),
            "DANGLING registry row {rule} — a desync with src/audit.rs (red)"
        );
        *seen.entry(rule).or_insert(0) += 1;
        let entries = mapping_of(row);
        assert!(
            !entries.is_empty(),
            "the row must carry at least one mapping entry"
        );
        for (norm, item) in &entries {
            let items = norms
                .get(&Value::String(norm.clone()))
                .and_then(|n| n.get("items"))
                .and_then(|v| v.as_mapping())
                .unwrap_or_else(|| panic!("{rule}: the unknown norm {norm}"));
            assert!(
                items.contains_key(&Value::String(item.clone())),
                "{rule}: norm {norm} has no canonical quote for {item} (fail-closed)"
            );
        }
    }
    let dupes: Vec<String> = seen
        .iter()
        .filter(|(_, c)| **c > 1)
        .map(|(r, _)| r.clone())
        .collect();
    assert!(
        dupes.is_empty(),
        "duplicate registry rows: {dupes:?} (one rule — one row)"
    );
    // the full two-way coverage: every tree rule carries a row
    let missing: Vec<String> = tree
        .iter()
        .filter(|r| !seen.contains_key(*r))
        .cloned()
        .collect();
    assert!(
        missing.is_empty(),
        "the UNMAPPED audit rules (the fail-closed set, spec :111): {missing:?} — add the rows in the SAME PR, never leave a silent gap"
    );
    assert!(
        seen.len() >= MIN_RULES,
        "the >={} threshold: the registry holds {} rules (the fact, not the plan's stale counter)",
        MIN_RULES,
        seen.len()
    );
}

/// The deterministic report renderer — the exact bytes of the checked-in
/// artifact (the №868 determinism form applied to the mapping).
fn render_report(reg: &Value, tree: &BTreeSet<String>) -> String {
    let mut rows: BTreeMap<String, Vec<String>> = BTreeMap::new();
    if let Some(list) = reg.get("rules").and_then(|v| v.as_sequence()) {
        for row in list {
            let rule = row
                .get("rule")
                .and_then(|v| v.as_str())
                .expect("the row rule must be a string")
                .to_string();
            let mut refs: Vec<String> = mapping_of(row)
                .into_iter()
                .map(|(norm, item)| format!("{norm}:{item}"))
                .collect();
            refs.sort();
            rows.insert(rule, refs);
        }
    }
    let mapped: Vec<&String> = tree.iter().filter(|r| rows.contains_key(*r)).collect();
    let unmapped: Vec<&String> = tree.iter().filter(|r| !rows.contains_key(*r)).collect();
    let mut lines = vec![
        "# METALOGOS audit-mapping report v1 (naryad №1141, the W-C wave)".to_string(),
        "# rule universe: src/audit.rs check_id literals x policy/mapping/audit-rules.yaml rows".to_string(),
        "# MAPPED = the rule carries at least one registry row; UNMAPPED_RULE = no row — the fail-closed NOT-COVERED verdict (docs/spec/compliance-evidence.md, the UNMAPPED_RULE section)".to_string(),
        format!("rules_total: {}", tree.len()),
        format!("mapped: {}", mapped.len()),
        format!("unmapped: {}", unmapped.len()),
    ];
    for rule in tree {
        match rows.get(rule) {
            Some(refs) => lines.push(format!("MAPPED {rule} | {}", refs.join(" | "))),
            None => lines.push(format!("UNMAPPED_RULE {rule}")),
        }
    }
    let mut out = lines.join("\n");
    out.push('\n');
    out
}

#[test]
fn naryad_1141_registry_conformance() {
    let tree = tree_check_ids();
    assert!(
        tree.len() >= MIN_RULES,
        "the audit.rs check_id universe itself must hold the >={} threshold; got {}",
        MIN_RULES,
        tree.len()
    );
    let reg = load_registry();
    validate_registry(&reg, &tree);
}

#[test]
fn naryad_1141_report_byte_identity() {
    let tree = tree_check_ids();
    let reg = load_registry();
    validate_registry(&reg, &tree);
    let rendered = render_report(&reg, &tree);
    let path = repo_path(REPORT_TXT);
    if std::env::var(GEN_ENV).is_ok_and(|v| v == "1") {
        fs::write(&path, &rendered)
            .expect("the report must be writable in the regeneration mode");
        eprintln!("regenerated {REPORT_TXT} ({} bytes) — commit it in the SAME PR", rendered.len());
        return;
    }
    let checked_in = fs::read_to_string(&path)
        .expect("the checked-in report must exist — the honest-gap artifact");
    assert_eq!(
        rendered, checked_in,
        "the mapping report drifted from the registry/tree — re-render in the SAME PR ({GEN_ENV}=1 cargo test --test naryad_1141_mapping_registry)"
    );
}

#[test]
fn naryad_1141_unmapped_rule_fail_closed() {
    // The negative control: a synthetic registry that DROPS one row renders
    // the UNMAPPED_RULE verdict for that rule — the fail-closed NOT-COVERED
    // contract of the spec, never a silent pass.
    let tree = tree_check_ids();
    let mut reg = load_registry();
    let rules = reg
        .get_mut("rules")
        .and_then(|v| v.as_sequence_mut())
        .expect("the rules must be a mutable YAML sequence");
    assert!(rules.len() > 1, "the synthetic drop needs a non-trivial registry");
    let dropped_row = rules.remove(0);
    let dropped = dropped_row
        .get("rule")
        .and_then(|v| v.as_str())
        .expect("the dropped row rule must be a string")
        .to_string();
    let rendered = render_report(&reg, &tree);
    assert!(
        rendered.contains(&format!("UNMAPPED_RULE {dropped}\n")),
        "the dropped rule {dropped} must consume as UNMAPPED_RULE (the spec :111 verdict)"
    );
    assert!(
        !rendered.contains(&format!("MAPPED {dropped} |")),
        "the dropped rule {dropped} must NOT render as MAPPED in the synthetic registry"
    );
    assert!(
        rendered.contains("unmapped: 1"),
        "the synthetic registry must report exactly one unmapped rule"
    );
}
