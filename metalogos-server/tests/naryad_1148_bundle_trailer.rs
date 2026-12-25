#![allow(clippy::disallowed_methods)]

// ── Naryad №1148 (issue #2421, волна W-D — D2, P1, [std][security]) ────
//
// The CODE label channel of the artifact-provenance three-channels spec
// (v0.2, ADR-0243 §2): the CLI-generated artifact carries the trailer
// block. The carrier is the `mlog attest bundle build` companion
// `<out>.provenance.txt` — the digest-pinned surfaces (the bundle JSON,
// the declaration.md) are byte-untouched; the companion is additive and
// deterministic (the two-run byte-identity here mirrors the №1144 job's
// bundle form).
//
// The vocabulary pinned: AI-Generated-By (always), AI-Policy — the
// evidence package digest, AI-Attestation — the signed bundle digest;
// AI-Model/AI-Provider/AI-Grant absent (the caller carries none — the
// closed-vocabulary posture, an unknown field is NOT invented).

use std::path::{Path, PathBuf};
use std::process::Command;

const KEY: &str = "1122334455667788112233445566778811223344556677881122334455667788";

fn mlog() -> PathBuf {
    PathBuf::from(env!("CARGO_BIN_EXE_mlog"))
}

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crate has a parent")
        .to_path_buf()
}

fn run_build(out: &Path) {
    let package = repo_root().join("docs/compliance/attestation-map-v1.txt");
    let output = Command::new(mlog())
        .env("METALOGOS_ATTEST_KEY", KEY)
        .args([
            "attest",
            "bundle",
            "build",
            package.to_string_lossy().as_ref(),
            "--out",
            out.to_string_lossy().as_ref(),
        ])
        .output()
        .expect("the mlog binary runs");
    assert!(
        output.status.success(),
        "the bundle build must pass: {}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn the_bundle_build_writes_the_deterministic_trailer_companion() {
    let dir = std::env::temp_dir().join(format!(
        "n1148-trailer-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::create_dir_all(&dir).expect("the temp dir");

    let out_a = dir.join("bundle-a.json");
    let out_b = dir.join("bundle-b.json");
    run_build(&out_a);
    run_build(&out_b);

    // The bundle itself is untouched by the companion (the digest-pinned
    // surface; the two-run byte-identity of №1144 stays the bundle only).
    let bundle_a = std::fs::read(&out_a).expect("bundle-a exists");
    let bundle_b = std::fs::read(&out_b).expect("bundle-b exists");
    assert_eq!(bundle_a, bundle_b, "the bundle stays deterministic");
    assert!(!bundle_a.is_empty());

    // The companion: the closed vocabulary over the REAL facts.
    let trailer_path = dir.join("bundle-a.json.provenance.txt");
    let trailer = std::fs::read_to_string(&trailer_path)
        .expect("the trailer companion is written next to the bundle");
    let lines: Vec<&str> = trailer.lines().collect();
    assert_eq!(
        lines.len(),
        3,
        "exactly the carried fields, got: {trailer:?}"
    );
    assert!(
        lines[0].starts_with("AI-Generated-By: mlog/"),
        "the generator line, got: {}",
        lines[0]
    );
    assert!(
        lines[1].starts_with("AI-Policy: sha256:"),
        "the package digest line, got: {}",
        lines[1]
    );
    assert!(
        lines[2].starts_with("AI-Attestation: sha256:"),
        "the bundle digest line, got: {}",
        lines[2]
    );
    for line in lines.iter().skip(1) {
        let hex = line
            .trim_start_matches(|c| c != ':')
            .trim_start_matches(": sha256:");
        assert_eq!(hex.len(), 64, "the digest is 64 hex, got: {line}");
        assert!(
            hex.bytes().all(|b| b.is_ascii_hexdigit()),
            "the digest is hex, got: {line}"
        );
    }
    // The two digests are the two DIFFERENT facts (the package ≠ the bundle).
    let pkg = lines[1].trim_start_matches("AI-Policy: sha256:");
    let bundle = lines[2].trim_start_matches("AI-Attestation: sha256:");
    assert_ne!(pkg, bundle, "the package and the bundle digests differ");

    // The companion is deterministic: two runs → byte-identical.
    let trailer_a = std::fs::read_to_string(dir.join("bundle-a.json.provenance.txt")).unwrap();
    let trailer_b = std::fs::read_to_string(dir.join("bundle-b.json.provenance.txt")).unwrap();
    assert_eq!(trailer_a, trailer_b, "the companion is deterministic");

    let _ = std::fs::remove_dir_all(&dir);
}
