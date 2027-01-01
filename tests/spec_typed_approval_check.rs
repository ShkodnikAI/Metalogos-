// ── tests/spec_typed_approval_check.rs ─────────────────────────────
// №1181 (issue #2517, волна W-J): the fact-checker of
// docs/spec/typed-approval.md v0.2 — every LIVE row of the spec's
// surface registry must resolve against the live tree, every ABSENT
// slot row must NOT resolve yet (the №735 form: the fact comes with
// its checker; the tests/spec_refusal_policy_check.rs precedent).
//
// Contract (ADR-0249 §4, the №1181 DoD):
// - every live row's anchor must resolve against the live tree: the
//   file exists AND the file speaks the claim's kernel (a needle
//   probe);
// - a slot row (№1182 the revoke seam / №1183 the battery v0.2 /
//   №1184 the drill) must NOT resolve yet — a slot that resolves
//   before its landing PR is a drift; a landing PR flips its row and
//   trims SLOT_WHITELIST in the same change (the №1169 form);
// - the v0.2 markers and the v0.1 honest-limit literals must survive
//   every revision (no v0.1 fact is lost).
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
        .join("typed-approval.md");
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
        "sanity: the v0.2 registry carries 9 rows, the harness saw {} — \
         the registry shrunk (the №1181 contract)",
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
        let sym = sym.rsplit("::").next().unwrap_or(&sym);
        let rust_plain = content.contains(&format!("fn {sym}("));
        let rust_generic = content.contains(&format!("fn {sym}<"));
        if !rust_plain && !rust_generic {
            return Err(format!(
                "the anchor {anchor} names a function the file does not define"
            ));
        }
    }
    Ok(())
}

// The №1182/№1183/№1184 landing PRs flipped their rows live — the v0.2
// registry is CLOSED (the №1174 closed-form): every row must resolve
// live, a slot status in any row is a loud failure.

#[test]
fn spec_surface_registry_matches_the_live_tree() {
    let rows = parse_registry(&spec_text());
    let mut failures = Vec::new();
    for row in &rows {
        if row.status == "live" {
            if let Err(e) = anchor_resolves(&row.anchor) {
                failures.push(format!("row «{}» claims live but {}", row.claim, e));
            }
        } else {
            failures.push(format!(
                "row «{}» carries the status «{}» — the v0.2 registry is CLOSED \
                 (all rows live since the №1184 flip); a slot or unknown status \
                 is a drift",
                row.claim, row.status
            ));
        }
    }
    assert!(
        failures.is_empty(),
        "the typed-approval spec drifted from the live tree (the №1181 fact-checker):\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn the_closed_registry_surfaces_resolve() {
    // the №1184 flip closed the registry — the POSITIVE probes stand:
    // the drill job is wired blocking in ci.yml (the row 9 anchor).
    let ci = fs::read_to_string(repo_root().join(".github").join("workflows").join("ci.yml"))
        .expect("ci.yml readable");
    assert!(
        ci.contains("  approval-surface-drill:")
            && ci.contains("name: approval-surface-drill (blocking)"),
        "the spec claims the blocking drill live, but ci.yml does not wire the \
         approval-surface-drill job — the №1184 landing must carry it"
    );
}

#[test]
fn spec_carries_the_v02_revision_markers() {
    let text = spec_text();
    for needle in [
        "формат v0.2 (2027-01-01",
        "ADR-0249",
        "The revocation ritual",
        "The surface registry",
        "tests/spec_typed_approval_check.rs",
        "mlog revoke <target>",
        "the remedy pair",
        "mlog revoke carrier:",
        "the №1184 flip closed the v0.2 registry",
    ] {
        assert!(
            text.contains(needle),
            "the v0.2 marker «{needle}» is missing from docs/spec/typed-approval.md"
        );
    }
    // the literals that must survive every revision (the №1181 DoD:
    // no v0.1 fact is lost — the honest limits are carried verbatim)
    assert!(
        text.contains("IRREVERSIBLE_NO_GRANT"),
        "the frozen class is lost in the revision"
    );
    assert!(
        text.contains("mlog approve"),
        "the issuance remedy is lost in the revision"
    );
    assert!(
        text.contains("The actor is a STRING"),
        "the honest limit (the actor is a STRING, not a human) is lost in the revision"
    );
    assert!(
        text.contains("The trust anchor is the host"),
        "the honest limit (the trust anchor is the host) is lost in the revision"
    );
    assert!(
        text.contains("No WebAuthn"),
        "the honest limit (no WebAuthn) is lost in the revision"
    );
    assert!(
        text.contains("actor_verified"),
        "the marking mechanic is lost in the revision"
    );
    assert!(
        text.contains("HUMAN_OVERSIGHT"),
        "the closed roster is lost in the revision"
    );
}

#[test]
fn spec_anchors_point_at_real_evidence() {
    // the deep probe (the tamper-probe form): the anchors the spec
    // claims must be REAL evidence, not prose mentions.
    let approval = fs::read_to_string(repo_root().join("src").join("approval.rs"))
        .expect("src/approval.rs readable");
    assert!(
        approval.contains("pub struct TypedApproval")
            && approval.contains("pub fn authorize_overseen_call(")
            && approval.contains("fn verified_store_load(")
            && approval.contains("pub fn mandate_issue_verified("),
        "src/approval.rs does not speak the typed-approval carrier — the spec \
         consumes it, it must be real"
    );
    assert!(
        approval.contains("IRREVERSIBLE_NO_GRANT"),
        "src/approval.rs does not carry the frozen class"
    );
    let mlog = fs::read_to_string(
        repo_root()
            .join("metalogos-server")
            .join("src")
            .join("bin")
            .join("mlog.rs"),
    )
    .expect("metalogos-server/src/bin/mlog.rs readable");
    assert!(
        mlog.contains("fn cmd_approve(") && mlog.contains("mandate_issue_verified"),
        "the spec claims the host issuance ritual live, but mlog.rs does not \
         speak the cmd_approve surface — the №957 landing must carry it"
    );
    // the №1182 revoke ritual flipped live — the POSITIVE probe: the
    // CLI companion + the library seam exist (the №1169 flip form).
    assert!(
        mlog.contains("fn cmd_revoke(") && mlog.contains("mandate_revoke_verified"),
        "the spec claims the host revocation ritual live, but mlog.rs does not \
         speak the cmd_revoke/mandate_revoke_verified surfaces — the №1182 \
         landing must carry them"
    );
    assert!(
        approval.contains("pub fn mandate_revoke_verified(")
            && approval.contains("pub struct MandateRevokeReport")
            && approval.contains("mlog revoke carrier:"),
        "the spec claims the revoke seam + the remedy pair live, but \
         src/approval.rs does not speak them — the №1182 landing must carry them"
    );
    let gate = fs::read_to_string(
        repo_root()
            .join("scripts")
            .join("ci")
            .join("gate_036_goals.txt"),
    )
    .expect("scripts/ci/gate_036_goals.txt readable");
    assert!(
        gate.contains("goal_approval_coverage_bp 10000"),
        "gate_036_goals.txt does not pin the №862 APPROVAL_COVERAGE floor"
    );
    // the №1183 battery slot flipped live — the POSITIVE probe: the
    // set carries the only-up floor fact string v2 (28 cases) (the
    // №1169 flip precedent).
    let battery = fs::read_to_string(
        repo_root()
            .join("conformance")
            .join("approval")
            .join("README.md"),
    )
    .expect("conformance/approval/README.md readable");
    assert!(
        battery.contains("v2 — **28 cases**") && battery.contains("19 positive/boundary"),
        "conformance/approval/README.md does not carry the only-up floor fact string (v2 — 28 cases)"
    );
    let mutation = fs::read_to_string(repo_root().join("scripts").join("mutation_verify_957.sh"))
        .expect("scripts/mutation_verify_957.sh readable");
    assert!(
        mutation.contains("M1") && mutation.contains("M2"),
        "scripts/mutation_verify_957.sh does not carry the M1/M2 mutation pair"
    );
    let e2e = fs::read_to_string(
        repo_root()
            .join("metalogos-server")
            .join("tests")
            .join("naryad_957_cli_approve.rs"),
    )
    .expect("metalogos-server/tests/naryad_957_cli_approve.rs readable");
    assert!(
        e2e.contains("approve") && e2e.contains("METALOGOS_MANDATE_STORE"),
        "the REAL binary e2e does not speak the issuance ritual + the store override"
    );
    let adr = fs::read_to_string(
        repo_root()
            .join("docs")
            .join("adr")
            .join("0249-verifiable-mandate-revocation.md"),
    )
    .expect("docs/adr/0249-verifiable-mandate-revocation.md readable");
    assert!(
        adr.contains("Host-Side Lifecycle Ritual")
            && adr.contains("Permanence and idempotence")
            && adr.contains("mlog revoke <target>"),
        "ADR-0249 does not carry the revocation contract this spec versions"
    );
}
