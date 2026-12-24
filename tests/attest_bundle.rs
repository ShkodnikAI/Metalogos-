#![allow(clippy::disallowed_methods)]

// ── Naryad №1143 (issue #2407, волна W-C — C1c, P0): the attest bundle ──
//
// The signed, timestamped, declared artifact over the №868 evidence
// package: the RFC 8785 canonical JSON (the integer subset — the honest
// boundary, floats refuse), the ed25519 signature (the seed from
// METALOGOS_ATTEST_KEY at build time — the tests carry FIXED seeds, no
// RNG), the RFC 3161 mechanics (the pure DER builder + the response
// parser; the HTTP ride is the CLI's act), the deterministic
// declaration.md and the third-party --verify chain.
//
// The battery:
//   1. jcs_vectors — the RFC 8785 pins: the §3.2.2 string-serialization
//      vector, the §3.2.3 UTF-16 sorting vector (the vector a UTF-8
//      byte-sort FAILS — 😀 sorts before דּ in bytes and after in
//      UTF-16), the literals + integers, and the float-number REFUSAL
//      (the RFC's §3.2.2 numbers sample is outside the bundle subset by
//      the documented boundary).
//   2. timestamp_der_request — the DER TimeStampReq structure (the
//      version/imprint/certReq bytes) + the response parser (GRANTED →
//      the token out, REJECTION → the loud refusal).
//   3. bundle_double_run_byte_identity — the №868 acceptance form: the
//      two builds of the same inputs produce the SAME bytes.
//   4. bundle_sign_verify_third_party — the build → the verify with a
//      DIFFERENT key (the third party's, received out-of-band): valid;
//      the WRONG key refuses (the Signature leg).
//   5. bundle_mutations — the package text edited (the digest mismatch),
//      the signed payload edited (the bundle-digest mismatch), a flipped
//      signature byte (the Signature refusal), the foreign declaration.
//   6. bundle_freshness — the expired-window refusal (both ends).
//   7. declaration_deterministic — the declaration is a function of the
//      package facts.
//
// Honest scope: the HTTP POST to the TSA is the CLI's act (the kernel is
// pure — ADR-0206 §3); no keys in the repo (the test seeds are TEST
// fixtures spelled from fixed byte arrays, never used in production);
// the token's certificate-chain validation is the auditor's act.

use ed25519_dalek::SigningKey;
use metalogos::attest_bundle::{
    assemble_bundle, bundle_payload, declaration_for, jcs, sign_canonical_with_seed,
    timestamp::build_timestamp_request, timestamp::parse_timestamp_response, verify_bundle,
    BundleError,
};
use serde_json::{json, Value};

// The FIXED test seeds (the test fixtures — 32 bytes each, spelled from
// literal byte arrays; never a production key).
const SIGNER_SEED: [u8; 32] = [
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
    0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88, 0x11, 0x22, 0x33, 0x44, 0x55, 0x66, 0x77, 0x88,
];
const THIRD_PARTY_SEED: [u8; 32] = [
    0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD,
    0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD, 0xAA, 0xBB, 0xCC, 0xDD,
];

/// A minimal REAL v1 package: compiled by the KERNEL ITSELF
/// (compile_package over a two-row map — the row digests are minted by
/// Attestation::issue, never hand-spelled; the evidence resolver echoes
/// the pinned digest — the fail-closed resolution sees matching bytes).
fn fixture_package() -> String {
    use metalogos::compliance::{Attestation, AttestationMap, Evidence, EvidenceKind};
    const PINNED: &str = "bbbb";
    let pinned_digest = PINNED.repeat(16);
    let mut map = AttestationMap::new();
    for subject in ["test-artifact-a", "test-artifact-b"] {
        let att = Attestation::issue(
            "office-machine",
            subject,
            &[subject],
            // the claim vocabulary: the EXISTING machine facts (№868 form)
            if subject == "test-artifact-a" {
                "PASSPORT_FRESH"
            } else {
                "LICENSED_FLOOR"
            },
            Evidence {
                kind: EvidenceKind::Artifact,
                reference: format!("docs/audits/{subject}.md"),
                digest: pinned_digest.clone(),
            },
            // the v1 line contract: the fields are space-free
            &format!("mlog-check-{subject}"),
            1_700_000_000,
            2_402_444_799,
            &|_| Ok(()),
        )
        .expect("the fixture row issues");
        map.issue(att).expect("the fixture row appends");
    }
    metalogos::compliance_pack::compile_package(&map, 1_800_000_000, &|_, _| {
        Ok(pinned_digest.clone())
    })
    .expect("the fixture package compiles")
}

#[test]
fn jcs_vectors() {
    // The RFC 8785 §3.2.2 string-serialization vector, verbatim input:
    // "\u20ac$\u000F\u000aA'\u0042\u0022\u005c\\\"\/" → the canonical
    // form escapes \u000f lowercase, \n short, the quote and the
    // backslashes per the rules, the € rides as-is.
    let input_text = r#"{"string": "\u20ac$\u000F\u000aA'\u0042\u0022\u005c\\\"\/"}"#;
    let parsed: Value = serde_json::from_str(input_text).expect("the RFC vector parses");
    let canonical = jcs::canonicalize(&parsed).expect("the subset covers the vector");
    assert_eq!(
        canonical, r#"{"string":"€$\u000f\nA'B\"\\\\\"/"}"#,
        "the §3.2.2 string vector"
    );

    // The §3.2.3 sorting vector — the UTF-16 code-unit order, NOT the
    // UTF-8 byte order: 😀 (U+1F600 → D83D DE00) sorts AFTER דּ (U+FB33)
    // in UTF-16 and BEFORE it in UTF-8 bytes; a byte-sorting
    // implementation fails this exact vector.
    let input_text = "{\"\\u20ac\": \"Euro Sign\", \"\\r\": \"Carriage Return\", \"\\ufb33\": \"Hebrew Letter Dalet With Dagesh\", \"1\": \"One\", \"\\ud83d\\ude00\": \"Emoji: Grinning Face\", \"\\u0080\": \"Control\", \"\\u00f6\": \"Latin Small Letter O With Diaeresis\"}";
    let parsed: Value = serde_json::from_str(input_text).expect("the sorting vector parses");
    let canonical = jcs::canonicalize(&parsed).expect("the subset covers the vector");
    let expected = "{\"\\r\":\"Carriage Return\",\"1\":\"One\",\"\":\"Control\",\"ö\":\"Latin Small Letter O With Diaeresis\",\"€\":\"Euro Sign\",\"😀\":\"Emoji: Grinning Face\",\"דּ\":\"Hebrew Letter Dalet With Dagesh\"}";
    assert_eq!(canonical, expected, "the §3.2.3 UTF-16 sorting vector");

    // The §3.2.2/§3.2.3 numbers sample — the floats REFUSE (the
    // documented boundary of the bundle's integer subset; the RFC's own
    // sample rides the ES6 serialization this subset does not carry).
    let floats: Value = serde_json::from_str(
        r#"{"numbers": [333333333.33333329, 1E30, 4.50, 2e-3, 0.000000000000000000000000001]}"#,
    )
    .expect("the RFC sample parses");
    match jcs::canonicalize(&floats) {
        Err(jcs::JcsError::Number(raw)) => {
            assert!(
                raw.contains('.') || raw.contains('e'),
                "the float refused: {raw}"
            );
        }
        other => panic!("the float sample must refuse, got {other:?}"),
    }
}

#[test]
fn jcs_integers_and_refusals() {
    let ok: Value = serde_json::from_str(
        r#"{"a": 0, "b": -1, "c": 9007199254740991, "d": -9007199254740991, "l": [true, false, null]}"#,
    )
    .expect("parses");
    let canonical = jcs::canonicalize(&ok).expect("the safe integers canonicalize");
    assert_eq!(
        canonical,
        "{\"a\":0,\"b\":-1,\"c\":9007199254740991,\"d\":-9007199254740991,\"l\":[true,false,null]}"
    );
    let too_big: Value = serde_json::from_str(r#"{"n": 9007199254740992}"#).expect("parses");
    assert!(matches!(
        jcs::canonicalize(&too_big),
        Err(jcs::JcsError::Number(_))
    ));
}

#[test]
fn timestamp_der_request() {
    let mut hash = [0u8; 32];
    for (i, b) in hash.iter_mut().enumerate() {
        *b = (i * 7 + 1) as u8;
    }
    let req = build_timestamp_request(&hash);
    // SEQUENCE { 02 01 01, SEQUENCE { 06 09 <oid>, 04 20 <hash> }, 01 01 FF }
    assert_eq!(req[0], 0x30, "the outer SEQUENCE");
    assert_eq!(req[1] as usize, req.len() - 2, "the definite length");
    assert_eq!(&req[2..5], &[0x02, 0x01, 0x01], "version INTEGER 1");
    assert_eq!(req[5], 0x30, "the messageImprint SEQUENCE");
    let imprint = &req[7..];
    assert_eq!(&imprint[0..2], &[0x06, 0x09], "the algorithm OID header");
    assert_eq!(
        &imprint[2..11],
        &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01],
        "the SHA-256 OID 2.16.840.1.101.3.4.2.1"
    );
    assert_eq!(&imprint[11..13], &[0x04, 0x20], "the OCTET STRING header");
    assert_eq!(&imprint[13..45], &hash, "the imprint hash rides verbatim");
    assert_eq!(&req[req.len() - 3..], &[0x01, 0x01, 0xFF], "certReq TRUE");

    // The response parser: GRANTED (0) → the token out.
    let token_content: &[u8] = &[0x01, 0x02, 0x03];
    let status_info: &[u8] = &[0x30, 0x03, 0x02, 0x01, 0x00];
    let wrap_content_len = token_content.len() + 2;
    let body_len = status_info.len() + 2 + wrap_content_len;
    let mut resp = vec![0x30, body_len as u8];
    resp.extend_from_slice(status_info);
    resp.push(0xA0);
    resp.push(wrap_content_len as u8);
    resp.push(0x30);
    resp.push(token_content.len() as u8);
    resp.extend_from_slice(token_content);
    let token = parse_timestamp_response(&resp).expect("GRANTED parses");
    assert_eq!(token, token_content);

    // The rejection status: 2 = REJECTION → the loud refusal.
    let mut rejected = resp.clone();
    rejected[6] = 0x02; // the status INTEGER content (0x00 → 0x02)
    assert!(
        parse_timestamp_response(&rejected).is_err(),
        "REJECTION refuses"
    );
}

#[test]
fn bundle_double_run_byte_identity() {
    let package = fixture_package();
    let declaration = declaration_for("placeholder", 2, 2);
    let first = build_signed(&package, &declaration);
    let second = build_signed(&package, &declaration);
    assert_eq!(
        first, second,
        "the double-run byte-identity (the №868 form)"
    );
}

fn build_signed(package: &str, declaration: &str) -> String {
    let parts = bundle_payload(package, declaration).expect("the fixture compiles");
    let (public_key_hex, signature_hex) = sign_canonical_with_seed(&parts.canonical, &SIGNER_SEED);
    let timestamp = json!({
        "mode": "unsigned",
        "note": "no TSA configured (METALOGOS_ATTEST_TSA_URL unset)",
    });
    assemble_bundle(&parts.payload, &public_key_hex, &signature_hex, &timestamp)
        .expect("the assembly")
}

#[test]
fn bundle_sign_verify_third_party() {
    let package = fixture_package();
    let declaration = declaration_for("placeholder", 2, 2);
    let document = build_signed(&package, &declaration);

    // The third-party verify: the key the third party RECEIVED out-of-band
    // — the signer's public key, held locally by the verifier (the
    // THIRD_PARTY_SEED derives the stranger's key for the negative leg).
    let signer_public = hex::encode(
        SigningKey::from_bytes(&SIGNER_SEED)
            .verifying_key()
            .as_bytes(),
    );
    let verdict = verify_bundle(
        &document,
        Some(&signer_public),
        Some(&declaration),
        1_800_000_000,
    )
    .expect("the third-party verify passes");
    assert_eq!(verdict.rows_total, 2);
    assert_eq!(verdict.rows_live, 2);
    assert_eq!(verdict.rows_covered_at, 2);
    assert_eq!(verdict.timestamp_mode, "unsigned");
    assert_eq!(verdict.verified_with, signer_public);
    assert!(verdict.declaration_checked);

    // The WRONG key refuses (the Signature leg) — a stranger's key.
    let stranger_public = hex::encode(
        SigningKey::from_bytes(&THIRD_PARTY_SEED)
            .verifying_key()
            .as_bytes(),
    );
    match verify_bundle(&document, Some(&stranger_public), None, 1_800_000_000) {
        Err(BundleError::Signature) => {}
        other => panic!("the wrong key must refuse, got {other:?}"),
    }

    // The embedded-key verify passes too.
    assert!(verify_bundle(&document, None, None, 1_800_000_000).is_ok());
}

#[test]
fn bundle_mutations() {
    let package = fixture_package();
    let declaration = declaration_for("placeholder", 2, 2);
    let document = build_signed(&package, &declaration);
    let parsed: Value = serde_json::from_str(&document).expect("the bundle parses");

    // M1: the package text edited inside the bundle → the package digest
    // mismatch (the integrity check fires before the signature leg).
    let mut m1 = parsed.clone();
    m1["package"]["text"] = json!(package.replace("test-artifact-a", "test-artifact-EDITED"));
    let doc1 = serde_json::to_string_pretty(&m1).unwrap();
    // The honest order: the bundle digest covers the payload INCLUDING the
    // package text — the edit trips the outermost trap first.
    match verify_bundle(&doc1, None, None, 1_800_000_000) {
        Err(BundleError::BundleDigestMismatch { .. }) => {}
        other => panic!("the edited package must refuse, got {other:?}"),
    }

    // M2: a field of the SIGNED payload edited → the bundle-digest
    // mismatch (the rebuild carries the edit, the digest does not).
    let mut m2 = parsed.clone();
    m2["package"]["rows_total"] = json!(99);
    let doc2 = serde_json::to_string_pretty(&m2).unwrap();
    match verify_bundle(&doc2, None, None, 1_800_000_000) {
        Err(BundleError::BundleDigestMismatch { .. }) => {}
        other => panic!("the edited payload must refuse, got {other:?}"),
    }

    // M3: a flipped signature byte → the Signature refusal (the edit hit
    // the UNSIGNED block, the digest still matches).
    let mut m3 = parsed.clone();
    let sig = m3["signature"]["signature"].as_str().unwrap().to_string();
    let flipped: String = sig
        .chars()
        .enumerate()
        .map(|(i, c)| {
            if i == 3 {
                if c == 'a' {
                    'b'
                } else {
                    'a'
                }
            } else {
                c
            }
        })
        .collect();
    m3["signature"]["signature"] = json!(flipped);
    let doc3 = serde_json::to_string_pretty(&m3).unwrap();
    match verify_bundle(&doc3, None, None, 1_800_000_000) {
        Err(BundleError::Signature) => {}
        other => panic!("the flipped signature must refuse, got {other:?}"),
    }

    // M4: the foreign declaration → the loud refusal.
    match verify_bundle(
        &document,
        None,
        Some("not the real declaration"),
        1_800_000_000,
    ) {
        Err(BundleError::Malformed(m)) => {
            assert!(m.contains("declaration"), "the declaration refusal: {m}");
        }
        other => panic!("the foreign declaration must refuse, got {other:?}"),
    }
}

#[test]
fn malicious_builder_stamp_refuses() {
    // The defense-in-depth probe: a MALICIOUS builder signs a payload
    // whose package_digest field does not match the embedded text — the
    // signature and the bundle digest are honest, the STAMP lies. The
    // verify's package-integrity leg (the re-hash + the re-derivation)
    // refuses: the machine vouches only for what it re-verified.
    let package = fixture_package();
    let parts = bundle_payload(&package, &declaration_for("placeholder", 2, 2)).expect("compiles");
    let forged_payload = json!({
        "bundle_version": "v1",
        "kind": "metalogos-attest-bundle",
        "package": {
            "format": "v1",
            "package_digest": "f".repeat(64),
            "rows_total": parts.rows_total,
            "rows_live": parts.rows_live,
            "text": package,
        },
        "declaration": parts.payload["declaration"].clone(),
    });
    let canonical = jcs::canonicalize(&forged_payload).expect("the payload canonicalizes");
    let (public_key_hex, signature_hex) = sign_canonical_with_seed(&canonical, &SIGNER_SEED);
    let timestamp = json!({"mode": "unsigned"});
    let document = assemble_bundle(&forged_payload, &public_key_hex, &signature_hex, &timestamp)
        .expect("the forged bundle assembles");
    match verify_bundle(&document, None, None, 1_800_000_000) {
        Err(BundleError::PackageDigestMismatch { .. }) => {}
        other => panic!("the lying stamp must refuse, got {other:?}"),
    }
}

#[test]
fn bundle_freshness() {
    let package = fixture_package();
    let declaration = declaration_for("placeholder", 2, 2);
    let document = build_signed(&package, &declaration);

    // The windows cover 1_700_000_000..4_102_444_799 — a moment after the
    // end refuses (the expired-freshness form, fail-closed).
    match verify_bundle(&document, None, None, 4_200_000_000) {
        Err(BundleError::Freshness { live, covered, at }) => {
            assert_eq!(live, 2);
            assert_eq!(covered, 0);
            assert_eq!(at, 4_200_000_000);
        }
        other => panic!("the expired freshness must refuse, got {other:?}"),
    }
    // A moment BEFORE the windows start refuses too (the coverage rule
    // holds both ends).
    assert!(verify_bundle(&document, None, None, 1_600_000_000).is_err());
}

#[test]
fn n77_attest_nondeterministic() {
    // The negative (№1144, the task 2): an UNSTABLE field injected between
    // the two builds — the wall-clock class the determinism job exists to
    // catch. The injection rides the DECLARATION (a wall-clock note into
    // the digest-pinned template): the payload moves, the bundle bytes
    // move — the job's byte-diff reds. The honest boundary this negative
    // RECORDS: the signature binds the content, not the history — each
    // document self-verifies, so the ONLY cross-run control is the job's
    // byte-diff (hence the job is blocking and
    // tests/naryad_1144_determinism_job.rs pins its presence).
    let package = fixture_package();
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let stable = declaration_for("placeholder", 2, 2);
    let unstable = declaration_for(&format!("placeholder-{stamp}"), 2, 2);
    let a = build_signed(&package, &stable);
    let b = build_signed(&package, &unstable);
    assert_ne!(
        a, b,
        "the injected instability MUST move the bundle bytes — the job's diff is the control"
    );
    // The honest boundary: both documents self-verify — the signature is
    // blind to the cross-run history, the job's diff is the only control.
    assert!(
        verify_bundle(&b, None, None, 1_800_000_000).is_ok(),
        "the unstable document still self-verifies — the recorded boundary"
    );
}

#[test]
fn declaration_deterministic() {
    let a = declaration_for("digest-1", 3, 2);
    let b = declaration_for("digest-1", 3, 2);
    assert_eq!(a, b, "the declaration is a function of the package facts");
    let c = declaration_for("digest-2", 3, 2);
    assert_ne!(a, c, "a different package digest moves the declaration");
    assert!(
        a.contains("Not a legal opinion"),
        "the §5 boundary rides verbatim"
    );
    assert!(
        a.contains("policy/mapping/registry.yaml"),
        "the №1141 registry pointer rides"
    );
}
