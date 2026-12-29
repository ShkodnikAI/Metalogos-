// ── tests/naryad_1161_emit_declaration.rs ────────────────────────────
// №1161 (issue #2459, волна W-F, ADR-0245 §2.3) — the acceptance
// evidence of the DoD: the compliance declaration autogeneration
// (--emit-declaration) and the ADDITIVE `policy_packs` bundle section:
//   1. the declaration over the LIVE packs (policy/*.pack, №1160) is
//      BYTE-IDENTICAL two runs (canonical rule sorting, no wall-clock);
//   2. the digest binding: the declaration's pack digest == the pack
//      digest over its own rules; the per-view digest == the recomputed
//      compiled view's digest over the SAME matrix (declaration ↔ matrix);
//   3. the bundle section is ADDITIVE: without the entries the payload
//      bytes are the legacy form (the W-C byte-identity contract of the
//      №868 guard stays green); with the entries two runs are
//      byte-identical and the section rides the SIGNED payload — the
//      third-party verify REBUILDS it verbatim (a tampered section
//      breaks the digest before the signature is consulted);
//   4. the refusal legs: no sources, a drifted pack, a secret-shaped
//      field, and the --policy/--emit-declaration pair rule.
#![allow(clippy::disallowed_methods)]

use metalogos::attest_bundle::policy_packs::{
    build_entries, declaration_json, section_value, view_digest, PolicyPackEntry,
};
use metalogos::attest_bundle::{
    assemble_bundle, bundle_payload, bundle_payload_with_policy_packs, jcs,
    sign_canonical_with_seed, verify_bundle,
};
use metalogos::compliance::{Attestation, AttestationMap, Evidence, EvidenceKind};
use metalogos::jurisdiction::{
    compile_jurisdiction_policy, JurisdictionMatrix, JurisdictionRule, PolicyEffect,
};
use metalogos::policy_pack::{check_emit_pair, load_pack_document, pack_digest, PolicySource};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;

const SIGNER_SEED: [u8; 32] = [
    0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87,
    0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87, 0x21, 0x43, 0x65, 0x87,
];

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read_pack(name: &str) -> String {
    fs::read_to_string(repo_root().join("policy").join(name))
        .unwrap_or_else(|e| panic!("the pack {name} must read: {e}"))
}

fn pack_source(name: &str) -> PolicySource {
    PolicySource::Pack {
        name: format!("policy/{name}"),
        text: read_pack(name),
    }
}

/// A minimal REAL v1 package (the tests/attest_bundle.rs fixture form —
/// compiled by the kernel itself, the row digests minted by the map).
fn fixture_package() -> String {
    const PINNED: &str = "cccc";
    let pinned_digest = PINNED.repeat(16);
    let mut map = AttestationMap::new();
    let att = Attestation::issue(
        "office-machine",
        "test-artifact-n1161",
        &["test-artifact-n1161"],
        "PASSPORT_FRESH",
        Evidence {
            kind: EvidenceKind::Artifact,
            reference: "docs/audits/test-artifact-n1161.md".to_string(),
            digest: pinned_digest.clone(),
        },
        "mlog-check-test-artifact-n1161",
        1_700_000_000,
        2_402_444_799,
        &|_| Ok(()),
    )
    .expect("the fixture row issues");
    map.issue(att).expect("the fixture row appends");
    metalogos::compliance_pack::compile_package(&map, 1_800_000_000, &|_, _| {
        Ok(pinned_digest.clone())
    })
    .expect("the fixture package compiles")
}

fn build_signed(package: &str, declaration: &str, entries: &[PolicyPackEntry]) -> String {
    let parts = bundle_payload_with_policy_packs(package, declaration, entries)
        .expect("the fixture builds");
    let (public_key_hex, signature_hex) = sign_canonical_with_seed(&parts.canonical, &SIGNER_SEED);
    let timestamp = json!({
        "mode": "unsigned",
        "note": "no TSA configured (METALOGOS_ATTEST_TSA_URL unset)",
    });
    assemble_bundle(&parts.payload, &public_key_hex, &signature_hex, &timestamp)
        .expect("the assembly")
}

#[test]
fn n1161_declaration_byte_identity_over_the_live_packs() {
    let sources = vec![
        pack_source("eu.pack"),
        pack_source("ru.pack"),
        pack_source("us-ca.pack"),
        PolicySource::Code,
    ];
    let first = build_entries(&sources).expect("the live sources build");
    let second = build_entries(&sources).expect("the live sources build");
    assert_eq!(first.len(), second.len(), "the entry count is stable");
    for (a, b) in first.iter().zip(second.iter()) {
        let da = declaration_json(a).expect("the declaration serializes");
        let db = declaration_json(b).expect("the declaration serializes");
        assert_eq!(
            da, db,
            "the declaration for {} is byte-identical two runs",
            a.source
        );
        // the format version rides the body; no wall-clock marker
        assert!(
            da.contains("metalogos-policy-pack-declaration-v1"),
            "the format version rides the declaration: {}",
            da
        );
    }
    // the row counts: eu 2, ru 1, us-ca 1, code 4 (the seed)
    let counts: Vec<(String, usize)> = first
        .iter()
        .map(|e| (e.source.clone(), e.rules.len()))
        .collect();
    assert_eq!(
        counts,
        vec![
            ("policy/eu.pack".to_string(), 2),
            ("policy/ru.pack".to_string(), 1),
            ("policy/us-ca.pack".to_string(), 1),
            ("code".to_string(), 4),
        ],
        "the live composition"
    );
}

#[test]
fn n1161_declaration_digest_binding_to_the_matrix() {
    for name in ["eu.pack", "ru.pack", "us-ca.pack"] {
        let entry = &build_entries(&[pack_source(name)]).expect("builds")[0];
        // (a) the pack digest == the digest over the entry's own rules
        assert_eq!(
            entry.pack_digest,
            pack_digest(&entry.rules),
            "the pack digest of {name} binds to its rules"
        );
        // (b) the declared view digest == the recomputed compiled view's
        // digest over the SAME matrix (the declaration ↔ matrix binding)
        let mut matrix = JurisdictionMatrix::new();
        for rule in &entry.rules {
            matrix.issue(rule.clone()).expect("the rows append");
        }
        for (jur, declared) in &entry.views {
            let view = compile_jurisdiction_policy(&matrix, jur)
                .unwrap_or_else(|e| panic!("the view of {name}/{jur} compiles: {e}"));
            assert_eq!(
                &view_digest(&view).expect("the view digest"),
                declared,
                "the view digest of {name}/{jur} binds to its matrix"
            );
            // and the compiled view's own matrix_digest pins the matrix
            assert!(
                !view.matrix_digest.is_empty(),
                "the matrix digest rides the view"
            );
        }
    }
}

#[test]
fn n1161_bundle_section_is_additive_and_signed() {
    let package = fixture_package();
    let declaration = metalogos::attest_bundle::declaration_for("placeholder", 1, 1);

    // the legacy form: the payload canonical bytes are EXACTLY the
    // pre-№1161 form (the W-C byte-identity contract untouched)
    let legacy_a = bundle_payload(&package, &declaration).expect("legacy builds");
    let legacy_b = bundle_payload(&package, &declaration).expect("legacy builds");
    assert_eq!(
        legacy_a.canonical, legacy_b.canonical,
        "the legacy form is deterministic"
    );
    assert!(
        !legacy_a.canonical.contains("policy_packs"),
        "the legacy payload carries no section"
    );

    // the additive form: with the entries, two runs are byte-identical
    let entries = build_entries(&[pack_source("eu.pack")]).expect("the pack builds");
    let with_a =
        bundle_payload_with_policy_packs(&package, &declaration, &entries).expect("builds");
    let with_b =
        bundle_payload_with_policy_packs(&package, &declaration, &entries).expect("builds");
    assert_eq!(
        with_a.canonical, with_b.canonical,
        "the section is deterministic"
    );
    assert!(
        with_a.canonical.contains("policy_packs"),
        "the section rides the payload"
    );

    // the section carries the pack digest and the view digest — and the
    // view digest EQUALS the declaration's (one build, two projections)
    let decl = declaration_json(&entries[0]).expect("the declaration serializes");
    let doc: Value = serde_json::from_str(&decl).expect("the declaration parses");
    let section_doc: Value = serde_json::from_str(&with_a.canonical).expect("the payload parses");
    assert_eq!(
        section_doc["policy_packs"][0]["pack_digest"], doc["pack_digest"],
        "the section and the declaration agree on the pack digest"
    );
    assert_eq!(
        section_doc["policy_packs"][0]["view_digests"][0]["view_digest"],
        doc["views"][0]["view_digest"],
        "the section and the declaration agree on the view digest"
    );

    // the SIGNED form: the third-party verify rebuilds the section
    // verbatim → valid; a tampered section breaks the digest.
    let signed = build_signed(&package, &declaration, &entries);
    let verdict = verify_bundle(&signed, None, None, 1_900_000_000)
        .expect("the section bundle verifies (the rebuild is verbatim)");
    assert!(!verdict.bundle_digest.is_empty());
    let mut tampered = signed.clone();
    let idx = tampered.find("pack_digest").expect("the section rides");
    tampered.replace_range(idx..idx + 8, "pack_XXX");
    let err = verify_bundle(&tampered, None, None, 1_900_000_000)
        .expect_err("the tampered section refuses");
    assert!(
        !format!("{err:?}").is_empty(),
        "the tamper refusal names itself"
    );
}

#[test]
fn n1161_refusal_legs() {
    // (1) no sources at all
    let err = build_entries(&[]).unwrap_err();
    assert!(err.contains("no policy source"), "{err}");

    // (2) a pack that fails the №1159 load produces NO declaration
    let drifted = read_pack("eu.pack").replace("Art. 17", "Art. 71");
    let sources = vec![PolicySource::Pack {
        name: "drifted.pack".to_string(),
        text: drifted,
    }];
    let err = build_entries(&sources).unwrap_err();
    assert!(err.contains("drifted from its digest"), "{err}");

    // (3) a secret-shaped field refuses the generation — the loader
    // accepts the row (a secret is a VALID norm_ref STRING), so feed a
    // CORRECT digest to isolate the declaration-layer secret gate.
    let rules: Vec<JurisdictionRule> = vec![JurisdictionRule::new(
        metalogos::jurisdiction::JurisdictionId::new("EU").expect("code"),
        "forget",
        PolicyEffect::Allow,
        "AKIAIOSFODNN7EXAMPLE planted not-a-norm",
        "2026-11-03",
        "pack/test",
    )
    .expect("the row constructs (the secret is a VALID norm_ref string)")];
    let well_signed = format!(
        "EU\u{1f}forget\u{1f}allow\u{1f}AKIAIOSFODNN7EXAMPLE planted not-a-norm\u{1f}2026-11-03\u{1f}pack/test\ndigest={}\n",
        pack_digest(&rules)
    );
    let sources = vec![PolicySource::Pack {
        name: "secret.pack".to_string(),
        text: well_signed,
    }];
    let err = build_entries(&sources).unwrap_err();
    assert!(err.contains("secret-shaped"), "{err}");
    assert!(err.contains("norm_ref"), "{err}");

    // (4) the pair rule: both half-forms refuse, the full form passes
    assert!(check_emit_pair(false, true).is_err());
    assert!(check_emit_pair(true, false).is_err());
    assert!(check_emit_pair(true, true).is_ok());
    assert!(check_emit_pair(false, false).is_ok());
}

#[test]
fn n1161_declaration_carries_pointers_not_programs() {
    let entry = &build_entries(&[pack_source("eu.pack")]).expect("builds")[0];
    let decl = declaration_json(entry).expect("the declaration serializes");
    // the declared composition is exactly the two seed norms
    assert!(decl.contains("GDPR (EU) 2016/679 Art. 17"), "{decl}");
    assert!(decl.contains("GDPR (EU) 2016/679 Art. 5(1)(c)"), "{decl}");
    // and carries no program/secret shapes
    assert!(!decl.contains("fn "), "no program text");
    assert!(!decl.contains("pattern "), "no program text");
    for needle in ["sk-", "ghp_", "AKIA", "secret_key"] {
        // the scan must not trip on the LEGITIMATE content either — the
        // fields are pointers and dates only
        assert!(
            !decl.to_lowercase().contains(&needle.to_lowercase()),
            "no secret shape: {needle}"
        );
    }
    // the section projection carries no rules — digests and names only
    let section = section_value(std::slice::from_ref(entry));
    let section_text = jcs::canonicalize(&section).expect("the section canonicalizes");
    assert!(
        !section_text.contains("norm_ref"),
        "the bundle section carries no rule composition: {section_text}"
    );
}

#[test]
fn n1161_cli_declaration_files_load_back_through_the_loader_contract() {
    // the CLI writes the declaration FILES; this test re-derives them
    // through the library (the same functions cmd_compile calls) and
    // pins the determinism of the FILE bytes via two builds.
    let entries = build_entries(&[pack_source("ru.pack")]).expect("builds");
    let a = declaration_json(&entries[0]).expect("serializes");
    let again = build_entries(&[pack_source("ru.pack")]).expect("builds");
    let b = declaration_json(&again[0]).expect("serializes");
    assert_eq!(a, b, "the ru.pack declaration file bytes are stable");
    // the load back: the entry's own rules re-load through the №1159
    // loader (the file content is DATA, the loader accepts the pack it
    // was derived from — the round trip is honest)
    let text = read_pack("ru.pack");
    let pack = load_pack_document("policy/ru.pack", &text).expect("the live pack loads");
    assert_eq!(pack.rules.len(), entries[0].rules.len());
    assert_eq!(pack.digest, entries[0].pack_digest);
}
