// ── №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the four READ-ONLY
// verdict surfaces — the pin tests.
//
// The naryad wired the user surfaces for the four slots that had none:
// C6 (`mlog sema types`), C9 (`mlog audit taint-roster`), C12 (`mlog
// compliance verify`), C13 (`mlog contract` + `mlog vertical`). The
// contract (ADR-0250 §2.2) says: a surface READS the slot's verdict and
// answers it; it NEVER changes behaviour, state or policy; the refusals
// ride the modules' own frozen №385 classes; the roster rows and the
// wiring ride the SAME PR (the both-directions gate of №959).
//
// This file pins the wiring so it cannot rot silently (the №1178
// review-test form): the roster rows, the CLI anchors, the blocking
// surface-drill job, and the LIBRARY verdicts the surfaces answer —
// called directly here, never re-implemented.
#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(rel: &str) -> String {
    let path = repo_root().join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path:?}: {e}"))
}

// ── 1. The roster rows — surface=cli with LIVE evidence needles ────────

#[test]
fn n1187_the_four_slots_carry_cli_rows_with_live_evidence() {
    let roster = read("scripts/ci/slot_class_roster.txt");
    let expect = [
        (
            "slot C6 fact=SEMA_EXTERNAL",
            "surface=cli",
            "module=src/semantic_types.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_sema_types",
        ),
        (
            "slot C9 fact=TAINT_GENERATOR_SPACE",
            "surface=cli",
            "module=src/audit.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_audit_taint_roster",
        ),
        (
            "slot C9 fact=TAINT_PROGRAMS_PER_RUN",
            "surface=cli",
            "module=src/audit.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_audit_taint_roster",
        ),
        (
            "slot C12 fact=REPRO_BITFORBIT",
            "surface=cli",
            "module=src/compliance.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_compliance_verify",
        ),
        (
            "slot C13 fact=INSTITUTIONAL_READY",
            "surface=cli",
            "module=src/provider_contract.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_contract",
        ),
        (
            "slot C13 fact=VERTICAL_PROFILES",
            "surface=cli",
            "module=src/vertical.rs",
            "evidence=metalogos-server/src/bin/mlog.rs#fn cmd_vertical",
        ),
    ];
    for (row_prefix, surface, module, evidence) in expect {
        let row = roster
            .lines()
            .find(|l| l.starts_with(row_prefix))
            .unwrap_or_else(|| panic!("the roster lost the row {row_prefix}"));
        assert!(
            row.contains(surface) && row.contains(module) && row.contains(evidence),
            "the roster row for {row_prefix} drifted — expected {surface} + {module} \
             + {evidence}, got: {row}"
        );
        // The evidence needle must be LIVE (the both-directions gate).
        let needle = evidence.split('#').nth(1).expect("the evidence carries #");
        let wiring = read("metalogos-server/src/bin/mlog.rs");
        assert!(
            wiring.contains(needle),
            "the evidence needle {needle:?} is DEAD in mlog.rs — a verdict with no \
             file behind it is not a verdict (the №959 rule)"
        );
    }
    // The №956 behavioural row keeps its exec needle — the flip protocol's
    // live-exec contract is untouched by the surface landing.
    let exec_row = roster
        .lines()
        .find(|l| l.starts_with("slot C9 fact=TAINT_PROGRAMS_PER_RUN"))
        .expect("the C9 behavioural row is gone");
    assert!(
        exec_row.contains(
            "exec=tests/naryad_956_delivery_forms.rs#the counter and the run must not diverge"
        ),
        "the C9 behavioural row lost its exec needle — a behavioural fact is a number \
         an executed test asserts (the №959 mutation contract)"
    );
    let exec_file = read("tests/naryad_956_delivery_forms.rs");
    assert!(
        exec_file.contains("the counter and the run must not diverge"),
        "the №956 exec needle is DEAD — the flip protocol requires a live executed test"
    );
}

// ── 2. The CLI anchors — the read-only surfaces exist in the binary ────

#[test]
fn n1187_the_cli_carries_the_five_read_only_surfaces() {
    let cli = read("metalogos-server/src/bin/mlog.rs");
    for anchor in [
        "fn cmd_sema_types",
        "fn cmd_audit_taint_roster",
        "fn cmd_compliance_verify",
        "fn cmd_contract",
        "fn cmd_vertical",
    ] {
        assert!(
            cli.contains(anchor),
            "the CLI lost the surface anchor {anchor:?} — the roster's surface=cli \
             rows would fail the reachability gate (the both-directions rule)"
        );
    }
    // The READ-ONLY criterion, pinned structurally: none of the surface
    // handlers carries a write into any store — the only exits are the
    // loud refusals and the printed answers. (A write path in a read-only
    // surface would violate ADR-0250 §2.2; the honest structural check is
    // the absence of the persisted-store seam functions in the handlers.)
    for handler in [
        "fn cmd_sema_types",
        "fn cmd_audit_taint_roster",
        "fn cmd_compliance_verify",
        "fn cmd_contract",
        "fn cmd_vertical",
    ] {
        let start = cli
            .find(handler)
            .expect("the handler anchor is asserted above");
        let body = &cli[start
            ..cli[start..]
                .find("\n///")
                .map(|e| start + e)
                .unwrap_or(cli.len())];
        for forbidden in [
            "mandate_issue_verified",
            "mandate_revoke_verified",
            "skill_add",
            "fs::write",
            "write(",
        ] {
            assert!(
                !body.contains(forbidden),
                "the READ-ONLY surface {handler} carries a write seam ({forbidden}) — \
                 a surface that changes state violates ADR-0250 §2.2"
            );
        }
    }
}

// ── 3. The verdicts the surfaces answer — the LIBRARY seam, called ─────

#[test]
fn n1187_sema_types_surface_answers_the_stage1_verdict() {
    // The conflict program of the №474 form: the stage-1 inference warns,
    // the surface prints the warning — the analyzer's own verdict.
    use metalogos::semantic_types::stage1_warnings;
    const CONFLICT_PROGRAM: &str = r#"
pattern Demo(x: String) -> String {
    let mut s = upper(x)
    s = 5.0
    return str(s)
}
"#;
    let decls = metalogos::parser::parse(CONFLICT_PROGRAM).expect("the program must parse");
    let warnings = stage1_warnings(&decls);
    assert!(
        !warnings.is_empty(),
        "the stage-1 inference answered no warning on the conflict program — the \
         C6 surface would have nothing to read (the №474 rule)"
    );
    assert!(
        warnings
            .iter()
            .all(|w| w.message.contains("[stage1 types]")),
        "every stage-1 warning carries the [stage1 types] prefix (the №474 discipline)"
    );
    // The clean program: the surface answers «clean» — the verdict, not an error.
    const CLEAN_PROGRAM: &str = r#"
pattern Demo(x: String) -> String {
    let s = upper(x)
    return s
}
"#;
    let decls = metalogos::parser::parse(CLEAN_PROGRAM).expect("the program must parse");
    assert!(
        stage1_warnings(&decls).is_empty(),
        "the clean program warned — the stage-1 form drifted"
    );
}

#[test]
fn n1187_contract_surface_answers_the_closed_roster() {
    // The module's own roster lookup + report — the surface prints
    // exactly these bytes (the deterministic report contract, №879).
    let contract = metalogos::provider_contract::contract_for_name("local")
        .expect("local is a full-right roster member");
    let report = contract.report();
    assert!(
        report.starts_with("provider-contract: name=local"),
        "the deterministic report form drifted: {report}"
    );
    // The unknown name refuses with the module's own frozen class.
    let err = metalogos::provider_contract::contract_for_name("not-a-provider")
        .expect_err("the unknown name must refuse");
    assert!(
        err.contains("LLM_PROVIDER_UNAVAILABLE"),
        "the refusal must ride the frozen №385 class, got: {err}"
    );
}

#[test]
fn n1187_vertical_surface_answers_the_module_verdict() {
    use metalogos::vertical::{
        vertical_registry, vertical_verdict, VerticalDeclaration, VerticalId,
    };
    // The unknown id refuses with the module's UNKNOWN_ID class.
    let err = VerticalId::parse("medicine").expect_err("medicine is backlog — it refuses");
    assert!(
        err.starts_with("vertical: unknown vertical id"),
        "the refusal must be the module's own class, got: {err}"
    );
    // The self-pin form (the surface's default): the live registry's own
    // carrier digest declared back — the module's verdict answers ok.
    for profile in vertical_registry() {
        let declaration = VerticalDeclaration {
            id: profile.id.as_str().to_string(),
            digest: profile.carrier_digest.clone(),
        };
        let verdict = vertical_verdict(Some(&declaration)).expect("the self-pin form must verify");
        let answered = verdict.expect("the registry carries the profile");
        assert_eq!(
            answered.id, profile.id,
            "the verdict answered a different profile"
        );
    }
    // The tampered declared digest refuses with the module's own
    // DIGEST_MISMATCH class (the real consumption-path refusal).
    let profile = &vertical_registry()[0];
    let declaration = VerticalDeclaration {
        id: profile.id.as_str().to_string(),
        digest: "0".repeat(64),
    };
    let err = vertical_verdict(Some(&declaration))
        .expect_err("a zero digest does not match the pinned carrier digest");
    assert!(
        err.contains("vertical: vertical digest pin mismatch"),
        "the mismatch must be the module's own class, got: {err}"
    );
}

#[test]
fn n1187_compliance_verify_surface_answers_the_kernel() {
    // The LIVE package: every row parses through the №868 parser, every
    // row digest re-verifies over the canonical serialization — the
    // exact checks `mlog compliance verify` runs per row.
    let package = read("docs/compliance/attestation-map-v1.txt");
    let mut rows = 0usize;
    for line in package.lines().filter(|l| l.starts_with("row ")) {
        let att = metalogos::compliance_pack::parse_row_line(line)
            .expect("the live package row must parse");
        assert_eq!(
            metalogos::compliance::canonical_row_digest(&att),
            att.row_digest,
            "a live row digest did not re-verify — the package would refuse the surface"
        );
        // The kernel's own verdict answers at ANY clock without panicking
        // (the surface's per-row answer).
        let _ = att.verify(0);
        let _ = att.verify(u64::MAX);
        rows += 1;
    }
    assert!(
        rows >= 40,
        "the live package lost rows ({rows}) — the C12 surface's answer would be \
         a shrunk tally (the ATTEST_MAP floor is 30, gate_037)"
    );
    // A malformed row refuses LOUDLY (never a silent pass).
    let err = metalogos::compliance_pack::parse_row_line("row deadbeef live")
        .expect_err("a truncated row must refuse");
    assert!(!err.is_empty(), "the refusal names the defect");
}

#[test]
fn n1187_taint_roster_counter_matches_the_machine_source() {
    // The SAME counting rule gen_metrics.py::_delivery_cells runs: the
    // `(`-tuple openings at depth 1 between the BEGIN/END markers ×
    // (1 + ROTATION_PASSES). The C9 surface answers THIS number; a
    // moved roster without a moved counter is red here (the counter
    // and the run must not diverge — the №956 form).
    let text = read("tests/naryad_956_delivery_forms.rs");
    let begin = text
        .find("№956 delivery roster BEGIN")
        .expect("the BEGIN marker is lost — the roster is the machine source");
    let rel_end = text[begin..]
        .find("№956 delivery roster END")
        .expect("the END marker is lost");
    let section = &text[begin..begin + rel_end];
    let cells = section.matches("\n    (\n").count();
    let rotation: usize = {
        let needle = "pub const ROTATION_PASSES: usize = ";
        let i = text.find(needle).expect("ROTATION_PASSES is lost");
        let rest = &text[i + needle.len()..];
        rest.split(';')
            .next()
            .and_then(|v| v.trim().parse::<usize>().ok())
            .expect("ROTATION_PASSES does not parse")
    };
    let programs = cells * (1 + rotation);
    // The №956 test's own counter counts the SAME roster two ways: the
    // marker-bounded section (this test) and the DELIVERY_CELLS const
    // (the mirror below — integration tests cannot import each other).
    // The two counts must agree BEFORE the multiplier: a tuple that left
    // the const but stayed inside the markers (or the reverse) is a
    // diverged roster, red here.
    assert_eq!(
        cells,
        metalogos_count_mirror(),
        "the marker-bounded cell count and the DELIVERY_CELLS const count diverged — \
         the roster is out of sync with its own machine source"
    );
    assert!(
        programs >= 150,
        "the programs-per-run counter shrank ({programs}) — a roster that lags \
         is the №904 shape again"
    );
}

/// The mirror count of the №956 test's own DELIVERY_CELLS const: the
/// file's `(`-tuple openings from the const declaration to the roster
/// END marker (integration tests cannot import each other, so the len
/// is machine-counted here; the equality with the marker-bounded
/// section is the point of the pin).
fn metalogos_count_mirror() -> usize {
    let text = read("tests/naryad_956_delivery_forms.rs");
    let begin = text
        .find("pub const DELIVERY_CELLS")
        .expect("DELIVERY_CELLS is lost");
    let end = text[begin..]
        .find("// ── №956 delivery roster END")
        .map(|e| begin + e)
        .unwrap_or(text.len());
    text[begin..end].matches("\n    (\n").count()
}

// ── 4. The blocking CI drill — the REAL binary e2e on fresh processes ──

#[test]
fn n1187_the_surface_drill_job_is_wired_blocking() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("  surface-drill:") && ci.contains("name: surface-drill (blocking)"),
        "the surface-drill job is missing from ci.yml or lost its blocking name \
         (the №1187 contract)"
    );
    assert!(
        ci.contains("cargo build -p metalogos-server --bin mlog"),
        "the drill lost the CLI build leg (the REAL binary drill)"
    );
    // The five surfaces, each on a fresh process, the verdict asserted.
    for probe in [
        "./target/debug/mlog sema types /tmp/n1187-conflict.mlog",
        "./target/debug/mlog audit taint-roster --roster tests/naryad_956_delivery_forms.rs",
        "./target/debug/mlog compliance verify docs/compliance/attestation-map-v1.txt",
        "./target/debug/mlog contract local",
        "./target/debug/mlog vertical payments",
    ] {
        assert!(
            ci.contains(probe),
            "the drill lost the surface probe «{probe}» (№1187 — every surface runs \
             on a fresh process in the blocking job)"
        );
    }
    // The negative probes: the loud refusals are part of the contract.
    for negative in [
        "./target/debug/mlog contract not-a-provider",
        "./target/debug/mlog vertical medicine",
    ] {
        assert!(
            ci.contains(negative),
            "the drill lost the negative probe «{negative}» (№1187 — the loud refusal \
             is the frozen-class contract, never a silent pass)"
        );
    }
}
