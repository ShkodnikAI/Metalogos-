// ── Naryad №1176 (issue #2497, волна W-I, P2): the N2 conformance set ──
//
// conformance/refusal-policy/ — the machine-readable case battery of the
// refusal-policy FORMAT (docs/spec/refusal-policy.md v0.1 + ADR-0248:
// the versioned consumption contract of the Portable Refusal Algebra —
// the policy document v1, the kernel semantics verbatim from the №855
// facade contract, the canonical JCS serialization, the expect
// contract, the fail-closed table). The cases are DATA: this runner
// knows NO expectations outside the case files, and a silent pass of a
// negative is the RUNNER'S failure (SILENT PASS — the fail-closed
// posture of the C1–C12 sets).
//
// THE ORACLE — the №645 cross-backend agreement discipline applied as
// the CROSS-CONSUMER agreement: every positive case is evaluated by
// BOTH live consumers and the verdict reports must be BYTE-IDENTICAL,
// then — a match against the case's expected canonical report:
//   (1) the NATIVE CLI `mlog sema policy <file> --json` (№1175 — the
//       REAL binary, the on-demand build seam of the C12 registry
//       battery);
//   (2) the WASM FACADE — the REAL `refusal_wasm.wasm` artifact (the
//       on-demand wasm32 build) driven through the REAL consumer module
//       `refusal-wasm/consume.mjs` (loadFacade/runPolicy — the ONE
//       consumer implementation the Action №856 drives) via the battery
//       driver `conformance/refusal-policy/wasm_driver.mjs` (node).
// The parity by construction (ONE `src/refusal_algebra.rs` through the
// `#[path]` seam, №855) becomes a continuously CHECKED fact here (the
// №1178 drill pins the same parity as the blocking CI contract on the
// live tree).
//
// The battery: v1 — 22 cases (12 positive/boundary in `cases/`, 10
// negative in `negative/`). The count is ONLY-UP (the set README
// records the fact string; a shrink refuses here).
//
// Honest boundary (the README contract, recorded not silenced): the
// document-shape negatives (a top-level field beyond `requests`, a
// request key beyond the closed five, the expect outside the closed
// set, the expect_code outside the frozen vocabulary) are CLI-pinned
// today — the wasm consumer gains its v1 pre-evaluation validation in
// №1177 (`validatePolicyV1`), and the cli-only cases promote to cross
// in the same change (only-up, v2).
#![allow(clippy::disallowed_methods)]

use serde_yaml::Value as Yaml;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn target_dir() -> PathBuf {
    std::env::var("CARGO_TARGET_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| repo_root().join("target"))
}

// ── the mlog CLI seam (the №1175 native consumer, the C12 pattern) ─────

fn mlog_bin() -> PathBuf {
    let bin = target_dir().join("debug").join("mlog");
    if !bin.exists() {
        // the on-demand build (the direct `cargo test --test
        // conformance_refusal-policy` path; the workspace-wide CI jobs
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
            .current_dir(repo_root())
            .status()
            .unwrap_or_else(|e| panic!("failed to spawn cargo build -p metalogos-server: {e}"));
        assert!(status.success(), "mlog build failed");
    }
    bin
}

// ── the wasm facade seam (the №855 artifact + the №856 consumer module) ─

fn wasm_artifact() -> PathBuf {
    let art = target_dir()
        .join("wasm32-unknown-unknown")
        .join("release")
        .join("refusal_wasm.wasm");
    if !art.exists() {
        let status = Command::new("cargo")
            .args([
                "build",
                "-p",
                "refusal-wasm",
                "--target",
                "wasm32-unknown-unknown",
                "--release",
                "--quiet",
            ])
            .current_dir(repo_root())
            .status()
            .unwrap_or_else(|e| panic!("failed to spawn cargo build -p refusal-wasm: {e}"));
        assert!(status.success(), "the refusal-wasm wasm32 build failed");
    }
    art
}

fn run_mlog(policy_path: &Path) -> (i32, String, String) {
    let out = Command::new(mlog_bin())
        .args(["sema", "policy"])
        .arg(policy_path)
        .arg("--json")
        .output()
        .expect("failed to run the mlog binary");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

fn run_driver(wasm: &Path, policy_path: &Path, mutation: bool) -> (i32, String, String) {
    let driver = repo_root()
        .join("conformance")
        .join("refusal-policy")
        .join("wasm_driver.mjs");
    let mut cmd = Command::new("node");
    cmd.arg(&driver).arg(wasm).arg(policy_path);
    if mutation {
        cmd.arg("--no-expect");
    }
    let out = cmd
        .output()
        .expect("failed to run the battery driver (node)");
    (
        out.status.code().unwrap_or(-1),
        String::from_utf8_lossy(&out.stdout).to_string(),
        String::from_utf8_lossy(&out.stderr).to_string(),
    )
}

// ── the case DATA (the runner reads NO expectations of its own) ────────

fn cases_dir(kind: &str) -> PathBuf {
    repo_root()
        .join("conformance")
        .join("refusal-policy")
        .join(kind)
}

fn load_cases(kind: &str) -> Vec<(String, Yaml)> {
    let dir = cases_dir(kind);
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap_or_else(|e| panic!("cannot read {dir:?}: {e}"))
        .flatten()
        .map(|p| p.path())
        .filter(|p| p.extension().is_some_and(|ext| ext == "yaml"))
        .collect();
    files.sort();
    files
        .into_iter()
        .map(|p| {
            let text =
                std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("cannot read {p:?}: {e}"));
            let doc: Yaml =
                serde_yaml::from_str(&text).unwrap_or_else(|e| panic!("cannot parse {p:?}: {e}"));
            let id = doc["id"]
                .as_str()
                .unwrap_or_else(|| panic!("the case {p:?} carries no id"))
                .to_string();
            (id, doc)
        })
        .collect()
}

fn field<'a>(doc: &'a Yaml, key: &str, case_id: &str) -> &'a str {
    doc[key]
        .as_str()
        .unwrap_or_else(|| panic!("the case {case_id} carries no {key}"))
}

fn needles(doc: &Yaml, key: &str, case_id: &str) -> Vec<String> {
    match &doc["expect"][key] {
        Yaml::Null => Vec::new(),
        Yaml::Sequence(seq) => seq
            .iter()
            .map(|v| {
                v.as_str()
                    .unwrap_or_else(|| panic!("the case {case_id} {key} carries a non-string"))
                    .to_string()
            })
            .collect(),
        other => panic!("the case {case_id} {key} is {other:?} — a sequence was expected"),
    }
}

static SEQ: AtomicUsize = AtomicUsize::new(0);

fn write_policy(policy: &str) -> PathBuf {
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    let dir = std::env::temp_dir().join(format!("n1176-{}-{n}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("the temp dir is creatable");
    let path = dir.join("policy.json");
    std::fs::write(&path, policy).expect("the policy temp file is writable");
    path
}

fn run_one_case(case_id: &str, doc: &Yaml, wasm: &Path) -> Result<String, String> {
    let kind = field(doc, "kind", case_id);
    let policy = field(doc, "policy", case_id);
    let expect_exit = doc["expect"]["exit"]
        .as_i64()
        .unwrap_or_else(|| panic!("the case {case_id} carries no expect.exit"))
        as i32;
    let expected_report = doc["expect"]["report"].as_str().map(str::to_string);
    let cli_contains = needles(doc, "cli_contains", case_id);
    let wasm_contains = needles(doc, "wasm_contains", case_id);

    let policy_path = write_policy(policy);
    let (cli_code, cli_out, cli_err) = run_mlog(&policy_path);
    let (wasm_code, wasm_out, wasm_err) = run_driver(wasm, &policy_path, false);

    let _ = std::fs::remove_dir_all(policy_path.parent().expect("the temp parent"));

    match kind {
        // ── both consumers, byte-identical report, then the expected ──
        "cross" => {
            if cli_code != expect_exit {
                return Err(format!(
                    "the CLI exited {cli_code}, the case pins {expect_exit} — stderr: {cli_err}"
                ));
            }
            if wasm_code != expect_exit {
                return Err(format!(
                    "the wasm driver exited {wasm_code}, the case pins {expect_exit} — stderr: {wasm_err}"
                ));
            }
            let cli_report = cli_out.trim();
            let wasm_report = wasm_out.trim();
            if cli_report != wasm_report {
                return Err(format!(
                    "CROSS-CONSUMER DIVERGENCE (the №645 oracle):\n  cli : {cli_report}\n  wasm: {wasm_report}"
                ));
            }
            if let Some(expected) = &expected_report {
                if cli_report != expected.trim() {
                    return Err(format!(
                        "the report is NOT the case's expected canonical form:\n  expected: {}\n  got     : {cli_report}",
                        expected.trim()
                    ));
                }
            }
            Ok(format!(
                "ok (both consumers agree byte-identically, exit {cli_code})"
            ))
        }
        // ── both refuse, no report, each names its own class needle ──
        "cross-refusal" => {
            if cli_code != expect_exit || wasm_code != expect_exit {
                return Err(format!(
                    "the refusal exits: cli={cli_code} wasm={wasm_code}, the case pins {expect_exit}"
                ));
            }
            if !cli_out.trim().is_empty() {
                return Err(format!(
                    "SILENT PASS risk: the CLI produced a report on a REFUSAL case — stdout: {cli_out}"
                ));
            }
            if !wasm_out.trim().is_empty() {
                return Err(format!(
                    "SILENT PASS risk: the wasm driver produced a report on a REFUSAL case — stdout: {wasm_out}"
                ));
            }
            for needle in &cli_contains {
                if !cli_err.contains(needle) {
                    return Err(format!("the CLI refusal lacks {needle:?}: {cli_err}"));
                }
            }
            for needle in &wasm_contains {
                if !wasm_err.contains(needle) {
                    return Err(format!("the wasm refusal lacks {needle:?}: {wasm_err}"));
                }
            }
            Ok("ok (both consumers refuse loudly, the sections/classes named)".to_string())
        }
        // ── the honest v1 boundary: the CLI pins the class, the wasm ──
        // side gains it in №1177 (validatePolicyV1) — recorded, not
        // silenced; the case promotes to cross in the same change.
        "cli-only" => {
            if cli_code != expect_exit {
                return Err(format!(
                    "the CLI exited {cli_code}, the case pins {expect_exit} — stderr: {cli_err}"
                ));
            }
            for needle in &cli_contains {
                if !cli_err.contains(needle) {
                    return Err(format!("the CLI refusal lacks {needle:?}: {cli_err}"));
                }
            }
            Ok("ok (the CLI refuses loudly — the class is cli-only until №1177)".to_string())
        }
        other => Err(format!(
            "the case {case_id} carries an unknown kind {other:?}"
        )),
    }
}

#[test]
fn the_refusal_policy_battery_agrees_across_consumers() {
    let positives = load_cases("cases");
    let negatives = load_cases("negative");

    // The ONLY-UP floor (the set README's fact string): a shrink is a
    // red, never a silent pass.
    assert_eq!(
        positives.len(),
        12,
        "the v1 battery records 12 positive/boundary cases — the set shrunk"
    );
    assert_eq!(
        negatives.len(),
        10,
        "the v1 battery records 10 negative cases — the set shrunk"
    );

    let wasm = wasm_artifact();
    let mut failures = Vec::new();
    for (id, doc) in positives.iter().chain(negatives.iter()) {
        if let Err(e) = run_one_case(id, doc, &wasm) {
            failures.push(format!("{id}: {e}"));
        }
    }
    assert!(
        failures.is_empty(),
        "the refusal-policy battery drifted from the format contract:\n  - {}",
        failures.join("\n  - ")
    );
}

#[test]
fn the_mutation_probe_disabling_expect_is_caught() {
    // The №1170 posture: a consumer that silently ignores the expect
    // contract produces a DIFFERENT report — the battery's
    // expected-match refuses it. The driver's --no-expect IS the
    // documented mutation (scripts/mutate_n1176.sh patches the REAL
    // consume.mjs the same way and re-runs this shape).
    let negatives = load_cases("negative");
    let (id, doc) = negatives
        .iter()
        .find(|(id, _)| id.starts_with("cross-006-tampered-expect"))
        .expect("the tampered-expect case is in the battery");
    let policy = field(doc, "policy", id);
    let expected = doc["expect"]["report"]
        .as_str()
        .expect("the tampered-expect case pins the canonical report");

    let policy_path = write_policy(policy);
    let wasm = wasm_artifact();
    let (code, out, _err) = run_driver(&wasm, &policy_path, true);
    let _ = std::fs::remove_dir_all(policy_path.parent().expect("the temp parent"));

    let mutated = out.trim();
    // The mutated run EXITS 0 — that is the point of the probe: the
    // exit code cannot catch a consumer that ignores the expect
    // contract (the silent pass at the process level — the contract
    // line is muted together with the row verdict); the ONLY tripwire
    // is the expected-match against the case's canonical form below.
    assert_eq!(
        code, 0,
        "the mutated run passes the step (exit 0) — the silent pass the probe demonstrates"
    );
    assert_ne!(
        mutated,
        expected.trim(),
        "the mutated report matches the expected canonical form — the battery would NOT catch the disabled expect check (SILENT PASS)"
    );
    assert!(
        mutated.contains("\"ok\":true"),
        "the mutated report carries the forced ok:true — the probe shape drifted: {mutated}"
    );
    assert!(
        expected.trim().contains("\"ok\":false"),
        "the expected report carries the honest ok:false — the probe shape drifted"
    );
}
