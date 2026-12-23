//! №1142 (issue #2406, волна W-C, P1): the SARIF 2.1.0 export of the static
//! audit report — `mlog audit --format sarif`.
//!
//! The boundary (the naryad's own): EXPORT ONLY — the audit semantics do not
//! move a single bit; this module reads the public structures of
//! `crate::audit` (`AuditResult` / `AuditFinding` / `Severity`) and the №1141
//! rule-mapping registry, and emits a SARIF 2.1.0 document. `src/audit.rs` is
//! not touched.
//!
//! The rule vocabulary rides the №1141 registry (the embedded SSOT —
//! `include_str!` keeps the binary self-contained; the registry is DATA and
//! the rebuild rides the repo, the same bytes the conformance engine scans).
//! Every SARIF rule carries the norm mapping in `properties.norms` (the
//! «framework ref» strings) — the machine-readable half of the compliance
//! claim (ADR-0242 §3: an engineering claim to a norm's theme, never a legal
//! opinion).
//!
//! FAIL-CLOSED (the mutation contract of tests/sarif.rs):
//! - a finding whose `check_id` is not a registry rule refuses
//!   (`SarifExportError::UnknownRule`) — the UNMAPPED_RULE posture of the
//!   spec v0.1 §:111, never a silent export;
//! - a span BEYOND the artifact refuses (`SarifExportError::BrokenSpan`) —
//!   a line greater than the artifact's line count points nowhere.
//!
//! The line-0 honesty (the real audit semantics, discovered on the first
//! local run): the clearance path casts the span unguarded
//! (`line: v.span.start_line as usize`), and the semantic layer can leave
//! the span unpopulated — the audit's line 0 MEANS «no specific position»
//! (the naryad boundary forbids touching the audit semantics, so the
//! export carries the fact faithfully): a line-0 finding exports WITHOUT a
//! `region` — the SARIF form of «the whole artifact» — never a fabricated
//! startLine.
//!
//! The verdict mapping (the existing verdicts, no new semantics):
//!   Severity::Error   → level "error",   kind "fail"
//!   Severity::Warning → level "warning", kind "fail"
//!   Severity::Info    → level "note",    kind "review"  (the №335/№839-class
//!   audit EVENTS — legal egress with an audit trail — are review records,
//!   not failures)
//!
//! HONEST SCOPE (the naryad task 2): the audit carries NO structured fix
//! suggestions — the remediation hints ride the finding message prose
//! (e.g. the pg_connect label guidance). SARIF `fixes[]` would be an
//! INVENTION — none are emitted; the message text carries the hints
//! verbatim.

use crate::audit::{AuditResult, Severity};
use serde_json::{json, Map, Value};
use serde_yaml::Value as Yaml;
use std::collections::BTreeSet;

/// The №1141 rule-mapping registry — the embedded SSOT.
const REGISTRY_SRC: &str = include_str!("../policy/mapping/registry.yaml");

/// The repo-relative registry path (recorded in every rule's properties).
const REGISTRY_PATH: &str = "policy/mapping/registry.yaml";

pub const SARIF_VERSION: &str = "2.1.0";
pub const SARIF_SCHEMA_URI: &str = "https://json.schemastore.org/sarif-2.1.0.json";
pub const DRIVER_NAME: &str = "mlog";
pub const DRIVER_INFORMATION_URI: &str = "https://github.com/ShkodnikAI/Metalogos-";

/// The export refusal set — loud, named, fail-closed.
#[derive(Debug)]
pub enum SarifExportError {
    /// A finding names a class the №1141 registry does not carry — the
    /// UNMAPPED_RULE posture (the spec v0.1 §:111): the export refuses,
    /// it never silently emits an unmapped rule.
    UnknownRule { rule_id: String },
    /// A finding names a line beyond the artifact's line count — a span
    /// that points nowhere.
    BrokenSpan { rule_id: String, line: usize },
    /// The embedded registry did not parse or carries a malformed row —
    /// the registry is the SSOT and the export is its consumer; a drift
    /// is a loud failure, never a silent degradation.
    RegistryDesync { message: String },
}

impl std::fmt::Display for SarifExportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SarifExportError::UnknownRule { rule_id } => write!(
                f,
                "sarif export refused: UNMAPPED_RULE — the check class {rule_id:?} carries no row in {REGISTRY_PATH} (the fail-closed posture; add the row in the SAME PR as the new check_id)"
            ),
            SarifExportError::BrokenSpan { rule_id, line } => write!(
                f,
                "sarif export refused: a broken span — {rule_id:?} carries line {line}, beyond the artifact's line count"
            ),
            SarifExportError::RegistryDesync { message } => write!(
                f,
                "sarif export refused: the registry {REGISTRY_PATH} desynced — {message}"
            ),
        }
    }
}

impl std::error::Error for SarifExportError {}

/// The SARIF rule row for one registry entry: id + the descriptions + the
/// norm mapping in properties. The short description is the rationale's
/// first segment (up to the em-dash separator the registry rationales
/// carry) — deterministic material, no invention.
fn registry_rule_row(row: &Yaml) -> Result<Value, SarifExportError> {
    let rule = row
        .get("rule")
        .and_then(|v| v.as_str())
        .ok_or_else(|| SarifExportError::RegistryDesync {
            message: "a row without a `rule` key".to_string(),
        })?
        .to_string();
    let rationale = row
        .get("rationale")
        .and_then(|v| v.as_str())
        .ok_or_else(|| SarifExportError::RegistryDesync {
            message: format!("the row {rule} without a `rationale`"),
        })?
        .trim()
        .to_string();
    let short = match rationale.find(" — ") {
        Some(i) => rationale[..i].trim().to_string(),
        None => rationale.clone(),
    };
    let mut norms: Vec<Value> = Vec::new();
    if let Some(list) = row.get("norms").and_then(|v| v.as_sequence()) {
        for norm in list {
            let framework = norm
                .get("framework")
                .and_then(|v| v.as_str())
                .ok_or_else(|| SarifExportError::RegistryDesync {
                    message: format!("the row {rule} carries a norm without a framework"),
                })?;
            let r = norm.get("ref").and_then(|v| v.as_str()).ok_or_else(|| {
                SarifExportError::RegistryDesync {
                    message: format!("the row {rule} cites {framework:?} without a ref"),
                }
            })?;
            norms.push(json!(format!("{framework} {r}")));
        }
    }
    Ok(json!({
        "id": rule,
        "name": rule,
        "shortDescription": { "text": short },
        "fullDescription": { "text": rationale },
        "properties": {
            "mappingRegistry": REGISTRY_PATH,
            "norms": norms,
        },
    }))
}

/// The SARIF rule vocabulary from the №1141 registry (the fail-closed read).
pub fn registry_rules() -> Result<Vec<Value>, SarifExportError> {
    let doc: Yaml =
        serde_yaml::from_str(REGISTRY_SRC).map_err(|e| SarifExportError::RegistryDesync {
            message: format!("the registry YAML did not parse: {e}"),
        })?;
    let rows = doc
        .get("rules")
        .and_then(|v| v.as_sequence())
        .ok_or_else(|| SarifExportError::RegistryDesync {
            message: "the registry carries no top-level `rules:` sequence".to_string(),
        })?;
    let mut rules: Vec<Value> = Vec::new();
    let mut seen: BTreeSet<String> = BTreeSet::new();
    for row in rows {
        let rule_row = registry_rule_row(row)?;
        let id = rule_row["id"]
            .as_str()
            .ok_or_else(|| SarifExportError::RegistryDesync {
                message: "a rule row without a string id".to_string(),
            })?
            .to_string();
        if !seen.insert(id.clone()) {
            return Err(SarifExportError::RegistryDesync {
                message: format!("the registry rows {id} twice — a duplicate row"),
            });
        }
        rules.push(rule_row);
    }
    if rules.len() < 30 {
        return Err(SarifExportError::RegistryDesync {
            message: format!(
                "the registry fell under the №1141 floor: {} rows (only-up, ≥30)",
                rules.len()
            ),
        });
    }
    Ok(rules)
}

/// The severity → (level, kind) mapping of the existing verdicts.
fn severity_to_level_kind(severity: Severity) -> (&'static str, &'static str) {
    match severity {
        Severity::Error => ("error", "fail"),
        Severity::Warning => ("warning", "fail"),
        Severity::Info => ("note", "review"),
    }
}

/// The SARIF 2.1.0 document for one audit result. Fail-closed: an unknown
/// rule id or a span beyond the artifact refuses (the mutation contract of
/// tests/sarif.rs). A line-0 finding (the audit's «no specific position»)
/// exports WITHOUT a region — the whole-artifact form, never a fabricated
/// startLine.
pub fn audit_to_sarif(
    result: &AuditResult,
    artifact_uri: &str,
    artifact_line_count: usize,
) -> Result<Value, SarifExportError> {
    let rules = registry_rules()?;
    let ids: BTreeSet<&str> = rules.iter().filter_map(|r| r["id"].as_str()).collect();
    for finding in &result.findings {
        if !ids.contains(finding.check_id) {
            return Err(SarifExportError::UnknownRule {
                rule_id: finding.check_id.to_string(),
            });
        }
        if finding.line > artifact_line_count {
            return Err(SarifExportError::BrokenSpan {
                rule_id: finding.check_id.to_string(),
                line: finding.line,
            });
        }
    }
    let mut results: Vec<Value> = Vec::new();
    for finding in &result.findings {
        let (level, kind) = severity_to_level_kind(finding.severity);
        let mut location = Map::new();
        let mut physical = Map::new();
        let mut artifact = Map::new();
        artifact.insert("uri".to_string(), json!(artifact_uri));
        physical.insert("artifactLocation".to_string(), Value::Object(artifact));
        // The line-0 honesty: the audit's «no specific position» exports as
        // the whole-artifact form — the region stays absent, never a
        // fabricated startLine.
        if finding.line > 0 {
            physical.insert("region".to_string(), json!({ "startLine": finding.line }));
        }
        location.insert("physicalLocation".to_string(), Value::Object(physical));
        results.push(json!({
            "ruleId": finding.check_id,
            "kind": kind,
            "level": level,
            "message": { "text": finding.message },
            "locations": [ Value::Object(location) ],
        }));
    }
    let mut driver = Map::new();
    driver.insert("name".to_string(), json!(DRIVER_NAME));
    driver.insert("version".to_string(), json!(env!("CARGO_PKG_VERSION")));
    driver.insert("informationUri".to_string(), json!(DRIVER_INFORMATION_URI));
    driver.insert("rules".to_string(), Value::Array(rules));
    Ok(json!({
        "$schema": SARIF_SCHEMA_URI,
        "version": SARIF_VERSION,
        "runs": [{
            "tool": { "driver": Value::Object(driver) },
            // NO `artifacts[]` array — the SARIF 2.1.0 schema carries an
            // artifact's URI inside `location.uri`, NOT a bare `uri`
            // property (the codeql-action upload's schema validation
            // caught the first shape: «runs[0].artifacts[0] is not allowed
            // to have the additional property "uri"»). Every result
            // carries its own physicalLocation.artifactLocation.uri — the
            // optional array adds nothing and is omitted.
            "results": results,
        }],
    }))
}

/// The JSON string form (the CLI prints this; exit code semantics stay
/// with the caller — `AuditResult::exit_code()`).
pub fn audit_to_sarif_string(
    result: &AuditResult,
    artifact_uri: &str,
    artifact_line_count: usize,
) -> Result<String, SarifExportError> {
    let document = audit_to_sarif(result, artifact_uri, artifact_line_count)?;
    serde_json::to_string_pretty(&document).map_err(|e| SarifExportError::RegistryDesync {
        message: format!("the SARIF document did not serialize: {e}"),
    })
}
