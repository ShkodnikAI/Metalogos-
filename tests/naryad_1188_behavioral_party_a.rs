// ── №1188 (issue #2530, волна W-AK, ADR-0250 §2.1): the party-A
// behavioural tests — the EXECUTED surface against the fact.
//
// The party A = the nine slots whose user surfaces are already live
// (the roster: builtin ×7, cli ×1, declaration ×1): C1/C2/C3/C4×2/C5/
// C7/C8/C10/C11 — ten facts. The №956 form («the counter and the run
// must not diverge»): each test EXECUTES the slot's live surface
// machinery, counts the real outcomes of that run, and asserts the
// count against the machine fact's number read from the GENERATED
// block (docs/PLAN-SUMMARY.md — scripts/gen_metrics.py's own output,
// the counter half of the contract). A moved counter without a moved
// run is red; a moved run without a moved counter is red — either
// direction is the roster's honest failure, and the exec needles these
// tests carry (one per fact, quoted verbatim in the roster's exec=
// fields) are the №959 mutation contract's live half.
//
// WHAT EACH TEST EXECUTES (the real surface machinery, called — never
// re-implemented):
//   C1 ATTEST_MAP      — the №868 package parser over the LIVE package
//                        (`compliance_pack::parse_row_line`, the
//                        built-in round-trip digest guard) — the same
//                        machinery `mlog compliance verify` runs;
//                        outcome = the structurally parsed LIVE rows.
//   C2 GRANT_COVERAGE  — the capability layer's own SSOT iteration
//                        (`BUILTIN_CLASSES` + `disposition()` + the
//                        three pub rosters) + the MCP decision-site
//                        needles — the same three sources the run-time
//                        grant gate reads; outcome = the disposed and
//                        covered carriers.
//   C3 PROVENANCE_SHARE— the REAL boundary functions the I/O builtins
//                        call (`provenance::ingest` / `gate_emit` over
//                        `PROVENANCE_CARRIERS`) — outcome = the live
//                        manifests the boundary produced, one per
//                        registered carrier.
//   C4 LICENSED_FLOOR /
//      PASSPORT_FRESH  — the REAL passport table (`all_passports()`,
//                        the BACKEND_REGISTRY 1:1 mirror that refuses a
//                        non-constructing entry) + the module's own
//                        freshness rule (`is_fresh` over `today_utc`);
//                        outcome = the licensed and fresh passports.
//   C5 OFFLINE_SUITE   — the gate_039 roster over the REAL filesystem:
//                        every offline=yes check must BE a real test
//                        file (the executed offline suite in CI);
//                        outcome = the checks with their files on disk.
//   C7 REPRO_BITFORBIT — the gate_043 carriers' needles in the named
//                        live sources (the same formula) PLUS the REAL
//                        digest chain over the live package
//                        (`package_digest_of` recomputes the pinned
//                        package digest; `verify_row_digests` re-derives
//                        every row) — the bit-for-bit half executed.
//   C8 REPLAY_MATCH    — the REAL replay machinery: two traces built
//                        through `DecisionTrace::new` (the two
//                        registered carriers run_program@tw/@vm of the
//                        gate_041 roster), reconciled through
//                        `replay_gate` — outcome = the verified
//                        reconciliations (+ the tampered-claim refusal).
//   C10 JURISDICTION_
//       MATRIX         — the REAL compiled matrix (`seed_matrix()`) —
//                        outcome = the jurisdictions with live rules,
//                        the gate_040 roster codes among them.
//   C11 APPROVAL_
//       COVERAGE       — the REAL approval gate over the HUMAN_OVERSIGHT
//                        roster: refuse without a verified mandate, issue
//                        the host-verified mandate, allow — outcome = the
//                        covered carrier (the serial test: the mandate
//                        store is process-global env).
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

// ── the counter half: the GENERATED block (gen_metrics.py's own output).

fn generated_plan() -> String {
    let plan = read("docs/PLAN-SUMMARY.md");
    let begin = plan
        .find("<!-- BEGIN GENERATED NUMBERS")
        .expect("the GENERATED block BEGIN marker is lost from PLAN-SUMMARY");
    let end = plan[begin..]
        .find("<!-- END GENERATED NUMBERS -->")
        .expect("the GENERATED block END marker is lost from PLAN-SUMMARY");
    plan[begin..begin + end].to_string()
}

/// The value cell of the fact's GENERATED row (the counter).
fn fact_cell(fact: &str) -> String {
    let plan = generated_plan();
    let needle = format!("| {fact} —");
    let line = plan
        .lines()
        .find(|l| l.starts_with(&needle))
        .unwrap_or_else(|| {
            panic!("the GENERATED row for {fact} is lost — the counter half is gone")
        });
    line.split('|')
        .nth(2)
        .expect("the GENERATED row carries a value cell")
        .trim()
        .to_string()
}

/// The leading integer of the value cell (the bp share or the count).
fn fact_lead(fact: &str) -> usize {
    let cell = fact_cell(fact);
    let digits: String = cell.chars().skip_while(|c| !c.is_ascii_digit()).collect();
    digits
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or_else(|| {
            panic!("the GENERATED cell for {fact} carries no leading number: {cell}")
        })
}

/// The `(covered/total)` pair of the value cell (the №900 form).
fn fact_pair(fact: &str) -> (usize, usize) {
    let cell = fact_cell(fact);
    let open = cell.find('(').unwrap_or_else(|| {
        panic!("the GENERATED cell for {fact} carries no (covered/total) pair: {cell}")
    });
    let close = cell[open..]
        .find(')')
        .unwrap_or_else(|| panic!("the GENERATED cell for {fact} has an unclosed pair"));
    let pair = &cell[open + 1..open + close];
    let (a, b) = pair
        .split_once('/')
        .unwrap_or_else(|| panic!("the GENERATED pair for {fact} is not covered/total: {pair}"));
    (
        a.trim().parse().expect("the covered count parses"),
        b.trim().parse().expect("the total count parses"),
    )
}

// ── C1 ATTEST_MAP — the №868 parser over the LIVE package. ─────────────

#[test]
fn n1188_c1_attest_map_executed_package_surface_matches_the_fact() {
    let package = read("docs/compliance/attestation-map-v1.txt");
    let mut live = 0usize;
    let mut total = 0usize;
    for line in package.lines().filter(|l| l.starts_with("row ")) {
        total += 1;
        // The REAL surface machinery: the №868 parser (its built-in
        // round-trip guard refuses a row that does not re-digest from
        // its own fields). The status half is the package's own field.
        let parsed = metalogos::compliance_pack::parse_row_line(line)
            .expect("the live package row must parse through the №868 parser");
        let status_live = line.split(' ').nth(2) == Some("live");
        if status_live {
            assert!(
                !parsed.revoked,
                "a live-marked row parsed revoked — the package contradicts itself"
            );
            live += 1;
        }
    }
    assert!(
        total >= 40,
        "the live package lost rows ({total}) — the structural parse must never shrink silently"
    );
    assert_eq!(
        live,
        fact_lead("ATTEST_MAP"),
        "the C1 ATTEST_MAP counter and the run must not diverge (the №956 form: the \
         executed №868 parser over the live package vs the GENERATED counter)"
    );
    assert!(
        live <= total,
        "the live count exceeds the structurally parsed rows — the package contradicts itself"
    );
}

// ── C2 GRANT_COVERAGE — the capability layer's own SSOT. ───────────────

#[test]
fn n1188_c2_grant_coverage_executed_capability_layer_matches_the_fact() {
    use metalogos::builtins_classification::Reversibility;
    use metalogos::capability::{BASELINE_STANDARD, GRANT_ALWAYS, PROFILE_PERMIT_SHARP};

    // The REAL SSOT iteration: the classification table the run-time
    // gate reads (no hand list — the №845 negative control (а)).
    let carriers: Vec<&str> = metalogos::builtins_classification::BUILTIN_CLASSES
        .iter()
        .filter(|e| e.class.reversibility == Reversibility::Irreversible)
        .map(|e| e.name)
        .collect();
    assert!(!carriers.is_empty(), "the classification lost its carriers");
    // The REAL disposition function over every carrier (the capability
    // layer's own resolution — every irreversible carrier disposes).
    for name in &carriers {
        assert!(
            metalogos::capability::disposition(name).is_some(),
            "the capability layer does not dispose over the irreversible carrier {name}"
        );
    }
    // The covered half: the three pub rosters (the same membership the
    // machine counts).
    let covered = carriers
        .iter()
        .filter(|n| {
            GRANT_ALWAYS.contains(n)
                || PROFILE_PERMIT_SHARP.contains(n)
                || BASELINE_STANDARD.contains(n)
        })
        .count();
    // The MCP class unit: the gateway's DECISION SITE needles (the same
    // literals the machine checks — the gateway stops demanding the
    // grant decision, the class is uncovered).
    let mcp = read("metalogos-server/src/mcp_server.rs");
    let mcp_site =
        mcp.contains("lookup_active_covering(&action_scope)") && mcp.contains("\"mcp:{}\"");
    let total = carriers.len() + 1; // + the MCP irreversible-tool class
    let covered_total = covered + usize::from(mcp_site);
    assert_eq!(
        (covered_total, total),
        fact_pair("GRANT_COVERAGE"),
        "the C2 GRANT_COVERAGE counter and the run must not diverge (the №956 form: \
         the executed capability layer over the classification SSOT vs the GENERATED \
         counter)"
    );
    assert_eq!(
        fact_lead("GRANT_COVERAGE"),
        covered_total * 10000 / total,
        "the GRANT_COVERAGE bp cell must equal the executed share"
    );
}

// ── C3 PROVENANCE_SHARE — the REAL boundary functions. ─────────────────

#[test]
fn n1188_c3_provenance_share_executed_boundary_matches_the_fact() {
    use metalogos::builtins_classification::Role;
    use metalogos::provenance::{gate_emit, ingest, Direction, PROVENANCE_CARRIERS};

    let mut produced = 0usize;
    let total = PROVENANCE_CARRIERS.len();
    for spec in PROVENANCE_CARRIERS {
        // The classified half: the carrier IS a Source/Sink carrier of
        // the classification SSOT (a forged registry name is uncovered).
        let class = metalogos::builtins_classification::classify(spec.name)
            .unwrap_or_else(|| panic!("the registry carrier {} is not classified", spec.name));
        assert!(
            matches!(class.role, Role::Source | Role::Sink),
            "the registry carrier {} is not a Source/Sink carrier: {:?}",
            spec.name,
            class.role
        );
        // The EXECUTED boundary: the real function the I/O builtins call
        // (the manifest is the live record — digest pinned, revision
        // monotone). Ingress records on entry, egress through the gate.
        let bytes = format!("n1188 party-A boundary probe for {}", spec.name);
        let outcome = match spec.direction {
            Direction::Ingress => ingest(spec.name, bytes.as_bytes()),
            Direction::Egress => gate_emit(spec.name, bytes.as_bytes()),
        };
        let manifest = outcome
            .unwrap_or_else(|e| panic!("the boundary record for {} refused: {e}", spec.name));
        assert_eq!(manifest.carrier, spec.name);
        assert!(
            !manifest.record_digest.is_empty(),
            "a boundary record without its digest is not a record of the map"
        );
        produced += 1;
    }
    assert_eq!(
        (produced, total),
        fact_pair("PROVENANCE_SHARE"),
        "the C3 PROVENANCE_SHARE counter and the run must not diverge (the №956 form: \
         the executed boundary manifests vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("PROVENANCE_SHARE"),
        produced * 10000 / total,
        "the PROVENANCE_SHARE bp cell must equal the executed share"
    );
}

// ── C4 LICENSED_FLOOR + PASSPORT_FRESH — the REAL passport table. ──────

#[test]
fn n1188_c4_licensed_floor_executed_passport_table_matches_the_fact() {
    use metalogos::backends::LicenseClass;
    // The REAL table: all_passports() constructs a passport per registry
    // entry and REFUSES a non-constructing one (the 1:1 №838 discipline).
    let passports = metalogos::model_passport::all_passports();
    let licensed = passports
        .iter()
        .filter(|p| {
            matches!(
                p.license,
                LicenseClass::Osi | LicenseClass::NonOsi | LicenseClass::Restrictive
            ) && !p.license_note.trim().is_empty()
        })
        .count();
    let total = passports.len();
    assert!(total >= 20, "the passport table shrank ({total})");
    assert_eq!(
        (licensed, total),
        fact_pair("LICENSED_FLOOR"),
        "the C4 LICENSED_FLOOR counter and the run must not diverge (the №956 form: \
         the executed passport table vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("LICENSED_FLOOR"),
        licensed * 10000 / total,
        "the LICENSED_FLOOR bp cell must equal the executed share"
    );
}

#[test]
fn n1188_c4_passport_fresh_executed_freshness_rule_matches_the_fact() {
    let passports = metalogos::model_passport::all_passports();
    // The module's OWN freshness rule (the 180-day window, inclusive) —
    // the same rule the machine's counter applies to the same table.
    let today = metalogos::model_passport::today_utc();
    let fresh = passports.iter().filter(|p| p.is_fresh(&today)).count();
    let total = passports.len();
    assert_eq!(
        (fresh, total),
        fact_pair("PASSPORT_FRESH"),
        "the C4 PASSPORT_FRESH counter and the run must not diverge (the №956 form: \
         the executed freshness rule over the live table vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("PASSPORT_FRESH"),
        fresh * 10000 / total,
        "the PASSPORT_FRESH bp cell must equal the executed share"
    );
}

// ── C5 OFFLINE_SUITE — the roster over the REAL filesystem. ────────────

#[test]
fn n1188_c5_offline_suite_executed_check_files_match_the_fact() {
    let goals = read("scripts/ci/gate_039_goals.txt");
    let mut offline = 0usize;
    let mut total = 0usize;
    for raw in goals.lines() {
        let line = raw.trim();
        if !line.starts_with("check ") {
            continue;
        }
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() != 3 || (parts[2] != "offline=yes" && parts[2] != "offline=no") {
            panic!("a malformed gate_039 roster row: {line}");
        }
        total += 1;
        // The existence half over the REAL filesystem: the declared
        // check must BE a real test file (the forged row is uncovered —
        // the declaration alone never counts).
        if parts[2] == "offline=yes" {
            let in_tests = repo_root()
                .join("tests")
                .join(format!("{}.rs", parts[1]))
                .is_file();
            let in_server = repo_root()
                .join("metalogos-server/tests")
                .join(format!("{}.rs", parts[1]))
                .is_file();
            if in_tests || in_server {
                offline += 1;
            }
        }
    }
    assert!(total >= 15, "the gate_039 roster shrank ({total})");
    assert_eq!(
        (offline, total),
        fact_pair("OFFLINE_SUITE"),
        "the C5 OFFLINE_SUITE counter and the run must not diverge (the №956 form: \
         the executed roster over the real check files vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("OFFLINE_SUITE"),
        offline * 10000 / total,
        "the OFFLINE_SUITE bp cell must equal the executed share"
    );
}

// ── C7 REPRO_BITFORBIT — the roster needles + the REAL digest chain. ───

#[test]
fn n1188_c7_repro_bitforbit_executed_digest_chain_matches_the_fact() {
    // The roster half: the same source, the same formula — the carrier
    // rows of gate_043 and their needles in the named live sources.
    let goals = read("scripts/ci/gate_043_goals.txt");
    let mut wired = 0usize;
    let mut total = 0usize;
    for raw in goals.lines() {
        let line = raw.trim();
        if !line.starts_with("carrier ") || !line.contains(" needle=") {
            continue;
        }
        let (head, needle) = line.split_once(" needle=").expect("the needle= split");
        let fields: std::collections::HashMap<&str, &str> = head
            .split_whitespace()
            .skip(1)
            .filter_map(|p| p.split_once('='))
            .collect();
        if fields.get("wired") != Some(&"yes") || !fields.contains_key("file") {
            continue;
        }
        total += 1;
        let text = read(fields["file"]);
        if text.contains(needle) {
            wired += 1;
        }
    }
    assert!(total >= 11, "the gate_043 roster shrank ({total})");
    assert_eq!(
        (wired, total),
        fact_pair("REPRO_BITFORBIT"),
        "the C7 REPRO_BITFORBIT counter and the run must not diverge (the №956 form: \
         the executed roster over the live carriers vs the GENERATED counter)"
    );
    // The EXECUTED bit-for-bit half: the real digest chain over the live
    // package — the recomputed package digest equals the pinned one, and
    // every row re-derives its claim digest (the №868 determinism
    // contract; the same machinery the packaging surface runs).
    let package = read("docs/compliance/attestation-map-v1.txt");
    let pinned = package
        .lines()
        .find(|l| l.starts_with("# package_digest: "))
        .map(|l| l.trim_start_matches("# package_digest: ").trim())
        .expect("the live package carries its pinned digest header");
    let recomputed = metalogos::compliance_pack::package_digest_of(&package)
        .expect("the live package digest recomputes");
    assert_eq!(
        recomputed, pinned,
        "the bit-for-bit chain broke: the recomputed package digest does not match \
         the pinned header — the package is not reproducible"
    );
    let verified = metalogos::compliance_pack::verify_row_digests(&package)
        .expect("every row digest re-verifies");
    assert_eq!(
        verified,
        fact_lead("ATTEST_MAP"),
        "the row-digest re-verification must cover every live attestation row"
    );
    assert_eq!(
        fact_lead("REPRO_BITFORBIT"),
        wired * 10000 / total,
        "the REPRO_BITFORBIT bp cell must equal the executed share"
    );
}

// ── C8 REPLAY_MATCH — the REAL replay machinery over both carriers. ────

#[test]
fn n1188_c8_replay_match_executed_reconciliation_matches_the_fact() {
    use metalogos::decision_trace::{
        replay_gate, DecisionCarrier, DecisionTrace, DecisionTraceLog,
    };

    // The two registered carriers (the gate_041 roster: run_program@tw,
    // run_program@vm) — REAL traces through the producer constructor.
    let input = "a".repeat(64);
    let mut log = DecisionTraceLog::new();
    let mut claims = Vec::new();
    for decision in ["run_program@tw", "run_program@vm"] {
        let trace = DecisionTrace::new(
            decision,
            DecisionCarrier::Language,
            std::slice::from_ref(&input),
            "local",
            "mock-1",
            "provider-1",
            &[],
            &[],
            &[],
            &["b".repeat(64)],
            1_700_000_000,
        )
        .expect("the party-A trace constructs");
        log.append(trace.clone()).expect("the record appends");
        claims.push(trace);
    }
    // The EXECUTED reconciliation: the real replay gate verifies each
    // registered carrier's claim against the record.
    let mut verified = 0usize;
    for claim in &claims {
        replay_gate(&claim.decision, Some(claim), &log)
            .unwrap_or_else(|e| panic!("the replay gate refused {} : {e}", claim.decision));
        verified += 1;
    }
    // The loud half: a tampered claim refuses at verify (the digest does
    // not re-derive) — the contract never reconciles an edited claim.
    let tampered = DecisionTrace::new(
        "run_program@tw",
        DecisionCarrier::Language,
        std::slice::from_ref(&input),
        "local",
        "mock-1",
        "provider-1",
        &[],
        &[],
        &[],
        &["c".repeat(64)],
        1_700_000_000,
    )
    .expect("the tampered claim constructs");
    assert!(
        replay_gate(&tampered.decision, Some(&tampered), &log).is_err(),
        "a claim that was never recorded reconciled — the REPLAY_MATCH contract is broken"
    );
    assert_eq!(
        (verified, claims.len()),
        fact_pair("REPLAY_MATCH"),
        "the C8 REPLAY_MATCH counter and the run must not diverge (the №956 form: the \
         executed reconciliations over both registered carriers vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("REPLAY_MATCH"),
        verified * 10000 / claims.len(),
        "the REPLAY_MATCH bp cell must equal the executed share"
    );
}

// ── C10 JURISDICTION_MATRIX — the REAL compiled matrix. ────────────────

#[test]
fn n1188_c10_jurisdiction_matrix_executed_seed_matrix_matches_the_fact() {
    use metalogos::jurisdiction::seed_matrix;

    // The REAL matrix: the compiled seed the declaration/policy surfaces
    // consume (the rules issued through the append-only matrix).
    let matrix = seed_matrix();
    let jurisdictions = matrix.jurisdictions();
    let live = jurisdictions
        .iter()
        .filter(|j| !matrix.rules_for(j).is_empty())
        .count();
    // The roster half: the gate_040 codes must BE in the live matrix.
    let goals = read("scripts/ci/gate_040_goals.txt");
    let mut roster = 0usize;
    for raw in goals.lines() {
        let line = raw.trim();
        if let Some(code) = line.strip_prefix("jurisdiction ") {
            roster += 1;
            assert!(
                jurisdictions.contains(&code),
                "the roster code {code} carries no live rules in the compiled matrix — \
                 the forged row is uncovered (the №888 rule)"
            );
        }
    }
    assert!(roster >= 3, "the gate_040 roster shrank ({roster})");
    assert_eq!(
        (live, roster),
        fact_pair("JURISDICTION_MATRIX"),
        "the C10 JURISDICTION_MATRIX counter and the run must not diverge (the №956 \
         form: the executed seed matrix vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("JURISDICTION_MATRIX"),
        live,
        "the JURISDICTION_MATRIX count cell must equal the live jurisdictions"
    );
}

// ── C11 APPROVAL_COVERAGE — the REAL gate over the roster carrier. ─────

#[test]
#[serial_test::serial]
fn n1188_c11_approval_coverage_executed_gate_matches_the_fact() {
    use metalogos::builtins_classification::Reversibility;

    // The roster: the HUMAN_OVERSIGHT class (the machine's roster SSOT).
    let roster = metalogos::approval::HUMAN_OVERSIGHT;
    // The classified half: every roster carrier IS an irreversible
    // carrier of the classification SSOT.
    for name in roster {
        let class = metalogos::builtins_classification::classify(name)
            .unwrap_or_else(|| panic!("the roster carrier {name} is not classified"));
        assert_eq!(
            class.reversibility,
            Reversibility::Irreversible,
            "the roster carrier {name} is not irreversible — the class is forged"
        );
    }
    // The store is process-global env: isolate (the conformance_approval
    // pattern — the caller's value restored).
    let saved = std::env::var("METALOGOS_MANDATE_STORE").ok();
    let dir = tempfile::tempdir().expect("the temp store dir");
    std::env::set_var("METALOGOS_MANDATE_STORE", dir.path().join("mandates.json"));
    fn run_roster(roster: &[&str]) -> Result<usize, String> {
        let mut covered = 0usize;
        for name in roster {
            // The loud half FIRST: without a verified mandate the gate
            // refuses BEFORE the action (fail-closed, never a silent pass).
            assert!(
                metalogos::approval::authorize_overseen_call(name, false).is_err(),
                "the carrier {name} opened WITHOUT a verified mandate — the approval \
                 gate is broken (ADR-0211 §3)"
            );
            // The counted class is born OUTSIDE the program: the host
            // issuance ritual (the same function `mlog approve` runs).
            metalogos::approval::mandate_issue_verified(
                "party-a-drill",
                &format!("carrier:{name}"),
                600,
            )
            .unwrap_or_else(|e| panic!("the host issuance for {name} refused: {e}"));
            // The EXECUTED gate: the verified mandate opens the carrier —
            // the covered outcome.
            metalogos::approval::authorize_overseen_call(name, false)
                .unwrap_or_else(|e| panic!("the verified mandate did not open {name}: {e}"));
            covered += 1;
        }
        Ok(covered)
    }
    let outcome = run_roster(roster);
    match saved {
        Some(v) => std::env::set_var("METALOGOS_MANDATE_STORE", v),
        None => std::env::remove_var("METALOGOS_MANDATE_STORE"),
    }
    let covered = outcome.expect("the C11 executed gate ran");
    assert_eq!(
        (covered, roster.len()),
        fact_pair("APPROVAL_COVERAGE"),
        "the C11 APPROVAL_COVERAGE counter and the run must not diverge (the №956 \
         form: the executed gate over the roster carrier vs the GENERATED counter)"
    );
    assert_eq!(
        fact_lead("APPROVAL_COVERAGE"),
        covered * 10000 / roster.len(),
        "the APPROVAL_COVERAGE bp cell must equal the executed share"
    );
}
