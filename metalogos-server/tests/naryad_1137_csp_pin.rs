// ── metalogos-server/tests/naryad_1137_csp_pin.rs ──────────────────
// №1137 (gh#2387, P2, [security], S9): the CSP header pin — the wire
// value is locked EXACTLY, and the 'unsafe-inline' literal is banned at
// the source level.
//
// THE MEASURED FACT (the executor, 2026-12-21, main d712c7d): the audit
// 19.12 quoted the always-applied layer (build_router) as the served CSP
// «default-src 'self'; script-src 'self'; style-src 'self'
// 'unsafe-inline'» — but that layer sits BEFORE the route registration
// loop, and axum's `Router::layer` wraps only the routes registered so
// far: the route responses NEVER see it. The wire CSP comes from the
// opt-in security_headers middleware (the №N8 lane), whose baseline is
// ALREADY `default-src 'self'` — the style-based exfiltration window the
// audit called out was closed on the live path all along. The audit's
// quoted literal lived only in the never-shipping static value.
//
// THE FIX: the static value is made UNIFORM with the middleware baseline
// (`default-src 'self'`) so a future layer/route reordering cannot
// silently ship 'unsafe-inline'; the literal is banned at the source
// level in server.rs.
//
// THE MUTATION CONTRACT: a reintroduced 'unsafe-inline' (the literal or
// any style-src relaxation) → the source-ban test red; a drift of the
// wire header → the exact-value pin red. The dead-layer fact is pinned
// too: WITHOUT the middleware the route response carries NO CSP (the
// №N8 opt-in contract; the harness-side shape of the always-layer being
// pre-route).

#![cfg(feature = "server")]
// The test harness (not program-influenced code) manages its HTTP
// client directly — the №475 fs_gate restricts PROGRAM-INFLUENCED paths.
#![allow(clippy::disallowed_methods)]

use std::path::PathBuf;
use std::time::Duration;

const STRICT_CSP: &str = "default-src 'self'";

fn server_rs() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/server.rs");
    fs_err(&path)
}

fn fs_err(path: &PathBuf) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e))
}

fn source_with_middleware() -> String {
    r#"
mlogserver {
  port: 0
  middleware: [security_headers]
  route "/" method=GET {
    return respond("200", "ok")
  }
}
"#
    .to_string()
}

fn source_without_middleware() -> String {
    r#"
mlogserver {
  port: 0
  route "/" method=GET {
    return respond("200", "ok")
  }
}
"#
    .to_string()
}

async fn get(port: u16, path: &str) -> reqwest::Response {
    reqwest::Client::new()
        .get(format!("http://127.0.0.1:{}/{}", port, path))
        .timeout(Duration::from_secs(10))
        .send()
        .await
        .expect("the GET round-trip should succeed")
}

async fn assert_wire_csp(backend: metalogos_server::server::ServeBackend, tag: &str) {
    let (port, handle) =
        metalogos_server::server::run_test_server_with_backend(&source_with_middleware(), backend)
            .await
            .unwrap_or_else(|e| panic!("{tag}: the test server must start: {e}"));

    // The route response: the CSP EXACT value — no relaxation, no extras.
    let resp = get(port, "").await;
    assert_eq!(resp.status(), 200, "{tag}: the route answers 200");
    let csp = resp
        .headers()
        .get("Content-Security-Policy")
        .expect("{tag}: the middleware ships the CSP header")
        .to_str()
        .expect("the CSP value is ASCII");
    assert_eq!(
        csp, STRICT_CSP,
        "{tag}: the CSP must be the strict baseline exactly"
    );

    // The fall-through 404 — the every-response shape holds for CSP too.
    let missing = get(port, "no-such-route").await;
    assert_eq!(
        missing.status(),
        404,
        "{tag}: the unknown route answers 404"
    );
    let csp404 = missing
        .headers()
        .get("Content-Security-Policy")
        .expect("{tag}: the CSP rides the 404 too (the every-response shape)")
        .to_str()
        .expect("the CSP value is ASCII");
    assert_eq!(csp404, STRICT_CSP, "{tag}: the 404 CSP must match exactly");

    handle.abort();
}

#[tokio::test]
async fn csp_pin_wire_tw() {
    assert_wire_csp(metalogos_server::server::ServeBackend::Interpreter, "TW").await;
}

#[tokio::test]
async fn csp_pin_wire_vm() {
    assert_wire_csp(metalogos_server::server::ServeBackend::Vm, "VM").await;
}

#[tokio::test]
async fn csp_pin_no_middleware_means_no_csp_on_the_route() {
    // The dead-layer documentation: without the middleware declaration
    // the route response carries NO CSP — the always-applied layer sits
    // before the route registration and never wraps the routes (the
    // №N8 opt-in contract holds; the uniformed static value exists only
    // to keep a future reordering from shipping the old relaxation).
    let (port, handle) = metalogos_server::server::run_test_server_with_backend(
        &source_without_middleware(),
        metalogos_server::server::ServeBackend::Interpreter,
    )
    .await
    .expect("the test server must start");
    let resp = get(port, "").await;
    assert_eq!(resp.status(), 200, "the route answers 200");
    assert!(
        resp.headers().get("Content-Security-Policy").is_none(),
        "the no-middleware route must carry no CSP (the pre-route layer does not wrap)"
    );
    handle.abort();
}

#[test]
fn csp_pin_the_unsafe_inline_literal_is_banned_in_server_rs() {
    // The pre-comment discipline (the debt-counter form): the ban holds
    // for CODE lines — the №1137 comment prose carrying the literal is
    // the finding's history, not a shipped header value.
    let text = server_rs();
    let code = text
        .lines()
        .map(|l| l.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        !code.contains("'unsafe-inline'"),
        "server.rs must not carry the 'unsafe-inline' literal in code (the №1137 S9 ban: \
             the static CSP value is the strict middleware baseline; a style-src \
             relaxation is a security decision, not a default)"
    );
}
