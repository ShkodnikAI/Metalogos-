// ── tests/spec_refusal_policy_check.rs ─────────────────────────────
// №1174 (issue #2495, волна W-I): the fact-checker of
// docs/spec/refusal-policy.md v0.1 — each LIVE row of the spec's
// surface registry is addressed in the tree, the remaining SLOT row
// (№1177) names its slot and does NOT claim a live anchor (a filled-in
// slot is a lie — the drift refuses loudly, the №735 form: the fact
// comes with its checker; the spec_non_permeability_check.rs precedent
// the №1175 CLI slot and the №1176 battery slot flipped LIVE in
// the same changes that landed them (the №1169 precedent).
//
// Contract (ADR-0248 §2/§5, the №1174 DoD):
// - a `live` row's anchor must resolve against the live tree: the file
//   exists AND the file speaks the claim's kernel (a needle probe);
// - a slot row's anchor must NOT resolve yet — when №1177 lands
//   its code, the PR flips the row to `live` IN THE SAME CHANGE
//   (a landed anchor under a slot status is a spec drift);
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
        .join("refusal-policy.md");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read the spec {path:?}: {e}"))
}

struct RegistryRow {
    claim: String,
    anchor: String,
    status: String,
}

/// Parse §The surface registry — the markdown table rows
/// `| N | claim | `anchor` | status |`.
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
        rows.len() >= 9,
        "sanity: the v0.1 registry carries 9 rows, the harness saw {} — \
         the registry shrunk (the №1174 contract)",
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
                // the slot rows: the status must name a real slot number
                let num: String = s.chars().skip(1).collect();
                if !matches!(num.as_str(), "1177") {
                    failures.push(format!(
                        "row «{}» names an unknown slot {} (the wave slot is 1177)",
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
                         landing PR (the №1174 contract)",
                        row.claim, s, row.anchor
                    ));
                }
            }
            other => {
                failures.push(format!(
                    "row «{}» carries an unknown status word «{}» — the \
                     registry knows `live` and the №1177 slot only",
                    row.claim, other
                ));
            }
        }
    }
    assert!(
        failures.is_empty(),
        "the refusal-policy spec drifted from the live tree (the №1174 fact-checker):\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn spec_carries_the_v01_revision_markers() {
    let text = spec_text();
    for needle in [
        "формат v0.1 (2026-12-31",
        "ADR-0248",
        "The fail-closed table",
        "The surface registry",
        "tests/spec_refusal_policy_check.rs",
    ] {
        assert!(
            text.contains(needle),
            "the v0.1 marker «{needle}» is missing from docs/spec/refusal-policy.md"
        );
    }
    // the literals that must survive every revision (the №1174 DoD:
    // no v0.1 fact is lost)
    assert!(
        text.contains("SINK_CLEARANCE") && text.contains("SECRET_EGRESS_NETWORK"),
        "the frozen-vocabulary example words are lost in the revision"
    );
    assert!(
        text.contains("the frozen 14"),
        "the frozen-vocabulary posture is lost in the revision"
    );
    assert!(
        text.contains("not IO"),
        "the honest-limit posture (the algebra is not IO) is lost in the revision"
    );
    assert!(
        text.contains("Publication is not adoption"),
        "the honest-limit posture (publication is not adoption) is lost in the revision"
    );
    assert!(
        text.contains("№1175"),
        "the slot naming is lost in the revision"
    );
}

#[test]
fn spec_anchors_point_at_real_evidence() {
    // the deep probe (the tamper-probe form): the anchors the spec
    // claims must be REAL evidence, not prose mentions — the algebra
    // kernel speaks the frozen vocabulary and the lattice ops, the
    // consumer speaks the aggregate discipline, the Action carries the
    // №856 form, the topic-7 record carries the norms, the gate file
    // pins the floor, the laws file pins the 14×14 table.
    let kernel = fs::read_to_string(repo_root().join("src").join("refusal_algebra.rs"))
        .expect("src/refusal_algebra.rs readable");
    assert!(
        kernel.contains("pub const DENY_REASONS") && kernel.contains("pub fn join("),
        "src/refusal_algebra.rs does not speak the algebra kernel — the format \
         consumes it, it must be real"
    );
    assert!(
        kernel.contains("SINK_CLEARANCE") && kernel.contains("SECRET_EGRESS_NETWORK"),
        "src/refusal_algebra.rs does not carry the frozen vocabulary words"
    );
    let consumer = fs::read_to_string(repo_root().join("refusal-wasm").join("consume.mjs"))
        .expect("refusal-wasm/consume.mjs readable");
    assert!(
        consumer.contains("runPolicy") && consumer.contains("loadFacade"),
        "refusal-wasm/consume.mjs does not speak the consumer contract"
    );
    assert!(
        consumer.contains("the ALGEBRA's join"),
        "the aggregate-code discipline (the algebra's own join, never a local \
         ranking) is lost from consume.mjs"
    );
    let action = fs::read_to_string(repo_root().join("action.yml")).expect("action.yml readable");
    assert!(
        action.contains("policy-check") && action.contains("expect_code"),
        "action.yml does not speak the №856 policy form"
    );
    let topic7 = fs::read_to_string(
        repo_root()
            .join("docs")
            .join("spec")
            .join("refusal-algebra.md"),
    )
    .expect("docs/spec/refusal-algebra.md readable");
    assert!(
        topic7.contains("S-RA-001") && topic7.contains("S-RA-002"),
        "docs/spec/refusal-algebra.md does not carry the topic-7 norms"
    );
    let gate = fs::read_to_string(
        repo_root()
            .join("scripts")
            .join("ci")
            .join("gate_035_goals.txt"),
    )
    .expect("scripts/ci/gate_035_goals.txt readable");
    assert!(
        gate.contains("goal_sema_external_owner"),
        "gate_035_goals.txt does not pin the №857 SEMA_EXTERNAL floor"
    );
    let laws = fs::read_to_string(
        repo_root()
            .join("tests")
            .join("naryad_854_refusal_algebra.rs"),
    )
    .expect("tests/naryad_854_refusal_algebra.rs readable");
    assert!(
        laws.contains("the_chain_lattice_laws_hold_over_the_full_table"),
        "tests/naryad_854_refusal_algebra.rs does not pin the 14×14 lattice laws"
    );
    // the №1176 battery slot flipped live — the POSITIVE probe: the set
    // carries the only-up floor fact string and the driver (the №1169
    // flip precedent).
    let battery = fs::read_to_string(
        repo_root()
            .join("conformance")
            .join("refusal-policy")
            .join("README.md"),
    )
    .expect("conformance/refusal-policy/README.md readable");
    assert!(
        battery.contains("v1 — **22 cases**") && battery.contains("12 positive/boundary"),
        "conformance/refusal-policy/README.md does not carry the only-up floor fact string"
    );
    assert!(
        repo_root()
            .join("conformance")
            .join("refusal-policy")
            .join("wasm_driver.mjs")
            .exists(),
        "the battery driver wasm_driver.mjs is missing — the cross-consumer oracle cannot run"
    );
    // the №1175 CLI surface flipped live — the POSITIVE probe: the
    // canonical-report evaluator must exist in the binary (the №1169
    // flip precedent).
    let mlog = fs::read_to_string(
        repo_root()
            .join("metalogos-server")
            .join("src")
            .join("bin")
            .join("mlog.rs"),
    )
    .expect("metalogos-server/src/bin/mlog.rs readable");
    assert!(
        mlog.contains("fn cmd_sema_policy(") && mlog.contains("sema_policy_eval"),
        "the spec claims the CLI evaluator live, but metalogos-server/src/bin/\
         mlog.rs does not speak the cmd_sema_policy/sema_policy_eval surfaces \
         — the №1175 landing must carry them"
    );
    assert!(
        mlog.contains("refusal-policy-v1"),
        "the CLI report does not carry the canonical format marker — the \
         cross-consumer byte-identity oracle of №1176/№1178 needs it"
    );
    assert!(
        !consumer.contains("validatePolicyV1"),
        "refusal-wasm/consume.mjs already defines the v1 pre-check while the \
         registry still carries the №1177 slot — flip the row to live in the \
         landing PR (the №1174 contract)"
    );
}
