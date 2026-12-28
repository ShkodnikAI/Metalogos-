#![allow(clippy::disallowed_methods)]

// ── Naryad №1155 (issue #2447, волна W-E — E4, P0, [process]) ──────────
//
// The BEHAVIORAL OFFLINE_SUITE proof (ADR-0244 §2.2, spec
// offline-execution.md v0.1 §The declaration/§The refusal contract):
// under the offline declaration (METALOGOS_OFFLINE=1 / METALOGOS_NET=0)
// a rung whose resolved endpoint is NON-LOOPBACK refuses BEFORE any
// connect — the named network_required reason (the frozen
// LLM_PROVIDER_UNAVAILABLE class, №385); the loopback engine lanes keep
// serving (offline = external-network-less, not engine-less); the local
// rung and the in-process lanes are untouched.
//
// The namespace layer (unshare -n, the CI job) is the OUTER proof; the
// gate is the process-level layer — the two compose (the spec §Honest
// limits wording). This file pins the GATE leg.

use metalogos::llm::{LlmBackend as _, SmartRouter};
use metalogos::parser;
use serial_test::serial;

fn router_from(mlog: &str) -> SmartRouter {
    let declarations = parser::parse(mlog).expect("the llm{} block must parse");
    let decl = declarations
        .iter()
        .find_map(|d| match d {
            metalogos::ast::Declaration::LlmConfig(cfg) => Some(cfg.clone()),
            _ => None,
        })
        .expect("the snippet carries the llm{} block");
    SmartRouter::from_config(&decl)
}

#[test]
#[serial]
fn n1155_the_gated_external_rung_refuses_before_any_connect() {
    std::env::remove_var("METALOGOS_OFFLINE");
    std::env::set_var("METALOGOS_NET", "0");

    // The anthropic rung (https://api.anthropic.com — non-loopback):
    // the refusal fires in the DISPATCH, before the client touches a
    // socket. The proof shape: the refusal names network_required — a
    // connect attempt would name the transport instead (and here there
    // is nothing to connect to: no server, no port — the refusal
    // arrives instantly and NAMED).
    let router = router_from("llm { providers: [{alias: cloud, provider: anthropic}] }");
    let err = router
        .call("the prompt", "the input", None, None)
        .expect_err("the gated rung must refuse under the declaration");
    assert!(
        err.contains("network_required"),
        "the named reason rides the refusal, got: {err}"
    );
    assert!(
        err.contains("non-loopback endpoint"),
        "the refusal names the endpoint class, got: {err}"
    );
    assert!(
        err.contains("METALOGOS_NET") || err.contains("METALOGOS_OFFLINE"),
        "the declaration is named, got: {err}"
    );
    assert!(
        err.contains("[LLM_PROVIDER_UNAVAILABLE]"),
        "the frozen class rides at the front, got: {err}"
    );

    // METALOGOS_OFFLINE=1 — the SAME posture under the other name.
    std::env::remove_var("METALOGOS_NET");
    std::env::set_var("METALOGOS_OFFLINE", "1");
    let router = router_from("llm { providers: [{alias: cloud, provider: openai}] }");
    let err = router
        .call("the prompt", "the input", None, None)
        .expect_err("the gated rung must refuse under the declaration");
    assert!(err.contains("network_required"), "got: {err}");

    std::env::remove_var("METALOGOS_OFFLINE");
}

#[test]
#[serial]
fn n1155_the_gate_is_inert_without_the_declaration() {
    std::env::remove_var("METALOGOS_OFFLINE");
    std::env::remove_var("METALOGOS_NET");

    // No declaration: the external rung is NOT gated — the call
    // proceeds to the transport (a closed port → the connect failure,
    // NOT the network_required refusal).
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener); // a port with no listener behind it
    let router = router_from(&format!(
        "llm {{ providers: [{{alias: ext, provider: openai, url: \"http://127.0.0.1:{port}/v1\"}}] }}"
    ));
    let err = router
        .call("the prompt", "the input", None, None)
        .expect_err("the closed port must fail with the transport error");
    assert!(
        !err.contains("network_required"),
        "the gate must be INERT without the declaration, got: {err}"
    );
    assert!(
        err.contains("request failed"),
        "the transport error names itself, got: {err}"
    );
}

#[test]
#[serial]
fn n1155_the_loopback_engine_lane_serves_under_the_declaration() {
    std::env::set_var("METALOGOS_NET", "0");
    std::env::remove_var("METALOGOS_OFFLINE");

    // The loopback stub (the №819/№812 fixture form — loopback counts
    // as offline per ADR-0208 §2.5): the llamacpp rung answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the stub accepts one call");
        let mut buf = [0u8; 4096];
        let _ = std::io::Read::read(&mut stream, &mut buf);
        let body = serde_json::json!({
            "choices": [{ "message": { "content": "the engine served offline" } }]
        });
        let payload = body.to_string();
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
            payload.len(),
            payload
        );
        let _ = std::io::Write::write_all(&mut stream, response.as_bytes());
        let _ = std::io::Write::flush(&mut stream);
    });

    let router = router_from(&format!(
        "llm {{ providers: [{{alias: off, provider: llamacpp, url: \"http://127.0.0.1:{port}/v1\"}}] }}"
    ));
    let answer = router
        .call("the prompt", "the input", None, None)
        .expect("the loopback engine lane keeps serving under the declaration");
    assert_eq!(answer, "the engine served offline");

    handle.join().expect("the stub joins");
    std::env::remove_var("METALOGOS_NET");
}

#[test]
#[serial]
fn n1155_the_local_and_inprocess_lanes_are_untouched_under_the_declaration() {
    std::env::set_var("METALOGOS_NET", "0");

    // The local rung (MockLlm) — the covered fallback — answers as
    // always; the declaration adds no semantics for never-dialed lanes.
    let router = router_from("llm { providers: [{alias: mock, provider: local}] }");
    let answer = router
        .call("the offline prompt", "", None, None)
        .expect("the local rung answers under the declaration");
    assert!(
        answer.contains("ock-llm:"),
        "the visible local marker rides the answer, got: {answer}"
    );

    // The legacy lane honors the SAME gate: an external provider word
    // under the declaration refuses BEFORE any connect.
    std::env::set_var("METALOGOS_LLM_PROVIDER", "openai");
    let backend = metalogos::llm::RealLlm::new();
    let err = backend
        .call("the prompt", "the input")
        .expect_err("the legacy lane must honor the gate");
    assert!(err.contains("network_required"), "got: {err}");
    std::env::remove_var("METALOGOS_LLM_PROVIDER");

    // The legacy REPLAY lane (in-process) is exempt — it answers from
    // the session posture, no dialing involved.
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("gate-session.jsonl");
    std::env::set_var("METALOGOS_MOCK_LLM", "1");
    std::env::set_var("METALOGOS_REPLAY_FILE", session.to_str().unwrap());
    std::env::set_var("METALOGOS_REPLAY_MODE", "record");
    let recorded = metalogos::llm_local::ReplayProvider::call("gp", "gi", "replayed-session")
        .expect("the record leg lands the exchange");
    std::env::remove_var("METALOGOS_REPLAY_MODE");
    std::env::remove_var("METALOGOS_MOCK_LLM");
    std::env::set_var("METALOGOS_LLM_PROVIDER", "replay");
    let backend = metalogos::llm::RealLlm::new();
    let replayed = backend
        .call("gp", "gi")
        .expect("the replay lane answers under the declaration");
    assert_eq!(recorded.as_bytes(), replayed.as_bytes(), "byte-exact");
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
    std::env::remove_var("METALOGOS_REPLAY_FILE");

    std::env::remove_var("METALOGOS_NET");
}
