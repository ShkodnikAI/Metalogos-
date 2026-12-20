//! ── Naryad №1134 (issue #2384, P0, security/core): the S3 pin — the strict
//! HMAC key loading ──────────────────────────────────────────────────────
//!
//! Contract (issue #2384, task 3):
//! 1. `load_hmac_key_strict`: a MALFORMED key (length ≠ 64 hex, invalid
//!    hex, wrong decoded byte length, not-UTF-8) → `Err` NAMING the
//!    configuration defect. The old silent fallback ("[WARN] … generating
//!    random key") is a DEFECT against the README §Three Core Ideas
//!    "Degraded means loud" — the serve/mcp-serve boot refuses instead
//!    (pinned here through the same function `build_state` uses).
//! 2. UNSET key → the loud dev-mode WARN + a random 32-byte key (Ok).
//! 3. `run`/`repl` never touch the session contour — the strict refusal
//!    lives only in the serve/mcp-serve boot (by construction: only
//!    `build_state` calls the loader).
//! 4. Mutation contract: restoring the silent fallback reddens the Err
//!    legs; unsetting the strictness reddens the boot-refusal leg.
//!
//! Verify: cargo test -p metalogos-server --test naryad_1134_security_perimeter

#![cfg(feature = "server")]

use metalogos_server::server::{load_hmac_key_strict, run_test_server_with_backend, ServeBackend};

// The env lock is a TOKIO mutex: the two serve-boot legs hold it across
// .await points (the env mutation must cover the whole boot), and a
// std::sync::MutexGuard held across an await is both a clippy error and
// a deadlock risk. Every leg below is #[tokio::test], so the guard
// serializes ALL env-touching legs — the sync and boot ones alike.
static ENV_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

async fn lock_env() -> tokio::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().await
}

struct EnvVar(&'static str);
impl EnvVar {
    fn set(name: &'static str, value: &str) -> Self {
        std::env::set_var(name, value);
        EnvVar(name)
    }
}
impl Drop for EnvVar {
    fn drop(&mut self) {
        std::env::remove_var(self.0);
    }
}

const KEY_ENV: &str = "METALOGOS_HMAC_KEY";

const VALID_KEY: &str = "3f2a9b7c1d4e5f60718293a4b5c6d7e8f90a1b2c3d4e5f60718293a4b5c6d7e8";

#[tokio::test]
async fn n1134_s3_valid_key_loads() {
    let _g = lock_env().await;
    let _env = EnvVar::set(KEY_ENV, VALID_KEY);
    let key = load_hmac_key_strict().expect("a valid 64-hex key must load");
    assert_eq!(key.len(), 32);
    assert_eq!(hex::encode(&key), VALID_KEY);
}

#[tokio::test]
async fn n1134_s3_wrong_length_refuses_and_names_the_defect() {
    let _g = lock_env().await;
    let _env = EnvVar::set(KEY_ENV, "abc123");
    let err = load_hmac_key_strict().expect_err("a malformed key must refuse");
    assert!(err.contains("[HMAC_KEY_INVALID]"), "err: {}", err);
    assert!(
        err.contains(KEY_ENV),
        "the defect names the variable: {}",
        err
    );
    assert!(
        err.contains("length"),
        "the defect names the shape: {}",
        err
    );
    assert!(
        err.contains("openssl rand -hex 32"),
        "the refusal carries the remedy: {}",
        err
    );
}

#[tokio::test]
async fn n1134_s3_invalid_hex_refuses() {
    let _g = lock_env().await;
    let _env = EnvVar::set(
        KEY_ENV,
        "zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz",
    );
    let err = load_hmac_key_strict().expect_err("invalid hex must refuse");
    assert!(err.contains("[HMAC_KEY_INVALID]"), "err: {}", err);
    assert!(err.contains("hex"), "err: {}", err);
}

#[tokio::test]
async fn n1134_s3_short_hex_refuses() {
    let _g = lock_env().await;
    // 64 hex chars decode to exactly 32 bytes by arithmetic, so the
    // decoded-length branch is defense-in-depth; every wrong LENGTH
    // shape rides the length guard — pin the two realistic malformed
    // shapes (a truncated paste, a doubled paste).
    for bad in ["aabbccdd", "aabbccdd".repeat(16).as_str()] {
        let _env = EnvVar::set(KEY_ENV, bad);
        let err = load_hmac_key_strict().expect_err("a wrong-length key must refuse");
        assert!(err.contains("[HMAC_KEY_INVALID]"), "err: {}", err);
        assert!(
            err.contains("length"),
            "the refusal names the defect class: {}",
            err
        );
    }
}

#[cfg(unix)]
#[tokio::test]
async fn n1134_s3_non_utf8_refuses() {
    use std::os::unix::ffi::OsStrExt;
    let _g = lock_env().await;
    let bad = std::ffi::OsStr::from_bytes(&[0xff, 0xfe, 0x31]);
    unsafe {
        // The env-var mutation with a non-UTF-8 value is only expressible
        // through the std::os API; the process-global lock serializes it.
        std::env::set_var(KEY_ENV, bad);
    }
    let err = load_hmac_key_strict().expect_err("a non-UTF-8 key must refuse");
    unsafe {
        std::env::remove_var(KEY_ENV);
    }
    assert!(err.contains("[HMAC_KEY_INVALID]"), "err: {}", err);
    assert!(err.contains("UTF-8"), "err: {}", err);
}

#[tokio::test]
async fn n1134_s3_unset_is_the_loud_dev_mode() {
    let _g = lock_env().await;
    std::env::remove_var(KEY_ENV);
    let key = load_hmac_key_strict().expect("an unset key is the honest dev mode");
    assert_eq!(key.len(), 32);
    // The dev key is random: two consecutive dev-mode loads differ.
    let key2 = load_hmac_key_strict().expect("second dev-mode load");
    assert_ne!(key, key2, "the dev-mode key must be freshly random");
}

#[tokio::test]
async fn n1134_s3_mutation_silent_fallback_is_red() {
    // THE mutation contract: if the silent fallback is restored (the old
    // `load_hmac_key` shape — log a WARN, return a random key), EVERY
    // malformed-key leg above goes red because the loader returns Ok.
    // This leg re-states the strongest one so a partial revert cannot
    // hide behind the other tests being touched.
    let _g = lock_env().await;
    let _env = EnvVar::set(
        KEY_ENV,
        "not-a-key-at-all-but-long-enough-to-pass-length?no",
    );
    assert!(load_hmac_key_strict().is_err());
}

// ── the serve boot behavior (the same circuit `mlog serve` runs) ──

static SERVE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

const N1134_PROGRAM: &str = r#"
mlogserver {
  port: 18134
  route "/ping" method=GET { return respond("200", "pong") }
}
"#;

#[tokio::test]
async fn n1134_s3_serve_boot_refuses_on_malformed_key() {
    let _g = lock_env().await;
    let _serve = SERVE_LOCK.lock().await;
    let _env = EnvVar::set(KEY_ENV, "short");
    let boot = run_test_server_with_backend(N1134_PROGRAM, ServeBackend::Interpreter).await;
    let err = boot.expect_err("a malformed METALOGOS_HMAC_KEY must refuse the serve boot");
    let text = format!("{}", err);
    assert!(
        text.contains("server startup aborted"),
        "the refusal names the boot boundary: {}",
        text
    );
    assert!(
        text.contains("[HMAC_KEY_INVALID]"),
        "the refusal names the configuration defect: {}",
        text
    );
    assert!(
        text.contains(KEY_ENV),
        "the refusal names the variable: {}",
        text
    );
}

#[tokio::test]
async fn n1134_s3_serve_boot_survives_unset_key_dev_mode() {
    let _g = lock_env().await;
    let _serve = SERVE_LOCK.lock().await;
    std::env::remove_var(KEY_ENV);
    // The honest dev posture is PRESERVED: unset → the loud WARN +
    // a random key + a running server (the №29 §2.1 contract, unchanged
    // for the unset state by №1134). The handle is NOT awaited — the
    // server runs until the task is dropped (the mock_llm posture).
    let (port, handle) = run_test_server_with_backend(N1134_PROGRAM, ServeBackend::Interpreter)
        .await
        .expect("the unset-key dev mode must boot");
    assert!(port > 0, "the boot returned a real port");
    handle.abort();
}
