#![allow(clippy::disallowed_methods)]

// ── Naryad №1141 (issue #2405, волна W-C, P1): the rule-mapping registry ──
//
// policy/mapping/registry.yaml — the engineering correspondence between the
// audit check classes (the check_id vocabulary of src/audit.rs) and the
// named external frameworks (EU AI Act / ISO/IEC 42001:2023 Annex A /
// NIST AI RMF 1.0 / OWASP LLM Top 10 2025). The decision record is
// docs/adr/0242-compliance-mapping-registry.md (Proposed); the contract is
// docs/spec/compliance-evidence.md v0.1.
//
// FAIL-CLOSED (the spec's UNMAPPED_RULE section): a rule with NO row in the
// registry consumes as UNMAPPED_RULE — NOT-COVERED, never a silent
// "compliant". The in-repo consumer of the verdict is №1145 (the SARIF →
// bundle converter, the N3 artifact — ABSENT per the spec v0.1); THIS test
// is the in-tree enforcement: a rule added to src/audit.rs without a
// registry row REDS the build with the UNMAPPED_RULE message, and a
// registry row that no longer matches the tree REDS (the desync leg).
//
// The roster scan keys on the EMISSION SITES (not on a bare upper-case
// grep — the grep also catches regex tokens, HTTP method words, severity
// words and env-var names):
//   (A) the direct `check_id: "..."` literals;
//   (B) the string literals inside the `sink_check_id` body — the SSOT the
//       VM runtime deny path and the №392 DenyEvent reasons share;
//   (C) the string literals inside the `check_consent_events` body (the
//       №335 audit events).
//
// Honest scope: the registry is DATA (no src/ change, no surface change —
// the №1135 ratchets and the №385 frozen vocabulary are untouched); the
// mapping is an engineering claim to a norm's THEME, never a legal
// conclusion (ADR-0206 §5, carried verbatim in the ADR). The floor 30 is
// the naryad's own threshold (only-up); the machine fact at the record run
// is 55 classes.

use serde_yaml::Value;
use std::collections::BTreeSet;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    std::fs::read_to_string(repo_root().join(rel))
        .unwrap_or_else(|e| panic!("the registry engine cannot read {rel}: {e}"))
}

/// The function body of `header` — from its first `{` to the matching `}`
/// (the brace-matching handles the nested `fn walk` helpers of
/// `check_consent_events`).
fn fn_body<'a>(src: &'a str, header: &str) -> &'a str {
    let sig = src
        .find(header)
        .unwrap_or_else(|| panic!("the roster scan cannot find {header}"));
    let open = src[sig..]
        .find('{')
        .map(|i| sig + i)
        .unwrap_or_else(|| panic!("{header} has no body"));
    let bytes = src.as_bytes();
    let mut depth = 0usize;
    for (k, b) in bytes[open..].iter().enumerate() {
        match b {
            b'{' => depth += 1,
            b'}' => {
                depth = depth.saturating_sub(1);
                if depth == 0 {
                    return &src[open..open + k + 1];
                }
            }
            _ => {}
        }
    }
    panic!("{header} body never closes — the scan refuses to guess")
}

fn quoted_upper(body: &str) -> impl Iterator<Item = &str> {
    // the quoted ALL-CAPS class words: "SECRET_LEAK" — 4+ chars, uppercase
    // head, uppercase/digit/underscore tail (the check vocabulary form).
    let mut out: Vec<&str> = Vec::new();
    let bytes = body.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            if j < bytes.len() {
                let word = &body[i + 1..j];
                if class_word(word) {
                    out.push(word);
                }
                i = j + 1;
                continue;
            }
        }
        i += 1;
    }
    out.into_iter()
}

/// The check-vocabulary word form: 4+ chars, an uppercase head, then
/// uppercase/digit/underscore (SECRET_LEAK; not GET, not API_KEY, not an
/// env-var name — those are not check classes).
fn class_word(word: &str) -> bool {
    if word.len() < 4 {
        return false;
    }
    let mut chars = word.chars();
    match chars.next() {
        Some(c) if c.is_ascii_uppercase() => {}
        _ => return false,
    }
    chars.all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// The LIVE audit roster — the exact emission-site scan (A + B + C).
fn audit_roster() -> BTreeSet<String> {
    let src = read("src/audit.rs");
    let mut roster = BTreeSet::new();
    // (A) the direct check_id literals
    for caps in regex_lite_check_id(&src) {
        roster.insert(caps);
    }
    // (B) the sink_check_id SSOT body — the same vocabulary the VM runtime
    // deny path and the №392 DenyEvent reasons share
    let scan = |body: &str, into: &mut BTreeSet<String>| {
        for w in quoted_upper(body) {
            into.insert(w.to_string());
        }
    };
    scan(fn_body(&src, "pub(crate) fn sink_check_id"), &mut roster);
    // (C) the consent-events body (the №335 audit events)
    scan(fn_body(&src, "fn check_consent_events"), &mut roster);
    roster
}

/// Rule A without a regex crate: the `check_id: "X"` literal sites.
fn regex_lite_check_id(src: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (idx, _) in src.match_indices("check_id") {
        let rest = &src[idx..];
        let after = rest["check_id".len()..].trim_start();
        let Some(stripped) = after.strip_prefix(':') else {
            continue;
        };
        let Some(word) = stripped.trim_start().strip_prefix('"') else {
            continue;
        };
        let Some(end) = word.find('"') else {
            continue;
        };
        let candidate = &word[..end];
        if class_word(candidate) {
            out.push(candidate.to_string());
        }
    }
    out
}

fn registry_doc() -> Value {
    serde_yaml::from_str(&read("policy/mapping/registry.yaml")).expect("registry.yaml must parse")
}

/// The verification-date form: YYYY-MM-DD with the calendar bounds —
/// the machine-checkable shape (the semantic validity stays the
/// verification discipline of ADR-0242 §3, the honest boundary).
fn is_iso_date(s: &str) -> bool {
    let b = s.as_bytes();
    if b.len() != 10 || b[4] != b'-' || b[7] != b'-' {
        return false;
    }
    if !b.iter().enumerate().all(|(i, c)| {
        if i == 4 || i == 7 {
            *c == b'-'
        } else {
            c.is_ascii_digit()
        }
    }) {
        return false;
    }
    let month: u32 = s[5..7].parse().unwrap_or(0);
    let day: u32 = s[8..10].parse().unwrap_or(0);
    (1..=12).contains(&month) && (1..=31).contains(&day)
}

#[test]
fn mapping_registry_covers_every_audit_rule() {
    let roster = audit_roster();
    assert!(
        roster.len() >= 30,
        "the audit roster fell under the №1141 floor: {roster:?} (only-up, ≥30)"
    );
    let doc = registry_doc();
    let rules = doc
        .get("rules")
        .and_then(|v| v.as_sequence())
        .unwrap_or_else(|| panic!("registry.yaml must carry a top-level `rules:` sequence"));

    let mut mapped = BTreeSet::new();
    for row in rules {
        let rule = row
            .get("rule")
            .and_then(|v| v.as_str())
            .unwrap_or_else(|| panic!("a registry row without a `rule` key"));
        assert!(
            mapped.insert(rule.to_string()),
            "the registry rows {rule} twice — a duplicate row is a desync"
        );
    }

    let unmapped: Vec<&String> = roster.iter().filter(|c| !mapped.contains(*c)).collect();
    assert!(
        unmapped.is_empty(),
        "UNMAPPED_RULE (fail-closed, the spec v0.1): the audit rules with NO row: {unmapped:?}"
    );

    let desync: Vec<&String> = mapped.iter().filter(|c| !roster.contains(*c)).collect();
    assert!(
        desync.is_empty(),
        "the registry desynced from the tree — dead rows: {desync:?}"
    );
}

#[test]
fn registry_norm_discipline() {
    let doc = registry_doc();
    let rules = doc
        .get("rules")
        .and_then(|v| v.as_sequence())
        .expect("registry.yaml must carry a top-level `rules:` sequence");

    const FRAMEWORKS: [&str; 4] = ["EU AI Act", "ISO/IEC 42001", "OWASP", "NIST"];
    for row in rules {
        let rule = row
            .get("rule")
            .and_then(|v| v.as_str())
            .expect("a registry row without a `rule` key");
        let rationale = row
            .get("rationale")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .trim();
        assert!(
            !rationale.is_empty(),
            "the row {rule} carries no rationale (ADR-0242 §2)"
        );
        let norms = row
            .get("norms")
            .and_then(|v| v.as_sequence())
            .unwrap_or_else(|| panic!("the row {rule} carries no norms[]"));
        assert!(
            !norms.is_empty(),
            "the row {rule} carries an empty norms[] — remove the row instead"
        );
        for norm in norms {
            let framework = norm
                .get("framework")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                FRAMEWORKS.contains(&framework),
                "the row {rule} cites an unknown framework {framework:?}"
            );
            let r = norm.get("ref").and_then(|v| v.as_str()).unwrap_or_default();
            assert!(
                !r.trim().is_empty(),
                "the row {rule} cites {framework:?} without a ref"
            );
            let verified = norm
                .get("verified")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            assert!(
                is_iso_date(verified),
                "the row {rule} cites {framework:?} without a verification date"
            );
            if framework == "EU AI Act" {
                let quote = norm
                    .get("quote")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .trim();
                assert!(
                    quote.len() >= 60,
                    "the row {rule} cites {r} without the VERBATIM OJ quote"
                );
            }
        }
    }
}

#[test]
fn registry_is_the_single_mapping_carrier() {
    // The registry lives in exactly one place — no per-framework copies.
    let mapping_dir = repo_root().join("policy/mapping");
    let entries = std::fs::read_dir(&mapping_dir)
        .unwrap_or_else(|e| panic!("policy/mapping must exist: {e}"));
    let yamls: Vec<_> = entries
        .flatten()
        .filter(|p| {
            p.path()
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e == "yaml")
        })
        .collect();
    assert_eq!(
        yamls.len(),
        1,
        "policy/mapping must carry exactly ONE registry carrier, found {yamls:?}"
    );
}
