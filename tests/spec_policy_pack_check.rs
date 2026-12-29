// ── tests/spec_policy_pack_check.rs ──────────────────────────────────
// №1158 (issue #2455, волна W-F, task A.3): the fact-checker of
// docs/spec/policy-pack.md v0.2 — each LIVE row of the spec's surface
// registry is addressed in code, each SLOT row (№1159/№1160/№1161)
// names its slot and does NOT claim a live anchor (a filled-in slot is
// a lie — the drift refuses loudly, the №735 form: the fact comes with
// its checker).
//
// Contract (ADR-0245 §2/§5, the №1158 DoD):
// - a `live` row's anchor must resolve against the live tree: the file
//   exists AND (when the anchor names a symbol) the file speaks the
//   symbol;
// - a slot row's anchor must NOT resolve yet — when №1159/№1160/№1161
//   lands its code, the PR flips the row to `live` IN THE SAME CHANGE
//   (a landed anchor under a slot status is a spec drift);
// - an unknown status word is a loud failure (no third state).
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn spec_text() -> String {
    let path = repo_root().join("docs").join("spec").join("policy-pack.md");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read the spec {:?}: {}", path, e))
}

struct RegistryRow {
    claim: String,
    anchor: String,
    status: String,
}

/// Parse §The surface registry — the markdown table rows
/// `| N | claim | \`anchor\` | status |`.
fn parse_registry(text: &str) -> Vec<RegistryRow> {
    let mut rows = Vec::new();
    let mut in_registry = false;
    for line in text.lines() {
        if line.starts_with("## The surface registry") {
            in_registry = true;
            continue;
        }
        if in_registry && line.starts_with("## ") {
            break; // the next section — the registry ended
        }
        if !in_registry {
            continue;
        }
        let cols: Vec<&str> = line.split('|').map(str::trim).collect();
        // split("|") on `| a | b | c | d |` yields ["", "a", "b", "c", "d", ""]
        if cols.len() < 6 {
            continue; // the header / separator rows
        }
        if cols[1] == "#" || cols[1].chars().all(|c| c == '-' || c == ':') {
            continue;
        }
        let claim = cols[2].to_string();
        let anchor = cols[3].trim_matches('`').to_string();
        let status = cols[4].to_string();
        assert!(
            !claim.is_empty() && !anchor.is_empty() && !status.is_empty(),
            "the registry row is incomplete: {line}"
        );
        rows.push(RegistryRow {
            claim,
            anchor,
            status,
        });
    }
    assert!(
        rows.len() >= 13,
        "sanity: the v0.2 registry carries 13 rows, the harness saw {} — \
         the registry shrunk (the №1158 contract)",
        rows.len()
    );
    rows
}

/// `path::symbol` → (path, Some(symbol)); `path` → (path, None).
fn split_anchor(anchor: &str) -> (PathBuf, Option<String>) {
    match anchor.split_once("::") {
        Some((p, s)) => (repo_root().join(p), Some(s.to_string())),
        None => (repo_root().join(anchor), None),
    }
}

fn anchor_resolves(anchor: &str) -> Result<(), String> {
    let (path, symbol) = split_anchor(anchor);
    let content = fs::read_to_string(&path)
        .map_err(|e| format!("the anchor file {anchor} is not readable: {e}"))?;
    if let Some(sym) = symbol {
        // the anchor's LAST segment is the function the claim addresses
        // (the qualified path form `file.rs::Type::method` does not
        // appear literally in the source — the file speaks `fn method`)
        let sym = sym.rsplit("::").next().unwrap_or(&sym);
        if !content.contains(&format!("fn {sym}(")) {
            return Err(format!(
                "the anchor {anchor} names a function the file does not define"
            ));
        }
    }
    Ok(())
}

#[test]
fn spec_surface_registry_matches_the_live_tree() {
    let rows = parse_registry(&spec_text());
    let mut failures = Vec::new();
    for row in &rows {
        match row.status.as_str() {
            "live" => {
                if let Err(e) = anchor_resolves(&row.anchor) {
                    failures.push(format!("row «{}» claims live but {}", row.claim, e));
                }
            }
            s if s.starts_with("№") => {
                // the slot rows: the status must name a real slot number
                let num: String = s.chars().skip(1).collect();
                if !matches!(num.as_str(), "1159" | "1160" | "1161") {
                    failures.push(format!(
                        "row «{}» names an unknown slot {} (the wave slots are 1159/1160/1161)",
                        row.claim, s
                    ));
                    continue;
                }
                // and the anchor must NOT resolve yet — a landed anchor
                // under a slot status means the PR forgot to flip the row
                if anchor_resolves(&row.anchor).is_ok() {
                    failures.push(format!(
                        "row «{}» still carries the slot {} while the anchor \
                         {} already resolves — flip the row to live in the \
                         landing PR (the №1158 contract)",
                        row.claim, s, row.anchor
                    ));
                }
            }
            other => {
                failures.push(format!(
                    "row «{}» carries an unknown status word «{}» — the \
                     registry knows `live` and the №1159/№1160/№1161 slots \
                     only",
                    row.claim, other
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the policy-pack spec drifted from the live tree (the №1158 fact-checker):\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn spec_carries_the_v02_revision_markers() {
    let text = spec_text();
    for needle in [
        "формат v0.2 (2026-12-29",
        "ADR-0245",
        "The surface registry",
        "The plan-word adaptation table",
        "tests/spec_policy_pack_check.rs",
    ] {
        assert!(
            text.contains(needle),
            "the v0.2 marker «{needle}» is missing from docs/spec/policy-pack.md"
        );
    }
    // the v0.1 literal that must survive the revision (the №1158 DoD:
    // no v0.1 fact is lost)
    assert!(
        text.contains("deny > limit > allow"),
        "the strictest-wins precedence literal is lost in the v0.2 revision"
    );
    assert!(
        text.contains("JURISDICTION_MATRIX"),
        "the machine fact name is lost in the v0.2 revision"
    );
    assert!(
        text.contains("ABSENT") || text.contains("№1159"),
        "the honest-limits posture (the slot naming) is lost in the v0.2 revision"
    );
}

#[test]
fn spec_anchors_point_at_real_kernel_api() {
    // the deep probe (the tamper-probe form): the anchors the spec
    // claims must be REAL definitions, not prose mentions — the kernel
    // file must define the exact items the registry pins.
    let jur = fs::read_to_string(repo_root().join("src").join("jurisdiction.rs"))
        .expect("src/jurisdiction.rs readable");
    for needle in [
        "pub fn new(",
        "pub fn issue(",
        "pub fn canonical_rule_digest(",
        "pub fn effect_of(",
        "pub fn jurisdiction_verdict(",
        "pub fn compile_jurisdiction_policy(",
        "pub fn seed_matrix(",
    ] {
        assert!(
            jur.contains(needle),
            "src/jurisdiction.rs does not define {needle} — the spec's \
             live claims must name the real kernel API"
        );
    }
}
