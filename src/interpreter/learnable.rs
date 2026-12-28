use super::*;
use crate::ast::{ContextMode, ContextStrategy};
use crate::embeddings::cosine_similarity;
use crate::interpreter::types::{DistillMode, DistillRuntimeState};
use crate::llm;

/// №456: the minimum holdout size for the distill switch. Dense::train
/// splits 80/20 deterministically (№179); a holdout below this cannot
/// support a meaningful accuracy read, so the switch is refused (stay
/// TEACHING). Shared by the TW and VM distill paths (parity).
pub(crate) const MIN_HOLDOUT: usize = 4;
use std::collections::HashMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

impl Interpreter {
    /// Injects hook variables: pattern_name (String), args (List),
    /// result (after only), confidence (after only).
    /// Builtins are NOT wrapped — only user-defined patterns and learnable patterns.
    pub(super) fn invoke_pattern_with_hooks<F>(
        &self,
        name: &str,
        args: &[Value],
        f: F,
    ) -> Result<Value, String>
    where
        F: FnOnce() -> Result<Value, String>,
    {
        // ADR-0051: Track stats for regular (non-learnable) patterns.
        // Learnable patterns track themselves in invoke_learnable_with_env.
        if !self.learnable_patterns.contains_key(name) {
            self.record_pattern_call(name, false);
        }

        // Execute all before_pattern hooks
        if !self.hooks_before.is_empty() {
            let mut hook_env = HashMap::new();
            hook_env.insert("pattern_name".to_string(), Value::String(name.to_string()));
            hook_env.insert("args".to_string(), Value::List(args.to_vec()));
            for hook in &self.hooks_before {
                // Ignore hook errors — hooks are advisory, not blocking
                let _ = self.eval_statements(&hook.body, &mut hook_env);
            }
        }

        // №782 (audit-23.10 A3): the TW native-recursion depth cap —
        // symmetric to the VM `execute_code` guard. The pattern-call
        // mechanism is recursive on the Rust side (eval_statements →
        // invoke_pattern_with_hooks → eval_statements → ...): without a
        // cap a self-recursive pattern exhausted the 256 MB run-thread
        // stack and crashed with SIGSEGV instead of a loud refusal.
        let depth = self.call_depth.load(std::sync::atomic::Ordering::Relaxed) + 1;
        if depth > crate::limits::max_call_depth() {
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_CALL_DEPTH_EXCEEDED,
                format!(
                    "TW: pattern-call depth exceeded {} (METALOGOS_VM_MAX_DEPTH)",
                    crate::limits::max_call_depth()
                ),
            ));
        }
        self.call_depth
            .store(depth, std::sync::atomic::Ordering::Relaxed);

        // Execute the actual pattern
        let result = f();

        self.call_depth
            .store(depth - 1, std::sync::atomic::Ordering::Relaxed);

        // Execute all after_pattern hooks
        if !self.hooks_after.is_empty() {
            let mut hook_env = HashMap::new();
            hook_env.insert("pattern_name".to_string(), Value::String(name.to_string()));
            hook_env.insert("args".to_string(), Value::List(args.to_vec()));
            match &result {
                Ok(val) => {
                    hook_env.insert("result".to_string(), val.clone());
                    // Extract confidence for Fluid results, default 1.0
                    let conf = match val {
                        Value::Fluid(variants) => variants
                            .iter()
                            .map(|v| v.confidence)
                            .fold(0.0_f64, f64::max),
                        _ => 1.0,
                    };
                    hook_env.insert("confidence".to_string(), Value::Float(conf));
                }
                Err(e) => {
                    hook_env.insert("result".to_string(), Value::String(e.clone()));
                    hook_env.insert("confidence".to_string(), Value::Float(0.0));
                }
            }
            for hook in &self.hooks_after {
                // Ignore hook errors — hooks are advisory, not blocking
                let _ = self.eval_statements(&hook.body, &mut hook_env);
            }
        }

        result
    }

    /// ADR-0046: Build the effective system prompt for a learnable pattern.
    /// Handles all ContextMode variants:
    /// - None → return base prompt unchanged
    /// - Auto → recall(first_param_value, limit=5) + prepend context
    /// - Recall(query_expr, limit) → evaluate query, recall, prepend context
    /// - Literal(string) → prepend static text as context
    ///
    /// ADR-0055: Context compression.
    /// When context_strategy is Compress and the recalled context exceeds
    /// max_context_tokens estimated tokens, the facts are compressed via LLM
    /// summarization before being prepended to the prompt.
    fn build_effective_prompt(&self, learnable: &CompiledLearnable, args: &[Value]) -> String {
        let context_mode = match &learnable.context {
            None => return learnable.prompt.clone(),
            Some(ContextMode::None) => return learnable.prompt.clone(),
            Some(mode) => mode.clone(),
        };

        match context_mode {
            ContextMode::None | ContextMode::Auto | ContextMode::Recall(_, _) => {
                // Determine the query string and limit for recall
                let (query, limit) = match &learnable.context {
                    Some(ContextMode::Auto) => {
                        // Use first parameter's runtime value as query
                        let query_str = if !args.is_empty() {
                            match &args[0] {
                                Value::String(s) => s.clone(),
                                other => format!("{}", other),
                            }
                        } else {
                            return learnable.prompt.clone();
                        };
                        (query_str, 5)
                    }
                    Some(ContextMode::Recall(query_expr, limit_opt)) => {
                        // Evaluate the context query expression with param names bound to args
                        let mut env: HashMap<String, Value> = HashMap::new();
                        for (i, param) in learnable.params.iter().enumerate() {
                            if i < args.len() {
                                env.insert(param.name.clone(), args[i].clone());
                            }
                        }
                        let query = match self.eval_expr_with_env(query_expr, &env) {
                            Ok(Value::String(s)) => s,
                            Ok(other) => format!("{}", other),
                            Err(_) => return learnable.prompt.clone(), // context eval failed → skip
                        };
                        (query, limit_opt.unwrap_or(5))
                    }
                    _ => unreachable!(),
                };

                // Recall memories: collect up to `limit` unique results
                let mut facts = Vec::new();
                let query_embedding = self.embedding_manager.embed(&query).unwrap_or_default();
                let mut seen = std::collections::HashSet::new();
                let min_conf = 0.1_f32;

                match self.memory.lock() {
                    Ok(store) => {
                        let all = store.all_entries();
                        let mut scored: Vec<(String, f32)> = Vec::new();
                        for entry in all {
                            if seen.contains(&entry.value) {
                                continue;
                            }
                            let score = if entry.embedding.is_empty() || query_embedding.is_empty()
                            {
                                if entry.value.to_lowercase().contains(&query.to_lowercase()) {
                                    0.5
                                } else {
                                    0.0
                                }
                            } else {
                                cosine_similarity(&query_embedding, &entry.embedding)
                                    * entry.confidence as f32
                                    * entry.priority as f32
                            };
                            if score >= min_conf {
                                seen.insert(entry.value.clone());
                                scored.push((entry.value, score));
                            }
                        }
                        scored.sort_by(|a, b| {
                            b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal)
                        });
                        for (fact, _score) in scored.iter().take(limit) {
                            facts.push(fact.clone());
                        }
                    }
                    Err(_) => return learnable.prompt.clone(),
                }

                if facts.is_empty() {
                    return learnable.prompt.clone();
                }

                // Format context block
                let context_block = self.format_context_block(&facts);

                // ADR-0055: Apply compression strategy
                if learnable.context_strategy == ContextStrategy::Compress {
                    let estimated_tokens = Self::estimate_tokens(&context_block);
                    if estimated_tokens > learnable.max_context_tokens {
                        // Compress: call LLM to summarize the context
                        let compressed = self.compress_context(&context_block);
                        return format!("{}\n{}", compressed, learnable.prompt);
                    }
                }

                // No compression needed — inject as-is
                format!("{}\n{}", context_block, learnable.prompt)
            }
            ContextMode::Literal(literal_text) => {
                // Prepend static literal text as context
                format!("{}\n{}", literal_text, learnable.prompt)
            }
        }
    }

    /// ADR-0055: Format recalled facts into a context block string.
    /// Format: "Relevant context:\n- fact1\n- fact2\n..."
    fn format_context_block(&self, facts: &[String]) -> String {
        let mut block = String::from("Relevant context:\n");
        for fact in facts {
            block.push_str("- ");
            block.push_str(fact);
            block.push('\n');
        }
        block
    }

    /// ADR-0055: Estimate token count for a string.
    /// Uses a rough approximation:
    /// - English text: ~4 chars per token
    /// - Cyrillic text: ~2 chars per token
    /// - Mixed: detect Cyrillic ratio and blend
    fn estimate_tokens(text: &str) -> usize {
        Self::estimate_tokens_static(text)
    }

    /// ADR-0055: Compress a context block via LLM summarization.
    /// Calls the LLM with a summarization prompt and returns the compressed text.
    /// If the LLM call fails, returns the original context block (graceful degradation).
    /// Наряд #156: routes through SmartRouter when available (same as learnable calls).
    fn compress_context(&self, context_block: &str) -> String {
        let summary_prompt = format!(
            "Summarize the following facts concisely. Retain key information. \
             Output a single paragraph.\n\n{}",
            context_block
        );
        let result = self.call_llm(&summary_prompt, "", None, None);
        match result {
            Ok(summary) => {
                let trimmed = summary.trim().to_string();
                if trimmed.is_empty() {
                    context_block.to_string()
                } else {
                    format!("Compressed context:\n{}", trimmed)
                }
            }
            Err(_) => {
                // Graceful degradation: use original context if compression fails
                context_block.to_string()
            }
        }
    }

    /// Invoke a learnable pattern using pre-collapsed arguments.
    pub(super) fn invoke_learnable_with_env(
        &self,
        pattern_name: &str,
        learnable: &CompiledLearnable,
        args: &[Value],
    ) -> Result<Value, String> {
        // Build input string from arguments
        let input_parts: Vec<String> = args.iter().map(|a| format!("{}", a)).collect();
        let input = input_parts.join(", ");

        // Check few-shot examples first (exact match → effectively a cache hit)
        for (example_input, example_output) in &learnable.few_shot {
            if input == *example_input {
                // ADR-0051: record stats — few-shot match counts as cache hit
                self.record_pattern_call(pattern_name, true);
                return Ok(Value::String(example_output.clone()));
            }
        }

        // ── Наряд №181 (ADR-0117): distillation cycle ────────────────────
        //
        // If `distill_to` is set on the pattern, route through the
        // TEACHING→DISTILLED cycle. Safe degradation: any Reflex-side
        // failure (not enough data, training error, model not found)
        // falls back to the normal LLM path below — never propagates
        // an error to the caller (ADR-0117 §3, "safe degradation").
        //
        // If `distill_to` is NOT set, this entire block is skipped and
        // execution proceeds byte-identically to pre-Наряд №181 behavior
        // (the backward-compat guarantee from ADR-0117 §2).
        if let Some(distill) = &learnable.distill {
            match self.try_distilled_call(pattern_name, distill, &input) {
                Ok(Some(value)) => {
                    // DISTILLED path succeeded with a confident prediction.
                    self.record_pattern_call(pattern_name, true);
                    return Ok(value);
                }
                Ok(None) => {
                    // Returned None — pattern is in TEACHING mode OR
                    // confidence was below fallback threshold. Either way,
                    // fall through to LLM call below, then record the
                    // (input, llm_output) example for future training.
                }
                Err(e) => {
                    // Safe degradation (ADR-0117 §3): log + fall through
                    // to LLM. Never propagate the error to the caller.
                    eprintln!(
                        "[reflex] distillation error in pattern '{}': {} — falling back to LLM",
                        pattern_name, e
                    );
                }
            }
        }

        // Phase 7.5: Sandbox enforcement — network isolation
        if let Some(ref sb) = self.active_sandbox {
            if sb.forbidden.iter().any(|f| f == "network") {
                return Err(format!("network access forbidden in sandbox '{}'", sb.name));
            }
        }

        // Build the effective system prompt (base prompt + optional context)
        let effective_prompt = self.build_effective_prompt(learnable, args);

        // №1154 (gh#2449, волна W-E — E3): the resolved model is computed
        // BEFORE the cache probe — the CONTENT-ADDRESSED key binds the
        // answer to the model identity that produces it (a foreign model
        // never replays another model's bytes; the n80 negative).
        let resolved_model = learnable
            .model
            .as_ref()
            .map(|alias| llm::resolve_model(alias));

        // ADR-0047: Check LLM response cache
        // Наряд №276: a cache hit is itself an observable LLM event — traced
        // with cache="exact"; latency here measures the cache lookup, not
        // generation (no tokens/provider fields: the cached entry does not
        // store them — honest data).
        if learnable.cache {
            let t0 = std::time::Instant::now();
            let cache_key = self.compute_cache_key(
                &effective_prompt,
                &input,
                resolved_model.as_deref(),
                learnable,
            );
            if let Some(cached) = self.llm_cache_get(&cache_key, learnable.cache_ttl) {
                // Cache hit — return cached response without calling LLM
                // ADR-0051: record stats — cache hit
                self.record_pattern_call(pattern_name, true);
                crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
                    provider_name: None,
                    model: None,
                    input_tokens: None,
                    output_tokens: None,
                    latency_ms: t0.elapsed().as_millis() as u64,
                    status: "ok",
                    cache: "exact",
                    provider_alias: None,
                    finish_reason: None,
                });
                return cached;
            }
        }

        // Наряд №273 (ADR-0135): semantic cache probe — only on the exact-hash
        // miss path (ADR-0047 order preserved: few-shot → exact → semantic → LLM).
        // Requires persistence: in-memory vectors are deliberately not kept
        // (memory/correctness) — without persist this is a loud config error.
        #[cfg(feature = "vec")]
        let mut semantic_embedding: Option<Vec<f32>> = None;
        #[cfg(not(feature = "vec"))]
        #[allow(unused_variables)]
        let semantic_embedding: Option<Vec<f32>> = None;
        #[cfg(feature = "vec")]
        if learnable.cache_semantic {
            match self.llm_semantic_probe(learnable, &input)? {
                (Some(hit), _) => {
                    // Semantic hit — return cached response without calling LLM.
                    // Наряд №276 symmetry: trace latency measures the lookup.
                    let t_lookup = std::time::Instant::now();
                    self.record_pattern_call(pattern_name, true);
                    crate::llm::record_cache_hit_semantic();
                    crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
                        provider_name: None,
                        model: None,
                        input_tokens: None,
                        output_tokens: None,
                        latency_ms: t_lookup.elapsed().as_millis() as u64,
                        status: "ok",
                        cache: "semantic",
                        provider_alias: None,
                        finish_reason: None,
                    });
                    return hit;
                }
                (None, emb) => {
                    semantic_embedding = emb;
                }
            }
        }
        // Without the `vec` feature the semantic contour cannot embed at all —
        // a program asking for cache_semantic gets a loud refusal, not silence.
        #[cfg(not(feature = "vec"))]
        if learnable.cache_semantic {
            return Err(
                "cache_semantic: true requires the `vec` feature (embeddings + sqlite-vec, ADR-0135) — rebuild with --features vec"
                    .to_string(),
            );
        }

        // No few-shot match — call LLM backend
        // Наряд №4: Use SmartRouter if llm config is present, otherwise legacy backend

        // Наряд #156: Pass sandbox timeout to LLM call.
        // SmartRouter path: reqwest::blocking::Client::timeout() performs
        // real HTTP-level cancellation (drops TCP connection).
        // Legacy path (MockLlm/RealLlm): uses thread wrapper with recv_timeout.
        let timeout_override = if let Some(ref sb) = self.active_sandbox {
            if sb.timeout > 0 {
                Some(Duration::from_secs(sb.timeout as u64))
            } else {
                None
            }
        } else {
            None
        };
        let response = self.call_llm(
            &effective_prompt,
            &input,
            resolved_model.as_deref(),
            timeout_override,
        )?;

        // ADR-0047: Store response in cache
        if learnable.cache {
            let cache_key = self.compute_cache_key(
                &effective_prompt,
                &input,
                resolved_model.as_deref(),
                learnable,
            );
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs() as i64)
                .unwrap_or(0);
            let entry = LlmCacheEntry {
                response: response.clone(),
                created_at: now,
                ttl: learnable.cache_ttl,
                last_used: Self::next_recency(),
            };
            let mut cache = self
                .llm_cache
                .lock()
                .map_err(|e| format!("llm_cache lock error: {}", e))?;
            // Persist before inserting (entry is moved into cache.insert)
            self.llm_cache_persist(&cache_key, &entry);
            cache.insert(cache_key, entry);
            // Наряд №273: LRU eviction closes the ADR-0047 negative
            // ("grows without bound") — evict the least recently USED entry
            // (use = get-hit or insert), not the oldest.
            Self::evict_lru(&mut cache);
        }

        // Наряд №273 (ADR-0135): store the response + input embedding for the
        // semantic contour (independent of the exact `cache` flag).
        #[cfg(feature = "vec")]
        if let Some(emb) = semantic_embedding {
            let cache_key = self.compute_cache_key(
                &effective_prompt,
                &input,
                resolved_model.as_deref(),
                learnable,
            );
            self.llm_semantic_store(&cache_key, &response, &emb, learnable);
        }

        // Try to parse JSON response into Value::Struct
        // ADR-0051: record stats — normal LLM call (not a cache hit)
        self.record_pattern_call(pattern_name, false);

        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response) {
            if let Some(obj) = json.as_object() {
                let mut fields = std::collections::HashMap::new();
                for (k, v) in obj {
                    fields.insert(k.clone(), self.json_value_to_value(v));
                }
                let result = Value::Struct {
                    type_name: "LlmResponse".to_string(),
                    fields,
                };
                // Наряд №181: record example for distillation training.
                // ADR-0117 only allows distillation for closed-label
                // String-returning patterns — so we record the response
                // as a label candidate. The mode may switch from TEACHING
                // to DISTILLED on the next call once `distill_after`
                // examples have been accumulated.
                self.record_distill_example(pattern_name, &input, &response);
                return Ok(result);
            }
        }

        // Наряд №181: record example even for non-JSON responses (string labels).
        self.record_distill_example(pattern_name, &input, &response);

        Ok(Value::String(response))
    }

    // ── Наряд №181 (ADR-0117): distillation cycle helpers ──────────────

    /// Attempt a distilled call. Returns:
    /// - `Ok(Some(value))` — DISTILLED mode succeeded with confident prediction.
    ///   Caller should return this directly (no LLM call).
    /// - `Ok(None)` — pattern is in TEACHING mode OR confidence was below
    ///   `fallback_if` threshold. Caller should fall through to LLM.
    /// - `Err(e)` — Reflex-side error (registry, model, predict failure).
    ///   Caller should log + fall through to LLM (safe degradation).
    fn try_distilled_call(
        &self,
        pattern_name: &str,
        distill: &crate::interpreter::types::DistillConfig,
        input: &str,
    ) -> Result<Option<Value>, String> {
        // №495: when a hub is attached (serve), the WHOLE distill machine —
        // examples, modes, training — lives at the server level; the local
        // path below stays byte-identical for the hub-less (`mlog run`)
        // case the existing unit tests pin.
        if let Some(hub) = self.distill_hub.as_ref() {
            return hub.try_distilled_call(
                pattern_name,
                &crate::distill_hub::DistillSpec::from(distill),
                input,
            );
        }
        // №489: collect finished background trainings first — a verdict
        // that arrived since the last call lands HERE (mode flip + loud
        // audit), never inside a request that is already answering.
        self.drain_distill_results();
        let mut states = self
            .distill_states
            .lock()
            .map_err(|e| format!("distill_states lock poisoned: {}", e))?;
        let state = states
            .entry(pattern_name.to_string())
            .or_insert_with(|| DistillRuntimeState {
                mode: DistillMode::Teaching,
                examples: Vec::new(),
                last_train_attempt: 0,
            });

        match state.mode {
            DistillMode::Teaching => {
                // Not enough examples yet (or first call). LLM will be called
                // by the outer invoke path; we'll record the example after.
                let count = state.examples.len();
                let last_attempt = state.last_train_attempt;
                // Check if we've crossed the threshold to trigger training.
                // ADR-0115 (Наряд №179): reflex_train requires ≥10 examples
                // for the holdout split. So we only attempt training when
                // count ≥ max(distill_after, 10). This avoids calling train()
                // on every invocation once count crosses distill_after but
                // is still below 10 — train() would error each time,
                // wasting cycles.
                let training_threshold = std::cmp::max(distill.distill_after, 10);
                // Only attempt training ONCE per threshold crossing —
                // if it fails (accuracy 0 or training error), we stay
                // in TEACHING but don't retry on every call (would be
                // O(N) trainings on N calls). Next retry: when count
                // grows by 5 more examples past the last attempt.
                let should_attempt =
                    count >= training_threshold && (last_attempt == 0 || count - last_attempt >= 5);
                if should_attempt {
                    // №489: a trainer is already running for this pattern?
                    // Never spawn a second one. The examples ledger keeps
                    // accepting records (THE QUEUE CHOICE — the next
                    // cadence cycle retrains on the fuller set); this call
                    // stays on the LLM path.
                    let in_flight = self
                        .distill_in_flight
                        .lock()
                        .map_err(|e| format!("distill in-flight lock poisoned: {}", e))?
                        .contains(pattern_name);
                    if in_flight {
                        return Ok(None);
                    }
                    let examples = state.examples.clone();
                    // Stash the count we attempted training at, so we know
                    // not to retry until count grows by 5 more.
                    let trained_at_count = count;
                    drop(states); // release the states lock before spawning
                    self.spawn_distill_training(pattern_name, distill, &examples)?;
                    {
                        let mut states = self
                            .distill_states
                            .lock()
                            .map_err(|e| format!("distill_states lock poisoned: {}", e))?;
                        if let Some(s) = states.get_mut(pattern_name) {
                            s.last_train_attempt = trained_at_count;
                        }
                    }
                    // The switch no longer lands on THIS call (the old
                    // inline path re-entered DISTILLED recursively here):
                    // the background trainer ships its verdict through the
                    // mailbox, and a LATER call drains it and flips the
                    // mode. Until then — TEACHING, exactly the issue's
                    // "до готовности — TEACHING-поведение".
                    return Ok(None);
                }
                Ok(None)
            }
            DistillMode::Distilled => {
                // Predict via reflex_predict. Safe degradation: errors → None.
                let model_id = self
                    .reflex_names
                    .get(&distill.reflex_name)
                    .copied()
                    .ok_or_else(|| {
                        format!(
                            "distill: reflex '{}' not declared (no `reflex {} {{ ... }}` block)",
                            distill.reflex_name, distill.reflex_name
                        )
                    })?;
                drop(states); // release lock before predicting

                let reg = self
                    .reflex_registry
                    .lock()
                    .map_err(|e| format!("reflex registry poisoned: {}", e))?;
                let model_kind = reg.get(model_id).ok_or_else(|| {
                    format!("distill: model handle {:?} not in registry", model_id)
                })?;
                // Наряд №185: dispatch on ModelKind. distill_to is currently
                // Dense-only (the existing pattern from Наряд №181) — Sequence
                // models return a clean error, not silent failure.
                let (input_size, probs, labels): (usize, Vec<f64>, &[String]) = match model_kind {
                    crate::nn::ModelKind::Dense(model) => {
                        // №504: a stale-signature model (a pre-№504
                        // reflex_load) never answers as a confident one —
                        // loud, and the caller falls through to the LLM.
                        if model.feature_signature != crate::embeddings::DISTILL_FEATURE_SIGNATURE {
                            eprintln!(
                                "[AUDIT] distill.feature-stale: {} — weights trained on '{}' but this build extracts '{}' (naryad №504): FEATURES CHANGED, RETRAIN THE MODEL — staying on the LLM path",
                                pattern_name, model.feature_signature,
                                crate::embeddings::DISTILL_FEATURE_SIGNATURE
                            );
                            return Ok(None);
                        }
                        let embedding =
                            crate::distill_hub::distill_features(input, model.input_size);
                        let probs = model.forward(&embedding);
                        (model.input_size, probs, &model.labels)
                    }
                    #[cfg(feature = "candle")]
                    crate::nn::ModelKind::Sequence(_) => {
                        return Err(
                            "distill: sequence models (reflex_seq) do not yet support distill_to. \
                             distill_to currently works only with Dense models (reflex). \
                             Sequence distillation is a future-naryad concern."
                                .to_string(),
                        );
                    }
                    #[cfg(feature = "candle")]
                    crate::nn::ModelKind::Gen(_) => {
                        return Err(
                            "distill: gen models (reflex_gen) do not support distill_to. \
                             distill_to works only with Dense models (reflex)."
                                .to_string(),
                        );
                    }
                };
                let _ = input_size; // currently unused beyond this point

                // Find the highest-confidence label.
                let (best_idx, best_prob) = probs
                    .iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, &p)| (i, p))
                    .unwrap_or((0, 0.0));

                let best_label = labels
                    .get(best_idx)
                    .cloned()
                    .unwrap_or_else(|| format!("label_{}", best_idx));

                // №456: fail-closed on a non-finite confidence — a broken
                // model must never answer as a confident one (the old
                // `partial_cmp(...).unwrap_or(Equal)` silently picked a
                // label whenever NaN was involved). Fall back to the LLM.
                if !best_prob.is_finite() {
                    return Ok(None);
                }

                // Check fallback threshold. №456: the barrier defaults to
                // `confidence < 0.7` — a pattern with `distill_to` but no
                // explicit `fallback_if` is no longer barrier-free.
                let (op, threshold) = distill
                    .fallback_if
                    .unwrap_or((crate::ast::CompareOp::Lt, 0.7));
                // fallback_if: confidence OP threshold → call LLM if condition is TRUE
                // (e.g., `confidence < 0.85` → if confidence < 0.85, fall back).
                if op.compare(best_prob, threshold) {
                    // Below threshold — fall back to LLM. The new example
                    // will be recorded by the outer call path.
                    return Ok(None);
                }

                // Confident enough — return the distilled prediction.
                Ok(Some(Value::String(best_label)))
            }
        }
    }

    /// Train the distillation model SYNCHRONOUSLY (№489: the seam the
    /// unit tests drive — the production path goes through
    /// `spawn_distill_training`). Same contract as before: Ok(true) =
    /// holdout-validated switch; Ok(false) = attempted, refused; Err =
    /// reflex/model error. The audit lines land through `push_audit`
    /// exactly as they did before the asynchronification.
    #[cfg(test)]
    fn try_train_distilled_model(
        &self,
        pattern_name: &str,
        distill: &crate::interpreter::types::DistillConfig,
        examples: &[(String, String)],
    ) -> Result<bool, String> {
        let model_id = self
            .reflex_names
            .get(&distill.reflex_name)
            .copied()
            .ok_or_else(|| {
                format!(
                    "distill: reflex '{}' not declared for pattern '{}'",
                    distill.reflex_name, pattern_name
                )
            })?;
        let outcome = run_distill_training(
            &self.reflex_registry,
            model_id,
            pattern_name,
            distill,
            examples,
        );
        for line in &outcome.audit_lines {
            self.push_audit(line.clone());
        }
        match outcome.error {
            Some(e) => Err(e),
            None => Ok(outcome.switched),
        }
    }

    /// №489: launch the distill training on a BACKGROUND thread. The
    /// call path stops blocking on the 30-epoch run: this fn does the
    /// cheap bookkeeping (audit `training-started`, the in-flight mark)
    /// and hands the registry handle + a training snapshot to the
    /// thread. The verdict travels back through the interpreter mailbox
    /// (`distill_tx` → `distill_results`) and lands on a LATER call via
    /// `drain_distill_results` — until then the pattern stays TEACHING.
    fn spawn_distill_training(
        &self,
        pattern_name: &str,
        distill: &crate::interpreter::types::DistillConfig,
        examples: &[(String, String)],
    ) -> Result<(), String> {
        // №975 (ADR-0200 W3b, decision 3): the DISTILL_TEACHER_UNLICENSED
        // rule at the TW distill boundary — the training run REFUSES
        // before it executes when the teacher the process is actually
        // calling has no permissive record. The refusal is loud HERE (the
        // pattern call that would have started the run fails, naming the
        // teacher and the class), audited, and ledger-recorded.
        if let Err(gate) = distill_teacher_gate() {
            self.push_audit(format!("[AUDIT] distill.teacher-gate: {}", gate));
            crate::ledger::record(
                "distill.teacher-refused",
                "runtime",
                "reflex",
                &format!("pattern={};{}", pattern_name, gate),
            );
            return Err(gate);
        }
        let model_id = self
            .reflex_names
            .get(&distill.reflex_name)
            .copied()
            .ok_or_else(|| {
                format!(
                    "distill: reflex '{}' not declared for pattern '{}'",
                    distill.reflex_name, pattern_name
                )
            })?;
        self.push_audit(format!(
            "[AUDIT] distill.training-started: {} examples={} — the training runs in the background, the call is not blocked (naryad №489)",
            pattern_name,
            examples.len()
        ));
        {
            let mut in_flight = self
                .distill_in_flight
                .lock()
                .map_err(|e| format!("distill in-flight lock poisoned: {}", e))?;
            in_flight.insert(pattern_name.to_string());
        }
        let registry = std::sync::Arc::clone(&self.reflex_registry);
        let tx = self.distill_tx.clone();
        let pattern = pattern_name.to_string();
        let distill = distill.clone();
        let snapshot = examples.to_vec();
        std::thread::spawn(move || {
            let outcome = run_distill_training(&registry, model_id, &pattern, &distill, &snapshot);
            // If the interpreter is gone, the mailbox is closed — drop the
            // verdict on the floor quietly (there is nobody to report to).
            let _ = tx.send(outcome);
        });
        Ok(())
    }

    /// №489: drain finished background trainings. Each outcome lands as
    /// a loud audit pair (the trainer's own lines + the finished marker);
    /// a switched verdict flips the pattern's mode to DISTILLED so the
    /// next call takes the distilled path. The in-flight mark clears.
    fn drain_distill_results(&self) {
        loop {
            // The mailbox is a Mutex<Receiver>: the serve handlers need
            // Sync on the interpreter; draining is single-threaded by the
            // lock. A poisoned mailbox just ends the drain — the next
            // call retries.
            let guard = match self.distill_results.lock() {
                Ok(g) => g,
                Err(_) => break,
            };
            let outcome = match guard.try_recv() {
                Ok(o) => o,
                Err(_) => break,
            };
            drop(guard);
            for line in &outcome.audit_lines {
                self.push_audit(line.clone());
            }
            match &outcome.error {
                Some(e) => self.push_audit(format!(
                    "[AUDIT] distill.training-finished: {} ERROR {} — staying TEACHING (naryad №489)",
                    outcome.pattern_name, e
                )),
                None => self.push_audit(format!(
                    "[AUDIT] distill.training-finished: {} switched={}",
                    outcome.pattern_name, outcome.switched
                )),
            }
            if outcome.switched {
                if let Ok(mut states) = self.distill_states.lock() {
                    if let Some(s) = states.get_mut(&outcome.pattern_name) {
                        s.mode = DistillMode::Distilled;
                    }
                }
            }
            if let Ok(mut in_flight) = self.distill_in_flight.lock() {
                in_flight.remove(&outcome.pattern_name);
            }
        }
    }

    /// Record a (input, output) example for future training.
    /// Called after every LLM call on a distilling pattern.
    fn record_distill_example(&self, pattern_name: &str, input: &str, output: &str) {
        // №495: hub-attached (serve) — the example lands in the
        // process-level ledger (and in distill_samples), not in a
        // per-request state that dies with the context.
        if let Some(hub) = self.distill_hub.as_ref() {
            hub.record_example(pattern_name, input, output);
            return;
        }
        if let Ok(mut states) = self.distill_states.lock() {
            let state =
                states
                    .entry(pattern_name.to_string())
                    .or_insert_with(|| DistillRuntimeState {
                        mode: DistillMode::Teaching,
                        examples: Vec::new(),
                        last_train_attempt: 0,
                    });
            // Only record in TEACHING mode — once DISTILLED, we don't accumulate
            // (unless fallback returned us to LLM, in which case we DO want this
            // example for future retraining).
            state.examples.push((input.to_string(), output.to_string()));
        }
    }

    /// Наряд #156: Unified LLM call with optional per-call timeout.
    ///
    /// **SmartRouter path** (providers configured): timeout is passed to
    /// `reqwest::blocking::Client::timeout()` which performs real HTTP-level
    /// cancellation (drops the TCP connection). No thread needed — this
    /// is the key improvement over the Наряд №126 thread hack.
    ///
    /// **Legacy path** (MockLlm / RealLlm without SmartRouter): the
    /// `LlmBackend` trait now carries `call_with_deadline` (Наряд №248) —
    /// if `timeout_override` is Some, the backend itself cancels the
    /// request at the deadline: RealLlm drops the TCP connection via the
    /// reqwest client timeout (min(deadline, 120s)); MockLlm sleeps
    /// min(delay, deadline) and fails loudly when the deadline is
    /// tighter. The former №126 abandoned-thread wrapper (`thread::spawn`
    /// with `recv_timeout`, which left the HTTP request in flight after the
    /// caller stopped waiting) is REMOVED — there is no background thread
    /// anymore, so the wrapper's Disconnected arm is gone too.
    fn call_llm(
        &self,
        prompt: &str,
        input: &str,
        model: Option<&str>,
        timeout_override: Option<Duration>,
    ) -> Result<String, String> {
        // SmartRouter path: real cancellation via reqwest timeout
        if let Ok(guard) = self.smart_router.lock() {
            if let Some(ref router) = *guard {
                return router.call(prompt, input, model, timeout_override);
            }
        }

        // Legacy path (no SmartRouter installed)
        // Наряд №276: legacy learnable calls are traced HERE — the
        // SmartRouter path traces inside SmartRouter::call (one line per
        // actual call, never both).
        let t0 = std::time::Instant::now();
        let result = match timeout_override {
            Some(timeout) => {
                // Наряд №248: deadline-based cancellation on the legacy
                // path too. The backend either answers within `timeout`
                // or fails loudly — the request is cancelled, not left
                // in flight (closed the README/REFERENCE promise).
                let backend = llm::create_llm_backend();
                backend.call_with_deadline(prompt, input, model, timeout)
            }
            None => {
                let backend = llm::create_llm_backend();
                backend.call_with_model(prompt, input, model)
            }
        };
        let mock_mode = crate::llm::mock_llm_requested();
        crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
            provider_name: Some(if mock_mode {
                "mock"
            } else {
                llm::provider_env_name()
            }),
            model,
            input_tokens: None,
            output_tokens: None,
            latency_ms: t0.elapsed().as_millis() as u64,
            status: if result.is_ok() { "ok" } else { "error" },
            cache: "miss",
            provider_alias: None,
            finish_reason: None,
        });
        result
    }

    /// ADR-0047: Compute a cache key from prompt + input using simple SipHash.
    /// Наряд №273: process-global recency counter for LRU stamps.
    fn next_recency() -> u64 {
        use std::sync::atomic::Ordering;
        static RECENCY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
        RECENCY.fetch_add(1, Ordering::Relaxed)
    }

    /// Наряд №273: in-memory cache bound (LRU). Env `METALOGOS_LLM_CACHE_MAX`
    /// overrides; default 1000; invalid/non-positive values fall back to the
    /// default (a silent env typo must not disable the bound).
    fn llm_cache_max_entries() -> usize {
        const DEFAULT_MAX: usize = 1000;
        match std::env::var("METALOGOS_LLM_CACHE_MAX") {
            Ok(v) => match v.trim().parse::<usize>() {
                Ok(n) if n > 0 => n,
                _ => {
                    eprintln!(
                        "[llm_cache] METALOGOS_LLM_CACHE_MAX='{}' is not a positive integer — using default {}",
                        v, DEFAULT_MAX
                    );
                    DEFAULT_MAX
                }
            },
            Err(_) => DEFAULT_MAX,
        }
    }

    /// Наряд №273: evict least-recently-used entries until len <= max.
    fn evict_lru(cache: &mut std::collections::HashMap<u64, LlmCacheEntry>) {
        let max = Self::llm_cache_max_entries();
        while cache.len() > max {
            let victim = cache
                .iter()
                .min_by_key(|(_, e)| e.last_used)
                .map(|(k, _)| *k);
            match victim {
                Some(k) => {
                    cache.remove(&k);
                }
                None => break,
            }
        }
    }

    #[cfg(feature = "vec")]
    /// Наряд №273 (ADR-0135): semantic probe on the exact-hash miss path.
    /// Returns (hit, embedding-computed-for-this-input). The embedding is
    /// reused by the caller to store the new entry after a real LLM call.
    /// No persistence -> loud config error (in-memory vectors are not kept).
    fn llm_semantic_probe(
        &self,
        learnable: &CompiledLearnable,
        input: &str,
    ) -> Result<(Option<Result<Value, String>>, Option<Vec<f32>>), String> {
        let db_path = match self.memory_persist_path.clone() {
            Some(p) => p,
            None => {
                return Err("cache_semantic: true requires persistence - add `memory { persist: ... }`; semantic vectors live in the SQLite table llm_cache_semantic (in-memory vectors are deliberately not kept, ADR-0135)".to_string())
            }
        };

        // Same SSOT embedding as the `embed` builtin (№272) — comparable by definition.
        let query = crate::builtins::vector::embed_text(input)?;

        let conn = rusqlite::Connection::open(&db_path).map_err(|e| {
            format!(
                "cache_semantic: cannot open persist db '{}': {}",
                db_path, e
            )
        })?;
        conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS llm_cache_semantic (
                key INTEGER PRIMARY KEY,
                response TEXT NOT NULL,
                embedding BLOB NOT NULL,
                dim INTEGER NOT NULL,
                created_at INTEGER NOT NULL,
                ttl INTEGER NOT NULL
            );",
        )
        .map_err(|e| format!("cache_semantic: cannot init llm_cache_semantic: {}", e))?;

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let mut stmt = conn
            .prepare("SELECT key, response, embedding, created_at, ttl FROM llm_cache_semantic")
            .map_err(|e| format!("cache_semantic: scan: {}", e))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Vec<u8>>(2)?,
                    r.get::<_, i64>(3)?,
                    r.get::<_, i64>(4)?,
                ))
            })
            .map_err(|e| format!("cache_semantic: scan: {}", e))?;

        let mut best: Option<(f32, String)> = None;
        let mut expired: Vec<i64> = Vec::new();
        for row in rows {
            let (key, response, blob, created_at, ttl) =
                row.map_err(|e| format!("cache_semantic: row: {}", e))?;
            // TTL: same semantics as the exact cache — entry TTL if set,
            // otherwise the pattern default. Expired rows are removed.
            let effective_ttl = if ttl > 0 {
                ttl
            } else {
                learnable.cache_ttl as i64
            };
            if now - created_at > effective_ttl {
                expired.push(key);
                continue;
            }
            let emb: Vec<f32> = blob
                .chunks_exact(4)
                .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
                .collect();
            // cosine_similarity returns 0.0 on dim mismatch — below any sane
            // threshold, so cross-model rows can never hit (the dim gate).
            let sim = crate::embeddings::cosine_similarity(&query, &emb);
            if sim >= learnable.cache_threshold as f32 {
                if best.as_ref().map(|(s, _)| sim > *s).unwrap_or(true) {
                    best = Some((sim, response));
                }
            }
        }
        for key in expired {
            let _ = conn.execute("DELETE FROM llm_cache_semantic WHERE key = ?1", [key]);
        }

        match best {
            Some((_sim, response)) => {
                Ok((Some(self.parse_cached_response(&response)), Some(query)))
            }
            None => Ok((None, Some(query))),
        }
    }

    #[cfg(feature = "vec")]
    /// Наряд №273 (ADR-0135): store response + input embedding after a real
    /// LLM call (INSERT OR REPLACE keyed by the exact-cache key — same
    /// prompt+input rephrased output refreshes the row).
    fn llm_semantic_store(
        &self,
        key: &u64,
        response: &str,
        embedding: &[f32],
        learnable: &CompiledLearnable,
    ) {
        let db_path = match self.memory_persist_path.clone() {
            Some(p) => p,
            None => return,
        };
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let mut blob = Vec::with_capacity(embedding.len() * 4);
        for f in embedding {
            blob.extend_from_slice(&f.to_le_bytes());
        }
        if let Ok(conn) = rusqlite::Connection::open(&db_path) {
            let _ = conn.execute_batch(
                "CREATE TABLE IF NOT EXISTS llm_cache_semantic (
                    key INTEGER PRIMARY KEY,
                    response TEXT NOT NULL,
                    embedding BLOB NOT NULL,
                    dim INTEGER NOT NULL,
                    created_at INTEGER NOT NULL,
                    ttl INTEGER NOT NULL
                );",
            );
            let r = conn.execute(
                "INSERT OR REPLACE INTO llm_cache_semantic (key, response, embedding, dim, created_at, ttl) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
                rusqlite::params![
                    (*key) as i64,
                    response,
                    blob,
                    embedding.len() as i64,
                    now,
                    learnable.cache_ttl as i64
                ],
            );
            let _ = r;
        }
    }

    /// Parse a cached response string (shared by exact and semantic paths).
    fn parse_cached_response(&self, response: &str) -> Result<Value, String> {
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(response) {
            if let Some(obj) = json.as_object() {
                let mut fields = std::collections::HashMap::new();
                for (k, v) in obj {
                    fields.insert(k.clone(), self.json_value_to_value(v));
                }
                return Ok(Value::Struct {
                    type_name: "LlmResponse".to_string(),
                    fields,
                });
            }
        }
        Ok(Value::String(response.to_string()))
    }

    fn compute_cache_key(
        &self,
        prompt: &str,
        input: &str,
        model: Option<&str>,
        learnable: &CompiledLearnable,
    ) -> u64 {
        // №1154 (gh#2449, волна W-E — E3, ADR-0244 §2.2): the
        // CONTENT-ADDRESSED key — hash(prompt + input + model_digest +
        // params + policy_digest). The pure composition lives in
        // llm_local.rs (the pub fn the conformance runner pins too);
        // this site supplies the call's own identity:
        //   - model_digest: the RESOLVED model (the alias env ladder —
        //     `METALOGOS_LLM_MODEL_{alias}` — is applied here, the same
        //     string the call hands the backend), empty when unset;
        //   - params: the per-pattern ceiling override else the effective
        //     block→env→default pair, plus the effective temperature;
        //   - policy_digest: the execution posture (the active sandbox's
        //     name + forbidden set, the conversation binding, the provider
        //     word — the surfaces that change WHAT the answer is without
        //     changing the prompt bytes).
        let model_digest = model.unwrap_or("");
        let (eff_max_tokens, eff_temperature) = llm::effective_llm_params();
        let params = format!(
            "mt={};temp={}",
            learnable.max_tokens.unwrap_or(eff_max_tokens),
            eff_temperature
        );
        let policy_digest = self.cache_policy_binding(learnable);
        crate::llm_local::content_addressed_cache_key(
            prompt,
            input,
            model_digest,
            &params,
            &policy_digest,
        )
    }

    /// №1154: the policy half of the cache key — the execution posture
    /// surfaces that alter the answer WITHOUT altering the prompt bytes.
    /// A sandbox swap, a conversation binding or a provider word change
    /// is a DIFFERENT content address (the stale-foreign-answer trap of
    /// the ADR-0047 key, closed for the posture axis too).
    fn cache_policy_binding(&self, learnable: &CompiledLearnable) -> String {
        let mut parts: Vec<String> = Vec::new();
        if let Some(ref sb) = self.active_sandbox {
            parts.push(format!("sandbox={}:forbidden={:?}", sb.name, sb.forbidden));
        }
        if let Some(ref conv) = learnable.conversation {
            parts.push(format!("conversation={}", conv));
        }
        // The provider word: the same model name served by different
        // providers is a different answer surface (the roster view of
        // №879 — the trace already names it honestly).
        parts.push(format!("provider={}", llm::provider_env_name()));
        parts.join(";")
    }

    /// ADR-0047: Look up a cached response. Checks TTL expiry.
    /// Returns None on miss or expired entry (also removes expired entry).
    fn llm_cache_get(&self, key: &u64, ttl: u64) -> Option<Result<Value, String>> {
        let mut cache = self.llm_cache.lock().ok()?;
        // Copy out what we need, then take mutable access for the LRU bump.
        // (get_mut in one shot: the entry exists, so this cannot miss.)
        let entry = {
            let e = cache.get_mut(key)?;
            // Наряд №273: a hit is a USE — bump the LRU recency stamp.
            e.last_used = Self::next_recency();
            e.clone()
        };

        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        // Check TTL — use the entry's own TTL if set, otherwise use the provided default
        let effective_ttl = if entry.ttl > 0 {
            entry.ttl as i64
        } else {
            ttl as i64
        };
        if now - entry.created_at > effective_ttl {
            cache.remove(key); // expired — evict
            return None;
        }

        Some(self.parse_cached_response(&entry.response))
    }

    /// ADR-0047: Persist a cache entry to SQLite if persist is enabled.
    fn llm_cache_persist(&self, key: &u64, entry: &LlmCacheEntry) {
        if self.memory_persist_path.is_none() {
            return;
        }
        if let Some(ref path) = self.memory_persist_path {
            let db_path = std::path::PathBuf::from(path);
            // №500: the SERVICE persistence layer (the checkpoint
            // journal) — engine storage, not a program-named path.
            #[allow(clippy::disallowed_methods)]
            if let Ok(conn) = rusqlite::Connection::open(&db_path) {
                let _ = conn.execute_batch(
                    "CREATE TABLE IF NOT EXISTS llm_cache (hash INTEGER PRIMARY KEY, response TEXT NOT NULL, created_at INTEGER NOT NULL, ttl INTEGER NOT NULL);"
                );
                let _ = conn.execute(
                    "INSERT OR REPLACE INTO llm_cache (hash, response, created_at, ttl) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![(*key) as i64, &entry.response, entry.created_at, entry.ttl as i64],
                );
            }
        }
    }

    /// Convert serde_json::Value to METALOGOS Value.
    fn json_value_to_value(&self, json: &serde_json::Value) -> Value {
        match json {
            serde_json::Value::String(s) => Value::String(s.clone()),
            serde_json::Value::Number(n) => Value::Float(n.as_f64().unwrap_or(0.0)),
            serde_json::Value::Bool(b) => Value::Bool(*b),
            serde_json::Value::Null => Value::Unit,
            serde_json::Value::Array(arr) => {
                Value::List(arr.iter().map(|v| self.json_value_to_value(v)).collect())
            }
            serde_json::Value::Object(obj) => {
                let mut fields = std::collections::HashMap::new();
                for (k, v) in obj {
                    fields.insert(k.clone(), self.json_value_to_value(v));
                }
                Value::Struct {
                    type_name: "Json".to_string(),
                    fields,
                }
            }
        }
    }

    pub fn get_learnable_patterns(&self) -> &HashMap<String, CompiledLearnable> {
        &self.learnable_patterns
    }

    /// ADR-0055: Public token estimation (static, no interpreter state needed).
    /// Exposed for contract tests.
    pub fn estimate_tokens_static(text: &str) -> usize {
        let total_chars = text.chars().count();
        if total_chars == 0 {
            return 0;
        }
        let cyrillic_count = text
            .chars()
            .filter(|c| *c >= '\u{0400}' && *c <= '\u{04FF}')
            .count();
        let cyrillic_ratio = cyrillic_count as f64 / total_chars as f64;
        let chars_per_token = 4.0 * (1.0 - cyrillic_ratio) + 2.0 * cyrillic_ratio;
        (total_chars as f64 / chars_per_token).ceil() as usize
    }

    // ── inspect() builtin support (ADR-0051) ─────────────────────────────

    /// Record a learnable pattern invocation for stats tracking.
    /// Called by invoke_learnable_with_env() on every invocation.
    fn record_pattern_call(&self, name: &str, cache_hit: bool) {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        if let Ok(mut stats) = self.pattern_stats.lock() {
            let entry = stats
                .entry(name.to_string())
                .or_insert_with(PatternStats::new);
            entry.calls += 1;
            entry.confidence_sum += 1.0; // Default confidence for non-Fluid results
            if cache_hit {
                entry.cache_hits += 1;
            }
            entry.last_call = now;
        }
        // ADR-0052: emit pattern_call event
        let mut data = HashMap::new();
        data.insert("name".to_string(), name.to_string());
        data.insert(
            "cache_hit".to_string(),
            if cache_hit {
                "true".to_string()
            } else {
                "false".to_string()
            },
        );
        self.emit_event("pattern_call", name, data, None);
    }

    /// Invoke the `inspect()` builtin (ADR-0051).
    /// Returns a Struct with pattern metadata: calls, avg_confidence, cache_hits,
    /// cache_misses, last_adapt, last_call, examples_count, is_learnable.
    pub(super) fn invoke_inspect(&self, args: &[Value]) -> Result<Value, String> {
        // №466 group 7: the shared validation (src/runtime_ops.rs); the
        // stats lookup stays the TW lane.
        let pattern_name = crate::runtime_ops::inspect_pattern_name(args)?;

        // Soft-failure: nonexistent pattern → Value::Unit
        let is_learnable = self.learnable_patterns.contains_key(&pattern_name);
        let is_regular = self.pattern_exists(&pattern_name);
        if !is_learnable && !is_regular {
            return Ok(Value::Unit);
        }

        // Look up stats
        let stats = match self.pattern_stats.lock() {
            Ok(stats) => stats
                .get(&pattern_name)
                .cloned()
                .unwrap_or_else(PatternStats::new),
            Err(_) => PatternStats::new(),
        };

        // If the pattern exists in learnable_patterns, get its current few_shot count
        // (which may differ from examples_count if few-shot was added outside adapt)
        let actual_examples = self
            .learnable_patterns
            .get(&pattern_name)
            .map(|lp| lp.few_shot.len() as u64)
            .unwrap_or(stats.examples_count);

        let cache_misses = stats.calls.saturating_sub(stats.cache_hits);

        let mut fields = std::collections::HashMap::new();
        fields.insert("calls".to_string(), Value::Float(stats.calls as f64));
        fields.insert(
            "avg_confidence".to_string(),
            Value::Float(stats.avg_confidence()),
        );
        fields.insert(
            "cache_hits".to_string(),
            Value::Float(stats.cache_hits as f64),
        );
        fields.insert(
            "cache_misses".to_string(),
            Value::Float(cache_misses as f64),
        );
        fields.insert(
            "last_adapt".to_string(),
            Value::Float(stats.last_adapt as f64),
        );
        fields.insert(
            "last_call".to_string(),
            Value::Float(stats.last_call as f64),
        );
        fields.insert(
            "examples_count".to_string(),
            Value::Float(actual_examples as f64),
        );
        fields.insert(
            "is_learnable".to_string(),
            Value::Float(if is_learnable { 1.0 } else { 0.0 }),
        );

        Ok(Value::Struct {
            type_name: "PatternStats".to_string(),
            fields,
        })
    }

    /// Public helper: inspect a pattern by name, returning its stats as a Value.
    /// Returns Value::Unit for nonexistent patterns (soft-failure).
    /// Used by contract tests and may be exposed as a library API in the future.
    pub fn inspect_pattern(&self, name: &str) -> Value {
        self.invoke_inspect(&[Value::String(name.to_string())])
            .unwrap_or(Value::Unit)
    }

    /// Call a user-defined pattern by name with given arguments.
    /// Used by the server scheduler (cron dispatch) and future webhook handlers.
    /// Returns Err if pattern not found or arity mismatch.
    pub fn call_pattern(&self, name: &str, args: &[Value]) -> Result<Value, String> {
        // Check learnable patterns first
        if let Some(learnable) = self.learnable_patterns.get(name).cloned() {
            let collapsed_args = self.collapse_args(&learnable.params, args);
            let learnable_clone = learnable.clone();
            return self.invoke_pattern_with_hooks(name, &collapsed_args, || {
                self.invoke_learnable_with_env(name, &learnable_clone, &collapsed_args)
            });
        }
        // Regular pattern
        let pattern = match self.pattern_lookup(name) {
            Some(p) => p,
            None => return Err(format!("call_pattern: unknown pattern '{}'", name)),
        };
        if args.len() != pattern.params.len() {
            return Err(format!(
                "call_pattern: '{}' expects {} args, got {}",
                name,
                pattern.params.len(),
                args.len()
            ));
        }
        let mut local_env = self.bind_and_collapse(&pattern.params, args)?;
        self.invoke_pattern_with_hooks(name, args, || {
            self.eval_statements(&pattern.body, &mut local_env)
        })
    }

    /// №375: the pattern's REAL answer path for the mutate battery — the same
    /// effective-prompt + LLM-backend call a learnable invocation would make
    /// (minus the few-shot exact-match shortcut, which by construction cannot
    /// fire on held-out tasks: their inputs are not the mutation's examples).
    pub(crate) fn call_llm_for_battery(
        &self,
        pattern_name: &str,
        input: &str,
    ) -> Result<String, String> {
        let learnable = self
            .learnable_patterns
            .get(pattern_name)
            .ok_or_else(|| format!("battery: learnable pattern '{}' not found", pattern_name))?;
        let args = vec![Value::String(input.to_string())];
        let effective_prompt = self.build_effective_prompt(learnable, &args);
        let t0 = std::time::Instant::now();
        let backend = llm::create_llm_backend();
        let result = backend.call(&effective_prompt, input);
        crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
            provider_name: Some(llm::provider_env_name()),
            model: None,
            input_tokens: None,
            output_tokens: None,
            latency_ms: t0.elapsed().as_millis() as u64,
            status: if result.is_ok() { "ok" } else { "error" },
            cache: "miss",
            provider_alias: None,
            finish_reason: None,
        });
        result
    }
}

// ── №375 (ADR-0112 addendum): real golden-task battery for mutate ────────
//
// The keep/rollback decision of `mutate` (few-shot mutation) used a mock
// accuracy of 0.95 — a self-modifying system deciding keep/rollback by a
// constant (external audit 2026-09-15, P0). This module implements the REAL
// measurement:
//
//   * battery — golden tasks (input, expected): the eval-block datasets
//     registered for the pattern (ADR-0050) + the pattern's pre-mutation
//     few-shot (its established Q→A behavior);
//   * held-out split — battery tasks whose inputs are NOT the mutation's own
//     new examples (the build set) — accuracy is never measured on the tasks
//     the mutation was built from;
//   * deterministic seeds — the held-out tasks are measured in a seeded
//     FNV-1a order (fixed constant below), so the same battery + the same
//     mutation always produce the same measurement across runs;
//   * the answer for a held-out task is the pattern's REAL answer path (the
//     LLM backend); a backend error counts as incorrect — a mutation that
//     cannot be evaluated does not count as correct.
//
// Mock mode (METALOGOS_MOCK_LLM — explicit-only since №454, the default is
// the real fail-loud backend) keeps the 0.95 stub, loudly documented in ADR-0112.

/// Minimum golden-task battery size for a trustworthy measurement. Below
/// this the mutate log carries a loud BELOW MINIMUM warning (the measurement
/// still runs — honesty over comfort).
pub(crate) const MIN_BATTERY_TASKS: usize = 20;

/// Deterministic split/measure seed (the golden-ratio constant; the same
/// value seeds `seed_to_state` in the PRNG — one convention).
const BATTERY_SPLIT_SEED: u64 = 0x9E37_79B9_7F4A_7C15;

fn battery_hash(input: &str) -> u64 {
    let mut h = BATTERY_SPLIT_SEED;
    for b in input.as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    }
    h
}

/// The measurement report appended (loudly) to the mutate log in real mode.
#[derive(Debug, Clone)]
pub(crate) struct BatteryReport {
    pub accuracy: f64,
    pub battery_size: usize,
    pub held_out: usize,
    pub correct: usize,
    pub below_minimum: bool,
    /// №826 (ADR-0216): the held-out (expected, actual) pairs in the
    /// measured order — the label surface the №826 gate metrics and the
    /// majority baseline read. `None` actual = the backend errored (the
    /// task was not answered — it counts as incorrect everywhere).
    pub held_pairs: Vec<(String, Option<String>)>,
}

/// Measure the mutated pattern's accuracy on the held-out golden tasks.
///
/// `answer` is the pattern's real answer path (LLM backend call). A backend
/// error counts as incorrect. No held-out tasks at all → accuracy 0.0: a
/// self-modifying system does not keep changes it cannot evaluate.
pub(crate) fn measure_battery_accuracy(
    battery: &[(String, String)],
    build_inputs: &std::collections::HashSet<String>,
    mut answer: impl FnMut(&str) -> Result<String, String>,
) -> BatteryReport {
    let battery_size = battery.len();
    let mut held: Vec<&(String, String)> = battery
        .iter()
        .filter(|(input, _)| !build_inputs.contains(input))
        .collect();
    held.sort_by_key(|(input, _)| battery_hash(input));
    let mut seen = std::collections::HashSet::new();
    held.retain(|(input, _)| seen.insert(input.clone()));

    let held_out = held.len();
    let mut correct = 0usize;
    // №826 (ADR-0216): the (expected, actual) pairs feed the named gate
    // metrics; a backend error stays `None` — unanswered, incorrect.
    let mut held_pairs: Vec<(String, Option<String>)> = Vec::with_capacity(held_out);
    for (input, expected) in &held {
        match answer(input) {
            Ok(actual) => {
                if actual.trim() == expected.trim() {
                    correct += 1;
                    // №1127 (issue #2339, plan RSI §5): the golden-task
                    // battery verification surface — a CORRECT answer
                    // stamps the verified trajectory (input, actual) into
                    // the governor's digest-only ledger; the
                    // unverified-training guard reads the stamps back.
                    crate::governor::mark_verified(input);
                    crate::governor::mark_verified(&actual);
                }
                held_pairs.push((expected.clone(), Some(actual)));
            }
            Err(_) => {
                // Backend error = the task was not answered = incorrect.
                held_pairs.push((expected.clone(), None));
            }
        }
    }
    let accuracy = if held_out > 0 {
        correct as f64 / held_out as f64
    } else {
        0.0
    };
    BatteryReport {
        accuracy,
        battery_size,
        held_out,
        correct,
        below_minimum: battery_size < MIN_BATTERY_TASKS,
        held_pairs,
    }
}

/// №826 (ADR-0216): the gate metric surface — the metric's own value AND
/// its majority baseline over the SAME held-out evidence.
///
/// The held-out pairs are converted to the shared class space (sorted
/// distinct trimmed labels; an errored answer is the residual
/// `<no-answer>` class — unanswered tasks ARE failures for every
/// metric), and every metric — including `accuracy` — routes through the
/// ONE registry compute (argmax over one-hot rows recovers the class).
/// The baseline is the same metric evaluated on the always-majority
/// predictor (ties → the smallest label — deterministic), the №485
/// pattern brought to the mutate gate.
///
/// `held_out == 0` → `Err`: no held-out evidence → no baseline → a
/// gating rule without a baseline is a LOUD refusal, never a keep.
pub(crate) fn gate_metric_value(
    report: &BatteryReport,
    metric_name: &str,
) -> Result<(f64, f64), String> {
    let spec = crate::nn::find_metric(metric_name).ok_or_else(|| {
        format!(
            "mutate: unknown metric '{}'. Registered metrics: {}",
            metric_name,
            crate::nn::metric_names().join(", ")
        )
    })?;
    if report.held_out == 0 {
        return Err(format!(
            "mutate: rollback gate '{}' has no majority baseline — no held-out evidence (battery {} tasks, all covered by the mutation's own inputs); a gating metric without a baseline is refused, not kept",
            metric_name, report.battery_size
        ));
    }
    // Label space: sorted distinct trimmed truths + answered actuals; the
    // residual `<no-answer>` class only when some task went unanswered.
    let no_answer = "<no-answer>";
    let mut labels: Vec<String> = Vec::new();
    let push_label = |labels: &mut Vec<String>, l: &str| {
        if !labels.iter().any(|x| x == l) {
            labels.push(l.to_string());
        }
    };
    for (expected, actual) in &report.held_pairs {
        push_label(&mut labels, expected.trim());
        if let Some(a) = actual {
            push_label(&mut labels, a.trim());
        }
    }
    if report.held_pairs.iter().any(|(_, a)| a.is_none()) {
        push_label(&mut labels, no_answer);
    }
    labels.sort();
    let class_of = |l: &str| labels.iter().position(|x| x == l).unwrap_or(0);
    let n_classes = labels.len();
    let truth: Vec<usize> = report
        .held_pairs
        .iter()
        .map(|(e, _)| class_of(e.trim()))
        .collect();
    let pred: Vec<usize> = report
        .held_pairs
        .iter()
        .map(|(_, a)| match a {
            Some(x) => class_of(x.trim()),
            None => class_of(no_answer),
        })
        .collect();
    // ONE scoring body: the registry compute over one-hot rows (the argmax
    // recovers the class — identical math for every registered metric).
    let one_hot = |c: usize| {
        let mut v = vec![0.0; n_classes];
        v[c] = 1.0;
        v
    };
    let preds: Vec<Vec<f64>> = pred.iter().map(|&c| one_hot(c)).collect();
    let value = (spec.compute)(&preds, &truth);
    // The majority baseline: the most frequent TRUTH class (ties → the
    // smallest label — the sorted order), predicted everywhere.
    let mut counts = vec![0usize; n_classes];
    for &t in &truth {
        counts[t] += 1;
    }
    let mut majority = 0usize;
    let mut best = 0usize;
    for (i, &c) in counts.iter().enumerate() {
        if c > best {
            best = c;
            majority = i;
        }
    }
    let baseline_preds: Vec<Vec<f64>> = truth.iter().map(|_| one_hot(majority)).collect();
    let baseline = (spec.compute)(&baseline_preds, &truth);
    Ok((value, baseline))
}

/// №826 (ADR-0216): the ONE mutate-verdict message builder for both lanes
/// (TW `interpreter::hooks` and VM) — byte parity is a pinned contract
/// (`tests/naryad_826_metric_registry.rs` contract 6).
///
/// Shape: `[MUTATE] {pattern}: {metric}={value}, kept|rolled back ...`
/// — for the default `accuracy` metric the string is byte-identical to
/// the pre-№826 formats (the №375 mock pins). The majority baseline
/// segment appears ONLY on a real gated decision (a real battery, a
/// rollback condition present) — the mock stub mode carries no baseline
/// (the mechanism exercise, ADR-0112/№375), and a mutation with no
/// rollback condition does not gate at all.
pub(crate) fn mutate_gate_message(
    pattern: &str,
    metric: &str,
    value: f64,
    kept: bool,
    threshold: f64,
    baseline: Option<f64>,
    battery_note: &str,
) -> String {
    let verdict = if kept {
        format!("kept (>= {:.1})", threshold)
    } else {
        format!("rolled back (below {:.1})", threshold)
    };
    let baseline_segment = baseline
        .map(|b| format!(" (majority baseline {}={:.3})", metric, b))
        .unwrap_or_default();
    format!(
        "[MUTATE] {}: {}={}, {}{}{}",
        pattern, metric, value, verdict, baseline_segment, battery_note
    )
}

// ── №489: the distill training core, shared by the synchronous seam
// (try_train_distilled_model, the unit-test surface) and the background
// thread (spawn_distill_training). Pure with respect to the interpreter:
// takes the registry handle, the resolved model id, and a training
// snapshot; returns the verdict + the audit lines. NO interpreter state
// is touched here — the thread cannot reach it.

/// The background trainer's verdict.
pub struct DistillTrainOutcome {
    pub pattern_name: String,
    pub switched: bool,
    /// №530: the holdout GATE rejected the trained snapshot (data drift /
    /// degradation signal). On a DISTILLED pattern this is the loud
    /// TEACHING revert trigger; infra errors keep this false (the old
    /// weights still serve).
    pub gate_rejected: bool,
    pub error: Option<String>,
    pub audit_lines: Vec<String>,
}

/// The early-return constructor of the outcome (the terminal paths of
/// `run_distill_training`).
fn fail(
    pattern_name: &str,
    switched: bool,
    error: Option<String>,
    audit_lines: Vec<String>,
) -> DistillTrainOutcome {
    DistillTrainOutcome {
        pattern_name: pattern_name.to_string(),
        switched,
        gate_rejected: false,
        error,
        audit_lines,
    }
}

/// №975: the env-resolving form of the `DISTILL_TEACHER_UNLICENSED`
/// gate — the form the runtime boundaries call (the TW distill trigger,
/// the VM trigger, the hub worker — one rule, three sites, the №973
/// sink-parity form). The pure rule SSOT is
/// `backends::distill_teacher_gate_for` (a leaf module — edges INTO it
/// never drift the C4 inventory); the teacher resolution rides this
/// module's existing llm edge (`crate::llm::current_teacher_backend` —
/// the same predicates `create_llm_backend()` consults). This fn lives
/// HERE, next to the distill training core it guards: the hub may not
/// gain a new intra-cycle llm edge (the C4 ratchet, FROZEN_SCCS), and
/// every caller already reaches the interpreter module.
pub fn distill_teacher_gate() -> Result<&'static crate::backends::TeacherEntry, String> {
    crate::backends::distill_teacher_gate_for(crate::llm::current_teacher_backend())
}

/// №534 (issue #843; the audit 30.09, Д-3): the PURE training core — the
/// ONE canonical copy of the distill train-and-gate sequence (the closed
/// label-set mapping, the №456 holdout gate, the 30-epoch run, the №485
/// majority-baseline gate, the NaN guard). The caller owns the model
/// snapshot: the core trains it IN PLACE and hands back the verdict; the
/// caller alone decides whether the trained snapshot reaches a registry
/// (`run_distill_training`: the short locked write with the slot-changed
/// guard; the VM lane: the direct post-gate swap). NO registry access
/// here — a refused or failed gate can never clobber live weights (the
/// №530 discipline, now SHARED by both backends instead of living only
/// on the TW path; the pre-№534 VM inline copy trained the live model in
/// place and only then decided — see the VM wrapper).
pub(crate) fn train_distill_snapshot(
    model_snapshot: &mut crate::nn::ReflexModel,
    pattern_name: &str,
    min_accuracy: f64,
    margin: f64,
    examples: &[(String, String)],
) -> DistillTrainOutcome {
    let mut audit_lines: Vec<String> = Vec::new();
    let input_size = model_snapshot.input_size;
    let mut inputs: Vec<Vec<f64>> = Vec::with_capacity(examples.len());
    let mut targets: Vec<usize> = Vec::with_capacity(examples.len());
    for (input_str, output_str) in examples {
        // Find label index. If output doesn't match any label, skip this example
        // (the LLM returned something outside the closed label set — safe to ignore).
        let target_idx = match model_snapshot.labels.iter().position(|l| l == output_str) {
            Some(idx) => idx,
            None => continue, // skip — ADR-0117 closed-label enforcement
        };
        // №504: the hashed TF-IDF feature extractor (the ONE canonical
        // copy in distill_hub → embeddings::hashed_tfidf_vector; the
        // former byte-position simple_embedding is GONE — features and
        // weights are signature-bound, see persist.rs).
        let embedding = crate::distill_hub::distill_features(input_str, input_size);
        inputs.push(embedding);
        targets.push(target_idx);
    }

    if inputs.is_empty() {
        // No valid examples yet — can't train.
        return fail(pattern_name, false, None, audit_lines);
    }

    // №456: the holdout gate. Dense::train splits 80/20 deterministically
    // (№179) — a holdout smaller than MIN_HOLDOUT cannot support a
    // meaningful accuracy read, so the switch is refused outright
    // (stay TEACHING; the retry cadence still applies).
    let valid_n = inputs.len();
    let holdout_n = valid_n - (valid_n * 4) / 5;
    if holdout_n < MIN_HOLDOUT {
        audit_lines.push(format!(
            "[AUDIT] distill.rejected: {} holdout too small ({} < {}) — staying TEACHING",
            pattern_name, holdout_n, MIN_HOLDOUT
        ));
        return fail(pattern_name, false, None, audit_lines);
    }

    // Train. Safe degradation: training error → refused, stay TEACHING.
    // №530: the 30-epoch run happens on the SNAPSHOT the caller passed —
    // never on live weights (the registry lock discipline lives with the
    // caller, which holds no lock across this call either).
    let trained = model_snapshot
        .train(&inputs, &targets, 30, 0.1)
        .map_err(|e| format!("distill: training failed: {}", e));
    let (loss, holdout_acc) = match trained {
        Ok(v) => v,
        Err(e) => return fail(pattern_name, false, Some(e), audit_lines),
    };
    if !loss.is_finite() {
        return fail(pattern_name, false, None, audit_lines);
    }
    // №485: the MAJORITY BASELINE — the accuracy a model gets by always
    // predicting the most-frequent class. On a skewed dataset the
    // degenerate model clears the raw min_accuracy gate without learning
    // anything; the stratified holdout preserves the class distribution,
    // so the full-dataset majority share is the sound baseline estimate.
    // THE CHOICE (fixed by №485): baseline + margin, not balanced
    // accuracy — the degenerate model CANNOT clear baseline + margin.
    let mut class_counts: std::collections::HashMap<usize, usize> =
        std::collections::HashMap::new();
    for &t in &targets {
        *class_counts.entry(t).or_insert(0) += 1;
    }
    let majority_baseline = class_counts
        .values()
        .copied()
        .max()
        .map(|c| c as f64 / targets.len() as f64)
        .unwrap_or(0.0);
    // №485: the gate. The explicit NaN guard keeps the NaN-rejecting
    // truth table of `!(acc >= t)` in a lint-clean form. The single-class
    // carve-out (№485): one class carries no confusion risk — the raw
    // min_accuracy gate applies unchanged (the №456 posture).
    let threshold = if class_counts.len() < 2 {
        min_accuracy
    } else {
        f64::max(min_accuracy, majority_baseline + margin)
    };
    if holdout_acc < threshold || holdout_acc.is_nan() {
        audit_lines.push(format!(
            "[AUDIT] distill.rejected: {} holdout_accuracy={:.3} < threshold={:.3} (min_accuracy={:.2}, majority_baseline={:.3}, margin={:.2}) — staying TEACHING",
            pattern_name, holdout_acc, threshold, min_accuracy, majority_baseline, margin
        ));
        // №530: gate_rejected = the degradation signal. On a DISTILLED
        // pattern (the retrain case) the hub reverts it to TEACHING
        // loudly; on TEACHING this is the usual stay-put. In BOTH cases
        // the snapshot is DISCARDED — the live weights are untouched by
        // a failed-gate run (the pre-№530 behavior mutated them in place
        // even when the gate then refused the switch).
        let mut outcome = fail(pattern_name, false, None, audit_lines);
        outcome.gate_rejected = true;
        return outcome;
    }
    DistillTrainOutcome {
        pattern_name: pattern_name.to_string(),
        switched: true,
        gate_rejected: false,
        error: None,
        audit_lines,
    }
}

pub(crate) fn run_distill_training(
    registry: &std::sync::Arc<std::sync::Mutex<crate::nn::ReflexRegistry>>,
    model_id: crate::nn::ReflexId,
    pattern_name: &str,
    distill: &crate::interpreter::types::DistillConfig,
    examples: &[(String, String)],
) -> DistillTrainOutcome {
    // №534: never mutated here anymore — the gate sequence moved into
    // `train_distill_snapshot`; this vec only rides the early fail paths.
    let audit_lines: Vec<String> = Vec::new();

    // №530 (issue #839): the WEIGHTS SNAPSHOT — taken under the SAME
    // short metadata lock as (input_size, labels), BEFORE any training
    // work. The 30-epoch run below trains THIS COPY with no registry
    // lock held: a serve request answering during training never waits
    // for an epoch loop. The trained copy is swapped back atomically
    // AFTER the holdout gate passes (one short locked write).
    let model_snapshot: Option<crate::nn::ReflexModel>;
    {
        let reg = registry
            .lock()
            .map_err(|e| format!("reflex registry poisoned: {}", e));
        let reg = match reg {
            Ok(r) => r,
            Err(e) => return fail(pattern_name, false, Some(e), audit_lines),
        };
        let model_kind = match reg.get(model_id) {
            Some(m) => m,
            None => {
                return fail(
                    pattern_name,
                    false,
                    Some(format!(
                        "distill: model handle {:?} not in registry",
                        model_id
                    )),
                    audit_lines,
                )
            }
        };
        match model_kind {
            crate::nn::ModelKind::Dense(m) => {
                // №534: the input_size/labels reads moved INTO the core
                // (it reads them off the snapshot) — the metadata lock
                // now guards only the snapshot_clone.
                match m.snapshot_clone() {
                    Ok(s) => model_snapshot = Some(s),
                    Err(e) => return fail(pattern_name, false, Some(e), audit_lines),
                }
            }
            #[cfg(feature = "candle")]
            crate::nn::ModelKind::Sequence(_) => return fail(
                pattern_name,
                false,
                Some(
                    "distill: sequence models (reflex_seq) do not yet support distill training. \
                         Distill currently works only with Dense models (reflex)."
                        .to_string(),
                ),
                audit_lines,
            ),
            #[cfg(feature = "candle")]
            crate::nn::ModelKind::Gen(_) => {
                return fail(
                    pattern_name,
                    false,
                    Some(
                        "distill: gen models (reflex_gen) do not support distill training. \
                             Distill works only with Dense models (reflex)."
                            .to_string(),
                    ),
                    audit_lines,
                )
            }
        }
    }
    let mut trained_snapshot = match model_snapshot {
        Some(s) => s,
        None => return fail(pattern_name, false, None, audit_lines),
    };
    // №534: the whole train-and-gate sequence used to live here twice —
    // this TW copy and the VM's inline copy (the three mirror marks of
    // the №502 baseline). The ONE canonical copy is now
    // `train_distill_snapshot` above; this function keeps only the
    // registry choreography: snapshot out (short lock) → core → swap in
    // (short lock, the slot-changed guard).
    let outcome = train_distill_snapshot(
        &mut trained_snapshot,
        pattern_name,
        distill.min_accuracy,
        distill.margin,
        examples,
    );
    if !outcome.switched {
        return outcome;
    }
    let audit_lines = outcome.audit_lines;
    // Holdout-validated — the verdict SWITCHES the pattern to DISTILLED
    // (the drain applies the flip; the fallback_if threshold still guards
    // individual predictions at run time). №530: the trained SNAPSHOT is
    // swapped in ATOMICALLY — one short locked write; a concurrent
    // redeclaration of the reflex (the model slot replaced under us) is
    // refused loudly instead of clobbering it.
    {
        let mut reg = match registry.lock() {
            Ok(r) => r,
            Err(e) => {
                return fail(
                    pattern_name,
                    false,
                    Some(format!("reflex registry poisoned: {}", e)),
                    audit_lines,
                )
            }
        };
        let slot_changed = match reg.get(model_id) {
            Some(crate::nn::ModelKind::Dense(m)) => {
                m.input_size != trained_snapshot.input_size || m.labels != trained_snapshot.labels
            }
            _ => true,
        };
        if slot_changed {
            return fail(
                pattern_name,
                false,
                Some(
                    "distill: the model slot changed during training (redeclared reflex?) — the trained snapshot is discarded, nothing is clobbered".to_string(),
                ),
                audit_lines,
            );
        }
        if let Some(crate::nn::ModelKind::Dense(slot)) = reg.get_mut(model_id) {
            *slot = trained_snapshot;
        }
    }
    DistillTrainOutcome {
        pattern_name: pattern_name.to_string(),
        switched: true,
        gate_rejected: false,
        error: None,
        audit_lines,
    }
}

// ── №456 (gh#675): distill holdout-validation unit tests ───────────────
// The switch contract lives in try_train_distilled_model (holdout size,
// holdout accuracy ≥ min_accuracy) and try_distilled_call (NaN fail-closed,
// the 0.7 default fallback barrier). These tests drive the internals
// directly — under MockLlm the recorded labels are stubs, so the switch
// path is unreachable through programs; the unit seam is the honest way.

#[cfg(test)]
mod n456_distill_holdout_tests {
    use super::*;
    use crate::nn::dense::Dense;

    fn make_interp_with_head(labels: Vec<String>, seed: u64) -> Interpreter {
        make_interp_with_head_dim(labels, seed, 4)
    }

    /// №504: the dim-parameterized fixture — the hashed TF-IDF extractor
    /// needs enough buckets for token-level vocabularies (dim 4 smashes
    /// every distinct token into the same four cells; real models declare
    /// realistic dims). The gate under test is unchanged.
    fn make_interp_with_head_dim(labels: Vec<String>, seed: u64, dim: usize) -> Interpreter {
        let mut interp = Interpreter::new();
        let dense = Dense::new(dim, labels.len(), crate::nn::ActivationKind::Softmax, seed);
        let model = crate::nn::ReflexModel {
            name: "TestHead".to_string(),
            layers: vec![Box::new(dense)],
            seed,
            last_metric: None,
            input_size: dim,
            labels,
            feature_signature: crate::embeddings::DISTILL_FEATURE_SIGNATURE.to_string(),
        };
        let id = {
            let mut reg = interp
                .reflex_registry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            reg.register(model)
        };
        interp.reflex_names.insert("TestHead".to_string(), id);
        interp
    }

    fn distill_config(min_accuracy: f64) -> DistillConfig {
        DistillConfig {
            reflex_name: "TestHead".to_string(),
            distill_after: 1,
            fallback_if: None,
            min_accuracy,
            margin: 0.05,
            mode: DistillMode::Teaching,
        }
    }

    fn examples_consistent(n: usize) -> Vec<(String, String)> {
        (0..n)
            .map(|i| (format!("k{}", i), "yes".to_string()))
            .collect()
    }

    /// Deterministically noisy labels: the model cannot reach 0.85 holdout
    /// accuracy on a patternless alternating set.
    fn examples_noisy(n: usize) -> Vec<(String, String)> {
        (0..n)
            .map(|i| {
                let label = if (i * 7 + 3) % 2 == 0 { "yes" } else { "no" };
                (format!("k{}", i), label.to_string())
            })
            .collect()
    }

    #[test]
    fn n456_holdout_too_small_is_rejected() {
        let mut interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.85);
        // 10 valid examples → holdout = 2 < MIN_HOLDOUT(4) → refuse.
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples_consistent(10))
            .expect("train must not error");
        assert!(
            !result,
            "holdout < MIN_HOLDOUT must NOT switch to DISTILLED"
        );
        let audit = interp.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("holdout too small"),
            "the holdout rejection must be loud: {}",
            audit
        );
    }

    /// №485 reproduction (the audit 26.09 §3.8): the DEGENERATE 90%-skew
    /// dataset. The inputs are IDENTICAL strings, so no model can beat the
    /// class prior — the holdout accuracy equals the holdout majority
    /// share (0.9), which CLEARED the raw 0.85 gate without learning
    /// anything. Under the baseline+margin gate the same model stays
    /// TEACHING, and the audit event names the baseline.
    #[test]
    fn n485_degenerate_majority_model_stays_teaching() {
        let mut interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.85);
        let examples: Vec<(String, String)> = (0..50)
            .map(|i| {
                let label = if i < 45 { "yes" } else { "no" };
                ("same".to_string(), label.to_string())
            })
            .collect();
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples)
            .expect("train must not error");
        assert!(
            !result,
            "the degenerate most-frequent-class model must NOT switch to DISTILLED"
        );
        let audit = interp.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("majority_baseline=0.900"),
            "the rejection must carry the baseline: {}",
            audit
        );
        assert!(
            audit.contains("threshold=0.950"),
            "the threshold must be baseline(0.900) + margin(0.05) = 0.950: {}",
            audit
        );
    }

    /// №485: a genuinely LEARNABLE two-class dataset still switches — the
    /// margin gate must not turn every multi-class distill down.
    #[test]
    fn n485_separable_two_class_still_switches() {
        let mut interp = make_interp_with_head_dim(vec!["yes".into(), "no".into()], 42, 64);
        // min_accuracy 0.65: the point of the test is that the margin does
        // NOT veto genuine learning (holdout >= max(0.65, 0.50 + 0.05)),
        // while the degenerate prior model (0.90 raw, 0.90 = baseline)
        // cannot clear ITS gate.
        let cfg = distill_config(0.65);
        // №504: the fixture re-derived for the hashed TF-IDF extractor.
        // The old corpus ("aa{i}" vs "zz{i}") keyed on the byte-position
        // extractor's first-character bucket — under the token-level
        // extractor every "aa{i}" is a DISTINCT token with a random
        // bucket, which is not a semantic structure at all. The new
        // corpus is separable the way REAL text is: each class carries
        // its own vocabulary (confirm/approve/... vs deny/cancel/...)
        // plus one shared neutral token; distinct tokens hash to distinct
        // buckets (dim 64), so the classes are linearly separable and a
        // trained model clears the gate. THE GATE CONTRACT IS UNCHANGED.
        let examples: Vec<(String, String)> = (0..50)
            .map(|i| {
                let label = if i % 2 == 0 { "yes" } else { "no" };
                let text = if i % 2 == 0 {
                    format!("confirm approve proceed valid request {}", i)
                } else {
                    format!("deny cancel reject refuse block request {}", i)
                };
                (text, label.to_string())
            })
            .collect();
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples)
            .expect("train must not error");
        let audit = interp.take_audit_log().join("\n");
        assert!(
            result,
            "a separable two-class dataset must still switch to DISTILLED; audit: {}",
            audit
        );
    }

    #[test]
    fn n456_noisy_labels_stay_teaching() {
        let mut interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.85);
        // 24 examples, alternating noise → holdout accuracy well below 0.85.
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples_noisy(24))
            .expect("train must not error");
        assert!(!result, "noisy labels must NOT switch to DISTILLED");
        let audit = interp.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("holdout_accuracy"),
            "the accuracy rejection must be loud: {}",
            audit
        );
    }

    #[test]
    fn n456_min_accuracy_overridable_never_reaches() {
        let interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        // An impossible bar: even a perfect holdout (1.0) is below 1.01.
        let cfg = distill_config(1.01);
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples_consistent(24))
            .expect("train must not error");
        assert!(!result, "min_accuracy 1.01 must never switch");
    }

    #[test]
    fn n456_consistent_labels_pass_the_gate() {
        let interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.85);
        // 24 one-class examples → holdout 4, holdout accuracy 1.0 ≥ 0.85.
        let result = interp
            .try_train_distilled_model("P", &cfg, &examples_consistent(24))
            .expect("train must not error");
        assert!(result, "consistent labels must pass the holdout gate");
    }

    #[test]
    fn n456_nan_confidence_falls_back_to_llm() {
        let interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        // Poison the trained head with a NaN weight — a corrupted model.
        {
            let mut reg = interp
                .reflex_registry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(crate::nn::ModelKind::Dense(m)) = reg.get_mut(crate::nn::ReflexId(0)) {
                m.layers[0]
                    .as_any_mut()
                    .downcast_mut::<Dense>()
                    .expect("dense layer")
                    .weights[0][0] = f64::NAN;
            }
        }
        interp
            .distill_states
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                "P".to_string(),
                DistillRuntimeState {
                    mode: DistillMode::Distilled,
                    examples: Vec::new(),
                    last_train_attempt: 0,
                },
            );
        // `confidence > 0.7` is FALSE for NaN (old code answered the label
        // confidently here) — the ONLY path to Ok(None) is the finite guard.
        let cfg = DistillConfig {
            reflex_name: "TestHead".to_string(),
            distill_after: 1,
            fallback_if: Some((crate::ast::CompareOp::Gt, 0.7)),
            min_accuracy: 0.85,
            margin: 0.05,
            mode: DistillMode::Distilled,
        };
        let result = interp
            .try_distilled_call("P", &cfg, "anything")
            .expect("the distilled call must degrade, not error");
        assert!(
            result.is_none(),
            "NaN confidence must fall back to the LLM, got {:?}",
            result
        );
    }

    #[test]
    fn n456_finite_confident_model_still_answers() {
        let interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        // Saturate the first logit → softmax ~1.0 (finite and confident).
        {
            let mut reg = interp
                .reflex_registry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            if let Some(crate::nn::ModelKind::Dense(m)) = reg.get_mut(crate::nn::ReflexId(0)) {
                let dense = m.layers[0]
                    .as_any_mut()
                    .downcast_mut::<Dense>()
                    .expect("dense layer");
                dense.weights[0].fill(100.0);
                dense.weights[1].fill(-100.0);
                dense.bias[0] = 50.0;
                dense.bias[1] = -50.0;
            }
        }
        interp
            .distill_states
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                "P".to_string(),
                DistillRuntimeState {
                    mode: DistillMode::Distilled,
                    examples: Vec::new(),
                    last_train_attempt: 0,
                },
            );
        // The default barrier (confidence < 0.7) must NOT fire on ~1.0
        // confidence: the distilled answer is the label.
        let cfg = DistillConfig {
            reflex_name: "TestHead".to_string(),
            distill_after: 1,
            fallback_if: None,
            min_accuracy: 0.85,
            margin: 0.05,
            mode: DistillMode::Distilled,
        };
        let result = interp
            .try_distilled_call("P", &cfg, "anything")
            .expect("the distilled call must not error");
        assert!(
            matches!(result, Some(Value::String(ref s)) if s == "yes"),
            "a finite, confident distilled model must answer its label, got {:?}",
            result
        );
    }
}

// ── №489 (gh#737): the background distill training — the tests ─────
// The audit 25.09 §3.11 finding: training happened INLINE under the
// registry mutex, so the triggering call ate the whole 30-epoch run.
// These tests pin the new contract: the attempt call returns BEFORE the
// training finishes; a second attempt never spawns a second trainer;
// the verdict lands through the mailbox on a later call (loud audit).

#[cfg(test)]
mod n489_background_training_tests {
    use super::*;
    use crate::nn::dense::Dense;

    fn make_interp_with_head(labels: Vec<String>, seed: u64) -> Interpreter {
        make_interp_with_head_dim(labels, seed, 4)
    }

    /// №504: the dim-parameterized fixture — the hashed TF-IDF extractor
    /// needs enough buckets for token-level vocabularies (dim 4 smashes
    /// every distinct token into the same four cells; real models declare
    /// realistic dims). The gate under test is unchanged.
    fn make_interp_with_head_dim(labels: Vec<String>, seed: u64, dim: usize) -> Interpreter {
        let mut interp = Interpreter::new();
        let dense = Dense::new(dim, labels.len(), crate::nn::ActivationKind::Softmax, seed);
        let model = crate::nn::ReflexModel {
            name: "TestHead".to_string(),
            layers: vec![Box::new(dense)],
            seed,
            last_metric: None,
            input_size: dim,
            labels,
            feature_signature: crate::embeddings::DISTILL_FEATURE_SIGNATURE.to_string(),
        };
        let id = {
            let mut reg = interp
                .reflex_registry
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            reg.register(model)
        };
        interp.reflex_names.insert("TestHead".to_string(), id);
        interp
    }

    fn distill_config(min_accuracy: f64) -> DistillConfig {
        DistillConfig {
            reflex_name: "TestHead".to_string(),
            distill_after: 1,
            fallback_if: None,
            min_accuracy,
            margin: 0.05,
            mode: DistillMode::Teaching,
        }
    }

    #[test]
    #[serial_test::serial]
    fn n489_attempt_returns_before_training_finishes() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.60);
        // 50 000 examples: the 30-epoch run is FAR from instantaneous —
        // the old inline path would have blocked this call for the whole
        // run. The new path must return while the trainer still runs.
        let big: Vec<(String, String)> = (0..50_000)
            .map(|i| (format!("k{}", i), "yes".to_string()))
            .collect();
        {
            let mut states = interp
                .distill_states
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            states.insert(
                "P".to_string(),
                DistillRuntimeState {
                    mode: DistillMode::Teaching,
                    examples: big,
                    last_train_attempt: 0,
                },
            );
        }
        let started = std::time::Instant::now();
        let result = interp
            .try_distilled_call("P", &cfg, "k1")
            .expect("the attempt must not error");
        let elapsed = started.elapsed();
        assert!(
            result.is_none(),
            "TEACHING on the attempt call — the verdict has not landed yet: {:?}",
            result
        );
        assert!(
            elapsed < std::time::Duration::from_millis(250),
            "the call must NOT wait for the training run (took {:?})",
            elapsed
        );
        {
            let states = interp
                .distill_states
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            assert_eq!(
                states.get("P").map(|s| s.mode),
                Some(DistillMode::Teaching),
                "the mode flips only when the verdict lands"
            );
        }
        // One attempt → exactly one trainer started (the in-flight mark +
        // the cadence keep the second call from spawning another).
        let _ = interp
            .try_distilled_call("P", &cfg, "k2")
            .expect("the second attempt must not error");
        // The verdict lands on a later call: bounded drain (no unbounded
        // waits in tests).
        let mut switched = false;
        for _ in 0..2000 {
            interp.drain_distill_results();
            {
                let states = interp
                    .distill_states
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if states
                    .get("P")
                    .map(|s| s.mode == DistillMode::Distilled)
                    .unwrap_or(false)
                {
                    switched = true;
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            switched,
            "the background verdict must land within the bounded wait"
        );
        let audit = interp.take_audit_log().join("\n");
        assert_eq!(
            audit.matches("distill.training-started").count(),
            1,
            "exactly one trainer for the pattern: {}",
            audit
        );
        assert!(
            audit.contains("distill.training-finished") && audit.contains("switched=true"),
            "the finished marker is loud: {}",
            audit
        );
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }

    #[test]
    #[serial_test::serial]
    fn n489_refused_training_stays_teaching_via_mailbox() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        // The №456 holdout refusal, now riding the background path: the
        // outcome lands through the mailbox, the rejection is loud, the
        // pattern never switches.
        let mut interp = make_interp_with_head(vec!["yes".into(), "no".into()], 42);
        let cfg = distill_config(0.85);
        // 10 valid examples → holdout = 2 < MIN_HOLDOUT → refused.
        let small: Vec<(String, String)> = (0..10)
            .map(|i| (format!("k{}", i), "yes".to_string()))
            .collect();
        {
            let mut states = interp
                .distill_states
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            states.insert(
                "P".to_string(),
                DistillRuntimeState {
                    mode: DistillMode::Teaching,
                    examples: small,
                    last_train_attempt: 0,
                },
            );
        }
        let _ = interp
            .try_distilled_call("P", &cfg, "k1")
            .expect("the attempt must not error");
        let mut drained = false;
        for _ in 0..1000 {
            interp.drain_distill_results();
            {
                let in_flight = interp
                    .distill_in_flight
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                if in_flight.is_empty() {
                    drained = true;
                    break;
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(drained, "the in-flight mark must clear");
        let mode = {
            let states = interp
                .distill_states
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            states.get("P").map(|s| s.mode)
        };
        assert_eq!(
            mode,
            Some(DistillMode::Teaching),
            "a refused training never flips the mode"
        );
        let audit = interp.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("holdout too small"),
            "the rejection must be loud: {}",
            audit
        );
        assert!(audit.contains("distill.training-finished"));
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }
}
