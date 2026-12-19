use super::*;
use crate::ast::*;
use crate::llm;
use crate::memory_store::MemoryEntry;
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};

impl Interpreter {
    /// Handle an import declaration: load module, register namespace or merge globally.
    pub(super) fn handle_import(&mut self, import: &ImportDecl) -> Result<(), String> {
        // Parser may include trailing whitespace in `import_path` when the
        // optional `as alias` group is present; trim so file lookup and
        // collision origins use the canonical module path.
        let module_path = import.path.trim();

        // Register namespace mapping (alias or path itself for global merge)
        let alias = import
            .alias
            .as_ref()
            .cloned()
            .unwrap_or_else(|| module_path.to_string());
        self.module_namespaces
            .insert(alias.clone(), module_path.to_string());

        // Load the module file and execute its declarations into this interpreter
        self.load_module(module_path)?;

        Ok(())
    }

    /// Load a module by path, parsing and executing its declarations.
    /// Detects circular imports via loading_stack.
    fn load_module(&mut self, module_path: &str) -> Result<(), String> {
        // Circular import detection
        if self.loading_stack.contains(&module_path.to_string()) {
            return Err(format!(
                "circular import detected: {} -> {}",
                self.loading_stack.join(" -> "),
                module_path
            ));
        }

        // Don't reload if already loaded (check if patterns from this module exist)
        // We track this via the loading_stack during the current load pass
        self.loading_stack.push(module_path.to_string());

        let result = self.load_module_inner(module_path);

        self.loading_stack.pop();
        result
    }

    fn load_module_inner(&mut self, module_path: &str) -> Result<(), String> {
        // Resolve file path: std/string -> std/string.mlog, ./my_utils -> ./my_utils.mlog
        // №558: the ONE module-search rule (src/module_path.rs) — the same
        // SSOT the compiler and the semantic pass call.
        let file_path = crate::module_path::resolve_module_file(&self.base_dir, module_path);

        // №475: the module-system loader — compile-time, author-controlled
        // imports (see the compiler.rs note).
        #[allow(clippy::disallowed_methods)]
        let source = std::fs::read_to_string(&file_path).map_err(|e| {
            format!(
                "cannot import module '{}': {} (tried {:?})",
                module_path, e, file_path
            )
        })?;

        // Parse the module source
        let declarations = crate::parser::parse(&source)
            .map_err(|e| format!("parse error in module '{}': {}", module_path, e))?;

        // Execute all declarations from the module into the current interpreter
        // This merges patterns, entities, etc. into the global scope
        for decl in declarations {
            match decl {
                // №325: the compatibility profile is a compile-time
                // declaration — no runtime effect.
                //
                // №954 (the audit 12.11 H-2): an imported capability
                // profile NEVER extends the roster (the TW lane skips it
                // at load; the VM lane strips it at compile, №954). The
                // old form was a SILENT skip — the LOUD line names the
                // carriers and the rule; the default path refuses at
                // check/compile BEFORE this point (the run reaches this
                // warning only in the №954 transition window or on the
                // un-warned direct-run shapes the gates covered).
                Declaration::Profile(p) if p.name == "capability" => {
                    let carriers = p
                        .options
                        .iter()
                        .filter(|(k, _)| k == "allow_carrier")
                        .map(|(_, v)| v.as_str())
                        .collect::<Vec<&str>>()
                        .join(", ");
                    eprintln!(
                        "⚠  [CAPABILITY_PROFILE_IN_IMPORT] an imported module declares profile capability {{ allow_carrier: {carriers} }} — the permit roster comes from the ENTRY program only (№954, the audit 12.11 H-2); the roster is NOT extended."
                    );
                }
                Declaration::Profile(_) => {}
                // №801: the MCP policy is gateway-level — no runtime
                // effect in the interpreter either.
                Declaration::McpPolicy(_) => {}
                // №1032 (ZG-1): the user-label vocabulary and the policy
                // matrix are gate facts of the IMPORTING program — an
                // imported module's labels/policy do not extend the
                // importer's vocabulary (the label names are
                // program-scoped; the ADR pins the scoping).
                Declaration::Label(_) => {}
                Declaration::Policy(_) => {}
                // №392: deny handlers merge into the importing interpreter
                // (an imported module's handlers cover its own sink calls
                // in the importing program too).
                Declaration::OnDeny(d) => self.deny_handlers.push(d.clone()),
                // №947 (ADR-0223): the spec declarations seed the same way
                // as main-program declarations (the merged interpreter owns
                // one registry — the union semantics of the module merge).
                Declaration::Spec(sp) => {
                    let compiled = crate::bytecode::CompiledSpecDecl::from_ast(&sp);
                    let mut reg = self
                        .spec_registry
                        .lock()
                        .map_err(|e| format!("spec registry poisoned: {}", e))?;
                    reg.insert(compiled.name.clone(), compiled.to_input());
                }
                // №332 (ADR-0164): imported modules register their origin
                // declarations (same declaration-pass semantics as main).
                Declaration::Origin(o) => {
                    let compiled = crate::bytecode::CompiledOriginDecl::from_ast(&o)
                        .map_err(|e| format!("origin '{}': {}", o.name, e))?;
                    self.origin_decls.insert(o.name.clone(), compiled);
                }
                Declaration::Import(sub_import) => {
                    self.handle_import(&sub_import)?;
                }
                Declaration::EntityType(e) => {
                    self.struct_types
                        .insert(e.name.clone(), StructType { fields: e.fields });
                }
                Declaration::EntityRecord(e) => {
                    let value = self.instantiate_struct(&e.type_name, &e.fields)?;
                    self.variables.insert(e.name.clone(), value);
                }
                Declaration::EntitySimple(e) => {
                    let value = self.eval_expr(&e.value)?;
                    self.variables.insert(e.name.clone(), value);
                }
                Declaration::Pattern(p) => {
                    let origin = self.current_origin().to_string();
                    self.register_pattern(
                        p.name.clone(),
                        CompiledPattern {
                            params: p.params.clone(),
                            body: p.body.clone(),
                        },
                        &origin,
                    )?;
                }
                Declaration::LearnablePattern(lp) => {
                    let origin = self.current_origin().to_string();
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
                    self.register_learnable(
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
                        &origin,
                    )?;
                }
                Declaration::Rule(r) => self.rules.push(r),
                Declaration::Memorize(m) => {
                    let value_str = match self.eval_expr(&m.value)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let embedding = self.embedding_manager.embed(&value_str).unwrap_or_default();
                    let _ = lock_or_err(self.memory.lock())?.memorize(MemoryEntry {
                        id: None,
                        value: value_str.clone(),
                        priority: m.priority,
                        timestamp: now,
                        decay_rate: 0.01,
                        confidence: m.priority,
                        embedding,
                        mem_type: String::new(),
                    });
                    // ADR-0052: emit memory_store event
                    let preview = crate::util::safe_byte_truncate(&value_str, 30);
                    let mut data = HashMap::new();
                    data.insert("key_preview".to_string(), preview.to_string());
                    data.insert("priority".to_string(), m.priority.to_string());
                    self.emit_event("memory_store", "system", data, None);
                }
                Declaration::Forget(f) => {
                    let query_str = match self.eval_expr(&f.query)? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let cutoff = now - (f.days * 86400);
                    lock_or_err(self.memory.lock())?.forget(&query_str, cutoff);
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
                    let _ =
                        lock_or_err(self.kg.lock())?.relate(&from_str, &to_str, &r.relation, 1.0);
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
                    if let Some(learnable) = self.learnable_patterns.get_mut(&a.pattern_name) {
                        learnable.few_shot.push((input_str, output_str));
                    }
                    // ADR-0051: track stats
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
                }
                Declaration::Mutate(m) => {
                    let msg = self.handle_mutate(&m)?;
                    self.mutate_log.push(msg);
                }
                Declaration::Eval(e) => {
                    self.eval_blocks.push(e);
                }
                // №1120 (Shadow G6): imported modules report the typed
                // shadow source with the SAME bytes (the shared format —
                // the parity pin covers the module-load path too).
                Declaration::Shadow(s) => {
                    self.push_audit(format!(
                        "[AUDIT] shadow.declared: source={}",
                        s.source.as_word()
                    ));
                }
                // №1126: imported modules register the gate contract
                // with the SAME bytes (the parity pin covers the
                // module-load path too).
                Declaration::Gate(g) => {
                    let compiled = crate::bytecode::CompiledGateDecl::from_ast(&g);
                    self.push_audit(crate::builtins::gate_report::gate_audit_line(&compiled));
                    self.gate_decl_register(compiled);
                }
                Declaration::Flow(f) => {
                    self.execute_rules()?;
                    // Silently execute flow in module (don't override main output)
                    let _ = self.run_flow(&f);
                }
                Declaration::Sandbox(s) => {
                    self.sandboxes.insert(s.name.clone(), s);
                }
                Declaration::Hook(h) => match h.phase {
                    HookPhase::BeforePattern => self.hooks_before.push(h),
                    HookPhase::AfterPattern => self.hooks_after.push(h),
                    HookPhase::OnSessionStart => self.hooks_session_start.push(h),
                    HookPhase::OnWrite => self.hooks_on_write.push(h),
                    HookPhase::OnSessionEnd => self.hooks_session_end.push(h),
                },
                Declaration::MlogServer(srv) => {
                    // №1058: the explicit rung snapshot BEFORE the move —
                    // the closed-dict value was validated at parse;
                    // None → the KV default.
                    crate::builtins::jobs::set_rung_from_backend(srv.jobs_backend.as_deref());
                    self.server_config = Some(srv);
                }
                Declaration::Template(t) => {
                    self.templates.insert(t.name.clone(), t);
                }
                Declaration::Memory(m) => {
                    self.configure_memory(&m);
                }
                Declaration::Conversation(c) => {
                    // ADR-0053: store conversation configuration (merge)
                    self.conversation_config = ConversationConfig {
                        ttl: c.ttl,
                        max_messages: c.max_messages,
                        compress_after: c.compress_after,
                    };
                }
                Declaration::ContextBudget(b) => {
                    self.context_budgets.insert(b.pattern_name.clone(), b.limit);
                }
                Declaration::LlmConfig(config) => {
                    // Наряд №4: store LLM config and create smart router
                    let router = llm::SmartRouter::from_config(&config);
                    if let Ok(mut sr) = self.smart_router.lock() {
                        *sr = Some(router);
                    }
                    self.llm_config = Some(config);
                }
                Declaration::Tool(t) => {
                    // ADR-0054: register tool as namespace + compile methods as qualified patterns
                    self.module_namespaces
                        .insert(t.name.clone(), format!("tool:{}", t.name));
                    for method in &t.methods {
                        let qualified_name = format!("{}.{}", t.name, method.name);
                        let origin = self.current_origin().to_string();
                        self.register_pattern(
                            qualified_name,
                            CompiledPattern {
                                params: method.params.clone(),
                                body: method.body.clone(),
                            },
                            &origin,
                        )?;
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
                // Наряд №119: type aliases — no runtime action for modules
                Declaration::TypeAlias(_) => {}
                // Наряд №178: reflex declarations handled in execution.rs
                // Наряд №183: reflex_seq declarations also handled in execution.rs
                // Наряд №193: reflex_gen declarations also handled in execution.rs
                // Наряд №240 (Vision R4.2): vision declarations are registered
                // in execution.rs (declaration pass) — nothing to collect at
                // module level.
                Declaration::Reflex(_) | Declaration::ReflexSeq(_) | Declaration::ReflexGen(_) => {}
                Declaration::Vision(_) => {}
                Declaration::Test(t) => {
                    self.test_blocks.push(t);
                }
            }
        }

        Ok(())
    }
}

fn n163_strict_enabled(interp: &Interpreter) -> bool {
    if interp
        .module_namespaces
        .get("__n163_strict")
        .map(|s| s.as_str())
        == Some("1")
    {
        return true;
    }
    match std::env::var("METALOGOS_STRICT") {
        Ok(v) => matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "YES"),
        Err(_) => false,
    }
}

impl Interpreter {
    pub(super) fn current_origin(&self) -> &str {
        self.loading_stack
            .last()
            .map(|s| s.as_str())
            .unwrap_or("<program>")
    }

    pub fn set_strict_pattern_names(&mut self, strict: bool) {
        if strict {
            self.module_namespaces
                .insert("__n163_strict".to_string(), "1".to_string());
        } else {
            self.module_namespaces.remove("__n163_strict");
        }
    }

    pub fn name_collision_warnings(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (k, v) in &self.module_namespaces {
            if k.starts_with("__n163_warn::") {
                out.push(v.clone());
            }
        }
        out.sort();
        out
    }

    fn record_collision_warning(&mut self, msg: String) {
        let idx = self
            .module_namespaces
            .keys()
            .filter(|k| k.starts_with("__n163_warn::"))
            .count();
        self.module_namespaces
            .insert(format!("__n163_warn::{idx}"), msg);
    }

    pub(super) fn register_pattern(
        &mut self,
        name: String,
        pat: CompiledPattern,
        origin: &str,
    ) -> Result<(), String> {
        let key = format!("__n163_origin::{name}");
        if let Some(prev) = self.module_namespaces.get(&key) {
            if prev != origin {
                let msg = format!(
                    "duplicate pattern: {name} (already defined in {prev}, redefined in {origin})"
                );
                if n163_strict_enabled(self) {
                    return Err(msg);
                }
                eprintln!("warning: {msg}");
                self.record_collision_warning(msg);
            }
        }
        self.module_namespaces.insert(key, origin.to_string());
        self.patterns.insert(name, pat);
        Ok(())
    }

    pub(super) fn register_learnable(
        &mut self,
        name: String,
        pat: CompiledLearnable,
        origin: &str,
    ) -> Result<(), String> {
        let key = format!("__n163_learnable::{name}");
        if let Some(prev) = self.module_namespaces.get(&key) {
            if prev != origin {
                let msg = format!(
                    "duplicate learnable pattern: {name} (already defined in {prev}, redefined in {origin})"
                );
                if n163_strict_enabled(self) {
                    return Err(msg);
                }
                eprintln!("warning: {msg}");
                self.record_collision_warning(msg);
            }
        }
        self.module_namespaces.insert(key, origin.to_string());
        self.learnable_patterns.insert(name, pat);
        Ok(())
    }
}
