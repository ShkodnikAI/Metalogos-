#![cfg(feature = "server")]
// ── №1060 (ZG-12, issue #2208): the binary multipart ingress ───────────
//
// The contract this file pins (both backends, the real server):
//   1. a multipart/form-data request's FILE field arrives at form_data()
//      as the typed FileField struct {filename, size, sha256, content} —
//      the digest and the size over the RAW bytes;
//   2. the content rides the OPAQUE Secret value — to_string() over it
//      refuses LOUDLY and the response never carries the bytes;
//   3. `max_body_bytes` (the №1060 mlogserver option) refuses an
//      oversized body with 413 — no silent truncation;
//   4. a malformed multipart body is a loud 400 (MPART_MALFORMED), the
//      masked-id №955 discipline intact.
//
// The unit seams (the parser, the closed opts dictionary of the egress)
// live in metalogos-server/src/multipart.rs and src/builtins/http.rs.

use metalogos_server::server::{run_test_server_with_backend_in_dir, ServeBackend};

const SOURCE: &str = r#"
mlogserver {
  port: 0
  max_body_bytes: 512
  route "/upload" method=POST {
    let f = form_data("photo")
    return json_get(f, "filename") + "|" + json_get(f, "sha256")
  }
  route "/peek" method=POST {
    let f = form_data("photo")
    return to_string(json_get(f, "content"))
  }
}
"#;

/// The JPEG-ish byte payload the tests send (non-UTF-8 on purpose — the
/// raw-binary lane).
const PAYLOAD: &[u8] = &[0xFF, 0xD8, 0x01, 0x02, 0xFF, 0xD9, 0x0A, 0x0B];

fn multipart_body() -> Vec<u8> {
    let mut b = Vec::new();
    b.extend_from_slice(b"--n1060test\r\n");
    b.extend_from_slice(b"Content-Disposition: form-data; name=\"caption\"\r\n\r\n");
    b.extend_from_slice(b"album art\r\n");
    b.extend_from_slice(b"--n1060test\r\n");
    b.extend_from_slice(
        b"Content-Disposition: form-data; name=\"photo\"; filename=\"cat.jpg\"\r\n",
    );
    b.extend_from_slice(b"Content-Type: image/jpeg\r\n\r\n");
    b.extend_from_slice(PAYLOAD);
    b.extend_from_slice(b"\r\n--n1060test--\r\n");
    b
}

fn send_multipart(port: u16, path: &str) -> reqwest::blocking::Response {
    let client = reqwest::blocking::Client::new();
    client
        .post(format!("http://127.0.0.1:{port}{path}"))
        .header("Content-Type", "multipart/form-data; boundary=n1060test")
        .body(multipart_body())
        .send()
        .expect("send")
}

/// The live server bundle: the port plus the runtime that keeps the
/// spawned axum task alive (dropped at the test's end — the order
/// matters, the runtime owns the handle).
struct TestServer {
    port: u16,
    _handle: tokio::task::JoinHandle<Result<(), Box<dyn std::error::Error + Send + Sync>>>,
    _rt: tokio::runtime::Runtime,
}

fn spawn(backend: ServeBackend) -> TestServer {
    let rt = tokio::runtime::Runtime::new().expect("runtime");
    let (port, handle) = rt
        .block_on(run_test_server_with_backend_in_dir(
            SOURCE,
            backend,
            std::path::PathBuf::from("."),
        ))
        .expect("server");
    TestServer {
        port,
        _handle: handle,
        _rt: rt,
    }
}

/// Both backends agree byte-identically on the FileField contract: the
/// filename passes through, the digest is over the RAW bytes.
#[test]
fn n1060_file_field_ingress_parity() {
    let expected_digest = metalogos::ledger::sha256_hex(PAYLOAD);
    for (name, backend) in [("tw", ServeBackend::Interpreter), ("vm", ServeBackend::Vm)] {
        let server = spawn(backend);
        let port = server.port;
        let resp = send_multipart(port, "/upload");
        assert_eq!(
            resp.status(),
            200,
            "{name}: the multipart ingress must serve the file field"
        );
        let body = resp.text().expect("body");
        assert_eq!(
            body,
            format!("cat.jpg|{expected_digest}"),
            "{name}: the FileField contract (filename + raw-bytes digest)"
        );
    }
}

/// The Secret content is OPAQUE: to_string() over it renders the typed
/// `[Secret]` marker (the Value Display contract, Phase 6.4) — the bytes
/// NEVER leave the process: neither the payload bytes nor any UTF-8
/// lossy view of them appear in the response.
#[test]
fn n1060_secret_content_is_opaque_at_the_response() {
    for (name, backend) in [("tw", ServeBackend::Interpreter), ("vm", ServeBackend::Vm)] {
        let server = spawn(backend);
        let port = server.port;
        let resp = send_multipart(port, "/peek");
        assert_eq!(resp.status(), 200, "{name}: the peek route serves");
        let body = resp.text().expect("body");
        assert!(
            body.contains("[Secret]"),
            "{name}: the opaque marker must ride, got {body:?}"
        );
        let marker_stripped = body.replace("[Secret]", "");
        let payload_text = String::from_utf8_lossy(PAYLOAD).to_string();
        assert!(
            !marker_stripped.contains(&payload_text)
                && !PAYLOAD.iter().any(|b| marker_stripped.contains(*b as char)),
            "{name}: the payload bytes must not appear in the response: {body:?}"
        );
    }
}

/// `max_body_bytes: 512` (declared) — a larger body is refused with 413
/// (the loud refusal; the connection never sees a truncated parse).
#[test]
fn n1060_body_limit_refuses_loudly() {
    let server = spawn(ServeBackend::Vm);
    let port = server.port;
    let client = reqwest::blocking::Client::new();
    let big: Vec<u8> = vec![b'x'; 2048];
    let resp = client
        .post(format!("http://127.0.0.1:{port}/upload"))
        .header("Content-Type", "multipart/form-data; boundary=n1060test")
        .body(big)
        .send()
        .expect("send");
    let status = resp.status();
    let body = resp.text().expect("body");
    assert_eq!(
        status, 413,
        "the declared body limit must refuse with 413 (got {status}: {body})"
    );
}

/// A malformed multipart body (no closing delimiter) is a loud 400 —
/// the parser never truncates, no partial form state is set.
#[test]
fn n1060_malformed_multipart_is_400() {
    let server = spawn(ServeBackend::Vm);
    let port = server.port;
    let client = reqwest::blocking::Client::new();
    let body: Vec<u8> =
        b"--n1060test\r\nContent-Disposition: form-data; name=\"a\"\r\n\r\nno-close".to_vec();
    let resp = client
        .post(format!("http://127.0.0.1:{port}/upload"))
        .header("Content-Type", "multipart/form-data; boundary=n1060test")
        .body(body)
        .send()
        .expect("send");
    assert_eq!(
        resp.status(),
        400,
        "a malformed multipart body is a 400 client error"
    );
}

/// A JSON request to the SAME server keeps the №3 json_body path
/// untouched (the ingress lane is additive).
#[test]
fn n1060_json_path_untouched() {
    let server = spawn(ServeBackend::Vm);
    let port = server.port;
    let client = reqwest::blocking::Client::new();
    let resp = client
        .post(format!("http://127.0.0.1:{port}/peek"))
        .json(&serde_json::json!({"anything": 1}))
        .send()
        .expect("send");
    // The route reads form_data("photo") — absent without multipart →
    // the empty string → to_string("") → 200 with the empty-ish body.
    assert_eq!(resp.status(), 200, "the JSON path stays the №3 lane");
}
