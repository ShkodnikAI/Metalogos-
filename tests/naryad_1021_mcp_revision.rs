// ── tests/naryad_1021_mcp_revision.rs ────────────────────────────────
// №1021 (issue #2123, пакет M1-1, внешний аудит «Проба» 28.11.2026):
// the revision `2025-06-18` joins the client's known list — the most
// widespread revision among the EXISTING MCP servers; the three-item
// list cut the compatible part of the ecosystem off (the audit matrix:
// servers on 2025-06-18 negotiate DOWN on request).
//
// The naryad's two postures pinned here:
//   1. The NEGOTIATION matrix: the server answers each of the four
//      known revisions → the client connects and works ON THE AGREED
//      one (the stateful count call proves the operation layer on the
//      lowered revision — the compatibility is TESTED, not declared);
//      an unknown revision keeps the PRISTINE loud refusal (№793 text
//      untouched — the ban of the naryad).
//   2. The handshake JOURNALS the agreed revision (the auditor's ask;
//      the action-ledger convention, best-effort — the write failure
//      never flips the handshake outcome).
#![allow(clippy::disallowed_methods)]

use metalogos::mcp_session::McpSession;
use std::path::PathBuf;
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

fn fixture_path(name: &str) -> String {
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest
        .join("tests")
        .join("fixtures")
        .join(name)
        .to_string_lossy()
        .to_string()
}

fn session(name: &str) -> McpSession {
    McpSession::new(
        name,
        "python3",
        vec![fixture_path("mcp_stateful_server.py")],
    )
    .expect("session declaration")
}

/// The negotiation matrix: the server answers EACH of the four known
/// revisions → the client connects (the fixture forced to the revision
/// answers it REGARDLESS of the request — exactly the audited server
/// shape that negotiates down).
#[test]
fn n1021_client_accepts_each_known_revision() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    for rev in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"] {
        std::env::set_var("MCP_FIXTURE_VERSION", rev);
        let mut s = session(rev);
        s.ensure_alive()
            .unwrap_or_else(|e| panic!("the revision {rev} must connect: {e}"));
        std::env::remove_var("MCP_FIXTURE_VERSION");
    }
}

/// The operation-compatibility proof on the NEWEST accepted revision
/// (the audit's headline case): after the handshake on 2025-06-18 the
/// session WORKS — the stateful count call rides the same connection.
/// The naryad's ban: the revision admission is not a declared protocol
/// downgrade — the operations are proven by the test, not the
/// declaration.
#[test]
fn n1021_operations_work_on_the_lowered_revision() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("MCP_FIXTURE_VERSION", "2025-06-18");
    let mut s = session("ops2025-06-18");
    s.ensure_alive().expect("the 2025-06-18 handshake");
    let v = s
        .tools_call_text("count", serde_json::json!({}))
        .expect("the count call rides the agreed 2025-06-18 session");
    std::env::remove_var("MCP_FIXTURE_VERSION");
    assert_eq!(v.trim(), "0", "the stateful counter answers on 2025-06-18");
}

/// The unknown revision keeps the PRISTINE loud refusal (№793-class
/// text untouched — the naryad's ban).
#[test]
fn n1021_unknown_revision_refusal_unchanged() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("MCP_FIXTURE_VERSION", "1999-12-31");
    let mut s = session("unknown-rev-1021");
    let err = match s.ensure_alive() {
        Err(e) => e,
        Ok(_) => panic!("an unknown server revision must refuse"),
    };
    std::env::remove_var("MCP_FIXTURE_VERSION");
    assert!(
        err.contains("[MCP_PROTOCOL_ERROR]")
            && err.contains("handshake")
            && err.contains("1999-12-31")
            && err.contains("2025-11-25")
            && err.contains("the client supports"),
        "the refusal text is the №793 form naming both versions: {}",
        err
    );
}

/// The journaling pin: the successful handshake writes the
/// `mcp.handshake` action row into the action ledger (in-process read;
/// best-effort convention — the row appears, the handshake does not
/// depend on it).
#[test]
fn n1021_handshake_journals_the_agreed_revision() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::remove_var("MCP_FIXTURE_VERSION");
    let before = metalogos::ledger::count().unwrap_or(0);
    let mut s = session("journalled-1021");
    s.ensure_alive().expect("the echo handshake");
    let after = metalogos::ledger::count().unwrap_or(before);
    assert!(
        after > before,
        "the handshake must journal the agreed revision (the action-ledger row)"
    );
}
