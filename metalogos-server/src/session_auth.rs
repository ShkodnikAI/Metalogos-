//! №1064 (MX-004, issue #2214): the opt-in session-auth component for
//! `mlog serve` — the OWNER DECISION 09.12: «брать в Metalogos» (the
//! shared audited-base component, not the Stapel product layer; the
//! word owner comment on the issue #2214 thread).
//!
//! The surface (each endpoint POST, JSON in / JSON out):
//! - `/_auth/register` {username, password, roles?} → 201; the password
//!   rides the argon2id PHC hash (the SAME component the `hash_password`
//!   builtin uses — the MX-004 correction (2): no second algorithm); the
//!   plaintext never persists. A duplicate username is a loud 409; the
//!   users table is capped (MAX_USERS — the №263 bounded-store posture).
//! - `/_auth/login` {username, password} → 200 + Set-Cookie
//!   `_mlog_session` (HttpOnly; Secure; SameSite=Strict — the EXISTING
//!   `make_session_cookie_value` form, unchanged); an unknown user and a
//!   wrong password are the SAME 401 body (no user enumeration).
//! - `/_auth/logout` → the session is deleted server-side (SQLite + the
//!   hot cache) and the cookie is cleared (Max-Age=0).
//!
//! The fail-closed posture: the surface exists ONLY when the mlogserver
//! block declares `session_auth: "true"` — otherwise no /_auth/* route
//! is claimed and a program route may use the prefix freely (exactly the
//! pre-№1064 behavior). When the surface IS on, a program route under
//! the prefix is refused loudly at startup (no shadowing, ever).
//!
//! The middleware chain is NOT special-cased: rate limiting and the №125
//! CSRF double-submit apply to the auth endpoints exactly like to the
//! program routes (login/register/logout are mutating POSTs — steps 1–2
//! of route_handler run BEFORE this dispatch). The №125 `_mlog_csrf`
//! cookie stays intentionally JS-readable while the session cookie is
//! HttpOnly — two distinct cookies, pinned by separate contract cases.

use crate::server::{insert_session_capped, make_session_cookie_value, ServerState, SessionEntry};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use std::collections::HashMap;
use std::time::{Duration, Instant};

/// The reserved endpoint prefix (single source; the boot guard, the
/// route_handler dispatch and the docs all read this one constant).
pub const AUTH_PREFIX: &str = "/_auth/";

/// The bounded users-table posture (№263): 10k user rows is far beyond
/// any honest single-serve deployment; registration refuses loudly past
/// the cap instead of growing the table without bound under a flood.
pub(crate) const MAX_USERS: i64 = 10_000;

/// The minimum password length — the honest floor the register endpoint
/// enforces loudly (400 naming the constraint).
pub(crate) const MIN_PASSWORD_LEN: usize = 8;
/// The username length cap (a header-sized string; the charset is the
/// safe URL/header subset — no slashes, no control bytes).
pub(crate) const MAX_USERNAME_LEN: usize = 64;

/// The session lifetime — the SAME 24h the existing `create_session_db`
/// grants (one constant in the component, no second clock).
const SESSION_TTL_SECS: u64 = 24 * 3600;

/// Create the users table (additive IF NOT EXISTS — the same in-memory
/// SQLite connection the sessions table rides; init_session_db keeps
/// its shape, the users table is the №1064 addition).
pub(crate) fn init_users_db(conn: &rusqlite::Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS users (
            username TEXT PRIMARY KEY,
            password_hash TEXT NOT NULL,
            roles TEXT NOT NULL DEFAULT '[]',
            created_at INTEGER NOT NULL
        );",
    )
}

/// The reserved-prefix boot guard: a program route under `/_auth/` would
/// be shadowed by the auth surface — refuse loudly at startup. Runs ONLY
/// when `session_auth` is on (the fail-closed default claims nothing).
pub(crate) fn check_reserved_auth_paths(
    routes: &[metalogos::ast::RouteDecl],
) -> Result<(), String> {
    for route in routes {
        if route.path.starts_with(AUTH_PREFIX) {
            return Err(format!(
                "server startup aborted — the program route '{}' sits under the reserved '{}' prefix (the №1064 session-auth surface is on); rename the route or turn session_auth off",
                route.path, AUTH_PREFIX
            ));
        }
    }
    Ok(())
}

/// The argon2id PHC hash — the SAME component the `hash_password`
/// builtin rides (the №173 0.6 API: `generate_salt()` → `[u8; 16]` +
/// `hash_password_with_salt`; no second algorithm introduced).
fn hash_password(password: &str) -> Result<String, String> {
    use argon2::password_hash::generate_salt;
    use argon2::PasswordHasher;
    let salt = generate_salt();
    argon2::Argon2::default()
        .hash_password_with_salt(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("argon2 hash failed: {e}"))
}

/// The argon2id verification — constant-time inside the crate (the same
/// trade the `verify_password` builtin makes); a malformed stored PHC
/// string is a server-side error, not a "wrong password".
fn verify_password(password: &str, phc_hash: &str) -> Result<bool, String> {
    use argon2::password_hash::Error as PhError;
    use argon2::{Argon2, PasswordVerifier};
    match Argon2::default().verify_password(password.as_bytes(), phc_hash) {
        Ok(()) => Ok(true),
        Err(PhError::PasswordInvalid) => Ok(false),
        Err(e) => Err(format!("argon2 verify failed: {e}")),
    }
}

/// The dummy PHC hash burned once on the FIRST unknown-user login — the
/// unknown-user arm spends ~the same argon2id time as the wrong-password
/// arm. The `same 401 body` contract is pinned by the test case; this is
/// the honest TIMING half of the no-enumeration promise (an instant 401
/// for a ghost user and a slow 401 for a real one would enumerate the
/// user store through the clock even with identical bodies).
static DUMMY_HASH: std::sync::OnceLock<String> = std::sync::OnceLock::new();

fn dummy_phc() -> &'static str {
    DUMMY_HASH
        .get_or_init(|| hash_password("the-n1064-dummy-password-never-a-user").unwrap_or_default())
}

fn json_response(status: StatusCode, body: &str) -> Response {
    (
        status,
        [(header::CONTENT_TYPE, "application/json")],
        body.to_string(),
    )
        .into_response()
}

/// The one entry point route_handler dispatches to (BEFORE the program
/// route matching, AFTER the rate-limit and CSRF steps — the chain is
/// the same for the auth endpoints as for everything else).
pub(crate) async fn handle_auth(
    state: &ServerState,
    method: &Method,
    path: &str,
    headers: &HeaderMap,
    body: &str,
) -> Response {
    match (method, path) {
        (&Method::POST, "/_auth/register") => handle_register(state, body).await,
        (&Method::POST, "/_auth/login") => handle_login(state, body).await,
        (&Method::POST, "/_auth/logout") => handle_logout(state, headers).await,
        (_, "/_auth/register") | (_, "/_auth/login") | (_, "/_auth/logout") => (
            StatusCode::METHOD_NOT_ALLOWED,
            "405 Method Not Allowed — the /_auth/* surface is POST-only",
        )
            .into_response(),
        _ => (
            StatusCode::NOT_FOUND,
            "404 Not Found — no such /_auth/* endpoint",
        )
            .into_response(),
    }
}

/// The body reader of the auth endpoints — the `Err`-variant carries the
/// axum `Response` (≥ 128 bytes — the intentional form of every handler
/// in this crate, the same allow the №262 lane carries).
#[allow(clippy::result_large_err)]
fn parse_json_object(body: &str) -> Result<serde_json::Value, Response> {
    serde_json::from_str::<serde_json::Value>(body).map_err(|_| {
        json_response(
            StatusCode::BAD_REQUEST,
            "{\"error\":\"the body must be a JSON object\"}",
        )
    })
}

fn extract_string_field(json: &serde_json::Value, name: &str) -> Option<String> {
    json.get(name)
        .and_then(|v| v.as_str())
        .map(|s| s.to_string())
}

/// `POST /_auth/register` {username, password, roles?} → 201.
/// The username: 1..=64 chars of [a-zA-Z0-9_.@-]; the password: ≥ 8
/// chars; roles: an optional JSON array of non-empty strings (the same
/// free role vocabulary the route `requires` clauses declare).
async fn handle_register(state: &ServerState, body: &str) -> Response {
    let json = match parse_json_object(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let username = match extract_string_field(&json, "username") {
        Some(u) => u,
        None => {
            return json_response(
                StatusCode::BAD_REQUEST,
                "{\"error\":\"username is required\"}",
            )
        }
    };
    let password = match extract_string_field(&json, "password") {
        Some(p) => p,
        None => {
            return json_response(
                StatusCode::BAD_REQUEST,
                "{\"error\":\"password is required\"}",
            )
        }
    };
    if username.is_empty()
        || username.len() > MAX_USERNAME_LEN
        || !username
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '@' | '-'))
    {
        return json_response(
            StatusCode::BAD_REQUEST,
            "{\"error\":\"username must be 1..=64 chars of [a-zA-Z0-9_.@-]\"}",
        );
    }
    if password.chars().count() < MIN_PASSWORD_LEN {
        return json_response(
            StatusCode::BAD_REQUEST,
            &format!("{{\"error\":\"password must be at least {MIN_PASSWORD_LEN} chars\"}}"),
        );
    }
    let roles: Vec<String> = match json.get("roles") {
        None => Vec::new(),
        Some(serde_json::Value::Array(items)) => {
            let mut parsed = Vec::with_capacity(items.len());
            for item in items {
                match item.as_str() {
                    Some(s) if !s.is_empty() && s.len() <= MAX_USERNAME_LEN => {
                        parsed.push(s.to_string())
                    }
                    _ => {
                        return json_response(
                            StatusCode::BAD_REQUEST,
                            "{\"error\":\"roles must be an array of non-empty strings\"}",
                        )
                    }
                }
            }
            parsed
        }
        Some(_) => {
            return json_response(
                StatusCode::BAD_REQUEST,
                "{\"error\":\"roles must be an array of strings\"}",
            )
        }
    };
    let password_hash = match hash_password(&password) {
        Ok(h) => h,
        Err(e) => {
            eprintln!("[session-auth] register: {e}");
            return json_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "{\"error\":\"hashing failed\"}",
            );
        }
    };
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs() as i64;
    let roles_json = serde_json::to_string(&roles).unwrap_or_else(|_| "[]".to_string());
    let conn = state.db.lock().await;
    // The bounded-store posture (№263): the cap check rides the SAME
    // connection as the insert — a flood past the cap refuses loudly.
    let count: i64 = match conn.query_row("SELECT COUNT(*) FROM users", [], |row| row.get(0)) {
        Ok(n) => n,
        Err(e) => {
            drop(conn);
            eprintln!("[session-auth] register count: {e}");
            return json_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "{\"error\":\"user store read failed\"}",
            );
        }
    };
    if count >= MAX_USERS {
        return json_response(
            StatusCode::SERVICE_UNAVAILABLE,
            "{\"error\":\"the user store is at capacity — registration refused\"}",
        );
    }
    let insert = conn.execute(
        "INSERT INTO users (username, password_hash, roles, created_at) VALUES (?1, ?2, ?3, ?4)",
        rusqlite::params![username, password_hash, roles_json, now],
    );
    if let Err(e) = insert {
        let text = e.to_string();
        drop(conn);
        if text.contains("UNIQUE constraint failed") {
            return json_response(
                StatusCode::CONFLICT,
                "{\"error\":\"the username is already registered\"}",
            );
        }
        eprintln!("[session-auth] register insert: {text}");
        return json_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            "{\"error\":\"user store write failed\"}",
        );
    }
    drop(conn);
    // The №393 ledger form: the lifecycle operation journals its SHA-256
    // (the username, never the password) — best-effort, the same shape
    // the session.create row rides.
    metalogos::ledger::record(
        "auth.register",
        &username,
        "http",
        &metalogos::ledger::args_hash_of(&username),
    );
    json_response(
        StatusCode::CREATED,
        &format!("{{\"ok\":true,\"username\":\"{username}\"}}"),
    )
}

/// `POST /_auth/login` {username, password} → 200 + the HttpOnly session
/// cookie. An unknown user and a wrong password are the SAME 401 body —
/// no user enumeration.
async fn handle_login(state: &ServerState, body: &str) -> Response {
    let json = match parse_json_object(body) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let username = match extract_string_field(&json, "username") {
        Some(u) => u,
        None => {
            return json_response(
                StatusCode::BAD_REQUEST,
                "{\"error\":\"username is required\"}",
            )
        }
    };
    let password = match extract_string_field(&json, "password") {
        Some(p) => p,
        None => {
            return json_response(
                StatusCode::BAD_REQUEST,
                "{\"error\":\"password is required\"}",
            )
        }
    };
    let row: Option<(String, String)> = {
        let conn = state.db.lock().await;
        conn.query_row(
            "SELECT password_hash, roles FROM users WHERE username = ?1",
            rusqlite::params![username],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok()
    };
    let (password_hash, roles_json) = match row {
        Some(v) => v,
        None => {
            // The timing half of the no-enumeration promise: burn the
            // SAME argon2id cost on the ghost user before the identical
            // 401 body (see `dummy_phc`).
            let _ = verify_password(&password, dummy_phc());
            let mut log = state.audit_log.write().await;
            log.push("[AUTH] Rejected: unknown user (login)".to_string());
            return json_response(
                StatusCode::UNAUTHORIZED,
                "{\"error\":\"invalid credentials\"}",
            );
        }
    };
    match verify_password(&password, &password_hash) {
        Ok(true) => {}
        Ok(false) => {
            let mut log = state.audit_log.write().await;
            log.push("[AUTH] Rejected: wrong password".to_string());
            return json_response(
                StatusCode::UNAUTHORIZED,
                "{\"error\":\"invalid credentials\"}",
            );
        }
        Err(e) => {
            eprintln!("[session-auth] login verify: {e}");
            return json_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "{\"error\":\"verification failed\"}",
            );
        }
    }
    let roles: Vec<String> = serde_json::from_str(&roles_json).unwrap_or_else(|_| Vec::new());
    let session_id = match crate::server::create_session_db(&state.db, &username).await {
        Ok(id) => id,
        Err(e) => {
            eprintln!("[session-auth] login session create: {e}");
            return json_response(
                StatusCode::INTERNAL_SERVER_ERROR,
                "{\"error\":\"session create failed\"}",
            );
        }
    };
    let entry = SessionEntry {
        data: HashMap::new(),
        roles,
        expires: Instant::now() + Duration::from_secs(SESSION_TTL_SECS),
    };
    // The №263 sanctioned writer: the capped cache path (503 at the cap —
    // the SQLite session row is deleted back, no half-issued login).
    if let Err(text) = insert_session_capped(state, session_id.clone(), entry) {
        if let Ok(conn) = state.db.try_lock() {
            let _ = conn.execute("DELETE FROM sessions WHERE id = ?1", [&session_id]);
        }
        return json_response(
            StatusCode::SERVICE_UNAVAILABLE,
            &format!("{{\"error\":\"{text}\"}}"),
        );
    }
    let cookie_value = make_session_cookie_value(&session_id, true, &state.hmac_key);
    let mut response = json_response(
        StatusCode::OK,
        &format!("{{\"ok\":true,\"username\":\"{username}\"}}"),
    );
    if let Ok(val) = HeaderValue::from_str(&cookie_value) {
        response.headers_mut().append(header::SET_COOKIE, val);
    }
    response
}

/// `POST /_auth/logout` → the session dies server-side (SQLite row + the
/// hot cache entry) and the cookie is cleared (Max-Age=0). No/bad cookie
/// is a 401 — logout never fabricates success.
async fn handle_logout(state: &ServerState, headers: &HeaderMap) -> Response {
    let raw_id = match headers
        .get(header::COOKIE)
        .and_then(|v| v.to_str().ok())
        .and_then(|s| crate::server::extract_cookie(s, "_mlog_session"))
        .and_then(|c| crate::server::verify_cookie(&c, &state.hmac_key))
    {
        Some(id) => id,
        None => {
            return json_response(
                StatusCode::UNAUTHORIZED,
                "{\"error\":\"no valid session to end\"}",
            )
        }
    };
    // The EXISTING delete lane (server.rs) — the SQLite row and the hot
    // cache entry both die; no second deletion path.
    crate::server::delete_session_db(&state.db, &raw_id)
        .await
        .unwrap_or_else(|e| eprintln!("[session-auth] logout delete: {e}"));
    state.sessions.remove(&raw_id);
    let mut response = json_response(StatusCode::OK, "{\"ok\":true,\"logged_out\":true}");
    let clear_cookie = "_mlog_session=; HttpOnly; Secure; SameSite=Strict; Path=/; Max-Age=0";
    if let Ok(val) = HeaderValue::from_str(clear_cookie) {
        response.headers_mut().append(header::SET_COOKIE, val);
    }
    response
}
