// ── tests/naryad_1129_rsi_docs_sync.rs ───────────────────────────────
// Naryad №1129 (issue #2341, P2, [docs]; the RSI-1 wave «Субстрат»
// post-wave docs-sync — the REALITY 6.30 convention, the №698
// precedent). The wave is merged (№1116–№1128); the sync must keep the
// DOCUMENTED claims equal to the machine facts. The contracts pinned
// here:
#![allow(clippy::disallowed_methods)]
// The №475 fs_gate ratchet: this suite READS docs/examples fixtures
// for assertions by design — the allow is scoped to this file (the
// tests/run_leak_suite.rs precedent).
// 1. THE EXAMPLE PARSES AND COMPILES on both lanes: the end-to-end
//    night loop (examples/rsi/nightly_promoter.mlog) is executable
//    documentation, not prose — the TW compile, the VM compile and the
//    shared semantic check all accept it (the DEFAULT build: the RSI
//    calls ride the declared-but-not-dispatched pattern, the fail-closed
//    shadow №748 keeps its refusal for the driven path).
// 2. THE HONEST HEADER: the three notes ride the example itself — the
//    code-layer promote requires the OPERATOR approve (I6,
//    [RSI_PROMOTE_NO_APPROVAL]); a MOCK run is NOT evidence
//    (ADR-0112); the folder is OUTSIDE the golden scan (the
//    non-recursive top-level scan — tests/golden.rs,
//    tests/run_leak_suite.rs).
// 3. THE FOLDER README repeats the golden-scan note — the honest
//    visibility, nothing "hidden" in an unscanned folder.
// 4. THE LIMITATIONS MATRIX: LIM-RSI-1..5 live in
//    docs/limitations.md (the plan §6 slots, only-up); the LIM-RSI-7
//    slot has NO matrix row (the dispatch rule: do not fill it with an
//    invention); LIM-RSI-6/8 appear only as the pointers to their live
//    places (the №1120 refusal class, the leak-corpus reserved slot).
// 5. THE ADR-0240 WAVE-FACT RECONCILIATION: §5 carries the I1–I7
//    invariant table (mechanism → refusal → naryad) and the loud notes
//    (the R1 addendum absent from main; [RSI_FREEZE_BYPASS] reserved,
//    not firing).
// 6. THE REFERENCE SWEEP: all EIGHT [RSI_*] refusal classes are named
//    in REFERENCE.md — the documented vocabulary equals the machine
//    vocabulary (the wave's §3.7/§3.8/§3.9/§4.21/§5.20 surface).
// 7. THE LLMS INDEX: the new rows link to files that EXIST in the tree
//    (the agent-index gate's link invariant, pinned locally).

use std::fs;
use std::path::PathBuf;

fn repo_root() -> PathBuf {
    // The test lives at <repo>/tests/; the tree root is one level up.
    let mut p = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    p.push("tests");
    assert!(p.is_dir(), "the CARGO_MANIFEST_DIR/tests layout moved");
    p.pop();
    p
}

fn read(path: &str) -> String {
    let full = repo_root().join(path);
    fs::read_to_string(&full).unwrap_or_else(|e| panic!("{} unreadable: {}", path, e))
}

// ── 1. The example is real on both lanes ─────────────────────────────

#[test]
fn n1129_example_parses_and_checks_and_compiles_both_lanes() {
    let src = read("examples/rsi/nightly_promoter.mlog");
    let declarations = metalogos::parser::parse(&src)
        .map_err(|e| format!("parse error: {}", e))
        .expect("the night-loop example must parse");

    // The SHARED semantic check (the same circuit `mlog check` runs):
    // the gate contract (№1126), the seal harvest (№1119), the sandbox
    // contract (№1123 opts) and the full audit accept the program on
    // the DEFAULT build.
    let analysis = metalogos::semantic::check_program(&declarations);
    assert!(
        analysis.errors.is_empty(),
        "the night-loop example must pass the shared check, got: {:?}",
        analysis.errors
    );

    // The TW lane compiles (the reference walk's front half).
    let mut tw = metalogos::compiler::Compiler::new();
    tw.compile(declarations.clone()).expect("the TW compile");

    // The VM lane compiles (the wire half).
    let mut comp = metalogos::compiler::Compiler::new();
    let program = comp.compile(declarations).expect("the VM compile");
    // The gate contract rides the wire (the №1126 parity surface): one
    // gate, the audit_pass pin, the operator approve (I6) and the
    // sim_env promote shadow (№1120's typed word INSIDE the gate's
    // promote block — the top-level `shadow` declarations would ride
    // `program.shadow_sources`; the gate-harvested word rides the
    // gate's own wire struct).
    assert_eq!(
        program.gate_decls.len(),
        1,
        "exactly one gate declaration expected on the wire"
    );
    let gate = &program.gate_decls[0];
    assert_eq!(gate.name, "NightlyGate");
    assert_eq!(gate.security.as_deref(), Some("audit_pass"));
    let promote = gate
        .promote
        .as_ref()
        .expect("the promote block on the wire");
    assert_eq!(promote.approve.as_deref(), Some("operator"));
    assert_eq!(
        promote.source.as_deref(),
        Some("sim_env"),
        "the promote shadow source must be the typed sim_env word (№1120)"
    );
}

// ── 2. The honest header rides the example ───────────────────────────

#[test]
fn n1129_example_header_carries_the_three_honest_notes() {
    let src = read("examples/rsi/nightly_promoter.mlog");
    // (1) the operator approve (I6) — the refusal class named;
    assert!(
        src.contains("OPERATOR approve") && src.contains("[RSI_PROMOTE_NO_APPROVAL]"),
        "the header must pin the I6 operator-approve note with the refusal class"
    );
    // (2) the mock is not evidence (ADR-0112) — the typed words named;
    assert!(
        src.contains("NOT EVIDENCE") && src.contains("ADR-0112") && src.contains("sim_env"),
        "the header must pin the ADR-0112 mock-is-not-evidence note"
    );
    // (3) the folder is outside the golden scan — both runners named.
    assert!(
        src.contains("OUTSIDE THE GOLDEN SCAN") && src.contains("NON-recursively"),
        "the header must pin the non-recursive golden-scan note"
    );
    // The genesis anchor rides verbatim (the empty-chain first promote).
    assert!(
        src.contains("029b77af21de95ae4bfaed679dbd6300b277934f9b4878ff1972c8e2b8418ff9"),
        "the parent cert on the empty chain is the genesis anchor verbatim"
    );
}

// ── 3. The folder README repeats the visibility note ─────────────────

#[test]
fn n1129_folder_readme_documents_the_scan_boundary() {
    let readme = read("examples/rsi/README.md");
    assert!(
        readme.contains("OUTSIDE the golden scan") && readme.contains("NON-recursively"),
        "the README must carry the non-recursive scan note"
    );
    assert!(
        readme.contains("naryad_1129_rsi_docs_sync"),
        "the README must point at the parse pin (this test)"
    );
    // And the scan runners themselves keep the documented boundary.
    let golden = read("tests/golden.rs");
    assert!(
        golden.contains("read_dir(examples_dir)"),
        "golden.rs scans the top level only (the non-recursive posture)"
    );
}

// ── 4. The limitations matrix: LIM-RSI-1..5, the empty slot 7 ────────

#[test]
fn n1129_limitations_carry_lim_rsi_1_to_5_and_slot_7_stays_empty() {
    let lim = read("docs/limitations.md");
    for slot in 1..=5 {
        assert!(
            lim.contains(&format!("| LIM-RSI-{} |", slot)),
            "LIM-RSI-{} must have its matrix row (the plan §6 slot)",
            slot
        );
    }
    // The slot 7 is defined by NEITHER the plan nor the R1 naryads: no
    // matrix row exists for it (the only mentions are the loud note).
    assert!(
        !lim.contains("| LIM-RSI-7 |"),
        "LIM-RSI-7 must NOT gain a matrix row (do not fill it with an invention)"
    );
    assert!(
        lim.contains("LIM-RSI-7"),
        "the empty-slot note must stay loud in the limitations file"
    );
    // The 6/8 pointers name their live places.
    assert!(
        lim.contains("[LIM-RSI-6]") && lim.contains("examples/leak/README.md"),
        "LIM-RSI-6/8 are the pointers to the №1120 class and the corpus slot"
    );
}

// ── 5. The ADR-0240 wave-fact reconciliation ─────────────────────────

#[test]
fn n1129_adr_0240_carries_the_invariant_table_and_loud_notes() {
    let adr = read("docs/adr/0240-rsi-contour-and-ratchet.md");
    // The §5 section exists.
    assert!(
        adr.contains("## 5. RSI-1 \"Substrate\" — the wave fact"),
        "the wave-fact reconciliation section must exist"
    );
    // All seven invariants have their rows.
    for inv in 1..=7 {
        assert!(
            adr.contains(&format!("| I{} — ", inv)),
            "the invariant I{} row must be in the ADR table",
            inv
        );
    }
    // The naryad mapping matches the dispatch (the spot checks).
    for marker in ["№1117", "№1124", "№1125", "№1119, №1126", "№1127", "№1128"] {
        assert!(
            adr.contains(marker),
            "the naryad mapping must name {}",
            marker
        );
    }
    // The loud reconciliation notes.
    assert!(
        adr.contains("ABSENT from main"),
        "the R1-addendum absence must stay loud"
    );
    assert!(
        adr.contains("RESERVED") && adr.contains("[RSI_FREEZE_BYPASS]"),
        "the reserved freeze-bypass name must stay loud (the №1128 honest scope)"
    );
}

// ── 6. The REFERENCE sweep: the eight [RSI_*] classes ────────────────

#[test]
fn n1129_reference_names_all_eight_rsi_classes() {
    let reference = read("REFERENCE.md");
    for class in [
        "[RSI_CLEARANCE_LOOSENING]",
        "[RSI_SELF_GRANT]",
        "[RSI_HOLDOUT_SEALED]",
        "[RSI_AUDIT_BYPASS]",
        "[RSI_UNVERIFIED_TRAINING]",
        "[RSI_BUDGET_ESCAPE]",
        "[RSI_LINEAGE_BREAK]",
        "[RSI_PROMOTE_NO_APPROVAL]",
    ] {
        assert!(
            reference.contains(class),
            "REFERENCE.md must name {} (the documented vocabulary = the machine vocabulary)",
            class
        );
    }
    // The corpus floors state (№1128) — the §5.20 sweep stays truthful.
    assert!(
        reference.contains("86 negatives / 37 positives"),
        "the §5.20 floors must state the №1128 fact"
    );
}

// ── 7. The llms index rows link to existing files ─────────────────────

#[test]
fn n1129_llms_rows_link_to_existing_files() {
    let llms = read("llms.txt");
    assert!(
        llms.contains("docs/adr/0240-rsi-contour-and-ratchet.md"),
        "llms.txt must index the ADR-0240"
    );
    assert!(
        llms.contains("examples/rsi/README.md"),
        "llms.txt must index the examples/rsi folder"
    );
    // The link invariant (the agent-index gate §6): the targets exist.
    assert!(
        repo_root()
            .join("docs/adr/0240-rsi-contour-and-ratchet.md")
            .is_file(),
        "the ADR-0240 link target must exist"
    );
    assert!(
        repo_root().join("examples/rsi/README.md").is_file(),
        "the examples/rsi link target must exist"
    );
    assert!(
        repo_root()
            .join("examples/rsi/nightly_promoter.mlog")
            .is_file(),
        "the example must exist"
    );
    assert!(
        repo_root()
            .join("examples/rsi/fixtures/holdout_nightly.tsv")
            .is_file(),
        "the committed holdout fixture must exist (the seal harvest resolves it)"
    );
}
