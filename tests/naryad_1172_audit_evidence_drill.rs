#![allow(clippy::disallowed_methods)]

// ── Naryad №1172 (issue #2484, волна W-H — H5, P2): the drill-job review
// test ───────────────────────────────────────────────────────────────────
//
// The mutation contract of the `audit-evidence-drill (blocking)` job:
// the job's STRUCTURE is a machine-checked fact, not a promise (the
// №1144 precedent — tests/naryad_1144_determinism_job.rs). This test
// reads `.github/workflows/ci.yml` and pins:
//   - the job exists and is blocking (the badge_sync name form);
//   - the job builds the audit-evidence package TWICE over the LIVE
//     tree (two `--out` targets — the double-run byte-identity is the
//     acceptance form of ADR-0247 §2.2; removing the second build turns
//     THIS test red — the mutation contract);
//   - the job diffs the two packages and fails on a divergence (the
//     red-with-the-diff form);
//   - the consumer recheck runs green on the honest package (ADR-0247
//     §2.3 — the №1164 F2 posture);
//   - the negative probe runs: a TAMPERED copy is verified and the job
//     asserts BOTH the refusal AND the named reason (the silent-pass
//     posture — a green verify on a tampered package is the drill's
//     red);
//   - the reproduce self-sufficiency: the package's OWN repro commands
//     (part 4) run green in the SAME job (ADR-0247 §2.1(4); the №1101
//     «download → verify → reproduce» posture, machined);
//   - the drill verifies the LIVE tree (the real build over the
//     checkout, not a synthetic fixture — the №1165 drill posture).
//
// The drill does NOT duplicate the conformance set №1170 (the format
// cases over the fixtures) and does NOT duplicate the gen-gates (the
// №735 discipline — the content truth of the facts is the generators'
// burden, recorded not silenced).

fn ci_yml() -> String {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    std::fs::read_to_string(root.join(".github/workflows/ci.yml"))
        .expect(".github/workflows/ci.yml must exist")
}

#[test]
fn audit_evidence_drill_job_contract() {
    let ci = ci_yml();

    // The job exists and is blocking (the badge_sync name form).
    assert!(
        ci.contains("  audit-evidence-drill:\n    name: audit-evidence-drill (blocking)"),
        "the audit-evidence-drill job is gone or is no longer blocking — the determinism + recheck + reproduce contract of the audit-evidence package (ADR-0247 §2.2/§2.3/§2.1(4), №1172) is a machine fact, not a promise"
    );

    // The DOUBLE build over the LIVE tree: exactly two
    // `audit evidence build` invocations with two distinct --out
    // targets — removing the second build reds here (the mutation
    // contract).
    let builds = ci.match_indices("mlog audit evidence build").count();
    assert_eq!(
        builds, 2,
        "the audit-evidence-drill job must run the package build TWICE (the double-run byte-identity form of ADR-0247 §2.2) — got {builds} build(s)"
    );
    assert!(
        ci.contains("--out /tmp/evidence-a.mlog") && ci.contains("--out /tmp/evidence-b.mlog"),
        "the two builds must target TWO distinct outputs"
    );

    // The diff + the fail-closed verdict: a divergence = red with the
    // diff in the log.
    assert!(
        ci.contains("diff -u /tmp/evidence-a.mlog /tmp/evidence-b.mlog"),
        "the job must diff the two packages"
    );
    assert!(
        ci.contains("the audit-evidence package is NOT deterministic"),
        "a divergence must print the loud error (the red-with-the-diff form)"
    );

    // The consumer recheck on the honest package (the №1164 F2
    // posture — the verify surface runs in the same job).
    assert!(
        ci.contains("mlog audit evidence verify /tmp/evidence-a.mlog"),
        "the job must verify the honest package (ADR-0247 §2.3 — the pin is checked, not assumed)"
    );

    // The negative probe: the tampered copy is verified and BOTH legs
    // are pinned — the refusal happens (a green verify reds the job)
    // AND the refusal names the reason (the silent-pass posture).
    assert!(
        ci.contains("/tmp/evidence-tampered.mlog"),
        "the job must carry the tampered-copy negative probe"
    );
    assert!(
        ci.contains("the tampered package VERIFIED"),
        "a green verify on the tampered package must red the job (the silent-pass posture)"
    );
    assert!(
        ci.contains("DIGEST PIN diverges"),
        "the tampered verify must be asserted to name the refusal reason (the refusal names the class)"
    );

    // The reproduce self-sufficiency: the package's OWN repro commands
    // run in the SAME job (ADR-0247 §2.1(4)).
    assert!(
        ci.contains("---BEGIN REPRO COMMANDS---"),
        "the job must read the package's OWN repro part (the reproduce self-sufficiency)"
    );
    assert!(
        ci.contains("repro command FAILED") && ci.contains("self-sufficient for reproduce"),
        "the repro leg must fail loudly on any red command and print the green summary"
    );

    // The drill verifies the LIVE tree: the build runs over the
    // checkout (the real SSOTs — docs/metrics.md and the property
    // README are read from the tree), not over a synthetic fixture.
    assert!(
        ci.contains("./target/debug/mlog audit evidence build"),
        "the drill builds with the REAL binary over the LIVE checkout (the №1165 drill posture)"
    );
}

#[test]
fn audit_evidence_drill_job_negative_control() {
    // The negative control of the review test itself: a TAMPERED ci.yml
    // — with the second build removed — must trip the contract (the
    // mutation the issue names, proven reachable on a synthetic copy).
    let ci = ci_yml();
    let mutated: String = ci
        .lines()
        .filter(|l| !l.contains("--out /tmp/evidence-b.mlog"))
        .collect::<Vec<_>>()
        .join("\n");
    let builds = mutated.match_indices("mlog audit evidence build").count();
    assert_eq!(
        builds, 1,
        "the mutation simulation must leave exactly one build"
    );
    // The contract's counting leg, applied to the mutated copy, would
    // red: the same predicate the real test asserts above.
    let would_red = builds != 2;
    assert!(would_red, "the mutation must trip the double-build leg");
    // And the verify-removal mutation trips its own leg.
    let no_verify: String = ci
        .lines()
        .filter(|l| !l.contains("mlog audit evidence verify /tmp/evidence-a.mlog"))
        .collect::<Vec<_>>()
        .join("\n");
    let would_red_no_verify =
        !no_verify.contains("mlog audit evidence verify /tmp/evidence-a.mlog");
    assert!(
        would_red_no_verify,
        "the verify-removal mutation must trip the recheck leg"
    );
}
