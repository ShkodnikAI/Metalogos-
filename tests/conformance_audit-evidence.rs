// ── Naryad №1170 (issue #2482, волна W-H, P2): the N2 conformance set ──
//
// conformance/audit-evidence/ — the machine-readable case battery of
// the audit-evidence package FORMAT (docs/spec/non-permeability.md
// v0.2 §The audit-evidence package + ADR-0247: the five parts in the
// fixed canonical order, the SHA-256 digest pin, the determinism
// contract, the fail-closed refusals). The cases are DATA: this
// runner knows NO expectations outside the case files — the fixture
// SSOT bytes, the index paths, the tamper needles and the expected
// refusal words ride the probes — and a silent pass of a negative is
// the RUNNER'S failure (SILENT PASS — the fail-closed posture of the
// C1–C12 sets).
//
// The reference implementation driven here: the №1169 producer kernel
// `src/audit_evidence.rs` (the ONE assembly routine — `build_package`,
// `verify_package`, `evidence_bundle`) and, for the
// `producer_unknown_flag` op, the REAL `mlog` CLI binary (the
// on-demand build seam of the C12 registry battery). The kernel tests
// inside `src/audit_evidence.rs` pin the same refusals at
// construction time; this battery pins the FORMAT contract seams over
// the case DATA, not the runtime.
//
// The battery: 27 cases (10 positive/boundary + 17 negative) — the
// case count is only-up (conformance/audit-evidence/README.md; the
// plan's ≥50-per-set metric is the year-scale N2 line, not this first
// battery + its red-team round).
//
// Honest boundary (the README contract, recorded not silenced): the
// battery checks the FORMAT and the producer, NOT the content
// correctness of the facts — that burden rides the generators + the
// CI gates gate_033–046 (the №735 discipline).

#![allow(clippy::disallowed_methods)]

use metalogos::audit_evidence::{
    build_package, evidence_bundle, verify_package, FACTS_BEGIN, FACTS_END, INDEX_BEGIN, INDEX_END,
    REPRO_BEGIN, REPRO_END,
};
use serde::Deserialize;
use serde_yaml::Value as Yaml;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The recorded only-up floor of the set (README v2: 27 cases — the
/// №1170 battery + the red-team round negatives: docs/audits/
/// red-team-2026-12-31-n1170/ answered by the executor's additive
/// refusals).
const CASE_FLOOR: usize = 27;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    // the spec_norm citation stays YAML-ONLY: the runner never reads it
    op: String,
    #[serde(default)]
    probes: Vec<Yaml>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    err_contains: Vec<String>,
    #[serde(default)]
    contains: Vec<String>,
    #[serde(default)]
    not_contains: Vec<String>,
    #[serde(default)]
    facts_len: Option<usize>,
    #[serde(default)]
    index_len: Option<usize>,
    #[serde(default)]
    repro_len: Option<usize>,
    #[serde(default)]
    digest_len: Option<usize>,
    #[serde(default)]
    bundle_digest_len: Option<usize>,
    #[serde(default)]
    exit_code: Option<i32>,
    #[serde(default)]
    digest_matches_build: Option<bool>,
    #[serde(default)]
    counts_match_build: Option<bool>,
    #[serde(default)]
    byte_identical: Option<bool>,
    #[serde(default)]
    digest_matches: Option<bool>,
}

// ── the probe extraction ───────────────────────────────────────────────

fn probe_str(p: &Yaml, key: &str) -> String {
    p.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
        .to_string()
}

fn probe_bool(p: &Yaml, key: &str) -> bool {
    p.get(key).and_then(|v| v.as_bool()).unwrap_or(false)
}

fn probe_str_list(p: &Yaml, key: &str) -> Vec<String> {
    p.get(key)
        .and_then(|v| v.as_sequence())
        .map(|seq| {
            seq.iter()
                .map(|x| x.as_str().unwrap_or_default().to_string())
                .collect()
        })
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
}

// ── the fixture seam (the case DATA → the build inputs) ────────────────

/// The fs probe over the case's OWN index paths (the kernel stays
/// pure: the fixture tree is exactly the paths the case lists).
fn fixture_probe(paths: &[String]) -> impl Fn(&str) -> bool + '_ {
    move |p: &str| paths.iter().any(|x| x == p)
}

struct Fixture {
    commit_sha: String,
    version: String,
    grammar_rev: String,
    metrics: String,
    property: String,
    paths: Vec<String>,
    signed: bool,
}

fn fixture_from(p: &Yaml) -> Fixture {
    Fixture {
        commit_sha: probe_str(p, "commit_sha"),
        version: probe_str(p, "version"),
        grammar_rev: probe_str(p, "grammar_rev"),
        metrics: probe_str_list(p, "metrics_lines").join("\n"),
        property: probe_str(p, "property_line"),
        paths: probe_str_list(p, "index_paths"),
        signed: probe_bool(p, "signed"),
    }
}

impl Fixture {
    fn build(&self) -> Result<metalogos::audit_evidence::EvidencePackage, String> {
        let probe = fixture_probe(&self.paths);
        build_package(
            &self.commit_sha,
            &self.version,
            &self.grammar_rev,
            &self.metrics,
            &self.property,
            &self.paths,
            &probe,
            self.signed,
        )
    }

    fn build_unsigned(&self) -> Result<metalogos::audit_evidence::EvidencePackage, String> {
        let probe = fixture_probe(&self.paths);
        build_package(
            &self.commit_sha,
            &self.version,
            &self.grammar_rev,
            &self.metrics,
            &self.property,
            &self.paths,
            &probe,
            false,
        )
    }
}

fn seed_from_hex(hex: &str) -> [u8; 32] {
    let bytes = hex.as_bytes();
    assert_eq!(bytes.len(), 64, "probe bug: the seed must be 64 hex chars");
    let mut out = [0u8; 32];
    for (i, pair) in bytes.chunks(2).enumerate() {
        let hi = (pair[0] as char).to_digit(16).expect("probe bug: hex hi") as u8;
        let lo = (pair[1] as char).to_digit(16).expect("probe bug: hex lo") as u8;
        out[i] = hi * 16 + lo;
    }
    out
}

fn is_64_hex(s: &str) -> bool {
    s.len() == 64
        && s.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
}

// ── the section surgery helpers (generic over the markers) ─────────────

fn cut_whole_section(text: &str, begin: &str, end: &str) -> String {
    let start = text
        .find(begin)
        .unwrap_or_else(|| panic!("setup bug: the section begin {begin:?} is absent"));
    let stop = text[start..].find(end).expect("setup bug: the section end") + start + end.len();
    format!("{}{}", &text[..start], &text[stop..])
}

fn empty_section(text: &str, begin: &str, end: &str) -> String {
    let start = text
        .find(begin)
        .unwrap_or_else(|| panic!("setup bug: the section begin {begin:?} is absent"))
        + begin.len()
        + 1;
    let stop = text[start..].find(end).expect("setup bug: the section end") + start;
    // The delimiters stay, the inner bytes are gone (the kernel-test
    // form of №1169).
    format!("{}\n{}", &text[..start], &text[stop..])
}

fn cut_inside_section(text: &str, begin: &str, end: &str, needle: &str) -> String {
    let start = text
        .find(begin)
        .unwrap_or_else(|| panic!("setup bug: the section begin {begin:?} is absent"))
        + begin.len()
        + 1;
    let stop = text[start..].find(end).expect("setup bug: the section end") + start;
    let inner = text[start..stop].replacen(needle, "", 1);
    assert_ne!(
        inner,
        text[start..stop],
        "setup bug: the cut needle must land inside the section"
    );
    format!("{}{}{}", &text[..start], inner, &text[stop..])
}

fn duplicate_section(text: &str, begin: &str, end: &str) -> String {
    let start = text
        .find(begin)
        .unwrap_or_else(|| panic!("setup bug: the section begin {begin:?} is absent"));
    let stop = text[start..].find(end).expect("setup bug: the section end") + start + end.len();
    format!("{}\n{}{}", &text[..stop], &text[start..stop], &text[stop..])
}

// ── the mlog CLI seam (the REAL producer surface, the C12 pattern) ─────

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn target_dir() -> PathBuf {
    std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| workspace_root().join("target"))
}

fn mlog_bin() -> PathBuf {
    let bin = target_dir().join("debug").join("mlog");
    if !bin.exists() {
        // the on-demand build (the direct `cargo test --test
        // conformance_audit-evidence` path; the workspace-wide CI jobs
        // have the binary prebuilt by the workspace build)
        let status = Command::new("cargo")
            .args([
                "build",
                "-p",
                "metalogos-server",
                "--bin",
                "mlog",
                "--quiet",
            ])
            .current_dir(workspace_root())
            .status()
            .unwrap_or_else(|e| panic!("failed to spawn cargo build -p metalogos-server: {}", e));
        assert!(status.success(), "mlog build failed");
    }
    bin
}

fn run_mlog(args: &[String]) -> (i32, String, String) {
    let output = Command::new(mlog_bin())
        .args(args)
        .output()
        .expect("failed to run the mlog binary");
    (
        output.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

// ── the ops vocabulary (the closed set) ────────────────────────────────

fn require_cond(name: &str, present: Option<bool>, holds: bool) -> Result<(), String> {
    if present == Some(true) && !holds {
        return Err(format!("the pinned condition `{}` does not hold", name));
    }
    Ok(())
}

/// The shared positive tail: the count/length/needle checks against the
/// case's `expect` — the runner reads NO fixed values of its own.
fn check_positive(case: &Case, payload: &str, digest: &str) -> Result<String, String> {
    for needle in &case.expect.contains {
        if !payload.contains(needle.as_str()) {
            return Err(format!("the payload lacks {needle:?}: {payload:?}"));
        }
    }
    for needle in &case.expect.not_contains {
        if payload.contains(needle.as_str()) {
            return Err(format!("the payload must NOT carry {needle:?}"));
        }
    }
    if case.expect.digest_len.is_some() && !is_64_hex(digest) {
        return Err(format!("the digest is not the 64-hex form: {digest}"));
    }
    Ok(format!("ok (digest {}…)", &digest[..8]))
}

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // ── the positives: Err = the format refused a conforming input
        "build_fixture" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the build case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build()?;
            if let Some(n) = case.expect.facts_len {
                if pkg.facts.len() != n {
                    return Err(format!(
                        "the package carries {} facts, the case pins {}",
                        pkg.facts.len(),
                        n
                    ));
                }
            }
            if let Some(n) = case.expect.index_len {
                if pkg.index.len() != n {
                    return Err(format!(
                        "the package carries {} index entries, the case pins {}",
                        pkg.index.len(),
                        n
                    ));
                }
            }
            if let Some(n) = case.expect.repro_len {
                if pkg.repro.len() != n {
                    return Err(format!(
                        "the package carries {} repro commands, the case pins {}",
                        pkg.repro.len(),
                        n
                    ));
                }
            }
            check_positive(case, &pkg.package, &pkg.package_digest)
        }
        "consumer_recheck" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the recheck case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build()?;
            let re = verify_package(&pkg.package)?;
            require_cond(
                "digest_matches_build",
                case.expect.digest_matches_build,
                re.package_digest == pkg.package_digest,
            )?;
            require_cond(
                "counts_match_build",
                case.expect.counts_match_build,
                re.facts.len() == pkg.facts.len()
                    && re.index.len() == pkg.index.len()
                    && re.repro.len() == pkg.repro.len(),
            )?;
            check_positive(case, &pkg.package, &pkg.package_digest)
        }
        "double_build_identity" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the double-build case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let a = fx.build()?;
            let b = fx.build()?;
            require_cond(
                "byte_identical",
                case.expect.byte_identical,
                a.package == b.package,
            )?;
            require_cond(
                "digest_matches",
                case.expect.digest_matches,
                a.package_digest == b.package_digest,
            )?;
            // The keyed double build is byte-identical too, and the pin
            // is marking-free (the marking line is not part of the pin).
            if probe_bool(p, "pin_free_of_marking") {
                let unsigned = fx.build_unsigned()?;
                if unsigned.package_digest != a.package_digest {
                    return Err(
                        "the pin is marking-dependent — the marking must stay OUTSIDE the pin"
                            .to_string(),
                    );
                }
            }
            check_positive(case, &a.package, &a.package_digest)
        }
        "bundle_subject_pin" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the bundle case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build()?;
            let seed = seed_from_hex(&probe_str(p, "seed_hex"));
            let (bundle, bundle_digest) = evidence_bundle(&pkg.package_digest, &seed)?;
            // The subject IS the package digest pin (the op's semantic).
            if !bundle.contains(&pkg.package_digest) {
                return Err("the bundle subject does not pin the package digest".to_string());
            }
            if let Some(n) = case.expect.bundle_digest_len {
                if !is_64_hex(&bundle_digest) {
                    return Err(format!(
                        "the bundle digest is not the {n}-hex form: {bundle_digest}"
                    ));
                }
            }
            for needle in &case.expect.contains {
                if !bundle.contains(needle.as_str()) {
                    return Err(format!("the bundle lacks {needle:?}"));
                }
            }
            Ok(format!("ok (bundle digest {}…)", &bundle_digest[..8]))
        }
        "bundle_double_identity" => {
            let p = case.probes.first().ok_or_else(|| {
                "case bug: the bundle-identity case carries no probes".to_string()
            })?;
            let fx = fixture_from(p);
            let pkg = fx.build()?;
            let seed = seed_from_hex(&probe_str(p, "seed_hex"));
            let (a, da) = evidence_bundle(&pkg.package_digest, &seed)?;
            let (b, db) = evidence_bundle(&pkg.package_digest, &seed)?;
            require_cond(
                "byte_identical",
                case.expect.byte_identical,
                a == b && da == db,
            )?;
            Ok(format!(
                "ok (bundle digest {}…, double build identical)",
                &da[..8]
            ))
        }
        "static_fact" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let token = probe_str(p, "contains");
                let text = std::fs::read_to_string(workspace_root().join(&file))
                    .map_err(|e| format!("the file {file} is unreadable: {e}"))?;
                if !text.contains(&token) {
                    return Err(format!("refused: {file} carries no `{token}`"));
                }
            }
            Ok("the static facts hold".to_string())
        }
        // ── the negatives: Ok = the WRONG claim HOLDS (a SILENT PASS is
        // the runner's failure), Err = the honest refusal ─────────────
        "verify_tamper" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the tamper case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build().expect("setup bug: the honest build refused");
            let scenario = probe_str(p, "scenario");
            let needle = probe_str(p, "needle");
            let tampered = match scenario.as_str() {
                "fact_flip" => {
                    let replacement = probe_str(p, "replacement");
                    let flipped = pkg.package.replacen(&needle, &replacement, 1);
                    assert_ne!(flipped, pkg.package, "setup bug: the flip must land");
                    flipped
                }
                "fact_row_cut" => cut_inside_section(&pkg.package, FACTS_BEGIN, FACTS_END, &needle),
                "index_entry_cut" => {
                    cut_inside_section(&pkg.package, INDEX_BEGIN, INDEX_END, &needle)
                }
                other => panic!("case bug: unknown tamper scenario {other}"),
            };
            negative_matrix(case, &scenario, verify_package(&tampered))
        }
        "verify_section_fault" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the section case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build().expect("setup bug: the honest build refused");
            let scenario = probe_str(p, "scenario");
            let broken = match scenario.as_str() {
                "section_cut" => cut_whole_section(&pkg.package, REPRO_BEGIN, REPRO_END),
                "emptied_section" => empty_section(&pkg.package, INDEX_BEGIN, INDEX_END),
                other => panic!("case bug: unknown section scenario {other}"),
            };
            negative_matrix(case, &scenario, verify_package(&broken))
        }
        "verify_anchor_fault" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the anchor case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let scenario = probe_str(p, "scenario");
            match scenario.as_str() {
                // The anchor form broken AFTER the build — the consumer
                // recheck refuses (the 40/64-hex form).
                "anchor_form_at_verify" => {
                    let pkg = fx.build().expect("setup bug: the honest build refused");
                    let broken_form = probe_str(p, "broken_form");
                    let broken = pkg.package.replacen(&pkg.commit_sha, &broken_form, 1);
                    assert_ne!(broken, pkg.package, "setup bug: the anchor break must land");
                    negative_matrix(case, &scenario, verify_package(&broken))
                }
                // The anchor that does not resolve refuses AT THE BUILD,
                // BEFORE the assembly (ADR-0247 §2.3).
                "anchor_unresolvable_at_build" => {
                    let bad = probe_str(p, "bad_anchor");
                    let outcome = build_package(
                        &bad,
                        &fx.version,
                        &fx.grammar_rev,
                        &fx.metrics,
                        &fx.property,
                        &fx.paths,
                        &fixture_probe(&fx.paths),
                        fx.signed,
                    )
                    .map(|_| ());
                    negative_matrix(case, &scenario, outcome)
                }
                other => panic!("case bug: unknown anchor scenario {other}"),
            }
        }
        "verify_duplicate_section" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the duplicate case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build().expect("setup bug: the honest build refused");
            let which = probe_str(p, "which");
            let (begin, end) = match which.as_str() {
                "facts" => (FACTS_BEGIN, FACTS_END),
                "index" => (INDEX_BEGIN, INDEX_END),
                "repro" => (REPRO_BEGIN, REPRO_END),
                other => panic!("case bug: unknown section {other}"),
            };
            let doubled = duplicate_section(&pkg.package, begin, end);
            negative_matrix(case, &which, verify_package(&doubled))
        }
        "build_fault" => {
            // The №1170 red-team round: the fixture already carries the
            // poison (a CR byte or a section marker inside a QUOTED row
            // — the case DATA); the build must refuse it (the producer
            // delivers nothing its own recheck refuses).
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the build-fault case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let scenario = probe_str(p, "scenario");
            match scenario.as_str() {
                "crlf_ssot" | "marker_in_fact" => {}
                other => panic!("case bug: unknown build-fault scenario {other}"),
            }
            negative_matrix(case, &scenario, fx.build().map(|_| ()))
        }
        "verify_structural_fault" => {
            // The №1170 red-team round F3–F6: the strict-form refusals —
            // the mutations below keep the PIN intact (the bytes ride
            // OUTSIDE the pinned parts), so only the canonical-form gate
            // can catch them.
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the structural case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let pkg = fx.build().expect("setup bug: the honest build refused");
            let scenario = probe_str(p, "scenario");
            let broken = match scenario.as_str() {
                // A section moved out of the fixed order (the RT p36).
                "reorder" => {
                    let istart = pkg
                        .package
                        .find(INDEX_BEGIN)
                        .unwrap_or_else(|| panic!("setup bug: the index begin is absent"));
                    let istop = pkg.package[istart..]
                        .find(INDEX_END)
                        .expect("setup bug: the index end")
                        + istart
                        + INDEX_END.len();
                    let index_span = pkg.package[istart..istop].to_string();
                    let without = format!("{}{}", &pkg.package[..istart], &pkg.package[istop..]);
                    let fpos = without
                        .find(FACTS_BEGIN)
                        .unwrap_or_else(|| panic!("setup bug: the facts begin is absent"));
                    format!("{}{}{}", &without[..fpos], index_span, &without[fpos..])
                }
                // Junk between the repro END marker and the digest (RT p40).
                "junk_gap" => pkg.package.replacen(
                    "package_digest: ",
                    "ATTACKER WAS HERE\npackage_digest: ",
                    1,
                ),
                // A duplicated anchor field line (RT p32).
                "dup_commit_sha" => pkg.package.replacen(
                    "package_digest: ",
                    "commit_sha: abababababababababababababababababababab\npackage_digest: ",
                    1,
                ),
                // The marking word flipped to an unknown word (RT p37).
                "sig_word" => pkg
                    .package
                    .replacen("signature: unsigned", "signature: signed", 1),
                // Trailing bytes at EOF (RT p44).
                "trailing_ws" => format!("{}   ", pkg.package),
                other => panic!("case bug: unknown structural scenario {other}"),
            };
            assert_ne!(broken, pkg.package, "setup bug: the mutation must land");
            negative_matrix(case, &scenario, verify_package(&broken))
        }
        "build_missing_fact" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the missing-fact case carries no probes".to_string())?;
            let fx = fixture_from(p);
            let prefix = probe_str(p, "drop_prefix");
            let metrics = fx
                .metrics
                .lines()
                .filter(|l| !l.starts_with(&prefix))
                .collect::<Vec<_>>()
                .join("\n");
            let outcome = build_package(
                &fx.commit_sha,
                &fx.version,
                &fx.grammar_rev,
                &metrics,
                &fx.property,
                &fx.paths,
                &fixture_probe(&fx.paths),
                fx.signed,
            )
            .map(|_| ());
            negative_matrix(case, "missing_fact", outcome)
        }
        "producer_unknown_flag" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the CLI case carries no probes".to_string())?;
            let args = probe_str_list(p, "args");
            let (code, stdout, stderr) = run_mlog(&args);
            let pinned_exit = case.expect.exit_code.unwrap_or(2);
            if code == 0 {
                return Ok(format!(
                    "SILENT PASS — the unknown flag was ACCEPTED (stdout {stdout:?})"
                ));
            }
            if code != pinned_exit {
                return Ok(format!(
                    "the refusal does not match the pinned form: exit {code} (pinned {pinned_exit}), stderr {stderr:?}"
                ));
            }
            let missing = case
                .expect
                .err_contains
                .iter()
                .filter(|n| !stderr.contains(n.as_str()) && !stdout.contains(n.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            if !missing.is_empty() {
                return Ok(format!(
                    "the refusal does not name the expected form {missing:?}: {stderr:?}"
                ));
            }
            let first = stderr.lines().next().unwrap_or_default().to_string();
            Err(format!("refused (exit {code}): {first}"))
        }
        other => Err(format!("case bug: unknown op {other}")),
    }
}

/// The negative claim matrix: `Err` = the honest refusal carrying every
/// pinned needle; `Ok` = the silent pass / the wrong-form refusal —
/// the matrix fails the case.
fn negative_matrix<T>(
    case: &Case,
    scenario: &str,
    outcome: Result<T, String>,
) -> Result<String, String> {
    match outcome {
        Err(e) => {
            let missing = case
                .expect
                .err_contains
                .iter()
                .filter(|n| !e.contains(n.as_str()))
                .cloned()
                .collect::<Vec<_>>();
            if missing.is_empty() {
                Err(format!(
                    "refused ({scenario}): {}",
                    e.lines().next().unwrap_or_default()
                ))
            } else {
                Ok(format!(
                    "the refusal does not name the expected form {missing:?}: {e:?}"
                ))
            }
        }
        Ok(_) => Ok(format!(
            "SILENT PASS — the negative ({scenario}) was ACCEPTED — the format must refuse"
        )),
    }
}

// ── the walk + the verdict matrix ──────────────────────────────────────

fn load_cases(dir: &Path) -> Vec<(PathBuf, Case)> {
    let mut out = Vec::new();
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} is unreadable: {}", dir.display(), e))
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().map(|x| x == "yaml").unwrap_or(false))
        .collect();
    entries.sort_by_key(|e| e.file_name());
    for e in entries {
        let text = std::fs::read_to_string(e.path())
            .unwrap_or_else(|err| panic!("{} is unreadable: {}", e.path().display(), err));
        let case: Case = serde_yaml::from_str(&text)
            .unwrap_or_else(|err| panic!("{} is not a valid case: {}", e.path().display(), err));
        out.push((e.path(), case));
    }
    out
}

#[test]
fn n1170_the_audit_evidence_conformance_battery() {
    let base = Path::new("conformance/audit-evidence");
    let positives = load_cases(&base.join("cases"));
    let negatives = load_cases(&base.join("negative"));
    assert!(
        positives.len() + negatives.len() >= CASE_FLOOR,
        "the only-up floor: the set carries {} cases, the recorded floor is {}",
        positives.len() + negatives.len(),
        CASE_FLOOR
    );

    let mut failures: Vec<String> = Vec::new();
    for (path, case) in &positives {
        let outcome = run_case(case);
        match (outcome, case.expect.verdict.as_str()) {
            (Ok(detail), "ok") => println!("ok   {} — {}", case.id, detail),
            (Err(msg), "ok") => failures.push(format!(
                "{}: DIVERGED (the format refused a conforming input): {}",
                path.display(),
                msg
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }
    for (path, case) in &negatives {
        let outcome = run_case(case);
        match (outcome, case.expect.verdict.as_str()) {
            (Err(detail), "error") => println!("ref  {} — {}", case.id, detail),
            (Ok(_detail), "error") => failures.push(format!(
                "{}: SILENT PASS (the negative was accepted — the format must refuse)",
                path.display()
            )),
            (outcome, verdict) => failures.push(format!(
                "{}: case bug (the outcome {:?} against the expect verdict `{}`)",
                path.display(),
                outcome,
                verdict
            )),
        }
    }

    assert!(
        failures.is_empty(),
        "the conformance battery failed ({} divergences):\n{}",
        failures.len(),
        failures.join("\n")
    );
}
