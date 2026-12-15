// ── Naryad №1094 (issue #2283, wave N-1, P2): the N2 conformance set ──
//
// conformance/build/ — the machine-readable case battery of niche C7
// (the registry package path + the release digest chain,
// docs/spec/reproducible-build.md v0.1 + ADR-0218). The cases are
// DATA: this runner knows NO expectations outside the case files —
// every `expect` lives in the YAML, and a silent pass of a negative is
// the RUNNER'S failure (SILENT PASS — the fail-closed posture of the
// C1–C6 sets).
//
// The reference implementation driven here: the mlogpkg CLI (the signed
// package kernel — pack/keygen/sign/verify over the canonical digest
// document, ADR-0218 §2.2; the same binary the №910/№911 tests drive),
// the roster registry `scripts/ci/gate_043_goals.txt` (№912 — the
// machine fact the spec's definition reads), the live release contour
// `.github/workflows/release.yml` (the digest-chain wiring literals)
// and the сверка-скрипт `conformance/build/verify_release.sh` (the
// executable form of the spec's ≤10-command instruction). The GNU
// `sha256sum` binary drives the download-step mismatch refusal for
// real. The live lockfile-determinism pin is
// `mlogpkg/tests/naryad_198_lockfile_determinism.rs` — this battery
// pins the FORMAT contract seams, not the release infrastructure.
//
// The battery: 32 cases (20 positive/boundary + 12 negative) — the case
// count is only-up (the conformance/build/README.md contract; the
// issue's goal is the сверка-скрипт + ≥10 cases — exceeded by the first
// battery; the plan's ≥50-per-set metric is the year-scale N2 line).

#![allow(clippy::disallowed_methods)]

use serde::Deserialize;
use serde_yaml::Value as Yaml;
use sha2::{Digest, Sha256};
use std::io::BufRead;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The recorded only-up floor of the set (README v1: 32 cases).
const CASE_FLOOR: usize = 32;

// ── the case schema (the YAML contract) ────────────────────────────〰️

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
}

// ── the probe extraction ─────────────────────────────────────────────

fn probe_str(p: &Yaml, key: &str) -> String {
    p.get(key)
        .and_then(|v| v.as_str())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key))
        .to_string()
}

fn probe_usize(p: &Yaml, key: &str) -> usize {
    p.get(key)
        .and_then(|v| v.as_u64())
        .unwrap_or_else(|| panic!("probe bug: the probe needs `{}`", key)) as usize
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

// ── the file seam ────────────────────────────────────────────────────

fn read_repo_file(rel: &str) -> Result<String, String> {
    std::fs::read_to_string(rel).map_err(|e| format!("the file {} is unreadable: {}", rel, e))
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut h = Sha256::new();
    h.update(bytes);
    hex::encode(h.finalize())
}

// ── the mlogpkg seam (the signed package kernel, ADR-0218 §2.2) ──────

fn workspace_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn target_dir() -> PathBuf {
    std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| workspace_root().join("target"))
}

fn mlogpkg_bin() -> PathBuf {
    let bin = target_dir().join("debug").join("mlogpkg");
    if !bin.exists() {
        // the on-demand build (the direct `cargo test --test
        // conformance_build` path; the workspace-wide CI jobs have the
        // binary prebuilt by `cargo test --workspace`).
        let status = Command::new("cargo")
            .args(["build", "-p", "mlogpkg", "--quiet"])
            .current_dir(workspace_root())
            .status()
            .unwrap_or_else(|e| panic!("failed to spawn cargo build -p mlogpkg: {}", e));
        assert!(
            status.success(),
            "the reference CLI build failed — the conformance battery cannot run"
        );
    }
    bin
}

fn run_mlogpkg(args: &[&str], cwd: &Path) -> (bool, String, String) {
    let output = Command::new(mlogpkg_bin())
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|e| panic!("failed to run mlogpkg: {}", e));
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn temp_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "conformance_build_{}_{}_{}",
        std::process::id(),
        name,
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0)
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn create_project(dir: &Path, name: &str) {
    std::fs::write(
        dir.join("mlog.toml"),
        format!(
            "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            name
        ),
    )
    .unwrap();
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("src/main.mlog"),
        "entity greeting: String = \"hello\"\nflow Main { input: String = greeting -> output }\n",
    )
    .unwrap();
}

fn doc_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{}.mlogpkg.json", name))
}

fn doc_line(dir: &Path, name: &str) -> String {
    let stored = std::fs::read_to_string(doc_path(dir, name)).unwrap();
    stored.lines().next().unwrap_or("").to_string()
}

/// The digest-document rows, in document order (the divergence-naming
/// parse of mlogpkg, mirrored read-only: `{"path":"..","sha256":".."}`).
fn doc_rows(doc: &str) -> Vec<(String, String)> {
    doc.split("{\"path\":\"")
        .skip(1)
        .map(|part| {
            let path = part.split('"').next().unwrap_or("").to_string();
            let sha = part
                .split("\"sha256\":\"")
                .nth(1)
                .and_then(|s| s.split('"').next())
                .unwrap_or("")
                .to_string();
            (path, sha)
        })
        .collect()
}

fn mlogpkg_verb(verb: &str) -> Result<String, String> {
    match verb {
        "pack_twice" => {
            let dir = temp_dir("pack_twice");
            create_project(&dir, "myproj");
            let (ok1, out1, err1) = run_mlogpkg(&["pack"], &dir);
            if !ok1 {
                return Err(format!("the first pack refused: {}", err1));
            }
            let first = std::fs::read(doc_path(&dir, "myproj")).unwrap();
            let digest1 = out1
                .lines()
                .find(|l| l.starts_with("digest: "))
                .map(|l| l[8..].to_string())
                .ok_or_else(|| "the pack printed no digest".to_string())?;
            let (ok2, out2, err2) = run_mlogpkg(&["pack"], &dir);
            if !ok2 {
                return Err(format!("the second pack refused: {}", err2));
            }
            let second = std::fs::read(doc_path(&dir, "myproj")).unwrap();
            let digest2 = out2
                .lines()
                .find(|l| l.starts_with("digest: "))
                .map(|l| l[8..].to_string())
                .ok_or_else(|| "the pack printed no digest".to_string())?;
            if first != second {
                return Err(format!(
                    "the pack-twice byte identity DIVERGED: {} vs {} bytes",
                    first.len(),
                    second.len()
                ));
            }
            if digest1 != digest2 {
                return Err(format!(
                    "the pack digests diverged: {} vs {}",
                    digest1, digest2
                ));
            }
            let _ = std::fs::remove_dir_all(&dir);
            Ok("two packs produced byte-identical documents and equal digests".to_string())
        }
        "sign_verify_happy" => {
            let dir = temp_dir("sign_verify");
            create_project(&dir, "myproj");
            let key = dir.join("key.hex");
            let key_s = key.to_string_lossy().to_string();
            let (ok, _, err) = run_mlogpkg(&["keygen", "--out", &key_s], &dir);
            if !ok {
                return Err(format!("keygen refused: {}", err));
            }
            let (ok, _, err) = run_mlogpkg(&["pack"], &dir);
            if !ok {
                return Err(format!("pack refused: {}", err));
            }
            let (ok, _, err) = run_mlogpkg(&["sign", "--key", &key_s], &dir);
            if !ok {
                return Err(format!("sign refused: {}", err));
            }
            let (ok, out, err) = run_mlogpkg(&["verify", "--key", &key_s], &dir);
            if !ok {
                return Err(format!("the happy-path verify refused: {}", err));
            }
            if !out.contains("verify OK: digest ") {
                return Err(format!("the verify output names no digest: {}", out));
            }
            let _ = std::fs::remove_dir_all(&dir);
            Ok("keygen → pack → sign → verify green; the digest is named".to_string())
        }
        "canonical_form" => {
            let dir = temp_dir("canonical");
            create_project(&dir, "myproj");
            let (ok, _, err) = run_mlogpkg(&["pack"], &dir);
            if !ok {
                return Err(format!("pack refused: {}", err));
            }
            let raw = std::fs::read(doc_path(&dir, "myproj")).unwrap();
            let doc = doc_line(&dir, "myproj");
            // single JSON line, LF-terminated, no CR
            if !raw.ends_with(b"\n") {
                return Err("the document file is not LF-terminated".to_string());
            }
            if raw.contains(&b'\r') {
                return Err(
                    "the document carries a CR byte — not the LF canonical form".to_string(),
                );
            }
            if raw.lines().count() != 1 {
                return Err("the document is not a single line".to_string());
            }
            // the sorted-key shape: "files" before "package" at the top
            // level; "path" before "sha256" in every row; rows sorted by path
            let files_pos = doc.find("\"files\":").ok_or("no files key")?;
            let package_pos = doc.find("\"package\":").ok_or("no package key")?;
            if files_pos > package_pos {
                return Err(
                    "the top-level keys are not sorted (files must precede package)".to_string(),
                );
            }
            let rows = doc_rows(&doc);
            if rows.is_empty() {
                return Err("the document carries no file rows".to_string());
            }
            // every row's digest is 64 sha256-hex chars
            for (_, sha) in &rows {
                if sha.len() != 64 || !sha.bytes().all(|b| b.is_ascii_hexdigit()) {
                    return Err(format!("the row digest is not sha256 hex: {}", sha));
                }
            }
            // the rows are sorted by path (the canonical collect order)
            let mut prev: Option<&str> = None;
            for (path, _) in &rows {
                if let Some(p) = prev {
                    if p >= path.as_str() {
                        return Err(format!(
                            "the file rows are not sorted: `{}` follows `{}`",
                            path, p
                        ));
                    }
                }
                prev = Some(path);
            }
            // no timestamps — the canonical form is time-free
            for tok in [
                "timestamp",
                "created_at",
                "built_at",
                "\"date\"",
                "\"time\"",
            ] {
                if doc.contains(tok) {
                    return Err(format!("the document carries a time-shaped field: {}", tok));
                }
            }
            let _ = std::fs::remove_dir_all(&dir);
            Ok(
                "the document is the sorted-key single-line LF form, time-free, rows sha256-hexed"
                    .to_string(),
            )
        }
        other => Err(format!("case bug: unknown mlogpkg verb {}", other)),
    }
}

/// The four tamper scenarios — every refusal exits 1 and names itself
/// (ADR-0218 §4.1: tree re-derivation → byte-for-byte comparison →
/// constant-time HMAC recomputation).
fn mlogpkg_refusal(scenario: &str, expect_stderr: &str) -> (bool, String) {
    // (refused, detail). A SETUP failure is a case bug → panic; only the
    // tamper verdict is data.
    let dir = temp_dir(scenario);
    create_project(&dir, "myproj");
    let key = dir.join("key.hex");
    let key_s = key.to_string_lossy().to_string();
    let key2 = dir.join("foreign.hex");
    let key2_s = key2.to_string_lossy().to_string();
    for args in [
        vec!["keygen", "--out", key_s.as_str()],
        vec!["keygen", "--out", key2_s.as_str()],
        vec!["pack"],
        vec!["sign", "--key", key_s.as_str()],
    ] {
        let (ok, _, err) = run_mlogpkg(&args, &dir);
        assert!(ok, "setup bug: `{:?}` refused: {}", args, err);
    }
    match scenario {
        "source_tamper" => {
            // flip a source byte AFTER the sign — the tree diverges
            let src = dir.join("src/main.mlog");
            let text = std::fs::read_to_string(&src)
                .unwrap()
                .replacen("hello", "hellO", 1);
            std::fs::write(&src, text).unwrap();
        }
        "foreign_key" => {} // verify with the OTHER key below
        "missing_sig" => {
            // strip the signature trailer
            let doc = doc_line(&dir, "myproj");
            std::fs::write(doc_path(&dir, "myproj"), format!("{}\n", doc)).unwrap();
        }
        "stale_doc" => {
            // edit the manifest AFTER the pack — the recorded document
            // no longer matches the re-derived tree
            let manifest = dir.join("mlog.toml");
            let text = std::fs::read_to_string(&manifest)
                .unwrap()
                .replacen("0.1.0", "0.2.0", 1);
            std::fs::write(&manifest, text).unwrap();
        }
        other => panic!("case bug: unknown refusal scenario {}", other),
    }
    let key_for_verify = if scenario == "foreign_key" {
        key2_s.as_str()
    } else {
        key_s.as_str()
    };
    let (ok, _, stderr) = run_mlogpkg(&["verify", "--key", key_for_verify], &dir);
    let _ = std::fs::remove_dir_all(&dir);
    if ok {
        return (
            false,
            format!("the {} tamper was ACCEPTED by verify", scenario),
        );
    }
    if !stderr.contains(expect_stderr) {
        return (
            false,
            format!(
                "the refusal does not name itself: expected `{}` in `{}`",
                expect_stderr, stderr
            ),
        );
    }
    (
        true,
        format!(
            "the {} tamper refused loudly (`{}`)",
            scenario, expect_stderr
        ),
    )
}

// ── the op dispatch: Ok(detail) = the format answered as the case
// expects, Err(msg) = the format refused (or diverged). The VERDICT
// MATRIX at the bottom decides pass/fail. ──────────────────────────〰️

fn run_case(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        // ── the positives ──────────────────────────────────────────〰️
        "carrier" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let needle = probe_str(p, "needle");
                let text = read_repo_file(&file)?;
                if !text.contains(&needle) {
                    return Err(format!(
                        "the carrier's needle `{}` is ABSENT from {} — the forged-row form",
                        needle, file
                    ));
                }
            }
            // the composition sites must be ALIVE (the №874 form): a
            // composition removed → NOTHING is gated → the share reads 0
            let kernel = read_repo_file("mlogpkg/src/main.rs")?;
            for site in ["fn verify_dependency_integrity", "fn build_digest_document"] {
                if !kernel.contains(site) {
                    return Err(format!(
                        "the composition site `{}` is dead in mlogpkg/src/main.rs — nothing is gated",
                        site
                    ));
                }
            }
            Ok(
                "the carrier is wired in the live source; both composition sites are alive"
                    .to_string(),
            )
        }
        "floor" => {
            for p in &case.probes {
                let goal = probe_usize(p, "goal_bp");
                let carriers = probe_usize(p, "carriers");
                let roster = probe_str(p, "roster");
                let text = read_repo_file(&roster)?;
                let goal_line = text
                    .lines()
                    .find(|l| l.starts_with("goal_repro_bitforbit_bp "))
                    .ok_or_else(|| {
                        format!("{} carries no goal_repro_bitforbit_bp record", roster)
                    })?;
                let recorded: usize = goal_line
                    .split_whitespace()
                    .nth(1)
                    .and_then(|v| v.parse().ok())
                    .ok_or_else(|| format!("the goal record is malformed: {}", goal_line))?;
                if recorded != goal {
                    return Err(format!(
                        "the recorded floor is {} bp, the case expects {} bp",
                        recorded, goal
                    ));
                }
                let rows: Vec<&str> = text.lines().filter(|l| l.starts_with("carrier ")).collect();
                if rows.len() != carriers {
                    return Err(format!(
                        "the roster carries {} rows, the case expects {}",
                        rows.len(),
                        carriers
                    ));
                }
                for row in &rows {
                    if !row.contains("wired=yes") {
                        return Err(format!("the roster row is not wired: {}", row));
                    }
                }
            }
            Ok(
                "the floor record and the roster count match the case; every row is wired"
                    .to_string(),
            )
        }
        "mlogpkg_op" => {
            for p in &case.probes {
                let verb = probe_str(p, "verb");
                mlogpkg_verb(&verb)?;
            }
            Ok("the live package-path contract holds".to_string())
        }
        "wiring_literal" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let token = probe_str(p, "contains");
                let text = read_repo_file(&file)?;
                if !text.contains(&token) {
                    return Err(format!(
                        "the wiring literal is ABSENT from {}: `{}`",
                        file, token
                    ));
                }
            }
            Ok("the live contour carries every pinned wiring literal".to_string())
        }
        "verify_script" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let text = read_repo_file(&file)?;
                if let Some(count) = p.get("command_count").and_then(|v| v.as_u64()) {
                    let numbered = text
                        .lines()
                        .filter(|l| {
                            let t = l.trim_start();
                            t.starts_with("# ")
                                && t[2..]
                                    .chars()
                                    .next()
                                    .map(|c| c.is_ascii_digit())
                                    .unwrap_or(false)
                        })
                        .count();
                    if numbered != count as usize {
                        return Err(format!(
                            "the script carries {} numbered commands, the case expects {}",
                            numbered, count
                        ));
                    }
                }
                if let Some(token) = p.get("contains").and_then(|v| v.as_str()) {
                    if !text.contains(token) {
                        return Err(format!("the сверка-скрипт carries no `{}`", token));
                    }
                }
            }
            Ok("the executable instruction carries the live contour's ten commands".to_string())
        }
        "lock_zero_growth" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let package = probe_str(p, "package");
                let text = read_repo_file(&file)?;
                let needle = format!("name = \"{}\"", package);
                let count = text.matches(&needle).count();
                if count == 0 {
                    return Err(format!(
                        "the package `{}` is absent from {} — the supply-chain surface MOVED",
                        package, file
                    ));
                }
                if count > 1 {
                    return Err(format!(
                        "the package `{}` appears {} times in {} — a duplicate entry",
                        package, count, file
                    ));
                }
            }
            Ok("hmac/sha2/hex live in the workspace lock — zero-growth evidence".to_string())
        }
        // ── the negatives: Ok = the WRONG claim HOLDS (a SILENT PASS is
        // the runner's failure), Err = the claim is refused ─────────
        "mlogpkg_refusal" => {
            let p = case
                .probes
                .first()
                .ok_or_else(|| "case bug: the refusal case carries no probes".to_string())?;
            let scenario = probe_str(p, "scenario");
            let expect = probe_str(p, "expect_stderr_contains");
            let (refused, detail) = mlogpkg_refusal(&scenario, &expect);
            if refused {
                // the tamper was REFUSED — the claim "the tamper
                // passes" is refused (the negative behaves correctly)
                Err(format!("refused: {}", detail))
            } else {
                // the tamper was accepted (or the refusal does not name
                // itself) — the wrong claim HOLDS → the SILENT PASS form
                Ok(format!("the claim holds — {}", detail))
            }
        }
        "sha256sum_mismatch" => {
            let dir = temp_dir("sha_mismatch");
            let artifact = dir.join("mlog-linux-x86_64");
            std::fs::write(&artifact, b"the release binary fixture bytes").unwrap();
            let real = {
                let bytes = std::fs::read(&artifact).unwrap();
                sha256_hex(&bytes)
            };
            // flip one hex digit — a wrong recorded digest
            let mut wrong: String = real.clone();
            let first = wrong.remove(0);
            wrong.insert(0, if first == '0' { '1' } else { '0' });
            let sums = dir.join("SHA256SUMS");
            std::fs::write(&sums, format!("{}  mlog-linux-x86_64\n", wrong)).unwrap();
            let output = Command::new("sha256sum")
                .arg("--check")
                .arg(&sums)
                .current_dir(&dir)
                .status()
                .unwrap_or_else(|e| panic!("failed to run sha256sum: {}", e));
            if output.success() {
                let _ = std::fs::remove_dir_all(&dir);
                return Ok(
                    "the claim holds — the digest mismatch was ACCEPTED at the download step"
                        .to_string(),
                );
            }
            let _ = std::fs::remove_dir_all(&dir);
            Err("refused: the digest mismatch fails LOUD (exit ≠ 0)".to_string())
        }
        "doc_claim" => {
            for p in &case.probes {
                let claim = probe_str(p, "claim");
                let dir = temp_dir("doc_claim");
                create_project(&dir, "myproj");
                let (ok, _, err) = run_mlogpkg(&["pack"], &dir);
                if !ok {
                    return Err(format!("pack refused: {}", err));
                }
                let doc = doc_line(&dir, "myproj");
                let holds = match claim.as_str() {
                    "timestamp_field_present" => [
                        "timestamp",
                        "created_at",
                        "built_at",
                        "\"date\"",
                        "\"time\"",
                    ]
                    .iter()
                    .any(|tok| doc.contains(tok)),
                    "keys_unsorted" => {
                        let files_pos = doc.find("\"files\":").unwrap_or(0);
                        let package_pos = doc.find("\"package\":").unwrap_or(usize::MAX);
                        let top_unsorted = files_pos > package_pos;
                        let rows_unsorted = {
                            let rows = doc_rows(&doc);
                            let mut unsorted = false;
                            let mut prev: Option<&str> = None;
                            for (path, _) in &rows {
                                if let Some(p) = prev {
                                    if p >= path.as_str() {
                                        unsorted = true;
                                    }
                                }
                                prev = Some(path);
                            }
                            unsorted
                        };
                        top_unsorted || rows_unsorted
                    }
                    other => return Err(format!("case bug: unknown doc claim {}", other)),
                };
                let _ = std::fs::remove_dir_all(&dir);
                if holds {
                    return Ok(format!(
                        "the claim holds — the canonical form is violated ({})",
                        claim
                    ));
                }
            }
            Err("refused: the canonical form holds — the claim is false".to_string())
        }
        "source_scan_claim" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let tokens = probe_str_list(p, "tokens");
                let text = read_repo_file(&file)?;
                for t in &tokens {
                    if text.contains(t.as_str()) {
                        return Ok(format!(
                            "the claim holds — {} carries the frozen vocabulary word `{}`",
                            file, t
                        ));
                    }
                }
            }
            Err(
                "refused: no frozen refusal word in the CLI source — the №475 trust domain holds"
                    .to_string(),
            )
        }
        "boundary_present" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let must = probe_str(p, "must_contain");
                let text = read_repo_file(&file)?;
                if !text.contains(&must) {
                    // the boundary is ABSENT — the claim "the lane is opened" HOLDS
                    return Ok(format!(
                        "the claim holds — {} carries no `{}` boundary (the lane is unbounded)",
                        file, must
                    ));
                }
            }
            Err("refused: the R38(8) boundary is pinned — the toolchain lane stays behind the trigger".to_string())
        }
        "absence_claim" => {
            for p in &case.probes {
                let file = probe_str(p, "file");
                let forbidden = probe_str_list(p, "forbidden");
                let text = read_repo_file(&file)?;
                for t in &forbidden {
                    if text.contains(t.as_str()) {
                        return Ok(format!("the claim holds — {} carries `{}`", file, t));
                    }
                }
            }
            Err("refused: the spec makes no such claim — the honest limit holds".to_string())
        }
        "forged_row_claim" => {
            for p in &case.probes {
                let roster = probe_str(p, "roster");
                let text = read_repo_file(&roster)?;
                for line in text.lines().filter(|l| l.starts_with("carrier ")) {
                    let file = line
                        .split("file=")
                        .nth(1)
                        .and_then(|s| s.split_whitespace().next())
                        .unwrap_or_default();
                    let needle = line
                        .split("needle=")
                        .nth(1)
                        .and_then(|s| s.split_whitespace().next())
                        .unwrap_or_default();
                    if file.is_empty() || needle.is_empty() {
                        return Err(format!(
                            "case bug: the roster row carries no file/needle: {}",
                            line
                        ));
                    }
                    let live = read_repo_file(file)?;
                    if !live.contains(needle) {
                        return Ok(format!(
                            "the claim holds — a FORGED row uncovered: `{}` is absent from {}",
                            needle, file
                        ));
                    }
                }
            }
            Err(
                "refused: every roster row has its live needle — no forged row raises the share"
                    .to_string(),
            )
        }
        other => Err(format!("case bug: unknown op {}", other)),
    }
}

// ── the walk + the verdict matrix ────────────────────────────────────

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
fn n1094_the_build_conformance_battery() {
    let base = Path::new("conformance/build");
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
