// ── Naryad №1134 (issue #2384, P0, security/core): the S1/S2 perimeter pins ──
//
// Contract (issue #2384):
// * S1 — TLS verification in the DAV clients is ALWAYS on; the ONLY route
//   to an insecure-certs client is the exact-host allow-list
//   METALOGOS_DAV_ALLOW_SELF_SIGNED (src/builtins/dav_tls.rs), the bypass
//   prints a loud [security] event, and `danger_accept_invalid_certs` is
//   in clippy.toml disallowed-methods (a NEW call site outside dav_tls.rs
//   = a CI error). This file pins the STATIC surface (the clippy gate and
//   the env documentation); the BEHAVIOR pins live in the dav_tls unit
//   tests (12 legs: the exact-match semantics, the userinfo/suffix
//   red-team probes, the fail-closed hostless shape).
// * S2 — deny.toml [advisories].ignore is EMPTY (the four zip criticals
//   died with their own recorded removal trigger: candle-core 0.11.1 +
//   zip 9.4.0 in Cargo.lock, review 2026-11-17 passed); every FUTURE
//   ignore entry must carry a future `review YYYY-MM-DD` date — guarded
//   by scripts/ci/deny_ignore_expiry.sh, the blocking CI job
//   `deny-ignore-expiry`. The mutation leg proves an expired entry exits 1.
//
// Verify: cargo test --test naryad_1134_security_perimeter

// №475's fs_gate ratchet targets PRODUCTION I/O paths; this pin test
// reads/writes the repo files and its own temp fixtures by design — the
// scoped allow mirrors the naryad_481 / ignore_reasons_lint posture.
#![allow(clippy::disallowed_methods)]

use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo_root().join(path))
        .unwrap_or_else(|e| panic!("{} must be readable: {}", path, e))
}

// ── S1: the clippy ratchet ──

#[test]
fn n1134_s1_clippy_disallows_danger_accept_invalid_certs() {
    let clippy_toml = read("clippy.toml");
    assert!(
        clippy_toml.contains("reqwest::ClientBuilder::danger_accept_invalid_certs"),
        "clippy.toml must name the async client builder"
    );
    assert!(
        clippy_toml.contains("reqwest::blocking::ClientBuilder::danger_accept_invalid_certs"),
        "clippy.toml must name the blocking client builder (the DAV surface)"
    );
    assert!(
        clippy_toml.contains("1134"),
        "the disallowed-methods entry carries the naryad reference"
    );
}

#[test]
fn n1134_s1_env_form_is_fixed_in_the_example() {
    let env_example = read(".env.example");
    assert!(
        env_example.contains("METALOGOS_DAV_ALLOW_SELF_SIGNED"),
        "the allow-list variable is documented in .env.example (the №481 loud-env registry posture)"
    );
    assert!(
        env_example.contains("Exact host names"),
        "the documented form says EXACT host names (no wildcard)"
    );
}

#[test]
fn n1134_s1_danger_accept_invalid_certs_lives_only_in_dav_tls() {
    // The mutation contract for the TLS ratchet: a NEW raw call site
    // (outside the allow-list decision module) reddens this scan — and
    // clippy reddens the build itself via disallowed-methods.
    let mut offenders: Vec<String> = Vec::new();
    for dir in ["src", "metalogos-server/src"] {
        for entry in walk_rust_files(&repo_root().join(dir)) {
            let text = std::fs::read_to_string(&entry).unwrap_or_default();
            if text.contains("danger_accept_invalid_certs") && !entry.ends_with("dav_tls.rs") {
                offenders.push(entry.display().to_string());
            }
        }
    }
    assert!(
        offenders.is_empty(),
        "danger_accept_invalid_certs must appear ONLY in src/builtins/dav_tls.rs (the №1134 legal sites), found: {:?}",
        offenders
    );
}

#[test]
fn n1134_s1_dav_clients_ride_the_perimeter() {
    for (file, surface) in [
        ("src/builtins/contacts.rs", "card_"),
        ("src/builtins/calendar.rs", "cal_"),
    ] {
        let text = read(file);
        assert!(
            text.contains("dav_tls::build_dav_client")
                || text.contains("super::dav_tls::build_dav_client"),
            "{} must route its client build through the №1134 perimeter",
            file
        );
        assert!(
            !text.contains(".danger_accept_invalid_certs"),
            "{} must not carry a raw TLS bypass",
            file
        );
        assert!(
            text.contains(&format!("\"{}connect\"", surface)),
            "{} keeps its connect surface name on the client build",
            file
        );
    }
}

// ── S2: the deny.toml staleness ratchet ──

#[test]
fn n1134_s2_deny_toml_ignore_list_is_empty() {
    let deny_toml = read("deny.toml");
    let advisory_section = deny_toml
        .split("[advisories]")
        .nth(1)
        .expect("[advisories] section exists");
    let ignore_block = advisory_section
        .split("[licenses]")
        .next()
        .expect("the advisory section ends before [licenses]");
    // Extract the ACTUAL ignore assignment (the lines of the `ignore = [`
    // table) — the explanatory comments above it may legitimately name
    // the removed history.
    let ignore_assignment: String = {
        let mut inside = false;
        let mut acc = String::new();
        for line in ignore_block.lines() {
            if line.trim_start().starts_with("ignore") {
                inside = true;
            }
            if inside {
                acc.push_str(line);
                acc.push('\n');
                if line.trim_start().starts_with(']') {
                    break;
                }
            }
        }
        acc
    };
    // The four zip criticals are REMOVED (the trigger fired: candle-core
    // 0.11.1 + zip 9.4.0 in Cargo.lock); no RUSTSEC id remains in the
    // ignore assignment of the advisory section.
    assert!(
        !ignore_assignment.contains("RUSTSEC-"),
        "the advisory ignore block must be empty after №1134 (the removal trigger fired); block: {}",
        ignore_assignment
    );
}

#[test]
fn n1134_s2_expiry_gate_passes_on_main() {
    let out = Command::new("bash")
        .arg(repo_root().join("scripts/ci/deny_ignore_expiry.sh"))
        .arg(repo_root().join("deny.toml"))
        .output()
        .expect("the gate script must run");
    assert!(
        out.status.success(),
        "the expiry gate must pass on main (empty ignore list); stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

#[test]
fn n1134_s2_mutation_expired_ignore_is_red() {
    // THE mutation contract: re-adding the stale S2 shape (an entry with
    // a passed review date) must exit 1 with the entry named.
    let dir = tempfile::tempdir().expect("tempdir");
    let stale = dir.path().join("deny_stale.toml");
    std::fs::write(
        &stale,
        "[advisories]\nignore = [\n    { id = \"RUSTSEC-2026-0367\", reason = \"zip SUID/SGID extraction — the S2 shape (review 2026-11-17)\" },\n]\n",
    )
    .expect("write stale config");
    let out = Command::new("bash")
        .arg(repo_root().join("scripts/ci/deny_ignore_expiry.sh"))
        .arg(&stale)
        .output()
        .expect("the gate script must run");
    assert!(
        !out.status.success(),
        "an expired review date must exit 1 (the S2 mutation)"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("RUSTSEC-2026-0367"),
        "the gate names the offending entry: {}",
        stderr
    );
}

#[test]
fn n1134_s2_mutation_undated_ignore_is_red() {
    let dir = tempfile::tempdir().expect("tempdir");
    let undated = dir.path().join("deny_undated.toml");
    std::fs::write(
        &undated,
        "[advisories]\nignore = [\n    { id = \"RUSTSEC-2026-1111\", reason = \"no review date here\" },\n]\n",
    )
    .expect("write undated config");
    let out = Command::new("bash")
        .arg(repo_root().join("scripts/ci/deny_ignore_expiry.sh"))
        .arg(&undated)
        .output()
        .expect("the gate script must run");
    assert!(
        !out.status.success(),
        "an entry without a review date must exit 1"
    );
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("RUSTSEC-2026-1111"),
        "the gate names the offending entry: {}",
        stderr
    );
}

#[test]
fn n1134_s2_expiry_gate_is_a_blocking_ci_job() {
    let ci = read(".github/workflows/ci.yml");
    assert!(
        ci.contains("deny-ignore-expiry (blocking)"),
        "the expiry gate is a blocking CI job"
    );
    assert!(
        ci.contains("scripts/ci/deny_ignore_expiry.sh"),
        "the CI job runs the gate script"
    );
}

// ── the scan helper ──

fn walk_rust_files(root: &Path) -> Vec<PathBuf> {
    let mut out = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let Ok(entries) = std::fs::read_dir(&dir) else {
            continue;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
                if name == "target" || name.starts_with('.') {
                    continue;
                }
                stack.push(path);
            } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                out.push(path);
            }
        }
    }
    out
}
