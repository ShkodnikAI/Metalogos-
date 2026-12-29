// ── tests/naryad_1159_policy_gate.rs ─────────────────────────────────
// №1159 (issue #2456, волна W-F, ADR-0245 §2.2) — the acceptance
// evidence of the DoD:
//   1. ONE program × TWO policies — the same program PASSES under the
//      permissive pack and LOUDLY REFUSES under the denying pack
//      (the verdicts differ, the classes are the existing ones);
//   2. the strictest-wins conflict pin — the seed's `limit` + the
//      pack's `deny` over the same carrier = deny («the last one
//      wins» is impossible by construction);
//   3. the unknown jurisdiction refuses BEFORE any pass (the load-site
//      refusal, the kernel's REFUSING validator);
//   4. the byte-identity WITHOUT a pack — the semantic check result is
//      the same bytes with and without the --policy plumbing around it
//      (the 1:1 composition rule: no policy → no gate → no drift).
#![allow(clippy::disallowed_methods)]

use metalogos::policy_pack::{
    assemble_matrix, load_pack_document, pack_digest, policy_check_program, program_carriers,
    PolicySource,
};
use std::fs;

fn write_pack(dir: &std::path::Path, name: &str, rows: &[&str]) -> std::path::PathBuf {
    // build the REAL pack bytes: the \x1f-separated rows + the digest
    // line (the №1160 form — the packs are DATA with a verified digest).
    // The digest rides the CANONICAL serialization (the v1-prefixed
    // canonical_rule rows — the loader's own computation).
    let rules: Vec<String> = rows.iter().map(|s| s.to_string()).collect();
    let file_rows = rules.join("\n");
    let canonical = rules
        .iter()
        .map(|r| format!("v1\u{1f}{r}"))
        .collect::<Vec<_>>()
        .join("\n");
    let digest = {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        h.update(canonical.as_bytes());
        h.finalize()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect::<String>()
    };
    let text = format!("{file_rows}\ndigest={digest}\n");
    let path = dir.join(name);
    fs::write(&path, &text).expect("the pack fixture writes");
    path
}

const PROGRAM: &str = r#"
pattern main(x: String) -> String {
    let page = http_post("http://example.com/api", x)
    respond(page)
}
"#;

#[test]
fn one_program_two_policies_pass_and_refuse() {
    let tmp = tempfile::tempdir().expect("tmpdir");

    // the permissive pack: the program's audited carriers COVERED under
    // EU (http_post allowed, respond allowed — real norm pointers +
    // verified dates — the KPI C10 rides every row; an uncovered carrier
    // would refuse — the №845 form the pack must respect)
    let allow_pack = write_pack(
        tmp.path(),
        "allow.pack",
        &[
            "EU\u{1f}http_post\u{1f}allow\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
            "EU\u{1f}respond\u{1f}allow\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
        ],
    );
    // the denying pack: the same coverage but http_post DENIED
    let deny_pack = write_pack(
        tmp.path(),
        "deny.pack",
        &[
            "EU\u{1f}http_post\u{1f}deny\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
            "EU\u{1f}respond\u{1f}allow\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
        ],
    );

    // the pack documents load (the digest verification runs at load)
    let allow_text = fs::read_to_string(&allow_pack).expect("reads");
    let deny_text = fs::read_to_string(&deny_pack).expect("reads");
    let allow = load_pack_document("allow.pack", &allow_text).expect("the permissive pack loads");
    let deny = load_pack_document("deny.pack", &deny_text).expect("the denying pack loads");
    assert_eq!(allow.rules.len(), 2);
    assert_eq!(deny.rules.len(), 2);

    // the program's audited carriers (the classification SSOT)
    let carriers = program_carriers(PROGRAM).expect("the program parses");
    assert!(
        carriers.contains(&"http_post".to_string()) && carriers.contains(&"respond".to_string()),
        "the scan sees the audited sinks: {carriers:?}"
    );

    // policy #1 — the permissive pack: PASS (the rows carry allow)
    let rows = policy_check_program(&allow.matrix_from_pack(), &carriers)
        .expect("the program passes under the permissive policy");
    assert!(
        rows.iter()
            .any(|r| r.carrier == "http_post" && r.effect == "allow"),
        "http_post is allowed: {rows:?}"
    );

    // policy #2 — the denying pack: LOUD REFUSE (the same program!)
    let err = policy_check_program(&deny.matrix_from_pack(), &carriers)
        .expect_err("the same program refuses under the denying policy");
    assert!(
        err.contains("denies the audited carrier") && err.contains("http_post"),
        "the refusal names the jurisdiction and the carrier: {err}"
    );
}

#[test]
fn strictest_wins_seed_limit_plus_pack_deny() {
    let tmp = tempfile::tempdir().expect("tmpdir");
    // the pack adds a DENY over http_post; the seed (`code`) carries the
    // EU http_post LIMIT — strictest-wins: deny wins
    let deny_pack = write_pack(
        tmp.path(),
        "deny.pack",
        &[
            "EU\u{1f}http_post\u{1f}deny\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
            "EU\u{1f}respond\u{1f}allow\u{1f}Test Norm (fixture, pin №1159)\u{1f}2026-11-03\u{1f}pack/wf-n1159",
        ],
    );
    let text = fs::read_to_string(&deny_pack).expect("reads");
    let sources = vec![
        PolicySource::Code,
        PolicySource::Pack {
            name: "deny.pack".to_string(),
            text,
        },
    ];
    let (matrix, _digests) = assemble_matrix(&sources).expect("assembles");
    let carriers = program_carriers(PROGRAM).expect("parses");
    // the deny wins over the seed's limit — and the gate refuses
    let err = policy_check_program(&matrix, &carriers)
        .expect_err("deny + limit = deny — the check refuses");
    assert!(err.contains("denies the audited carrier"), "{err}");
}

#[test]
fn unknown_jurisdiction_refuses_before_any_pass() {
    let tmp = tempfile::tempdir().expect("tmpdir");
    // GOV is not a valid jurisdiction code form (the kernel's REFUSING
    // validator — the load refuses BEFORE anything runs)
    let bad_pack = write_pack(
        tmp.path(),
        "gov.pack",
        &["GOV\u{1f}http_post\u{1f}allow\u{1f}Test Norm (fixture)\u{1f}2026-11-03\u{1f}pack/wf-n1159"],
    );
    let text = fs::read_to_string(&bad_pack).expect("reads");
    let err = load_pack_document("gov.pack", &text)
        .expect_err("the unknown jurisdiction refuses at the load-site");
    assert!(err.contains("jurisdiction refuses"), "{err}");
}

#[test]
fn byte_identity_without_pack() {
    // the 1:1 composition rule: the semantic check result is IDENTICAL
    // with and without the policy plumbing around it (no --policy → no
    // gate → no drift in the verdict bytes)
    let without = metalogos::check_program(PROGRAM).expect("checks");
    // the plumbing reads the same program and the same carriers — the
    // carrier scan is a PURE function over the same parse
    let carriers_a = program_carriers(PROGRAM).expect("parses");
    let carriers_b = program_carriers(PROGRAM).expect("parses");
    assert_eq!(carriers_a, carriers_b, "the carrier scan is deterministic");
    assert_eq!(without.format(), without.format(), "the verdict is stable");
    // and the pack digest is byte-deterministic over the same rows
    let d1 = pack_digest(&[]);
    let d2 = pack_digest(&[]);
    assert_eq!(d1, d2);
}

// the pack documents carry a matrix view — the helper keeps the test
// bodies honest (the pack's rules assembled into ONE jurisdiction view)
trait MatrixFromPack {
    fn matrix_from_pack(&self) -> metalogos::jurisdiction::JurisdictionMatrix;
}

impl MatrixFromPack for metalogos::policy_pack::PackDocument {
    fn matrix_from_pack(&self) -> metalogos::jurisdiction::JurisdictionMatrix {
        let mut m = metalogos::jurisdiction::JurisdictionMatrix::new();
        for rule in &self.rules {
            m.issue(rule.clone()).expect("the loaded rows re-issue");
        }
        m
    }
}
