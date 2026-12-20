// ── Execution engine: run, invoke, eval ─────────────────────────

#![deny(clippy::wildcard_enum_match_arm)] // №532: the N-1 class lives in wildcard Value arms — new wildcards need an explicit allow + reason
use super::*;

impl Interpreter {
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Run a complete .mlog program.
    pub fn run(&mut self, declarations: Vec<Declaration>) -> Result<Option<String>, String> {
        // №1126: the gate block's heldout paths harvest into the
        // seal-set BEFORE the declaration walk (the №1119 slot — the
        // holdout is written before the seal; an unresolvable path
        // refuses loudly). The SAME install the VM lane rides from the
        // wire — the seal is lane-independent by construction.
        {
            let gates: Vec<crate::bytecode::CompiledGateDecl> = declarations
                .iter()
                .filter_map(|d| match d {
                    Declaration::Gate(g) => Some(crate::bytecode::CompiledGateDecl::from_ast(g)),
                    _ => None,
                })
                .collect();
            crate::builtins::gate_report::install_gate_seals(&gates)?;
        }
        // №1058: the deterministic jobs state per program entry — the
        // rung resets to the KV default, the jobs-schema snapshot and the
        // clock clear (the declaration walk below re-asserts both from
        // THIS program's declarations; the rung never leaks across
        // programs).
        crate::builtins::jobs::reset_jobs_state();
        // №607: one program run = one budgeted context (the contour budget
        // applies per request/tick/program run — the charges of `embed` et
        // al. accumulate within the run and reset at the next boundary).
        let _contour_budget_scope = crate::builtins::embed_seam::ContourBudgetScope::new();
        // №952: the runtime value-label env resets per program run — the
        // VM twin resets in `load_program`; the TW twin here (parity).
        self.label_env
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.flow_current_label = crate::labels::Label::bottom();
        let mut output: Option<String> = None;

        // №845 (ADR-0203 §2.4): resolve the capability permit roster BEFORE
        // anything runs — the `profile capability { allow_carrier: … }
        // declarations. The VM lane resolves the same roster in the
        // compiler (Program::capability_permits → Vm::load_program) —
        // the TW/VM parity by construction (the №829 lesson).
        self.capability_permits = crate::capability::permits_from_declarations(&declarations);
        // №952 + ADR-0161: the egress posture — resolved from the SAME
        // entry declarations the static audit reads (audit.rs:6002); the
        // advisory verdicts are audit events, not refusals, on BOTH lanes.
        self.egress_advisory = crate::profile::resolve(&declarations).permissive();
        // №1032 (ZG-1): the user-clearance facts — the vocabulary and
        // the matrix both lanes read (install at EVERY program setup).
        crate::runtime_labels::install_user_policy(&declarations);
        // №1124 (issue #2336, ADR-0240 §3): the running program's three
        // category meets — the I2/S ratchet floor the TW's pattern_compile
        // reads for the cross-generation check (the VM twin rides
        // `Program::clearance_meets`; ONE shared builder over the SAME
        // entry declarations — byte-parity by construction).
        self.clearance_meets = crate::pattern_ratchet::ParentMeets::of_program(&declarations);
        // №1032 (ZG-1): the static entity labels seed the TW label env
        // (the parity with the VM's load_program seeding).
        for (name, label) in crate::semantic::entity_seed_env_public(&declarations) {
            self.label_env
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(name, label);
        }

        // Наряд №119: build type alias map for runtime resolution
        let (type_alias_map, alias_errors) = crate::ast::build_type_alias_map(&declarations);
        if !alias_errors.is_empty() {
            return Err(alias_errors.join("\n"));
        }

        // O-2: Fire on_session_start hooks (first pass: register them, then fire)
        // We do a two-phase approach: first collect all declarations to register hooks,
        // then fire session_start, then process remaining declarations.
        // Simpler approach: fire session_start hooks AFTER all declarations are registered.
        // We split: first pass registers all hooks, second pass fires session_start then processes the rest.
        let mut remaining_decls = Vec::new();
        for decl in &declarations {
            match decl {
                Declaration::Hook(h) => match h.phase {
                    HookPhase::OnSessionStart => self.hooks_session_start.push(h.clone()),
                    HookPhase::OnWrite => self.hooks_on_write.push(h.clone()),
                    HookPhase::OnSessionEnd => self.hooks_session_end.push(h.clone()),
                    HookPhase::BeforePattern => self.hooks_before.push(h.clone()),
                    HookPhase::AfterPattern => self.hooks_after.push(h.clone()),
                },
                // Наряд №392: the deny handlers register in the same
                // pre-pass (they must be live before any flow/pattern body
                // can hit a runtime gate).
                Declaration::OnDeny(d) => self.deny_handlers.push(d.clone()),
                _ => remaining_decls.push(decl.clone()),
            }
        }

        // Fire on_session_start hooks
        for hook in &self.hooks_session_start {
            let mut hook_env = HashMap::new();
            let _ = self.eval_statements(&hook.body, &mut hook_env);
        }

        for decl in remaining_decls {
            match decl {
                // №325: the compatibility profile is a compile-time
                // declaration — no runtime effect.
                Declaration::Profile(_) => {}
                // №801: the MCP policy is gateway-level — no runtime
                // effect in the interpreter either.
                Declaration::McpPolicy(_) => {}
                // №1032 (ZG-1): the user-label vocabulary and the policy
                // matrix are gate facts read from the declaration list —
                // no runtime effect here.
                Declaration::Label(_) => {}
                Declaration::Policy(_) => {}
                // №392: registered in the pre-pass — nothing here.
                Declaration::OnDeny(_) => {}
                Declaration::Import(import) => {
                    self.handle_import(&import)?;
                }
                Declaration::EntityType(e) => {
                    self.struct_types
                        .insert(e.name.clone(), StructType { fields: e.fields });
                }
                Declaration::EntityRecord(e) => {
                    let resolved_type = type_alias_map
                        .get(&e.type_name)
                        .map(|s| s.as_str())
                        .unwrap_or(&e.type_name);
                    let value = self.instantiate_struct(resolved_type, &e.fields)?;
                    self.variables.insert(e.name.clone(), value);
                }
                Declaration::EntitySimple(e) => {
                    let value = self.eval_expr(&e.value)?;
                    // Наряд №114: apply declared opaque types (esp. Secret)
                    // Наряд №119: resolve type alias before coercion
                    let resolved_type = type_alias_map
                        .get(&e.type_name)
                        .map(|s| s.as_str())
                        .unwrap_or(&e.type_name);
                    let value = Self::coerce_to_declared_type(value, resolved_type)?;
                    // №952: the entity write seeds the runtime label env —
                    // the B8 seeding (the initializer walk joined over the
                    // value-variant floor).
                    let seed = self.label_of_expr(&e.value, 0);
                    self.label_env
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(
                            e.name.clone(),
                            seed.join(&Self::value_variant_label(&value)),
                        );
                    self.variables.insert(e.name.clone(), value);
                }
                Declaration::Rule(r) => {
                    self.rules.push(r);
                }
                Declaration::Memorize(m) => {
                    let value_str = match self.eval_expr(&m.value)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    // Наряд №266: execution moved into exec_memorize — the shared
                    // helper also serves the statement form inside pattern/route
                    // bodies (same store, same event stream).
                    self.exec_memorize(value_str, m.priority)?;
                }
                Declaration::Forget(f) => {
                    let query_str = match self.eval_expr(&f.query)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.exec_forget(query_str, f.days)?;
                }
                Declaration::Pattern(p) => {
                    self.patterns.insert(
                        p.name.clone(),
                        CompiledPattern {
                            params: p.params.clone(),
                            body: p.body.clone(),
                        },
                    );
                }
                Declaration::LearnablePattern(lp) => {
                    // Наряд №181: build DistillConfig if distill_to is set.
                    let distill = lp.distill_to.as_ref().map(|reflex_name| {
                        crate::interpreter::types::DistillConfig {
                            reflex_name: reflex_name.clone(),
                            distill_after: lp.distill_after,
                            fallback_if: lp.fallback_if,
                            // №456: the holdout-accuracy gate — explicit
                            // `distill_min_accuracy` or the 0.85 default.
                            min_accuracy: lp.distill_min_accuracy.unwrap_or(0.85),
                            // №485: the majority-baseline margin (0.05 default).
                            margin: lp.distill_margin.unwrap_or(0.05),
                            mode: crate::interpreter::types::DistillMode::Teaching,
                        }
                    });
                    self.learnable_patterns.insert(
                        lp.name.clone(),
                        CompiledLearnable {
                            params: lp.params.clone(),
                            prompt: lp.prompt.clone(),
                            few_shot: Vec::new(),
                            context: lp.context.clone(),
                            context_strategy: lp.context_strategy.clone(),
                            max_context_tokens: lp.max_context_tokens,
                            max_tokens: lp.max_tokens,
                            cache: lp.cache,
                            cache_ttl: lp.cache_ttl,
                            cache_semantic: lp.cache_semantic,
                            cache_threshold: lp.cache_threshold,
                            model: lp.model.clone(),
                            conversation: lp.conversation.clone(),
                            distill,
                            // №1122 (issue #2334): the reification capture +
                            // the pattern's own label (the join of its
                            // parameter annotations) — ONE shared fn over the
                            // AST decl, so TW and VM store byte-identical
                            // strings (ADR-0240 §2).
                            source: lp.source.clone(),
                            label: crate::ast::learnable_pattern_label(&lp.params),
                        },
                    );
                }
                Declaration::Adapt(a) => {
                    let input_str = match self.eval_expr(&a.input_example)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let output_str = match self.eval_expr(&a.output_example)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    // №1127 (issue #2339, plan RSI §5): the unverified-
                    // training guard — self-generated (model-output taint)
                    // data enters the training surface ONLY with a passing
                    // verification stamp (grade_exact / sim_env / battery);
                    // unverified taint refuses [RSI_UNVERIFIED_TRAINING].
                    // Feature-gated: the DEFAULT build stays byte-identical.
                    #[cfg(feature = "rsi-intercepts")]
                    {
                        let in_lab = self.label_of_expr(&a.input_example, 0);
                        let out_lab = self.label_of_expr(&a.output_example, 0);
                        crate::governor::guard_training_pair(
                            "adapt",
                            &input_str,
                            &output_str,
                            &in_lab,
                            &out_lab,
                        )?;
                    }
                    if let Some(learnable) = self.learnable_patterns.get_mut(&a.pattern_name) {
                        learnable
                            .few_shot
                            .push((input_str.clone(), output_str.clone()));
                    } else {
                        return Err(format!(
                            "adapt: learnable pattern '{}' not found",
                            a.pattern_name
                        ));
                    }
                    // ADR-0051: update pattern stats for inspect()
                    {
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|d| d.as_secs() as i64)
                            .unwrap_or(0);
                        let mut stats = lock_or_err(self.pattern_stats.lock())?;
                        let entry = stats
                            .entry(a.pattern_name.clone())
                            .or_insert_with(PatternStats::new);
                        entry.last_adapt = now;
                        entry.examples_count += 1;
                    }
                    // Phase 7.5: Audit log for adapt operations
                    self.push_audit(format!(
                        "[AUDIT] adapt {}: {} -> {}",
                        a.pattern_name, input_str, output_str
                    ));
                    // ADR-0052: emit adapt event
                    let examples_count = self
                        .learnable_patterns
                        .get(&a.pattern_name)
                        .map(|lp| lp.few_shot.len())
                        .unwrap_or(0);
                    let mut data = HashMap::new();
                    data.insert("pattern".to_string(), a.pattern_name.clone());
                    data.insert("action".to_string(), "add_example".to_string());
                    data.insert("examples_count".to_string(), examples_count.to_string());
                    self.emit_event("adapt", &a.pattern_name, data, None);
                }
                Declaration::Fluid(fl) => {
                    let mut variants = Vec::new();
                    for v in &fl.variants {
                        let val = self.eval_expr(&v.value)?;
                        variants.push(FluidValueVariant {
                            type_name: v.type_name.clone(),
                            value: val,
                            confidence: v.confidence,
                        });
                    }
                    self.variables
                        .insert(fl.name.clone(), Value::Fluid(variants));
                }
                Declaration::Relate(r) => {
                    let from_str = match self.eval_expr(&r.from)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let to_str = match self.eval_expr(&r.to)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    // Наряд №266: shared helper (also serves the statement form).
                    self.exec_relate(from_str, to_str, &r.relation)?;
                }
                Declaration::Sandbox(s) => {
                    self.sandboxes.insert(s.name.clone(), s);
                }
                Declaration::Hook(h) => {
                    // ADR-0045 + O-2: register hooks in declaration order by phase
                    match h.phase {
                        HookPhase::BeforePattern => self.hooks_before.push(h),
                        HookPhase::AfterPattern => self.hooks_after.push(h),
                        HookPhase::OnSessionStart => self.hooks_session_start.push(h),
                        HookPhase::OnWrite => self.hooks_on_write.push(h),
                        HookPhase::OnSessionEnd => self.hooks_session_end.push(h),
                    }
                }
                Declaration::Mutate(m) => {
                    let msg = self.handle_mutate(&m)?;
                    self.mutate_log.push(msg);
                }
                Declaration::Eval(e) => {
                    // ADR-0050: store eval block for later execution by run_eval_blocks()
                    self.eval_blocks.push(e);
                }
                Declaration::Shadow(s) => {
                    // №1120 (Shadow G6): the typed shadow source report —
                    // the SAME bytes the VM lane emits from the wire
                    // (`program.shadow_sources` → load_program). The
                    // literal is the grammar's own word; «uncalibrated»
                    // posture: the honest field travels with the report.
                    self.push_audit(format!(
                        "[AUDIT] shadow.declared: source={}",
                        s.source.as_word()
                    ));
                }
                Declaration::Gate(g) => {
                    // №1126: the improvement contract — register the
                    // compiled record (the gate_report arm reads it) and
                    // emit the typed report line (the SAME bytes the VM
                    // lane emits from the wire).
                    let compiled = crate::bytecode::CompiledGateDecl::from_ast(&g);
                    self.push_audit(crate::builtins::gate_report::gate_audit_line(&compiled));
                    self.gate_decl_register(compiled);
                }
                Declaration::Flow(f) => {
                    // Execute rules before flow (they modify entity state)
                    self.execute_rules()?;
                    output = Some(self.run_flow(&f)?);
                }
                Declaration::MlogServer(srv) => {
                    // №1058: the explicit rung snapshot BEFORE the move —
                    // the closed-dict value was validated at parse;
                    // None → the KV default.
                    crate::builtins::jobs::set_rung_from_backend(srv.jobs_backend.as_deref());
                    self.server_config = Some(srv);
                }
                Declaration::Template(t) => {
                    // Наряд №115: also register in global map for builtin_render (TW/VM parity)
                    let param_names: Vec<String> =
                        t.params.iter().map(|p| p.name.clone()).collect();
                    // N9 (gh#1219): the filter-pipe refusal — loud on
                    // the interpreter declaration walk too.
                    crate::builtins::http::register_template(&t.name, &t.body, param_names)?;
                    self.templates.insert(t.name.clone(), t);
                }
                Declaration::Memory(m) => {
                    self.configure_memory(&m);
                }
                Declaration::Conversation(c) => {
                    // ADR-0053: store conversation configuration
                    self.conversation_config = ConversationConfig {
                        ttl: c.ttl,
                        max_messages: c.max_messages,
                        compress_after: c.compress_after,
                    };
                    // №521: mark the config as DECLARED — the boot merge
                    // (clone_definitions_into) copies it only from an
                    // interpreter that saw the declaration, so a later
                    // declaration's throwaway interpreter cannot clobber
                    // it with the defaults.
                    self.conversation_config_declared = true;
                }
                Declaration::ContextBudget(b) => {
                    // sqz-inspired P3: store token budget for a learnable pattern
                    self.context_budgets.insert(b.pattern_name.clone(), b.limit);
                }
                Declaration::LlmConfig(config) => {
                    // Наряд №4: store LLM config and create smart router
                    let router = llm::SmartRouter::from_config(&config);
                    // Наряд №4: install into global bridge for builtin_call_llm()
                    llm::set_global_smart_router(llm::SmartRouter::from_config(&config));
                    // №757: mirror the block-level limits next to the
                    // global router (same last-wins scope) so the legacy
                    // body sites and the router's empty-providers
                    // fallback honor llm { max_tokens, temperature }.
                    llm::set_block_llm_limits(config.max_tokens, config.temperature);
                    if let Ok(mut sr) = self.smart_router.lock() {
                        *sr = Some(router);
                    }
                    self.llm_config = Some(config);
                }
                Declaration::Tool(t) => {
                    // ADR-0054: register tool as a module namespace and
                    // compile each method as a qualified pattern.
                    // Tool methods are stored as "toolname.methodname" to
                    // avoid namespace collisions between tools with same method names.
                    // tool.method(args) resolves via QualifiedCall.
                    self.module_namespaces
                        .insert(t.name.clone(), format!("tool:{}", t.name));
                    for method in &t.methods {
                        let qualified_name = format!("{}.{}", t.name, method.name);
                        self.patterns.insert(
                            qualified_name,
                            CompiledPattern {
                                params: method.params.clone(),
                                body: method.body.clone(),
                            },
                        );
                    }
                }
                Declaration::Db(db) => {
                    self.db_config = Some(db.clone());
                    self.init_db_connection(&db);
                }
                Declaration::Schema(schema) => {
                    // №426 (ADR-0175 §3.4): store FIRST (the replay
                    // discipline — every later connection re-applies),
                    // then apply immediately (the historical contract:
                    // schema-without-db is a loud error on a direct run).
                    self.store_schema(&schema);
                    self.apply_schema(&schema)?;
                }
                Declaration::SkillIndex(idx) => {
                    self.skill_indices.insert(idx.name.clone(), idx);
                }
                // Наряд №119: type aliases handled via type_alias_map (built above)
                Declaration::TypeAlias(_) => {}
                // №947 (ADR-0223, W3 §13.12): the spec declaration seeds
                // the interpreter's own spec registry (name →
                // `AttestSpecInput`) — the `reflex_registry` architecton.
                // The record conversion is the single
                // `CompiledSpecDecl::from_ast`/`to_input` point (the
                // canonical operator word lands there); the hash SSOT does
                // not move (ADR-0223 §2.5).
                Declaration::Spec(sp) => {
                    let compiled = crate::bytecode::CompiledSpecDecl::from_ast(&sp);
                    let mut reg = self
                        .spec_registry
                        .lock()
                        .map_err(|e| format!("spec registry poisoned: {}", e))?;
                    reg.insert(compiled.name.clone(), compiled.to_input());
                }
                // Наряд №178: reflex declarations are registered at runtime
                // when the interpreter processes them. The model is built
                // from the declaration and stored in RuntimeContext.
                Declaration::Reflex(r) => {
                    // Наряд №199: build_reflex_model moved to
                    // src/builtins/reflex.rs (shared with VM). Convert
                    // ast::ReflexDecl → CompiledReflexDecl (trivial field
                    // copies) and call the shared function.
                    let compiled = crate::bytecode::CompiledReflexDecl {
                        name: r.name.clone(),
                        input_dim: r.input_dim,
                        layers: r
                            .layers
                            .iter()
                            .map(|l| crate::bytecode::CompiledReflexLayerSpec {
                                name: l.name.clone(),
                                args: l.args.clone(),
                            })
                            .collect(),
                        labels: r.labels.clone(),
                        seed: r.seed,
                    };
                    let model = crate::builtins::build_reflex_model(&compiled)?;
                    // Наряд №179b: reflex_registry is Mutex<ReflexRegistry>.
                    // We have &mut self here so get_mut() avoids the lock.
                    // Poisoning only happens if a thread panicked while
                    // holding the lock — impossible in single-threaded
                    // interpreter, but we propagate as an error anyway
                    // (clippy::expect_used forbids expect/unwrap in
                    // non-test code, ADR from Наряд №29 §6.4).
                    let mut reg = self
                        .reflex_registry
                        .lock()
                        .map_err(|e| format!("reflex registry poisoned: {}", e))?;
                    let id = reg.register(model);
                    // Store the ReflexId for later lookup by name
                    self.reflex_names.insert(r.name.clone(), id);
                }
                // Наряд №183 (ADR-0119): reflex_seq — sequence-model declaration.
                // When the `candle` feature is enabled, this would register a
                // `SequenceModel` and dispatch `reflex_seq_predict`/`reflex_seq_train`
                // through it. This naryad (183) only ships the forward-pass test
                // (`tests/naryad_183_attention_forward.rs`) and the parse/check
                // path — runtime registration + integration with the existing
                // `reflex_predict`/`reflex_train` dispatch is the next naryad.
                //
                // When `candle` is off: this arm produces a clean error so
                // `reflex_seq` blocks don't silently no-op.
                Declaration::ReflexSeq(r) => {
                    #[cfg(not(feature = "candle"))]
                    {
                        return Err(format!(
                            "reflex_seq '{}': the 'candle' feature is not enabled in this build. \
                             Rebuild with: cargo build --features candle",
                            r.name
                        ));
                    }
                    #[cfg(feature = "candle")]
                    {
                        // Наряд №185: actually construct + register the model.
                        // `build_reflex_seq_model` validates the declaration
                        // Наряд №204: build_reflex_seq_model moved to
                        // src/builtins/reflex.rs (shared with VM). Convert
                        // ast::ReflexSeqDecl → CompiledReflexSeqDecl.
                        let compiled = crate::bytecode::CompiledReflexSeqDecl {
                            name: r.name.clone(),
                            input_dim: r.input_dim,
                            seq_len: r.seq_len,
                            layers: r
                                .layers
                                .iter()
                                .map(|l| crate::bytecode::CompiledReflexLayerSpec {
                                    name: l.name.clone(),
                                    args: l.args.clone(),
                                })
                                .collect(),
                            labels: r.labels.clone(),
                            seed: r.seed,
                        };
                        let model = crate::builtins::build_reflex_seq_model(&compiled)?;
                        let mut reg = self
                            .reflex_registry
                            .lock()
                            .map_err(|e| format!("reflex registry poisoned: {}", e))?;
                        let id = reg.register_seq(Box::new(model));
                        self.reflex_names.insert(r.name.clone(), id);
                    }
                }
                // Наряд №193 (ADR-0120): reflex_gen — text generation
                // declaration. The model file `src/nn/gen_model.rs` ships
                // in this naryad; runtime registration (construct +
                // register_gen + `reflex_generate` builtin dispatch) is a
                // follow-up naryad, mirroring how Наряд №183 shipped
                // reflex_seq parsing and Наряд №185 later wired the runtime.
                //
                // When `candle` is off: clean feature-missing error (same
                // shape as ReflexSeq above).
                // When `candle` is on: clean "runtime not yet wired" error.
                // The model itself is fully constructable from Rust (see
                // `tests/naryad_193_*.rs` follow-ups) — only the language-
                // level builtin dispatch is deferred.
                Declaration::ReflexGen(r) => {
                    #[cfg(not(feature = "candle"))]
                    {
                        return Err(format!(
                            "reflex_gen '{}': the 'candle' feature is not enabled in this build. \
                             Rebuild with: cargo build --features candle",
                            r.name
                        ));
                    }
                    #[cfg(feature = "candle")]
                    {
                        // Наряд №204: build_reflex_gen_model moved to
                        // src/builtins/reflex.rs (shared with VM).
                        let compiled = crate::bytecode::CompiledReflexGenDecl {
                            name: r.name.clone(),
                            input_dim: r.input_dim,
                            vocab_size: r.vocab_size,
                            layers: r
                                .layers
                                .iter()
                                .map(|l| crate::bytecode::CompiledReflexLayerSpec {
                                    name: l.name.clone(),
                                    args: l.args.clone(),
                                })
                                .collect(),
                            seed: r.seed,
                        };
                        let model = crate::builtins::build_reflex_gen_model(&compiled)?;
                        let mut reg = self
                            .reflex_registry
                            .lock()
                            .map_err(|e| format!("reflex registry poisoned: {}", e))?;
                        let id = reg.register_gen(Box::new(model));
                        self.reflex_names.insert(r.name.clone(), id);
                    }
                }
                Declaration::Test(t) => {
                    self.test_blocks.push(t);
                }
                // Наряд №240 (Vision R4.2): register vision declarations for
                // the `vision_generate` dispatch (лекало reflex: the
                // interpreter registers from AST; the VM registers from
                // `program.vision_decls` in `Vm::load_program`). No bytecode
                // semantics — declaration carries parameters only.
                Declaration::Vision(v) => {
                    let compiled = crate::bytecode::CompiledVisionDecl::from_ast(&v);
                    self.vision_decls.insert(v.name.clone(), compiled);
                }
                // Наряд №332 (ADR-0164): register origin declarations for
                // the media_source_capture dispatch (shape re-checked in
                // CompiledOriginDecl::from_ast — defense-in-depth).
                Declaration::Origin(o) => {
                    let compiled = crate::bytecode::CompiledOriginDecl::from_ast(&o)
                        .map_err(|e| format!("origin '{}': {}", o.name, e))?;
                    self.origin_decls.insert(o.name.clone(), compiled);
                }
            }
        }

        // O-2: Fire on_session_end hooks
        for hook in &self.hooks_session_end {
            let mut hook_env = HashMap::new();
            let _ = self.eval_statements(&hook.body, &mut hook_env);
        }

        Ok(output)
    }

    /// Invoke a pattern or built-in by name with given arguments.
    /// ADR-0045: Hooks (before_pattern / after_pattern) fire around pattern
    /// and learnable pattern invocations, but NOT around builtin calls.
    pub(super) fn invoke(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        // Наряд №179b: reflex_train / reflex_predict — need access to the
        // ReflexRegistry which lives on the Interpreter struct (wrapped in
        // Mutex). The dispatch logic itself lives in src/builtins/reflex.rs
        // (reflex_train_dispatch / reflex_predict_dispatch) — shared with VM
        // when it gains reflex support (future naryad).
        // This path is only reached when reflex_train/reflex_predict is
        // called as a flow step name. The common case (let result =
        // reflex_train(...) inside a pattern body) goes through
        // eval_expr_with_env → invoke_reflex_train / invoke_reflex_predict.
        if name == crate::reflex_ops::NAME_REFLEX_TRAIN {
            let mut reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_train_dispatch(&mut reg, &args);
        }
        if name == crate::reflex_ops::NAME_REFLEX_PREDICT {
            let reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_predict_dispatch(&reg, &args);
        }
        // Наряд №180: reflex_save / reflex_load — persistence (ADR-0116).
        // Need access to both the ReflexRegistry and the SQLite persist
        // path (set by `memory { persist: "..." }`). Dispatch functions
        // in src/builtins/reflex.rs take both as parameters.
        //
        // Order matters for the borrow checker: clone persist_path
        // BEFORE locking the registry (locking takes &mut self, while
        // get_memory_persist_path takes &self — they conflict otherwise).
        if name == crate::reflex_ops::NAME_REFLEX_SAVE {
            let persist = self.get_memory_persist_path();
            // №825: the attestation input BEFORE the registry lock (the
            // consistent lock order — distill_states never under the
            // registry mutex).
            let attest_input = self.attest_input_for_args(&args);
            let reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_save_dispatch(
                &reg,
                &self.reflex_names,
                persist.as_deref(),
                attest_input.as_ref(),
                &args,
            );
        }
        if name == crate::reflex_ops::NAME_REFLEX_LOAD {
            let persist = self.get_memory_persist_path();
            // №825: same order — the attestation input first, then the lock.
            let attest_input = self.attest_input_for_args(&args);
            let mut reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            let result = crate::builtins::reflex_load_dispatch(
                &mut reg,
                &self.reflex_names,
                persist.as_deref(),
                attest_input.as_ref(),
                &args,
            )?;
            return Ok(result);
        }
        // Наряд №825 (ADR-0200): attest_verify — read-only provenance
        // verification (the flow-path arm; the expression path goes
        // through invoke_attest_verify below).
        if name == crate::builtins::NAME_ATTEST_VERIFY {
            return self.invoke_attest_verify(args);
        }
        // №947 (ADR-0223, W3 §13.12): spec_of — the declared-spec accessor
        // (read-only; the flow-path arm; the expression path below — the
        // same shared dispatch the VM uses). The registry is the SSOT of
        // the declared specs (name → AttestSpecInput); an unknown name is
        // a loud refusal naming the builtin.
        if name == crate::builtins::NAME_SPEC_OF {
            let reg = self
                .spec_registry
                .lock()
                .map_err(|e| format!("spec registry poisoned: {}", e))?;
            return crate::builtins::attest::spec_of_dispatch(&reg, &args);
        }
        // №1072 (DR-1, issue #2233): sim_env_run — the environment run
        // loop MUST call back into the language (the agent pattern by
        // name), so the TW intercepts BEFORE the registry (the
        // attest_verify shape, the №748 stub posture). The expression
        // path carries the same arm below.
        if name == crate::builtins::sim_env::NAME_SIM_ENV_RUN {
            return self.invoke_sim_env_run(&args);
        }
        // №1123 (issue #2335, ADR-0240 §2): pattern_compile — the
        // candidate compile inside the quarantine-sandbox posture (the
        // FULL `mlog check`-grade audit, the loud [CHECK_ID] refusals,
        // the candidate never activates). The named sandbox contract
        // resolves against THIS interpreter's own decls map. Feature-
        // gated: the DEFAULT build falls to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_compile::NAME_PATTERN_COMPILE {
            return crate::builtins::pattern_compile::pattern_compile_dispatch(
                &|n: &str| {
                    self.sandboxes.get(n).map(|d| {
                        crate::builtins::pattern_compile::SandboxContract {
                            name: d.name.clone(),
                            allowed: d.allowed.clone(),
                            forbidden: d.forbidden.clone(),
                            timeout: d.timeout,
                        }
                    })
                },
                &self.compile_archive,
                // №1125 (issue #2337, ADR-0240 §2/§4): the retention
                // store — the successful candidate rides the holding
                // pen under its digest (the promote's content path).
                &self.pattern_candidates,
                // №1124 (issue #2336, ADR-0240 §3): the cross-generation
                // I2/S ratchet floor — the running program's category
                // meets (the VM twin rides Program::clearance_meets).
                &self.clearance_meets,
                &args,
            );
        }
        // №1122 (issue #2334, ADR-0240 §2): pattern_source — the read-only
        // reification of a declared learnable pattern's source. The RSI
        // dispatch rides the `rsi-intercepts` feature (the owner's
        // directive 2026-12-15): the arm is compiled only WITH the
        // feature; the DEFAULT build falls through to the fail-closed
        // registry stub (the loud refusal). The expression path carries
        // the same arm below.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_source::NAME_PATTERN_SOURCE {
            return crate::builtins::pattern_source::pattern_source_dispatch(
                &self.learnable_patterns,
                &args,
            );
        }
        // №1125 (issue #2337, ADR-0240 §2/§4): pattern_promote — the
        // atomic activation of a retained candidate: the shared core
        // (the digest binding, the operator approve, the lineage
        // append) + the TW swap. Feature-gated: the DEFAULT build falls
        // through to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_promote::NAME_PATTERN_PROMOTE {
            return self.pattern_promote_arm(&args);
        }
        // №1126: gate_report — the declared contract's typed verdict
        // (the I6 unlock vocabulary carrier). Feature-gated: the
        // DEFAULT build falls to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::gate_report::NAME_GATE_REPORT {
            return self.gate_report_arm(&args);
        }
        // №1127: gate_charge — the improvement loop's budget charge (the
        // governor: the declared caps enforced, the crossing refuses
        // [RSI_BUDGET_ESCAPE]). Feature-gated: the DEFAULT build falls
        // to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::gate_charge::NAME_GATE_CHARGE {
            return self.gate_charge_arm(&args);
        }
        // Наряд №187: reflex_metrics / reflex_list — introspection (read-only).
        // Same dispatch pattern as reflex_predict, but read-only.
        if name == crate::reflex_ops::NAME_REFLEX_METRICS {
            let reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_metrics_dispatch(&reg, &args);
        }
        if name == crate::reflex_ops::NAME_REFLEX_LIST {
            let reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_list_dispatch(&reg, &self.reflex_names, &args);
        }
        // Наряд №193: reflex_generate — text generation (ADR-0120).
        if name == crate::reflex_ops::NAME_REFLEX_GENERATE {
            let reg = self
                .reflex_registry
                .lock()
                .map_err(|e| format!("reflex registry poisoned: {}", e))?;
            return crate::builtins::reflex_generate_dispatch(&reg, &args);
        }

        // Наряд №240 (Vision R4.2): vision_generate / vision_list /
        // vision_export as flow steps — same shared dispatch functions as
        // the expression path above (лекало reflex_generate).
        if name == crate::media_ops::VISION_GENERATE {
            let mut reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            return crate::builtins::vision_generate_dispatch(&self.vision_decls, &mut reg, &args);
        }
        if name == crate::media_ops::VISION_LIST {
            let reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            return crate::builtins::vision_list_dispatch(&reg, &args);
        }
        if name == crate::media_ops::VISION_EXPORT {
            let reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            return crate::builtins::vision_export_dispatch(&reg, &args);
        }
        // Наряд №241 (R5, Block 2.1): raw opt-out — same state-carrying
        // interception pattern (ADR-0125 explicit form).
        if name == crate::media_ops::VISION_EXPORT_RAW {
            let reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            return crate::builtins::vision_export_raw_dispatch(&reg, &args);
        }
        // Наряд №331 (ADR-0162): unified media layer — state-carrying
        // interception (лекало vision_export). All media byte state lives
        // in the per-interpreter MediaStore; the shared dispatches in
        // src/builtins/media.rs keep the two backends identical.
        if name == crate::media_ops::MEDIA_STORE_IMAGE {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_store_dispatch(
                &mut store,
                crate::media::MediaKind::Image,
                &args,
            );
        }
        if name == crate::media_ops::MEDIA_STORE_AUDIO {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_store_dispatch(
                &mut store,
                crate::media::MediaKind::Audio,
                &args,
            );
        }
        if name == crate::media_ops::MEDIA_STORE_VIDEO_FRAME {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_store_dispatch(
                &mut store,
                crate::media::MediaKind::VideoFrame,
                &args,
            );
        }
        if name == crate::media_ops::MEDIA_STORE_VIDEO_SEGMENT {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_store_dispatch(
                &mut store,
                crate::media::MediaKind::VideoSegment,
                &args,
            );
        }
        if name == crate::media_ops::MEDIA_SAVE {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_save_dispatch(&store, &args);
        }
        // №599 (ADR-0182 §3.3 step 1): the Image media-input bridge — the
        // store-carrying interception for the two image-consuming backend
        // builtins. The Image-handle form materializes through the
        // sanctioned read path; the String form routes through unchanged
        // (the same shared dispatches the VM uses — one body per builtin).
        if name == crate::media_ops::VISION_UNDERSTAND {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::vision_understand_dispatch(&store, &args);
        }
        if name == crate::media_ops::OCR_EXTRACT {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::ocr_extract_dispatch(&store, &args);
        }
        // №938 (ADR-0182 §3.3 step 2): the Audio media-input bridge — the
        // store-carrying interception for the two audio-consuming backend
        // builtins. The Audio-handle form materializes through the
        // sanctioned read path; the String form routes through unchanged
        // (the same shared dispatches the VM uses — one body per builtin).
        if name == crate::media_ops::STT_TRANSCRIBE {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::stt_transcribe_dispatch(&store, &args);
        }
        if name == crate::media_ops::OMNI_ASK {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::omni_ask_dispatch(&store, &args);
        }
        // №939 (ADR-0182 §3.3 step 3) + №945 (ADR-0182 §7.3): the video
        // media-input bridge — the store-carrying interception for the
        // video-understanding backend builtin (the builtin's own `video`
        // gate applies to the whole step). The VideoFrame/VideoSegment
        // handle forms materialize through the sanctioned read path; the
        // String form routes through unchanged (the same shared dispatch
        // the VM uses).
        #[cfg(feature = "video")]
        if name == crate::media_ops::VIDEO_UNDERSTAND {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::video_understand_dispatch(&store, &args);
        }
        // №397 (kitchen-camera e2e): consent as a RUNTIME credential —
        // the scope lands on the media entry (the runtime twin of the
        // static consented-egress rule; statement-position calls).
        // №466: the name literals are spelled in the shared live module
        // (src/session_ops.rs) and referenced here by constant.
        if name == crate::session_ops::NAME_CONSENT_GRANT {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::consent::consent_grant_dispatch(&mut store, &args);
        }
        if name == crate::session_ops::NAME_CONSENT_REVOKE {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::consent::consent_revoke_dispatch(&mut store, &args);
        }
        if name == crate::media_ops::MEDIA_RETAIN {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_retain_dispatch(&mut store, &args);
        }
        if name == crate::media_ops::MEDIA_RELEASE {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_release_dispatch(&mut store, &args);
        }
        if name == crate::media_ops::MEDIA_META {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_meta_dispatch(&store, &args);
        }
        // №337 (ADR-0166 §2.4): the in-program provenance read — the
        // entry-level manifest facts WITHOUT materializing bytes.
        if name == crate::media_ops::MEDIA_MANIFEST {
            let store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_manifest_dispatch(&store, &args);
        }
        // Наряд №332 (ADR-0164): HandleSource/ProvBind runtime — the
        // origin declarations live in the interpreter's declaration pass.
        if name == crate::media_ops::MEDIA_SOURCE_CAPTURE {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_source_capture_dispatch(
                &mut store,
                &self.origin_decls,
                &args,
            );
        }
        if name == crate::media_ops::MEDIA_BIND_ORIGIN {
            let mut store = self
                .media_store
                .lock()
                .map_err(|e| format!("media store poisoned: {}", e))?;
            return crate::builtins::media_bind_origin_dispatch(
                &mut store,
                &self.origin_decls,
                &args,
            );
        }
        // Наряд №242 (R6.1): SQLite persistence — the dispatch receives
        // the registry and the interpreter's db connection (the
        // Arc<Mutex<Option>> opened by the `db { url: ... }` declaration;
        // lock discipline as in query()). No-db → loud Err naming the
        // declaration; load returns a fresh monotonic session handle —
        // the persisted key is the name.
        if name == crate::media_ops::VISION_SAVE {
            let reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            let db = self
                .db_conn
                .lock()
                .map_err(|e| format!("db lock error: {}", e))?;
            return crate::builtins::vision_save_dispatch(&reg, db.as_ref(), &args);
        }
        if name == crate::media_ops::VISION_LOAD {
            let mut reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            let db = self
                .db_conn
                .lock()
                .map_err(|e| format!("db lock error: {}", e))?;
            return crate::builtins::vision_load_dispatch(&mut reg, db.as_ref(), &args);
        }
        // Наряд №243 (R6.2): in-context editing — state-carrying like
        // save/load (the dispatch owns the registry; no db involved —
        // persistence does not participate in the edit contract). The
        // source must be signed (Block 2.2); the edit loop signs ALWAYS
        // (Block 2.3).
        if name == crate::media_ops::VISION_EDIT {
            let mut reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            return crate::builtins::vision_edit_dispatch(&mut reg, &args);
        }
        // Наряд №244 (R6.3): LoRA adapters — state-carrying like save/load:
        // the load dispatch needs the program's db connection (the
        // adapter's only home is SQLite — ADR-0124 §6); the generate
        // dispatch additionally owns the vision declarations + registry.
        if name == crate::media_ops::VISION_LORA_LOAD {
            let db = self
                .db_conn
                .lock()
                .map_err(|e| format!("db lock error: {}", e))?;
            return crate::builtins::vision_lora_load_dispatch(db.as_ref(), &args);
        }
        if name == crate::media_ops::VISION_LORA_GENERATE {
            let mut reg = self
                .vision_registry
                .lock()
                .map_err(|e| format!("vision registry poisoned: {}", e))?;
            let db = self
                .db_conn
                .lock()
                .map_err(|e| format!("db lock error: {}", e))?;
            return crate::builtins::vision_lora_generate_dispatch(
                &self.vision_decls,
                &mut reg,
                db.as_ref(),
                &args,
            );
        }

        // №466: the memory group dispatches through the shared live
        // module (src/memory_ops.rs) — the TW store lane, the typed-lane
        // consent gate and the legacy 1..2-argument forget surface. The
        // four per-name intercepts that used to live here are replaced
        // by this single hook; the interpreter keeps only argument
        // marshaling. The 3..4-argument forget falls through to the
        // canon §10.3 typed front door in the registry (№445 parity).
        if crate::memory_ops::handles(name) {
            if let Some(result) = crate::memory_ops::dispatch_tw(
                name,
                &self.memory,
                &self.kg,
                &self.embedding_manager,
                &args,
            ) {
                return result;
            }
        }

        // ADR-0045/Phase 7.1: server-context builtins (flow step dispatch)
        // №466: the parse/return shape lives in the shared live module
        // (src/db_ops.rs); the TW context accessor is injected — the name
        // literal left this file for the №462 counter.
        if name == crate::db_ops::NAME_QUERY_PARAM {
            return crate::db_ops::query_param(&args, |p| self.get_server_query_param(p));
        }

        // N2 (gh#1211): request_header(name) — the per-request header
        // lookup. The shared body (src/runtime_ops.rs) over the
        // identical Option<HashMap> state (the server stores LOWERCASED
        // names; an absent header / missing context → empty string).
        if name == crate::runtime_ops::NAME_REQUEST_HEADER {
            return crate::runtime_ops::request_header(self.server_request_headers.as_ref(), &args);
        }

        // Наряд №283: server_path_param(name) — path parameter from a
        // templated route. Parity with query_param: empty string when no
        // templated route matched / no server context.
        if name == crate::runtime_ops::NAME_SERVER_PATH_PARAM {
            // №466 group 7: the shared live module (src/runtime_ops.rs) over
            // the identical Option<HashMap> state (the get_server_path_param
            // accessor was the same lookup).
            return Ok(crate::runtime_ops::server_path_param(
                self.server_path_params.as_ref(),
                &args,
            ));
        }

        // Наряд №67: recipe_save — intercept to also memorize for recipe_search
        if name == crate::recipe_ops::NAME_RECIPE_SAVE {
            return self.invoke_recipe_save_fn(args);
        }

        // Наряд №67: recipe_search — semantic search via recall_top_k + kv_get
        if name == crate::recipe_ops::NAME_RECIPE_SEARCH {
            return self.invoke_recipe_search_fn(args);
        }

        if name == crate::runtime_ops::NAME_FIND {
            return self.invoke_find(args);
        }

        // №1073 (wave AN-1, issue #2241): skill_index_verify(corpus_dir) —
        // the TW invoke path intercept: the AST declarations convert to the
        // flat VerifyIndex form and ride the ONE shared dispatch (the VM
        // CallBuiltin arm passes the compiled form — the parity by
        // construction).
        if name == crate::builtins::skill_verify::NAME_SKILL_INDEX_VERIFY {
            let indices: Vec<crate::builtins::skill_verify::VerifyIndex> = self
                .skill_indices
                .values()
                .map(crate::builtins::skill_verify::VerifyIndex::from_ast)
                .collect();
            return crate::builtins::skill_verify::skill_index_verify_dispatch(&indices, &args);
        }

        // Problem A: resolve_skill_index(dept) — main invoke path
        if name == crate::runtime_ops::NAME_RESOLVE_SKILL_INDEX {
            // №466 group 7: the validation lives in the shared live module
            // (src/runtime_ops.rs); the index lookup stays per-backend.
            let dept = crate::runtime_ops::skill_dept(&args)?;
            let idx = self.skill_indices.get(&dept).ok_or_else(|| {
                format!(
                    "resolve_skill_index(): no skill_index declared for '{}'",
                    dept
                )
            })?;
            let mut fields = HashMap::new();
            let tier1: Vec<Value> = idx
                .tiers
                .iter()
                .filter(|t| t.mode == "always")
                .flat_map(|t| t.skills.iter().map(|s| Value::String(s.clone())))
                .collect();
            fields.insert("tier1".to_string(), Value::List(tier1));
            for tier in &idx.tiers {
                if tier.mode == "when_matches" {
                    let rules: Vec<Value> = tier
                        .rules
                        .iter()
                        .map(|r| {
                            let mut f = HashMap::new();
                            f.insert("skill".to_string(), Value::String(r.skill.clone()));
                            f.insert(
                                "triggers".to_string(),
                                Value::List(
                                    r.triggers
                                        .iter()
                                        .map(|t| Value::String(t.clone()))
                                        .collect(),
                                ),
                            );
                            Value::Struct {
                                type_name: "TriggerRule".to_string(),
                                fields: f,
                            }
                        })
                        .collect();
                    fields.insert(format!("tier{}", tier.level), Value::List(rules));
                }
            }
            if let Some(b) = idx.budget {
                fields.insert("budget".to_string(), Value::Float(b));
            }
            if let Some(ref t) = idx.truncation {
                let mode_str = match t {
                    TruncationMode::WholeSkillOnly => "whole_skill_only",
                    TruncationMode::TruncateAtBoundary => "truncate_at_boundary",
                };
                fields.insert(
                    "truncation".to_string(),
                    Value::String(mode_str.to_string()),
                );
            }
            return Ok(Value::Struct {
                type_name: format!("SkillIndex_{}", dept),
                fields,
            });
        }

        // Problem A: fit_to_budget(list) — MVP: return list as-is
        if name == crate::runtime_ops::NAME_FIT_TO_BUDGET {
            // №466 group 7: the body lives in the shared live module
            // (src/runtime_ops.rs) — the byte-identical identity stub.
            return crate::runtime_ops::fit_to_budget(&args);
        }

        // Check learnable patterns
        if let Some(learnable) = self.learnable_patterns.get(name).cloned() {
            // ADR-0089: reset propagated confidence before collapse
            *self
                .propagated_confidence
                .lock()
                .unwrap_or_else(|e| e.into_inner()) = 1.0;
            let collapsed_args = self.collapse_args(&learnable.params, &args);
            let learnable_clone = learnable.clone();
            let result = self.invoke_pattern_with_hooks(name, &collapsed_args, || {
                self.invoke_learnable_with_env(name, &learnable_clone, &collapsed_args)
            });
            // ADR-0089: wrap result as Fluid if confidence was propagated
            let conf = *self
                .propagated_confidence
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            return Self::maybe_wrap_with_confidence(result, conf);
        }

        // №952: the runtime value-label gate (the flow-step path — the
        // argument labels here are the VALUE-variant floors; the flow
        // EDGE labels ride №965). BEFORE the registry lookup — the gate
        // must not hold the builtins borrow.
        self.runtime_sink_gate(name, &args, &[], 0)?;
        // Check builtins
        if let Some(builtin_fn) = self.builtins.get(name) {
            // Phase 7.5: Sandbox enforcement — filesystem isolation
            if let Some(ref sb) = self.active_sandbox {
                if sb.forbidden.iter().any(|f| f == "filesystem") {
                    if matches!(
                        name,
                        "read_file"
                            | "write_file"
                            | "append_file"
                            | "delete_file"
                            | "file_exists"
                            | "list_dir"
                    ) {
                        return Err(format!(
                            "filesystem access forbidden in sandbox '{}'",
                            sb.name
                        ));
                    }
                    // Наряд №17 Г.2: also enforce exec() in sandbox
                    if name == crate::runtime_ops::NAME_EXEC {
                        return Err(format!("exec() forbidden in sandbox '{}'", sb.name));
                    }
                }
            }
            // №845 (ADR-0203 §2.4): the capability decision BEFORE the
            // action — a ProfilePermit sharp carrier without a covering
            // grant / explicit permit / (exec) host permit refuses here;
            // the refusal is a runtime deny event (the on_deny handler
            // degrades to Unit; without one the loud typed error fires).
            if let Err(e) = crate::capability::authorize_call(name, &self.capability_permits) {
                let handled = self.fire_on_deny(crate::deny::DenyEventArgs {
                    reason: "IRREVERSIBLE_NO_GRANT".into(),
                    class: crate::audit::sink_kind(name).into(),
                    sink: name.to_string(),
                    argument: "call".into(),
                    label: "bottom".into(),
                    line: 0.0,
                    human: e.clone(),
                })?;
                if handled {
                    return Ok(Value::Unit);
                }
                return Err(e);
            }
            // O-2: Fire on_write hooks before mutating builtins
            if Self::is_write_builtin(name) {
                self.fire_on_write_hooks(name, &args);
            }
            return builtin_fn(&args);
        }

        // Look up compiled pattern
        // Наряд №523 (audit 30.09 N-1): an unknown function is an ERROR, not
        // a value. The previous form returned the string
        // "[ERROR: unknown function ...]" as the call's VALUE — non-empty
        // strings are truthy in is_truthy, so `if is_admn(user)` with no
        // `is_admn` defined evaluated the then-branch: a security check
        // became its own bypass. The err-origin carries the stable №479
        // diagnostic code (the diff-fuzzer's class signature compares
        // codes, not prose).
        let pattern = match self.pattern_lookup(name) {
            Some(p) => p.clone(),
            None => {
                // №799 (T2, gh#1488): a parked name that skipped the check
                // gate (the eval/REPL surface) refuses with ITS contract
                // at the runtime origin — the feature and the basis, not
                // the generic undefined. The intercepted parked names
                // never reach here (their dispatches precede the registry
                // lookup, the №736 ordering).
                if let Some(parked) = crate::builtins::parked::parked_spec(name) {
                    return Err(crate::interpreter::values::coded_error(
                        crate::interpreter::values::CODE_BUILTIN_PARKED,
                        crate::builtins::parked::refusal_message(parked),
                    ));
                }
                return Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_UNDEFINED_FUNCTION,
                    format!("undefined function: '{}'", name),
                ));
            }
        };

        if args.len() != pattern.params.len() {
            return Err(format!(
                "pattern {} expects {} arguments, got {}",
                name,
                pattern.params.len(),
                args.len()
            ));
        }

        // №952: the flow-step pattern call seeds the runtime label env
        // with the VALUE-variant floors joined over the FLOW EDGE label
        // (the edge contract: the first step's argument carries the
        // source's label; №965 owns the full per-edge chain).
        // №1033 (а): the parameter's ANNOTATION joins the seed — the same
        // twin rule as the call-expr site above (the static lane trusts
        // the annotation verbatim; the flow step was blind to it).
        let edge_label =
            std::mem::replace(&mut self.flow_current_label, crate::labels::Label::bottom());
        for (param, value) in pattern.params.iter().zip(args.iter()) {
            let mut lab = Self::value_variant_label(value).join(&edge_label);
            if let Some(ann) = &param.label {
                if let Ok(parsed) = crate::semantic::parse_label_ann(&ann.raw) {
                    lab = lab.join(&parsed);
                }
            }
            self.label_env
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(param.name.clone(), lab);
        }
        // Bind parameters with Fluid collapse
        // ADR-0089: reset propagated confidence before collapse
        *self
            .propagated_confidence
            .lock()
            .unwrap_or_else(|e| e.into_inner()) = 1.0;
        let mut local_env = self.bind_and_collapse(&pattern.params, &args)?;

        let result = self.invoke_pattern_with_hooks(name, &args, || {
            self.eval_statements(&pattern.body, &mut local_env)
        });
        // ADR-0089: wrap result as Fluid if confidence was propagated
        let conf = *self
            .propagated_confidence
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        Self::maybe_wrap_with_confidence(result, conf)
    }

    /// Safety limit for while loops (soft-failure on exceed).
    const WHILE_SAFETY_LIMIT: u64 = 100_000;
    /// Phase 7.5: Sandbox iteration limit (10,000 for both while and each).
    const SANDBOX_ITER_LIMIT: u64 = 10_000;
    // №782 (audit-23.10 A3): the string-capacity SSOT lives in
    // `crate::limits::MAX_STRING_LENGTH` — the old local copy here was one
    // of the TWO drift-prone duplicates (vm.rs carried the other).

    // №369: `compare_values` moved to `ast::MatchArm::compare_values` —
    // the shared predicate both backends run (the interpreter included).

    // №567: pub for the metalogos-server transport (the route exec
    // path was an in-crate consumer before the split).
    pub fn eval_statements(
        &self,
        stmts: &[Statement],
        env: &mut HashMap<String, Value>,
    ) -> Result<Value, String> {
        let mut mutable_vars: std::collections::HashSet<String> = std::collections::HashSet::new();
        self.eval_statements_with_mutability(stmts, env, &mut mutable_vars)
    }

    /// Issue #600: statement evaluation with an EXTERNAL mutability set.
    /// The route executor (`server.rs execute_route_body`) handles
    /// top-level route statements manually and must thread ONE
    /// `mutable_vars` set through the whole body — a fresh set per nested
    /// block made `x = ...` inside an if/each branch fail with
    /// "cannot assign to immutable variable" (the VM compiles the same
    /// program fine: the compiler tracks mutability per №264, branch
    /// assigns compile to `StoreAssignLocal { mutable: true }`). Same
    /// control-flow mapping as [`Self::eval_statements`].
    // №567: pub for the metalogos-server transport (see eval_statements).
    pub fn eval_statements_with_mutability(
        &self,
        stmts: &[Statement],
        env: &mut HashMap<String, Value>,
        mutable_vars: &mut std::collections::HashSet<String>,
    ) -> Result<Value, String> {
        match self.eval_statements_cf(stmts, env, mutable_vars)? {
            ControlFlow::ContinueNormal(v) => Ok(v),
            ControlFlow::Return(v) => Ok(v),
            ControlFlow::Break | ControlFlow::ContinueLoop => {
                // break/continue at top level (not inside a loop) is an error
                Err("break/continue used outside of a loop".to_string())
            }
        }
    }

    /// №600/№601 (the audit 25b375e Y-1 repair): the ControlFlow-preserving
    /// variant for the serve lane's top-level block-form if/else branch
    /// walk — see [`NestedStatementOutcome`] for the contract. The
    /// flattening of `eval_statements_with_mutability` cannot tell an
    /// explicit `return` from a plain tail value; this method keeps the
    /// distinction so the branch walk can propagate the sanctioned early
    /// answer (`return respond(...)`) while still discarding plain tail
    /// values (the etalon swallow). break/continue map to the SAME error
    /// `eval_statements_with_mutability` produces (behavior preservation
    /// for every non-Return signal).
    pub fn eval_nested_statement(
        &self,
        stmts: &[Statement],
        env: &mut HashMap<String, Value>,
        mutable_vars: &mut std::collections::HashSet<String>,
    ) -> Result<crate::interpreter::types::NestedStatementOutcome, String> {
        match self.eval_statements_cf(stmts, env, mutable_vars)? {
            ControlFlow::Return(v) => Ok(
                crate::interpreter::types::NestedStatementOutcome::Returned(v),
            ),
            ControlFlow::ContinueNormal(_) => {
                Ok(crate::interpreter::types::NestedStatementOutcome::Completed)
            }
            ControlFlow::Break | ControlFlow::ContinueLoop => {
                // Identical to the eval_statements_with_mutability mapping —
                // break/continue at top level (not inside a loop) is an error.
                Err("break/continue used outside of a loop".to_string())
            }
        }
    }

    /// Наряд №266: shared execution of the memory operations. Used BOTH by the
    /// top-level declarations (Declaration::Memorize/Forget/Relate in `run`)
    /// AND by their statement forms inside pattern/route/hook/tool/test bodies
    /// (Statement::Memorize/Forget/Relate in eval_statements_cf). Same store,
    /// same event stream, same semantics — only the expression environment
    /// differs (top level evaluates against globals; the statement form
    /// evaluates against the caller's local env, so pattern params are
    /// visible: `memorize "user said " + fact`).
    fn exec_memorize(&self, value_str: String, priority: f64) -> Result<(), String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        let embedding = self.embedding_manager.embed(&value_str).unwrap_or_default();
        let _ = lock_or_err(self.memory.lock())?.memorize(MemoryEntry {
            id: None,
            value: value_str.clone(),
            priority,
            timestamp: now,
            decay_rate: 0.01,
            confidence: priority,
            embedding,
            mem_type: String::new(),
        });
        // ADR-0052: emit memory_store event
        let preview = crate::util::safe_byte_truncate(&value_str, 30);
        let mut data = HashMap::new();
        data.insert("key_preview".to_string(), preview.to_string());
        data.insert("priority".to_string(), priority.to_string());
        self.emit_event("memory_store", "system", data, None);
        Ok(())
    }

    /// Наряд №266: shared forget (top-level declaration + statement form).
    fn exec_forget(&self, query_str: String, days: i64) -> Result<(), String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        // Narjad №493, anchor 5: `forget "X" after 0.days` must forget
        // the matching entries regardless of age. The MemoryStore::forget
        // contract is `timestamp < cutoff` (strict; phase76_contract C5
        // pins that an entry stamped at `cutoff` survives). days=0
        // passes `i64::MAX` so every matching entry is forgotten;
        // days>0 keeps the historical `now - days*86400` shape. The
        // matching fix is in memory_ops::forget_tw for the builtin call
        // form `forget("X", days)` — the same reconciliation.
        let cutoff = if days <= 0 {
            i64::MAX
        } else {
            now - (days * 86400)
        };
        lock_or_err(self.memory.lock())?.forget(&query_str, cutoff);
        Ok(())
    }

    /// Наряд №266: shared relate (top-level declaration + statement form).
    fn exec_relate(&self, from_str: String, to_str: String, relation: &str) -> Result<(), String> {
        let _ = lock_or_err(self.kg.lock())?.relate(&from_str, &to_str, relation, 1.0);
        Ok(())
    }
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Internal statement evaluator that returns ControlFlow signals.
    /// This allows break/continue to propagate through nested if/match blocks
    /// up to the nearest each/while loop without being swallowed.
    // №612: pub(crate) — the test harness (interpreter/hooks.rs
    // run_single_test) evaluates test bodies ControlFlow-PRESERVINGLY and
    // must see the Return signal itself, not the flattened Ok(v).
    pub(crate) fn eval_statements_cf(
        &self,
        stmts: &[Statement],
        env: &mut HashMap<String, Value>,
        mutable_vars: &mut std::collections::HashSet<String>,
    ) -> Result<ControlFlow, String> {
        // Phase 7.5: Determine iteration limit based on active sandbox
        let iter_limit = if self.active_sandbox.is_some() {
            Self::SANDBOX_ITER_LIMIT
        } else {
            Self::WHILE_SAFETY_LIMIT
        };

        // Наряд №13: Track the last non-Unit expression value for implicit return.
        let mut last_expr_value = Value::Unit;

        /// Helper: evaluate a sub-block and propagate ControlFlow signals.
        /// Returns Ok(Some(cf)) if the block produced a signal (break/continue/return).
        /// Returns Ok(None) if the block completed normally.
        macro_rules! eval_block {
            ($stmts:expr, $env:expr) => {{
                let cf = self.eval_statements_cf($stmts, $env, mutable_vars)?;
                if cf.is_break() || cf.is_continue() || cf.is_return() {
                    return Ok(cf);
                }
                // Extract the implicit return value
                let v = cf.into_value();
                // №612 (P0 bugfix): the sub-block's tail value REPLACES the
                // running implicit value UNCONDITIONALLY — a sub-block ending
                // in a no-value statement (assignment, binding, loop) produces
                // Unit, and the enclosing value must not leak from before it
                // (the same staleness class the loop arms absorbed).
                last_expr_value = v;
            }};
        }

        for stmt in stmts {
            match stmt {
                Statement::LetBinding {
                    name,
                    value,
                    mutable,
                    ..
                } => {
                    let val = self.eval_expr_with_env(value, env)?;
                    if *mutable {
                        mutable_vars.insert(name.clone());
                    }
                    env.insert(name.clone(), val);
                    // №952: the binding site propagates the label — the
                    // pure walk of the SAME expression (no re-evaluation).
                    let lab = self.label_of_expr(value, 0);
                    self.label_env
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(name.clone(), lab);
                    // №612 (P0 bugfix): a binding statement produces NO value.
                    // The block's implicit-return value (№13) must not leak
                    // from a bare call EARLIER in the block — the stale value
                    // was the poison that turned the first loop iteration
                    // into the last one (the loop arms read a non-Unit
                    // ContinueNormal as an early Return).
                    last_expr_value = Value::Unit;
                }
                Statement::Assign { name, value, .. } => {
                    if !mutable_vars.contains(name) {
                        return Err(format!("cannot assign to immutable variable: {} (use 'let mut {}' to make it mutable)", name, name));
                    }
                    let val = self.eval_expr_with_env(value, env)?;
                    env.insert(name.clone(), val);
                    // №952: the assignment propagates the label too (the
                    // each/while accumulators ride this site — B5).
                    let lab = self.label_of_expr(value, 0);
                    self.label_env
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(name.clone(), lab);
                    // №612: same poison class — an assignment produces no
                    // value; the tail position of a block ending in an
                    // assignment is Unit, never the stale expression value
                    // from before it (the matrix row «завершающее
                    // присваивание значение блока не сбрасывает»).
                    last_expr_value = Value::Unit;
                }
                Statement::Each {
                    variable,
                    iterable,
                    body,
                    ..
                } => {
                    let iter_val = self.eval_expr_with_env(iterable, env)?;
                    let items = match iter_val {
                        Value::List(items) => items,
                        other => {
                            // №479 (ADR-0131): the stable code keeps the
                            // diff-fuzzer's class signature wording-proof.
                            return Err(crate::interpreter::values::coded_error(
                                crate::interpreter::values::CODE_TYPE_MISMATCH,
                                format!("each: expected List, got {}", other.type_name()),
                            ));
                        }
                    };
                    if self.active_sandbox.is_some() && (items.len() as u64) > iter_limit {
                        return Err(format!(
                            "iteration limit exceeded in sandbox: each loop has {} items (limit {})",
                            items.len(), iter_limit
                        ));
                    }
                    for (idx, item) in items.into_iter().enumerate() {
                        if self.active_sandbox.is_some() && (idx as u64) >= iter_limit {
                            return Err(format!(
                                "iteration limit exceeded in sandbox: each loop exceeded {} iterations",
                                iter_limit
                            ));
                        }
                        env.insert(variable.clone(), item);
                        // №952: the loop variable carries the ITERABLE's
                        // label (the conservative element rule — the join
                        // over the elements is the iterable's label).
                        let iter_lab = self.label_of_expr(iterable, 0);
                        self.label_env
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(variable.clone(), iter_lab);
                        let cf = self.eval_statements_cf(body, env, mutable_vars)?;
                        match cf {
                            ControlFlow::Break => break, // absorb Break — loop exits normally
                            ControlFlow::ContinueLoop => continue, // skip to next iteration
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                            ControlFlow::ContinueNormal(_) => {
                                // №612 (P0 bugfix): the body's implicit value is
                                // DISCARDED — a bare call in the body (the last
                                // statement of the body block) never terminates
                                // the loop and never becomes a Return from the
                                // enclosing function. The pre-№612 behavior
                                // returned the first body value as an early
                                // Return: 1 iteration out of 3, the tail after
                                // the loop silently cut, and — in test bodies —
                                // a VACUOUS green (the harness accepted the
                                // fabricated Return as success, asserts never
                                // ran).
                            }
                        }
                    }
                    // №612: the loop statement itself produces no value — the
                    // enclosing block's implicit value is reset (a bare call
                    // BEFORE the loop must not leak through it as the tail
                    // value).
                    last_expr_value = Value::Unit;
                }
                // Наряд №17.3: each i, item in list { ... }
                Statement::EachWithIndex {
                    index_var,
                    item_var,
                    iterable,
                    body,
                    ..
                } => {
                    let iter_val = self.eval_expr_with_env(iterable, env)?;
                    let items = match iter_val {
                        Value::List(items) => items,
                        other => {
                            // №479 (ADR-0131): the stable code keeps the
                            // diff-fuzzer's class signature wording-proof.
                            return Err(crate::interpreter::values::coded_error(
                                crate::interpreter::values::CODE_TYPE_MISMATCH,
                                format!("each: expected List, got {}", other.type_name()),
                            ));
                        }
                    };
                    if self.active_sandbox.is_some() && (items.len() as u64) > iter_limit {
                        return Err(format!(
                            "iteration limit exceeded in sandbox: each loop has {} items (limit {})",
                            items.len(), iter_limit
                        ));
                    }
                    for (idx, item) in items.into_iter().enumerate() {
                        if self.active_sandbox.is_some() && (idx as u64) >= iter_limit {
                            return Err(format!(
                                "iteration limit exceeded in sandbox: each loop exceeded {} iterations",
                                iter_limit
                            ));
                        }
                        env.insert(index_var.clone(), Value::Float(idx as f64));
                        env.insert(item_var.clone(), item);
                        // №952: the item variable carries the iterable's
                        // label (the index is a public position).
                        let iter_lab = self.label_of_expr(iterable, 0);
                        self.label_env
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .insert(item_var.clone(), iter_lab);
                        let cf = self.eval_statements_cf(body, env, mutable_vars)?;
                        match cf {
                            ControlFlow::Break => break, // absorb Break — loop exits normally
                            ControlFlow::ContinueLoop => continue,
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                            ControlFlow::ContinueNormal(_) => {
                                // №612: the body's implicit value is DISCARDED
                                // (see the Each arm) — a bare call in the body
                                // never terminates the loop and never becomes
                                // an early Return.
                            }
                        }
                    }
                    // №612: the loop statement produces no value (see the
                    // Each arm).
                    last_expr_value = Value::Unit;
                }
                Statement::While {
                    condition, body, ..
                } => {
                    let mut iterations: u64 = 0;
                    loop {
                        if iterations >= iter_limit {
                            if self.active_sandbox.is_some() {
                                return Err(format!(
                                    "iteration limit exceeded in sandbox: while loop exceeded {} iterations",
                                    iter_limit
                                ));
                            } else {
                                return Err(format!(
                                    "while loop exceeded safety limit of {} iterations",
                                    Self::WHILE_SAFETY_LIMIT
                                ));
                            }
                        }
                        let cond_val = self.eval_expr_with_env(condition, env)?;
                        if !cond_val.as_bool()? {
                            break;
                        }
                        let cf = self.eval_statements_cf(body, env, mutable_vars)?;
                        match cf {
                            ControlFlow::Break => break,
                            ControlFlow::ContinueLoop => {
                                iterations += 1;
                                continue;
                            }
                            ControlFlow::Return(v) => return Ok(ControlFlow::Return(v)),
                            ControlFlow::ContinueNormal(_) => {
                                // №612: the body's implicit value is DISCARDED
                                // (see the Each arm) — a bare call in the body
                                // never terminates the loop and never becomes
                                // an early Return.
                            }
                        }
                        iterations += 1;
                    }
                    // №612: the loop statement produces no value (see the
                    // Each arm).
                    last_expr_value = Value::Unit;
                }
                Statement::IfElseBlock {
                    condition,
                    then_body,
                    else_ifs,
                    else_body,
                    ..
                } => {
                    let cond_val = self.eval_expr_with_env(condition, env)?;
                    if cond_val.as_bool()? {
                        eval_block!(then_body, env);
                    } else {
                        let mut matched = false;
                        for (ei_cond, ei_body) in else_ifs {
                            let ei_val = self.eval_expr_with_env(ei_cond, env)?;
                            if ei_val.as_bool()? {
                                eval_block!(ei_body, env);
                                matched = true;
                                break;
                            }
                        }
                        if !matched {
                            if let Some(eb) = else_body {
                                eval_block!(eb, env);
                            }
                        }
                    }
                }
                Statement::Return { value: expr, .. } => {
                    let val = self.eval_expr_with_env(expr, env)?;
                    return Ok(ControlFlow::Return(val));
                }
                Statement::IfThen {
                    condition: cond,
                    body,
                    ..
                } => {
                    let cond_val = self.eval_expr_with_env(cond, env)?;
                    if cond_val.as_bool()? {
                        eval_block!(body, env);
                    }
                }
                Statement::Match {
                    scrutinee,
                    ref arms,
                    ref else_body,
                    ..
                } => {
                    let scrutinee_val = self.eval_expr_with_env(scrutinee, env)?;
                    let mut matched = false;
                    for arm in arms {
                        // №369: matching now goes through the SHARED
                        // ast::MatchArm predicates (identical semantics —
                        // the logic moved verbatim so the VM runs the same
                        // code; the old inline unwrap_or_default() could
                        // only turn an impossible Err into false).
                        let arm_matches = match arm {
                            MatchArm::Compare(_, threshold, _) => {
                                let threshold_val = self.eval_expr_with_env(threshold, env)?;
                                arm.matches_value(&scrutinee_val, &threshold_val)
                            }
                            _ => arm.matches_value(&scrutinee_val, &Value::Unit),
                        };
                        if arm_matches {
                            matched = true;
                            eval_block!(arm.body(), env);
                            break;
                        }
                    }
                    if !matched {
                        if let Some(eb) = else_body {
                            eval_block!(eb, env);
                        }
                    }
                }
                // Наряд №17: break statement
                Statement::Break => return Ok(ControlFlow::Break),
                // Наряд №17: continue statement
                Statement::Continue => return Ok(ControlFlow::ContinueLoop),
                // Наряд №266: memory ops as statements — identical semantics to
                // the top-level declarations (shared exec_* helpers), but the
                // value/query expressions are evaluated in the CURRENT statement
                // environment (pattern params and locals are visible).
                Statement::Memorize(m) => {
                    let value_str = match self.eval_expr_with_env(&m.value, env)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.exec_memorize(value_str, m.priority)?;
                }
                Statement::Forget(f) => {
                    let query_str = match self.eval_expr_with_env(&f.query, env)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.exec_forget(query_str, f.days)?;
                }
                Statement::Relate(r) => {
                    let from_str = match self.eval_expr_with_env(&r.from, env)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let to_str = match self.eval_expr_with_env(&r.to, env)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.exec_relate(from_str, to_str, &r.relation)?;
                }
                Statement::ExprStmt { expr, .. } => {
                    let val = self.eval_expr_with_env(expr, env)?;
                    // Наряда-26 P0-2: respond() as early return.
                    // When an ExprStmt produces HttpResponse inside any block (if/while/match/route),
                    // propagate it as Return so the server can catch it and stop processing.
                    if let Value::HttpResponse { .. } = &val {
                        return Ok(ControlFlow::Return(val));
                    }
                    if !matches!(val, Value::Unit) {
                        last_expr_value = val;
                    }
                }
            }
        }
        Ok(ControlFlow::ContinueNormal(last_expr_value))
    }

    pub fn eval_expr(&self, expr: &Expr) -> Result<Value, String> {
        self.eval_expr_with_env(expr, &self.variables)
    }
    #[allow(clippy::wildcard_enum_match_arm)] // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
                                              // №567: pub for the metalogos-server transport (see eval_statements).
    pub fn eval_expr_with_env(
        &self,
        expr: &Expr,
        env: &HashMap<String, Value>,
    ) -> Result<Value, String> {
        match expr {
            Expr::StringLit { value: s, .. } => Ok(Value::String(s.clone())),
            Expr::FloatLit { value: f, .. } => Ok(Value::Float(*f)),
            Expr::BoolLit { value: b, .. } => Ok(Value::Bool(*b)),
            // Наряд №332 (ADR-0164): HandleSource/ProvBind runtime — the
            // tree-walking evaluator reaches the SAME dispatch functions
            // the VM's compiled lowering uses (store + origin decls;
            // camera kind is a loud PARKED boundary).
            Expr::HandleSource { origin, .. } => {
                let mut store = self
                    .media_store
                    .lock()
                    .map_err(|e| format!("media store poisoned: {}", e))?;
                let args = vec![Value::String(origin.clone())];
                crate::builtins::media_source_capture_dispatch(
                    &mut store,
                    &self.origin_decls,
                    &args,
                )
            }
            Expr::ProvBind { origin, inner, .. } => {
                let handle = self.eval_expr_with_env(inner, env)?;
                let mut store = self
                    .media_store
                    .lock()
                    .map_err(|e| format!("media store poisoned: {}", e))?;
                let args = vec![Value::String(origin.clone()), handle];
                crate::builtins::media_bind_origin_dispatch(&mut store, &self.origin_decls, &args)
            }
            Expr::List { items: exprs, .. } => {
                let mut items = Vec::new();
                for expr in exprs {
                    items.push(self.eval_expr_with_env(expr, env)?);
                }
                Ok(Value::List(items))
            }
            Expr::StructLit { fields, .. } => {
                let mut resolved = std::collections::HashMap::new();
                for (k, v) in fields {
                    resolved.insert(k.clone(), self.eval_expr_with_env(v, env)?);
                }
                Ok(Value::Struct {
                    type_name: "Struct".to_string(),
                    fields: resolved,
                })
            }
            // Наряд №14 P0-3: block if/else as expression
            Expr::BlockIfElse {
                condition,
                ref then_body,
                ref else_ifs,
                ref else_body,
                ..
            } => {
                let cond_val = self.eval_expr_with_env(condition, env)?;
                if cond_val.as_bool()? {
                    let mut local_env = env.clone();
                    return self.eval_statements(then_body, &mut local_env);
                }
                for (ei_cond, ei_body) in else_ifs {
                    let ei_val = self.eval_expr_with_env(ei_cond, env)?;
                    if ei_val.as_bool()? {
                        let mut local_env = env.clone();
                        return self.eval_statements(ei_body, &mut local_env);
                    }
                }
                if let Some(eb) = else_body {
                    let mut local_env = env.clone();
                    return self.eval_statements(eb, &mut local_env);
                }
                Ok(Value::Unit)
            }
            // №369: match as expression — first-class value (ADR-0141 Stage 1.1).
            // Value = last non-Unit expression of the matched arm's body
            // (REFERENCE §Match contract). Mirrors Expr::BlockIfElse (№14
            // P0-3): block bodies evaluate against a CLONED local env (the
            // value context does not leak lets — documented divergence from
            // the statement-form match, which shares env); `return` inside
            // an arm body is captured as the block value (same as
            // BlockIfElse — the expression channel cannot carry a control
            // signal). Arm matching + comparison use the SHARED
            // `ast::MatchArm` predicates — the same code the VM runs.
            Expr::MatchExpr {
                scrutinee,
                ref arms,
                ref else_body,
                ..
            } => {
                let scrutinee_val = self.eval_expr_with_env(scrutinee, env)?;
                let mut matched = false;
                let mut result = Value::Unit;
                for arm in arms {
                    let arm_matches = match arm {
                        MatchArm::Compare(_, threshold, _) => {
                            let threshold_val = self.eval_expr_with_env(threshold, env)?;
                            arm.matches_value(&scrutinee_val, &threshold_val)
                        }
                        _ => arm.matches_value(&scrutinee_val, &Value::Unit),
                    };
                    if arm_matches {
                        matched = true;
                        let mut local_env = env.clone();
                        result = self.eval_statements(arm.body(), &mut local_env)?;
                        break;
                    }
                }
                if !matched {
                    if let Some(eb) = else_body {
                        let mut local_env = env.clone();
                        result = self.eval_statements(eb, &mut local_env)?;
                    }
                }
                Ok(result)
            }
            // Наряд №14 P1-4: try expression — catch errors.
            // №374 (ADR-0142 candidate (б)): the result is STRUCTURED —
            // Struct { ok: Bool, value: Value, error: Unit | Struct{code,message} } —
            // the error information is no longer discarded as a bare Unit.
            // The shape is built by the shared `try_result_struct` so the TW
            // and VM results cannot diverge.
            Expr::Try { expr: inner, .. } => match self.eval_expr_with_env(inner, env) {
                Ok(val) => Ok(crate::interpreter::values::try_result_struct(
                    true, val, None,
                )),
                Err(e) => {
                    // №385 (ADR-0169): the SAME shared classifier as the VM —
                    // one error string, one code, both backends.
                    eprintln!("[try] caught error: {}", e);
                    Ok(crate::interpreter::values::try_result_struct(
                        false,
                        Value::Unit,
                        Some((
                            crate::interpreter::values::stable_try_error_code(&e).to_string(),
                            e,
                        )),
                    ))
                }
            },
            Expr::IfElse {
                condition: cond,
                then_branch: then_br,
                else_branch: else_br,
                ..
            } => {
                let cond_val = self.eval_expr_with_env(cond, env)?;
                if cond_val.as_bool()? {
                    self.eval_expr_with_env(then_br, env)
                } else {
                    self.eval_expr_with_env(else_br, env)
                }
            }
            Expr::Ident { name, .. } => env
                .get(name)
                .cloned()
                .or_else(|| self.variables.get(name).cloned())
                .ok_or_else(|| {
                    // №479 (ADR-0131): stable diagnostic code at the origin —
                    // the diff-fuzzer's class signature compares codes, not prose.
                    crate::interpreter::values::coded_error(
                        crate::interpreter::values::CODE_UNDEFINED_VARIABLE,
                        format!("undefined variable: {}", name),
                    )
                }),
            Expr::FieldAccess {
                object: base,
                field,
                ..
            } => {
                let base_val = self.eval_expr_with_env(base, env)?;
                base_val.get_field(field).cloned()
            }
            Expr::IndexAccess {
                object: base,
                index,
                ..
            } => {
                let base_val = self.eval_expr_with_env(base, env)?;
                let idx_val = self.eval_expr_with_env(index, env)?;
                match (&base_val, &idx_val) {
                    (Value::List(items), Value::Float(f)) => {
                        let idx = *f as isize;
                        if idx < 0 {
                            let idx = items.len().wrapping_sub((-idx) as usize);
                            items
                                .get(idx)
                                .cloned()
                                .ok_or_else(|| format!("list index out of bounds: {}", idx))
                        } else {
                            items
                                .get(idx as usize)
                                .cloned()
                                .ok_or_else(|| format!("list index out of bounds: {}", idx))
                        }
                    }
                    (Value::Struct { fields, .. }, Value::String(key)) => fields
                        .get(key)
                        .cloned()
                        .ok_or_else(|| format!("struct has no field '{}'", key)),
                    (Value::String(s), Value::Float(f)) => {
                        let idx = *f as isize;
                        if idx < 0 {
                            // Unicode-aware: use chars().count() for character length, not s.len() (bytes)
                            let char_len = s.chars().count();
                            let abs_idx = char_len.wrapping_sub((-idx) as usize);
                            Ok(Value::String(
                                s.chars().nth(abs_idx).unwrap_or('\0').to_string(),
                            ))
                        } else {
                            Ok(Value::String(
                                s.chars().nth(idx as usize).unwrap_or('\0').to_string(),
                            ))
                        }
                    }
                    _ => Err(format!(
                        "index access: expected List[Int] or Struct[String], got {}[{}]",
                        base_val.type_name(),
                        idx_val.type_name()
                    )),
                }
            }
            Expr::QualifiedCall {
                module,
                function,
                args,
                ..
            } => {
                // №952: the same pre-eval gate on the qualified path (the
                // tool-namespace sinks and the request-egress family).
                // №953 × №952: `--allow-unchecked` (the loud banner already
                // fired) silences the second line on the qualified path too —
                // the opt-out contract is "NO gates for this test run".
                if !self.runtime_label_gate_off
                    && crate::runtime_labels::is_gated_dispatch(function)
                {
                    let arg_labels: Vec<crate::labels::Label> =
                        args.iter().map(|a| self.label_of_expr(a, 0)).collect();
                    crate::runtime_labels::gate_labels_only(
                        function,
                        &arg_labels,
                        self.egress_advisory,
                    )?;
                }
                let mut eval_args = Vec::new();
                for arg in args {
                    eval_args.push(self.eval_expr_with_env(arg, env)?);
                }
                // Verify the module namespace was imported
                if !self.module_namespaces.contains_key(module) {
                    return Err(format!(
                        "undefined module: '{}' (did you import it?)",
                        module
                    ));
                }
                // Patterns from imported modules are merged into self.patterns.
                // Resolve as if it were a regular FnCall with the function name.
                // Check builtins first
                // Наряд №7 — query/db_execute need db_conn (intercept before generic builtin)
                // №466: the bodies live in the shared live module
                // (src/db_ops.rs); this site keeps its exact dispatch order.
                if function == crate::db_ops::NAME_QUERY {
                    return crate::db_ops::query_tw(&self.db_conn, &eval_args);
                }
                if function == crate::db_ops::NAME_DB_EXECUTE {
                    return crate::db_ops::db_execute(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    );
                }
                // Naryad #390 (ADR-0155): the granted destructive-SQL
                // action — intercepted like db_execute (needs db_conn);
                // runtime gates live in src/grants.rs.
                if function == crate::db_ops::NAME_DB_EXECUTE_WITH_GRANT {
                    // Наряд №392: a grant refusal (GRANT_*) is a runtime
                    // deny event — the on_deny handler for the db class
                    // handles it (degraded Unit); without a handler the
                    // loud typed error is unchanged.
                    return match crate::db_ops::db_execute_with_grant(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    ) {
                        Err(e) if e.starts_with("GRANT_") => {
                            let handled = self.fire_on_deny(crate::deny::DenyEventArgs {
                                reason: "IRREVERSIBLE_NO_GRANT".into(),
                                class: "db".into(),
                                sink: crate::db_ops::SINK_DB_EXECUTE_WITH_GRANT.into(),
                                argument: "sql".into(),
                                label: "bottom".into(),
                                line: 0.0,
                                human: e.clone(),
                            })?;
                            if handled {
                                Ok(Value::Unit)
                            } else {
                                Err(e)
                            }
                        }
                        other => other,
                    };
                }
                if function == crate::audit_ops::NAME_DENY_EVENT
                    || function == crate::audit_ops::NAME_DENY_REASON
                {
                    // Наряд №392: the DenyEvent surface — handler-scoped,
                    // runtime-constructed. The analyzer blocks usage
                    // outside a handler at compile time; this runtime
                    // gate is the second half of the double protection.
                    // №466 group 5: the body lives in the shared live
                    // module (src/audit_ops.rs); this site keeps its
                    // exact dispatch position and its per-backend
                    // accessor (take_deny_event).
                    let event = self.take_deny_event()?;
                    return Ok(crate::audit_ops::deny_event_or_reason(function, event));
                }
                if function == crate::runtime_ops::NAME_INSPECT {
                    return self.invoke_inspect(&eval_args);
                }
                if let Some(builtin_fn) = self.builtins.get(function) {
                    // Phase 7.5: Sandbox enforcement — filesystem isolation
                    if let Some(ref sb) = self.active_sandbox {
                        if sb.forbidden.iter().any(|f| f == "filesystem") {
                            if matches!(
                                function.as_str(),
                                "read_file"
                                    | "write_file"
                                    | "append_file"
                                    | "delete_file"
                                    | "file_exists"
                                    | "list_dir"
                            ) {
                                return Err(format!(
                                    "filesystem access forbidden in sandbox '{}'",
                                    sb.name
                                ));
                            }
                            // Наряд №17 Г.2: also enforce exec() in sandbox
                            if function == crate::runtime_ops::NAME_EXEC {
                                return Err(format!("exec() forbidden in sandbox '{}'", sb.name));
                            }
                        }
                    }
                    // №845 (ADR-0203 §2.4): the capability decision BEFORE
                    // the action (the QualifiedCall expression path — the
                    // same contract as the invoke flow-step site above).
                    if let Err(e) =
                        crate::capability::authorize_call(function, &self.capability_permits)
                    {
                        let handled = self.fire_on_deny(crate::deny::DenyEventArgs {
                            reason: "IRREVERSIBLE_NO_GRANT".into(),
                            class: crate::audit::sink_kind(function).into(),
                            sink: function.clone(),
                            argument: "call".into(),
                            label: "bottom".into(),
                            line: 0.0,
                            human: e.clone(),
                        })?;
                        if handled {
                            return Ok(Value::Unit);
                        }
                        return Err(e);
                    }
                    // O-2: Fire on_write hooks before mutating builtins
                    if Self::is_write_builtin(function) {
                        self.fire_on_write_hooks(function, &eval_args);
                    }
                    return builtin_fn(&eval_args);
                }
                // Look up compiled pattern.
                // ADR-0054: For tool namespaces, use qualified key "module.function".
                // For import namespaces, patterns are already merged flat under their function name.
                let namespace = self.module_namespaces.get(module).map(|s| s.as_str());
                let is_tool = namespace.is_some_and(|ns| ns.starts_with("tool:"));
                let qualified_key = format!("{}.{}", module, function);
                let pattern = if is_tool {
                    self.pattern_lookup(&qualified_key).ok_or_else(|| {
                        format!("undefined method '{}' in tool '{}'", function, module)
                    })?
                } else {
                    match self.pattern_lookup(function) {
                        Some(p) => p,
                        None => {
                            return Err(format!(
                                "undefined pattern '{}' in module '{}'",
                                function, module
                            ))
                        }
                    }
                };
                if eval_args.len() != pattern.params.len() {
                    return Err(format!(
                        "pattern {} expects {} arguments, got {}",
                        function,
                        pattern.params.len(),
                        eval_args.len()
                    ));
                }
                let mut local_env = self.bind_and_collapse(&pattern.params, &eval_args)?;
                self.invoke_pattern_with_hooks(function, &eval_args, || {
                    self.eval_statements(&pattern.body, &mut local_env)
                })
            }
            Expr::FnCall { name, args, .. } => {
                // №952: the runtime value-label gate BEFORE any intercept —
                // the intercepted builtins (print/http_get/kv_*) bypass the
                // generic registry site below, so the gate lives at the arm
                // head (the walk is pure: no re-evaluation, no side effects).
                // №953 × №952: the arm head is THE main gate entry — the
                // `--allow-unchecked` opt-out must silence it here too (the
                // contract: NO gates for this test run; the banner is the
                // witness, the leak pins fail on their own asserts).
                // №982: the walk's labels are captured here and, after
                // the arguments are evaluated, feed the store-label
                // sidecar's record — the arm head is the ONE point where
                // both halves exist (the pre-eval gate below sees only
                // labels; the registry site sees only values).
                let gate_arg_labels: Option<Vec<crate::labels::Label>> = if !self
                    .runtime_label_gate_off
                    && crate::runtime_labels::is_gated_dispatch(name)
                {
                    let arg_labels: Vec<crate::labels::Label> =
                        args.iter().map(|a| self.label_of_expr(a, 0)).collect();
                    crate::runtime_labels::gate_labels_only(
                        name,
                        &arg_labels,
                        self.egress_advisory,
                    )?;
                    Some(arg_labels)
                } else {
                    None
                };
                let mut eval_args = Vec::new();
                for (i, arg) in args.iter().enumerate() {
                    // Наряд №115: render(TemplateName, ...) — bare Ident is the template name
                    if name == "render" && i == 0 {
                        if let Expr::Ident { name: n, .. } = arg {
                            eval_args.push(Value::String(n.clone()));
                            continue;
                        }
                    }
                    // Наряд №179b: reflex_train(Model, ...) and reflex_predict(Model, ...) —
                    // bare Ident is the model name, resolved via reflex_names → Value::Reflex(id).
                    // This mirrors the render() pattern: the Ident is NOT a runtime variable
                    // lookup — it's a compile-time reference to a top-level declaration.
                    if (name == crate::reflex_ops::NAME_REFLEX_TRAIN
                        || name == crate::reflex_ops::NAME_REFLEX_PREDICT)
                        && i == 0
                    {
                        if let Expr::Ident { name: n, .. } = arg {
                            if let Some(id) = self.reflex_names.get(n) {
                                eval_args.push(Value::Reflex(*id));
                                continue;
                            }
                            return Err(format!(
                                "reflex_train/predict: model '{}' not declared (no matching `reflex {} {{ ... }}` block)",
                                n, n
                            ));
                        }
                    }
                    // Наряд №180: reflex_save(Model, ...) — same bare-Ident
                    // resolution. reflex_load takes a String name, so no
                    // special-case needed for it (regular expr eval handles
                    // string literals and variable lookups).
                    if name == crate::reflex_ops::NAME_REFLEX_SAVE && i == 0 {
                        if let Expr::Ident { name: n, .. } = arg {
                            if let Some(id) = self.reflex_names.get(n) {
                                eval_args.push(Value::Reflex(*id));
                                continue;
                            }
                            return Err(format!(
                                "reflex_save: model '{}' not declared (no matching `reflex {} {{ ... }}` block)",
                                n, n
                            ));
                        }
                    }
                    // Наряд №187: reflex_metrics(Model) — same bare-Ident
                    // resolution as reflex_predict. reflex_list takes no
                    // args, so no special-case needed for it.
                    if name == crate::reflex_ops::NAME_REFLEX_METRICS && i == 0 {
                        if let Expr::Ident { name: n, .. } = arg {
                            if let Some(id) = self.reflex_names.get(n) {
                                eval_args.push(Value::Reflex(*id));
                                continue;
                            }
                            return Err(format!(
                                "reflex_metrics: model '{}' not declared (no matching `reflex {} {{ ... }}` block)",
                                n, n
                            ));
                        }
                    }
                    // Наряд №825: attest_verify(Model) — the same bare-Ident
                    // resolution (the reflex-group marshaling shape).
                    if name == crate::builtins::NAME_ATTEST_VERIFY && i == 0 {
                        if let Expr::Ident { name: n, .. } = arg {
                            if let Some(id) = self.reflex_names.get(n) {
                                eval_args.push(Value::Reflex(*id));
                                continue;
                            }
                            return Err(format!(
                                "attest_verify: model '{}' not declared (no matching `reflex {} {{ ... }}` block)",
                                n, n
                            ));
                        }
                    }
                    // Наряд №193: reflex_generate(ModelName, ...) — same bare-Ident resolution.
                    if name == crate::reflex_ops::NAME_REFLEX_GENERATE && i == 0 {
                        if let Expr::Ident { name: n, .. } = arg {
                            if let Some(id) = self.reflex_names.get(n) {
                                eval_args.push(Value::Reflex(*id));
                                continue;
                            }
                            return Err(format!(
                                "reflex_generate: model '{}' not declared (no matching `reflex_gen {} {{ ... }}` block)",
                                n, n
                            ));
                        }
                    }
                    eval_args.push(self.eval_expr_with_env(arg, env)?);
                }

                // №982: the store-label sidecar's record — both halves
                // exist here: the walk's labels (captured at the arm
                // head) and the evaluated values (the keys). The
                // store-write names record what went IN; the read-back
                // consults the same table (the lookups ride
                // `source_return_label` on the VM and
                // `store_lookup_recorded` in this walk's arm). Recording
                // only — the clearance check above is unchanged.
                if let Some(labels) = &gate_arg_labels {
                    crate::runtime_labels::record_store_write(name, &eval_args, labels);
                }

                // Наряд №179b: reflex_train / reflex_predict need interpreter
                // state (reflex_registry), so dispatch via &self invoke methods
                // that use the Mutex-protected registry (same pattern as
                // invoke_recall / invoke_memorize_fn).
                if name == crate::reflex_ops::NAME_REFLEX_TRAIN {
                    return self.invoke_reflex_train(eval_args);
                }
                if name == crate::reflex_ops::NAME_REFLEX_PREDICT {
                    return self.invoke_reflex_predict(eval_args);
                }
                // Наряд №180: reflex_save / reflex_load — persistence (ADR-0116).
                // Need both the registry (Mutex-protected) and the SQLite
                // persist path (from `memory { persist: "..." }`).
                if name == crate::reflex_ops::NAME_REFLEX_SAVE {
                    return self.invoke_reflex_save(eval_args);
                }
                if name == crate::reflex_ops::NAME_REFLEX_LOAD {
                    return self.invoke_reflex_load(eval_args);
                }
                // Наряд №187: reflex_metrics / reflex_list — introspection.
                if name == crate::reflex_ops::NAME_REFLEX_METRICS {
                    return self.invoke_reflex_metrics(eval_args);
                }
                if name == crate::reflex_ops::NAME_REFLEX_LIST {
                    return self.invoke_reflex_list(eval_args);
                }
                // Наряд №825 (ADR-0200): attest_verify — read-only
                // provenance verification (tier experimental, поправка (г)).
                if name == crate::builtins::NAME_ATTEST_VERIFY {
                    return self.invoke_attest_verify(eval_args);
                }
                // №947 (ADR-0223, W3 §13.12): spec_of — expression path,
                // the same shared dispatch as the flow-path arm above (the
                // read-only accessor over the interpreter's own spec
                // registry).
                if name == crate::builtins::NAME_SPEC_OF {
                    let reg = self
                        .spec_registry
                        .lock()
                        .map_err(|e| format!("spec registry poisoned: {}", e))?;
                    return crate::builtins::attest::spec_of_dispatch(&reg, &eval_args);
                }
                // №1072 (DR-1, issue #2233): sim_env_run — the expression
                // path twin of the flow-path arm above (the same
                // invoke_sim_env_run the VM mirrors in its CallBuiltin arm).
                if name == crate::builtins::sim_env::NAME_SIM_ENV_RUN {
                    return self.invoke_sim_env_run(&eval_args);
                }
                // №1123 (issue #2335, ADR-0240 §2): pattern_compile — the
                // expression-path twin of the flow-path arm above (the
                // same shared dispatch the VM mirrors in its CallBuiltin
                // arm). Feature-gated: the DEFAULT build falls to the
                // fail-closed registry stub.
                #[cfg(feature = "rsi-intercepts")]
                if name == crate::builtins::pattern_compile::NAME_PATTERN_COMPILE {
                    return crate::builtins::pattern_compile::pattern_compile_dispatch(
                        &|n: &str| {
                            self.sandboxes.get(n).map(|d| {
                                crate::builtins::pattern_compile::SandboxContract {
                                    name: d.name.clone(),
                                    allowed: d.allowed.clone(),
                                    forbidden: d.forbidden.clone(),
                                    timeout: d.timeout,
                                }
                            })
                        },
                        &self.compile_archive,
                        // №1125 (issue #2337, ADR-0240 §2/§4): the
                        // retention store — the expression-path twin of
                        // the flow-path arm.
                        &self.pattern_candidates,
                        // №1124 (issue #2336, ADR-0240 §3): the
                        // cross-generation I2/S ratchet floor — the
                        // running program's category meets (the
                        // expression-path twin of the flow-path arm).
                        &self.clearance_meets,
                        &eval_args,
                    );
                }
                // №1122 (issue #2334, ADR-0240 §2): pattern_source — the
                // expression-path twin of the flow-path arm above (the
                // same shared dispatch the VM mirrors in its CallBuiltin
                // arm). Feature-gated: the DEFAULT build falls through to
                // the fail-closed registry stub.
                #[cfg(feature = "rsi-intercepts")]
                if name == crate::builtins::pattern_source::NAME_PATTERN_SOURCE {
                    return crate::builtins::pattern_source::pattern_source_dispatch(
                        &self.learnable_patterns,
                        &eval_args,
                    );
                }
                // №1125 (issue #2337, ADR-0240 §2/§4): pattern_promote —
                // the expression-path twin of the flow-path arm above
                // (the same shared core + the TW swap the VM mirrors in
                // its CallBuiltin arm). Feature-gated: the DEFAULT build
                // falls to the fail-closed registry stub.
                #[cfg(feature = "rsi-intercepts")]
                if name == crate::builtins::pattern_promote::NAME_PATTERN_PROMOTE {
                    return self.pattern_promote_arm(&eval_args);
                }
                // №1126: the expression-path twin (the same arm).
                #[cfg(feature = "rsi-intercepts")]
                if name == crate::builtins::gate_report::NAME_GATE_REPORT {
                    return self.gate_report_arm(&eval_args);
                }
                // №1127: the expression-path twin (the same arm).
                #[cfg(feature = "rsi-intercepts")]
                if name == crate::builtins::gate_charge::NAME_GATE_CHARGE {
                    return self.gate_charge_arm(&eval_args);
                }
                // Наряд №193: reflex_generate — text generation (ADR-0120).
                if name == crate::reflex_ops::NAME_REFLEX_GENERATE {
                    return self.invoke_reflex_generate(eval_args);
                }

                // Наряд №240 (Vision R4.2): vision_generate / vision_list /
                // vision_export — need interpreter state (vision_decls,
                // vision_registry Mutex). Dispatch functions in
                // src/builtins/vision.rs are shared with the VM (лекало
                // reflex_train/reflex_predict).
                if name == crate::media_ops::VISION_GENERATE {
                    let mut reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    return crate::builtins::vision_generate_dispatch(
                        &self.vision_decls,
                        &mut reg,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::VISION_LIST {
                    let reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    return crate::builtins::vision_list_dispatch(&reg, &eval_args);
                }
                if name == crate::media_ops::VISION_EXPORT {
                    let reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    return crate::builtins::vision_export_dispatch(&reg, &eval_args);
                }
                // Наряд №241 (R5, Block 2.1): raw opt-out interception.
                if name == crate::media_ops::VISION_EXPORT_RAW {
                    let reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    return crate::builtins::vision_export_raw_dispatch(&reg, &eval_args);
                }
                // Наряд №331 (ADR-0162): unified media layer — expression
                // path interception (лекало vision_export_raw above). The
                // same shared dispatches as the statement path keep the
                // two evaluation routes identical.
                if name == crate::media_ops::MEDIA_STORE_IMAGE {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_store_dispatch(
                        &mut store,
                        crate::media::MediaKind::Image,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_STORE_AUDIO {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_store_dispatch(
                        &mut store,
                        crate::media::MediaKind::Audio,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_STORE_VIDEO_FRAME {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_store_dispatch(
                        &mut store,
                        crate::media::MediaKind::VideoFrame,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_STORE_VIDEO_SEGMENT {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_store_dispatch(
                        &mut store,
                        crate::media::MediaKind::VideoSegment,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_SAVE {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_save_dispatch(&store, &eval_args);
                }
                // №599 (ADR-0182 §3.3 step 1): the Image media-input
                // bridge — expression path, the same shared dispatches as
                // the statement path above (лекало MEDIA_SAVE).
                if name == crate::media_ops::VISION_UNDERSTAND {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::vision_understand_dispatch(&store, &eval_args);
                }
                if name == crate::media_ops::OCR_EXTRACT {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::ocr_extract_dispatch(&store, &eval_args);
                }
                // №938 (ADR-0182 §3.3 step 2): the Audio media-input
                // bridge — expression path, the same shared dispatches as
                // the statement path above (лекало MEDIA_SAVE).
                if name == crate::media_ops::STT_TRANSCRIBE {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::stt_transcribe_dispatch(&store, &eval_args);
                }
                if name == crate::media_ops::OMNI_ASK {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::omni_ask_dispatch(&store, &eval_args);
                }
                // №939 (ADR-0182 §3.3 step 3) + №945 (ADR-0182 §7.3): the
                // video media-input bridge — expression path, the same
                // shared dispatch as the statement path above (лекало
                // MEDIA_SAVE); the builtin's own `video` gate applies to
                // the whole step.
                #[cfg(feature = "video")]
                if name == crate::media_ops::VIDEO_UNDERSTAND {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::video_understand_dispatch(&store, &eval_args);
                }
                // №397 (kitchen-camera e2e): consent as a RUNTIME
                // credential — expression path, the same shared dispatches
                // (the runtime twin of the static consented-egress rule).
                // №466: the name literals are spelled in the shared live
                // module (src/session_ops.rs), referenced here by constant.
                if name == crate::session_ops::NAME_CONSENT_GRANT {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::consent::consent_grant_dispatch(
                        &mut store, &eval_args,
                    );
                }
                if name == crate::session_ops::NAME_CONSENT_REVOKE {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::consent::consent_revoke_dispatch(
                        &mut store, &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_RETAIN {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_retain_dispatch(&mut store, &eval_args);
                }
                if name == crate::media_ops::MEDIA_RELEASE {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_release_dispatch(&mut store, &eval_args);
                }
                if name == crate::media_ops::MEDIA_META {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_meta_dispatch(&store, &eval_args);
                }
                // №337 (ADR-0166 §2.4): the in-program provenance read.
                if name == crate::media_ops::MEDIA_MANIFEST {
                    let store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_manifest_dispatch(&store, &eval_args);
                }
                // Наряд №332 (ADR-0164): HandleSource/ProvBind runtime,
                // expression path.
                if name == crate::media_ops::MEDIA_SOURCE_CAPTURE {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_source_capture_dispatch(
                        &mut store,
                        &self.origin_decls,
                        &eval_args,
                    );
                }
                if name == crate::media_ops::MEDIA_BIND_ORIGIN {
                    let mut store = self
                        .media_store
                        .lock()
                        .map_err(|e| format!("media store poisoned: {}", e))?;
                    return crate::builtins::media_bind_origin_dispatch(
                        &mut store,
                        &self.origin_decls,
                        &eval_args,
                    );
                }
                // Наряд №242 (R6.1): SQLite persistence — same state-
                // carrying interception, expression path; the dispatch
                // also receives the interpreter's db connection (opened
                // by the `db { url: ... }` declaration).
                if name == crate::media_ops::VISION_SAVE {
                    let reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    let db = self
                        .db_conn
                        .lock()
                        .map_err(|e| format!("db lock error: {}", e))?;
                    return crate::builtins::vision_save_dispatch(&reg, db.as_ref(), &eval_args);
                }
                if name == crate::media_ops::VISION_LOAD {
                    let mut reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    let db = self
                        .db_conn
                        .lock()
                        .map_err(|e| format!("db lock error: {}", e))?;
                    return crate::builtins::vision_load_dispatch(
                        &mut reg,
                        db.as_ref(),
                        &eval_args,
                    );
                }
                // Наряд №243 (R6.2): in-context editing — same state-
                // carrying interception, expression path; source must be
                // signed (Block 2.2), output signed ALWAYS (Block 2.3).
                if name == crate::media_ops::VISION_EDIT {
                    let mut reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    return crate::builtins::vision_edit_dispatch(&mut reg, &eval_args);
                }
                // Наряд №244 (R6.3): LoRA adapters — same state-carrying
                // interception, expression path; the adapter's only home is
                // SQLite (ADR-0124 §6), the dispatch owns decls + registry
                // + the program's db connection.
                if name == crate::media_ops::VISION_LORA_LOAD {
                    let db = self
                        .db_conn
                        .lock()
                        .map_err(|e| format!("db lock error: {}", e))?;
                    return crate::builtins::vision_lora_load_dispatch(db.as_ref(), &eval_args);
                }
                if name == crate::media_ops::VISION_LORA_GENERATE {
                    let mut reg = self
                        .vision_registry
                        .lock()
                        .map_err(|e| format!("vision registry poisoned: {}", e))?;
                    let db = self
                        .db_conn
                        .lock()
                        .map_err(|e| format!("db lock error: {}", e))?;
                    return crate::builtins::vision_lora_generate_dispatch(
                        &self.vision_decls,
                        &mut reg,
                        db.as_ref(),
                        &eval_args,
                    );
                }

                // №466: the memory group through the shared live module
                // (src/memory_ops.rs) — the same contract as the pattern
                // route above; the 3..4-argument forget falls through to
                // the registry's §10.3 typed front door.
                if crate::memory_ops::handles(name) {
                    if let Some(result) = crate::memory_ops::dispatch_tw(
                        name,
                        &self.memory,
                        &self.kg,
                        &self.embedding_manager,
                        &eval_args,
                    ) {
                        return result;
                    }
                }

                // Check find (entity store query)
                if name == crate::runtime_ops::NAME_FIND {
                    return self.invoke_find(eval_args);
                }

                // ADR-0051: inspect() — needs interpreter state (pattern_stats)
                // №466 group 5: the deny pair and the event trio live in the
                // shared live module (src/audit_ops.rs); these sites keep
                // their exact dispatch order.
                if name == crate::audit_ops::NAME_DENY_EVENT
                    || name == crate::audit_ops::NAME_DENY_REASON
                {
                    // Наряд №392: same handler-scoped surface as the
                    // QualifiedCall site — the event is live exactly
                    // while an on_deny body runs.
                    let event = self.take_deny_event()?;
                    return Ok(crate::audit_ops::deny_event_or_reason(name, event));
                }
                if name == crate::runtime_ops::NAME_INSPECT {
                    return self.invoke_inspect(&eval_args);
                }

                // ADR-0052: event_count() — read event stream
                if name == crate::audit_ops::NAME_EVENT_COUNT {
                    return Ok(crate::audit_ops::event_count(&self.event_log, &eval_args));
                }

                // ADR-0052: events_since(seconds) — get events since N seconds ago
                if name == crate::audit_ops::NAME_EVENTS_SINCE {
                    return crate::audit_ops::events_since(&self.event_log, &eval_args);
                }

                // ADR-0052: event_sum(type, field) — sum numeric field across events
                if name == crate::audit_ops::NAME_EVENT_SUM {
                    return crate::audit_ops::event_sum(&self.event_log, &eval_args);
                }

                // ADR-0053: conversation builtins
                // №466: the bodies live in the shared live module
                // (src/session_ops.rs); the name literals moved there with
                // them (threshold 49 → 42).
                if name == crate::session_ops::NAME_CONV_START {
                    return self.invoke_conv_start(&eval_args);
                }
                if name == crate::session_ops::NAME_CONV_ADD {
                    return self.invoke_conv_add(&eval_args);
                }
                if name == crate::session_ops::NAME_CONV_HISTORY {
                    return self.invoke_conv_history(&eval_args);
                }
                if name == crate::session_ops::NAME_CONV_CONTEXT {
                    return self.invoke_conv_context(&eval_args);
                }
                if name == crate::session_ops::NAME_CONV_END {
                    return self.invoke_conv_end(&eval_args);
                }

                // Check json_body() — server context builtin (Наряд №3)
                // Returns the parsed JSON request body set by execute_route_body.
                if name == crate::runtime_ops::NAME_JSON_BODY {
                    // №466 group 7: the shared live module (src/runtime_ops.rs)
                    // over the identical Option<Value> body state.
                    return Ok(crate::runtime_ops::json_body(
                        self.server_json_body.as_ref(),
                    ));
                }

                // №1060 (ZG-12, issue #2208): form_data() — the multipart
                // ingress builtin over the parsed form state (text fields as
                // Strings, file fields as the FileField struct with the
                // opaque Secret content). The same shared body as the VM arm.
                if name == crate::runtime_ops::NAME_FORM_DATA {
                    return crate::runtime_ops::form_data(
                        self.server_form_data.as_ref(),
                        &eval_args,
                    );
                }

                // Bug 2.1 fix: query_param() — intercept to access server_query_params
                // №466: shared shape in src/db_ops.rs, the TW accessor injected.
                if name == crate::db_ops::NAME_QUERY_PARAM {
                    return crate::db_ops::query_param(&eval_args, |p| {
                        self.get_server_query_param(p)
                    });
                }

                // N2 (gh#1211): request_header(name) — the per-request
                // header lookup (pattern-body eval path; the flow-step
                // dispatch twin lives above). Same shared body, same
                // Option<HashMap> state.
                if name == crate::runtime_ops::NAME_REQUEST_HEADER {
                    return crate::runtime_ops::request_header(
                        self.server_request_headers.as_ref(),
                        &eval_args,
                    );
                }

                // Наряд №283: server_path_param(name) — path parameter from
                // a templated route. Parity with query_param.
                if name == crate::runtime_ops::NAME_SERVER_PATH_PARAM {
                    let param_name = eval_args
                        .first()
                        .and_then(|v| match v {
                            Value::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    if let Some(val) = self.get_server_path_param(&param_name) {
                        return Ok(Value::String(val));
                    }
                    return Ok(Value::String(String::new()));
                }

                // Наряд №14 P2-6: require() — RBAC check
                if name == crate::runtime_ops::NAME_REQUIRE {
                    // №466 group 7: the body lives in the shared live module
                    // (src/runtime_ops.rs) over the identical roles state.
                    return crate::runtime_ops::require(&self.server_user_roles, &eval_args);
                }

                // Наряд №67: recipe_save — intercept to also memorize for recipe_search
                if name == crate::recipe_ops::NAME_RECIPE_SAVE {
                    return self.invoke_recipe_save_fn(eval_args);
                }

                // Наряд №67: recipe_search — semantic search via recall_top_k + kv_get
                if name == crate::recipe_ops::NAME_RECIPE_SEARCH {
                    return self.invoke_recipe_search_fn(eval_args);
                }

                // Наряд №7 — query() / db_execute() need access to db_conn
                // Intercept before generic builtin dispatch. №466: the bodies
                // live in the shared live module (src/db_ops.rs); this site
                // keeps its exact dispatch order.
                if name == crate::db_ops::NAME_QUERY {
                    return crate::db_ops::query_tw(&self.db_conn, &eval_args);
                }
                if name == crate::db_ops::NAME_DB_EXECUTE {
                    return crate::db_ops::db_execute(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    );
                }
                // Naryad #390 (ADR-0155): granted destructive-SQL action.
                if name == crate::db_ops::NAME_DB_EXECUTE_WITH_GRANT {
                    // Наряд №392: grant refusal → on_deny (db class),
                    // same contract as the QualifiedCall site above.
                    return match crate::db_ops::db_execute_with_grant(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    ) {
                        Err(e) if e.starts_with("GRANT_") => {
                            let handled = self.fire_on_deny(crate::deny::DenyEventArgs {
                                reason: "IRREVERSIBLE_NO_GRANT".into(),
                                class: "db".into(),
                                sink: crate::db_ops::SINK_DB_EXECUTE_WITH_GRANT.into(),
                                argument: "sql".into(),
                                label: "bottom".into(),
                                line: 0.0,
                                human: e.clone(),
                            })?;
                            if handled {
                                Ok(Value::Unit)
                            } else {
                                Err(e)
                            }
                        }
                        other => other,
                    };
                }
                // Наряда-26 P1-7: query_scalar / query_row
                if name == crate::db_ops::NAME_QUERY_SCALAR {
                    return crate::db_ops::query_scalar(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    );
                }
                if name == crate::db_ops::NAME_QUERY_ROW {
                    // №540: the suffix-free body over the DbAccess trait
                    // (the pair collapsed, the threshold 10 → 8).
                    return crate::db_ops::query_row(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    );
                }

                // Problem B (reverse-iteration): map(list, "pattern_name") — needs pattern access
                if name == "map" {
                    let list = match eval_args.first() {
                        Some(Value::List(items)) => items.clone(),
                        _ => return Err("map() expects first argument to be a List".to_string()),
                    };
                    let pattern_name = match eval_args.get(1) {
                        Some(Value::String(s)) => s.clone(),
                        _ => {
                            return Err(
                                "map() expects second argument to be a pattern name (String)"
                                    .to_string(),
                            )
                        }
                    };
                    let pattern = match self.pattern_lookup(&pattern_name) {
                        Some(p) => p,
                        None => return Err(format!("map(): pattern '{}' not found", pattern_name)),
                    };
                    if pattern.params.len() != 1 {
                        return Err(format!(
                            "map(): pattern '{}' must accept exactly 1 argument, got {}",
                            pattern_name,
                            pattern.params.len()
                        ));
                    }
                    let mut results = Vec::new();
                    for item in &list {
                        let mut local_env =
                            self.bind_and_collapse(&pattern.params, std::slice::from_ref(item))?;
                        let result = self.eval_statements(&pattern.body, &mut local_env)?;
                        results.push(result);
                    }
                    return Ok(Value::List(results));
                }

                // Problem C (reverse-iteration): db_insert(table, struct) — needs db_conn
                // №466: the body moved to the shared live module (src/db_ops.rs).
                // №540: the suffix-free body over the DbAccess trait (the pair
                // collapsed, the threshold 10 → 8).
                if name == crate::db_ops::NAME_DB_INSERT {
                    return crate::db_ops::db_insert(
                        &mut crate::db_ops::TwDbAccess::lock(&self.db_conn)?,
                        &eval_args,
                    );
                }

                // №1073 (wave AN-1, issue #2241): skill_index_verify — the TW
                // expression path intercept (the same shared dispatch as the
                // invoke path above).
                if name == crate::builtins::skill_verify::NAME_SKILL_INDEX_VERIFY {
                    let indices: Vec<crate::builtins::skill_verify::VerifyIndex> = self
                        .skill_indices
                        .values()
                        .map(crate::builtins::skill_verify::VerifyIndex::from_ast)
                        .collect();
                    return crate::builtins::skill_verify::skill_index_verify_dispatch(
                        &indices, &eval_args,
                    );
                }

                // Problem A: resolve_skill_index(dept) — returns registered index as Value::Struct
                if name == crate::runtime_ops::NAME_RESOLVE_SKILL_INDEX {
                    // №466 group 7: the shared validation (src/runtime_ops.rs).
                    let dept = crate::runtime_ops::skill_dept(&eval_args)?;
                    let idx = self.skill_indices.get(&dept).ok_or_else(|| {
                        format!(
                            "resolve_skill_index(): no skill_index declared for '{}'",
                            dept
                        )
                    })?;
                    // Convert to Value::Struct for field access
                    let mut fields = HashMap::new();
                    // tier1: list of always-skill names
                    let tier1: Vec<Value> = idx
                        .tiers
                        .iter()
                        .filter(|t| t.mode == "always")
                        .flat_map(|t| t.skills.iter().map(|s| Value::String(s.clone())))
                        .collect();
                    fields.insert("tier1".to_string(), Value::List(tier1));
                    // tier2+: list of trigger-rule structs
                    for tier in &idx.tiers {
                        if tier.mode == "when_matches" {
                            let rules: Vec<Value> = tier
                                .rules
                                .iter()
                                .map(|r| {
                                    let mut f = HashMap::new();
                                    f.insert("skill".to_string(), Value::String(r.skill.clone()));
                                    f.insert(
                                        "triggers".to_string(),
                                        Value::List(
                                            r.triggers
                                                .iter()
                                                .map(|t| Value::String(t.clone()))
                                                .collect(),
                                        ),
                                    );
                                    Value::Struct {
                                        type_name: "TriggerRule".to_string(),
                                        fields: f,
                                    }
                                })
                                .collect();
                            fields.insert(format!("tier{}", tier.level), Value::List(rules));
                        }
                    }
                    // budget
                    if let Some(b) = idx.budget {
                        fields.insert("budget".to_string(), Value::Float(b));
                    }
                    // truncation
                    if let Some(ref t) = idx.truncation {
                        let mode_str = match t {
                            TruncationMode::WholeSkillOnly => "whole_skill_only",
                            TruncationMode::TruncateAtBoundary => "truncate_at_boundary",
                        };
                        fields.insert(
                            "truncation".to_string(),
                            Value::String(mode_str.to_string()),
                        );
                    }
                    return Ok(Value::Struct {
                        type_name: format!("SkillIndex_{}", dept),
                        fields,
                    });
                }

                // Problem A: fit_to_budget(list, budget, mode) — MVP: return list as-is
                if name == crate::runtime_ops::NAME_FIT_TO_BUDGET {
                    // №466 group 7: the shared live module (src/runtime_ops.rs).
                    return crate::runtime_ops::fit_to_budget(&eval_args);
                }

                // Check learnable patterns first
                if let Some(learnable) = self.learnable_patterns.get(name).cloned() {
                    // ADR-0089: reset propagated confidence before collapse
                    *self
                        .propagated_confidence
                        .lock()
                        .unwrap_or_else(|e| e.into_inner()) = 1.0;
                    let collapsed_args = self.collapse_args(&learnable.params, &eval_args);
                    let learnable_clone = learnable.clone();
                    let result = self.invoke_pattern_with_hooks(name, &collapsed_args, || {
                        self.invoke_learnable_with_env(name, &learnable_clone, &collapsed_args)
                    });
                    // ADR-0089: wrap result as Fluid if confidence was propagated
                    let conf = *self
                        .propagated_confidence
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    return Self::maybe_wrap_with_confidence(result, conf);
                }

                // Check builtins
                if let Some(builtin_fn) = self.builtins.get(name) {
                    // Phase 7.5: Sandbox enforcement — filesystem isolation.
                    // Наряд №282 (спайк): этот путь (вызовы builtin ВНУТРИ
                    // выражений — let/аргументы/return) РАНЬШЕ не гейтился:
                    // sandbox forbidden=["filesystem"] обходился любым
                    // read_file(...) в let. Гейт выровнен с путями
                    // invoke (выше) и ModuleAccess — находка спайка №282,
                    // тест sandbox_forbidden_filesystem_beats_smfs.
                    if let Some(ref sb) = self.active_sandbox {
                        if sb.forbidden.iter().any(|f| f == "filesystem") {
                            if matches!(
                                name.as_str(),
                                "read_file"
                                    | "write_file"
                                    | "append_file"
                                    | "delete_file"
                                    | "file_exists"
                                    | "list_dir"
                            ) {
                                return Err(format!(
                                    "filesystem access forbidden in sandbox '{}'",
                                    sb.name
                                ));
                            }
                            // Наряд №17 Г.2: also enforce exec() in sandbox
                            if name == crate::runtime_ops::NAME_EXEC {
                                return Err(format!("exec() forbidden in sandbox '{}'", sb.name));
                            }
                        }
                    }
                    // №845 (ADR-0203 §2.4): the capability decision BEFORE
                    // the action (the FnCall expression path — the same
                    // contract as the invoke and QualifiedCall sites).
                    if let Err(e) =
                        crate::capability::authorize_call(name, &self.capability_permits)
                    {
                        let handled = self.fire_on_deny(crate::deny::DenyEventArgs {
                            reason: "IRREVERSIBLE_NO_GRANT".into(),
                            class: crate::audit::sink_kind(name).into(),
                            sink: name.clone(),
                            argument: "call".into(),
                            label: "bottom".into(),
                            line: 0.0,
                            human: e.clone(),
                        })?;
                        if handled {
                            return Ok(Value::Unit);
                        }
                        return Err(e);
                    }
                    // O-2: Fire on_write hooks before mutating builtins
                    if Self::is_write_builtin(name) {
                        self.fire_on_write_hooks(name, &eval_args);
                    }
                    let result = builtin_fn(&eval_args);
                    // Phase 7.5: Audit log for unsafe_html rendering
                    if name == "render" {
                        if let Ok(Value::Html(_)) = &result {
                            let template_name = eval_args
                                .first()
                                .map(|a| format!("{}", a))
                                .unwrap_or_else(|| "unknown".to_string());
                            self.push_audit(format!(
                                "[AUDIT] unsafe_html: rendered template '{}'",
                                template_name
                            ));
                        }
                    }
                    return result;
                }

                // Look up compiled pattern
                // Наряд №523 (audit 30.09 N-1): same err-origin contract as
                // the `run`-path call site — an unknown function is an
                // ERROR, never a truthy "[ERROR: ...]" string value.
                let pattern = match self.pattern_lookup(name) {
                    Some(p) => p,
                    None => {
                        return Err(crate::interpreter::values::coded_error(
                            crate::interpreter::values::CODE_UNDEFINED_FUNCTION,
                            format!("undefined function: '{}'", name),
                        ))
                    }
                };

                if eval_args.len() != pattern.params.len() {
                    return Err(format!(
                        "pattern {} expects {} arguments, got {}",
                        name,
                        pattern.params.len(),
                        eval_args.len()
                    ));
                }

                // №952: the pattern call seeds the runtime label env with
                // the arguments' labels (the B2 parameter→sink contract at
                // runtime): the callee's own sinks check against them.
                // №1033 (а): the parameter's ANNOTATION joins the seed —
                // the static lane trusts the annotation
                // (`infer_pattern_labels_seeded`, semantic.rs: the ann
                // parsed verbatim); the runtime twin was blind to it (the
                // seeded env carried the arg's label only), so a
                // `String<public, exact_geo>` param lost the user
                // dimension the moment the static gate was off. The parse
                // reads the SAME vocabulary snapshot; an unparseable ann
                // joins nothing (the №322 swallow at the seeding site —
                // the loud word validation is the compile gate's job).
                for (param, arg) in pattern.params.iter().zip(args.iter()) {
                    let mut lab = self.label_of_expr(arg, 0);
                    if let Some(ann) = &param.label {
                        if let Ok(parsed) = crate::semantic::parse_label_ann(&ann.raw) {
                            lab = lab.join(&parsed);
                        }
                    }
                    self.label_env
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .insert(param.name.clone(), lab);
                }
                // Bind parameters with Fluid collapse
                // ADR-0089: reset propagated confidence before collapse
                *self
                    .propagated_confidence
                    .lock()
                    .unwrap_or_else(|e| e.into_inner()) = 1.0;
                let mut local_env = self.bind_and_collapse(&pattern.params, &eval_args)?;
                let result = self.invoke_pattern_with_hooks(name, &eval_args, || {
                    self.eval_statements(&pattern.body, &mut local_env)
                });
                // ADR-0089: wrap result as Fluid if confidence was propagated
                let conf = *self
                    .propagated_confidence
                    .lock()
                    .unwrap_or_else(|e| e.into_inner());
                Self::maybe_wrap_with_confidence(result, conf)
            }
            Expr::BinaryOp {
                left, op, right, ..
            } => {
                // Short-circuit for logical operators: and/or
                if matches!(op, BinOp::And) {
                    let l = self.eval_expr_with_env(left, env)?;
                    if !Self::is_truthy(&l) {
                        return Ok(Value::Bool(false));
                    }
                    let r = self.eval_expr_with_env(right, env)?;
                    return Ok(Value::Bool(Self::is_truthy(&r)));
                }
                if matches!(op, BinOp::Or) {
                    let l = self.eval_expr_with_env(left, env)?;
                    if Self::is_truthy(&l) {
                        return Ok(Value::Bool(true));
                    }
                    let r = self.eval_expr_with_env(right, env)?;
                    return Ok(Value::Bool(Self::is_truthy(&r)));
                }
                let l = self.eval_expr_with_env(left, env)?;
                let r = self.eval_expr_with_env(right, env)?;
                self.eval_binop(l, *op, r)
            }
        }
    }

    /// Collapse threshold for Fluid values (0.0..1.0).
    /// When a Fluid value is used in a typed context, the matching variant's
    /// confidence must be >= this threshold to collapse successfully.
    /// Below threshold → soft-failure (returns Unit).
    const COLLAPSE_THRESHOLD: f64 = 0.1;
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// ADR-0089: If confidence < 1.0, wrap a concrete result as Fluid
    /// with the propagated confidence, so downstream consumers can query it
    /// via the `confidence()` builtin.
    fn maybe_wrap_with_confidence(
        result: Result<Value, String>,
        confidence: f64,
    ) -> Result<Value, String> {
        // Only wrap successful concrete results with propagated confidence < 1.0
        if confidence < 1.0 {
            result.map(|val| match val {
                // Don't double-wrap Fluid values
                Value::Fluid(_) => val,
                // Don't wrap Unit
                Value::Unit => val,
                // Wrap concrete values as Fluid with propagated confidence
                concrete => Value::Fluid(vec![FluidValueVariant {
                    type_name: concrete.type_name().to_string(),
                    value: concrete,
                    confidence,
                }]),
            })
        } else {
            result
        }
    }
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Collapse a Fluid value to a concrete type if needed.
    /// If the value is Fluid, finds the variant matching `required_type` with the
    /// highest confidence. If confidence >= threshold, returns the concrete value.
    /// Otherwise, returns Unit (soft-failure per soft-failure semantics).
    /// Non-Fluid values pass through unchanged.
    fn maybe_collapse(&self, value: &Value, required_type: &str) -> Result<Value, String> {
        match value {
            Value::Fluid(variants) => {
                // If the required type IS Fluid, pass through without collapsing
                if required_type == "Fluid" {
                    // ADR-0089: propagate confidence — min of all variant confidences
                    let max_conf = variants
                        .iter()
                        .map(|v| v.confidence)
                        .fold(0.0_f64, f64::max);
                    let current = *self
                        .propagated_confidence
                        .lock()
                        .unwrap_or_else(|e| e.into_inner());
                    *self
                        .propagated_confidence
                        .lock()
                        .unwrap_or_else(|e| e.into_inner()) = current.min(max_conf);
                    return Ok(value.clone());
                }
                // Find the best matching variant for the required type
                let best = variants
                    .iter()
                    .filter(|v| v.type_name == required_type)
                    .max_by(|a, b| {
                        a.confidence
                            .partial_cmp(&b.confidence)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });

                match best {
                    Some(variant) if variant.confidence >= Self::COLLAPSE_THRESHOLD => {
                        // ADR-0089: propagate confidence — track min of all collapses
                        let mut conf = self
                            .propagated_confidence
                            .lock()
                            .unwrap_or_else(|e| e.into_inner());
                        *conf = (*conf).min(variant.confidence);
                        Ok(variant.value.clone())
                    }
                    Some(_variant) => {
                        // Confidence below threshold — soft failure
                        Ok(Value::Unit)
                    }
                    None => {
                        // No matching variant at all — soft failure
                        Ok(Value::Unit)
                    }
                }
            }
            other => Ok(other.clone()),
        }
    }

    /// Bind arguments to pattern parameters, collapsing Fluid values as needed.
    /// For each (param, arg) pair, if the arg is a Fluid and the param has a
    /// declared type, collapse the Fluid to that type.
    pub(super) fn bind_and_collapse(
        &self,
        params: &[Param],
        args: &[Value],
    ) -> Result<HashMap<String, Value>, String> {
        let mut local_env = HashMap::new();
        for (param, arg) in params.iter().zip(args.iter()) {
            let collapsed = self.maybe_collapse(arg, &param.type_name)?;
            local_env.insert(param.name.clone(), collapsed);
        }
        Ok(local_env)
    }

    /// Collapse a list of arguments using parameter type annotations.
    /// Returns a new Vec of arguments where Fluid values have been collapsed
    /// to the type required by the corresponding parameter.
    pub(super) fn collapse_args(&self, params: &[Param], args: &[Value]) -> Vec<Value> {
        params
            .iter()
            .zip(args.iter())
            .map(|(p, a)| {
                self.maybe_collapse(a, &p.type_name)
                    .unwrap_or_else(|_| a.clone())
            })
            .collect()
    }

    /// Check if a value is an opaque type that cannot be concatenated.
    fn is_opaque_type(v: &Value) -> bool {
        matches!(
            v,
            Value::Html(_)
                | Value::Query(_)
                | Value::Secret(_)
                | Value::Encrypted(_)
                | Value::Hash(_)
                | Value::Subgraph(_)
        )
    }
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Apply entity type annotation for security-critical opaque types.
    ///
    /// - `Secret` + String → wrap as Value::Secret
    /// - Html / Query / Encrypted / Hash: refuse constructing from plain String
    ///   (must use their constructors: query(), encrypt(), hash_password(), …)
    /// - All other declared types: leave value unchanged
    fn coerce_to_declared_type(value: Value, type_name: &str) -> Result<Value, String> {
        match type_name {
            "Secret" => match value {
                Value::Secret(_) => Ok(value),
                Value::String(s) => Ok(Value::Secret(SecretString::new(s))),
                other => Err(format!(
                    "cannot coerce {} to Secret (expected String from env() or similar)",
                    other.type_name()
                )),
            },
            "Html" | "Query" | "Encrypted" | "Hash" => match &value {
                Value::Html(_) | Value::Query(_) | Value::Encrypted(_) | Value::Hash(_) => Ok(value),
                Value::String(_) => Err(format!(
                    "cannot construct opaque type {} from String — use the dedicated builtin                      (query(), encrypt(), hash_password(), render(), …)",
                    type_name
                )),
                other => Err(format!(
                    "cannot coerce {} to opaque type {}",
                    other.type_name(),
                    type_name
                )),
            },
            _ => Ok(value),
        }
    }

    fn is_truthy(value: &Value) -> bool {
        // №532: EXPLICIT arms over every Value variant — the N-1 class
        // leaked through exactly this wildcard (a liar string was truthy).
        // The semantics are byte-preserved: the truthy set is
        // {non-empty String, non-zero Float, true Bool, non-empty List};
        // every other variant (opaque handles, structs, secrets, Unit)
        // is falsy — pinned by the №503 outcome-parity suite.
        match value {
            Value::String(s) => !s.is_empty(),
            Value::Float(f) => *f != 0.0,
            Value::Bool(b) => *b,
            Value::List(items) => !items.is_empty(),
            Value::Struct { .. } => false,
            Value::Fluid(_) => false,
            Value::Unit => false,
            Value::Html(_) => false,
            Value::Query(_) => false,
            Value::Secret(_) => false,
            Value::Encrypted(_) => false,
            Value::Hash(_) => false,
            Value::Session(_) => false,
            Value::HttpResponse { .. } => false,
            Value::Subgraph(_) => false,
            Value::Reflex(_) => false,
            Value::BpeVocab(_) => false,
            Value::Vision(_) => false,
            Value::Voice(_) => false,
            Value::Audio(_) => false,
            Value::Video(_) => false,
            Value::LlmStream(_) => false,
            Value::Media(_) => false,
            Value::Grant(_) => false,
            Value::LikenessChallenge(_) => false,
            Value::Likeness(_) => false,
            Value::Memory(_) => false,
            Value::Duplex(_) => false,
            Value::Device(_) => false,
            Value::WorldState(_) => false,
            Value::ActionChunk(_) => false,
            Value::Pose(_) => false,
            Value::Trajectory(_) => false,
            Value::GoalPredicate(_) => false,
            Value::Proof(_) => false,
            Value::SeriesHandle(_) => false,
            Value::ForecastHandle(_) => false,
        }
    }

    fn eval_binop(&self, left: Value, op: BinOp, right: Value) -> Result<Value, String> {
        // Enforce opaque type restrictions for Add (concatenation)
        if matches!(op, BinOp::Add) {
            if Self::is_opaque_type(&left) {
                return Err(format!(
                    "cannot concatenate opaque type {}",
                    left.type_name()
                ));
            }
            if Self::is_opaque_type(&right) {
                return Err(format!(
                    "cannot concatenate opaque type {}",
                    right.type_name()
                ));
            }
        }
        match (op, left, right) {
            // Arithmetic on Floats
            (BinOp::Add, Value::String(a), Value::String(b)) => {
                let result = format!("{}{}", a, b);
                if result.len() > crate::limits::MAX_STRING_LENGTH {
                    return Err(format!(
                        "string length {} exceeds maximum allowed {}",
                        result.len(),
                        crate::limits::MAX_STRING_LENGTH
                    ));
                }
                Ok(Value::String(result))
            }
            (BinOp::Add, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (BinOp::Sub, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (BinOp::Mul, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (BinOp::Div, Value::Float(a), Value::Float(b)) => {
                if b == 0.0 {
                    Err("division by zero".to_string())
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            // Comparison ops (return Bool)
            (BinOp::Gt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
            (BinOp::Lt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
            (BinOp::Ge, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
            (BinOp::Le, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
            // Equality (works for Float, String, Bool, Unit)
            (BinOp::Eq, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a == b)),
            (BinOp::Eq, Value::String(a), Value::String(b)) => Ok(Value::Bool(a == b)),
            (BinOp::Eq, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
            (BinOp::Eq, Value::Unit, Value::Unit) => Ok(Value::Bool(true)),
            (BinOp::Eq, Value::Unit, _) | (BinOp::Eq, _, Value::Unit) => Ok(Value::Bool(false)),
            (BinOp::Ne, Value::String(a), Value::String(b)) => Ok(Value::Bool(a != b)),
            (BinOp::Ne, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a != b)),
            (BinOp::Ne, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a != b)),
            (BinOp::Ne, Value::Unit, Value::Unit) => Ok(Value::Bool(false)),
            (BinOp::Ne, Value::Unit, _) | (BinOp::Ne, _, Value::Unit) => Ok(Value::Bool(true)),
            (BinOp::Add, l, r) => {
                eprintln!(
                    "[WARNING] implicit Unit→String conversion in '+' operation: {} + {}",
                    l.type_name(),
                    r.type_name()
                );
                Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_TYPE_MISMATCH,
                    format!(
                        "type mismatch in string concatenation: {} + {} (use to_string() explicitly)",
                        l.type_name(),
                        r.type_name()
                    ),
                ))
            }
            (_, l, r) => Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_TYPE_MISMATCH,
                format!(
                    "type mismatch in binary operation: {} {:?} {}",
                    l.type_name(),
                    op,
                    r.type_name()
                ),
            )),
        }
    }
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use crate::interpreter::values::{FluidValueVariant, Value};

    /// Helper: create an Interpreter instance for testing.
    fn test_interp() -> Interpreter {
        Interpreter::new()
    }

    #[test]
    fn collapse_by_type_picks_matching_variant() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![
            FluidValueVariant {
                type_name: "Float".into(),
                value: Value::Float(42.0),
                confidence: 0.9,
            },
            FluidValueVariant {
                type_name: "String".into(),
                value: Value::String("answer".into()),
                confidence: 0.1,
            },
        ]);
        let result = interp.maybe_collapse(&fluid, "Float").unwrap();
        assert!(matches!(result, Value::Float(f) if f == 42.0));
    }

    #[test]
    fn collapse_by_type_picks_string_variant() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![
            FluidValueVariant {
                type_name: "Float".into(),
                value: Value::Float(42.0),
                confidence: 0.9,
            },
            FluidValueVariant {
                type_name: "String".into(),
                value: Value::String("answer".into()),
                confidence: 0.1,
            },
        ]);
        let result = interp.maybe_collapse(&fluid, "String").unwrap();
        assert!(matches!(result, Value::String(ref s) if s == "answer"));
    }

    #[test]
    fn collapse_max_confidence_wins_for_same_type() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![
            FluidValueVariant {
                type_name: "Float".into(),
                value: Value::Float(10.0),
                confidence: 0.3,
            },
            FluidValueVariant {
                type_name: "Float".into(),
                value: Value::Float(99.0),
                confidence: 0.9,
            },
        ]);
        let result = interp.maybe_collapse(&fluid, "Float").unwrap();
        assert!(matches!(result, Value::Float(f) if f == 99.0));
    }

    #[test]
    fn collapse_below_threshold_returns_unit() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![FluidValueVariant {
            type_name: "Float".into(),
            value: Value::Float(42.0),
            confidence: 0.05,
        }]);
        let result = interp.maybe_collapse(&fluid, "Float").unwrap();
        assert!(matches!(result, Value::Unit));
    }

    #[test]
    fn collapse_at_threshold_boundary() {
        let interp = test_interp();
        // Exactly at threshold (0.1) should succeed
        let fluid_at = Value::Fluid(vec![FluidValueVariant {
            type_name: "Float".into(),
            value: Value::Float(42.0),
            confidence: 0.1,
        }]);
        let result_at = interp.maybe_collapse(&fluid_at, "Float").unwrap();
        assert!(
            matches!(result_at, Value::Float(f) if f == 42.0),
            "at threshold should return value"
        );

        // Just below threshold should return Unit
        let fluid_below = Value::Fluid(vec![FluidValueVariant {
            type_name: "Float".into(),
            value: Value::Float(42.0),
            confidence: 0.099999,
        }]);
        let result_below = interp.maybe_collapse(&fluid_below, "Float").unwrap();
        assert!(
            matches!(result_below, Value::Unit),
            "below threshold should return Unit"
        );
    }

    #[test]
    fn collapse_no_matching_variant_returns_unit() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![FluidValueVariant {
            type_name: "Float".into(),
            value: Value::Float(42.0),
            confidence: 0.9,
        }]);
        let result = interp.maybe_collapse(&fluid, "String").unwrap();
        assert!(matches!(result, Value::Unit));
    }

    #[test]
    fn collapse_non_fluid_passes_through() {
        let interp = test_interp();
        let concrete = Value::Float(42.0);
        let result = interp.maybe_collapse(&concrete, "Float").unwrap();
        assert!(matches!(result, Value::Float(f) if f == 42.0));

        let s = Value::String("hello".into());
        let result_s = interp.maybe_collapse(&s, "String").unwrap();
        assert!(matches!(result_s, Value::String(ref v) if v == "hello"));
    }

    #[test]
    fn collapse_empty_fluid_returns_unit() {
        let interp = test_interp();
        let fluid = Value::Fluid(vec![]);
        let result = interp.maybe_collapse(&fluid, "Float").unwrap();
        assert!(matches!(result, Value::Unit));
    }
}

// ── Наряд №178: Reflex model builder ──────────────────────────────
//
// Наряд №199: build_reflex_model has been MOVED to src/builtins/reflex.rs
// (now pub, takes &CompiledReflexDecl instead of &ast::ReflexDecl). Both
// the interpreter and the VM call the same shared function — the neural-
// network logic is not duplicated. The conversion from ast::ReflexDecl
// to CompiledReflexDecl happens at the call site above (Declaration::Reflex).
//
// Наряд №204: build_reflex_seq_model and build_reflex_gen_model have also
// been MOVED to src/builtins/reflex.rs. The old private functions
// (build_reflex_seq_model validation, construct_reflex_seq_model,
// construct_reflex_gen_model) are removed — the shared versions in
// src/builtins/reflex.rs handle both validation and construction.
