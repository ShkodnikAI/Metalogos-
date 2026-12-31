// ── tests/spec_refusal_policy_check.rs ─────────────────────────────
// №1174 (issue #2495, волна W-I): the fact-checker of
// docs/spec/refusal-policy.md v0.1 — every row of the spec's surface
// registry is LIVE (the №1177 flip closed the v0.1 registry — every
// promised surface landed: the №1175 CLI, the №1176 battery, the №1177
// Action validation; the №1169 flip precedent) and must resolve
// against the live tree (the №735 form: the fact comes with its
// checker; the spec_non_permeability_check.rs precedent).
//
// Contract (ADR-0248 §2/§5, the №1174 DoD):
// - every row's anchor must resolve against the live tree: the file
//   exists AND the file speaks the claim's kernel (a needle probe);
// - a slot status in any row is a loud failure (no open slots remain
//   in v0.1 — a slot that outlived its landing is a drift);
// - the №1177 vocabulary mirror (consume.mjs DENY_REASONS) is pinned
//   verbatim against the Rust SSOT (src/refusal_algebra.rs) — a JS
//   mirror drift refuses (no new codes, ADR-0204 §6).
#![allow(clippy::disallowed_methods)]

use metalogos::refusal_algebra::DENY_REASONS;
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
        // (Rust `fn sym(`/`fn sym<` or JS `function sym(` — the №1177
        // validatePolicyV1 anchor lives in a .mjs file)
        let sym = sym.rsplit("::").next().unwrap_or(&sym);
        let rust_plain = content.contains(&format!("fn {sym}("));
        let rust_generic = content.contains(&format!("fn {sym}<"));
        let js_function = content.contains(&format!("function {sym}("));
        if !rust_plain && !rust_generic && !js_function {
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
            other => {
                failures.push(format!(
                    "row «{}» carries the status «{}» — the v0.1 registry \
                     is CLOSED (all rows live since the №1177 flip); a slot \
                     or unknown status is a drift",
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
        battery.contains("v2 — **24 cases**") && battery.contains("12 positive/boundary"),
        "conformance/refusal-policy/README.md does not carry the only-up floor fact string (v2 — 24 cases)"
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
    // the №1177 Action-validation slot flipped live — the POSITIVE
    // probe: the ONE validation point exists in the consumer module
    // (the №1169 flip precedent).
    assert!(
        consumer.contains("validatePolicyV1") && consumer.contains("DENY_REASONS"),
        "the spec claims the Action's v1 pre-evaluation validation live, but \
         refusal-wasm/consume.mjs does not speak the validatePolicyV1/DENY_REASONS \
         surfaces — the №1177 landing must carry them"
    );
}

#[test]
fn js_vocabulary_mirror_matches_the_rust_ssot() {
    // №1177: the JS mirror of the frozen 14-word vocabulary (№392) in
    // refusal-wasm/consume.mjs must equal the Rust SSOT
    // (src/refusal_algebra.rs::DENY_REASONS) VERBATIM — same words, same
    // order (= the severity rank). A mirror drift refuses (the fail-closed
    // table validates against the frozen set; no new codes, ADR-0204 §6).
    let consumer = fs::read_to_string(repo_root().join("refusal-wasm").join("consume.mjs"))
        .expect("refusal-wasm/consume.mjs readable");
    let block = consumer
        .split("export const DENY_REASONS = [")
        .nth(1)
        .expect("consume.mjs carries the DENY_REASONS export")
        .split("];")
        .next()
        .expect("the DENY_REASONS array is closed")
        .to_string();
    let js_words: Vec<String> = block
        .split(',')
        .map(|w| {
            w.trim()
                .trim_matches(char::is_whitespace)
                .trim_matches(|c| c == '\'' || c == '"')
                .to_string()
        })
        .filter(|w| !w.is_empty())
        .collect();
    assert_eq!(
        js_words,
        DENY_REASONS,
        "the JS DENY_REASONS mirror drifted from the Rust SSOT (№392 — the frozen 14, the order IS the severity rank)"
    );
}
