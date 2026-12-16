// ── tests/naryad_1132_colibri_provider.rs ───────────────────────────────
// №1132 (gh#2346, the wave COL-1 dispatch gh#2348 — naryad 3 of 4, P2,
// [runtime][feature]): the provider-lane of the local inference —
// `colibri` as a dispatch target of the EXISTING routing (the Ollama
// precedent shape, the ADR-0241 facts): the Provider enum joins, the
// env routing answers `colibri`, the engine's OpenAI-compatible
// endpoint is dispatched, and the lane LOUDLY refuses without the
// engine on the machine — never a silent fallback.
//
// The boundaries pinned HERE by positive structure, not by touching
// the cloud lane: the golden specs №493 and the retry ladder №879 run
// unchanged in CI (the cloud-lane tests are the proof); the registries
// (№1131) are untouched; `backend_select("llm", …)` rides the same
// fail-closed ladder — the dispatch target `glm-5.2` is a REGISTERED
// backend row, so the accounting link is pinned by the row's presence.

#![allow(clippy::disallowed_methods)]

use metalogos::backends::{find_by_weights_id_ci, BackendClass, LicenseClass, ShaPin};
use metalogos::llm::{provider_env_name, LlmBackend, Provider, RealLlm};
use metalogos::provider_contract::{contract_for_name, ProviderKind};

// ── (1) the roster: the env word parses, the member answers ────────────

#[test]
#[serial_test::serial]
fn the_colibri_env_word_parses_to_the_new_member() {
    // The serial guard: the env is process-global (the CI 20.11 lesson —
    // the scheduling flake must not touch the lane's pins).
    std::env::set_var("METALOGOS_LLM_PROVIDER", "colibri");
    assert_eq!(Provider::from_env(), Provider::Colibri);
    assert_eq!(provider_env_name(), "colibri");
    // The honest custom value posture (the "ollama" precedent).
    std::env::remove_var("METALOGOS_LLM_PROVIDER");
    assert_eq!(Provider::from_env(), Provider::Anthropic);
}

#[test]
fn the_colibri_member_answers_per_the_contract() {
    // The default model is a REGISTERED backend row (№1131) — the
    // accounting link of the №940 §7.5 form: the dispatch target rides
    // the fail-closed selection ladder like every other class.
    let model = Provider::Colibri.default_model();
    let row = find_by_weights_id_ci(model).expect("the dispatch target is registered");
    assert_eq!(row.class, BackendClass::Llm);
    assert_eq!(row.license, LicenseClass::Osi);
    assert!(
        matches!(row.pin, ShaPin::PendingNo334),
        "the weights are served by the external runtime — no fabricated hash"
    );
    // The endpoint: the ADR-0241 §1 fact — the OpenAI-compatible server.
    assert_eq!(
        Provider::Colibri.endpoint(),
        "http://127.0.0.1:8000/v1/chat/completions"
    );
    // No API key required (the local lane never leaks the cloud key
    // requirement; a configured key is an honest passthrough).
    assert!(!Provider::Colibri.requires_api_key());
}

#[test]
fn the_closed_roster_addresses_colibri() {
    let c = contract_for_name("colibri").expect("the roster entry exists (№1132)");
    assert_eq!(c.name, "colibri");
    assert_eq!(c.kind, ProviderKind::External);
    // №879 untouched: the SAME external limits view (the ladder is the
    // roster's, not a new one).
    assert_eq!(
        c.limits.retries,
        contract_for_name("ollama").unwrap().limits.retries
    );
    assert_eq!(
        c.limits.timeout_secs,
        contract_for_name("ollama").unwrap().limits.timeout_secs
    );
    // The report stays deterministic (the №879 shape).
    assert_eq!(c.report(), c.report());
}

// ── (2) the endpoint override: METALOGOS_COLIBRI_BASE_URL ──────────────

#[test]
fn the_colibri_base_url_override_resolves_the_openai_path() {
    // with_config carries no env: the base_url field is set directly
    // (the same seam the №12 Bug 4 OpenAI override rides).
    let mut llm = RealLlm::with_config(Provider::Colibri, "glm-5.2".to_string(), None);
    llm.base_url = Some("http://127.0.0.1:8000".to_string());
    assert_eq!(
        llm.resolve_endpoint(),
        "http://127.0.0.1:8000/chat/completions",
        "the versioned suffix dedup: base without /v1 + the path suffix"
    );
    llm.base_url = Some("http://127.0.0.1:8000/v1".to_string());
    assert_eq!(
        llm.resolve_endpoint(),
        "http://127.0.0.1:8000/v1/chat/completions",
        "base with /v1 gets the suffix appended"
    );
    llm.base_url = Some("http://127.0.0.1:8000/v1/chat/completions".to_string());
    assert_eq!(
        llm.resolve_endpoint(),
        "http://127.0.0.1:8000/v1/chat/completions",
        "the full path base stays as-is (the №32 dedup)"
    );
    llm.base_url = None;
    assert_eq!(
        llm.resolve_endpoint(),
        "http://127.0.0.1:8000/v1/chat/completions",
        "no override — the ADR-0241 default address"
    );
}

// ── (3) the loud refusal without the engine ─────────────────────────────

#[test]
fn the_lane_lives_and_loudly_refuses_without_the_engine() {
    // No Colibri on the machine: the connect failure maps to the
    // EXISTING coded class — never a silent fallback, never a mock.
    // The port is the engine's real address (nothing listens here in
    // the sandbox — the honest offline probe, the non-routable
    // placeholder discipline).
    let llm = RealLlm::with_config(Provider::Colibri, "glm-5.2".to_string(), None);
    let err = llm
        .call("classify the intent", "route the lamp")
        .expect_err("the lane must refuse loudly without the engine");
    assert!(
        err.contains("LLM_PROVIDER_UNAVAILABLE"),
        "the refusal rides the EXISTING coded class — got: {err}"
    );
    assert!(
        err.contains("Colibri (JustVugg/colibri)"),
        "the refusal names the engine in the FULL form (the ADR-0241 §4 discipline) — got: {err}"
    );
}

// ── (4) the boundaries: the cloud lane and the registries untouched ────

#[test]
fn the_cloud_lane_answers_unchanged() {
    // The Anthropic member's contract surface is byte-identical to its
    // pre-№1132 shape (the roster grew, the members did not move).
    let a = contract_for_name("anthropic").expect("roster entry");
    assert_eq!(a.name, "anthropic");
    assert_eq!(a.kind, ProviderKind::External);
    assert!(!a.capabilities.deterministic_answer);
    assert_eq!(
        Provider::Anthropic.default_model(),
        "claude-sonnet-4-20250514"
    );
    assert_eq!(
        Provider::Anthropic.endpoint(),
        "https://api.anthropic.com/v1/messages"
    );
    assert!(Provider::Anthropic.requires_api_key());
    // The №1131 registries untouched: the LLM rows stay exactly five,
    // glm-5.3 stays OUT (the ADR-0241 §6 boundary).
    use metalogos::backends::{BackendClass, BACKEND_REGISTRY};
    let llm: Vec<_> = BACKEND_REGISTRY
        .iter()
        .filter(|e| e.class == BackendClass::Llm)
        .collect();
    assert_eq!(
        llm.len(),
        5,
        "the №1131 registration is the SSOT — no provider wiring grew the table"
    );
}
