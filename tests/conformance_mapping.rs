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
// The roster scan is the WHOLE-FILE emission scan: every quoted class-word
// form in src/audit.rs minus the documented EXCUSED set. The whole-file
// form covers every emission shape — the direct `check_id: "X"` literals,
// the `let check_id = match … => "X"` arms, the `sink_check_id` SSOT body,
// the consent-event sites — the №961 red-team pass of 2026-12-23 (bypass
// p00: 8 live match-arm classes invisible to the literal-only scan) is
// closed by this widening; the EXCUSED set is the only escape and every
// entry names its reason (growing it is a decision, not an accident).
//
// Honest scope: the registry is DATA (no src/ change, no surface change —
// the №1135 ratchets and the №385 frozen vocabulary are untouched); the
// mapping is an engineering claim to a norm's THEME, never a legal
// conclusion (ADR-0206 §5, carried verbatim in the ADR). The floor 30 is
// the naryad's own threshold (only-up); the machine fact at the record run
// is 63 classes.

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

fn quoted_upper(body: &str) -> impl Iterator<Item = &str> {
    // the quoted ALL-CAPS class-word spans: 4+ chars, uppercase head,
    // uppercase/digit/underscore tail (the check vocabulary form).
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

/// The non-class vocabulary of audit.rs the whole-file scan would
/// otherwise catch. Every entry names its reason — growing this set is a
/// decision, not an accident (the fail-closed posture).
const EXCUSED: &[&str] = &[
    // the secret-detection dictionary words and key-prefix tokens (the
    // SECRETS / HARDCODED_SECRET lane material, not check classes):
    "AKIA",
    "ASIA",
    "API_KEY",
    "SECRET_KEY",
    "AUTH_TOKEN",
    "TOKEN",
    // the HTTP method words of the route-surface checks:
    "POST",
    "PUT",
    "DELETE",
    // the severity render words:
    "ERROR",
    "WARN",
    "INFO",
    // the Telegram parse_mode literal:
    "HTML",
    // the environment/configuration vocabulary:
    "METALOGOS_TAINT_DEPTH",
    "METALOGOS_TAINT_STRICT",
    // the secret-fixture marker constant (the canary corpus word):
    "EXAMPLE",
];

/// The LIVE audit roster — the whole-file emission scan minus EXCUSED.
fn audit_roster() -> BTreeSet<String> {
    let src = read("src/audit.rs");
    let mut roster = BTreeSet::new();
    for w in quoted_upper(&src) {
        if !EXCUSED.contains(&w) {
            roster.insert(w.to_string());
        }
    }
    roster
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
                    quote.chars().count() >= 60,
                    "the row {rule} cites {r} without the VERBATIM OJ quote"
                );
            }
        }
    }
}

#[test]
fn registry_is_the_single_mapping_carrier() {
    // The registry lives in exactly one place — no per-framework copies.
    // The №961 red-team bypasses p08b/p08c: .yml and .YAML siblings are
    // carriers too — the count is extension-case-insensitive.
    let mapping_dir = repo_root().join("policy/mapping");
    let entries = std::fs::read_dir(&mapping_dir)
        .unwrap_or_else(|e| panic!("policy/mapping must exist: {e}"));
    let yamls: Vec<_> = entries
        .flatten()
        .filter(|p| {
            p.path()
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("yaml") || e.eq_ignore_ascii_case("yml"))
        })
        .collect();
    assert_eq!(
        yamls.len(),
        1,
        "policy/mapping must carry exactly ONE registry carrier, found {yamls:?}"
    );
}
