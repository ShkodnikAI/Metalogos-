// ── №1189 (issue #2531, волна W-AK, ADR-0250 §2.3): the party-B
// behavioural tests — the EXECUTED surface against the fact.
//
// The party B = the four slots whose read-only verdict surfaces landed
// with №1187 (PR #2536): C6, C9, C12, C13 — five facts (C13 carries
// two; the C9 TAINT_PROGRAMS_PER_RUN row is already behavioural —
// №956 — and is NOT touched here). The №956 form («the counter and
// the run must not diverge»): each test EXECUTES the slot's live
// surface machinery, counts the real outcomes of that run, and
// asserts the count against the machine fact's number read from the
// GENERATED block (docs/PLAN-SUMMARY.md — scripts/gen_metrics.py's
// own output, the counter half of the contract). A moved counter
// without a moved run is red; a moved run without a moved counter is
// red — either direction is the roster's honest failure, and the exec
// needles these tests carry (one per fact, quoted verbatim in the
// roster's exec= fields) are the №959 mutation contract's live half.
//
// WHAT EACH TEST EXECUTES (the real surface machinery, called — never
// re-implemented where a pub entry exists; the roster-formulas mirror
// the machine's OWN counting rule over the same live sources, the
// party-A precedent):
//   C6 SEMA_EXTERNAL   — the four external-artifact legs over the LIVE
//                        tree (the same formula gen_metrics.sema_external()
//                        runs: the facade + the Action + the spec page +
//                        the native CLI, each on the real existence + the
//                        live blocking-CI wiring) PLUS the EXECUTED stage-1
//                        verdict the `mlog sema types` surface answers
//                        (the conflict program warns, the clean program
//                        answers clean — the №474 discipline).
//   C9 TAINT_GENERATOR_SPACE — the SAME product rule
//                        gen_metrics.taint_generator_space() runs
//                        (№906, ADR-0217 §2): Space = T×L×S×K×Z ×
//                        Σ_{k=0..B} F^k over the LIVE anchors — the
//                        №904 roster rows, the three lane modules, the
//                        cross-checked sources, the audit's sink list +
//                        the classification's SQL positions, the
//                        escape_html sanitizer entry, the FORM_* roster
//                        and the statement budget, all read from the
//                        live files; a dead anchor zeroes the factor —
//                        the vacuous class is red. PLUS the live
//                        delivery-roster counter the `mlog audit
//                        taint-roster` surface answers (the №1187
//                        mirror form).
//   C12 REPRO_BITFORBIT — the gate_043 carriers' needles in the named
//                        live sources (the same formula) PLUS the REAL
//                        `mlog compliance verify` machinery over the
//                        live package: the №868 parse, the canonical
//                        re-digest, the kernel verdict at the
//                        consumer's clock (+ the tampered-row refusal).
//   C13 INSTITUTIONAL_READY — the ADR-0219 composition site + the
//                        gate_044 roster rows CHECKED against the live
//                        carrier files (the needle AND the sub literal,
//                        the machine's own rule) PLUS the EXECUTED
//                        `mlog contract` surface (the closed roster's
//                        report + the frozen №385 refusal).
//   C13 VERTICAL_PROFILES — the ADR-0220 composition sites + the
//                        gate_045 roster anchors CHECKED INSIDE the
//                        live seed regions (the machine's own rule)
//                        PLUS the EXECUTED `mlog vertical` surface
//                        (the self-pin verdicts over the live registry
//                        + the tampered-digest refusal).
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

fn exists(rel: &str) -> bool {
    repo_root().join(rel).is_file()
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

/// The leading integer as u128 — for the space-size facts whose value
/// exceeds usize (TAINT_GENERATOR_SPACE ≈ 4.4e20; python int on the
/// machine's side, u128 here — the value fits 2^128 with room).
fn fact_lead_u128(fact: &str) -> u128 {
    let cell = fact_cell(fact);
    let digits: String = cell.chars().skip_while(|c| !c.is_ascii_digit()).collect();
    digits
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|s| s.parse::<u128>().ok())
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

/// The bare `<covered>/<total>` pair that LEADS the value cell — the
/// form the INSTITUTIONAL_READY / VERTICAL_PROFILES cells carry
/// («12/12 items», «12/12 anchors» — no parenthesised pair).
fn fact_pair_bare(fact: &str) -> (usize, usize) {
    let cell = fact_cell(fact);
    let (a, rest) = cell
        .split_once('/')
        .unwrap_or_else(|| panic!("the GENERATED cell for {fact} carries no a/b pair: {cell}"));
    let b: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
    let a: String = a.chars().skip_while(|c| !c.is_ascii_digit()).collect();
    (
        a.trim()
            .parse()
            .unwrap_or_else(|_| panic!("the bare pair's covered count does not parse: {cell}")),
        b.parse()
            .unwrap_or_else(|_| panic!("the bare pair's total count does not parse: {cell}")),
    )
}

// ── C6 SEMA_EXTERNAL — the four legs over the live tree + the stage-1
// verdict the surface answers. ──────────────────────────────────────────

#[test]
fn n1189_c6_sema_external_executed_legs_match_the_fact() {
    // The same inputs gen_metrics.sema_external() reads — no hand list.
    let ci = read(".github/workflows/ci.yml");
    let mut counted = 0usize;
    // (а) the WASM facade: the crate + the live ci.yml build job + the smoke.
    if exists("refusal-wasm/Cargo.toml")
        && ci.contains("wasm-facade")
        && ci.contains("wasm32-unknown-unknown")
        && ci.contains("refusal-wasm/smoke.mjs")
    {
        counted += 1;
    }
    // (б) the reusable Action: action.yml + the live dogfood job. A
    // missing action.yml reads as the absent leg (the machine's own
    // parameterized form), never as a panic.
    let action_yml = fs::read_to_string(repo_root().join("action.yml")).unwrap_or_default();
    if action_yml.contains("policy-check")
        && ci.contains("policy-check-dogfood")
        && ci.contains("uses: ./")
    {
        counted += 1;
    }
    // (в) the spec page: the page + the Topics row + the S-RA pairs + the
    // live conformance runner (the pairs without a live runner are a
    // static file, not a proof).
    let sra_pairs = std::fs::read_dir(repo_root().join("tests/conformance"))
        .expect("the conformance dir is readable")
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "mlog").unwrap_or(false))
        .filter(|e| e.file_name().to_string_lossy().starts_with("sra_"))
        .count();
    if exists("docs/spec/refusal-algebra.md")
        && read("docs/spec/README.md").contains("refusal-algebra.md")
        && sra_pairs > 0
        && ci.contains("conformance (blocking)")
    {
        counted += 1;
    }
    // (г) the native CLI (№1175): the cmd_sema_policy surface + the live
    // sema-policy-cli wiring.
    let mlog = read("metalogos-server/src/bin/mlog.rs");
    if mlog.contains("fn cmd_sema_policy(")
        && ci.contains("sema-policy-cli")
        && ci.contains("mlog sema policy")
    {
        counted += 1;
    }
    assert_eq!(
        counted,
        fact_lead("SEMA_EXTERNAL"),
        "the C6 SEMA_EXTERNAL counter and the run must not diverge (the №956 form: \
         the executed four-leg scan over the live artifacts vs the GENERATED \
         counter — a dead leg lowers the run, a forged leg is uncovered)"
    );
    assert!(
        counted >= 4,
        "the external artifact legs shrank ({counted}) — the SEMA_EXTERNAL floor \
         is only-up (gate_035), never silently lower"
    );

    // The EXECUTED surface half: the stage-1 verdict the `mlog sema types`
    // surface answers — the conflict program warns (the №474 form), the
    // clean program answers clean.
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
         C6 surface would have nothing to read"
    );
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

// ── C9 TAINT_GENERATOR_SPACE — the SAME product rule over the live
// anchors + the delivery-roster counter the surface answers. ────────────

#[test]
fn n1189_c9_taint_generator_space_executed_product_matches_the_fact() {
    // The SAME rule gen_metrics.taint_generator_space() runs (№906,
    // ADR-0217 §2) — every factor READ from the live tree; the count is
    // CHECKED, not declared. A dead anchor zeroes the factor (the
    // vacuous class is a gate failure, never a pass).
    let fuzzer = read("tests/naryad_465_diff_fuzzer.rs");

    // T: the №904 roster rows between the BEGIN/END markers — the tuple
    // blocks (a `(` followed, after whitespace, by a quote, closed at
    // depth 0), every block exactly 5 string fields; a lost marker or a
    // malformed block is a loud fail-closed panic.
    let begin = fuzzer
        .find("№904 taint roster BEGIN")
        .expect("the roster marker BEGIN is lost — the machine source is unparsable");
    let rel_end = fuzzer[begin..]
        .find("№904 taint roster END")
        .expect("the roster marker END is lost");
    let section = &fuzzer[begin..begin + rel_end];
    let b = section.as_bytes();
    let mut rows: Vec<[String; 5]> = Vec::new();
    let mut i = 0usize;
    while i < b.len() {
        if b[i] == b'(' {
            let mut first = i + 1;
            while first < b.len() && b[first].is_ascii_whitespace() {
                first += 1;
            }
            if first < b.len() && b[first] == b'"' {
                let mut depth = 1i32;
                let mut j = i + 1;
                while j < b.len() && depth > 0 {
                    if b[j] == b'(' {
                        depth += 1;
                    } else if b[j] == b')' {
                        depth -= 1;
                    }
                    j += 1;
                }
                let block = &section[i + 1..j - 1];
                let fields: Vec<String> = block
                    .split('"')
                    .skip(1)
                    .step_by(2)
                    .map(|s| s.to_string())
                    .collect();
                assert_eq!(
                    fields.len(),
                    5,
                    "a roster row must carry exactly 5 fields (id, lane, source, \
                     sink, expect), got {}: {block:?}",
                    fields.len()
                );
                let row: [String; 5] = [
                    fields[0].clone(),
                    fields[1].clone(),
                    fields[2].clone(),
                    fields[3].clone(),
                    fields[4].clone(),
                ];
                rows.push(row);
                i = j;
                continue;
            }
        }
        i += 1;
    }
    let t_variants: u128 = rows.len() as u128;
    assert!(t_variants > 0, "the №904 roster parsed to ZERO rows");

    // L: the three lane modules PRESENT (a removed lane zeroes the factor).
    let lanes: [&str; 3] = [
        "src/html_label.rs",
        "src/sql_label.rs",
        "src/secret_label.rs",
    ];
    let l_lanes: u128 = if lanes.iter().all(|p| exists(p)) {
        3
    } else {
        0
    };

    // S: the roster's DISTINCT source fields, each cross-checked against
    // the live label/classification/audit files (a source the engine no
    // longer names is not a source).
    let mut anchor_text = String::new();
    for p in lanes {
        if exists(p) {
            anchor_text.push_str(&read(p));
            anchor_text.push(' ');
        }
    }
    for p in ["src/builtins_classification.rs", "src/audit.rs"] {
        if exists(p) {
            anchor_text.push_str(&read(p));
            anchor_text.push(' ');
        }
    }
    let sources: std::collections::BTreeSet<&str> = rows.iter().map(|r| r[2].as_str()).collect();
    let s_sources: u128 = if sources.iter().all(|s| anchor_text.contains(s)) {
        sources.len() as u128
    } else {
        0
    };

    // K: |SINK_FUNCTIONS| (the audit's list) + |SQL_ARG_POSITIONS| (the
    // classification's SSOT table) — parsed from the LIVE static
    // initializers, the №1117 module-level promotion read either way.
    let audit = read("src/audit.rs");
    let class_rs = read("src/builtins_classification.rs");
    let sinks = sink_list_size(&audit, "SINK_FUNCTIONS:");
    let sql_points = sql_positions_size(&class_rs);
    let k_sinks: u128 = (sinks + sql_points) as u128;
    assert!(
        k_sinks > 0,
        "the sink rosters parsed to ZERO — the dead generator is red"
    );

    // Z: the escape_html sanitizer entry stands (the Sanitized rationale).
    let z_sanitizers: u128 = u128::from(escape_html_sanitized(&class_rs));

    // F: the FORM_* roster size; B: the statement budget — both from the
    // live fuzzer source.
    let f_forms: u128 = fuzzer
        .lines()
        .filter(|l| l.starts_with("const FORM_") && l.contains(": u8"))
        .count() as u128;
    let budget_idx = fuzzer
        .find("let mut budget = ")
        .expect("the statement budget anchor is lost from the fuzzer");
    let rest = &fuzzer[budget_idx + "let mut budget = ".len()..];
    let b_budget: u128 = rest
        .split(|c: char| !c.is_ascii_digit())
        .next()
        .and_then(|v| v.parse::<u128>().ok())
        .expect("the statement budget does not parse");

    assert!(
        t_variants * l_lanes * s_sources * k_sinks * z_sanitizers * f_forms > 0,
        "a zero factor zeroes the space — the vacuous class is a gate \
         failure, never a pass (the machine's own fail-closed rule)"
    );
    let scenario_variants: u128 = t_variants * l_lanes * s_sources * k_sinks * z_sanitizers;
    let mut sequence_space: u128 = 0;
    for k in 0..=b_budget {
        let mut power: u128 = 1;
        for _ in 0..k {
            power = power.checked_mul(f_forms).expect(
                "the sequence space overflows u128 — the machine's python int \
                         and this mirror diverged",
            );
        }
        sequence_space = sequence_space
            .checked_add(power)
            .expect("the sequence space overflows u128");
    }
    let space: u128 = scenario_variants
        .checked_mul(sequence_space)
        .expect("the space overflows u128");
    assert_eq!(
        space,
        fact_lead_u128("TAINT_GENERATOR_SPACE"),
        "the C9 TAINT_GENERATOR_SPACE counter and the run must not diverge (the \
         №956 form: the executed product over the live anchors vs the GENERATED \
         counter — a moved roster without a moved product is red, and so is a \
         moved product without a moved roster)"
    );

    // The EXECUTED surface half: the live delivery-roster counter the
    // `mlog audit taint-roster` surface answers — the same rule
    // gen_metrics._delivery_cells runs (the №1187 mirror form).
    let n956 = read("tests/naryad_956_delivery_forms.rs");
    let begin = n956
        .find("№956 delivery roster BEGIN")
        .expect("the №956 roster BEGIN marker is lost");
    let rel_end = n956[begin..]
        .find("№956 delivery roster END")
        .expect("the №956 roster END marker is lost");
    let section = &n956[begin..begin + rel_end];
    let cells = section.matches("\n    (\n").count();
    let needle = "pub const ROTATION_PASSES: usize = ";
    let rot_idx = n956
        .find(needle)
        .expect("ROTATION_PASSES is lost from the №956 test");
    let rotation: usize = n956[rot_idx + needle.len()..]
        .split(';')
        .next()
        .and_then(|v| v.trim().parse::<usize>().ok())
        .expect("ROTATION_PASSES does not parse");
    let programs = cells * (1 + rotation);
    assert!(
        programs >= 150,
        "the programs-per-run counter shrank ({programs}) — the surface would \
         answer a shrunk tally"
    );
}

/// The audit's sink-list size: the quoted names inside the
/// `const (AUDIT_)?SINK_FUNCTIONS: &[&str] = &[ ... ];` initializer.
fn sink_list_size(text: &str, needle: &str) -> usize {
    let idx = text
        .find(needle)
        .unwrap_or_else(|| panic!("the {needle} anchor is lost from src/audit.rs"));
    let open = text[idx..]
        .find("&[")
        .unwrap_or_else(|| panic!("the sink initializer is malformed"));
    let after = &text[idx + open + 2..];
    let close = after
        .find("];")
        .unwrap_or_else(|| panic!("the sink initializer is unterminated"));
    after[..close].matches('"').count() / 2
}

/// The classification's SQL_ARG_POSITIONS size: the `("name", n)` pairs
/// inside the `static SQL_ARG_POSITIONS: &[(&str, usize)] = &[ ... ];`.
fn sql_positions_size(text: &str) -> usize {
    let idx = text
        .find("SQL_ARG_POSITIONS:")
        .unwrap_or_else(|| panic!("the SQL_ARG_POSITIONS anchor is lost"));
    let open = text[idx..]
        .find("&[(")
        .unwrap_or_else(|| panic!("the SQL positions initializer is malformed"));
    let after = &text[idx + open + 3..];
    let close = after
        .find("];")
        .unwrap_or_else(|| panic!("the SQL positions initializer is unterminated"));
    after[..close].matches("(\"").count()
}

/// The escape_html sanitizer entry: the BuiltClassEntry with the
/// Sanitized rationale (the :142 anchor the audit stamps read). The
/// machine's rule is a substring check ([Ss]anitiz anywhere in the
/// rationale) — the mirror reads the same literal class.
fn escape_html_sanitized(class_rs: &str) -> bool {
    let idx = match class_rs.find("BuiltClassEntry { name: \"escape_html\"") {
        Some(i) => i,
        None => return false,
    };
    let tail = &class_rs[idx..];
    let end = tail.find('}').unwrap_or(tail.len());
    let entry = &tail[..end];
    match entry.find("rationale: \"") {
        Some(r) => {
            let rationale = &entry[r + "rationale: \"".len()..];
            rationale.contains("anitiz")
        }
        None => false,
    }
}

// ── C12 REPRO_BITFORBIT — the roster + the REAL verify surface. ────────

#[test]
fn n1189_c12_repro_bitforbit_executed_verify_surface_matches_the_fact() {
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
        "the C12 REPRO_BITFORBIT counter and the run must not diverge (the №956 \
         form: the executed roster over the live carriers vs the GENERATED \
         counter — the C12 slot answers the SAME fact the C7 slot does, the \
         twin-fact table ADR-0221 §2.1)"
    );

    // The EXECUTED C12 verify surface: the exact checks `mlog compliance
    // verify` runs per row — the №868 parse, the canonical re-digest, the
    // kernel verdict at the consumer's clock. Every live row verifies.
    let package = read("docs/compliance/attestation-map-v1.txt");
    let mut verified = 0usize;
    for line in package.lines().filter(|l| l.starts_with("row ")) {
        let att = metalogos::compliance_pack::parse_row_line(line)
            .expect("the live package row must parse through the №868 parser");
        assert_eq!(
            metalogos::compliance::canonical_row_digest(&att),
            att.row_digest,
            "a live row digest did not re-verify over the canonical serialization \
             — the bit-for-bit chain broke"
        );
        // The kernel's own verdict answers at ANY clock without panicking
        // (the surface's per-row answer; a row that aged out is REPORTED,
        // not refused — the package carries no wall clock, ADR-0206 §3).
        let _ = att.verify(0);
        let _ = att.verify(u64::MAX);
        verified += 1;
    }
    assert!(
        verified >= 40,
        "the live package lost rows ({verified}) — the verify tally shrank"
    );
    // The bit-for-bit half executed: the package digest recomputes to the
    // pinned header (the №868 determinism contract).
    let pinned = package
        .lines()
        .find(|l| l.starts_with("# package_digest: "))
        .map(|l| l.trim_start_matches("# package_digest: ").trim())
        .expect("the live package carries its pinned digest header");
    let recomputed = metalogos::compliance_pack::package_digest_of(&package)
        .expect("the live package digest recomputes");
    assert_eq!(
        recomputed, pinned,
        "the bit-for-bit chain broke: the recomputed package digest does not \
         match the pinned header"
    );
    assert_eq!(
        fact_lead("REPRO_BITFORBIT"),
        wired * 10000 / total,
        "the REPRO_BITFORBIT bp cell must equal the executed share"
    );
    // The loud half: a tampered PAYLOAD field refuses (the canonical
    // re-digest diverges from the row's own digest — never a silent
    // pass). The status flip (live ↔ revoked) is the record's LEGAL
    // state change — a revocation MARKS without re-attestation, so the
    // row digest does NOT cover it (ADR-0206 §2.2); the probe therefore
    // edits the subject_digest literal, a field the canonical form DOES
    // cover.
    let first_row = package
        .lines()
        .find(|l| l.starts_with("row "))
        .expect("the package carries rows")
        .to_string();
    let tampered = flip_first_hex_after(&first_row, "subject_digest=");
    // The №868 round-trip guard refuses at PARSE time: the row whose
    // fields no longer re-digest its own row_digest is not a v1 row.
    let err = metalogos::compliance_pack::parse_row_line(&tampered).expect_err(
        "a payload-tampered row must refuse loudly — the built-in round-trip \
         digest guard never accepts a line whose fields diverge from its digest",
    );
    assert!(
        err.contains("does not re-digest"),
        "the refusal must name the digest divergence, got: {err}"
    );
}

/// Flip the first hex digit that follows `needle` — a minimal, form-legal
/// tamper of a canonical field (the row still parses; the digest cannot).
fn flip_first_hex_after(line: &str, needle: &str) -> String {
    let idx = line
        .find(needle)
        .unwrap_or_else(|| panic!("the {needle} anchor is present in the row"));
    let start = idx + needle.len();
    let mut bytes = line.as_bytes().to_vec();
    bytes[start] = if bytes[start] == b'0' { b'1' } else { b'0' };
    String::from_utf8(bytes).expect("the tamper stays valid UTF-8")
}

// ── C13 INSTITUTIONAL_READY — the composition site + the CHECKED roster
// + the contract surface. ───────────────────────────────────────────────

#[test]
fn n1189_c13_institutional_ready_executed_roster_matches_the_fact() {
    // The composition site (the №874 form): the ADR-0219 definition
    // literal stands — a dead definition zeroes the count.
    let adr = read("docs/adr/0219-institutional-contour-legal-shield.md");
    assert!(
        adr.contains("INSTITUTIONAL_READY :="),
        "the ADR-0219 definition literal is lost — the machine's composition \
         site is dead and the count must read 0, not pass"
    );
    // The roster: the gate_044 carrier rows — a row counts ONLY when the
    // needle AND the sub literal stand in the named live file (CHECKED,
    // not declared — the №894 form).
    let goals = read("scripts/ci/gate_044_goals.txt");
    let mut checked = 0usize;
    let mut total = 0usize;
    for raw in goals.lines() {
        let line = raw.trim();
        if !line.starts_with("carrier ") || !line.contains(" needle=") {
            continue;
        }
        let (head, rest) = line.split_once(" needle=").expect("the needle= split");
        let (needle, sub) = match rest.split_once(" sub=") {
            Some((n, s)) => (n, s),
            None => (rest, ""),
        };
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
        if text.contains(needle) && (sub.is_empty() || text.contains(sub)) {
            checked += 1;
        }
    }
    assert!(total >= 12, "the gate_044 roster shrank ({total})");
    assert_eq!(
        (checked, total),
        fact_pair_bare("INSTITUTIONAL_READY"),
        "the C13 INSTITUTIONAL_READY counter and the run must not diverge (the \
         №956 form: the executed roster over the live carriers vs the GENERATED \
         counter — an emptied section un-checks its item)"
    );

    // The EXECUTED C13а surface: the closed roster's deterministic report
    // answers; the unknown name refuses with the frozen №385 class.
    let contract = metalogos::provider_contract::contract_for_name("local")
        .expect("local is a full-right roster member");
    assert!(
        contract
            .report()
            .starts_with("provider-contract: name=local"),
        "the deterministic report form drifted"
    );
    let err = metalogos::provider_contract::contract_for_name("not-a-provider")
        .expect_err("the unknown name must refuse");
    assert!(
        err.contains("LLM_PROVIDER_UNAVAILABLE"),
        "the refusal must ride the frozen №385 class, got: {err}"
    );
}

// ── C13 VERTICAL_PROFILES — the composition sites + the CHECKED seed
// regions + the vertical surface. ───────────────────────────────────────

#[test]
fn n1189_c13_vertical_profiles_executed_roster_matches_the_fact() {
    // The composition sites (the №874/№918/№921 form): the ADR-0220
    // definition literal + the live consumption (the verdict fn, the
    // digest-pin refusal, the registry, both seeds).
    let adr = read("docs/adr/0220-vertical-profiles.md");
    let vertical_rs = read("src/vertical.rs");
    assert!(
        adr.contains("VERTICAL_PROFILES :=")
            && vertical_rs.contains("pub fn vertical_verdict")
            && vertical_rs.contains("vertical: vertical digest pin mismatch")
            && vertical_rs.contains("pub fn vertical_registry")
            && vertical_rs.contains("seed_payments()")
            && vertical_rs.contains("seed_public_sector()"),
        "a vertical composition site is dead — the count must read 0, not pass"
    );
    // The roster: the gate_045 carrier rows — the needle AND the sub
    // literal must stand INSIDE the named seed region of the live file
    // (the machine's own region-scoped rule; a removed seeding un-checks
    // its rows).
    let goals = read("scripts/ci/gate_045_goals.txt");
    let mut checked = 0usize;
    let mut total = 0usize;
    for raw in goals.lines() {
        let line = raw.trim();
        if !line.starts_with("carrier ") || !line.contains(" needle=") {
            continue;
        }
        let (head, rest) = line.split_once(" needle=").expect("the needle= split");
        let (needle, sub) = match rest.split_once(" sub=") {
            Some((n, s)) => (n, s),
            None => (rest, ""),
        };
        let region = head
            .split("region=")
            .nth(1)
            .map(|r| r.trim().to_string())
            .unwrap_or_default();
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
        let in_region = if region.is_empty() {
            Some(text.clone())
        } else {
            seed_region(&text, &region)
        };
        let Some(region_text) = in_region else {
            continue; // a missing seed region reads unchecked — the honest RED
        };
        if region_text.contains(needle) && (sub.is_empty() || region_text.contains(sub)) {
            checked += 1;
        }
    }
    assert!(total >= 12, "the gate_045 roster shrank ({total})");
    assert_eq!(
        (checked, total),
        fact_pair_bare("VERTICAL_PROFILES"),
        "the C13 VERTICAL_PROFILES counter and the run must not diverge (the \
         №956 form: the executed roster over the live seed regions vs the \
         GENERATED counter — an emptied mandatory_contours drops the subs)"
    );

    // The EXECUTED C13б surface: the self-pin verdicts over the live
    // registry answer ok for every registered profile; the tampered
    // declared digest refuses with the module's own class.
    use metalogos::vertical::{vertical_registry, vertical_verdict, VerticalDeclaration};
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

/// The seed-region slice (the machine's own `_vertical_region` rule):
/// from the marker to the next top-level function definition.
fn seed_region(text: &str, marker: &str) -> Option<String> {
    let idx = text.find(marker)?;
    let start = idx + marker.len();
    let tail = &text[start..];
    let ends: Vec<usize> = [tail.find("\nfn "), tail.find("\npub fn ")]
        .into_iter()
        .flatten()
        .map(|p| p + start)
        .collect();
    let end = ends.iter().min().copied().unwrap_or(text.len());
    Some(text[idx..end].to_string())
}
