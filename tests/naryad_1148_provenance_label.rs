#![allow(clippy::disallowed_methods)]

// ── Naryad №1148 (issue #2421, волна W-D — D2, P1, [std][security]) ────
//
// The HTTP label channel of the artifact-provenance three-channels spec
// (v0.2, ADR-0243 §2): the respond-family egress carries
//   - `X-Content-Provenance` — the boundary record's record digest (the
//     digest binding of the manifest row), and
//   - `Content-Signature` — `hmac-sha256=<hex>` over the EXACT response
//     bytes under the attest key surface (METALOGOS_ATTEST_KEY — the
//     №1143 contour, the №1134 posture: unset = the honest dev state,
//     malformed = the loud defect).
//
// The env ladder lives in ONE test (the kernel reads the process env;
// parallel tests would race the set/unset windows — the whole contract
// is asserted sequentially). The pure-key signature math is asserted
// through the interpreter surface; the trailer vocabulary is pinned by
// the kernel's own negative controls (src/provenance.rs, mod kernel_tests)
// and by the CLI companion e2e (metalogos-server/tests/
// naryad_1148_bundle_trailer.rs).

use metalogos::interpreter::{Interpreter, Value};
use metalogos::provenance;

const KEY: &str = "1122334455667788112233445566778811223344556677881122334455667788";

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

fn call_builtin(name: &str, args: &[Value]) -> Result<Value, String> {
    let interp = Interpreter::new();
    let f = interp
        .get_builtin(name)
        .unwrap_or_else(|| panic!("{} must be registered", name));
    f(args)
}

fn response_parts(v: Value) -> (u16, String, Vec<(String, String)>) {
    match v {
        Value::HttpResponse {
            status,
            body,
            headers,
            ..
        } => (status, body, headers),
        other => panic!("expected HttpResponse, got {}", other.type_name()),
    }
}

fn header<'a>(headers: &'a [(String, String)], name: &str) -> Option<&'a str> {
    headers
        .iter()
        .find(|(k, _)| k.eq_ignore_ascii_case(name))
        .map(|(_, v)| v.as_str())
}

fn hmac_hex(key: &[u8; 32], body: &[u8]) -> String {
    use hmac::{Hmac, KeyInit, Mac};
    let mut mac = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(key).unwrap();
    mac.update(body);
    mac.finalize()
        .into_bytes()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// The whole HTTP-label contract, env-serial (see the file header).
#[test]
fn the_http_label_channel_contract() {
    // ── leg 1: the key UNSET — the honest dev state ──
    std::env::remove_var("METALOGOS_ATTEST_KEY");
    let (status, _body, headers) = response_parts(
        call_builtin("respond", &[s("200 OK"), s("the dev body")]).expect("respond passes"),
    );
    assert_eq!(status, 200);
    let binding =
        header(&headers, "X-Content-Provenance").expect("the digest binding is always present");
    assert_eq!(binding.len(), 64, "the record digest is 64 hex");
    assert!(
        binding.bytes().all(|b| b.is_ascii_hexdigit()),
        "the binding is hex, got {binding}"
    );
    assert!(
        header(&headers, "Content-Signature").is_none(),
        "the unset key = the honest dev state, the keyed header is absent"
    );

    // ── leg 2: the key VALID — the keyed signature over the EXACT bytes ──
    std::env::set_var("METALOGOS_ATTEST_KEY", KEY);
    let seed_bytes: [u8; 32] = {
        let mut out = [0u8; 32];
        for i in 0..32 {
            out[i] = u8::from_str_radix(&KEY[i * 2..i * 2 + 2], 16).unwrap();
        }
        out
    };
    let (_, body2, headers2) = response_parts(
        call_builtin("respond", &[s("200 OK"), s("the signed body")]).expect("respond passes"),
    );
    let sig = header(&headers2, "Content-Signature")
        .expect("the valid key = the keyed header is present");
    let hex = sig
        .strip_prefix("hmac-sha256=")
        .expect("the signature form is hmac-sha256=<hex>");
    assert_eq!(hex, hmac_hex(&seed_bytes, body2.as_bytes()));
    // the digest binding still rides
    assert!(header(&headers2, "X-Content-Provenance").is_some());

    // ── leg 2b: the signature binds the BYTES, not the carrier ──
    let (_, _, h1) =
        response_parts(call_builtin("respond", &[s("200 OK"), s("first")]).expect("passes"));
    let (_, _, h2) =
        response_parts(call_builtin("respond", &[s("200 OK"), s("second")]).expect("passes"));
    let sig1 = header(&h1, "Content-Signature").expect("signed");
    let sig2 = header(&h2, "Content-Signature").expect("signed");
    assert_ne!(sig1, sig2, "different bytes → different signatures");
    let b1 = header(&h1, "X-Content-Provenance").expect("binding");
    let b2 = header(&h2, "X-Content-Provenance").expect("binding");
    assert_ne!(b1, b2, "different bytes → different origin digests");

    // ── leg 3: the html family — emit-beside, the header present ──
    let (_, _, headers3) = response_parts(
        call_builtin("respond_html_doc", &[s("The Title"), s("<p>the body</p>")])
            .expect("respond_html_doc passes"),
    );
    let html_binding = header(&headers3, "X-Content-Provenance")
        .expect("the html family labels its egress too (emit-beside, №873)");
    assert_eq!(html_binding.len(), 64);

    // ── leg 4: the key MALFORMED — the gated path refuses loudly ──
    std::env::set_var("METALOGOS_ATTEST_KEY", "not-hex");
    let err = call_builtin("respond", &[s("200 OK"), s("the body")])
        .expect_err("a malformed key is a defect — the gated path refuses");
    assert!(
        err.contains("METALOGOS_ATTEST_KEY"),
        "the refusal names the defect, got: {err}"
    );

    // cleanup: never leak the env into the sibling tests
    std::env::remove_var("METALOGOS_ATTEST_KEY");
}

/// The code channel: the manifest trailer is the closed vocabulary —
/// the generator line plus the record digest as the attestation of the
/// crossing (the kernel-level negative controls live in
/// src/provenance.rs::kernel_tests; this pins the PUBLIC surface).
#[test]
fn the_manifest_trailer_is_the_closed_vocabulary() {
    provenance::store_reset();
    let m = provenance::emit("respond", b"trailer bytes").expect("the crossing records");
    let t = provenance::trailer_block(&m).expect("the trailer renders");
    let lines: Vec<&str> = t.lines().collect();
    assert_eq!(lines.len(), 2, "nothing invented, got: {t:?}");
    assert!(lines[0].starts_with("AI-Generated-By: mlog/"));
    assert_eq!(
        lines[1],
        format!("AI-Attestation: sha256:{}", m.record_digest)
    );
    provenance::store_reset();
}
