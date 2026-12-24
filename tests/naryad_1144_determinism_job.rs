#![allow(clippy::disallowed_methods)]

// ── Naryad №1144 (issue #2408, волна W-C — C1d, P2): the determinism-job
// review test ────────────────────────────────────────────────────────────
//
// The mutation contract of the `attest-determinism (blocking)` job: the
// job's STRUCTURE is a machine-checked fact, not a promise. This test
// reads `.github/workflows/ci.yml` and pins:
//   - the job exists and is blocking (the name form badge_sync counts);
//   - the job runs the bundle build TWICE (two `--out` targets — the
//     double-run byte-identity is the acceptance form of the spec §The
//     determinism contract; removing the second build turns THIS test
//     red — the №1144 task-3 mutation contract);
//   - the job diffs the two documents and fails on a divergence (the
//     red-with-the-diff-in-the-log form);
//   - the deterministic env rides (the fixed SOURCE_DATE_EPOCH fixture).
//
// The negative `n77_attest_nondeterministic` lives in
// tests/attest_bundle.rs (the unstable-field injection — the honest
// boundary: the signature binds the content, not the history; the job's
// byte-diff is THE control).

fn ci_yml() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/ci.yml"))
        .expect(".github/workflows/ci.yml must exist")
}

#[test]
fn attest_determinism_job_contract() {
    let ci = ci_yml();

    // The job exists and is blocking (the badge_sync name form).
    assert!(
        ci.contains("  attest-determinism:\n    name: attest-determinism (blocking)"),
        "the attest-determinism job is gone or is no longer blocking — the determinism contract of the attest bundle (the spec §The determinism contract, №1144) is a machine fact, not a promise"
    );

    // The DOUBLE build: exactly two `attest bundle build` invocations with
    // two distinct --out targets — removing the second build reds here
    // (the №1144 task-3 mutation contract).
    let builds: Vec<&str> = ci
        .match_indices("mlog attest bundle build")
        .map(|(i, _)| &ci[i..])
        .collect();
    let count = builds.len();
    assert_eq!(
        count, 2,
        "the attest-determinism job must run the bundle build TWICE (the double-run byte-identity form) — got {count} build(s)"
    );
    assert!(
        ci.contains("--out /tmp/bundle-a.json") && ci.contains("--out /tmp/bundle-b.json"),
        "the two builds must target TWO distinct outputs"
    );

    // The diff + the fail-closed verdict: a divergence = red with the
    // diff in the log.
    assert!(
        ci.contains("diff -u /tmp/bundle-a.json /tmp/bundle-b.json"),
        "the job must diff the two documents"
    );
    assert!(
        ci.contains("the attest bundle is NOT deterministic"),
        "a divergence must print the loud error (the red-with-the-diff form)"
    );

    // The deterministic env: the fixed SOURCE_DATE_EPOCH fixture rides
    // (the job's env block).
    assert!(
        ci.contains("SOURCE_DATE_EPOCH"),
        "the fixed SOURCE_DATE_EPOCH fixture rides the job's env (the deterministic-build posture)"
    );

    // The package under test is the REAL seed package (not a synthetic
    // toy): the fact the job pins is the tree's own compliance artifact.
    assert!(
        ci.contains("attest bundle build docs/compliance/attestation-map-v1.txt"),
        "the job must build over the REAL seed package docs/compliance/attestation-map-v1.txt"
    );
}

#[test]
fn attest_determinism_job_negative_control() {
    // The negative control of the review test itself: a TAMPERED ci.yml —
    // with the second build removed — must trip the contract (the
    // mutation the issue names, proven reachable on a synthetic copy).
    let ci = ci_yml();
    let mutated: String = ci
        .lines()
        .filter(|l| !l.contains("--out /tmp/bundle-b.json"))
        .collect::<Vec<_>>()
        .join("\n");
    let builds = mutated.match_indices("mlog attest bundle build").count();
    assert_eq!(
        builds, 1,
        "the mutation simulation must leave exactly one build"
    );
    // The contract's counting leg, applied to the mutated copy, would red:
    // the same predicate the real test asserts above, evaluated here.
    let would_red = builds != 2;
    assert!(would_red, "the mutation must trip the double-build leg");
}
