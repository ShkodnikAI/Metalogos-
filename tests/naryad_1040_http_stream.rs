// ── tests/naryad_1040_http_stream.rs ────────────────────────────────────
// Наряд №1040 (ZG-9, gh#2145, P2, [std][http]): http_post_stream — the
// pull-based streaming POST with THE LIMITS AS THE SIGNATURE.
//
// The wave's core claim: the streaming without the explicit byte/timeout
// budget is a DoS in waiting — the missing max_bytes/timeout_ms refuses
// LOUDLY ([HTTP_LIMITS_REQUIRED]), never defaults silently; the budget is
// enforced DURING the stream (the over-cap refuses loudly and drops the
// connection — the silent truncation would LAUNDER the partial response
// into a fake-complete payload). The protocol shape mirrors
// llm_stream_open/next/close (the office's pull idiom).
//
// The compile-shape demo lives in examples/p_http_stream.mlog (the
// corpus compile-checks it; the runtime scenario runs HERE). The scenarios run against the local Python server
// (tests/p1040_stream_server.py, port 18840 — the chunked delivery with
// the flushes). SERIAL: one port, one process slot — the whole file runs
// serially (the same pattern as naryad_76/naryad_71).

#![allow(clippy::disallowed_methods)]

use metalogos::builtins::Builtins;
use metalogos::interpreter::Value;
use serial_test::serial;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::Duration;

const SERVER_PORT: u16 = 18840;

struct ServerGuard(Child);

impl ServerGuard {
    fn spawn() -> Self {
        let child = Command::new("python3")
            .arg("tests/p1040_stream_server.py")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .expect("spawn the p1040 server");
        // the readiness wait
        for _ in 0..50 {
            if std::net::TcpStream::connect(("127.0.0.1", SERVER_PORT)).is_ok() {
                break;
            }
            thread::sleep(Duration::from_millis(100));
        }
        ServerGuard(child)
    }
}

impl Drop for ServerGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

fn allow_loopback_egress() {
    // The SSRF guard killswitch (the tests hit the local server by design;
    // the production path stays fail-closed — the same posture as №76).
    std::env::set_var("METALOGOS_HTTP_ALLOW_PRIVATE", "1");
}

fn builtin(name: &str) -> metalogos::builtins::BuiltinFn {
    let b = Builtins::new();
    *b.get(name).expect("the stream builtin must be registered")
}

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

fn opts(max_bytes: f64, timeout_ms: f64) -> Value {
    Value::Struct {
        type_name: "StreamOpts".to_string(),
        fields: [
            ("max_bytes".to_string(), Value::Float(max_bytes)),
            ("timeout_ms".to_string(), Value::Float(timeout_ms)),
        ]
        .into_iter()
        .collect(),
    }
}

fn opts_without(max_bytes: Option<f64>, timeout_ms: Option<f64>) -> Value {
    let mut fields = Vec::new();
    if let Some(b) = max_bytes {
        fields.push(("max_bytes".to_string(), Value::Float(b)));
    }
    if let Some(t) = timeout_ms {
        fields.push(("timeout_ms".to_string(), Value::Float(t)));
    }
    Value::Struct {
        type_name: "StreamOpts".to_string(),
        fields: fields.into_iter().collect(),
    }
}

// The 64 KiB body — the server echoes it back multiplied (the /stream ×3,
// the /big ×8): enough bytes that the pull protocol delivers in MULTIPLE
// chunks and the budget wall is actually hit.
fn big_body() -> String {
    "x".repeat(64 * 1024)
}

// ── THE LIMITS ARE THE SIGNATURE ────────────────────────────────────────

#[test]
#[serial]
fn n1040_missing_opts_refuses_loudly() {
    let open = builtin("http_post_stream_open");
    // The 2-arg call: no opts at all — the ARITY-level refusal names the
    // limits contract.
    let err =
        open(&[s("http://127.0.0.1:18840/stream"), s("body")]).expect_err("the opts are mandatory");
    assert!(
        err.contains("HTTP_LIMITS_REQUIRED"),
        "the missing opts refuse [HTTP_LIMITS_REQUIRED], got: {err}"
    );
    // The opts present but the max_bytes field MISSING — the same loud lane.
    let err = open(&[
        s("http://127.0.0.1:18840/stream"),
        s("body"),
        opts_without(None, Some(5000.0)),
    ])
    .expect_err("the max_bytes is mandatory");
    assert!(
        err.contains("HTTP_LIMITS_REQUIRED") && err.contains("max_bytes"),
        "got: {err}"
    );
    // The timeout_ms MISSING — the same.
    let err = open(&[
        s("http://127.0.0.1:18840/stream"),
        s("body"),
        opts_without(Some(100000.0), None),
    ])
    .expect_err("the timeout_ms is mandatory");
    assert!(
        err.contains("HTTP_LIMITS_REQUIRED") && err.contains("timeout_ms"),
        "got: {err}"
    );
}

// ── THE GOLDEN: the pull protocol delivers in chunks ────────────────────

#[test]
#[serial]
fn n1040_golden_stream_pulls_chunks() {
    allow_loopback_egress();
    let _server = ServerGuard::spawn();
    let open = builtin("http_post_stream_open");
    let next = builtin("http_post_stream_next");
    let close = builtin("http_post_stream_close");
    let handle = open(&[
        s("http://127.0.0.1:18840/stream"),
        s(&big_body()),
        opts(10_000_000.0, 30_000.0),
    ])
    .expect("the open with the full limits succeeds");
    // The pull loop: the chunks until the StreamEnd.
    let mut chunks = 0u64;
    let mut bytes = 0f64;
    loop {
        let v = next(std::slice::from_ref(&handle)).expect("the next succeeds within the budget");
        match &v {
            Value::Struct { type_name, fields } if type_name == "StreamEnd" => {
                if let Some(Value::Float(b)) = fields.get("bytes_total") {
                    bytes = *b;
                }
                break;
            }
            Value::Struct { type_name, fields } if type_name == "StreamChunk" => {
                chunks += 1;
                if let Some(Value::Float(b)) = fields.get("bytes") {
                    bytes += *b;
                }
                assert!(chunks < 1000, "the safety bound on the pull loop");
            }
            other => panic!("unexpected stream value: {other:?}"),
        }
    }
    assert!(
        chunks >= 2,
        "the chunks >= 2 — the streaming, not the single-buffer read"
    );
    assert!(
        (bytes - 3.0 * 64.0 * 1024.0).abs() < 1.0,
        "the bytes total matches the echo; got {bytes}"
    );
    // The close after the natural end: the StreamEnd ALREADY consumed the
    // slot (its summary rode the StreamEnd struct) — the close reads Unit
    // (the honest empty read, the same posture as job_poll on a drained
    // queue).
    let after = close(&[handle]).expect("the close succeeds");
    assert!(
        matches!(after, Value::Unit),
        "the drained slot closes to Unit; got {after:?}"
    );
}

// ── THE BUDGET: the over-cap refuses loudly, no silent truncation ───────

#[test]
#[serial]
fn n1040_budget_exhaustion_refuses_not_truncates() {
    allow_loopback_egress();
    let _server = ServerGuard::spawn();
    let open = builtin("http_post_stream_open");
    let next = builtin("http_post_stream_next");
    // /big returns 256 KiB; the budget = 32 KiB — the pull hits the wall.
    let handle = open(&[
        s("http://127.0.0.1:18840/big"),
        s(&big_body()),
        opts(32_768.0, 30_000.0),
    ])
    .expect("the open succeeds");
    let mut saw_budget_error = false;
    for _ in 0..50 {
        match next(std::slice::from_ref(&handle)) {
            Ok(_) => continue,
            Err(e) => {
                assert!(
                    e.contains("HTTP_LIMITS_REQUIRED") && e.contains("budget exhausted"),
                    "the over-cap refuses loudly: {e}"
                );
                assert!(
                    e.contains("no silent truncation"),
                    "the refusal names the laundering prevention: {e}"
                );
                saw_budget_error = true;
                break;
            }
        }
    }
    assert!(saw_budget_error, "the budget error must surface");
    // The slot dropped on the budget error: the next call says no live stream.
    let err = next(&[handle]).expect_err("the slot is dropped after the budget error");
    assert!(err.contains("no live stream"), "got: {err}");
}

// ── THE TIMEOUT: the slow upstream refuses typed ────────────────────────

#[test]
#[serial]
fn n1040_timeout_refuses_typed() {
    allow_loopback_egress();
    let _server = ServerGuard::spawn();
    let open = builtin("http_post_stream_open");
    // /slow sleeps 4 s; the timeout_ms = 1200 — the open refuses typed.
    let err = open(&[
        s("http://127.0.0.1:18840/slow"),
        s("body"),
        opts(10_000_000.0, 1200.0),
    ])
    .expect_err("the timeout refuses");
    assert!(
        err.contains("TIMEOUT") || err.contains("timeout"),
        "the typed timeout refusal: {err}"
    );
}
