#![allow(clippy::disallowed_methods)]

// ── Naryad №1142 (issue #2406, волна W-C, P1): the SARIF 2.1.0 export ──
//
// The contract battery of `src/audit_export.rs` + `mlog audit --format
// sarif`. The export is EXPORT-ONLY (zero audit semantics change — the
// naryad's own boundary): the battery validates the OUTPUT DOCUMENT
// structure (the built-in minimal SARIF 2.1.0 check + the JSON parsing)
// and the fail-closed mutation contract. The audit rides the REAL public
// entry (`audit_program`) over a REAL leak-corpus fixture — the corpus is
// the SSOT, the fixture's expected class is pinned by its `.error` file.
//
// The battery:
//   1. sarif_document_shape — the corpus fixture audits → exports → the
//      document parses as JSON; version/schema/driver pinned; rules[] ride
//      the №1141 registry (the 63-row floor, only-up); every result's
//      ruleId ∈ rules[]; every region line ≥ 1; the level/kind mapping of
//      the existing verdicts; the №1141 norm mapping in properties.norms.
//   2. sarif_registry_rules_fail_closed — the rule vocabulary is the
//      registry's (63 rows at the record run, the ≥30 floor).
//   3. sarif_mutation_unknown_rule_refuses — a finding naming a class the
//      registry does not carry refuses (UNMAPPED_RULE, the spec v0.1
//      §:111) — never a silent export.
//   4. sarif_mutation_broken_span_refuses — a span beyond the artifact's
//      line count refuses.
//   5. sarif_line0_exports_whole_artifact_form — the audit's «no specific
//      position» (the real clearance-path semantics) exports without a
//      region, never a fabricated startLine.
//   6. sarif_no_structured_fixes_honest_scope — the audit carries NO
//      structured fix suggestions (the hints ride the message prose) —
//      no fixes[] anywhere (the naryad task 2 boundary: none are invented).
//
// Honest scope: the battery needs no network and no GitHub — the
// code-scanning upload proof rides the PR description (the №1142 task 4).

use metalogos::audit::{AuditFinding, AuditResult, Severity};
use metalogos::audit_export::{audit_to_sarif, registry_rules, SARIF_SCHEMA_URI, SARIF_VERSION};
use serde_json::Value;
use std::collections::BTreeSet;

/// The REAL leak-corpus fixture (the .error file pins the expected class:
/// SECRET_LEAK — an env secret escapes to the public stdout via print).
const FIXTURE: &str = include_str!("../examples/leak/n01_secret_print.mlog");

fn probe_finding(check_id: &'static str, line: usize, severity: Severity) -> AuditFinding {
    AuditFinding {
        severity,
        check_id,
        line,
        message: format!("probe: {check_id} at line {line}"),
    }
}

#[test]
fn sarif_document_shape() {
    let result = metalogos::audit_program(FIXTURE).expect("the corpus fixture audits");
    assert!(
        !result.findings.is_empty(),
        "the corpus fixture must carry findings (the .error pin)"
    );

    let artifact_lines = FIXTURE.lines().count();
    let document = audit_to_sarif(
        &result,
        "examples/leak/n01_secret_print.mlog",
        artifact_lines,
    )
    .expect("the export");
    assert_eq!(document["version"], SARIF_VERSION);
    assert_eq!(document["$schema"], SARIF_SCHEMA_URI);

    let runs = document["runs"].as_array().expect("runs[]");
    assert_eq!(runs.len(), 1, "one run per audit");
    // The SARIF 2.1.0 schema shape (the codeql-action upload's own schema
    // validation caught the first shape): runs[0] carries NO `artifacts[]`
    // array — an artifact's URI rides
    // results[].locations[].physicalLocation.artifactLocation.uri, never a
    // bare `uri` property on the artifact object.
    assert!(
        runs[0].get("artifacts").is_none(),
        "no bare-uri artifacts[] — the schema rejects it (the consumer's own validation)"
    );
    let driver = &runs[0]["tool"]["driver"];
    assert_eq!(driver["name"], "mlog");
    assert_eq!(driver["version"], env!("CARGO_PKG_VERSION"));

    let rules = driver["rules"].as_array().expect("rules[]");
    assert!(
        rules.len() >= 63,
        "the rules[] ride the №1141 registry — 63 rows at the record run (only-up), got {}",
        rules.len()
    );
    let ids: BTreeSet<&str> = rules.iter().filter_map(|r| r["id"].as_str()).collect();

    let results = runs[0]["results"].as_array().expect("results[]");
    assert!(
        !results.is_empty(),
        "the fixture's findings ride the export"
    );
    for res in results {
        let rule_id = res["ruleId"].as_str().expect("ruleId");
        assert!(
            ids.contains(rule_id),
            "the result ruleId {rule_id} must be in rules[] (the fail-closed contract)"
        );
        let physical = &res["locations"][0]["physicalLocation"];
        if physical.get("region").is_some() {
            let line = physical["region"]["startLine"].as_u64().expect("startLine");
            assert!(line >= 1, "a region line is never zero");
            assert!(
                (line as usize) <= artifact_lines,
                "a region line never points beyond the artifact"
            );
        } else {
            // The line-0 honesty: the audit's «no specific position» exports
            // as the whole-artifact form — no region, never a fabricated
            // startLine.
            assert!(res["level"] == "note" || res["level"] == "error" || res["level"] == "warning");
        }
        let level = res["level"].as_str().expect("level");
        assert!(
            matches!(level, "error" | "warning" | "note"),
            "the level mapping of the existing verdicts, got {level}"
        );
        let kind = res["kind"].as_str().expect("kind");
        assert!(
            matches!(kind, "fail" | "review"),
            "the kind mapping (fail for Error/Warning, review for Info), got {kind}"
        );
        assert!(
            res["message"]["text"].as_str().is_some(),
            "the message text rides verbatim"
        );
    }

    // The corpus pin: SECRET_LEAK rides the export at the fixture's line.
    assert!(
        results
            .iter()
            .any(|r| r["ruleId"] == "SECRET_LEAK" && r["level"] == "error" && r["kind"] == "fail"),
        "the .error-pinned class exports as an error/fail result"
    );

    // The line-0 honesty (the real audit semantics): if the clearance path
    // emitted a no-position finding, it rides WITHOUT a region.
    let regionless: Vec<&Value> = results
        .iter()
        .filter(|r| {
            r["locations"][0]["physicalLocation"]
                .get("region")
                .is_none()
        })
        .collect();
    for res in regionless {
        assert_eq!(
            res["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
            "examples/leak/n01_secret_print.mlog",
            "a regionless result still names its artifact"
        );
    }

    // The №1141 norm mapping rides the properties (the machine-readable
    // half of the compliance claim, ADR-0242 §3).
    let leak_rule = rules
        .iter()
        .find(|r| r["id"] == "SECRET_LEAK")
        .expect("the SECRET_LEAK row");
    let norms = leak_rule["properties"]["norms"]
        .as_array()
        .expect("norms[]");
    assert!(!norms.is_empty(), "the SECRET_LEAK row carries its norms");
    assert!(
        norms
            .iter()
            .any(|n| n.as_str().unwrap_or("").starts_with("OWASP")),
        "the OWASP citation rides the properties"
    );
    assert!(
        norms
            .iter()
            .any(|n| n.as_str().unwrap_or("").starts_with("EU AI Act")),
        "the EU AI Act citation rides the properties"
    );
    assert_eq!(
        leak_rule["properties"]["mappingRegistry"], "policy/mapping/registry.yaml",
        "the registry pointer rides the properties"
    );

    // The string form parses back (the CLI prints this exact shape).
    let text = metalogos::audit_export::audit_to_sarif_string(
        &result,
        "examples/leak/n01_secret_print.mlog",
        FIXTURE.lines().count(),
    )
    .expect("the string form");
    let parsed: Value = serde_json::from_str(&text).expect("valid JSON");
    assert_eq!(parsed["version"], SARIF_VERSION);
    assert_eq!(
        parsed["runs"][0]["results"].as_array().unwrap().len(),
        results.len()
    );
}

#[test]
fn sarif_registry_rules_fail_closed() {
    let rules = registry_rules().expect("the embedded registry parses");
    assert!(
        rules.len() >= 63,
        "the rule vocabulary = the №1141 registry (63 rows at the record run, only-up)"
    );
    for rule in &rules {
        assert!(rule["id"].as_str().is_some(), "every rule carries an id");
        assert!(
            rule["shortDescription"]["text"].as_str().is_some(),
            "every rule carries a short description"
        );
        assert!(
            rule["fullDescription"]["text"].as_str().is_some(),
            "every rule carries the rationale"
        );
        assert!(
            rule["properties"]["norms"].as_array().is_some(),
            "every rule carries the norms[] properties"
        );
    }
}

#[test]
fn sarif_mutation_unknown_rule_refuses() {
    // The mutation contract: a finding naming a class the registry does
    // not carry → the export refuses (UNMAPPED_RULE — never a silent
    // export of an unmapped rule).
    let result = AuditResult {
        findings: vec![probe_finding("NOT_A_REAL_CLASS", 3, Severity::Error)],
    };
    match audit_to_sarif(&result, "probe.mlog", 6) {
        Err(metalogos::audit_export::SarifExportError::UnknownRule { rule_id }) => {
            assert_eq!(rule_id, "NOT_A_REAL_CLASS");
        }
        other => panic!("the unknown rule must refuse, got {other:?}"),
    }
}

#[test]
fn sarif_mutation_broken_span_refuses() {
    // The mutation contract: a span BEYOND the artifact's line count →
    // the export refuses (a line pointing past the file is not a span).
    let result = AuditResult {
        findings: vec![probe_finding("SECRET_LEAK", 10_000, Severity::Error)],
    };
    match audit_to_sarif(&result, "probe.mlog", 6) {
        Err(metalogos::audit_export::SarifExportError::BrokenSpan { rule_id, line }) => {
            assert_eq!(rule_id, "SECRET_LEAK");
            assert_eq!(line, 10_000);
        }
        other => panic!("the broken span must refuse, got {other:?}"),
    }
}

#[test]
fn sarif_line0_exports_whole_artifact_form() {
    // The line-0 honesty pin: the audit's «no specific position» (the
    // unguarded span cast on the clearance path — the real semantics the
    // first local run surfaced) exports WITHOUT a region — the
    // whole-artifact SARIF form, never a fabricated startLine.
    let result = AuditResult {
        findings: vec![probe_finding("SECRET_LEAK", 0, Severity::Error)],
    };
    let document = audit_to_sarif(&result, "probe.mlog", 6).expect("the line-0 export");
    let res = &document["runs"][0]["results"][0];
    assert!(
        res["locations"][0]["physicalLocation"]
            .get("region")
            .is_none(),
        "a line-0 finding carries no fabricated region"
    );
    assert_eq!(
        res["locations"][0]["physicalLocation"]["artifactLocation"]["uri"],
        "probe.mlog"
    );
}

#[test]
fn sarif_no_structured_fixes_honest_scope() {
    // The honest-scope pin (the naryad task 2): the audit carries NO
    // structured fix suggestions — the remediation hints ride the finding
    // message prose. SARIF fixes[] would be an invention — none are
    // emitted, over a REAL audit run.
    let result = metalogos::audit_program(FIXTURE).expect("the corpus fixture audits");
    assert!(!result.findings.is_empty());
    let document =
        audit_to_sarif(&result, "probe.mlog", FIXTURE.lines().count()).expect("the export");
    let text = serde_json::to_string(&document).expect("serialize");
    assert!(
        !text.contains("\"fixes\""),
        "no fixes[] — the audit carries no structured suggestions (the honest scope)"
    );
    assert!(
        !text.contains("\"partialFingerprints\""),
        "no invented fingerprints — the export carries only the audit's own facts"
    );
}
