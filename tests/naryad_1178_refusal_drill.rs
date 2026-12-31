// ── Naryad №1178 (issue #2499, волна W-I, P2, [process]): the review ──
// test of the blocking CI refusal-surface-drill (the №1172 review-test
// form): the drill's structure is pinned HERE — removing any of its
// legs turns this test red. The drill itself runs as the blocking CI
// job `refusal-surface-drill` over the LIVE tree on every push; this
// test pins the wiring so the contract cannot rot silently.
//
// The drill (the №1144/№1165/№1172 posture — the parity native↔wasm as
// a permanently green contract): ONE golden policy (the spec's
// canonical example, №1174 §The canonical serialization) through BOTH
// live consumers — the native CLI (`mlog sema policy --json`, №1175)
// and the wasm facade through the REAL consumer module (`consume.mjs`
// via the №1176 battery driver) — the verdict JSONs BYTE-IDENTICAL; a
// tampered byte (the case drift over the frozen case-sensitive
// vocabulary, №392) refuses BOTH consumers fail-closed with the
// frozen-vocabulary class (SILENT PASS excluded); the repro leg
// re-runs the same commands green IN THE SAME job (self-sufficiency).
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn ci_text() -> String {
    let path = repo_root().join(".github").join("workflows").join("ci.yml");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"))
}

#[test]
fn the_refusal_surface_drill_job_is_wired_blocking() {
    let ci = ci_text();
    assert!(
        ci.contains("  refusal-surface-drill:")
            && ci.contains("name: refusal-surface-drill (blocking)"),
        "the refusal-surface-drill job is missing from ci.yml or lost its \
         blocking name (the №1178 contract)"
    );
    // the build legs: BOTH consumers are compiled in the job
    assert!(
        ci.contains("cargo build -p metalogos-server --bin mlog"),
        "the drill lost the CLI build leg (the №1175 native consumer)"
    );
    assert!(
        ci.contains("cargo build -p refusal-wasm --target wasm32-unknown-unknown --release"),
        "the drill lost the wasm-facade build leg (the №855 artifact)"
    );
    // the parity leg: the golden policy through BOTH consumers, the
    // byte-identity diff
    for needle in [
        "./target/debug/mlog sema policy /tmp/golden.json --json > /tmp/report-cli.json",
        "node conformance/refusal-policy/wasm_driver.mjs target/wasm32-unknown-unknown/release/refusal_wasm.wasm /tmp/golden.json > /tmp/report-wasm.json",
        "diff -u /tmp/report-cli.json /tmp/report-wasm.json",
    ] {
        assert!(
            ci.contains(needle),
            "the drill lost the parity leg «{needle}» (№1178 — the golden policy \
             must run through BOTH consumers and the diff must be empty)"
        );
    }
    // the negative leg: ONE tampered byte refuses BOTH consumers with
    // the frozen-vocabulary class (SILENT PASS excluded)
    for needle in [
        "SILENT PASS excluded",
        "the CLI accepted a TAMPERED policy",
        "the wasm consumer accepted a TAMPERED policy",
        "the frozen vocabulary|unknown reason word",
        "PII_EGRESS_NETWORK",
    ] {
        assert!(
            ci.contains(needle),
            "the drill lost the fail-closed negative leg «{needle}» (№1178 — the \
             tampered byte must refuse BOTH consumers with the class named)"
        );
    }
    // the repro leg: the same commands re-run green IN THE SAME job
    assert!(
        ci.contains("diff -u /tmp/report-cli-2.json /tmp/report-wasm-2.json"),
        "the drill lost the repro leg (№1178 — the repro self-sufficiency, \
         the №1172 form)"
    );
}

#[test]
fn the_drill_consumes_surfaces_without_duplicating_them() {
    // The wave boundary: the drill does not duplicate policy-check-dogfood
    // (the Action/dogfood contour) or wasm-facade (the build+smoke
    // contour) — it CONSUMES their surfaces. The three jobs co-exist,
    // each with its own name.
    let ci = ci_text();
    for name in [
        "name: policy-check-dogfood (blocking)",
        "name: wasm-facade (blocking)",
        "name: refusal-surface-drill (blocking)",
    ] {
        assert!(
            ci.contains(name),
            "the blocking contour lost {name} — the drill must co-exist with the \
             surfaces it consumes (the №1178 boundaries)"
        );
    }
    // the drill drives the №1176 battery driver — the REAL consumer
    // module, not a copy
    assert!(
        ci.contains("node conformance/refusal-policy/wasm_driver.mjs"),
        "the drill must drive the REAL consumer module through the battery \
         driver (the №1176 surface), not a copy"
    );
}

#[test]
fn the_drill_golden_policy_is_the_spec_canonical_example() {
    // The golden policy IS the spec's canonical example (№1174
    // §The canonical serialization) — the same bytes the №1175 CLI pins
    // and the №1176 battery pins; a drift between the drill's golden
    // policy and the spec example is a spec drift.
    let ci = ci_text();
    let golden_needle = "{\"requests\":[{\"expect\":\"deny\",\"expect_code\":\"SECRET_EGRESS_NETWORK\",\"name\":\"egress-join\",\"op\":\"join\",\"reasons\":[\"SECRET_EGRESS_NETWORK\",\"PII_EGRESS_NETWORK\"]},{\"name\":\"empty-is-allow\",\"op\":\"verdict\",\"reasons\":[]},{\"expect\":\"deny\",\"expect_code\":\"HTML_INJECTION\",\"name\":\"sink-meet\",\"op\":\"meet\",\"reasons\":[\"SINK_CLEARANCE\",\"HTML_INJECTION\"]}]}";
    assert!(
        ci.contains(golden_needle),
        "the drill's golden policy drifted from the spec's canonical example \
         (№1174 §The canonical serialization — the drill must drive the SAME \
         bytes the spec pins)"
    );
    // the spec page still carries the same example (the two-way pin)
    let spec = fs::read_to_string(
        repo_root()
            .join("docs")
            .join("spec")
            .join("refusal-policy.md"),
    )
    .expect("docs/spec/refusal-policy.md readable");
    assert!(
        spec.contains(golden_needle),
        "the spec's canonical example drifted from the drill's golden policy \
         (the two-way pin: the drill drives the spec's bytes verbatim)"
    );
}
