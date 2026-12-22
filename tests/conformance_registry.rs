// ── Naryad №1099 (issue #2288, wave N-1, P2): the N2 conformance set ──
//
// conformance/registry/ — the machine-readable case battery of niche
// C12 (the signed package registry FORMAT, docs/spec/registry.md
// v0.1, ADR-0218 over ADR-0019). The cases are DATA: this runner
// knows NO expectations outside the case files — every `expect` lives
// in the YAML, and a silent pass of a negative is the RUNNER'S
// failure (reported as SILENT PASS — the fail-closed posture of the
// spec's refusal set).
//
// Honest scope corrections vs the issue text: the reference
// implementation driven here is the real `mlogpkg` CLI (the signed
// package kernel of ADR-0218 §2 — pack/keygen/sign/verify — plus the
// №911 build integrity gate; the issue's own anchors: the 529/559/826
// pin family). The issue's case words map onto the spec v0.1
// honestly:
// - «аттестации»: the RELEASE side is LIVE (the Sigstore keyless +
//   SBOM + SHA256SUMS wiring — the C7 set's own roster carriers,
//   already pinned by the conformance/build battery); the
//   PACKAGE-side per-package SLSA attestation is ABSENT (§Attestations)
//   — the live package-side attestation is the HMAC signature, which
//   this battery pins (the deterministic re-sign form, the trailer
//   excluded from the hashed line).
// - «отзыв (yank)»: the machine is ABSENT (§Revocation — zero yank
//   surface on main); the honest contour is the norm's LIVE half:
//   the integrity chain, not metadata, decides installability — a
//   pinned consumer builds, an unpinned one is refused loudly.
// - «зеркала и JSON-шарды»: the machine is ABSENT (§Mirrors — the N3
//   line); the honest contour is the canonical digest document the
//   shards are built from (deterministically sorted, byte-identical
//   re-pack) and the mirror-agnostic byte-compare + MAC chain.
// - «typosquatting»: the name-distance machine is ABSENT (§The name
//   norm); the honest contour is the EXACT-RESOLVE norm + the pin
//   discipline: a near-miss name never resolves (it is simply not
//   the pinned package), a same-name tree substitution fails the
//   digest pin loudly.
//
// The battery: 25 cases (15 positive/boundary + 10 negative) — the
// case count is only-up (conformance/registry/README.md; the plan's
// ≥50-per-set metric is the year-scale N2 line, not this first
// battery). Every case builds its own temp fixture (the №475 real
// filesystem posture of the mlogpkg trust domain); the names are
// `c12-` namespaced so the battery is order-independent.

#![allow(clippy::disallowed_methods)]

use serde::Deserialize;
use std::path::{Path, PathBuf};
use std::process::Command;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    version: String,
    #[serde(default)]
    dep_name: String,
    #[serde(default)]
    near_miss_name: String,
    #[serde(default)]
    advisory: bool,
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
    digest_len: Option<usize>,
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

// ── the mlogpkg seam (the signed package kernel, ADR-0218 §2) ─────────

fn workspace_root() -> PathBuf {
    // the root crate's manifest dir IS the workspace root (the
    // conformance_build.rs seam)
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
        // conformance_registry` path; the workspace-wide CI jobs have
        // the binary prebuilt by `cargo test --workspace`)
        let status = Command::new("cargo")
            .args(["build", "-p", "mlogpkg", "--quiet"])
            .current_dir(workspace_root())
            .status()
            .unwrap_or_else(|e| panic!("failed to spawn cargo build -p mlogpkg: {}", e));
        assert!(status.success(), "mlogpkg build failed");
    }
    bin
}

fn run_mlogpkg(args: &[&str], cwd: &Path, registry: Option<&Path>) -> (bool, String, String) {
    let mut cmd = Command::new(mlogpkg_bin());
    cmd.args(args).current_dir(cwd);
    if let Some(r) = registry {
        cmd.env("MLOGPKG_REGISTRY", r);
    }
    let output = cmd.output().expect("failed to run mlogpkg");
    (
        output.status.success(),
        String::from_utf8_lossy(&output.stdout).to_string(),
        String::from_utf8_lossy(&output.stderr).to_string(),
    )
}

fn temp_case_dir(case_id: &str) -> PathBuf {
    let dir =
        std::env::temp_dir().join(format!("mlogpkg_n1099_{}_{}", std::process::id(), case_id));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

const CONSUMER_SRC: &str = "entity v: String = \"\"\nflow Main { input: String = v -> output }\n";
const PKG_SRC: &str = "entity v: String = \"\"\nflow Main { input: String = v -> output }\n";

fn write_pkg(registry: &Path, name: &str, version: &str) -> PathBuf {
    let pkg_dir = registry.join(name);
    std::fs::create_dir_all(pkg_dir.join("src")).unwrap();
    std::fs::write(
        pkg_dir.join("mlog.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(pkg_dir.join("src").join("main.mlog"), PKG_SRC).unwrap();
    pkg_dir
}

fn write_consumer(dir: &Path, deps: &str, registry_block: Option<&str>) -> PathBuf {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    let registry = registry_block
        .map(|b| format!("\n[registry]\n{b}\n"))
        .unwrap_or_default();
    std::fs::write(
        dir.join("mlog.toml"),
        format!(
            "[package]\nname = \"c12-consumer\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\n{deps}{registry}"
        ),
    )
    .unwrap();
    std::fs::write(dir.join("src").join("main.mlog"), CONSUMER_SRC).unwrap();
    dir.to_path_buf()
}

fn write_plain_project(dir: &Path, name: &str, version: &str) {
    std::fs::create_dir_all(dir.join("src")).unwrap();
    std::fs::write(
        dir.join("mlog.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2024\"\n"),
    )
    .unwrap();
    std::fs::write(dir.join("src").join("main.mlog"), PKG_SRC).unwrap();
}

fn pack_ok(dir: &Path) -> String {
    let (ok, out, err) = run_mlogpkg(&["pack"], dir, None);
    assert!(ok, "pack should succeed in {:?}: {}", dir, err);
    out.lines()
        .next()
        .unwrap()
        .trim_start_matches("digest: ")
        .trim()
        .to_string()
}

fn keygen(dir: &Path, tag: &str) -> PathBuf {
    let kf = dir.join(format!("key_{tag}.hex"));
    let (ok, _out, err) = run_mlogpkg(&["keygen", "--out", kf.to_str().unwrap()], dir, None);
    assert!(ok, "keygen should succeed: {err}");
    kf
}

fn doc_path(dir: &Path, name: &str) -> PathBuf {
    dir.join(format!("{name}.mlogpkg.json"))
}

fn flip_source_byte(pkg_dir: &Path) {
    let src = pkg_dir.join("src").join("main.mlog");
    let mut bytes = std::fs::read(&src).unwrap();
    let last = bytes.len() - 1;
    bytes[last] = if bytes[last] == b'"' { b'\'' } else { b'"' };
    std::fs::write(&src, &bytes).unwrap();
}

fn edit_manifest_version(pkg_dir: &Path, name: &str, new_version: &str) {
    std::fs::write(
        pkg_dir.join("mlog.toml"),
        format!("[package]\nname = \"{name}\"\nversion = \"{new_version}\"\nedition = \"2024\"\n"),
    )
    .unwrap();
}

fn write_advisory_db(path: &Path, package: &str, version: &str) {
    std::fs::write(
        path,
        format!(
            "# test advisory db (n1099)\n[[advisory]]\nid = \"MLOG-N1099\"\npackage = \"{package}\"\nversion = \"{version}\"\nseverity = \"high\"\ntitle = \"the canary advisory\"\ndescription = \"\"\nurl = \"\"\n"
        ),
    )
    .unwrap();
}

fn build_consumer(consumer: &Path, registry: &Path) -> (bool, String, String) {
    run_mlogpkg(&["build"], consumer, Some(registry))
}

// ── the scenario dispatcher ────────────────────────────────────────────

fn run_case(case: &Case) -> Result<(), String> {
    let outcome: Result<String, String> = match case.op.as_str() {
        "pack_manifest" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let digest = pack_ok(&dir);
            let doc = std::fs::read_to_string(doc_path(&dir, &case.name)).unwrap();
            if let Some(want) = case.expect.digest_len {
                if digest.len() != want {
                    return Err(format!(
                        "the digest width is {}, the case expects {want}",
                        digest.len()
                    ));
                }
            }
            Ok(format!("digest-ok {}", doc))
        }
        "pack_twice" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let d1 = pack_ok(&dir);
            let b1 = std::fs::read(doc_path(&dir, &case.name)).unwrap();
            let d2 = pack_ok(&dir);
            let b2 = std::fs::read(doc_path(&dir, &case.name)).unwrap();
            Ok(format!(
                "byte-identical={} digest-stable={}",
                b1 == b2,
                d1 == d2
            ))
        }
        "doc_form" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let raw = std::fs::read_to_string(doc_path(&dir, &case.name)).unwrap();
            let trimmed = raw.trim_end_matches('\n');
            let single_line = !trimmed.contains('\n');
            let no_cr = !raw.contains('\r');
            let first = trimmed
                .split("{\"path\":\"")
                .skip(1)
                .map(|p| p.split('"').next().unwrap_or("").to_string())
                .collect::<Vec<_>>();
            let sorted = first.windows(2).all(|w| w[0] <= w[1]);
            let path_then_sha = trimmed.contains("{\"path\":\"mlog.toml\",\"sha256\":");
            Ok(format!(
                "single-line={single_line} sorted={sorted} path-then-sha256={path_then_sha} no-cr={no_cr}"
            ))
        }
        "keygen_form" => {
            let dir = temp_case_dir(&case.id);
            let kf = keygen(&dir, "a");
            let key = std::fs::read_to_string(&kf).unwrap().trim().to_string();
            if let Some(want) = case.expect.digest_len {
                if key.len() != want {
                    return Err(format!(
                        "the key width is {}, the case expects {want}",
                        key.len()
                    ));
                }
            }
            let (ok, out, _err) =
                run_mlogpkg(&["keygen", "--out", kf.to_str().unwrap()], &dir, None);
            if !ok {
                return Err("the re-keygen refused".to_string());
            }
            Ok(format!("key written to file; {out}"))
        }
        "sign_form" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "s");
            let (ok, _out, err) = run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok {
                return Err(format!("sign refused: {err}"));
            }
            let stored = std::fs::read_to_string(doc_path(&dir, &case.name)).unwrap();
            let trailer = stored.lines().nth(1).unwrap_or("");
            let sig = trailer.trim_start_matches("signature: ").trim();
            if let Some(want) = case.expect.digest_len {
                if sig.len() != want {
                    return Err(format!(
                        "the signature width is {}, the case expects {want}",
                        sig.len()
                    ));
                }
            }
            Ok(trailer.to_string())
        }
        "verify_happy" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "v");
            let (ok, _o, err) = run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok {
                return Err(format!("sign refused: {err}"));
            }
            let (ok2, out2, err2) =
                run_mlogpkg(&["verify", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok2 {
                return Err(format!("verify refused: {err2}"));
            }
            Ok(out2)
        }
        "verify_repack" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "r");
            let (ok, _o, err) = run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok {
                return Err(format!("sign refused: {err}"));
            }
            let (ok1, out1, err1) =
                run_mlogpkg(&["verify", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok1 {
                return Err(format!("the first verify refused: {err1}"));
            }
            // the re-pack rewrites the document fresh (the trailer is
            // excluded from the hashed line and never signs itself) —
            // the honest idempotence contour is pack→sign→verify twice
            let _ = pack_ok(&dir);
            let (oks, _os, errs) =
                run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !oks {
                return Err(format!("the re-sign refused: {errs}"));
            }
            let (ok2, out2, err2) =
                run_mlogpkg(&["verify", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok2 {
                return Err(format!("the re-pack verify refused: {err2}"));
            }
            Ok(format!("{} re-verify {}", out1.trim(), out2.trim()))
        }
        "build_pinned" | "build_digest_alone" | "build_pinned_only" | "build_verify_key" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            let key_path = dir.join("consumer_key.hex");
            let registry_block = if case.op == "build_verify_key" {
                let (ok, _o, err) =
                    run_mlogpkg(&["keygen", "--out", key_path.to_str().unwrap()], &dir, None);
                if !ok {
                    return Err(format!("keygen refused: {err}"));
                }
                let (ok2, _o2, err2) = run_mlogpkg(
                    &["sign", "--key", key_path.to_str().unwrap()],
                    &pkg_dir,
                    None,
                );
                if !ok2 {
                    return Err(format!("sign refused: {err2}"));
                }
                Some(format!("verify_key = \"{}\"", key_path.display()))
            } else {
                if case.op == "build_pinned" {
                    let kf = keygen(&dir, "p");
                    let (ok, _o, err) =
                        run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &pkg_dir, None);
                    if !ok {
                        return Err(format!("sign refused: {err}"));
                    }
                }
                None
            };
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.name, case.version, digest
                ),
                registry_block.as_deref(),
            );
            let (ok, out, err) = build_consumer(&consumer, &registry);
            if !ok {
                return Err(format!("build refused: {err}"));
            }
            Ok(out)
        }
        "build_twice_lock" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.name, case.version, digest
                ),
                None,
            );
            let (ok1, _o1, err1) = build_consumer(&consumer, &registry);
            if !ok1 {
                return Err(format!("the first build refused: {err1}"));
            }
            let lock1 = std::fs::read(consumer.join("mlogpkg.lock")).unwrap();
            let (ok2, _o2, err2) = build_consumer(&consumer, &registry);
            if !ok2 {
                return Err(format!("the second build refused: {err2}"));
            }
            let lock2 = std::fs::read(consumer.join("mlogpkg.lock")).unwrap();
            Ok(format!("lock-byte-identical={}", lock1 == lock2))
        }
        "build_transitive" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let lib_dir = write_pkg(&registry, &case.dep_name, "1.0.0");
            let lib_digest = pack_ok(&lib_dir);
            let app_dir = write_pkg(&registry, &case.name, "1.0.0");
            std::fs::write(
                app_dir.join("mlog.toml"),
                format!(
                    "[package]\nname = \"{}\"\nversion = \"1.0.0\"\nedition = \"2024\"\n\n[dependencies]\n{} = {{ version = \"1.0.0\", digest = \"{}\" }}\n",
                    case.name, case.dep_name, lib_digest
                ),
            )
            .unwrap();
            let app_digest = pack_ok(&app_dir);
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"1.0.0\", digest = \"{}\" }}",
                    case.name, app_digest
                ),
                None,
            );
            let (ok, out, err) = build_consumer(&consumer, &registry);
            if !ok {
                return Err(format!("build refused: {err}"));
            }
            Ok(out)
        }
        "build_exact_name" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            // the near-miss tree EXISTS in the registry — the exact
            // resolve must pick the pinned name, never the neighbor
            let _ = write_pkg(&registry, &case.near_miss_name, &case.version);
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.name, case.version, digest
                ),
                None,
            );
            let (ok, out, err) = build_consumer(&consumer, &registry);
            if !ok {
                return Err(format!("build refused: {err}"));
            }
            Ok(out)
        }
        "resign_stable" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "k");
            let (ok1, _o, err1) = run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok1 {
                return Err(format!("the first sign refused: {err1}"));
            }
            let sig1 = std::fs::read_to_string(doc_path(&dir, &case.name))
                .unwrap()
                .lines()
                .nth(1)
                .unwrap_or("")
                .to_string();
            let (ok2, _o2, err2) =
                run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok2 {
                return Err(format!("the re-sign refused: {err2}"));
            }
            let sig2 = std::fs::read_to_string(doc_path(&dir, &case.name))
                .unwrap()
                .lines()
                .nth(1)
                .unwrap_or("")
                .to_string();
            Ok(format!("signature-stable={}", sig1 == sig2))
        }
        "near_miss_name" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.near_miss_name, case.version, digest
                ),
                None,
            );
            let (ok, _o, err) = build_consumer(&consumer, &registry);
            if ok {
                Ok("the near-miss name resolved".to_string())
            } else {
                Err(err)
            }
        }
        "tamper_source" | "missing_file" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "t");
            let (ok, _o, err) = run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
            if !ok {
                return Err(format!("sign refused: {err}"));
            }
            if case.op == "tamper_source" {
                flip_source_byte(&dir);
            } else {
                std::fs::remove_file(dir.join("src").join("main.mlog")).unwrap();
            }
            let (ok2, _o2, err2) =
                run_mlogpkg(&["verify", "--key", kf.to_str().unwrap()], &dir, None);
            if ok2 {
                Ok("the tampered tree verified".to_string())
            } else {
                Err(err2)
            }
        }
        "foreign_key" | "verify_no_sig" => {
            let dir = temp_case_dir(&case.id);
            write_plain_project(&dir, &case.name, &case.version);
            let _ = pack_ok(&dir);
            let kf = keygen(&dir, "k1");
            if case.op == "foreign_key" {
                let (ok, _o, err) =
                    run_mlogpkg(&["sign", "--key", kf.to_str().unwrap()], &dir, None);
                if !ok {
                    return Err(format!("sign refused: {err}"));
                }
            }
            let kf2 = keygen(&dir, "k2");
            let (ok2, _o2, err2) =
                run_mlogpkg(&["verify", "--key", kf2.to_str().unwrap()], &dir, None);
            if ok2 {
                Ok("the verify passed against the wrong key form".to_string())
            } else {
                Err(err2)
            }
        }
        "manifest_edit" | "key_pin_no_sig" | "key_pin_wrong_key" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            let consumer_key = dir.join("consumer_key.hex");
            let registry_block = if case.op == "manifest_edit" {
                edit_manifest_version(&pkg_dir, &case.name, "9.9.9");
                None
            } else {
                let (ok, _o, err) = run_mlogpkg(
                    &["keygen", "--out", consumer_key.to_str().unwrap()],
                    &dir,
                    None,
                );
                if !ok {
                    return Err(format!("keygen refused: {err}"));
                }
                if case.op == "key_pin_wrong_key" {
                    let attacker = keygen(&dir, "attacker");
                    let (ok2, _o2, err2) = run_mlogpkg(
                        &["sign", "--key", attacker.to_str().unwrap()],
                        &pkg_dir,
                        None,
                    );
                    if !ok2 {
                        return Err(format!("sign refused: {err2}"));
                    }
                }
                Some(format!("verify_key = \"{}\"", consumer_key.display()))
            };
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.name, case.version, digest
                ),
                registry_block.as_deref(),
            );
            let (ok, _o, err) = build_consumer(&consumer, &registry);
            if ok {
                Ok("the tampered/pinned-inconsistent build passed".to_string())
            } else {
                Err(err)
            }
        }
        "advisory_order" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let pkg_dir = write_pkg(&registry, &case.name, &case.version);
            let digest = pack_ok(&pkg_dir);
            edit_manifest_version(&pkg_dir, &case.name, "9.9.9");
            let consumer = write_consumer(
                &dir,
                &format!(
                    "{} = {{ version = \"{}\", digest = \"{}\" }}",
                    case.name, case.version, digest
                ),
                None,
            );
            // the case DATA decides whether a matching advisory row is
            // planted (advisory: true) — the order probe needs the db
            // present to prove the refusal stays INTEGRITY
            let (ok2, _o2, err2) = if case.advisory {
                let adb = dir.join("advisory.toml");
                write_advisory_db(&adb, &case.name, &case.version);
                let mut cmd = Command::new(mlogpkg_bin());
                cmd.args(["build"]).current_dir(&consumer);
                cmd.env("MLOGPKG_REGISTRY", &registry);
                cmd.env("MLOGPKG_ADVISORY_DB", &adb);
                let output = cmd.output().expect("failed to run mlogpkg");
                (
                    output.status.success(),
                    String::from_utf8_lossy(&output.stdout).to_string(),
                    String::from_utf8_lossy(&output.stderr).to_string(),
                )
            } else {
                let (ok, _o, e) = run_mlogpkg(&["build"], &consumer, Some(&registry));
                (ok, String::new(), e)
            };
            if ok2 {
                Ok("the tampered build passed".to_string())
            } else {
                Err(err2)
            }
        }
        "bare_version" => {
            let dir = temp_case_dir(&case.id);
            let registry = dir.join("registry");
            std::fs::create_dir_all(&registry).unwrap();
            let _ = write_pkg(&registry, &case.name, &case.version);
            let consumer =
                write_consumer(&dir, &format!("{} = \"{}\"", case.name, case.version), None);
            let (ok, _o, err) = build_consumer(&consumer, &registry);
            if ok {
                Ok("the bare version built without a digest pin".to_string())
            } else {
                Err(err)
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
fn n1099_conformance_registry_battery() {
    let base = Path::new("conformance/registry");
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
    // goal (25) — the README carries the same number; a deletion is a
    // red, never a silent shrink
    assert!(
        total >= 25,
        "the battery shrank below the recorded goal: {total} < 25 cases"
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
        "n1099 conformance/registry: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
