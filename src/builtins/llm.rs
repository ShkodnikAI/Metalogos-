// ── LLM / Voice builtins: call_llm, call_claude, llm_usage, whisper_transcribe, tts_generate, tts_send ──

use crate::interpreter::Value;

use super::core::expect_string_arg;

/// `call_claude(api_key, model, system_prompt, user_message)` — Send a
/// request to the Anthropic Claude Messages API.
/// Наряд №276: the HTTP exchange is traced at this single point — status,
/// latency, model, and usage (Anthropic reports `usage.input_tokens` /
/// `usage.output_tokens`; absent fields stay absent — honest data).
/// Argument-type errors are NOT traced: no request reached any provider.
pub(crate) fn builtin_call_claude(args: &[Value]) -> Result<Value, String> {
    let api_key = expect_string_arg("call_claude", args, 0)?;
    let model = expect_string_arg("call_claude", args, 1)?;
    let system_prompt = expect_string_arg("call_claude", args, 2)?;
    let user_message = expect_string_arg("call_claude", args, 3)?;

    let t0 = std::time::Instant::now();
    let result = call_claude_impl(&api_key, &model, &system_prompt, &user_message);
    let (input_tokens, output_tokens, finish_reason) = match &result {
        Ok((_, usage, fr)) => (
            usage.map(|u| u.input_tokens),
            usage.map(|u| u.output_tokens),
            fr.as_deref(),
        ),
        Err(_) => (None, None, None),
    };
    crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
        provider_name: Some("anthropic"),
        model: Some(&model),
        input_tokens,
        output_tokens,
        latency_ms: t0.elapsed().as_millis() as u64,
        status: if result.is_ok() { "ok" } else { "error" },
        cache: "miss",
        provider_alias: None,
        finish_reason,
    });
    result.map(|(text, _, _)| Value::String(text))
}

/// HTTP exchange for call_claude: returns `(text, usage, stop_reason)` —
/// usage is Some only when the response carried Anthropic's usage block;
/// stop_reason is Some only when the response named one (№757).
fn call_claude_impl(
    api_key: &str,
    model: &str,
    system_prompt: &str,
    user_message: &str,
) -> Result<
    (
        String,
        Option<crate::llm::ProviderTokenUsage>,
        Option<String>,
    ),
    String,
> {
    let body = serde_json::json!({
        "model": model,
        // №757: the ceiling reads the shared configuration (block → env →
        // default 4096) instead of the hard-coded literal.
        "max_tokens": crate::llm::effective_call_max_tokens(),
        "system": system_prompt,
        "messages": [{"role": "user", "content": user_message}]
    });

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("call_claude(): failed to create client: {}", e))?;

    let resp = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .body(body.to_string())
        .send()
        .map_err(|e| format!("call_claude(): request failed: {}", e))?;

    let status = resp.status().as_u16();
    let resp_body = resp.text().unwrap_or_default();

    if status >= 400 {
        return Err(format!(
            "call_claude() returned status {}: {}",
            status, resp_body
        ));
    }

    // Parse response and extract content[0].text
    let parsed: serde_json::Value = serde_json::from_str(&resp_body)
        .map_err(|e| format!("call_claude(): JSON parse error: {}", e))?;

    let content = parsed["content"][0]["text"]
        .as_str()
        .unwrap_or("Claude API returned an unexpected response format")
        .to_string();

    // Наряд №276: usage from the SAME parsed body (honest — absent stays None).
    let usage = crate::llm::extract_usage_from_anthropic_body(&parsed);

    // №757: the Anthropic stop_reason is read like every other provider
    // branch — "max_tokens" means the answer was cut by the ceiling and
    // must not be a silent success. Recorded into the global probe and
    // returned so the caller's trace line carries it (honest per-call
    // data, №276).
    let stop_reason = parsed.get("stop_reason").and_then(|r| r.as_str());
    crate::llm::record_finish_reason("anthropic", stop_reason);

    Ok((content, usage, stop_reason.map(|s| s.to_string())))
}

/// `call_llm(prompt, input, model?)` — call the LLM backend with a prompt
/// and input. N12 (gh#1220): the OPTIONAL third String argument names the
/// model for THIS call — either a direct provider model name ("glm-5.3")
/// or a named profile alias resolved via `METALOGOS_LLM_MODEL_{ALIAS}`
/// (crate::llm::resolve_model). Two-argument calls keep the configured
/// `METALOGOS_LLM_MODEL` default unchanged; both glm-5.3-flash and
/// glm-5.3 can work in one process.
/// Наряд №4: tries GLOBAL_SMART_ROUTER first; falls back to legacy create_llm_backend().
/// When no SmartRouter is installed: the mock answers ONLY when
/// METALOGOS_MOCK_LLM=1|true is set explicitly (№454/№478); the default is
/// the real path, which fails LOUD without keys.
pub(crate) fn builtin_call_llm(args: &[Value]) -> Result<Value, String> {
    let prompt = match args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "call_llm() expected String as prompt, got {}",
                other.type_name()
            ))
        }
        None => return Err("call_llm() requires at least 1 argument (prompt)".to_string()),
    };
    let input = match args.get(1) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => format!("{}", other),
        None => String::new(),
    };
    // N12 (gh#1220): the optional per-call model — a direct name or a
    // named profile alias resolved through METALOGOS_LLM_MODEL_{alias}
    // (resolve_model passes direct names through unchanged). A non-String
    // argument is a LOUD argument-type error, never a silent ignore.
    let model_override = match args.get(2) {
        Some(Value::String(s)) => Some(crate::llm::resolve_model(s)),
        Some(other) => {
            return Err(format!(
                "call_llm() expected String as model, got {}",
                other.type_name()
            ))
        }
        None => None,
    };

    // Наряд №4: try SmartRouter first
    // Наряд #156: no sandbox timeout for builtin call_llm — None
    if let Some(result) =
        crate::llm::call_via_smart_router(&prompt, &input, model_override.as_deref(), None)
    {
        return result.map(Value::String).map_err(|e| {
            crate::interpreter::values::wrap_error_preserving_code("call_llm() failed", &e)
        });
    }

    // Fallback: legacy path (no SmartRouter). Traced here (Наряд №276);
    // the SmartRouter path traces inside SmartRouter::call — one line per
    // actual LLM call, never both.
    // №478 (gh#726): the SSOT mock predicate (№454) — ONLY the explicit
    // METALOGOS_MOCK_LLM=1|true produces the mock; the default is the
    // real path, which fails LOUD without keys (never a silent stub).
    let mock_mode = crate::llm::mock_llm_requested();

    let t0 = std::time::Instant::now();
    if mock_mode {
        // №385 (ADR-0169): deterministic fault injection for the try-code
        // contracts — goldens and parity tests exercise LLM_TIMEOUT /
        // LLM_PROVIDER_UNAVAILABLE branching without a network. This is a
        // LOUD test seam, the mock-mode twin of `MockLlm::set_delay_ms`
        // (№126): never silent, always announced in the error text itself.
        // Invalid values fail closed — a typo must not silently degrade to
        // a green mock answer.
        if let Ok(fault) = std::env::var("METALOGOS_MOCK_LLM_FAULT") {
            use crate::interpreter::values::{
                coded_error, CODE_LLM_PROVIDER_UNAVAILABLE, CODE_LLM_TIMEOUT,
            };
            let fault_result: Result<Value, String> = match fault.as_str() {
                "timeout" => Err(coded_error(
                    CODE_LLM_TIMEOUT,
                    "call_llm(): mock fault injection: provider deadline exceeded \
                     (METALOGOS_MOCK_LLM_FAULT=timeout)",
                )),
                "unavailable" => Err(coded_error(
                    CODE_LLM_PROVIDER_UNAVAILABLE,
                    "call_llm(): mock fault injection: provider unavailable, \
                     connect failed (METALOGOS_MOCK_LLM_FAULT=unavailable)",
                )),
                other => Err(format!(
                    "call_llm(): invalid METALOGOS_MOCK_LLM_FAULT value '{}' \
                     (expected \"timeout\" or \"unavailable\")",
                    other
                )),
            };
            // The fault is traced like any other mock call — an error line,
            // never a silent divergence (№276 honesty contract).
            crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
                provider_name: Some("mock"),
                model: None,
                input_tokens: None,
                output_tokens: None,
                latency_ms: t0.elapsed().as_millis() as u64,
                status: "error",
                cache: "miss",
                provider_alias: None,
                finish_reason: None,
            });
            return fault_result;
        }
        let result = Ok(Value::String(format!("[MOCK: {} | {}]", prompt, input)));
        crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
            provider_name: Some("mock"),
            model: None,
            input_tokens: None,
            output_tokens: None,
            latency_ms: t0.elapsed().as_millis() as u64,
            status: "ok",
            cache: "miss",
            provider_alias: None,
            finish_reason: None,
        });
        result
    } else {
        // Real LLM call. N12: the per-call override rides
        // call_with_model (ADR-0048) — the legacy backend swaps the model
        // for THIS call only; the env default stays untouched.
        let backend = crate::llm::create_llm_backend();
        let result = backend
            .call_with_model(&prompt, &input, model_override.as_deref())
            .map(Value::String)
            .map_err(|e| {
                // №385: an inner origin stamp (provider timeout / connect
                // failure) stays at the FRONT of the wrapped message.
                crate::interpreter::values::wrap_error_preserving_code("call_llm() failed", &e)
            });
        // The honest trace names the model THIS call actually asked for
        // (override first, env default second) and carries the usage the
        // provider reported for THIS call (N13: the legacy chain returns
        // only the text, the usage rides the thread-local; None stays
        // absent — honest data, never invented).
        let legacy_usage = crate::llm::take_last_legacy_usage();
        let model_env = model_override.or_else(|| std::env::var("METALOGOS_LLM_MODEL").ok());
        crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
            provider_name: Some(crate::llm::provider_env_name()),
            model: model_env.as_deref(),
            input_tokens: legacy_usage.map(|(i, _)| i),
            output_tokens: legacy_usage.map(|(_, o)| o),
            latency_ms: t0.elapsed().as_millis() as u64,
            status: if result.is_ok() { "ok" } else { "error" },
            cache: "miss",
            provider_alias: None,
            finish_reason: None,
        });
        result
    }
}

/// Наряд №4: `llm_usage()` — returns LLM usage statistics as a Struct.
/// Returns: { total_calls: Float, total_tokens: Float, total_errors: Float, providers: List }
pub(crate) fn builtin_llm_usage(_args: &[Value]) -> Result<Value, String> {
    let report = crate::llm::global_llm_usage_report();

    let mut fields = std::collections::HashMap::new();
    fields.insert("total_calls".to_string(), Value::Float(report.total_calls));
    fields.insert(
        "total_tokens".to_string(),
        Value::Float(report.total_tokens),
    );
    fields.insert(
        "total_errors".to_string(),
        Value::Float(report.total_errors),
    );
    fields.insert(
        "cache_hits_semantic".to_string(),
        Value::Float(report.cache_hits_semantic),
    );
    fields.insert(
        "canary_leaks".to_string(),
        Value::Float(report.canary_leaks),
    );

    let providers: Vec<Value> = report
        .providers
        .iter()
        .map(|p| {
            let mut pf = std::collections::HashMap::new();
            pf.insert("alias".to_string(), Value::String(p.alias.clone()));
            pf.insert("calls".to_string(), Value::Float(p.calls as f64));
            pf.insert("tokens".to_string(), Value::Float(p.tokens as f64));
            pf.insert("errors".to_string(), Value::Float(p.errors as f64));
            pf.insert("avg_latency_ms".to_string(), Value::Float(p.avg_latency_ms));
            pf.insert("health_score".to_string(), Value::Float(p.health_score));
            Value::Struct {
                type_name: "ProviderUsage".to_string(),
                fields: pf,
            }
        })
        .collect();
    fields.insert("providers".to_string(), Value::List(providers));

    Ok(Value::Struct {
        type_name: "LlmUsage".to_string(),
        fields,
    })
}

/// №1062 (MX-002): `llm_failover_events()` — the mlog-visible readout of
/// the SmartRouter failover event ring: the bounded 64-entry tail
/// (oldest-first) of `fallback_used` / `provider_unavailable` /
/// `provider_recovered` transitions. The UI consumer (the Stapel feed)
/// reads the rows for the fallback/recovery notices; the file twin rides
/// the METALOGOS_LLM_TRACE `llm.failover` lines. Read-only telemetry —
/// the ring is never program-writable (Pure/Internal).
pub(crate) fn builtin_llm_failover_events(_args: &[Value]) -> Result<Value, String> {
    let rows: Vec<Value> = crate::llm::failover_events_snapshot()
        .into_iter()
        .map(|e| {
            let mut fields = std::collections::HashMap::new();
            fields.insert("kind".to_string(), Value::String(e.kind.to_string()));
            fields.insert(
                "from".to_string(),
                Value::String(e.from.unwrap_or_default()),
            );
            fields.insert("to".to_string(), Value::String(e.to.unwrap_or_default()));
            fields.insert("error".to_string(), Value::String(e.error));
            fields.insert("ts".to_string(), Value::Float(e.ts_ms as f64));
            Value::Struct {
                type_name: "LlmFailoverEvent".to_string(),
                fields,
            }
        })
        .collect();
    Ok(Value::List(rows))
}

/// №757: `llm_last_finish_reason()` — the mlog-visible truncation probe.
/// Returns the finish_reason/stop_reason/done_reason of the LAST
/// completed LLM call or stream ("stop", "length", "max_tokens",
/// "end_turn", ...). `""` means no completed call ever reported a
/// reason (honest absence — the mock and error paths never invent one).
/// The truncation check from mlog is `llm_last_finish_reason() == "length"`
/// (OpenAI-compatible) or `== "max_tokens"` (Anthropic); both spellings
/// also raise the stderr warning at the moment of the call itself.
pub(crate) fn builtin_llm_last_finish_reason(_args: &[Value]) -> Result<Value, String> {
    Ok(Value::String(crate::llm::llm_last_finish_reason()))
}

/// `whisper_transcribe(file_id, bot_token, whisper_key, provider?)` —
/// Transcribe a Telegram voice message via Whisper API.
/// Naryad #279 fact-check: the registry declared min arity 1 while the
/// implementation has always required THREE string args (file_id,
/// bot_token, whisper_key) plus an optional provider — a 1-arg call passed
/// `mlog check` and exploded at runtime. Registry now says 3..4.
/// STT symmetry with №279 TTS: `METALOGOS_STT_BASE_URL` overrides the
/// transcription API base (mock servers / self-host proxies); the path
/// suffix `/audio/transcriptions` is appended, mirroring TTS.
pub(crate) fn builtin_whisper_transcribe(args: &[Value]) -> Result<Value, String> {
    let file_id = expect_string_arg("whisper_transcribe", args, 0)?;
    let bot_token = expect_string_arg("whisper_transcribe", args, 1)?;
    let whisper_key = expect_string_arg("whisper_transcribe", args, 2)?;
    let provider = match args.get(3) {
        Some(Value::String(s)) => s.clone(),
        _ => "openai".to_string(),
    };

    // Step 1: Get file path from Telegram
    let tg_client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("whisper_transcribe(): client error: {}", e))?;

    let get_file_url = format!(
        "https://api.telegram.org/bot{}/getFile?file_id={}",
        bot_token, file_id
    );
    let tg_resp = tg_client
        .get(&get_file_url)
        .send()
        .map_err(|e| format!("whisper_transcribe(): Telegram getFile failed: {}", e))?;
    let tg_body: serde_json::Value = serde_json::from_str(&tg_resp.text().unwrap_or_default())
        .map_err(|e| format!("whisper_transcribe(): Telegram response parse error: {}", e))?;

    let file_path = tg_body
        .get("result")
        .and_then(|r| r.get("file_path"))
        .and_then(|p| p.as_str())
        .unwrap_or("")
        .to_string();

    if file_path.is_empty() {
        return Err("whisper_transcribe(): Telegram returned empty file_path".to_string());
    }

    // Step 2: Download the file
    let download_url = format!(
        "https://api.telegram.org/file/bot{}/{}",
        bot_token, file_path
    );
    let audio_bytes = tg_client
        .get(&download_url)
        .send()
        .map_err(|e| format!("whisper_transcribe(): download failed: {}", e))?
        .bytes()
        .map_err(|e| format!("whisper_transcribe(): read bytes failed: {}", e))?;

    // Step 3: Send to Whisper API
    // Naryad #279: METALOGOS_STT_BASE_URL overrides the provider default
    // (same convention as METALOGOS_TTS_BASE_URL for synthesis).
    let stt_base = std::env::var("METALOGOS_STT_BASE_URL").ok();
    let (api_url, auth_header, auth_value) = match provider.as_str() {
        "groq" => {
            let url = stt_base
                .clone()
                .unwrap_or_else(|| "https://api.groq.com/openai/v1".to_string());
            (
                format!("{}/audio/transcriptions", url.trim_end_matches('/')),
                "Authorization".to_string(),
                format!("Bearer {}", whisper_key),
            )
        }
        _ => {
            let url = stt_base.unwrap_or_else(|| "https://api.openai.com/v1".to_string());
            (
                format!("{}/audio/transcriptions", url.trim_end_matches('/')),
                "Authorization".to_string(),
                format!("Bearer {}", whisper_key),
            )
        }
    };

    // Use multipart form
    let whisper_client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(120))
        .build()
        .map_err(|e| format!("whisper_transcribe(): whisper client error: {}", e))?;

    let model = if provider == "groq" {
        "whisper-large-v3"
    } else {
        "whisper-1"
    };
    let mut form = reqwest::blocking::multipart::Form::new();
    form = form.text("model", model.to_string());
    let part =
        reqwest::blocking::multipart::Part::bytes(audio_bytes.to_vec()).file_name("audio.ogg");
    form = form.part("file", part);

    let whisper_resp = whisper_client
        .post(&api_url)
        .header(auth_header, auth_value)
        .multipart(form)
        .send()
        .map_err(|e| format!("whisper_transcribe(): whisper request failed: {}", e))?;

    let status = whisper_resp.status().as_u16();
    let whisper_body = whisper_resp.text().unwrap_or_default();

    if status >= 400 {
        return Err(format!(
            "whisper_transcribe(): whisper API status {}: {}",
            status, whisper_body
        ));
    }

    // Parse response to extract text
    let parsed: serde_json::Value = serde_json::from_str(&whisper_body)
        .map_err(|e| format!("whisper_transcribe(): whisper response parse error: {}", e))?;
    let text = parsed
        .get("text")
        .and_then(|t| t.as_str())
        .unwrap_or("")
        .to_string();

    Ok(Value::String(text))
}

/// `tts_generate(text, voice, provider?, model?) -> String(path)` —
/// Speech synthesis WITHOUT delivery: writes the audio file into the file
/// sandbox (write_file semantics: Naryad #252 symlink-safe write) and
/// returns the sandbox-relative path. Providers v1: `"openai"` with models
/// `tts-1` (default) / `tts-1-hd` / `gpt-4o-mini-tts` (model is a plain
/// argument, not a hardcode). Key: `METALOGOS_TTS_API_KEY`, falling back to
/// `OPENAI_API_KEY` (backward compatible with tts_send). Base URL:
/// `METALOGOS_TTS_BASE_URL` overrides `https://api.openai.com/v1` — the
/// `/audio/speech` suffix is appended (mock servers, self-host proxies).
/// Response format: the provider default (MP3 for OpenAI tts-*), extension
/// `.mp3`. Delivery (Telegram sendVoice/sendAudio) is tts_send's job.
/// ADR-0222 (naryad №943): the egress is PROVENANCE-BEARING — next to the
/// audio bytes the sidecar `tts_{ts}.mp3.manifest.json` (the №241 naming)
/// records the generation event (the №706 base + provider/model/voice,
/// `synthetic: true` by construction); the write order is hash → audio →
/// sidecar (§2.2 — the ONE posture of both siblings), and a failed
/// sidecar write is a LOUD error: a manifest-less media egress cannot
/// happen through `tts_generate` (the returned path is the egress).
pub(crate) fn builtin_tts_generate(args: &[Value]) -> Result<Value, String> {
    let text = expect_string_arg("tts_generate", args, 0)?;
    let voice = expect_string_arg("tts_generate", args, 1)?;
    let provider = match args.get(2) {
        Some(Value::String(s)) => s.clone(),
        _ => "openai".to_string(),
    };
    let model = match args.get(3) {
        Some(Value::String(s)) => s.clone(),
        _ => "tts-1".to_string(),
    };
    if provider != "openai" {
        return Err(format!(
            "tts_generate(): unknown provider '{}' — supported in v1: 'openai' (ADR-documented scope)",
            provider
        ));
    }
    let audio_bytes = tts_synth(&text, &voice, &model)?;

    // ADR-0222 §2.1: the SHA-256 of the plaintext audio bytes held IN
    // MEMORY, computed BEFORE any write — the byte identity (the
    // ADR-0166 §2.1 posture transfers verbatim: there is no store
    // ciphering on this path at all; the hashing path is the one the
    // media store itself runs for its entries).
    let bytes_sha256 = crate::vision::provenance::sha256_hex(&audio_bytes);

    // Write into the file sandbox with the EXACT write_file semantics
    // (Naryad #252): sandbox-resolve, create parent dirs, symlink-safe open.
    let ts = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let fname = format!("tts_{}.mp3", ts);
    // №475 (issue #723): the audio write goes through the facade (the
    // generated name is program-invisible but the egress stays gated —
    // the hard write-deny, the deny-list, the serve containment).
    let mut file = crate::fs_gate::open_write(&fname, "tts_generate", false)
        .map_err(|e| format!("tts_generate(): {}", e))?;
    std::io::Write::write_all(&mut file, &audio_bytes)
        .map_err(|e| format!("tts_generate(): failed to write audio file: {}", e))?;

    // ADR-0222 §2.2: hash → audio → sidecar — the ONE posture of both
    // siblings (vision_export: bytes, then sidecar; media_save: bytes,
    // then sidecar). The sidecar write is part of the SINK: the loud
    // refusal below means the program never receives the path, so no
    // successful call can ship audio without its manifest.
    tts_write_generation_sidecar(&fname, &bytes_sha256, &provider, &model, &voice)?;

    Ok(Value::String(fname))
}

/// ADR-0222 §2.2: the sidecar write is part of the SINK — a failed
/// sidecar write is a LOUD error (`tts_generate(): …`), verbatim the
/// ADR-0166 §2.2 wording: a manifest-less media egress cannot happen
/// through `tts_generate`. The sidecar `<fname>.manifest.json` (the
/// №241 naming — the same continuity vision_export and media_save run)
/// goes through the SAME fs_gate №475 facade with the №252 write
/// semantics (sandbox-resolve, symlink-safe, the hard write-deny and
/// the deny-list stay — the gate is not weakened for the derived file:
/// it sits next to the gated main file, the same mechanics `media_save`
/// runs for its sidecar). No opt-out, no optional flag: the №320
/// Art. 50 posture is marking by default (ADR-0166 §2.5 verbatim).
pub(crate) fn tts_write_generation_sidecar(
    fname: &str,
    bytes_sha256: &str,
    provider: &str,
    model: &str,
    voice: &str,
) -> Result<(), String> {
    let sidecar_name = format!("{}.manifest.json", fname);
    let json = crate::media::tts_generation_sidecar_json(bytes_sha256, provider, model, voice)?;
    let loud = |e: String| {
        format!(
            "tts_generate(): sidecar write failed for '{}': {} — a manifest-less \
             media egress cannot happen (ADR-0222 §2.2)",
            sidecar_name, e
        )
    };
    let mut sidecar =
        crate::fs_gate::open_write(&sidecar_name, "tts_generate", false).map_err(loud)?;
    std::io::Write::write_all(&mut sidecar, json.as_bytes()).map_err(|e| loud(e.to_string()))?;
    Ok(())
}

/// Shared synthesis HTTP exchange for tts_generate/tts_send (Naryad #279).
/// Returns the raw audio bytes. Base URL override + key resolution live here
/// so delivery (tts_send) and pure synthesis (tts_generate) cannot drift.
fn tts_synth(text: &str, voice: &str, model: &str) -> Result<Vec<u8>, String> {
    let api_key = match std::env::var("METALOGOS_TTS_API_KEY") {
        Ok(k) if !k.is_empty() => k,
        _ => std::env::var("OPENAI_API_KEY").unwrap_or_default(),
    };
    if api_key.is_empty() {
        return Err(
            "tts_generate(): no API key — set METALOGOS_TTS_API_KEY (or OPENAI_API_KEY)"
                .to_string(),
        );
    }
    let base = std::env::var("METALOGOS_TTS_BASE_URL")
        .unwrap_or_else(|_| "https://api.openai.com/v1".to_string());
    let url = format!("{}/audio/speech", base.trim_end_matches('/'));

    let body = serde_json::json!({
        "model": model,
        "input": text,
        "voice": voice,
    });

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("tts_generate(): client error: {}", e))?;

    let resp = client
        .post(&url)
        .header("Authorization", format!("Bearer {}", api_key))
        .header("Content-Type", "application/json")
        .body(body.to_string())
        .send()
        .map_err(|e| format!("tts_generate(): TTS request failed: {}", e))?;

    let status = resp.status().as_u16();
    if status >= 400 {
        let err_body = resp.text().unwrap_or_default();
        return Err(format!(
            "tts_generate(): TTS API status {}: {}",
            status, err_body
        ));
    }

    resp.bytes()
        .map(|b| b.to_vec())
        .map_err(|e| format!("tts_generate(): failed to read TTS audio: {}", e))
}

/// `tts_send(text, voice, bot_token, chat_id, mode?)` —
/// Convert text to speech via the OpenAI TTS API and send as voice note to
/// Telegram. Naryad #279: delivery-only convenience — synthesis is
/// DELEGATED to the tts_synth helper (same exchange tts_generate uses, so
/// base-URL/key overrides behave identically); REFERENCE marks this builtin
/// as "delivery convenience". Kept for backward compatibility.
pub(crate) fn builtin_tts_send(args: &[Value]) -> Result<Value, String> {
    let text = expect_string_arg("tts_send", args, 0)?;
    let voice = expect_string_arg("tts_send", args, 1)?;
    let bot_token = expect_string_arg("tts_send", args, 2)?;
    let chat_id = expect_string_arg("tts_send", args, 3)?;

    // Step 1: synthesize (was inline OpenAI TTS call; model stays "tts-1")
    let audio_bytes = tts_synth(&text, &voice, "tts-1").map_err(|e| {
        // Keep the historical error prefix for the key-missing case.
        if e.contains("no API key") {
            "tts_send(): OPENAI_API_KEY env var not set".to_string()
        } else {
            e.replace("tts_generate():", "tts_send():")
        }
    })?;

    // Step 2: Send as voice note to Telegram via sendVoice
    // sendVoice (not sendAudio) displays as voice message bubble in Telegram.
    // Optional 5th arg "audio" switches back to sendAudio (audio player).
    let send_as = match args.get(4) {
        Some(Value::String(s)) if s == "audio" => "audio",
        _ => "voice",
    };
    let (field_name, endpoint) = match send_as {
        "audio" => ("audio", "sendAudio"),
        _ => ("voice", "sendVoice"),
    };
    let mut form = reqwest::blocking::multipart::Form::new();
    form = form.text("chat_id", chat_id.clone());
    let audio_part =
        reqwest::blocking::multipart::Part::bytes(audio_bytes.to_vec()).file_name("speech.ogg");
    form = form.part(field_name, audio_part);

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("tts_send(): client error: {}", e))?;
    let tg_resp = client
        .post(format!(
            "https://api.telegram.org/bot{}/{}",
            bot_token, endpoint
        ))
        .multipart(form)
        .send()
        .map_err(|e| format!("tts_send(): Telegram {} failed: {}", endpoint, e))?;

    let tg_status = tg_resp.status().as_u16();
    let tg_body = tg_resp.text().unwrap_or_default();

    if tg_status >= 400 {
        return Err(format!(
            "tts_send(): Telegram status {}: {}",
            tg_status, tg_body
        ));
    }

    Ok(Value::String(tg_body))
}

// ═══ ADR-0222 (naryad №943): the generation-path egress sidecar ═════
#[cfg(test)]
mod n943_tts_sidecar_tests {
    use super::*;

    /// ADR-0222 §5 negative: the sidecar path UNAVAILABLE → the loud
    /// `tts_generate(): …` refusal — the manifest-less egress posture
    /// verified по механике §2.2 (the sidecar write is part of the
    /// SINK). The sidecar name is pre-taken by a DIRECTORY: the gated
    /// open fails through the SAME facade the audio write ran, and the
    /// caller (builtin_tts_generate) never receives the path — the
    /// egress is the returned path, so no successful call can ship
    /// audio without its manifest.
    #[test]
    // The global serial queue: the n131 io tests chdir the process (the
    // sandbox root is the CWD) — this fixture must not race them.
    #[serial_test::serial]
    #[allow(clippy::disallowed_methods)] // the fixture is test-only raw fs
    fn n943_sidecar_failure_is_loud_refusal() {
        let fname = format!("tts_n943_{}.mp3", std::process::id());
        let sidecar_name = format!("{}.manifest.json", fname);
        // The sidecar path is unavailable: a directory sits at the name
        // (unique per test process — parallel suites must not race).
        std::fs::create_dir_all(&sidecar_name).expect("pre-create the sidecar directory");
        let res = tts_write_generation_sidecar(&fname, "aa55", "openai", "tts-1", "alloy");
        // Cleanup BEFORE asserting — the fixture must not leak.
        let _ = std::fs::remove_dir(&sidecar_name);
        let err = res.expect_err("the sidecar failure must be a LOUD error");
        assert!(
            err.starts_with("tts_generate():"),
            "the loud error names the builtin, got: {}",
            err
        );
        assert!(
            err.contains("manifest-less"),
            "the loud error carries the ADR-0222 §2.2 posture, got: {}",
            err
        );
        // Sanity on the happy path of the builder: the same helper with
        // an available name succeeds and the sidecar lands next to the
        // (absent-here) audio file — the sink writes the manifest.
        let ok_name = format!("tts_n943_ok_{}.mp3", std::process::id());
        tts_write_generation_sidecar(&ok_name, "aa55", "openai", "tts-1", "alloy")
            .expect("the sidecar write succeeds on an available path");
        let sidecar_ok = format!("{}.manifest.json", ok_name);
        let json = std::fs::read_to_string(&sidecar_ok).expect("sidecar exists next to the file");
        let _ = std::fs::remove_file(&sidecar_ok);
        let parsed: serde_json::Value =
            serde_json::from_str(&json).expect("the sidecar is valid JSON");
        assert_eq!(parsed["kind"], "tts_generate");
        assert_eq!(parsed["synthetic"], true);
        assert_eq!(parsed["origin"], "");
        assert_eq!(parsed["conf"], "unspecified");
        assert_eq!(parsed["bytes_sha256"], "aa55");
        assert_eq!(parsed["provider"], "openai");
        assert_eq!(parsed["model"], "tts-1");
        assert_eq!(parsed["voice"], "alloy");
    }
}
