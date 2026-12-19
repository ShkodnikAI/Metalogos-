// ── №952 (the audit 12.11, P0): the TW value-label line ──────────────
//
//! The runtime twin of the static lattice for the tree-walking backend.
//! The label of an EXPRESSION is computed by a pure walk
//! (`label_of_expr`) — no side effects, no re-evaluation — mirroring the
//! static `semantic::expr_label` arm-for-arm with ONE runtime-specific
//! replacement: the inter-procedural summary comes from the LIVE pattern
//! bodies (the runtime walks the actual `return` sites of the callee,
//! depth-capped) instead of the seeded static cache, so the line keeps
//! working when the static analysis is silenced entirely
//! (`METALOGOS_STATIC_LABEL_GATE_OFF=1`, the №952 "static off" test).
//!
//! The name-keyed env (`Interpreter::label_env`, VM parity) is updated at
//! the binding sites (LetBinding/Assign/entity writes/param seeding) and
//! read by the walk; the sink gate (`runtime_sink_gate`) refuses with the
//! SAME clearance rule the static gate applies
//! (`semantic::clearance_failure` — one rule, two lanes).

use super::Interpreter;
use crate::ast::{Expr, Statement};
use crate::interpreter::values::Value;
use crate::labels::Label;
use std::collections::BTreeMap;

/// The depth cap for the runtime pattern-return summary walk — the same
/// bound the static lane uses (`METALOGOS_TAINT_DEPTH` default 4, the
/// №376 overhead measurement).
const RUNTIME_TAINT_DEPTH: usize = 4;

impl Interpreter {
    /// The runtime label of an expression (the pure walk). `depth` bounds
    /// the pattern-summary recursion.
    pub(super) fn label_of_expr(&self, expr: &Expr, depth: usize) -> Label {
        self.label_of_expr_env(expr, depth, &BTreeMap::new())
    }

    /// The walk with an overlay env (the pattern-summary walk seeds
    /// parameter labels on top of the ambient `label_env`).
    pub(super) fn label_of_expr_env(
        &self,
        expr: &Expr,
        depth: usize,
        overlay: &BTreeMap<String, Label>,
    ) -> Label {
        let bottom = Label::bottom();
        match expr {
            Expr::StringLit { .. } | Expr::FloatLit { .. } | Expr::BoolLit { .. } => bottom,
            Expr::HandleSource { .. } => bottom,
            Expr::ProvBind { inner, .. } => self.label_of_expr_env(inner, depth, overlay),
            Expr::Ident { name, .. } => overlay
                .get(name)
                .cloned()
                .or_else(|| {
                    self.label_env
                        .lock()
                        .unwrap_or_else(|e| e.into_inner())
                        .get(name)
                        .cloned()
                })
                .unwrap_or_else(Label::bottom),
            Expr::FieldAccess { object, .. } => self.label_of_expr_env(object, depth, overlay),
            Expr::FnCall { name, args, .. } => self.label_of_call(name, args, depth, overlay),
            Expr::QualifiedCall {
                module,
                function,
                args,
                ..
            } => {
                // The tool-namespace summary mirrors the static lane: the
                // qualified name summarizes like a pattern.
                let mut acc = Label::bottom();
                for a in args {
                    acc = acc.join(&self.label_of_expr_env(a, depth, overlay));
                }
                if depth < RUNTIME_TAINT_DEPTH {
                    if let Some(qualified) = self.pattern_lookup(&format!("{module}.{function}")) {
                        let param_names: Vec<String> =
                            qualified.params.iter().map(|p| p.name.clone()).collect();
                        acc = acc.join(&self.pattern_return_summary(
                            &param_names,
                            args,
                            &qualified.body,
                            depth + 1,
                            overlay,
                        ));
                    }
                }
                acc
            }
            Expr::BinaryOp { left, right, .. } => self
                .label_of_expr_env(left, depth, overlay)
                .join(&self.label_of_expr_env(right, depth, overlay)),
            // Conditions do not taint values; branches do (the static
            // lane's rule — mirrored).
            Expr::IfElse {
                then_branch,
                else_branch,
                ..
            } => self
                .label_of_expr_env(then_branch, depth, overlay)
                .join(&self.label_of_expr_env(else_branch, depth, overlay)),
            Expr::List { items, .. } => {
                let mut acc = Label::bottom();
                for i in items {
                    acc = acc.join(&self.label_of_expr_env(i, depth, overlay));
                }
                acc
            }
            // Index access: the container's label rides into the element
            // (conservative: the container is the join of its contents).
            Expr::IndexAccess { object, .. } => self.label_of_expr_env(object, depth, overlay),
            Expr::StructLit { fields, .. } => {
                let mut acc = Label::bottom();
                for v in fields.values() {
                    acc = acc.join(&self.label_of_expr_env(v, depth, overlay));
                }
                acc
            }
            Expr::BlockIfElse {
                then_body,
                else_ifs,
                else_body,
                ..
            } => {
                let mut acc = Label::bottom();
                acc = acc.join(&self.block_tail_label(then_body, depth, overlay));
                for (_, body) in else_ifs {
                    acc = acc.join(&self.block_tail_label(body, depth, overlay));
                }
                if let Some(body) = else_body {
                    acc = acc.join(&self.block_tail_label(body, depth, overlay));
                }
                acc
            }
            Expr::MatchExpr {
                arms, else_body, ..
            } => {
                let mut acc = Label::bottom();
                for arm in arms {
                    acc = acc.join(&self.block_tail_label(arm.body(), depth, overlay));
                }
                if let Some(body) = else_body {
                    acc = acc.join(&self.block_tail_label(body, depth, overlay));
                }
                acc
            }
            Expr::Try { expr: inner, .. } => self.label_of_expr_env(inner, depth, overlay),
        }
    }

    /// The label of a CALL: the source/sanitizer floor from the static
    /// SSOT (`label_source` — one rule), the №689 private-field bridge,
    /// the №964 sink receipt, then the argument join LIFTED by the
    /// runtime pattern summary (the inter-procedural half the seeded
    /// static cache provided — computed live from the callee bodies).
    fn label_of_call(
        &self,
        name: &str,
        args: &[Expr],
        depth: usize,
        overlay: &BTreeMap<String, Label>,
    ) -> Label {
        // render: the position-aware №685 logic — mirrored verbatim from
        // the static walk (escaped slot: integrity restored only; raw
        // slot: conducts everything; unknown template: fail-closed join).
        if name == "render" {
            let snapshot = crate::html_label::render_raw_snapshot();
            let raw_positions = crate::html_label::resolve_raw_positions(&snapshot, args.first());
            let is_raw = |idx: usize| raw_positions.map(|p| p.contains(&idx)).unwrap_or(true);
            let mut acc = Label::bottom();
            for (idx, a) in args.iter().skip(1).enumerate() {
                let l = self.label_of_expr_env(a, depth, overlay);
                if is_raw(idx) {
                    acc = acc.join(&l);
                } else {
                    acc = acc.join(&Label {
                        user: Default::default(),
                        conf: l.conf,
                        integrity: crate::labels::Integrity::Trusted,
                        consent: l.consent,
                    });
                }
            }
            return acc;
        }
        // ── №982: the store-label sidecar's LOOKUP — the RECORDED
        // label is the more specific fact and wins over the static
        // conservative default (`label_source` below answers only on a
        // miss): a trusted own-config write reads back trusted (the lift: a trusted own-config write reads
        // back trusted; the №455 sensitive-path verdict is never
        // lifted). A miss keeps the static verdict — the VM lane
        // reaches the same table through
        // `runtime_labels::source_return_label` with the same
        // per-stream miss defaults.
        if let Some(l) = crate::runtime_labels::store_lookup_recorded(name, args) {
            return l;
        }
        // ── №1033 (а): the crypto round-trip verbatim rule — the SAME
        // helper the static lane reads, the same position (after the
        // recorded-lookup principle: the specific fact wins over the
        // generic join, before the label_source table).
        if let Some(a) = args.first() {
            if let Some(l) = crate::runtime_labels::crypto_roundtrip_label(
                name,
                &self.label_of_expr_env(a, depth, overlay),
            ) {
                return l;
            }
        }
        // ── F2 (№1115, issue #2326, the owner's verdict B): the redact
        // runtime mirror — the SAME `redact_return_label` the VM lane
        // applies (vm.rs, the `Role::Lift` arm), verbatim, BEFORE the
        // generic `label_source` table (the specific registry fact wins
        // over the generic passthrough — the same principle the crypto
        // round-trip arm runs, one rule, two lanes, №952). The static
        // passthrough (semantic.rs «redact»: non-declassifying policies
        // keep the input label) is the COMPILE-time posture; the runtime
        // contract is the registry's target_conf floor
        // (`max(joined, Private)`) — without this arm the TW walk kept
        // the walk-label of the input literal (bottom) for the
        // conservative policies while the VM floored to `private,
        // trusted` — the ok_01 blind spot (the honest window is recorded
        // in ADR-0156 §5). The policy word extraction mirrors vm.rs:
        // the literal word is read, any dynamic form keeps the
        // conservative «private» fallback of `redact_return_label`. The
        // name spelling asks the SHARED module (№462/F2: a per-lane
        // literal would grow the TW/VM duplicated-name count).
        if crate::runtime_labels::is_redact_call(name) {
            let policy = args.get(1).and_then(|p| match p {
                Expr::StringLit { value, .. } => Some(value.as_str()),
                _ => None,
            });
            let arg_labels: Vec<Label> = args
                .iter()
                .map(|a| self.label_of_expr_env(a, depth, overlay))
                .collect();
            return crate::runtime_labels::redact_return_label(policy, &arg_labels);
        }
        // ── №1122 (issue #2334, ADR-0240 §2): pattern_source — the
        // reified source rides the PATTERN's own label (the join of its
        // parameter annotations, ADR-0154). The SAME stored string the
        // VM parses (`CompiledLearnableInfo.label`) — one capture at the
        // declaration site, two lanes (parity by construction). The arg
        // must be a string literal the walk can see; a dynamic name
        // falls through to the generic source rules (the dispatch
        // refusals carry the specific verdict anyway).
        if name == crate::builtins::pattern_source::NAME_PATTERN_SOURCE {
            if let Some(Expr::StringLit { value, .. }) = args.first() {
                if let Some(lp) = self.learnable_patterns.get(value) {
                    return crate::runtime_labels::pattern_source_return_label(&lp.label);
                }
            }
        }
        if let Some(l) = crate::semantic::label_source(name, args, &self.label_env_for(overlay)) {
            return l;
        }
        if let Some(l) = crate::semantic::registry_private_flow_label(name) {
            return l;
        }
        // ── №980: the receipt echo — the same table the static lane
        // consults, the same order (after the private-field bridge,
        // before the receipt bottom). The echoed reason rides its own
        // label; a missing argument falls through to the pure receipt.
        if let Some(i) = crate::sink_receipt::receipt_echo_arg(name) {
            if let Some(a) = args.get(i) {
                return self.label_of_expr_env(a, depth, overlay);
            }
        }
        if crate::sink_receipt::is_sink_receipt(name) {
            return Label::bottom();
        }
        // ── №981: a SINK's value that carries EXTERNAL data — the remote
        // response body, the host stdout, a human's answer — arrives
        // `public, untrusted`, not as the argument join. The SAME rule
        // the static lane applies, the SAME order (after the receipt arm,
        // before the join): TW is the reference oracle (ADR-0197) — the
        // oracle and the executor must carry the rule, not only `mlog
        // check`.
        if crate::sink_receipt::external_sink_return(name) {
            return Label {
                user: Default::default(),
                conf: crate::labels::Conf::Public,
                integrity: crate::labels::Integrity::Untrusted,
                consent: Default::default(),
            };
        }
        // Data flows through ordinary calls: the join of the arguments.
        let mut acc = Label::bottom();
        for a in args {
            acc = acc.join(&self.label_of_expr_env(a, depth, overlay));
        }
        // ── the runtime inter-procedural half (the №952 replacement of
        // the static summary): walk the LIVE callee body's return sites.
        if depth < RUNTIME_TAINT_DEPTH {
            if let Some(qualified) = self.pattern_lookup(name) {
                let param_names: Vec<String> =
                    qualified.params.iter().map(|p| p.name.clone()).collect();
                acc = acc.join(&self.pattern_return_summary(
                    &param_names,
                    args,
                    &qualified.body,
                    depth + 1,
                    overlay,
                ));
            }
        }
        acc
    }

    /// The overlay env for `label_source`: the ambient `label_env` plus
    /// the walk's parameter overlay.
    fn label_env_for(&self, overlay: &BTreeMap<String, Label>) -> BTreeMap<String, Label> {
        let ambient = self
            .label_env
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone();
        if overlay.is_empty() {
            return ambient;
        }
        let mut env = ambient;
        for (k, v) in overlay {
            env.insert(k.clone(), v.clone());
        }
        env
    }

    /// The runtime pattern summary: the join of the labels of ALL `return`
    /// sites in the body (recursively through the block shapes), with the
    /// parameters seeded from the CALL SITE's argument labels. This is the
    /// live replacement for the seeded static summary — the second line
    /// must work with the static gate OFF.
    pub(super) fn pattern_return_summary(
        &self,
        param_names: &[String],
        args: &[Expr],
        body: &[Statement],
        depth: usize,
        caller_overlay: &BTreeMap<String, Label>,
    ) -> Label {
        // Seed the parameter labels from the call site's argument labels.
        let mut overlay = caller_overlay.clone();
        for (param, arg) in param_names.iter().zip(args.iter()) {
            let l = self.label_of_expr_env(arg, depth, caller_overlay);
            overlay.insert(param.clone(), l);
        }
        self.summary_return_label(body, depth, &overlay)
    }

    fn summary_return_label(
        &self,
        body: &[Statement],
        depth: usize,
        overlay: &BTreeMap<String, Label>,
    ) -> Label {
        let mut acc = Label::bottom();
        for stmt in body {
            match stmt {
                Statement::Return { value, .. } => {
                    acc = acc.join(&self.label_of_expr_env(value, depth, overlay));
                }
                Statement::IfElseBlock {
                    then_body,
                    else_ifs,
                    else_body,
                    ..
                } => {
                    acc = acc.join(&self.summary_return_label(then_body, depth, overlay));
                    for (_, body) in else_ifs {
                        acc = acc.join(&self.summary_return_label(body, depth, overlay));
                    }
                    if let Some(body) = else_body {
                        acc = acc.join(&self.summary_return_label(body, depth, overlay));
                    }
                }
                Statement::IfThen { body, .. } => {
                    acc = acc.join(&self.summary_return_label(body, depth, overlay));
                }
                Statement::Each { body, .. } | Statement::EachWithIndex { body, .. } => {
                    acc = acc.join(&self.summary_return_label(body, depth, overlay));
                }
                Statement::While { body, .. } => {
                    acc = acc.join(&self.summary_return_label(body, depth, overlay));
                }
                _ => {}
            }
        }
        acc
    }

    /// The last expression-value label of a block (for BlockIfElse /
    /// MatchExpr tails): the join of the block's tail expressions.
    fn block_tail_label(
        &self,
        body: &[Statement],
        depth: usize,
        overlay: &BTreeMap<String, Label>,
    ) -> Label {
        let mut acc = Label::bottom();
        for stmt in body {
            match stmt {
                Statement::Return { value, .. } => {
                    acc = acc.join(&self.label_of_expr_env(value, depth, overlay));
                }
                Statement::ExprStmt { expr, .. } => {
                    acc = acc.join(&self.label_of_expr_env(expr, depth, overlay));
                }
                _ => {}
            }
        }
        acc
    }

    /// The value-variant floor: a typed `Secret`/`WorldState` value
    /// carries its own secrecy regardless of the walk (the opaque
    /// variants' contracts, Phase 6.4 / №355).
    pub(super) fn value_variant_label(v: &Value) -> Label {
        crate::runtime_labels::value_variant_floor(v)
    }

    /// The №952 runtime sink gate: every classified Sink checks its
    /// arguments' runtime labels against THE SAME clearance rule the
    /// static gate applies. `arg_labels` are the walk's per-argument
    /// labels (may be empty when the site has only values — the variant
    /// floor still applies). The kv sidecar records BEFORE the check so
    /// the store always reflects what was attempted.
    pub(super) fn runtime_sink_gate(
        &mut self,
        name: &str,
        arg_values: &[Value],
        arg_labels: &[Label],
        line: u32,
    ) -> Result<(), String> {
        // №952 gate = SINKS + the №951 B6 request-egress family
        // (http_get et al. check confidentiality on the request side).
        if !crate::runtime_labels::is_gated_dispatch(name) {
            return Ok(());
        }
        // №953 × №952: `--allow-unchecked` (the loud banner already fired)
        // silences the runtime second line exactly as it silences the
        // static Category-A gates — the opt-out contract is "NO gates for
        // this test run"; leak-class pins execute and fail on their own
        // asserts, not on the sink refusal.
        if self.runtime_label_gate_off {
            return Ok(());
        }
        // The kv round-trip contract: record the label the value carried
        for (i, value) in arg_values.iter().enumerate() {
            let walk_label = arg_labels.get(i).cloned().unwrap_or_else(Label::bottom);
            let label = walk_label.join(&Self::value_variant_label(value));
            crate::runtime_labels::runtime_sink_check(name, i, &label, line, self.egress_advisory)?;
        }
        // №1032 (ZG-1): the user-clearance matrix — the TW lane of the
        // runtime twin (the grant-covered denies check the ADR-0155
        // ledger, fail-closed). The walk's label carries the user
        // dimension (the Label::user set rides the same env).
        // №1059: EVERY argument, not only #0 — the VM's gate_labels_only
        // loop has run this twin per argument since №1032, and the
        // metric-read value (the reserved `internal` word, ADR-0233) may
        // sit at ANY argument position; the l0-only form was the TW/VM
        // divergence the crosscheck contract forbids. The programs this
        // newly refuses are exactly the ones the STATIC lane already
        // refuses per-argument (the walk judges every arg) — they never
        // reach the runtime outside the --allow-unchecked runs, and that
        // flag turns this whole gate off above.
        for walk_label in arg_labels.iter() {
            crate::runtime_labels::runtime_user_clearance(name, walk_label, line)?;
        }
        Ok(())
    }
}
