// ── tests/spec_forensic_ledger_check.rs ──────────────────────────────
// №1163 (issue #2469, волна W-G): the fact-checker of
// docs/spec/forensic-ledger.md v0.2 — each LIVE row of the spec's
// surface registry is addressed in code, each SLOT row (№1164) names
// its slot and does NOT claim a live anchor (a filled-in slot is a
// lie — the drift refuses loudly, the №735 form: the fact comes with
// its checker; the spec_policy_pack_check.rs precedent of №1158).
//
// Contract (ADR-0246 §2/§5, the №1163 DoD):
// - a `live` row's anchor must resolve against the live tree: the file
//   exists AND (when the anchor names a symbol) the file speaks the
//   symbol;
// - a slot row's anchor must NOT resolve yet — when №1164 lands its
//   code, the PR flips the row to `live` IN THE SAME CHANGE (a landed
//   anchor under a slot status is a spec drift);
// - an unknown status word is a loud failure (no third state).
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn spec_text() -> String {
    let path = repo_root()
        .join("docs")
        .join("spec")
        .join("forensic-ledger.md");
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
        rows.len() >= 10,
        "sanity: the v0.2 registry carries 10 rows, the harness saw {} — \
         the registry shrunk (the №1163 contract)",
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
        // appear literally in the source — the file speaks `fn method`;
        // a generic item carries the lifetime/typeparam list before the
        // paren — `fn verify_replay<'a>(` — so BOTH openers count)
        let sym = sym.rsplit("::").next().unwrap_or(&sym);
        let plain = content.contains(&format!("fn {sym}("));
        let generic = content.contains(&format!("fn {sym}<"));
        if !plain && !generic {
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
                if !matches!(num.as_str(), "1164") {
                    failures.push(format!(
                        "row «{}» names an unknown slot {} (the wave slot is 1164)",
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
                         landing PR (the №1163 contract)",
                        row.claim, s, row.anchor
                    ));
                }
            }
            other => {
                failures.push(format!(
                    "row «{}» carries an unknown status word «{}» — the \
                     registry knows `live` and the №1164 slot only",
                    row.claim, other
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the forensic-ledger spec drifted from the live tree (the №1163 fact-checker):\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn spec_carries_the_v02_revision_markers() {
    let text = spec_text();
    for needle in [
        "формат v0.2 (2026-12-30",
        "ADR-0246",
        "The surface registry",
        "The incident-report format",
        "tests/spec_forensic_ledger_check.rs",
    ] {
        assert!(
            text.contains(needle),
            "the v0.2 marker «{needle}» is missing from docs/spec/forensic-ledger.md"
        );
    }
    // the v0.1 literals that must survive the revision (the №1163 DoD:
    // no v0.1 fact is lost)
    assert!(
        text.contains("REPLAY_MATCH"),
        "the machine fact name is lost in the v0.2 revision"
    );
    assert!(
        text.contains("tamper-EVIDENT, not tamper-proof"),
        "the tamper-EVIDENT posture literal is lost in the v0.2 revision"
    );
    assert!(
        text.contains("№1164"),
        "the honest-limits posture (the slot naming) is lost in the v0.2 revision"
    );
}

#[test]
fn spec_anchors_point_at_real_kernel_api() {
    // the deep probe (the tamper-probe form): the anchors the spec
    // claims must be REAL definitions, not prose mentions — the kernel
    // files must define the exact items the registry pins.
    let ledger = fs::read_to_string(repo_root().join("src").join("ledger.rs"))
        .expect("src/ledger.rs readable");
    for needle in [
        "pub fn append_record(",
        "pub fn export_jsonl(",
        "pub fn export_intoto(",
        "pub fn snapshot(",
        "pub fn verify_records(",
    ] {
        assert!(
            ledger.contains(needle),
            "src/ledger.rs does not define {needle} — the spec's \
             live claims must name the real kernel API"
        );
    }
    let trace = fs::read_to_string(repo_root().join("src").join("decision_trace.rs"))
        .expect("src/decision_trace.rs readable");
    for needle in [
        "pub fn canonical_trace_digest(",
        "pub fn verify_replay<",
        "pub fn replay_gate<",
    ] {
        assert!(
            trace.contains(needle),
            "src/decision_trace.rs does not define {needle} — the spec's \
             live claims must name the real kernel API"
        );
    }
}
