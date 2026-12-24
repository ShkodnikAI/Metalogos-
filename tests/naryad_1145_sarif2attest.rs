#![allow(clippy::disallowed_methods)]

// ── Naryad №1145 (issue #2409, волна W-C — C1e, P2): the SARIF → bundle
// converter, cross-implementation ────────────────────────────────────────
//
// tools/sarif2attest/sarif2attest.py is AUTONOMOUS (Python stdlib, no
// Rust, no mlog) — the third party's converter for a repo without the
// toolchain. THIS battery is the proof that the autonomous form is
// faithful: the PYTHON-produced package is consumed by the RUST kernel:
//
//   1. the converter runs (python3, the subprocess — the same way the
//      Action runs it);
//   2. the produced package's digest re-hashes through the RUST
//      `package_digest_of` (the PYTHON digest == the RUST digest — the
//      canonical_row serialization replicated byte-for-byte);
//   3. every row re-derives through the RUST `verify_row_digests` (the
//      tamper trap works over the foreign-produced rows);
//   4. the FULL chain: the converter's package → `bundle_payload` → the
//      ed25519 signature (№1143's form — the signing is the separate act
//      the converter deliberately omits) → `assemble_bundle` →
//      `verify_bundle` PASS;
//   5. the mapping discipline: the mapped result rides its rule id, the
//      unmapped result rides `claim=UNMAPPED_RULE` (the spec §UNMAPPED_
//      RULE — NOT-COVERED, never silent);
//   6. the failure modes: a SARIF naming a missing artifact file refuses
//      loudly (exit 1 — never a silently-empty bundle, ADR-0206 §2.5);
//      a non-2.1.0 version refuses.
//
// The UNSIGNED output is BY DESIGN (the naryad's own boundary): the
// converter does not sign — the signature rides №1143's separate act,
// which this battery executes end-to-end over the converter's package.

use metalogos::attest_bundle::{
    assemble_bundle, bundle_payload, sign_canonical_with_seed, verify_bundle,
};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::path::PathBuf;

const CONVERTER: &str = "tools/sarif2attest/sarif2attest.py";

/// The SARIF fixture: the №1142 export shape — one MAPPED result (the
/// rule carries properties.norms) and one UNMAPPED (no norms), over two
/// artifact files that exist in the fixture tree.
fn fixture_sarif() -> Value {
    serde_json::json!({
        "version": "2.1.0",
        "runs": [{
            "tool": {"driver": {
                "name": "mlog",
                "rules": [
                    {"id": "SECRET_LEAK", "properties": {"norms": [
                        "OWASP LLM02:2025 Sensitive Information Disclosure",
                        "EU AI Act Art. 15(5)"
                    ]}},
                    {"id": "SQL_DYNAMIC", "properties": {"norms": [
                        "ISO/IEC 42001 A.6.2.4 AI system verification and validation"
                    ]}},
                ],
            }},
            "results": [
                {
                    "ruleId": "SECRET_LEAK",
                    "level": "error",
                    "kind": "fail",
                    "message": {"text": "probe: the env secret escapes to the public stdout"},
                    "locations": [{"physicalLocation": {
                        "artifactLocation": {"uri": "src/leaky.mlog"},
                        "region": {"startLine": 4}
                    }}]
                },
                {
                    "ruleId": "TOTALLY_UNKNOWN_CLASS",
                    "level": "warning",
                    "kind": "fail",
                    "message": {"text": "probe: a rule the registry does not map"},
                    "locations": [{"physicalLocation": {
                        "artifactLocation": {"uri": "src/leaky.mlog"},
                        "region": {"startLine": 5}
                    }}]
                }
            ]
        }]
    })
}

struct TempFixture {
    root: PathBuf,
}

impl TempFixture {
    fn new() -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("n1145-{nanos}"));
        std::fs::create_dir_all(root.join("src")).expect("the tempdir creates");
        std::fs::write(
            root.join("src/leaky.mlog"),
            "// the audited artifact\npattern P() -> String {\n  let x = 1\n  return x\n}\n",
        )
        .expect("the artifact writes");
        Self { root }
    }
}

impl Drop for TempFixture {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

fn run_converter(args: &[&str], cwd: &std::path::Path) -> Result<String, String> {
    // The converter lives in the REPO (the manifest dir); the CWD is the
    // fixture tree (the --source-root resolution).
    let converter = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(CONVERTER);
    let out = std::process::Command::new("python3")
        .arg(converter)
        .args(args)
        .current_dir(cwd)
        .output()
        .map_err(|e| format!("python3 unavailable: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

#[test]
fn sarif2attest_cross_implementation_chain() {
    // The python3 gate: the ubuntu blocking jobs already depend on it
    // (docs-metrics); a runner without python3 is the loud refusal, not
    // a silent skip (the docs_consistency precedent).
    let fixture = TempFixture::new();
    let sarif_path = fixture.root.join("report.sarif");
    std::fs::write(
        &sarif_path,
        serde_json::to_string_pretty(&fixture_sarif()).expect("the fixture serializes"),
    )
    .expect("the SARIF writes");

    // (1) the converter runs — AUTONOMOUS, no mlog involved.
    let bundle_path = fixture.root.join("bundle.json");
    let stdout = run_converter(
        &[
            "report.sarif",
            "--out",
            "bundle.json",
            "--source-root",
            ".",
            "--issued-at",
            "1700000000",
            "--ttl-days",
            "30",
        ],
        &fixture.root,
    )
    .expect("the converter runs");
    assert!(
        stdout.contains("bundle built (UNSIGNED)"),
        "the unsigned marking prints"
    );

    // (2) the PYTHON package digest re-hashes through the RUST kernel.
    let document_text = std::fs::read_to_string(&bundle_path).expect("the bundle writes");
    let document: Value = serde_json::from_str(&document_text).expect("the bundle parses");
    let package_text = document["package"]["text"]
        .as_str()
        .expect("the package text rides");
    let stated = document["package"]["package_digest"]
        .as_str()
        .expect("the digest rides");
    let recomputed = metalogos::compliance_pack::package_digest_of(package_text)
        .expect("the foreign-produced package re-hashes in the RUST kernel");
    assert_eq!(
        recomputed, stated,
        "the PYTHON digest == the RUST digest (the canonical_row serialization replicated byte-for-byte)"
    );

    // (3) every row re-derives through the RUST tamper trap.
    let checked = metalogos::compliance_pack::verify_row_digests(package_text)
        .expect("the foreign rows re-derive");
    assert_eq!(checked, 2, "both converter rows re-derive");

    // (5) the mapping discipline: the mapped result rides its rule id,
    // the unmapped result rides the spec's verdict word.
    assert!(
        package_text.contains("claim=SECRET_LEAK"),
        "the mapped result rides its rule id as the claim"
    );
    assert!(
        package_text.contains("claim=UNMAPPED_RULE"),
        "the unmapped result rides claim=UNMAPPED_RULE — NOT-COVERED, never silent"
    );
    assert!(document["note"]
        .as_str()
        .unwrap_or("")
        .contains("UNSIGNED CONVERTER OUTPUT"));
    assert!(
        document.get("signature").is_none(),
        "the converter does not sign (the №1143 boundary)"
    );

    // (4) the FULL chain: the converter's package → the kernel build →
    // the signature → the verify PASS (the signing is the separate act —
    // the converter deliberately omits it).
    let declaration = document["declaration"]["digest"]
        .as_str()
        .expect("the declaration digest");
    let declaration_text = std::fs::read_to_string(bundle_path.with_file_name("declaration.md"))
        .expect("the declaration writes");
    let declaration_digest = hex::encode(Sha256::digest(declaration_text.as_bytes()));
    assert_eq!(
        declaration, declaration_digest,
        "the declaration digest pins the file"
    );
    let parts =
        bundle_payload(package_text, &declaration_text).expect("the foreign package builds");
    let (public_key_hex, signature_hex) = sign_canonical_with_seed(&parts.canonical, &[7u8; 32]);
    let timestamp = serde_json::json!({"mode": "unsigned"});
    let signed = assemble_bundle(&parts.payload, &public_key_hex, &signature_hex, &timestamp)
        .expect("the signed form assembles");
    // The verification moment INSIDE the converter's declared window
    // (issued 1_700_000_000 + the default 30-day ttl): the freshness is
    // the consumer's comparison against their own date (the spec §3).
    let verdict =
        verify_bundle(&signed, None, None, 1_700_864_000).expect("the full chain verifies");
    assert_eq!(verdict.rows_total, 2);
    assert_eq!(verdict.rows_covered_at, 2);
}

#[test]
fn sarif2attest_failure_modes_are_loud() {
    let fixture = TempFixture::new();
    let mut sarif = fixture_sarif();

    // F1: the artifact file does not exist → the loud refusal (exit 1),
    // never a silently-empty bundle (ADR-0206 §2.5).
    sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"]["artifactLocation"]["uri"] =
        serde_json::json!("src/MISSING.mlog");
    let sarif_path = fixture.root.join("report.sarif");
    std::fs::write(
        &sarif_path,
        serde_json::to_string_pretty(&sarif).expect("serializes"),
    )
    .expect("writes");
    let error = run_converter(
        &["report.sarif", "--out", "bundle.json", "--source-root", "."],
        &fixture.root,
    )
    .expect_err("the missing artifact refuses");
    assert!(
        error.contains("does not exist") || error.contains("cannot see"),
        "the refusal names the unseen bytes: {error}"
    );
    assert!(
        !fixture.root.join("bundle.json").exists(),
        "no bundle lands on a refusal"
    );

    // F2: a non-2.1.0 version refuses.
    let mut sarif2 = fixture_sarif();
    sarif2["version"] = serde_json::json!("2.0.0");
    std::fs::write(
        &sarif_path,
        serde_json::to_string_pretty(&sarif2).expect("serializes"),
    )
    .expect("writes");
    let error = run_converter(
        &["report.sarif", "--out", "bundle.json", "--source-root", "."],
        &fixture.root,
    )
    .expect_err("the non-2.1.0 version refuses");
    assert!(
        error.contains("2.1.0"),
        "the refusal names the version: {error}"
    );
}
