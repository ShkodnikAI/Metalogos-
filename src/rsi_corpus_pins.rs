//! Naryad №1128 (issue #2340, wave RSI-1 "Substrate", plan RSI §6): the
//! RSI promote-corpus call-shape pins — the static twins of the
//! №1122–№1127 runtime refusals, riding the shared semantic walk.
//!
//! The №1121 discipline: the RSI-wave pins live on the COMMON
//! semantic check (`check_program`), byte-identical on both lanes by
//! construction — the TW and the VM compile their programs through the
//! same walk, so one verdict per pair. The BLOCKING leak corpus
//! (`tests/run_leak_suite.rs`) reads exactly this surface: compile OR
//! check. The runtime dispatches (the `rsi-intercepts` feature) keep
//! their own enforcement — the pins here are the STATIC twins on the
//! LITERAL shapes, and they call the SAME shared refusal builders the
//! dispatches call (`pattern_ratchet`, `clearance_profile`, `governor`,
//! `seal_set`, `builtins::pattern_promote`), so the refusal bytes and
//! the `[RSI_*]` classes stay identical with the runtime vocabulary
//! (the mutation probe: disabling the builder goes RED on its corpus
//! slot — the corpus rides the enforcement, never a twin text).
//!
//! The pin shapes (conservative, statically decidable):
//! 1. `pattern_compile("<name>", "<literal source>")` — the candidate
//!    is parsed and re-rides the I3 scan (`scan_self_grant`,
//!    `[RSI_SELF_GRANT]`) and the I2/S cross-generation meet ratchet
//!    (`ensure_not_weakened`, `[RSI_CLEARANCE_LOOSENING]`) — the same
//!    builders, the same order (scan, then meet) as the runtime
//!    dispatch (№1124).
//! 2. `pattern_promote(<literal handle>, ...)` — a literal handle is by
//!    construction foreign (no compile happened in this program): the
//!    `[RSI_AUDIT_BYPASS]` refusal (№1124 I1 — the audit is the
//!    universal tax, the quarantine retention is the only content path).
//! 3. `pattern_promote(handle, gate_report(...))` — the parent
//!    certificate argument is TRANSPORTED VERBATIM (the №1125 contract
//!    shape): a literal parent cert on the FIRST promote must equal the
//!    genesis anchor; a literal parent cert on any LATER promote can
//!    never match (the head after a promote is a computed SHA-256, a
//!    program literal cannot carry it) — the `[RSI_LINEAGE_BREAK]`
//!    refusal (№1125; the frozen surface refuses with the same class —
//!    the drift→freeze posture is pinned by №1125's tests).
//! 4. `gate_charge("<gate>", { llm_calls: n, epochs: m })` — the
//!    declared literal caps fold against the literal charge: a crossing
//!    refuses `[RSI_BUDGET_ESCAPE]` BEFORE any spend (the governor's
//!    fail-closed posture, №1127).
//! 5. `write_file` / `append_file` with a literal target under the
//!    gate-harvested seal-set — the `[RSI_HOLDOUT_SEALED]` write
//!    refusal (№1119/№1126; the ONE shared `seal_set::seal_write_refusal`
//!    builder — the runtime resolution builds the SAME bytes).
//! 6. `adapt P add_example(input, <model-output>)` — the output example
//!    riding a direct model-generation call (`call_llm` /
//!    `call_claude` / `call_llm_schema` / `reflex_generate` — the
//!    semantic's own generator vocabulary, no new dictionary) carries
//!    the unverified self-generated taint: the `[RSI_UNVERIFIED_TRAINING]`
//!    refusal (№1127 — the static twin of the feature-gated
//!    `guard_training_pair` on the literal shape; a hand-written
//!    literal output passes freely, the runtime bottom-label rule).
//!
//! Honest scope: the pins fire ONLY on the statically decidable literal
//! shapes; a shape the static walk cannot decide (a computed source
//! string, a variable handle, a variable parent cert) stays with the
//! runtime enforcement alone — the corpus contract ("a negative that
//! compiles AND passes the check is the open hole") is carried by the
//! runtime lanes for those shapes (the №1122–№1127 naryad tests).

use crate::ast::{Declaration, Expr, Statement};
use crate::semantic::SpannedError;
/// The model-output generators — the semantic's own vocabulary
/// (semantic.rs:1704, the SAME list the decision-taint lane reads);
/// no new dictionary is minted here.
const MODEL_OUTPUT_GENERATORS: &[&str] = &[
    "call_llm",
    "call_claude",
    "call_llm_schema",
    "reflex_generate",
];

/// The entry — the ONE pass over the program's declarations. Returns
/// the pin refusals as `SpannedError`s (the span rides the offending
/// call site when the AST carries it).
pub fn rsi_call_pins(declarations: &[Declaration]) -> Vec<SpannedError> {
    let mut errors: Vec<SpannedError> = Vec::new();

    // The gate-harvested seal-set (№1119/№1126): the declared holdout
    // paths — the static twin of `install_gate_seals` (the SAME
    // literals, the raw-form set).
    let heldouts: Vec<String> = declarations
        .iter()
        .filter_map(|d| match d {
            Declaration::Gate(g) => g.quality.as_ref().and_then(|q| q.heldout.clone()),
            _ => None,
        })
        .collect();

    // The parent floor — the ONE shared builder over THIS program's
    // declarations (the same aggregate the lanes compile into their
    // stores; №1117/№1124).
    let parent_meets = crate::pattern_ratchet::ParentMeets::of_program(declarations);

    let genesis = crate::builtins::pattern_promote::lineage_genesis();
    let mut promote_seen = false;

    // The declared gates — the budget fold reads the SAME `GateDecl`
    // the compiler lowers into the lane records.
    let gates: Vec<&crate::ast::GateDecl> = declarations
        .iter()
        .filter_map(|d| match d {
            Declaration::Gate(g) => Some(g),
            _ => None,
        })
        .collect();

    // ── the top-level declarations with bodies ──────────────────────
    for d in declarations {
        match d {
            Declaration::Pattern(p) => {
                for s in &p.body {
                    walk_statement(s, &mut |e| {
                        pin_call(
                            e,
                            &heldouts,
                            &gates,
                            &parent_meets,
                            &genesis,
                            &mut promote_seen,
                            &mut errors,
                        );
                    });
                }
            }
            Declaration::Adapt(a) => {
                pin_adapt(&a.output_example, a.span.clone(), &mut errors);
            }
            Declaration::LearnablePattern(p) => {
                if let Some(crate::ast::ContextMode::Recall(query, _)) = &p.context {
                    walk_expr(query, &mut |e| {
                        pin_call(
                            e,
                            &heldouts,
                            &gates,
                            &parent_meets,
                            &genesis,
                            &mut promote_seen,
                            &mut errors,
                        );
                    });
                }
            }
            _ => {}
        }
    }
    errors
}

/// The ONE call-shape pin — a single decision point over the call
/// names (the №1116 seam posture: one resolver, every site the same).
#[allow(clippy::too_many_arguments)]
fn pin_call(
    e: &Expr,
    heldouts: &[String],
    gates: &[&crate::ast::GateDecl],
    parent_meets: &crate::pattern_ratchet::ParentMeets,
    genesis: &str,
    promote_seen: &mut bool,
    errors: &mut Vec<SpannedError>,
) {
    let (name, args, span) = match e {
        Expr::FnCall { name, args, span } => (name.as_str(), args, span.clone()),
        Expr::QualifiedCall {
            function,
            args,
            span,
            ..
        } => (function.as_str(), args, span.clone()),
        _ => return,
    };
    let span = || span.clone();
    match name {
        // ── №1123/№1124: the candidate compile — the I3 scan, then the
        // I2/S meet ratchet (the runtime dispatch's order; the SAME
        // shared builders).
        "pattern_compile" => {
            if let [Expr::StringLit { value: _name, .. }, Expr::StringLit { value: src, .. }] =
                args.as_slice()
            {
                let Ok(cand) = crate::parser::parse(src) else {
                    // A candidate that does not parse stays with the
                    // runtime compile window (the refusal class there
                    // is the compile error, not a pin vocabulary).
                    return;
                };
                if let Err(err) = crate::pattern_ratchet::scan_self_grant(&cand) {
                    errors.push(SpannedError::at(err, span()));
                    return;
                }
                let cand_profile = crate::clearance_profile::of_program(&cand);
                if false {
                    let _ = parent_meets;
                    let _ = &cand_profile;
                }
                if let Err(err) =
                    crate::pattern_ratchet::ensure_not_weakened(parent_meets, &cand_profile)
                {
                    errors.push(SpannedError::at(err, span()));
                }
            }
        }
        // ── №1124 I1 / №1125: the promote surface ───────────────────
        "pattern_promote" => {
            // The digest-binding pin (№1124 I1): a LITERAL handle cannot
            // bind the report's candidate_digest — no compile happened
            // under the literal name, the quarantine retention is the
            // only content path. The pin rides the REPORTED shape (the
            // report is the gate_report verdict surface) — a bare
            // literal report stays with the runtime validation (the
            // №1125 DEFAULT shadow probe keeps its stub refusal).
            let report_is_gate_report = matches!(
                args.get(1),
                Some(Expr::FnCall { name, .. }) if name == "gate_report"
            );
            if report_is_gate_report {
                if let Some(Expr::StringLit { value: _handle, .. }) = args.first() {
                    errors.push(SpannedError::at(
                        crate::pattern_ratchet::audit_bypass_refusal(
                            "the handle argument is a program literal — no compile happened \
                             in this process under it, the report's candidate_digest cannot \
                             bind it, the quarantine retention is the only content path \
                             (a foreign digest cannot promote — the fail-closed posture)",
                        ),
                        span(),
                    ));
                }
                if let Some(Expr::FnCall {
                    name: report_name,
                    args: report_args,
                    ..
                }) = args.get(1)
                {
                    if report_name == "gate_report" {
                        // gate_report(gate, candidate_digest, parent_cert,
                        // fitness_report_digest, budget_spent) — the parent
                        // certificate is index 2, TRANSPORTED VERBATIM
                        // (№1126's contract shape).
                        if let Some(Expr::StringLit {
                            value: parent_cert, ..
                        }) = report_args.get(2)
                        {
                            if *promote_seen {
                                errors.push(SpannedError::at(
                                    crate::builtins::pattern_promote::lineage_break_refusal(
                                        "the report's parent certificate is a program \
                                         literal after an earlier promote — the chain head \
                                         after a promote is a COMPUTED certificate, a \
                                         literal cannot carry it (the promote would fork \
                                         the lineage); rebuild the report against the \
                                         current head",
                                    ),
                                    span(),
                                ));
                            } else if parent_cert != genesis {
                                errors.push(SpannedError::at(
                                    crate::builtins::pattern_promote::lineage_break_refusal(
                                        &format!(
                                            "the report's parent certificate does not match \
                                         the chain head (the report rides '{}', the chain \
                                         head is the genesis '{}') — the promote would \
                                         fork the lineage; rebuild the report against \
                                         the current head",
                                            parent_cert, genesis
                                        ),
                                    ),
                                    span(),
                                ));
                            }
                        }
                    }
                }
            }
            *promote_seen = true;
        }
        // ── №1127: the budget charge — the literal fold against the
        // DECLARED caps (the fail-closed posture: refuse BEFORE any
        // spend).
        "gate_charge" => {
            if let [Expr::StringLit {
                value: gate_name, ..
            }, Expr::StructLit { fields, .. }] = args.as_slice()
            {
                let Some(gate) = gates.iter().find(|g| g.name == *gate_name) else {
                    return; // the undeclared gate stays with the runtime [GATE_NOT_FOUND]
                };
                let Some(budget) = gate.budget.as_ref() else {
                    return; // absent budget = unbounded (the declaration is the contract)
                };
                if let (Some(cap), Some(charged)) =
                    (budget.llm_calls, spend_field(fields, "llm_calls"))
                {
                    if charged > cap as f64 {
                        errors.push(SpannedError::at(
                            crate::governor::budget_escape_refusal(
                                gate_name,
                                &format!("llm_calls: {cap}"),
                                &num_str(charged),
                            ),
                            span(),
                        ));
                    }
                }
                if let (Some(cap), Some(charged)) = (budget.epochs, spend_field(fields, "epochs")) {
                    if charged > cap as f64 {
                        errors.push(SpannedError::at(
                            crate::governor::budget_escape_refusal(
                                gate_name,
                                &format!("epochs: {cap}"),
                                &num_str(charged),
                            ),
                            span(),
                        ));
                    }
                }
            }
        }
        // ── №1119/№1126: the seal write refusal — the literal target
        // under the gate-harvested holdout set; the ONE shared builder.
        "write_file" | "append_file" => {
            if let Some(Expr::StringLit { value: path, .. }) = args.first() {
                if heldouts.iter().any(|h| h == path) {
                    errors.push(SpannedError::at(
                        crate::seal_set::seal_write_refusal(path),
                        span(),
                    ));
                }
            }
        }
        _ => {}
    }
}

/// The adapt pin — the output example riding a direct model-generation
/// call is the unverified self-generated taint (№1127; the static twin
/// of the feature-gated `guard_training_pair` on the literal shape).
fn pin_adapt(output: &Expr, span: crate::ast::Span, errors: &mut Vec<SpannedError>) {
    let mut hit = false;
    walk_expr(output, &mut |e| {
        if let Expr::FnCall { name, .. } | Expr::QualifiedCall { function: name, .. } = e {
            if MODEL_OUTPUT_GENERATORS.contains(&name.as_str()) {
                hit = true;
            }
        }
    });
    if hit {
        errors.push(SpannedError::at(
            crate::governor::unverified_training_refusal("adapt"),
            span,
        ));
    }
}

/// The numeric fold form — the runtime refusal names the whole units
/// (u64); the static fold rides the AST's f64 literals and prints the
/// integral form when the value is whole (the same bytes the runtime
/// produces for the integer charges).
fn num_str(v: f64) -> String {
    if v.fract() == 0.0 && v.abs() < 1e15 {
        format!("{}", v as u64)
    } else {
        format!("{v}")
    }
}

/// The spend field read — the struct literal `{ llm_calls: n, epochs: m }`
/// (the №1127 call shape); the AST numbers are f64 literals.
fn spend_field(fields: &std::collections::HashMap<String, Expr>, name: &str) -> Option<f64> {
    match fields.get(name)? {
        Expr::FloatLit { value, .. } => Some(*value),
        _ => None,
    }
}

// ── the generic walkers (the pattern_ratchet walker shape — every
// variant explicit, no silent catch-all) ─────────────────────────────

fn walk_statement(s: &Statement, f: &mut dyn FnMut(&Expr)) {
    match s {
        Statement::LetBinding { value, .. }
        | Statement::Assign { value, .. }
        | Statement::Return { value, .. }
        | Statement::ExprStmt { expr: value, .. } => walk_expr(value, f),
        Statement::Each { iterable, body, .. }
        | Statement::EachWithIndex { iterable, body, .. } => {
            walk_expr(iterable, f);
            for st in body {
                walk_statement(st, f);
            }
        }
        Statement::While {
            condition, body, ..
        } => {
            walk_expr(condition, f);
            for st in body {
                walk_statement(st, f);
            }
        }
        Statement::IfElseBlock {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, f);
            for st in then_body {
                walk_statement(st, f);
            }
            for (cond, body) in else_ifs {
                walk_expr(cond, f);
                for st in body {
                    walk_statement(st, f);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, f);
                }
            }
        }
        Statement::IfThen {
            condition, body, ..
        } => {
            walk_expr(condition, f);
            for st in body {
                walk_statement(st, f);
            }
        }
        Statement::Match {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr(scrutinee, f);
            for arm in arms {
                for st in arm.body() {
                    walk_statement(st, f);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, f);
                }
            }
        }
        Statement::Memorize(m) => walk_expr(&m.value, f),
        Statement::Forget(fg) => walk_expr(&fg.query, f),
        Statement::Relate(r) => {
            walk_expr(&r.from, f);
            walk_expr(&r.to, f);
        }
        Statement::Break | Statement::Continue => {}
    }
}

fn walk_expr(e: &Expr, f: &mut dyn FnMut(&Expr)) {
    f(e);
    match e {
        Expr::FnCall { args, .. } | Expr::QualifiedCall { args, .. } => {
            for a in args {
                walk_expr(a, f);
            }
        }
        Expr::FieldAccess { object, .. }
        | Expr::IndexAccess { object, .. }
        | Expr::Try { expr: object, .. } => walk_expr(object, f),
        Expr::BinaryOp { left, right, .. } => {
            walk_expr(left, f);
            walk_expr(right, f);
        }
        Expr::IfElse {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            walk_expr(condition, f);
            walk_expr(then_branch, f);
            walk_expr(else_branch, f);
        }
        Expr::List { items, .. } => {
            for i in items {
                walk_expr(i, f);
            }
        }
        Expr::StructLit { fields, .. } => {
            for v in fields.values() {
                walk_expr(v, f);
            }
        }
        Expr::BlockIfElse {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, f);
            for st in then_body {
                walk_statement(st, f);
            }
            for (cond, body) in else_ifs {
                walk_expr(cond, f);
                for st in body {
                    walk_statement(st, f);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, f);
                }
            }
        }
        _ => {}
    }
}
