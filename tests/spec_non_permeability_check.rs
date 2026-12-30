// ── tests/spec_non_permeability_check.rs ─────────────────────────────
// №1168 (issue #2480, волна W-H): the fact-checker of
// docs/spec/non-permeability.md v0.2 — each LIVE row of the spec's
// surface registry is addressed in the tree, each SLOT row (№1169,
// №1170) names its slot and does NOT claim a live anchor (a filled-in
// slot is a lie — the drift refuses loudly, the №735 form: the fact
// comes with its checker; the spec_forensic_ledger_check.rs precedent
// of №1163, the spec_policy_pack_check.rs precedent of №1158).
// №1170 (issue #2482): the last slot row flipped live in the battery's
// own landing PR — the v0.2 registry is 11 live rows, NO slot status
// is legitimate anymore (a slot row is a spec drift).
//
// Contract (ADR-0247 §2/§5, the №1168 DoD):
// - a `live` row's anchor must resolve against the live tree: the file
//   exists AND (when the anchor names a symbol) the file speaks the
//   symbol;
// - a slot row's anchor must NOT resolve yet — when the slot lands its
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
        .join("non-permeability.md");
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
        rows.len() >= 11,
        "sanity: the v0.2 registry carries 11 rows, the harness saw {} — \
         the registry shrunk (the №1168 contract)",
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
                // №1170: the W-H wave has no open slots left — the last
                // slot row (№1170) flipped live in the battery's own
                // landing PR; ANY slot status is the filled-in lie the
                // №1168 contract refuses.
                failures.push(format!(
                    "row «{}» carries the slot status {} — no open slots \
                     remain in v0.2 (the №1169 and №1170 rows flipped live \
                     in their own landing PRs; a slot row is a filled-in \
                     lie, the №1168 contract)",
                    row.claim, s
                ));
            }
            other => {
                failures.push(format!(
                    "row «{}» carries an unknown status word «{}» — the \
                     registry knows `live` only (the №1170 row flipped \
                     live in the battery's landing PR)",
                    row.claim, other
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the non-permeability spec drifted from the live tree (the №1168 fact-checker):\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn spec_carries_the_v02_revision_markers() {
    let text = spec_text();
    for needle in [
        "формат v0.2 (2026-12-30",
        "ADR-0247",
        "The audit-evidence package",
        "The surface registry",
        "tests/spec_non_permeability_check.rs",
    ] {
        assert!(
            text.contains(needle),
            "the v0.2 marker «{needle}» is missing from docs/spec/non-permeability.md"
        );
    }
    // the v0.1 literals that must survive the revision (the №1168 DoD:
    // no v0.1 fact is lost)
    assert!(
        text.contains("TAINT_GENERATOR_SPACE"),
        "the machine fact name is lost in the v0.2 revision"
    );
    assert!(
        text.contains("Not a correctness proof"),
        "the honest-limit posture literal is lost in the v0.2 revision"
    );
    assert!(
        text.contains("The legacy profile is a declared exclusion"),
        "the legacy-profile exclusion literal is lost in the v0.2 revision"
    );
    assert!(
        text.contains("№1169"),
        "the honest-limits posture (the slot naming) is lost in the v0.2 revision"
    );
}

#[test]
fn spec_anchors_point_at_real_evidence() {
    // the deep probe (the tamper-probe form): the anchors the spec
    // claims must be REAL evidence, not prose mentions — the machine
    // fact rides in the metrics SSOT, the floor rides in its gate file,
    // the property set carries its 137-case floor.
    let metrics = fs::read_to_string(repo_root().join("docs").join("metrics.md"))
        .expect("docs/metrics.md readable");
    for needle in [
        "TAINT_GENERATOR_SPACE",
        "TAINT_PROGRAMS_PER_RUN",
        "TERMINAL_STOP by CLASS",
    ] {
        assert!(
            metrics.contains(needle),
            "docs/metrics.md does not carry {needle} — the package's \
             machine-facts part quotes the SSOT, the SSOT must carry it"
        );
    }
    let gate = fs::read_to_string(
        repo_root()
            .join("scripts")
            .join("ci")
            .join("gate_042_goals.txt"),
    )
    .expect("scripts/ci/gate_042_goals.txt readable");
    assert!(
        gate.contains("goal_taint_saturation_min") && gate.contains("TAINT_SATURATION"),
        "gate_042_goals.txt does not pin the №906 TAINT_SATURATION floor \
         (the machine-read field goal_taint_saturation_min) — the floor \
         must ride its own gate file (the metrics SSOT carries the fact \
         as TAINT_GENERATOR_SPACE, the gate file pins it as TAINT_SATURATION)"
    );
    let property = fs::read_to_string(
        repo_root()
            .join("conformance")
            .join("property")
            .join("README.md"),
    )
    .expect("conformance/property/README.md readable");
    assert!(
        property.contains("137 cases"),
        "conformance/property/README.md does not carry the 137-case floor — \
         the №1096 only-up counter must ride the set README"
    );
    let attest = fs::read_to_string(repo_root().join("src").join("attest_bundle").join("mod.rs"))
        .expect("src/attest_bundle/mod.rs readable");
    assert!(
        attest.contains("pub mod jcs;") && attest.contains("fn sign_canonical("),
        "src/attest_bundle/mod.rs does not speak the JCS/sign kernel — \
         the consumed signature layer must be real"
    );
    // the positive probe (the №1169 landing): the rows 9–10 claim live —
    // the producer surfaces MUST exist in the bin (the rows and the code
    // land in the SAME change, the №1168 contract)
    let mlog = fs::read_to_string(
        repo_root()
            .join("metalogos-server")
            .join("src")
            .join("bin")
            .join("mlog.rs"),
    )
    .expect("metalogos-server/src/bin/mlog.rs readable");
    for sym in [
        "fn cmd_audit_evidence_build(",
        "fn cmd_audit_evidence_verify(",
    ] {
        assert!(
            mlog.contains(sym),
            "the registry rows 9-10 claim live but metalogos-server/src/bin/mlog.rs \
             does not define {sym} — the rows and the code land in the SAME change \
             (the №1169 contract)"
        );
    }
    // the positive probe (the №1170 landing): row 11 claims live — the
    // battery surface MUST exist (the row and the battery land in the
    // SAME change, the №1168 contract)
    let battery = repo_root().join("conformance").join("audit-evidence");
    assert!(
        battery.join("README.md").exists(),
        "the registry row 11 claims live but conformance/audit-evidence/README.md \
         does not exist — the row and the battery land in the SAME change \
         (the №1170 contract)"
    );
    for sub in ["cases", "negative"] {
        assert!(
            battery.join(sub).is_dir(),
            "conformance/audit-evidence/{sub} does not exist — the battery \
             carries its cases as DATA (the №1170 contract)"
        );
    }
    assert!(
        repo_root()
            .join("tests")
            .join("conformance_audit-evidence.rs")
            .exists(),
        "tests/conformance_audit-evidence.rs does not exist — the battery \
         row 11 claims live without its runner (the №1170 contract)"
    );
}
