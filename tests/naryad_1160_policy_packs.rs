// ── tests/naryad_1160_policy_packs.rs ────────────────────────────────
// №1160 (issue #2458, волна W-F, ADR-0245 §2.1) — the acceptance
// evidence of the DoD: the three pack files of the live set
// (policy/eu.pack, policy/ru.pack, policy/us-ca.pack) are DATA mapped
// 1:1 onto the seed matrix (№886), verifiable, deterministic and
// tamper-refusing:
//   1. every pack loads through the №1159 loader (the digest verifies);
//   2. the pack's rows are BYTE-EQUAL (canonical-digest-equal, in
//      issue order) to the seed-matrix rows of the same jurisdiction,
//      and the compiled views coincide: a matrix built from the pack
//      rows and a matrix built from the seed rows of the same
//      jurisdiction carry the SAME matrix digest and the SAME
//      deny/limit/allow buckets («пакеты сверяются с seed 1:1,
//      matrix_digest совпадает» — the divergence is a loud refusal);
//   3. the pack digest and the compiled view are DETERMINISTIC (two
//      loads, two compiles — byte-identical);
//   4. a norm-pointer edit with the stale digest REFUSES the load
//      (the pack is tamper-evident);
//   5. a pack row with an unknown jurisdiction code REFUSES the load
//      even with a correct digest (the constructor re-run at the
//      load-site, №1159).
#![allow(clippy::disallowed_methods)]

use metalogos::jurisdiction::{
    canonical_rule_digest, compile_jurisdiction_policy, seed_matrix, JurisdictionMatrix,
};
use metalogos::policy_pack::{load_pack_document, pack_digest, PACK_DIGEST_PREFIX};
use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn pack_path(name: &str) -> PathBuf {
    repo_root().join("policy").join(name)
}

fn read_pack(name: &str) -> String {
    fs::read_to_string(pack_path(name))
        .unwrap_or_else(|e| panic!("the pack {} must read: {e}", pack_path(name).display()))
}

/// The seed rows of ONE jurisdiction, re-issued into their own matrix
/// (the append-only kernel — the pack's 1:1 comparison basis).
fn seed_rows_for(jurisdiction: &str) -> Vec<metalogos::jurisdiction::JurisdictionRule> {
    seed_matrix()
        .rows()
        .iter()
        .filter(|r| r.jurisdiction.as_str() == jurisdiction)
        .cloned()
        .collect()
}

fn matrix_from(rows: Vec<metalogos::jurisdiction::JurisdictionRule>) -> JurisdictionMatrix {
    let mut m = JurisdictionMatrix::new();
    for r in rows {
        m.issue(r).expect("the 1:1 comparison rows append");
    }
    m
}

/// The view fingerprint: the jurisdiction + the three buckets + the
/// matrix digest it was compiled from, in a fixed serialization.
fn view_fingerprint(view: &metalogos::jurisdiction::JurisdictionPolicy) -> String {
    let bucket = |names: &[String]| names.join(",");
    format!(
        "{}\u{1f}deny=[{}]\u{1f}limit=[{}]\u{1f}allow=[{}]\u{1f}digest={}",
        view.jurisdiction.as_str(),
        bucket(&view.deny),
        bucket(&view.limit),
        bucket(&view.allow),
        view.matrix_digest,
    )
}

#[test]
fn n1160_packs_load_with_verified_digests() {
    let expected_rows = [("eu.pack", 2usize), ("ru.pack", 1), ("us-ca.pack", 1)];
    for (name, rows) in expected_rows {
        let text = read_pack(name);
        let pack = load_pack_document(name, &text)
            .unwrap_or_else(|e| panic!("the live pack {name} must load: {e}"));
        assert_eq!(pack.rules.len(), rows, "the pack {name} row count moved");
        // the digest line is the LAST content line (the loader's contract)
        let last = text
            .lines()
            .rev()
            .find(|l| !l.trim().is_empty())
            .expect("a content line exists");
        assert!(
            last.trim_start().starts_with(PACK_DIGEST_PREFIX),
            "the pack {name} carries a trailing content line after the digest: {last}"
        );
        assert_eq!(pack.digest, pack_digest(&pack.rules));
    }
}

#[test]
fn n1160_packs_are_1_1_with_the_seed() {
    for (name, jurisdiction) in [
        ("eu.pack", "EU"),
        ("ru.pack", "RU"),
        ("us-ca.pack", "US-CA"),
    ] {
        let text = read_pack(name);
        let pack = load_pack_document(name, &text).expect("the pack loads");

        // (a) the per-row 1:1: the pack's canonical row digests equal the
        // seed's, IN ISSUE ORDER, the `source` provenance included.
        let seed_rows = seed_rows_for(jurisdiction);
        assert_eq!(
            pack.rules.len(),
            seed_rows.len(),
            "the pack {name} and the seed {jurisdiction} row counts diverge"
        );
        for (i, (pack_rule, seed_rule)) in pack.rules.iter().zip(seed_rows.iter()).enumerate() {
            assert_eq!(
                canonical_rule_digest(pack_rule),
                canonical_rule_digest(seed_rule),
                "the pack {name} row {i} diverges from the seed {jurisdiction} \
                 row {i} — the 1:1 contract refuses"
            );
        }

        // (b) the compiled-view 1:1: the matrix built from the pack rows
        // and the matrix built from the seed rows of the SAME
        // jurisdiction digest EQUAL and compile to EQUAL views.
        let from_pack = matrix_from(pack.rules.clone());
        let from_seed = matrix_from(seed_rows);
        assert_eq!(
            from_pack.digest(),
            from_seed.digest(),
            "the pack {name} matrix digest diverges from the seed \
             {jurisdiction} matrix digest"
        );
        let view_pack = compile_jurisdiction_policy(&from_pack, jurisdiction)
            .unwrap_or_else(|e| panic!("the pack {name} view compiles: {e}"));
        let view_seed = compile_jurisdiction_policy(&from_seed, jurisdiction)
            .unwrap_or_else(|e| panic!("the seed {jurisdiction} view compiles: {e}"));
        assert_eq!(
            view_fingerprint(&view_pack),
            view_fingerprint(&view_seed),
            "the pack {name} compiled view diverges from the seed \
             {jurisdiction} view"
        );
    }
}

#[test]
fn n1160_pack_digests_and_views_are_deterministic() {
    for name in ["eu.pack", "ru.pack", "us-ca.pack"] {
        let text = read_pack(name);
        let a = load_pack_document(name, &text).expect("the first load");
        let b = load_pack_document(name, &text).expect("the second load");
        assert_eq!(a.digest, b.digest, "the pack {name} digest is not stable");
        let jurisdiction = match name {
            "eu.pack" => "EU",
            "ru.pack" => "RU",
            _ => "US-CA",
        };
        let mut m = JurisdictionMatrix::new();
        for r in a.rules.clone() {
            m.issue(r).expect("append");
        }
        let v1 = compile_jurisdiction_policy(&m, jurisdiction).expect("view");
        let v2 = compile_jurisdiction_policy(&m, jurisdiction).expect("view");
        assert_eq!(
            view_fingerprint(&v1),
            view_fingerprint(&v2),
            "the compiled view of {name} is not deterministic"
        );
    }
}

#[test]
fn n1160_pointer_edit_refuses_the_load() {
    // the tamper: a norm-pointer edit with the STALE digest — the pack
    // is tamper-EVIDENT (the load refuses, the №868 form).
    let text = read_pack("eu.pack");
    assert!(
        text.contains("Art. 17"),
        "the fixture expects the EU pointer"
    );
    let edited = text.replace("Art. 17", "Art. 71");
    assert_ne!(text, edited, "the edit must change the bytes");
    let err =
        load_pack_document("tampered-eu.pack", &edited).expect_err("the drifted pack must refuse");
    assert!(
        err.contains("drifted from its digest"),
        "the refusal names the digest drift: {err}"
    );
}

#[test]
fn n1160_unknown_jurisdiction_pack_refuses_the_load() {
    // the tamper: the EU row re-labelled GOV. The jurisdiction refusal
    // is the ONLY possible cause: the loader re-runs the kernel's
    // REFUSING constructor per row and returns the row error BEFORE
    // the digest line is even reached (the load-site refusal, №1159) —
    // the stale digest the edit leaves behind never gets consulted.
    let text = read_pack("eu.pack");
    let edited = text.replace("EU\u{1f}", "GOV\u{1f}");
    assert!(
        edited.contains("GOV\u{1f}"),
        "the edit must relabel the rows"
    );
    let err =
        load_pack_document("gov.pack", &edited).expect_err("the GOV-labeled pack must refuse");
    assert!(
        err.contains("jurisdiction refuses"),
        "the refusal names the jurisdiction: {err}"
    );
}
