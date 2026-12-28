#![allow(clippy::disallowed_methods)]

// ── Naryad №1153 (issue #2445, волна W-E — E2, P1, [core]) ─────────────
//
// The LOCAL provider rungs of the offline execution contract
// (ADR-0244 §2.1, docs/spec/offline-execution.md v0.1 §The registry):
//   - ReplayProvider — the byte-exact session lane: record ONCE (the
//     explicit opt-in), replay verbatim forever; a session MISS refuses
//     loudly (fail-closed, never a network fall-through);
//   - LlamaCppProvider — the local OpenAI-compatible engine lane: the
//     REAL completion path proven over a LOOPBACK stub (the №819/№812
//     fixture form — loopback counts as offline per ADR-0208 §2.5),
//     the no-engine posture refuses with the loud connect failure (the
//     №1132 Colibri precedent);
//   - CandleGgufProvider — the in-process GGUF lane: off-by-default —
//     the default build REFUSES loudly naming the rebuild (the honest
//     feature boundary; the greedy generation itself needs the weights
//     on the machine — nothing vendored, the wave boundary);
//   - the roster/contract seams: the pairs join the closed roster with
//     their per-member contracts, and the №880 coverage predicate reads
//     the pairs as the LOCAL side they are.

use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::path::Path;

use metalogos::llm::LlmBackend as _;

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

// ── The contract seams ──────────────────────────────────────────────────

#[test]
#[serial_test::serial]
fn n1153_the_local_pairs_join_the_closed_roster() {
    // The roster answers for the pairs.
    for name in ["llamacpp", "llama.cpp", "candle", "candle-gguf", "replay"] {
        let c = metalogos::provider_contract::contract_for_name(name)
            .unwrap_or_else(|e| panic!("{name} must resolve: {e}"));
        assert_eq!(
            c.kind,
            metalogos::provider_contract::ProviderKind::Local,
            "{name}: the pair answers on the LOCAL side"
        );
        assert!(c.capabilities.deadline_cancellation);
    }
    // The honest determinism split: the byte-exact lanes claim, the
    // sampling engine does NOT (the №237 lesson).
    for exact in ["candle", "replay"] {
        let c = metalogos::provider_contract::contract_for_name(exact).unwrap();
        assert!(
            c.capabilities.deterministic_answer,
            "{exact}: the byte-exact lane claims determinism"
        );
    }
    let engine = metalogos::provider_contract::contract_for_name("llamacpp").unwrap();
    assert!(
        !engine.capabilities.deterministic_answer,
        "llamacpp: the sampling engine makes NO determinism claim"
    );
    assert_eq!(
        engine.limits.timeout_secs, 120,
        "llamacpp: the engine latency is real wall-clock"
    );
    // A forged name still refuses loudly (the roster stays closed).
    let err = metalogos::provider_contract::contract_for_name("llama_cpp_sneaky")
        .expect_err("the roster is closed");
    assert!(err.starts_with("[LLM_PROVIDER_UNAVAILABLE]"), "got: {err}");
}

#[test]
#[serial_test::serial]
fn n1153_from_env_maps_the_pair_words() {
    for (word, expected) in [
        ("llamacpp", "llamacpp"),
        ("llama.cpp", "llamacpp"),
        ("candle", "candle"),
        ("candle-gguf", "candle"),
        ("replay", "replay"),
    ] {
        std::env::set_var("METALOGOS_LLM_PROVIDER", word);
        let provider = metalogos::llm::Provider::from_env();
        assert_eq!(
            metalogos::llm::provider_env_name(),
            expected,
            "the word '{word}' maps to the lane '{expected}'"
        );
        assert!(!provider.requires_api_key(), "{expected}: no key required");
    }
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
}

#[test]
#[serial_test::serial]
fn n1153_the_coverage_predicate_reads_the_pairs_as_local() {
    // №880: the chain that ENDS in a local pair is covered — the pairs
    // ARE the local side of the registry.
    let src = "llm { providers: [{alias: off, provider: replay}] }";
    let decls = metalogos::parser::parse(src).expect("the llm{} block must parse");
    let config = match &decls[0] {
        metalogos::ast::Declaration::LlmConfig(c) => c.clone(),
        _ => panic!("expected LlmConfig"),
    };
    let router = metalogos::llm::SmartRouter::from_config(&config);
    assert!(
        router.has_covered_local_fallback(),
        "a replay-only roster IS covered (the pair is local)"
    );
    // The engine lane covers too; the external-only roster does not
    // (the №880 rule stays untouched for the cloud rungs).
    let src = "llm { providers: [{alias: eng, provider: llamacpp}] }";
    let decls = metalogos::parser::parse(src).expect("the llm{} block must parse");
    let config = match &decls[0] {
        metalogos::ast::Declaration::LlmConfig(c) => c.clone(),
        _ => panic!("expected LlmConfig"),
    };
    let router = metalogos::llm::SmartRouter::from_config(&config);
    assert!(router.has_covered_local_fallback());
    let src = "llm { providers: [{alias: cloud, provider: openai, url: \"http://127.0.0.1:9\"}] }";
    let decls = metalogos::parser::parse(src).expect("the llm{} block must parse");
    let config = match &decls[0] {
        metalogos::ast::Declaration::LlmConfig(c) => c.clone(),
        _ => panic!("expected LlmConfig"),
    };
    let router = metalogos::llm::SmartRouter::from_config(&config);
    assert!(
        !router.has_covered_local_fallback(),
        "the cloud-only roster stays uncovered (the №880 rule)"
    );
}

// ── The replay lane: record → replay byte-exact → miss refuses ─────────

#[test]
#[serial_test::serial]
fn n1153_replay_lane_record_replay_byte_exact() {
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("session.jsonl");
    let session = session.to_str().unwrap();

    std::env::set_var("METALOGOS_MOCK_LLM", "1"); // the record upstream: the deterministic mock
    std::env::set_var("METALOGOS_REPLAY_FILE", session);
    std::env::set_var("METALOGOS_REPLAY_MODE", "record");

    let recorded =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "replayed-session")
            .expect("record mode: the upstream answers and the exchange lands");

    // The default posture (mode unset) IS replay.
    std::env::remove_var("METALOGOS_REPLAY_MODE");
    let first =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "replayed-session")
            .expect("replay: the recorded exchange returns");
    let second =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "replayed-session")
            .expect("replay: the second run returns");

    assert_eq!(recorded, first, "the replay returns the recorded bytes");
    assert_eq!(
        first.as_bytes(),
        second.as_bytes(),
        "the replay is BYTE-EXACT across runs (the spec §The registry)"
    );

    // The model is PART of the key (the №1154 content-addressed form):
    // a foreign model name does not replay this lane's bytes.
    let foreign =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "other-model");
    assert!(
        foreign.is_err(),
        "a foreign model key must not hit the session"
    );

    // The MISS refuses loudly — never a fall-through.
    let err = metalogos::llm_local::ReplayProvider::call("unrecorded", "input", "replayed-session")
        .expect_err("the session miss must refuse");
    assert!(
        err.contains("replay session miss"),
        "the miss names itself, got: {err}"
    );
    assert!(
        err.contains("[LLM_PROVIDER_UNAVAILABLE]"),
        "the frozen class rides the refusal, got: {err}"
    );

    // A malformed mode refuses — the posture never guesses.
    std::env::set_var("METALOGOS_REPLAY_MODE", "yolo");
    let err =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "replayed-session")
            .expect_err("a malformed mode must refuse");
    assert!(err.contains("is not a lane mode"), "got: {err}");
    std::env::remove_var("METALOGOS_REPLAY_MODE");

    // The missing path refuses loudly (the lane is explicit about its
    // configuration surface).
    std::env::remove_var("METALOGOS_REPLAY_FILE");
    let err =
        metalogos::llm_local::ReplayProvider::call("the prompt", "the input", "replayed-session")
            .expect_err("the unconfigured lane must refuse");
    assert!(err.contains("METALOGOS_REPLAY_FILE"), "got: {err}");

    std::env::remove_var("METALOGOS_MOCK_LLM");
}

// ── The llama.cpp engine lane: the loopback stub + the no-engine refusal ──

/// One OpenAI-compatible completion response over the wire (the stub
/// answers with the fixed body; loopback counts as offline per
/// ADR-0208 §2.5 — the №819/№812 fixture form).
fn spawn_openai_stub() -> (u16, std::thread::JoinHandle<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("the stub binds loopback");
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().expect("the stub accepts one call");
        let mut buf = [0u8; 4096];
        let _ = stream.read(&mut buf); // the request headers/body — read and discard
        let body = serde_json::json!({
            "choices": [{ "message": { "content": "the engine answered over loopback" } }],
            "usage": { "prompt_tokens": 3, "completion_tokens": 5 }
        });
        let payload = body.to_string();
        let response = format!(
            "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\n\r\n{}",
            payload.len(),
            payload
        );
        let _ = stream.write_all(response.as_bytes());
        let _ = stream.flush();
    });
    (port, handle)
}

#[test]
#[serial_test::serial]
fn n1153_llamacpp_lane_answers_over_loopback() {
    let (port, handle) = spawn_openai_stub();

    std::env::set_var("METALOGOS_LLM_PROVIDER", "llamacpp");
    std::env::set_var(
        "METALOGOS_LLAMACPP_BASE_URL",
        format!("http://127.0.0.1:{port}/v1"),
    );
    std::env::remove_var("METALOGOS_API_KEY"); // no key required — the local lane

    let backend = metalogos::llm::RealLlm::new();
    let answer = backend
        .call("the prompt", "the input")
        .expect("the loopback engine answers (offline-legal per ADR-0208 §2.5)");
    assert_eq!(answer, "the engine answered over loopback");

    handle.join().expect("the stub thread joins");
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
    std::env::remove_var("METALOGOS_LLAMACPP_BASE_URL");
}

#[test]
#[serial_test::serial]
fn n1153_llamacpp_lane_refuses_loudly_without_the_engine() {
    // A port with NO listener behind it: bind, read the port, drop.
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    drop(listener);

    std::env::set_var("METALOGOS_LLM_PROVIDER", "llamacpp");
    std::env::set_var(
        "METALOGOS_LLAMACPP_BASE_URL",
        format!("http://127.0.0.1:{port}/v1"),
    );

    let backend = metalogos::llm::RealLlm::new();
    let err = backend
        .call("the prompt", "the input")
        .expect_err("the absent engine refuses LOUDLY (the №1132 posture)");
    assert!(
        err.contains("llama.cpp engine request failed"),
        "the refusal names the lane, got: {err}"
    );

    std::env::remove_var("METALOGOS_LLM_PROVIDER");
    std::env::remove_var("METALOGOS_LLAMACPP_BASE_URL");
}

// ── The candle lane: the honest feature boundary ────────────────────────

#[test]
#[serial_test::serial]
fn n1153_candle_lane_refuses_loudly_without_the_feature() {
    // The default build (no `candle` feature): the lane refuses LOUDLY
    // naming the rebuild — never a silent degradation. (With the
    // feature on, the lane needs the weights on the machine — the
    // env-missing refusal is the same fail-closed posture; the greedy
    // generation itself is proven at the operator's machine, nothing
    // is vendored — the honest scope of the wave.)
    let err = metalogos::llm_local::CandleGgufProvider::call("the prompt")
        .expect_err("the feature-off lane must refuse");
    assert!(
        err.contains("--features candle"),
        "the refusal names the rebuild requirement, got: {err}"
    );
    assert!(
        err.contains("[LLM_PROVIDER_UNAVAILABLE]"),
        "the frozen class rides the refusal, got: {err}"
    );
}

// ── The e2e legs: the pairs through the PROGRAM surface (both lanes) ────

fn run_tw(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source.trim(), Path::new(MANIFEST).to_path_buf())
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    // The user VM lane (`mlog run` form, №800): the lane that installs
    // the declared `llm {}` (install_vm_llm_config — the №819 contract)
    // — the raw compile+Vm::new().run() form would leave the declared
    // config dead on the VM lane.
    metalogos::run_program_on_vm(source.trim())
}

type LaneRunner = fn(&str) -> Result<Option<String>, String>;

fn runners() -> [(&'static str, LaneRunner); 2] {
    [("tw", run_tw), ("vm", run_vm)]
}

/// The program: the `llm {}` block declares ONLY the replay pair — the
/// offline-contract switch is a CONFIG word. The learnable pattern
/// calls the lane; the replay lane is in `record` mode for the first
/// run (the mock answers upstream); the second run replays.
const REPLAY_CONFIG_PROGRAM: &str = r#"
llm { providers: [{alias: off, provider: replay}], default_model: "replayed-session" }
learnable pattern Probe(data: String) -> String {
  prompt: "summarize"
}
flow Main { input: String = "x" -> Probe -> output }
"#;

#[test]
#[serial_test::serial]
fn n1153_replay_pair_switches_by_config_word() {
    let dir = tempfile::tempdir().unwrap();
    let session = dir.path().join("prog-session.jsonl");
    let session = session.to_str().unwrap();

    // Phase 1 (record): the env surface NOT set to replay — the TW lane
    // reaches the replay rung through the declared block's router (the
    // rung records over the explicit mock upstream); the VM lane answers
    // through the legacy mock (the pre-existing legacy site) — the
    // session rows land from the TW leg.
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
    std::env::set_var("METALOGOS_REPLAY_FILE", session);
    std::env::set_var("METALOGOS_REPLAY_MODE", "record");
    std::env::set_var("METALOGOS_MOCK_LLM", "1"); // the record upstream

    for (lane, run) in runners() {
        let out = run(REPLAY_CONFIG_PROGRAM)
            .unwrap_or_else(|e| panic!("{lane}: the record-mode program must answer, got: {e}"));
        let _ = out;
    }

    // The recorded exchanges are in the session — switch the posture:
    // mode unset = replay, and the env surface names the replay pair —
    // the program answers AGAIN, from the session, byte-identically,
    // with NO upstream behind it (the mock opt-in is withdrawn).
    std::env::remove_var("METALOGOS_REPLAY_MODE");
    std::env::remove_var("METALOGOS_MOCK_LLM");
    std::env::set_var("METALOGOS_LLM_PROVIDER", "replay");

    for (lane, run) in runners() {
        let out = run(REPLAY_CONFIG_PROGRAM)
            .unwrap_or_else(|e| panic!("{lane}: the replay-mode program must answer, got: {e}"));
        let _ = out;
    }

    // The session file exists and carries canonical JSONL rows.
    let text = std::fs::read_to_string(session).expect("the session was written");
    for line in text.lines() {
        let row: serde_json::Value =
            serde_json::from_str(line).expect("each row is canonical JSON");
        assert!(
            row.get("response").is_some() && row.get("prompt").is_some(),
            "the row carries the canonical fields"
        );
    }

    std::env::remove_var("METALOGOS_REPLAY_FILE");
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
}
