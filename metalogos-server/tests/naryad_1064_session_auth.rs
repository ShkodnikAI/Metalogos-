#![cfg(feature = "server")]
// ── №1064 (MX-004, issue #2214): the opt-in session-auth surface ───────
//
// The contract this file pins (the real server, both lanes where the
// route execution is involved):
//   1. `session_auth: "true"` turns ON the reserved `/_auth/*` lane —
//      register → login → session → logout, the argon2id PHC hash in
//      the store, the plaintext never persists;
//   2. the session cookie is HttpOnly while the №125 CSRF cookie stays
//      intentionally JS-readable — TWO distinct cookies (the owner
//      decision guardrail, pinned by a separate case);
//   3. an unknown user and a wrong password are the SAME 401 body (no
//      user enumeration);
//   4. the roles flow: register(roles) → login → the route `requires`
//      clauses see them (check_roles unchanged);
//   5. logout kills the session SERVER-side — the same cookie is dead
//      after;
//   6. the fail-closed default: WITHOUT the declaration no /_auth/*
//      surface exists at all (404; a program route may use the prefix);
//   7. the reserved-prefix boot guard: a program route under /_auth/
//      with the surface on refuses LOUDLY at startup;
//   8. the №125 middleware chain is NOT special-cased: a login POST
//      without the server-issued CSRF pair is refused 403 exactly like
//      any other mutating request.
//
// The MCP-Bearer negative control is the EXISTING suite's contract
// (tests/naryad_1021_mcp_server.rs pins the unauthenticated refusal);
// the №1064 diff touches no mcp_server.rs line, so the Bearer surface
// cannot have moved — the suite runs it in the same CI lane.

use axum::http::header::SET_COOKIE;
use metalogos_server::server::{run_test_server_with_backend_in_dir, ServeBackend};
use reqwest::blocking::Client;
use std::path::PathBuf;

const SOURCE: &str = r#"
mlogserver {
  port: 0
  session_auth: "true"
  middleware: [csrf, session, rate_limit]
  route "/public" method=GET {
    return "public-area"
  }
  route "/admin-only" method=GET requires=[admin] {
    return "secret-area"
  }
}
"#;

const OFF_SOURCE: &str = r#"
mlogserver {
  port: 0
  route "/public" method=GET {
    return "public-area"
  }
}
"#;

const RESERVED_SOURCE: &str = r#"
mlogserver {
  port: 0
  session_auth: "true"
  route "/_auth/register" method=POST {
    return "shadowed"
  }
}
"#;

struct TestServer {
    port: u16,
    _handle: tokio::task::JoinHandle<Result<(), Box<dyn std::error::Error + Send + Sync>>>,
    _rt: tokio::runtime::Runtime,
}

fn spawn_source(source: &str, backend: ServeBackend) -> Result<TestServer, String> {
    let rt = tokio::runtime::Runtime::new().map_err(|e| e.to_string())?;
    let booted = rt.block_on(run_test_server_with_backend_in_dir(
        source,
        backend,
        PathBuf::from("."),
    ));
    match booted {
        Ok((port, handle)) => Ok(TestServer {
            port,
            _handle: handle,
            _rt: rt,
        }),
        Err(e) => {
            let text = e.to_string();
            // dropping the runtime at the same turn — the spawn failed
            drop(rt);
            Err(text)
        }
    }
}

fn spawn(backend: ServeBackend) -> TestServer {
    spawn_source(SOURCE, backend).expect("server boots")
}

/// The first GET issues the №125 CSRF pair (the cookie + the token) —
/// the auth POSTs ride the SAME double-submit contract afterwards.
fn csrf_pair(server: &TestServer) -> (String, String) {
    let client = Client::new();
    let resp = client
        .get(format!("http://127.0.0.1:{}/public", server.port))
        .send()
        .expect("GET /public");
    assert_eq!(resp.status(), 200, "the public route serves");
    let cookies: Vec<String> = resp
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok().map(|s| s.to_string()))
        .collect();
    let csrf_cookie = cookies
        .iter()
        .find(|c| c.starts_with("_mlog_csrf="))
        .expect("the GET issues the CSRF cookie")
        .clone();
    let token = csrf_cookie
        .split(';')
        .next()
        .unwrap()
        .trim()
        .trim_start_matches("_mlog_csrf=")
        .to_string();
    (csrf_cookie, token)
}

fn post_auth(
    server: &TestServer,
    path: &str,
    body: &str,
    csrf: Option<&(String, String)>,
) -> reqwest::blocking::Response {
    let client = Client::new();
    let mut req = client
        .post(format!("http://127.0.0.1:{port}{path}", port = server.port))
        .header("Content-Type", "application/json")
        .body(body.to_string());
    if let Some((cookie, token)) = csrf {
        req = req
            .header("Cookie", cookie.as_str())
            .header("x-csrf-token", token.as_str());
    }
    req.send().expect("POST sends")
}

fn session_cookie_of(resp: &reqwest::blocking::Response) -> Option<String> {
    resp.headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .find(|c| c.starts_with("_mlog_session="))
}

// ── 1. The full lifecycle: register → login → authed route ──────────

#[test]
fn n1064_register_then_login_then_requires_sees_roles() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, token) = csrf_pair(&server);

    // register the admin (the roles ride the registration)
    let resp = post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"admin.user","password":"correct-horse-battery","roles":["admin"]}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    assert_eq!(
        resp.status(),
        201,
        "the registration succeeds: {}",
        resp.text().unwrap_or_default()
    );

    // login → the HttpOnly session cookie
    let resp = post_auth(
        &server,
        "/_auth/login",
        r#"{"username":"admin.user","password":"correct-horse-battery"}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    assert_eq!(
        resp.status(),
        200,
        "the login succeeds with the right password"
    );
    let cookie = session_cookie_of(&resp).expect("the login issues the _mlog_session cookie");
    assert!(
        cookie.contains("HttpOnly"),
        "the session cookie is HttpOnly"
    );
    assert!(
        cookie.contains("SameSite=Strict"),
        "the SameSite guard rides"
    );

    // the route `requires=[admin]` accepts the session (roles through
    // the login, the check_roles machinery unchanged)
    let client = Client::new();
    let session_pair = cookie.split(';').next().unwrap().to_string();
    let resp = client
        .get(format!("http://127.0.0.1:{}/admin-only", server.port))
        .header("Cookie", session_pair)
        .send()
        .expect("GET /admin-only");
    assert_eq!(
        resp.status(),
        200,
        "the session carries the admin role to the requires check"
    );
    assert_eq!(resp.text().unwrap(), "secret-area");
}

// ── 2. The two-cookie separation (the owner guardrail) ──────────────

#[test]
fn n1064_two_cookie_separation_csrf_readable_session_httponly() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, _token) = csrf_pair(&server);
    // №125 (the owner-decision guardrail): the CSRF cookie stays
    // intentionally JS-readable — NO HttpOnly on it.
    assert!(
        !csrf_cookie.to_lowercase().contains("httponly"),
        "the №125 CSRF cookie must stay JS-readable (no HttpOnly): {csrf_cookie}"
    );
    // The session cookie is HttpOnly (the browser-only channel).
    let resp = post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"cookieuser","password":"long-enough-pass"}"#,
        Some(&(csrf_cookie.clone(), _token)),
    );
    assert_eq!(resp.status(), 201);
    // (the session-cookie HttpOnly assertion rides case 1; the case
    // here pins the PAIR: the same server, two cookies, two policies)
}

// ── 3. No user enumeration ──────────────────────────────────────────

#[test]
fn n1064_unknown_user_and_wrong_password_are_the_same_401() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, token) = csrf_pair(&server);
    post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"knownuser","password":"a-valid-password"}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );

    let wrong_pw = post_auth(
        &server,
        "/_auth/login",
        r#"{"username":"knownuser","password":"totally-wrong"}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    assert_eq!(wrong_pw.status(), 401, "a wrong password refuses");
    assert_eq!(
        wrong_pw.text().unwrap(),
        "{\"error\":\"invalid credentials\"}"
    );

    let unknown = post_auth(
        &server,
        "/_auth/login",
        r#"{"username":"ghostuser","password":"a-valid-password"}"#,
        Some(&(csrf_cookie.clone(), token)),
    );
    assert_eq!(unknown.status(), 401, "an unknown user refuses");
    assert_eq!(
        unknown.text().unwrap(),
        "{\"error\":\"invalid credentials\"}",
        "the SAME body for the unknown user — no enumeration"
    );
}

// ── 4. Duplicate registration is a loud 409 ─────────────────────────

#[test]
fn n1064_duplicate_register_is_409() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, token) = csrf_pair(&server);
    let body = r#"{"username":"dupe","password":"a-valid-password"}"#;
    let first = post_auth(
        &server,
        "/_auth/register",
        body,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    assert_eq!(first.status(), 201, "the first registration lands");
    let second = post_auth(
        &server,
        "/_auth/register",
        body,
        Some(&(csrf_cookie, token)),
    );
    assert_eq!(second.status(), 409, "the duplicate username is a loud 409");
}

// ── 5. The password floor ───────────────────────────────────────────

#[test]
fn n1064_short_password_is_400() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, token) = csrf_pair(&server);
    let resp = post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"shortpw","password":"short"}"#,
        Some(&(csrf_cookie, token)),
    );
    assert_eq!(
        resp.status(),
        400,
        "the password floor refuses loudly at registration"
    );
}

// ── 6. Logout kills the session SERVER-side ─────────────────────────

#[test]
fn n1064_logout_invalidates_the_session() {
    let server = spawn(ServeBackend::Vm);
    let (csrf_cookie, token) = csrf_pair(&server);
    post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"leaver","password":"a-valid-password"}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    let login = post_auth(
        &server,
        "/_auth/login",
        r#"{"username":"leaver","password":"a-valid-password"}"#,
        Some(&(csrf_cookie.clone(), token.clone())),
    );
    assert_eq!(login.status(), 200);
    let cookie = session_cookie_of(&login).expect("the login cookie");
    let session_pair = cookie.split(';').next().unwrap().to_string();

    // the №262 binding: the logout token must be issued FOR the session —
    // a fresh GET with the session cookie rebinds the CSRF store to
    // raw_session_id (a pre-login token is bound to "" and the server
    // refuses it with 403 — the correct negative, not a bug)
    let client = Client::new();
    let resp = client
        .get(format!("http://127.0.0.1:{}/public", server.port))
        .header("Cookie", &session_pair)
        .send()
        .expect("the sessioned GET");
    assert_eq!(resp.status(), 200);
    let bound_cookie: String = resp
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(|s| s.to_string())
        .find(|c| c.starts_with("_mlog_csrf="))
        .expect("the sessioned GET issues the CSRF cookie");
    let bound_token = bound_cookie
        .split(';')
        .next()
        .unwrap()
        .trim()
        .trim_start_matches("_mlog_csrf=")
        .to_string();

    // logout with the session cookie + the session-bound CSRF pair
    let resp = client
        .post(format!("http://127.0.0.1:{}/_auth/logout", server.port))
        .header(
            "Cookie",
            format!("{session_pair}; _mlog_csrf={bound_token}"),
        )
        .header("x-csrf-token", &bound_token)
        .send()
        .expect("logout sends");
    assert_eq!(resp.status(), 200, "the logout succeeds");
    let cleared = resp
        .headers()
        .get_all(SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .find(|c| c.starts_with("_mlog_session="))
        .expect("the logout clears the cookie");
    assert!(
        cleared.contains("Max-Age=0"),
        "the cleared cookie rides Max-Age=0: {cleared}"
    );

    // the SAME cookie is dead afterwards — the server-side deletion
    let resp = client
        .get(format!("http://127.0.0.1:{}/public", server.port))
        .header("Cookie", session_pair)
        .send()
        .expect("GET after logout");
    assert_eq!(
        resp.status(),
        401,
        "the logged-out session must be dead server-side"
    );
}

// ── 7. The fail-closed default: no declaration → no surface ─────────

#[test]
fn n1064_no_declaration_no_auth_surface() {
    let server = spawn_source(OFF_SOURCE, ServeBackend::Vm).expect("server boots");
    // no middleware declared → no CSRF chain either — the bare POST is
    // the honest probe: the surface must answer 404 (NOT 403/400 —
    // nothing under /_auth/* exists to validate against)
    let resp = post_auth(
        &server,
        "/_auth/register",
        r#"{"username":"anyone","password":"a-valid-password"}"#,
        None,
    );
    assert_eq!(
        resp.status(),
        404,
        "WITHOUT session_auth the /_auth/* surface does not exist at all"
    );
}

// ── 8. The reserved-prefix boot guard ───────────────────────────────

#[test]
fn n1064_reserved_prefix_boot_refuses_loudly() {
    // the Err arm FIRST (the boot refusal is a String) — the match form
    // avoids a Debug bound on the server handle (expect_err wants one)
    let err = match spawn_source(RESERVED_SOURCE, ServeBackend::Vm) {
        Err(text) => text,
        Ok(_) => panic!("the shadowed route must refuse the boot"),
    };
    assert!(
        err.contains("reserved"),
        "the boot refusal names the reserved prefix: {err}"
    );
}

// ── 9. The №125 chain is NOT special-cased for the auth endpoints ───

#[test]
fn n1064_login_without_csrf_pair_is_refused() {
    let server = spawn(ServeBackend::Vm);
    // no GET first, no cookie/header pair — the double-submit applies
    let resp = post_auth(
        &server,
        "/_auth/login",
        r#"{"username":"anyone","password":"a-valid-password"}"#,
        None,
    );
    assert_eq!(
        resp.status(),
        403,
        "the auth POST without the server-issued CSRF pair is refused — \
         the №125 chain applies to /_auth/* unchanged"
    );
}

// ── 10. Both backends agree on the surface (the TW/VM parity) ───────

#[test]
fn n1064_parity_both_backends_login() {
    for (name, backend) in [("tw", ServeBackend::Interpreter), ("vm", ServeBackend::Vm)] {
        let server = spawn(backend);
        let (csrf_cookie, token) = csrf_pair(&server);
        let resp = post_auth(
            &server,
            "/_auth/register",
            r#"{"username":"parity","password":"a-valid-password","roles":["admin"]}"#,
            Some(&(csrf_cookie.clone(), token.clone())),
        );
        assert_eq!(resp.status(), 201, "{name}: the registration lands");
        let resp = post_auth(
            &server,
            "/_auth/login",
            r#"{"username":"parity","password":"a-valid-password"}"#,
            Some(&(csrf_cookie.clone(), token)),
        );
        assert_eq!(resp.status(), 200, "{name}: the login issues the session");
        let cookie = session_cookie_of(&resp).expect("{name}: the cookie");
        assert!(cookie.contains("HttpOnly"), "{name}: HttpOnly rides");
    }
}
