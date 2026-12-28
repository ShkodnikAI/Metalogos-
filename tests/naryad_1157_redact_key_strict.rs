// ── Naryad №1157 (issue #2437) — the red-team-2026-12-25-n1148 follow-up ──
//
// F4 (BYPASS, P1): the strict `METALOGOS_REDACT_KEY` loader on the
// `redact(…, "hash_keyed")` carrier — the №1134 form (`load_hmac_key_strict`
// is the in-repo pattern). Before this naryad a set-but-malformed key was
// silently HMAC'd AS RAW BYTES (the auditor recomputed
// `HMAC-SHA256(key=b"tooshort", msg=b"secret123")` byte-exact) and on the
// public-conf path it silently degraded to the unset default — the keyed
// binding COULD silently degrade, the exact shape P2 forbids. Now:
//   - a malformed key (wrong length, invalid hex, not UTF-8) is a DEFECT —
//     the loud named `[REDACT_KEY_INVALID]` refusal ALWAYS (the key is
//     process-scoped configuration, not a per-call fact);
//   - unset/empty stays the honest fail-closed state it already was
//     (B1/№806);
//   - a VALID 64-hex/32-byte key still hashes, and the digest binds to the
//     DECODED bytes (pinned byte-exact against an independent HMAC here).
//
// F2 (latent, P2): the `headers:` field of a PROGRAM-built struct literal
// is the kernel-only surface — the static lane refuses it at compile time
// ([HTTP_HEADER_NOT_ALLOWED], the sharper [HTTP_HEADER_INJECTION] verdict
// for a literal CR/LF entry — the p21/p21b red-team probes that used to
// PASS `mlog check`). The runtime twin lives in the server's
// value_to_response (the metalogos-server test pins the 500 refusal).
//
// The file-scoped allow mirrors tests/naryad_326_redact_policies.rs: the
// real env + the process-global key env are the test surface by design.
#![allow(clippy::disallowed_methods)]

use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

use metalogos::audit::{audit_category_a, Severity};
use metalogos::builtins::string::redact_string;
use std::sync::Mutex;

// The env-mutation lock (the n326/n716 лекало): METALOGOS_REDACT_KEY is
// process-global, the mutations serialize on this lock.
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner())
}

const VALID_KEY: &str = "abababababababababababababababababababababababababababababababab";

/// The independent raw-byte HMAC the OLD (pre-№1157) behavior would have
/// produced for a malformed key — the F4 regression anchor.
fn raw_hmac_hex(key_bytes: &[u8], msg: &str) -> String {
    type HmacSha256 = Hmac<Sha256>;
    let mut mac = HmacSha256::new_from_slice(key_bytes).expect("hmac accepts any key length");
    mac.update(msg.as_bytes());
    let out = mac.finalize().into_bytes();
    out.iter().map(|b| format!("{b:02x}")).collect()
}

#[test]
fn n1157_f4_malformed_key_refuses_loud_and_never_hmacs_raw_bytes() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    // The auditor's exact probe: METALOGOS_REDACT_KEY=tooshort.
    std::env::set_var("METALOGOS_REDACT_KEY", "tooshort");
    let out = redact_string("secret123", "hash_keyed");
    match prev {
        Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
        None => std::env::remove_var("METALOGOS_REDACT_KEY"),
    }
    let msg = match out {
        Ok(v) => panic!("the malformed key must refuse, got {v}"),
        Err(m) => m,
    };
    assert!(
        msg.contains("[REDACT_KEY_INVALID]"),
        "the refusal names the defect stamp: {msg}"
    );
    assert!(
        msg.contains("64 hex chars"),
        "the refusal names the expected shape: {msg}"
    );
    // The BYPASS regression: the old digest
    // HMAC-SHA256(key=b"tooshort", msg=b"secret123") must never be
    // reachable — the refusal fires BEFORE any HMAC state exists, so the
    // raw-byte digest of the malformed key material is dead by
    // construction (the refusal is an Err; this assertion pins the shape).
    let old_digest = raw_hmac_hex(b"tooshort", "secret123");
    assert!(
        !msg.contains(&old_digest),
        "the refusal must not carry the raw-byte digest: {msg}"
    );
}

#[test]
fn n1157_f4_length_variants_refuse() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    // 63 hex chars (one nibble short), 66 hex chars (a byte over) — the
    // №1134 length discipline, every off-length refuses.
    for bad in [VALID_KEY[..63].to_string(), format!("{}a", VALID_KEY)] {
        let bad_len = bad.len();
        std::env::set_var("METALOGOS_REDACT_KEY", bad);
        let out = redact_string("x", "hash_keyed");
        match &prev {
            Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
            None => std::env::remove_var("METALOGOS_REDACT_KEY"),
        }
        let msg = match out {
            Ok(v) => panic!("length-{bad_len} key must refuse, got {v}"),
            Err(m) => m,
        };
        assert!(
            msg.contains("[REDACT_KEY_INVALID]"),
            "length {bad_len} refuses with the stamp: {msg}"
        );
    }
}

#[test]
fn n1157_f4_non_hex_64_char_key_refuses() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    // 64 chars, valid length, INVALID hex — the right-length wrong-material
    // form (the auditor's p30 v4 contrast probe generalizes).
    std::env::set_var("METALOGOS_REDACT_KEY", "zz".repeat(32));
    let out = redact_string("x", "hash_keyed");
    match prev {
        Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
        None => std::env::remove_var("METALOGOS_REDACT_KEY"),
    }
    let msg = match out {
        Ok(v) => panic!("the non-hex key must refuse, got {v}"),
        Err(m) => m,
    };
    assert!(
        msg.contains("[REDACT_KEY_INVALID]") && msg.contains("not valid hex"),
        "the non-hex key refuses with the hex verdict: {msg}"
    );
}

#[test]
fn n1157_f4_valid_key_hashes_decoded_bytes_byte_exact() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    std::env::set_var("METALOGOS_REDACT_KEY", VALID_KEY);
    let a = redact_string("secret123", "hash_keyed");
    let b = redact_string("secret123", "hash_keyed");
    match prev {
        Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
        None => std::env::remove_var("METALOGOS_REDACT_KEY"),
    }
    let a = a.expect("the valid 64-hex key hashes");
    let b = b.expect("the valid 64-hex key hashes");
    assert_eq!(a, b, "deterministic under the same key");
    assert!(a.starts_with("[HMAC:"), "shape: {a}");
    let hex = a
        .trim_start_matches("[HMAC:")
        .trim_end_matches("] hex")
        .to_string();
    assert_eq!(hex.len(), 64, "the full HMAC-SHA256 hex, got: {a}");
    // Byte-exact: the digest binds to the DECODED 32 bytes, not to the
    // hex string's ASCII bytes (the old raw-key ambiguity is retired on
    // BOTH sides — the valid side is pinned here, the malformed side by
    // the refusal above).
    let decoded = {
        // hex::decode is not re-exported; compute the expected digest via
        // the same nibble math (VALID_KEY is pure hex by construction).
        let mut bytes = Vec::with_capacity(32);
        for pair in VALID_KEY.as_bytes().as_chunks::<2>().0 {
            let hi = (pair[0] as char).to_digit(16).expect("hex digit");
            let lo = (pair[1] as char).to_digit(16).expect("hex digit");
            bytes.push(((hi << 4) | lo) as u8);
        }
        bytes
    };
    assert_eq!(hex, raw_hmac_hex(&decoded, "secret123"));
}

#[test]
fn n1157_f4_unset_and_empty_still_refuse_fail_closed() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    // Unset: the honest fail-closed state (B1/№806) — unchanged.
    std::env::remove_var("METALOGOS_REDACT_KEY");
    let out = redact_string("x", "hash_keyed");
    let msg = match out {
        Ok(v) => panic!("the unset key must refuse, got {v}"),
        Err(m) => m,
    };
    assert!(
        msg.contains("METALOGOS_REDACT_KEY") && msg.contains("fail-closed"),
        "the unset refusal keeps the №806 wording: {msg}"
    );
    // Empty: the same family.
    std::env::set_var("METALOGOS_REDACT_KEY", "   ");
    let out = redact_string("x", "hash_keyed");
    match prev {
        Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
        None => std::env::remove_var("METALOGOS_REDACT_KEY"),
    }
    let msg = match out {
        Ok(v) => panic!("the empty key must refuse, got {v}"),
        Err(m) => m,
    };
    assert!(
        msg.contains("set but EMPTY"),
        "the empty refusal keeps the №806 wording: {msg}"
    );
}

#[test]
fn n1157_f4_both_backends_refuse_the_malformed_key() {
    let _g = lock_env();
    let prev = std::env::var("METALOGOS_REDACT_KEY").ok();
    std::env::set_var("METALOGOS_REDACT_KEY", "tooshort");
    let src = "pattern C(_input: String) -> String {\n  return redact(\"secret123\", \"hash_keyed\")\n}\nflow Main { input: String = \"x\" -> C -> output }";
    let tw = metalogos::run_program(src).map(|o| o.unwrap_or_default());
    let base = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let vm = (|| -> Result<String, String> {
        let declarations = metalogos::parser::parse(src).map_err(|e| format!("parse: {e}"))?;
        let mut comp = metalogos::compiler::Compiler::with_std_root(base.to_path_buf());
        let program = comp.compile(declarations)?;
        let mut vm = metalogos::vm::Vm::new();
        vm.run(program).map(|o| o.unwrap_or_default())
    })();
    match prev {
        Some(v) => std::env::set_var("METALOGOS_REDACT_KEY", v),
        None => std::env::remove_var("METALOGOS_REDACT_KEY"),
    }
    for (backend, res) in [("TW", tw), ("VM", vm)] {
        let err = res.expect_err("{backend}: the malformed key refuses on both backends");
        assert!(
            err.contains("[REDACT_KEY_INVALID]"),
            "{backend}: the typed stamp rides the refusal: {err}"
        );
    }
}

// ── F2: the program struct `headers` field is the kernel-only surface ──

fn findings_for(source: &str) -> Vec<(String, Severity, String)> {
    let decls = metalogos::parser::parse(source).expect("parse");
    audit_category_a(&decls, source)
        .into_iter()
        .map(|f| (f.check_id.to_string(), f.severity, f.message))
        .collect()
}

#[test]
fn n1157_f2_struct_headers_field_refused_at_check_time() {
    // The p21 red-team probe verbatim shape: the route-tail struct
    // literal with forged label headers — used to PASS `mlog check`.
    let src = r#"
mlogserver { port: 8110
  route "/s" method = GET {
    let r = { status: 200, body: "smuggle?", content_type: "text/plain", headers: ["X-Content-Provenance: aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa", "Content-Signature: hmac-sha256=bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb", "X-Evil: injected"] }
    return r
  }
}
"#;
    let findings = findings_for(src);
    assert!(
        findings
            .iter()
            .any(|(id, sev, msg)| id == "HTTP_HEADER_NOT_ALLOWED"
                && *sev == Severity::Error
                && msg.contains("`headers` field")),
        "the field-level refusal fires: {findings:?}"
    );
    // The per-entry verdicts sharpen the report: the forged label names.
    assert!(
        findings
            .iter()
            .any(|(id, _, msg)| id == "HTTP_HEADER_NOT_ALLOWED"
                && msg.contains("X-Content-Provenance")),
        "the forged label-header entry names itself: {findings:?}"
    );
    assert!(
        findings
            .iter()
            .any(|(id, _, msg)| id == "HTTP_HEADER_NOT_ALLOWED" && msg.contains("X-Evil")),
        "the smuggled entry names itself: {findings:?}"
    );
}

#[test]
fn n1157_f2_crlf_entry_reports_injection() {
    // The p21b red-team probe: the raw CR/LF smuggle inside an
    // allowlisted NAME — the sharper injection verdict.
    let src = r#"
mlogserver { port: 8111
  route "/s" method = GET {
    let r = { status: 200, body: "crlf struct?", content_type: "text/plain", headers: ["Cache-Control: no-store\r\nX-Evil: injected"] }
    return r
  }
}
"#;
    let findings = findings_for(src);
    assert!(
        findings
            .iter()
            .any(|(id, sev, msg)| id == "HTTP_HEADER_INJECTION"
                && *sev == Severity::Error
                && msg.contains("CR/LF/NUL")),
        "the CR/LF entry reports the injection verdict: {findings:?}"
    );
}

#[test]
fn n1157_f2_clean_route_without_struct_headers_stays_clean() {
    // The sanctioned surface (respond + the allowlisted set_header) is
    // untouched — no struct-`headers` refusal fires on it.
    let src = r#"
mlogserver { port: 8112
  route "/s" method = GET {
    let r = respond("200", "ok")
    let r2 = set_header(r, "Cache-Control", "no-store")
    return r2
  }
}
"#;
    let findings = findings_for(src);
    assert!(
        !findings
            .iter()
            .any(|(_, _, msg)| msg.contains("`headers` field")),
        "the clean route must not carry the struct-headers refusal: {findings:?}"
    );
}

#[test]
fn n1157_f2_struct_without_headers_field_is_untouched() {
    // Generic user structs keep their freedom — only the `headers` NAME
    // is the kernel-only surface, no other field is refused.
    let src = r#"
mlogserver { port: 8113
  route "/s" method = GET {
    let r = { status: 200, body: "plain struct", content_type: "text/plain" }
    return r
  }
}
"#;
    let findings = findings_for(src);
    assert!(
        !findings
            .iter()
            .any(|(id, _, _)| id == "HTTP_HEADER_NOT_ALLOWED" || id == "HTTP_HEADER_INJECTION"),
        "a plain struct must not trip the header gate: {findings:?}"
    );
}
