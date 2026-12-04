// ── metalogos-server/tests/naryad_1021_mcp_server.rs ─────────────────
// №1021 (issue #2123, пакет M1-1, внешний аудит «Проба» 28.11.2026):
// the SERVER half of the revision admission. The initialize handler
// answers each of the four known revisions with the requested one
// (the negotiation matrix ADR-0132 D1), an unknown request falls to
// the latest known (the client's loud refusal stays the mismatch
// surfacing point), and the handshake JOURNALS the agreed revision
// (the action-ledger convention, best-effort).
#![allow(clippy::disallowed_methods)]

use metalogos_server::mcp_server::McpServer;

const TOOL_SOURCE: &str = r#"
tool echo {
  say(text: String) -> String {
    return text
  }
}
"#;

fn server() -> McpServer {
    let decls = metalogos::parser::parse(TOOL_SOURCE).expect("parses");
    McpServer::new(&decls, &["echo.say".to_string()]).expect("server builds")
}

/// The negotiation matrix on the request core: every one of the four
/// known revisions is answered with ITSELF (the spec-matrix shape —
/// the server negotiates down on request, the 2025-06-18 ecosystem
/// stops being cut off).
#[test]
fn n1021_server_answers_each_known_revision_with_itself() {
    let server = server();
    for rev in ["2024-11-05", "2025-03-26", "2025-06-18", "2025-11-25"] {
        let resp = server.handle_request(
            "initialize",
            &serde_json::json!({"protocolVersion": rev}),
            &serde_json::json!(1),
        );
        let answered = resp["result"]["protocolVersion"]
            .as_str()
            .unwrap_or("(none)");
        assert_eq!(
            answered, rev,
            "the server answers {rev} with itself (the negotiation matrix)"
        );
    }
}

/// The unknown request falls to the latest known — the mismatch then
/// surfaces as the CLIENT's loud refusal (the №793 posture; the server
/// does not invent a refusal shape of its own).
#[test]
fn n1021_server_unknown_revision_falls_to_latest() {
    let server = server();
    let resp = server.handle_request(
        "initialize",
        &serde_json::json!({"protocolVersion": "1999-12-31"}),
        &serde_json::json!(1),
    );
    assert_eq!(
        resp["result"]["protocolVersion"], "2025-11-25",
        "the unsupported pair falls to the latest known revision"
    );
}

/// The journaling pin: the initialize handler writes the
/// `mcp.handshake` row naming the AGREED revision (in-process
/// action-ledger read; best-effort convention).
#[test]
fn n1021_server_handshake_journals_the_agreed_revision() {
    let server = server();
    let before = metalogos::ledger::count().unwrap_or(0);
    let resp = server.handle_request(
        "initialize",
        &serde_json::json!({"protocolVersion": "2025-06-18"}),
        &serde_json::json!(1),
    );
    let agreed = resp["result"]["protocolVersion"]
        .as_str()
        .unwrap_or("(none)");
    let after = metalogos::ledger::count().unwrap_or(before);
    assert_eq!(agreed, "2025-06-18");
    assert!(
        after > before,
        "the initialize handler must journal the agreed revision"
    );
}
