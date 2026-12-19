use super::*;

impl Interpreter {
    pub(super) fn fire_on_write_hooks(&self, target: &str, args: &[Value]) {
        if self.hooks_on_write.is_empty() {
            return;
        }
        let mut hook_env = HashMap::new();
        hook_env.insert("target".to_string(), Value::String(target.to_string()));
        hook_env.insert("args".to_string(), Value::List(args.to_vec()));
        for hook in &self.hooks_on_write {
            // Ignore hook errors — hooks are advisory, not blocking
            let _ = self.eval_statements(&hook.body, &mut hook_env);
        }
    }

    /// Наряд №392: fire the on_deny handler for a refused action.
    ///
    /// Selection: an exact sink-class match wins over the `*` fallback;
    /// no covering handler → `Ok(false)` and the caller keeps the loud
    /// default error (deny behavior by default is unchanged).
    ///
    /// While the handler body runs, `current_deny_event` holds the typed
    /// event — `deny_event()` / `deny_reason()` read it, everything else
    /// sees loud errors. The handler runs AFTER the gate has already
    /// refused the action and its verdict is final: the handler can log,
    /// notify or degrade, it can never re-allow the refused action.
    pub(super) fn fire_on_deny(
        &self,
        event_args: crate::deny::DenyEventArgs,
    ) -> Result<bool, String> {
        let crate::deny::DenyEventArgs {
            reason,
            class,
            sink,
            argument,
            label,
            line,
            human,
        } = event_args;
        // ── Naryad #393 (ADR-0167 §3.4): the deny HAPPENED regardless of
        // whether a handler covers it — the ledger record is written
        // BEFORE handler selection, as a side effect of the refusal path
        // itself. Best-effort (loud stderr on failure, outcome unchanged).
        crate::ledger::record(
            &format!("deny.{}", reason),
            "runtime",
            &class,
            &format!("{}|{}|{}|{}|{}", sink, argument, label, line, human),
        );
        let handler = crate::deny::select_handler(
            &self
                .deny_handlers
                .iter()
                .map(|d| (d.class.clone(), ()))
                .collect::<Vec<_>>(),
            class.as_str(),
        )
        .and_then(|idx| self.deny_handlers.get(idx).cloned());
        let Some(handler) = handler else {
            return Ok(false);
        };
        // Observability parity with the runtime gate twin: the event is
        // on stderr with the same audit-event convention (№325/№328).
        eprintln!(
            "[DENY_EVENT][audit-event] {} refused {} (class {}, reason {}, line {}) — handled by on_deny({})",
            sink, argument, class, reason, line, handler.class
        );
        let event =
            crate::deny::make_event(&reason, &sink, &class, &argument, &label, line, &human);
        *self
            .current_deny_event
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some(event);
        let mut handler_env = HashMap::new();
        let result = self.eval_statements(&handler.body, &mut handler_env);
        *self
            .current_deny_event
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = None;
        // A failing handler is loud — a broken degradation path must not
        // masquerade as a handled refusal.
        result?;
        Ok(true)
    }

    /// Наряд №392: the live deny event (Some exactly while an on_deny
    /// body runs). Outside a handler this is a loud error — the event is
    /// runtime-constructed and cannot be forged or stale-read.
    pub(super) fn take_deny_event(&self) -> Result<Value, String> {
        self.current_deny_event
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .clone()
            .ok_or_else(|| crate::audit_ops::DENY_HANDLER_ERR.to_string())
    }

    /// Write-builtin names that trigger on_write hooks.
    /// №466: the db name is spelled in the shared live module (src/db_ops.rs)
    /// and referenced here by constant.
    pub(super) const WRITE_BUILTINS: &'static [&'static str] = &[
        "mem_set",
        "mtree_store",
        crate::db_ops::NAME_DB_EXECUTE,
        "write_file",
        "append_file",
    ];

    pub(super) fn is_write_builtin(name: &str) -> bool {
        Self::WRITE_BUILTINS.contains(&name)
    }

    /// Handle a mutate declaration: replace few-shot examples, compute mock accuracy, decide keep/rollback.
    pub(super) fn handle_mutate(&mut self, m: &MutateDecl) -> Result<String, String> {
        // Evaluate new examples first (before borrowing learnable mutably)
        let mut evaluated_examples: Vec<(String, String)> = Vec::new();
        for (input_expr, output_expr) in &m.new_examples {
            let input_str = match self.eval_expr(input_expr)? {
                Value::String(s) => s,
                other => format!("{}", other),
            };
            let output_str = match self.eval_expr(output_expr)? {
                Value::String(s) => s,
                other => format!("{}", other),
            };
            // №1127 (issue #2339, plan RSI §5): the unverified-training
            // guard on the mutate pairs — the same self-generated-data
            // gate the adapt declaration carries. Feature-gated: the
            // DEFAULT build stays byte-identical.
            #[cfg(feature = "rsi-intercepts")]
            {
                let in_lab = self.label_of_expr(input_expr, 0);
                let out_lab = self.label_of_expr(output_expr, 0);
                crate::governor::guard_training_pair(
                    "mutate",
                    &input_str,
                    &output_str,
                    &in_lab,
                    &out_lab,
                )?;
            }
            evaluated_examples.push((input_str, output_str));
        }

        let num_examples = evaluated_examples.len();

        // Now borrow the learnable pattern mutably
        let learnable = self
            .learnable_patterns
            .get_mut(&m.pattern_name)
            .ok_or_else(|| format!("mutate: learnable pattern '{}' not found", m.pattern_name))?;

        // Save original few-shot for rollback
        let original_few_shot = std::mem::take(&mut learnable.few_shot);

        // Replace with new examples (cloned — the build-set inputs are
        // needed below for the held-out split)
        learnable.few_shot = evaluated_examples.clone();

        // ── Accuracy: REAL golden-task battery (№375, ADR-0112 addendum) ──
        //
        // Mock mode (METALOGOS_MOCK_LLM — explicit-only since №454; the
        // default is the real, fail-loud backend): the 0.95 stub stays,
        // loudly documented here and in ADR-0112 — the rollback MECHANISM
        // is exercised, not a real quality signal.
        //
        // Real mode: the mutated pattern is measured on a golden-task
        // battery — the eval-block datasets registered for this pattern
        // (ADR-0050) plus the pre-mutation few-shot (the pattern's
        // established Q→A behavior) — and accuracy is measured ONLY on
        // held-out tasks (inputs that are NOT the mutation's own new
        // examples). The answer path is the pattern's real LLM call.
        // №826 (ADR-0216): the gating metric NAME — the registry resolves
        // it (the semantic check refused unregistered names before the
        // run); the default stays `accuracy` (the old form parses as the
        // registered name).
        let metric_name = m.rollback_metric.as_deref().unwrap_or("accuracy");
        let mock_mode = crate::llm::mock_llm_requested();
        let pattern_name = m.pattern_name.clone();
        let gated = matches!((&m.rollback_op, &m.rollback_threshold), (Some(_), Some(_)));
        let (accuracy, battery_note, battery_report) = if mock_mode {
            // Compute mock accuracy (always 0.95 for MockLlm) — test mode only.
            // №826: the stub is metric-agnostic — the rollback MECHANISM is
            // exercised, not a quality signal (ADR-0112); the mock message
            // carries the metric's own name and NO baseline segment.
            (0.95, String::new(), None)
        } else {
            // Battery: eval-block datasets for this pattern first, then the
            // pre-mutation few-shot; dedup by input (first wins).
            let mut battery: Vec<(String, String)> = Vec::new();
            let mut seen = std::collections::HashSet::new();
            for ed in &self.eval_blocks {
                if ed.pattern_name == pattern_name {
                    for (input, expected) in &ed.dataset {
                        if seen.insert(input.clone()) {
                            battery.push((input.clone(), expected.clone()));
                        }
                    }
                }
            }
            for (input, expected) in &original_few_shot {
                if seen.insert(input.clone()) {
                    battery.push((input.clone(), expected.clone()));
                }
            }
            let build_inputs: std::collections::HashSet<String> = evaluated_examples
                .iter()
                .map(|(input, _)| input.clone())
                .collect();
            let report = crate::interpreter::learnable::measure_battery_accuracy(
                &battery,
                &build_inputs,
                |input| self.call_llm_for_battery(&pattern_name, input),
            );
            let note = format!(
                " (battery: {} tasks, held-out {}, correct {}{})",
                report.battery_size,
                report.held_out,
                report.correct,
                if report.below_minimum {
                    ", BELOW MINIMUM 20"
                } else {
                    ""
                }
            );
            if report.held_out == 0 && !gated {
                // №826: with a rollback condition the baseline-less gate
                // refuses below with its own loud message; the 0.0-accuracy
                // warning stays for the measured-but-ungated case.
                eprintln!(
                    "[MUTATE] WARNING: no held-out battery tasks for '{}' — accuracy counts as 0.0 (no evidence, no keep)",
                    pattern_name
                );
            }
            (report.accuracy, note, Some(report))
        };

        // №826 (ADR-0216): the gate reads the METRIC'S OWN value and its
        // majority baseline over the same held-out surface. A gating rule
        // without held-out evidence has no baseline → LOUD refusal (never
        // a keep); the audit surface below keeps reporting `accuracy=`
        // only for the default metric — named metrics report themselves.
        let (gate_value, baseline) = if mock_mode {
            // Mock mode: the stub value, no baseline (ADR-0112/№375 — the
            // mechanism exercise; the mock message carries no baseline).
            (accuracy, None)
        } else if gated {
            let report = battery_report
                .as_ref()
                .ok_or_else(|| "mutate: the gate battery vanished".to_string())?;
            let (value, baseline) =
                crate::interpreter::learnable::gate_metric_value(report, metric_name)?;
            (value, Some(baseline))
        } else {
            // No rollback condition — measured, reported, always kept
            // (the №375 no-condition contract).
            (accuracy, None)
        };

        // Check against threshold
        // "kept = true" means the mutation is KEPT (not rolled back).
        // rollback_if: METRIC OP threshold → roll back if condition is TRUE.
        // So kept = NOT (METRIC OP threshold).
        let kept = match (&m.rollback_op, &m.rollback_threshold) {
            (Some(op), Some(threshold)) => match op {
                CompareOp::Lt => gate_value >= *threshold, // rollback if <, keep if >=
                CompareOp::Le => gate_value > *threshold,  // rollback if <=, keep if >
                CompareOp::Gt => gate_value <= *threshold, // rollback if >, keep if <=
                CompareOp::Ge => gate_value < *threshold,  // rollback if >=, keep if <
                // Наряд №206: Eq/Ne were inverted (bug since n148).
                // rollback_if: METRIC == t → roll back if equal, keep if different.
                CompareOp::Eq => (gate_value - threshold).abs() >= 1e-9,
                // rollback_if: METRIC != t → roll back if different, keep if equal.
                CompareOp::Ne => (gate_value - threshold).abs() < 1e-9,
            },
            _ => true, // No rollback condition → always keep
        };

        // №826: the ONE message builder (both lanes, byte parity) — the
        // baseline segment only on a real gated decision.
        let msg = Ok(crate::interpreter::learnable::mutate_gate_message(
            &m.pattern_name,
            metric_name,
            gate_value,
            kept,
            m.rollback_threshold.unwrap_or(0.0),
            baseline,
            &battery_note,
        ));

        // №995 (ADR-0200 W7): the session's rollback_if clause is captured
        // as stored state — the canonical word `metric op threshold` (the
        // word = CompareOp::canonical_word, the SAME word set the VM lane
        // spells over ConditionOp). The capture records the RULE the
        // session ran under, whether the mutation is kept or rolled back;
        // a clause-less session removes the entry (the LAST session's
        // rule is the state). The save path carries it beside the
        // certificate (the rollback_json column + the ledger anchor).
        match (&m.rollback_op, &m.rollback_threshold) {
            (Some(op), Some(threshold)) => {
                let word = crate::builtins::attest::compare_op_word(op);
                if let Ok(mut rules) = self.mutate_rollback_rules.lock() {
                    rules.insert(
                        m.pattern_name.clone(),
                        format!("{} {} {}", metric_name, word, threshold),
                    );
                }
            }
            _ => {
                if let Ok(mut rules) = self.mutate_rollback_rules.lock() {
                    rules.remove(&m.pattern_name);
                }
            }
        }

        if kept {
            // Keep the new examples (already in place)
            // Phase 7.5: Audit log for mutate operations (after releasing mutable borrow)
            self.push_audit(format!(
                "[AUDIT] mutate {}: {} examples, {}={}",
                m.pattern_name, num_examples, metric_name, gate_value
            ));
            msg
        } else {
            // Rollback: restore original few-shot
            let learnable = self
                .learnable_patterns
                .get_mut(&m.pattern_name)
                .ok_or_else(|| {
                    format!("mutate: learnable pattern '{}' not found", m.pattern_name)
                })?;
            learnable.few_shot = original_few_shot;
            // Phase 7.5: Audit log for mutate operations (rolled back)
            self.push_audit(format!(
                "[AUDIT] mutate {}: {} examples, {}={} (rolled back)",
                m.pattern_name, num_examples, metric_name, gate_value
            ));
            msg
        }
    }

    /// Take the mutate log messages (consuming them).
    pub fn take_mutate_log(&mut self) -> Vec<String> {
        std::mem::take(&mut self.mutate_log)
    }

    // ── Test Blocks (Наряд №120) ──────────────────────────────────────

    /// Run all collected test blocks. Each test runs in isolation:
    /// assertion errors are caught per-test, other tests continue.
    pub fn run_test_blocks(&self) -> Vec<TestResult> {
        self.test_blocks
            .iter()
            .map(|td| self.run_single_test(td))
            .collect()
    }

    /// Run a single test block. Assertion errors (from assert_eq / assert_contains)
    /// are caught and reported as test failures. Panics are also caught.
    ///
    /// №612 (P0 bugfix): the body is evaluated ControlFlow-PRESERVINGLY —
    /// a `Return` signal (an explicit `return`, or ANY early-answer
    /// statement fabricating one) is a LOUD failure, never a silent
    /// success. The pre-№612 harness flattened `Return(v)` into `Ok(v)`
    /// via `eval_statements_with_mutability`, so a test whose loop
    /// fabricated an early Return came back GREEN VACUOUSLY: the tail
    /// after the loop never executed and the asserts never ran (a
    /// deliberately false assert stayed green). A test must run to
    /// completion — a body that returns early has not tested anything.
    fn run_single_test(&self, test_decl: &TestDecl) -> TestResult {
        let mut scope: HashMap<String, Value> = HashMap::new();
        let mut mutable_vars: std::collections::HashSet<String> = std::collections::HashSet::new();
        let result = self.eval_statements_cf(&test_decl.body, &mut scope, &mut mutable_vars);
        match result {
            Ok(ControlFlow::ContinueNormal(_)) => TestResult {
                name: test_decl.name.clone(),
                passed: true,
                error: None,
            },
            Ok(ControlFlow::Return(_)) => TestResult {
                name: test_decl.name.clone(),
                passed: false,
                error: Some(
                    "the test body terminated early (a return / early-answer statement) — \
                     the statements after that point never executed, so this test proved \
                     nothing; a test must run to completion (№612)"
                        .to_string(),
                ),
            },
            Ok(ControlFlow::Break) | Ok(ControlFlow::ContinueLoop) => TestResult {
                name: test_decl.name.clone(),
                passed: false,
                error: Some("break/continue used outside of a loop".to_string()),
            },
            Err(e) => TestResult {
                name: test_decl.name.clone(),
                passed: false,
                error: Some(e),
            },
        }
    }

    // ── Eval Harness (ADR-0050) ──────────────────────────────────────────

    /// Run all collected eval blocks and return results.
    /// Called after `run()` has registered learnable patterns (and adapt examples).
    pub fn run_eval_blocks(&self) -> Result<Vec<EvalResult>, String> {
        let mut results = Vec::new();
        for eval_decl in &self.eval_blocks {
            let result = self.run_single_eval(eval_decl)?;
            results.push(result);
        }
        Ok(results)
    }

    /// Run a single eval block: invoke learnable pattern on each dataset example,
    /// compare with expected, compute accuracy and confusion matrix.
    /// №800: the AGGREGATION is the shared `EvalResult::from_examples`
    /// (the VM eval harness feeds the same builder — one scoring body for
    /// both backends); only the INVOCATION stays TW here (the oracle's
    /// own learnable machinery, ADR-0197 §3).
    fn run_single_eval(&self, eval_decl: &EvalDecl) -> Result<EvalResult, String> {
        let learnable = self
            .learnable_patterns
            .get(&eval_decl.pattern_name)
            .ok_or_else(|| {
                format!(
                    "eval: learnable pattern '{}' not found",
                    eval_decl.pattern_name
                )
            })?;

        let mut examples: Vec<(String, String, String)> = Vec::new();

        for (input_str, expected_label) in &eval_decl.dataset {
            // Build args from dataset input (single String argument)
            let args = vec![Value::String(input_str.clone())];

            // Invoke the learnable pattern
            let actual_value =
                self.invoke_learnable_with_env(&eval_decl.pattern_name, learnable, &args)?;
            let actual_label = match actual_value {
                Value::String(s) => s.trim().to_string(),
                other => format!("{}", other),
            };

            examples.push((input_str.clone(), expected_label.clone(), actual_label));
        }

        Ok(EvalResult::from_examples(
            eval_decl.pattern_name.clone(),
            eval_decl.metric.clone(),
            eval_decl.threshold,
            examples,
        ))
    }
}
