// ── src/llm_local.rs ─────────────────────────────────────────────────
// №1153 (issue #2445, волна W-E — E2, P1, [core]): the LOCAL provider
// rungs of the offline execution contract (ADR-0244 §2.1,
// docs/spec/offline-execution.md v0.1) — the pair side of the closed
// registry:
//
//   - `ReplayProvider` — the byte-exact session lane: record ONCE over
//     the configured upstream (the explicit `record` opt-in), replay
//     byte-identically forever after. A session miss refuses loudly —
//     the replay lane NEVER falls through to a network lane
//     (the spec §Honest limits). The session file is JSONL over a
//     canonical field order (prompt, input, model, response — no
//     timestamps: the byte-identity claim must not depend on a clock).
//
//   - `CandleGgufProvider` — the in-process GGUF lane (candle,
//     off-by-default per the wave boundary): the quantized-llama
//     weights from the operator's `METALOGOS_CANDLE_GGUF` path, the
//     greedy decode over the HF fast tokenizer
//     (`METALOGOS_CANDLE_TOKENIZER`). Greedy (temperature-None argmax)
//     IS deterministic — the byte-determinism claim of the spec
//     §The registry is pinned by the posture itself. Without the
//     `candle` feature the lane refuses LOUDLY naming the rebuild —
//     never a silent degradation (the №1132 Colibri precedent form).
//
//   - `LlamaCppProvider` — the local OpenAI-compatible engine lane:
//     its transport rides the EXISTING dispatch (llm.rs — the Colibri
//     precedent shape: an own fn, no key requirement, the
//     `METALOGOS_LLAMACPP_BASE_URL` override); this module carries the
//     LANE's env names and the refusal helpers the roster and the
//     contract read.
//
// The offline gate (`offline_enforced` / `net_required_refusal`) —
// №1155's behavioral leg (the METALOGOS_OFFLINE / METALOGOS_NET=0
// declaration) — lives HERE: one predicate, one refusal builder, the
// same body both dispatch paths read (the TW/VM-style parity by
// construction).
//
// Filesystem ratchet (№475): the replay session file is ENGINE storage
// — the operator-configured path (`METALOGOS_REPLAY_FILE`), never a
// program-named path — so it rides the llm_cache_persist precedent
// (№500): the raw std::fs calls with the scoped `#[allow]` and the
// justification in place. The CANDLE lane's weights/tokenizer reads are
// operator-configured engine storage the same way — BUT they stay on
// fs_gate::open_read/read_bytes (the read gate is the honest default for
// a path an operator can point anywhere; the deny-list applies).
// The session WRITE keeps the raw form (the fs_gate write sandbox
// refuses absolute paths by design — the session file must live
// wherever the operator points, the №500 service-layer form).

use crate::interpreter::values::{coded_error, CODE_LLM_PROVIDER_UNAVAILABLE};

/// The replay session file (the record/replay lane's storage).
pub const REPLAY_FILE_ENV: &str = "METALOGOS_REPLAY_FILE";
/// The replay lane's mode: `record` (the explicit opt-in — the exchange
/// reaches the configured upstream ONCE and lands in the session) or
/// `replay` (the default posture — the session only). Anything else is
/// a loud config refusal.
pub const REPLAY_MODE_ENV: &str = "METALOGOS_REPLAY_MODE";
pub const REPLAY_MODE_RECORD: &str = "record";
pub const REPLAY_MODE_REPLAY: &str = "replay";
/// The in-process GGUF weights path (the candle lane).
pub const CANDLE_GGUF_ENV: &str = "METALOGOS_CANDLE_GGUF";
/// The HF fast tokenizer beside the weights (the candle lane).
pub const CANDLE_TOKENIZER_ENV: &str = "METALOGOS_CANDLE_TOKENIZER";
/// The greedy generation ceiling of the candle lane (default 128).
pub const CANDLE_MAX_TOKENS_ENV: &str = "METALOGOS_CANDLE_MAX_TOKENS";
/// The llama.cpp engine's OpenAI-compatible endpoint override.
pub const LLAMACPP_BASE_URL_ENV: &str = "METALOGOS_LLAMACPP_BASE_URL";
/// The offline declaration (the ADR-0244 §2.2 posture).
pub const OFFLINE_ENV: &str = "METALOGOS_OFFLINE";
/// The operational twin (the CI/namespace name of the same posture).
pub const NET_ENV: &str = "METALOGOS_NET";

/// The default endpoint of the llama.cpp engine (the llama.cpp server
/// OpenAI-compatible shape; the Ollama precedent — an EXTERNAL runtime
/// engine served locally, nothing vendored).
pub const LLAMACPP_DEFAULT_ENDPOINT: &str = "http://127.0.0.1:8080/v1/chat/completions";

/// The offline declaration posture (ADR-0244 §2.2): `METALOGOS_OFFLINE=1`
/// or `METALOGOS_NET=0` — one predicate, both names. Any other value is
/// NOT a declaration (the declaration is explicit, never inferred).
pub fn offline_enforced() -> bool {
    std::env::var(OFFLINE_ENV).ok().as_deref() == Some("1")
        || std::env::var(NET_ENV).ok().as_deref() == Some("0")
}

/// The loopback exemption (the spec §The declaration): offline means
/// EXTERNAL-network-less, not engine-less — a rung whose resolved
/// endpoint is loopback keeps serving. The recognized loopback hosts:
/// `localhost`, `127.0.0.0/8`, `[::1]`.
pub fn endpoint_is_loopback(endpoint: &str) -> bool {
    // Cheap, honest host extraction (no url dependency at this site —
    // the scheme/authority split the endpoints the tree carries use).
    let after_scheme = match endpoint.find("://") {
        Some(i) => &endpoint[i + 3..],
        None => return false, // no scheme — not a dialed endpoint at all
    };
    let host = after_scheme
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .to_ascii_lowercase();
    let host = host.rsplit('@').next().unwrap_or(&host);
    // Bracketed IPv6 first (the port split would cut at the first ':').
    if let Some(rest) = host.strip_prefix('[') {
        let inner = rest.split(']').next().unwrap_or(rest);
        return inner == "::1";
    }
    let host = host.split(':').next().unwrap_or(host);
    host == "localhost" || host.starts_with("127.") || host == "::1"
}

/// The network_required refusal (the ADR-0244 §2.3 contract): the named
/// reason, the rung, the endpoint class — riding the EXISTING
/// `LLM_PROVIDER_UNAVAILABLE` class (№385: the vocabulary does not
/// grow). Fired BEFORE any connect.
pub fn net_required_refusal(rung: &str, endpoint: &str) -> String {
    coded_error(
        CODE_LLM_PROVIDER_UNAVAILABLE,
        format!(
            "network_required: rung '{}' resolves to a non-loopback endpoint — \
             the offline declaration (METALOGOS_OFFLINE/METALOGOS_NET=0) refuses \
             the external network before any connect (endpoint: {})",
            rung, endpoint
        ),
    )
}

/// The gate both dispatch paths read (the ONE body): under the offline
/// declaration, a rung whose resolved endpoint is non-loopback refuses
/// BEFORE any connect. Returns Ok(()) when the call may proceed.
pub fn check_net_gate(rung: &str, endpoint: &str) -> Result<(), String> {
    if offline_enforced() && !endpoint_is_loopback(endpoint) {
        return Err(net_required_refusal(rung, endpoint));
    }
    Ok(())
}

// ── ReplayProvider ───────────────────────────────────────────────────

/// One session record (the canonical field order — serde preserves the
/// struct order; no timestamps: the byte-identity claim never depends
/// on a clock).
#[derive(serde::Serialize, serde::Deserialize)]
struct ReplayRecord<'a> {
    prompt: &'a str,
    input: &'a str,
    model: &'a str,
    response: &'a str,
}

/// The byte-exact session lane (the registry's replay pair).
pub struct ReplayProvider;

impl ReplayProvider {
    fn session_path() -> Result<String, String> {
        std::env::var(REPLAY_FILE_ENV).map_err(|_| {
            coded_error(
                CODE_LLM_PROVIDER_UNAVAILABLE,
                format!(
                    "replay lane: the session path is not configured — set {} \
                     (the recorded exchange file); the replay lane never falls \
                     through to a network lane (ADR-0244 §5)",
                    REPLAY_FILE_ENV
                ),
            )
        })
    }

    fn read_mode() -> Result<String, String> {
        match std::env::var(REPLAY_MODE_ENV) {
            Err(_) => Ok(REPLAY_MODE_REPLAY.to_string()), // the default posture
            Ok(mode) if mode == REPLAY_MODE_RECORD || mode == REPLAY_MODE_REPLAY => Ok(mode),
            Ok(other) => Err(coded_error(
                CODE_LLM_PROVIDER_UNAVAILABLE,
                format!(
                    "replay lane: {}='{}' is not a lane mode ({} | {}) — the \
                     posture refuses, never guesses",
                    REPLAY_MODE_ENV, other, REPLAY_MODE_RECORD, REPLAY_MODE_REPLAY
                ),
            )),
        }
    }

    /// The lane call. `model` is the resolved model name the caller
    /// carries (the №819 chain resolution) — it is PART of the session
    /// key (the №1154 content-addressed form: a foreign model never
    /// replays this lane's bytes).
    pub fn call(prompt: &str, input: &str, model: &str) -> Result<String, String> {
        let path = Self::session_path()?;
        let mode = Self::read_mode()?;
        match mode.as_str() {
            REPLAY_MODE_RECORD => Self::record(&path, prompt, input, model),
            _ => Self::replay(&path, prompt, input, model),
        }
    }

    /// Record: delegate ONCE to the configured upstream — the legacy
    /// chain MINUS the replay lane itself (the recursion guard: the
    /// replay lane cannot record from itself; a process whose only
    /// declared lane IS replay refuses the record pass loudly, naming
    /// the two honest upstreams — the explicit mock or a real provider).
    fn record_upstream() -> Result<Box<dyn crate::llm::LlmBackend>, String> {
        if crate::llm::mock_llm_requested() {
            return Ok(Box::new(crate::llm::MockLlm));
        }
        let word = std::env::var("METALOGOS_LLM_PROVIDER")
            .unwrap_or_default()
            .to_lowercase();
        if word == "replay" {
            return Err(coded_error(
                CODE_LLM_PROVIDER_UNAVAILABLE,
                "replay record: the replay lane cannot record from itself — the \
                 recording pass needs ONE real upstream (METALOGOS_MOCK_LLM=1, \
                 or METALOGOS_LLM_PROVIDER=<provider>); the record posture \
                 refuses, never loops",
            ));
        }
        if crate::llm::external_llm_declared() {
            return Ok(Box::new(crate::llm::RealLlm::new()));
        }
        // Nothing declared — the №898 loud refusal at the first call (the
        // backend carries it; the record pass never invents an upstream).
        Ok(Box::new(crate::llm::UnconfiguredLlm))
    }

    /// Record: delegate ONCE to the configured upstream (the legacy
    /// chain minus the replay lane), then append the exchange to the
    /// session file.
    fn record(path: &str, prompt: &str, input: &str, model: &str) -> Result<String, String> {
        let backend = Self::record_upstream()?;
        let response = backend.call_with_model(prompt, input, Some(model))?;
        let record = ReplayRecord {
            prompt,
            input,
            model,
            response: &response,
        };
        let mut line = serde_json::to_string(&record)
            .map_err(|e| format!("replay lane: the record serialization failed: {}", e))?;
        line.push('\n');
        // №500 form: the SERVICE persistence layer (engine storage, not a
        // program-named path — the fs_gate write sandbox refuses absolute
        // paths BY DESIGN, and the session must live where the operator
        // points). The allow is scoped to THIS fn.
        #[allow(clippy::disallowed_methods)]
        {
            use std::io::Write as _;
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)
                .map_err(|e| format!("replay lane: the session append refused: {}", e))?;
            file.write_all(line.as_bytes())
                .map_err(|e| format!("replay lane: the session append failed: {}", e))?;
        }
        Ok(response)
    }

    /// Replay: the FIRST matching record returns its response VERBATIM
    /// (byte-exact — the spec's proven lane). A miss refuses loudly.
    fn replay(path: &str, prompt: &str, input: &str, model: &str) -> Result<String, String> {
        // №500 form: the service-layer read of the operator-configured
        // session (engine storage; the allow is scoped to THIS fn).
        #[allow(clippy::disallowed_methods)]
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("replay lane: the session read refused: {}", e))?;
        for (idx, line) in text.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let record: ReplayRecord = serde_json::from_str(line).map_err(|e| {
                format!(
                    "replay lane: the session record {} is not a canonical JSONL row: {}",
                    idx + 1,
                    e
                )
            })?;
            if record.prompt == prompt && record.input == input && record.model == model {
                return Ok(record.response.to_string());
            }
        }
        Err(coded_error(
            CODE_LLM_PROVIDER_UNAVAILABLE,
            format!(
                "replay session miss: the session '{}' carries no exchange for the \
                 (prompt, input, model) key — the replay lane refuses, it never \
                 falls through to a network lane (ADR-0244 §5)",
                path
            ),
        ))
    }
}

// ── CandleGgufProvider ───────────────────────────────────────────────

/// The in-process GGUF lane (the registry's candle pair).
pub struct CandleGgufProvider;

impl CandleGgufProvider {
    /// The lane call: GREEDY decode (temperature-None argmax — the
    /// deterministic posture the spec's byte-determinism claim rests
    /// on). Without the `candle` feature: the loud refusal naming the
    /// rebuild — never a silent degradation.
    pub fn call(prompt: &str) -> Result<String, String> {
        #[cfg(not(feature = "candle"))]
        {
            let _ = prompt;
            Err(coded_error(
                CODE_LLM_PROVIDER_UNAVAILABLE,
                "candle lane: the in-process GGUF lane requires --features candle \
                 (off-by-default, the ADR-0244 §5 boundary) — rebuild with \
                 --features candle; the lane refuses, it never degrades silently"
                    .to_string(),
            ))
        }
        #[cfg(feature = "candle")]
        {
            generate_greedy(prompt)
        }
    }
}

/// The real greedy generation over the quantized-llama weights
/// (candle-transformers 0.11, the candle-examples quantized-llama
/// pattern: GGUF weights + the HF fast tokenizer + the LogitsProcessor
/// in the greedy posture).
#[cfg(feature = "candle")]
fn generate_greedy(prompt: &str) -> Result<String, String> {
    use candle_core::DType;
    use candle_transformers::generation::LogitsProcessor;
    use candle_transformers::models::quantized_llama::ModelWeights;

    let weights_path = std::env::var(CANDLE_GGUF_ENV).map_err(|_| {
        coded_error(
            CODE_LLM_PROVIDER_UNAVAILABLE,
            format!(
                "candle lane: the GGUF weights path is not configured — set {} \
                 (the quantized-llama GGUF on the machine); nothing is vendored \
                 (the wave boundary)",
                CANDLE_GGUF_ENV
            ),
        )
    })?;
    let tokenizer_path = std::env::var(CANDLE_TOKENIZER_ENV).map_err(|_| {
        coded_error(
            CODE_LLM_PROVIDER_UNAVAILABLE,
            format!(
                "candle lane: the tokenizer path is not configured — set {} \
                 (the HF fast tokenizer beside the weights)",
                CANDLE_TOKENIZER_ENV
            ),
        )
    })?;
    let max_tokens: usize = match std::env::var(CANDLE_MAX_TOKENS_ENV) {
        Ok(v) => v.trim().parse().map_err(|_| {
            format!(
                "candle lane: {}='{}' is not a positive integer",
                CANDLE_MAX_TOKENS_ENV, v
            )
        })?,
        Err(_) => 128,
    };

    // №475 ratchet: the weights/tokenizer I/O rides the fs_gate facade.
    let mut weights_file = crate::fs_gate::open_read(&weights_path, "candle gguf load")
        .map_err(|e| format!("candle lane: the GGUF load refused: {}", e))?;
    let content = candle_core::quantized::gguf_file::Content::read(&mut weights_file)
        .map_err(|e| format!("candle lane: the GGUF content read failed: {}", e))?;
    let mut weights =
        ModelWeights::from_gguf(content, &mut weights_file, &candle_core::Device::Cpu)
            .map_err(|e| format!("candle lane: the quantized-llama load failed: {}", e))?;

    let tokenizer_bytes = crate::fs_gate::read_bytes(&tokenizer_path, "candle tokenizer load")
        .map_err(|e| format!("candle lane: the tokenizer load refused: {}", e))?;
    let tokenizer = tokenizers::from_bytes(&tokenizer_bytes)
        .map_err(|e| format!("candle lane: the tokenizer parse failed: {}", e))?;

    // Greedy = deterministic: temperature None → argmax (no RNG in the
    // sample path — the byte-determinism claim of the spec §The
    // registry rests on this posture).
    let mut logits_processor = LogitsProcessor::new(299_792_458, None, None);
    let encoding = tokenizer
        .encode(prompt, &tokenizers::EncodeOptions::default())
        .wait()
        .map_err(|e| format!("candle lane: the prompt encode failed: {}", e))?;
    let mut tokens = encoding
        .into_iter()
        .next()
        .ok_or_else(|| "candle lane: the prompt encode returned no encoding".to_string())?
        .ids()
        .to_vec();

    let mut generated = String::new();
    for index in tokens.len()..tokens.len() + max_tokens {
        let input = candle_core::Tensor::new(&[tokens[index - 1]], &candle_core::Device::Cpu)
            .map_err(|e| format!("candle lane: the input tensor failed: {}", e))?
            .unsqueeze(0)
            .map_err(|e| format!("candle lane: the input tensor failed: {}", e))?;
        let logits = weights
            .forward(&input, index)
            .map_err(|e| format!("candle lane: the forward pass failed: {}", e))?;
        let logits = logits
            .squeeze(0)
            .map_err(|e| format!("candle lane: the logits squeeze failed: {}", e))?
            .to_dtype(DType::F32)
            .map_err(|e| format!("candle lane: the logits cast failed: {}", e))?;
        let next = logits_processor
            .sample(&logits)
            .map_err(|e| format!("candle lane: the greedy sample failed: {}", e))?;
        tokens.push(next);
        // the EOS id from the vocab (the 1.0 get_vocab is an iterator over
        // (token, id); the pre-1.0 form was the HashMap lookup "</s>")
        let eos_id = tokenizer
            .get_vocab(true)
            .find(|(token, _)| token == "</s>")
            .map(|(_, id)| id)
            .unwrap_or(u32::MAX);
        if next == eos_id {
            break;
        }
        if let Some(piece) = tokenizer
            .decode(&[next], &tokenizers::DecodeOptions::default())
            .ok()
            .filter(|s| !s.is_empty())
        {
            generated.push_str(&piece);
        }
    }
    Ok(generated)
}

// ── the contract surfaces ────────────────────────────────────────────

/// №1154 (gh#2449, волна W-E — E3, ADR-0244 §2.2): the CONTENT-ADDRESSED
/// cache key — `hash(prompt + input + model_digest + params +
/// policy_digest)`. ADR-0047's prompt+input key let a MODEL swap serve a
/// foreign answer (the same prompt on model B replayed model A's bytes);
/// the content address binds the answer to the identity that PRODUCED it:
///   - model_digest — the resolved model name (or the empty binding when
///     the call carries no model);
///   - params — the generation pair the call is bound by (the per-pattern
///     ceiling override else the effective block→env→default pair; the
///     effective temperature);
///   - policy_digest — the execution posture (the sandbox name+forbidden
///     set, the conversation binding, the provider word — the surfaces
///     that change WHAT the answer is without changing the prompt).
///
/// The hash is SipHash-13 over the tuple (the same family ADR-0047 used
/// — the DefaultHasher), stable across runs in-process; the BYTE-exact
/// replay claims rest on the lanes (replay / cache-hit), never on the
/// hash itself.
pub fn content_addressed_cache_key(
    prompt: &str,
    input: &str,
    model_digest: &str,
    params: &str,
    policy_digest: &str,
) -> u64 {
    use std::collections::hash_map::DefaultHasher;
    use std::hash::{Hash, Hasher};
    let mut hasher = DefaultHasher::new();
    prompt.hash(&mut hasher);
    input.hash(&mut hasher);
    model_digest.hash(&mut hasher);
    params.hash(&mut hasher);
    policy_digest.hash(&mut hasher);
    hasher.finish()
}

/// The local-pair roster names the closed roster accepts (the registry
/// table of ADR-0244 §2.1). The ROSTER lookup reads this — the names
/// are part of the closed roster extension, never free-form.
pub const LOCAL_PAIR_NAMES: [&str; 3] = ["llamacpp", "candle", "replay"];

#[cfg(test)]
mod kernel_tests {
    use super::*;

    /// №1153: the loopback exemption — the recognized loopback forms
    /// pass, the external endpoint is named external.
    #[test]
    fn n1153_loopback_predicate() {
        for ep in [
            "http://127.0.0.1:8080/v1/chat/completions",
            "http://localhost:11434/api/generate",
            "http://127.0.0.9:1/x",
            "http://[::1]:8000/v1/chat/completions",
        ] {
            assert!(
                endpoint_is_loopback(ep),
                "the endpoint must read loopback: {}",
                ep
            );
        }
        for ep in [
            "https://api.anthropic.com/v1/messages",
            "https://api.openai.com/v1/chat/completions",
            "http://169.254.1.1/v1",
            "https://example.com/v1/chat/completions",
        ] {
            assert!(
                !endpoint_is_loopback(ep),
                "the endpoint must read external: {}",
                ep
            );
        }
        // No scheme — not a dialed endpoint at all.
        assert!(!endpoint_is_loopback("replay://session"));
    }

    /// №1153: the offline predicate — the declaration is EXPLICIT
    /// (either name, exact value); other values are not a declaration.
    /// (serial: the test mutates the process env — the sibling env tests
    /// in this binary serialize behind it.)
    #[test]
    #[serial_test::serial]
    fn n1153_offline_predicate() {
        // (the env-serial posture: the test binary owns its env reads;
        // the sibling tests that need clean env run in separate binaries)
        std::env::remove_var(OFFLINE_ENV);
        std::env::remove_var(NET_ENV);
        assert!(!offline_enforced(), "unset = not declared");
        std::env::set_var(OFFLINE_ENV, "1");
        assert!(offline_enforced(), "METALOGOS_OFFLINE=1 = declared");
        std::env::remove_var(OFFLINE_ENV);
        std::env::set_var(NET_ENV, "0");
        assert!(offline_enforced(), "METALOGOS_NET=0 = declared");
        std::env::remove_var(NET_ENV);
        std::env::set_var(NET_ENV, "1");
        assert!(!offline_enforced(), "METALOGOS_NET=1 = NOT declared");
        std::env::remove_var(NET_ENV);
    }

    /// №1153: the network_required refusal — the named reason, the
    /// rung, the endpoint, the frozen class at the front.
    #[test]
    fn n1153_net_required_refusal_shape() {
        let refusal = net_required_refusal("anthropic", "https://api.anthropic.com/v1/messages");
        assert!(
            refusal.starts_with("[LLM_PROVIDER_UNAVAILABLE]"),
            "the refusal rides the EXISTING class at the front — got: {}",
            refusal
        );
        assert!(refusal.contains("network_required"), "the named reason");
        assert!(refusal.contains("anthropic"), "the rung");
        assert!(
            refusal.contains("METALOGOS_OFFLINE"),
            "the declaration name"
        );
    }

    /// №1153: the gate — loopback passes under the declaration, the
    /// external rung refuses, the external rung passes without it.
    /// (serial: the test mutates the process env.)
    #[test]
    #[serial_test::serial]
    fn n1153_gate_loopback_exempt() {
        std::env::remove_var(OFFLINE_ENV);
        std::env::remove_var(NET_ENV);
        // Not declared: the external rung passes the gate (the normal
        // posture — the gate fires only under the declaration).
        assert!(check_net_gate("openai", "https://api.openai.com/v1/chat/completions").is_ok());
        std::env::set_var(NET_ENV, "0");
        // Declared: the external rung refuses BEFORE any connect.
        let err = check_net_gate("openai", "https://api.openai.com/v1/chat/completions")
            .expect_err("the gated rung must refuse under the declaration");
        assert!(
            err.contains("network_required"),
            "the named reason: {}",
            err
        );
        // Declared: the loopback engine lane keeps serving.
        assert!(check_net_gate("llamacpp", LLAMACPP_DEFAULT_ENDPOINT).is_ok());
        assert!(check_net_gate("ollama", "http://localhost:11434/api/generate").is_ok());
        std::env::remove_var(NET_ENV);
    }
}
