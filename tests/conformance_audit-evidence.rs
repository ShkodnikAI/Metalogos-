// ── Naryad №1170 (issue #2482, волна W-H, P2): the N2 conformance set ─
//
// conformance/audit-evidence/ — the machine-readable case battery of
// niche C9 (the audit-evidence package FORMAT, docs/spec/
// non-permeability.md v0.2 §The audit-evidence package, ADR-0247).
// The cases are DATA: this runner knows NO expectations outside the
// case files — every `expect` lives in the YAML, and a silent pass of
// a negative is the RUNNER'S failure (reported as SILENT PASS — the
// fail-closed posture of ADR-0247 §2.3).
//
// The surface driven here is the №1169 producer: the CLI
// `mlog audit evidence build|verify` over the LIVE tree (the OFFLINE
// builder rides the tree as its fixture — the №415 posture: the
// package builds where the evidence lives; the workspace checkout IS
// the tree, so `git rev-parse HEAD` and the SSOT files resolve in the
// runner's cwd). The ONE library routine (src/audit_evidence.rs) sits
// behind both CLI verbs — the battery cannot observe a drift between
// them.
//
// HONEST SCOPE (the README carries the same boundary): the battery
// checks the FORMAT and the producer's fail-closed behavior — NOT the
// substantive correctness of the quoted facts. That correctness is
// the generators' + the CI gates' burden (gate_033–046, the №735
// discipline: a fact rides with its checker); the battery only pins
// that the package QUOTES the SSOTs verbatim (case 005) and that the
// pin recomputes over the quoted parts (cases 003/011/012–016).
//
// The battery: 19 cases (11 positive/boundary + 8 negative) — the case
// count is only-up (conformance/audit-evidence/README.md; the runner
// asserts the recorded floor). Every case builds its own temp fixture
// (the №475 real-filesystem posture); the names are `audit-evidence-`
// namespaced so the battery is order-independent.

#![allow(clippy::disallowed_methods)]

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    contains: Vec<String>,
    #[serde(default)]
    not_contains: Vec<String>,
    #[serde(default)]
    sections_in_order: Vec<String>,
    #[serde(default)]
    sources: Vec<String>,
    #[serde(default)]
    digest_len: Option<usize>,
    #[serde(default)]
    bundle_absent: bool,
}

// ── the verdict check ──────────────────────────────────────────────────

fn verdict_check(case: &Case, outcome: Result<String, String>) -> Result<(), String> {
    match outcome {
        Err(msg) => {
            if case.expect.verdict != "error" {
                return Err(format!("the positive case refuses: {msg}"));
            }
            if let Some(code) = &case.expect.code {
                if !msg.contains(code.as_str()) {
                    return Err(format!(
                        "the refusal does not name the pinned code: expected {code:?} in {msg:?}"
                    ));
                }
            }
            for needle in &case.expect.not_contains {
                if msg.contains(needle.as_str()) {
                    return Err(format!("the refusal must NOT carry {needle:?}: {msg:?}"));
                }
            }
            Ok(())
        }
        Ok(payload) => {
            if case.expect.verdict == "error" {
                return Err(format!(
                    "SILENT PASS of the negative — the step succeeded: {payload}"
                ));
            }
            for needle in &case.expect.contains {
                if !payload.contains(needle.as_str()) {
                    return Err(format!("the payload lacks {needle:?}: {payload:?}"));
                }
            }
            Ok(())
        }
    }
}

// ── the mlog seam (the №1169 producer, ADR-0247 §2.4) ─────────────────

fn workspace_root() -> PathBuf {
    // the root crate's manifest dir IS the workspace root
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
        // have the binary prebuilt by `cargo test --workspace`)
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

/// The audit-evidence CLI invocation. `cwd` — where the producer
/// resolves the snapshot anchor and the SSOTs; `key` — the optional
/// METALOGOS_ATTEST_KEY fixture.
fn run_mlog_audit_evidence(
    verb_args: &[&str],
    cwd: &Path,
    key: Option<&str>,
) -> (bool, String, String) {
    let mut cmd = Command::new(mlog_bin());
    cmd.arg("audit")
        .arg("evidence")
        .args(verb_args)
        .current_dir(cwd);
    if let Some(k) = key {
        cmd.env("METALOGOS_ATTEST_KEY", k);
    } else {
        cmd.env_remove("METALOGOS_ATTEST_KEY");
    }
    let output = cmd.output().expect("failed to run mlog");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

/// The git head SHA of the tree `cwd` resolves into (the live-tree
/// anchor the package must pin).
fn git_head(cwd: &Path) -> String {
    let out = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(cwd)
        .output()
        .expect("git rev-parse HEAD must run in the workspace checkout");
    assert!(out.status.success(), "git rev-parse HEAD must succeed");
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn temp_case_dir(case_id: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "mlog_n1170_{}_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0),
        case_id
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The fixed test signing seed (a FIXTURE, not a secret — the keyed
/// companion-bundle case; the ed25519 signature is deterministic by
/// construction, so the keyed double build is byte-identical too).
const TEST_KEY_HEX: &str = "6e1170000000000000000000000000000000000000000000000000000000aa17";

// ── the build/verify fixtures ─────────────────────────────────────────

fn build_package_file(case_id: &str, key: Option<&str>) -> (PathBuf, String) {
    let dir = temp_case_dir(case_id);
    let out = dir.join("package.txt");
    let (ok, _stdout, stderr) = run_mlog_audit_evidence(
        &["build", "--out", out.to_str().unwrap()],
        &workspace_root(),
        key,
    );
    assert!(ok, "the build must succeed for {case_id}: {stderr}");
    let text = std::fs::read_to_string(&out).expect("the package file must be written");
    (out, text)
}

fn verify_package_file(package: &Path, cwd: &Path) -> (bool, String, String) {
    run_mlog_audit_evidence(&["verify", package.to_str().unwrap()], cwd, None)
}

/// Flip ONE byte INSIDE the machine-facts section (the tampered-fact
/// negative): the first digit of the quoted TGS row.
fn tamper_facts(text: &str) -> String {
    let begin = text
        .find("---BEGIN MACHINE FACTS (VERBATIM QUOTES)---")
        .expect("facts begin");
    let end = text[begin..]
        .find("---END MACHINE FACTS---")
        .expect("facts end")
        + begin;
    let flipped =
        text[begin..end].replacen("442147839441466715799120", "442147839441466715799121", 1);
    assert_ne!(text[begin..end], flipped, "the fact flip must land");
    format!("{}{}{}", &text[..begin], flipped, &text[end..])
}

/// Cut the WHOLE repro-commands section (the delimiters + the commands).
fn cut_repro_section(text: &str) -> String {
    text.lines()
        .filter(|l| {
            !l.starts_with("---BEGIN REPRO COMMANDS---")
                && !l.starts_with("---END REPRO COMMANDS---")
                && !l.starts_with("python3 scripts/gen_metrics.py")
                && !l.starts_with("cargo test --test ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Empty the evidence-index section (the delimiters stay, the content
/// is gone).
fn empty_index_section(text: &str) -> String {
    let begin = text
        .find("---BEGIN EVIDENCE INDEX (PATHS)---")
        .expect("index begin")
        + "---BEGIN EVIDENCE INDEX (PATHS)---".len()
        + 1;
    let stop = text[begin..]
        .find("---END EVIDENCE INDEX---")
        .expect("index end")
        + begin;
    let mut out = String::new();
    out.push_str(&text[..begin]);
    out.push('\n');
    out.push_str(&text[stop..]);
    out
}

/// Break the snapshot anchor on the verify side (the non-hex form).
fn break_anchor(text: &str) -> String {
    let broken = text.replacen("commit_sha: ", "commit_sha: zz", 1);
    assert_ne!(broken, text, "the anchor break must land");
    broken
}

/// Duplicate a section delimiter (the smuggled-copy form the
/// exact-once gate refuses).
fn duplicate_section(text: &str) -> String {
    let dup = text.replacen(
        "---BEGIN REPRO COMMANDS---\n",
        "---BEGIN REPRO COMMANDS---\n---BEGIN REPRO COMMANDS---\n",
        1,
    );
    assert_ne!(dup, text, "the section duplication must land");
    dup
}

// ── the ops dictionary (the ONLY runner logic — the expectations ride
//    the case files) ────────────────────────────────────────────────────

fn run_case(case: &Case) -> Result<(), String> {
    let root = workspace_root();
    let outcome: Result<String, String> = match case.op.as_str() {
        "build_happy" => {
            let (_out_path, text) = build_package_file(&case.id, None);
            Ok(text)
        }
        "build_twice" => {
            let (p1, t1) = build_package_file(&case.id, None);
            let dir = p1.parent().unwrap().to_path_buf();
            let out2 = dir.join("package-2.txt");
            let (ok, _o, e) =
                run_mlog_audit_evidence(&["build", "--out", out2.to_str().unwrap()], &root, None);
            if !ok {
                return Err(e);
            }
            let t2 = std::fs::read_to_string(&out2).map_err(|e| e.to_string())?;
            if t1 == t2 {
                Ok("byte-identical=true".to_string())
            } else {
                Err("the double build diverged".to_string())
            }
        }
        "verify_happy" => {
            let (package, _t) = build_package_file(&case.id, None);
            let (ok, stdout, stderr) = verify_package_file(&package, &root);
            if ok {
                Ok(stdout)
            } else {
                Err(stderr)
            }
        }
        "package_form" => {
            let (_p, text) = build_package_file(&case.id, None);
            let mut pos = 0usize;
            for marker in &case.expect.sections_in_order {
                let at = text[pos..]
                    .find(marker.as_str())
                    .ok_or_else(|| format!("the marker {marker:?} is missing from the artifact"))?
                    + pos;
                pos = at + marker.len();
            }
            Ok("the canonical order holds".to_string())
        }
        "facts_verbatim" => {
            let (_p, text) = build_package_file(&case.id, None);
            let begin = text
                .find("---BEGIN MACHINE FACTS (VERBATIM QUOTES)---")
                .ok_or("the facts section is missing")?
                + "---BEGIN MACHINE FACTS (VERBATIM QUOTES)---".len()
                + 1;
            let end = text[begin..]
                .find("---END MACHINE FACTS---")
                .ok_or("the facts end")?
                + begin;
            let sources: Vec<String> = case
                .expect
                .sources
                .iter()
                .map(|s| std::fs::read_to_string(root.join(s)).map_err(|e| e.to_string()))
                .collect::<Result<_, _>>()?;
            for line in text[begin..end].lines() {
                if line.trim().is_empty() {
                    continue;
                }
                if !sources.iter().any(|s| s.contains(line)) {
                    return Err(format!(
                        "the quoted fact is NOT verbatim in its SSOT: {line:?}"
                    ));
                }
            }
            Ok("every quoted row is verbatim in its SSOT".to_string())
        }
        "anchor_live" => {
            let (_p, text) = build_package_file(&case.id, None);
            let head = git_head(&root);
            let line = format!("commit_sha: {head}");
            if text.contains(&line) {
                Ok("the anchor pins the live head".to_string())
            } else {
                Err(format!(
                    "the package anchor does not equal the live head {head}"
                ))
            }
        }
        "digest_form" => {
            let (_p, text) = build_package_file(&case.id, None);
            let line = text
                .lines()
                .find(|l| l.starts_with("package_digest: "))
                .ok_or("the package_digest line is missing")?;
            let digest = line.trim_start_matches("package_digest: ").trim();
            let want = case.expect.digest_len.unwrap_or(64);
            if digest.len() == want && digest.chars().all(|c| c.is_ascii_hexdigit()) {
                Ok(format!("the pin is a {want}-hex digest"))
            } else {
                Err(format!("the pin form is wrong: {digest:?}"))
            }
        }
        "unsigned_marking" => {
            let (package_path, text) = build_package_file(&case.id, None);
            if !text.contains("signature: unsigned") {
                return Err("the honest unsigned marking is missing".to_string());
            }
            let bundle = PathBuf::from(format!(
                "{}.audit-evidence-bundle.json",
                package_path.display()
            ));
            if case.expect.bundle_absent && bundle.exists() {
                return Err(format!(
                    "the bundle file exists without a key (the case pins bundle_absent): {}",
                    bundle.display()
                ));
            }
            Ok(text)
        }
        "keyed_bundle" => {
            let (package_path, text) = build_package_file(&case.id, Some(TEST_KEY_HEX));
            let digest_line = text
                .lines()
                .find(|l| l.starts_with("package_digest: "))
                .ok_or("the package_digest line is missing")?
                .trim_start_matches("package_digest: ")
                .trim()
                .to_string();
            let bundle = PathBuf::from(format!(
                "{}.audit-evidence-bundle.json",
                package_path.display()
            ));
            let bundle_text = std::fs::read_to_string(&bundle)
                .map_err(|e| format!("the companion bundle must exist beside the package: {e}"))?;
            if !bundle_text.contains(&digest_line) {
                return Err(format!(
                    "the bundle subject does not carry the package digest pin {digest_line}"
                ));
            }
            Ok(bundle_text)
        }
        "verify_counts" => {
            let (package, _t) = build_package_file(&case.id, None);
            let (ok, stdout, stderr) = verify_package_file(&package, &root);
            if ok {
                Ok(stdout)
            } else {
                Err(stderr)
            }
        }
        "verify_recheck" => {
            let (package, _t) = build_package_file(&case.id, None);
            let (ok1, out1, e1) = verify_package_file(&package, &root);
            if !ok1 {
                return Err(e1);
            }
            let (ok2, out2, e2) = verify_package_file(&package, &root);
            if !ok2 {
                return Err(e2);
            }
            Ok(format!("re-verify {out1}{out2}"))
        }
        "verify_tamper" => {
            let dir = temp_case_dir(&case.id);
            let (_path, text) = build_package_file(&case.id, None);
            let tampered = dir.join("tampered.txt");
            std::fs::write(&tampered, tamper_facts(&text)).map_err(|e| e.to_string())?;
            let (ok, _o, stderr) = verify_package_file(&tampered, &root);
            if ok {
                Ok("the tampered package passed".to_string())
            } else {
                Err(stderr)
            }
        }
        "verify_cut_section" => {
            let dir = temp_case_dir(&case.id);
            let (_path, text) = build_package_file(&case.id, None);
            let cut = dir.join("cut.txt");
            std::fs::write(&cut, cut_repro_section(&text)).map_err(|e| e.to_string())?;
            let (ok, _o, stderr) = verify_package_file(&cut, &root);
            if ok {
                Ok("the cut package passed".to_string())
            } else {
                Err(stderr)
            }
        }
        "verify_emptied_section" => {
            let dir = temp_case_dir(&case.id);
            let (_path, text) = build_package_file(&case.id, None);
            let emptied = dir.join("emptied.txt");
            std::fs::write(&emptied, empty_index_section(&text)).map_err(|e| e.to_string())?;
            let (ok, _o, stderr) = verify_package_file(&emptied, &root);
            if ok {
                Ok("the emptied package passed".to_string())
            } else {
                Err(stderr)
            }
        }
        "verify_broken_anchor" => {
            let dir = temp_case_dir(&case.id);
            let (_path, text) = build_package_file(&case.id, None);
            let broken = dir.join("broken.txt");
            std::fs::write(&broken, break_anchor(&text)).map_err(|e| e.to_string())?;
            let (ok, _o, stderr) = verify_package_file(&broken, &root);
            if ok {
                Ok("the broken-anchor package passed".to_string())
            } else {
                Err(stderr)
            }
        }
        "verify_duplicate_section" => {
            let dir = temp_case_dir(&case.id);
            let (_path, text) = build_package_file(&case.id, None);
            let dup = dir.join("dup.txt");
            std::fs::write(&dup, duplicate_section(&text)).map_err(|e| e.to_string())?;
            let (ok, _o, stderr) = verify_package_file(&dup, &root);
            if ok {
                Ok("the duplicated-section package passed".to_string())
            } else {
                Err(stderr)
            }
        }
        "unknown_flag" => {
            let dir = temp_case_dir(&case.id);
            let out = dir.join("package.txt");
            let (ok, _o, stderr) = run_mlog_audit_evidence(
                &[
                    "build",
                    "--out",
                    out.to_str().unwrap(),
                    "--audit-evidence-unknown-flag",
                ],
                &root,
                None,
            );
            if ok {
                Ok("the unknown flag was accepted".to_string())
            } else {
                Err(stderr)
            }
        }
        "malformed_key" => {
            let dir = temp_case_dir(&case.id);
            let out = dir.join("package.txt");
            let (ok, _o, stderr) = run_mlog_audit_evidence(
                &["build", "--out", out.to_str().unwrap()],
                &root,
                Some("zz-not-hex"),
            );
            if ok {
                Ok("the malformed key was accepted".to_string())
            } else {
                Err(stderr)
            }
        }
        "missing_anchor" => {
            let dir = temp_case_dir(&case.id);
            let out = dir.join("package.txt");
            let (ok, _o, stderr) =
                run_mlog_audit_evidence(&["build", "--out", out.to_str().unwrap()], &dir, None);
            if ok {
                Ok("the unanchored build succeeded".to_string())
            } else {
                Err(stderr)
            }
        }
        other => Err(format!("case bug: the unknown op {other}")),
    };
    verdict_check(case, outcome)
}

// ── the battery driver ─────────────────────────────────────────────────

fn case_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} must exist: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("yaml"))
        .collect();
    files.sort();
    files
}

#[test]
fn n1170_conformance_audit_evidence_battery() {
    let base = Path::new("conformance/audit-evidence");
    let mut failures: Vec<String> = Vec::new();
    let mut total = 0usize;
    let mut negatives = 0usize;
    for sub in ["cases", "negative"] {
        for path in case_files(&base.join(sub)) {
            let raw = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("the case {} must read: {e}", path.display()));
            let case: Case = serde_yaml::from_str(&raw)
                .unwrap_or_else(|e| panic!("the case {} must parse: {e}", path.display()));
            total += 1;
            if case.expect.verdict == "error" {
                negatives += 1;
            }
            if let Err(why) = run_case(&case) {
                failures.push(format!("[{}] {}: {}", sub, case.id, why));
            }
        }
    }
    // the only-up case counter: the battery must reach the recorded
    // goal (19) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 19,
        "the battery shrank below the recorded goal: {total} < 19 cases"
    );
    if !failures.is_empty() {
        panic!(
            "the conformance battery FAILED ({} of {} cases):\n{}",
            failures.len(),
            total,
            failures.join("\n")
        );
    }
    eprintln!(
        "n1170 conformance/audit-evidence: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
