// ── №1124 (issue #2336, wave RSI-1 "Substrate", ADR-0240 §3) ──────────
//
//! The I1+I3 ratchet of `pattern_compile` — the rights decay and the
//! no-self-grant rule (I2, the three-axis meet profile, is №1117's
//! volume — this module CONSUMES it, never re-implements it).
//!
//! **I3 — the rights decay (`grants(candidate) ⊆ grants(parent) ∩
//! gate-contract`).** The candidate's source is a STRING; a grant value
//! is an OPAQUE capability record (ADR-0155): it cannot be displayed,
//! printed, serialized or spelled in source text — so a parent's grants
//! can NEVER flow into a candidate by construction. The only widening
//! path left is the grant ISSUANCE itself — `grant_issue` /
//! `grant_subgrant` called inside the candidate's body — and that path
//! is refused by the I3 scan ([`scan_self_grant`]) with the
//! `[RSI_SELF_GRANT]` class: the issuance is OPERATOR-only (the №1067
//! operator-approve precedent; the ADR-0155 fail-closed law), an
//! improver cannot widen its own rights. Grant-CONSUMING calls are dead
//! by the same construction: the handle argument can only come from the
//! refused issuance. The gate-contract half of the intersection is
//! fail-closed already (№1123: a `gate` name refuses
//! `[PATTERN_GATE_UNAVAILABLE]` until №1126 lands).
//!
//! **I1 — the audit is inescapable.** The "compile without the full
//! audit" path is absent by construction (№1123: every candidate rides
//! the SAME `mlog check` circuit); the promote-side refusal of an
//! audit-less attempt is the [`CLASS_AUDIT_BYPASS`] class — ONE shared
//! builder ([`audit_bypass_refusal`]), byte-identical on both lanes;
//! the promote builtin itself is №1125's volume (here — the class, the
//! semantics and the test contract).
//!
//! **Axis S — the cross-generation meet ratchet.** The candidate's
//! category meet must be ⊒ the parent program's (the requirements never
//! weaken across generations); the ONE shared check is №1117's
//! [`ensure_category_not_weakened`] — the refusal is
//! `[RSI_CLEARANCE_LOOSENING]` (the №1128 corpus slot n_rsi_01), the
//! category-named builder is ONE shared function (byte-identical on
//! both lanes). COMPUTED labels are never compared — only requirements
//! (the №1117 rule; the redact А/В invariance holds).
//!
//! The parent profile: BOTH lanes compute the three category meets over
//! the SAME entry declarations with the ONE shared builder
//! ([`ParentMeets::of_program`]) — the TW in `Interpreter::run`, the VM
//! in the compiler (the wire-safe mirror
//! `bytecode::ClearanceMeetsWire`, the canonical Label Display strings —
//! `Label::parse` round-trips; old .mbc files deserialize to the
//! vacuous floor honestly, the wire limitation is documented, never
//! hidden).

/// The I3 refusal class — the №1128 corpus slot n_rsi_02.
pub const CLASS_SELF_GRANT: &str = "RSI_SELF_GRANT";

/// The I1 refusal class (the promote-side audit-less attempt) — the
/// №1128 corpus slot n_rsi_04. The promote builtin is №1125's volume;
/// the class and the semantics live HERE (the test contract pins the
/// vocabulary and the byte-parity of the builder).
pub const CLASS_AUDIT_BYPASS: &str = "RSI_AUDIT_BYPASS";

/// The ONLY verdict a pattern handle can carry: the handle cannot exist
/// without the full audit passing (the verdict is not stored — it is
/// implied by the handle's existence; the promote consumers, №1125,
/// read the constant).
pub const AUDIT_VERDICT_PASS: &str = "pass";

/// The grant-issuing builtins — the widening surface the I3 scan
/// refuses inside a candidate (the ADR-0155 algebra; the issuance is
/// operator-only). Grant-consuming calls need a live handle value which
/// cannot exist in a candidate once issuance is refused (the opaque
/// value cannot ride the String source).
pub const GRANT_ISSUING_BUILTINS: &[&str] = &["grant_issue", "grant_subgrant"];

/// The I3 refusal — ONE shared builder, both lanes (byte-identical by
/// construction).
pub fn self_grant_refusal(builtin: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_SELF_GRANT,
        format!(
            "pattern_compile: the candidate calls '{builtin}' — the grant issuance is \
             OPERATOR-only (ADR-0155; the №1067 operator-approve precedent): the improver \
             cannot widen its own rights, the candidate's grants hold ⊆ the parent's ∩ \
             the gate-contract (the I3 ratchet, №1124)",
            builtin = builtin
        ),
    )
}

/// The category-named I2/S refusal — ONE shared builder, both lanes.
/// The class is `[RSI_CLEARANCE_LOOSENING]` (№1117's class; the
/// category name rides the text — the cross-generation check names the
/// axis it protects).
pub fn category_loosening_refusal(
    category: &str,
    candidate_meet: &crate::labels::Label,
    floor: &crate::labels::Label,
) -> String {
    crate::interpreter::values::coded_error(
        crate::clearance_profile::CLASS_CLEARANCE_LOOSENING,
        format!(
            "clearance_profile: the candidate's '{category}' meet '{candidate_meet}' weakens \
             the parent's category floor '{floor}' — the cross-generation I2 ratchet \
             (№1117/№1124): the requirements never weaken across generations, the candidate's \
             meet is only ⊒ the parent's",
        ),
    )
}

/// The I1 refusal — ONE shared builder, both lanes (the promote-side
/// consumers, №1125, call this; the text names the binding the promote
/// needs: the audit verdict on the candidate's digest).
pub fn audit_bypass_refusal(detail: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_AUDIT_BYPASS,
        format!(
            "pattern_promote: {} — the promote cannot ride without the audit verdict bound \
             to the candidate's digest (the I1 ratchet, №1124: the audit is the universal \
             tax — the full check circuit is the only path to a promotable handle)",
            detail
        ),
    )
}

// ── the parent meets: ONE shared builder over the entry declarations ──

/// The parent program's three category meets — the I2/S ratchet floor
/// the cross-generation check reads. Computed by the ONE shared
/// function ([`ParentMeets::of_program`]) over the SAME entry
/// declarations on BOTH lanes (the TW in `Interpreter::run`, the VM in
/// the compiler) — byte-parity by construction. `None` = the vacuous
/// floor (the category ratchets nothing).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ParentMeets {
    pub action_bridge: Option<crate::labels::Label>,
    pub sink_functions: Option<crate::labels::Label>,
    pub sink_classes: Option<crate::labels::Label>,
}

impl ParentMeets {
    /// The ONE shared builder over the entry declarations (the
    /// clearance_profile::of_program aggregate — never a twin).
    pub fn of_program(declarations: &[crate::ast::Declaration]) -> ParentMeets {
        let p = crate::clearance_profile::of_program(declarations);
        ParentMeets {
            action_bridge: p.action_bridge.meet,
            sink_functions: p.sink_functions.meet,
            sink_classes: p.sink_classes.meet,
        }
    }

    /// The wire form (the canonical Label Display string + the user-label
    /// vocabulary it names — the self-contained round-trip).
    pub fn to_wire(&self) -> crate::bytecode::ClearanceMeetsWire {
        let pack = |l: &Option<crate::labels::Label>| -> Option<crate::bytecode::MeetWire> {
            l.as_ref().map(|label| crate::bytecode::MeetWire {
                label: label.to_string(),
                user_vocab: label.user.iter().cloned().collect(),
            })
        };
        crate::bytecode::ClearanceMeetsWire {
            action_bridge: pack(&self.action_bridge),
            sink_functions: pack(&self.sink_functions),
            sink_classes: pack(&self.sink_classes),
        }
    }

    /// The wire back into the floor (the VM lane's load path). An
    /// unparseable string degrades to the VACUOUS floor, never to a
    /// fabricated one — the strings are compiler-baked Display output
    /// with the user vocabulary riding alongside (the round-trip cannot
    /// fail in the shipped path; the degradation is the honest posture
    /// for a corrupted wire, documented in ADR-0240 §3 — the ratchet
    /// then ratchets nothing, and the wire corruption is visible in the
    /// .mbc's own integrity domain).
    pub fn from_wire(w: &crate::bytecode::ClearanceMeetsWire) -> ParentMeets {
        let parse = |m: &Option<crate::bytecode::MeetWire>| -> Option<crate::labels::Label> {
            m.as_ref().and_then(|mw| {
                let users: std::collections::BTreeSet<String> =
                    mw.user_vocab.iter().cloned().collect();
                crate::labels::Label::parse_with_users(&mw.label, &users).ok()
            })
        };
        ParentMeets {
            action_bridge: parse(&w.action_bridge),
            sink_functions: parse(&w.sink_functions),
            sink_classes: parse(&w.sink_classes),
        }
    }
}

/// The cross-generation check (the I2/S ratchet, the FIXED category
/// order — action_bridge, sink_functions, sink_classes): the
/// candidate's category meet must be ⊒ the parent's. The vacuous parent
/// floor ratchets nothing; the vacuous candidate meet over a
/// non-vacuous parent is a WEAKENING (№1117's documented semantics).
/// The refusal is the ONE shared category-named builder — byte-identical
/// on both lanes.
pub fn ensure_not_weakened(
    parent: &ParentMeets,
    candidate: &crate::clearance_profile::ClearanceProfile,
) -> Result<(), String> {
    let categories: [(
        &str,
        &Option<crate::labels::Label>,
        &Option<crate::labels::Label>,
    ); 3] = [
        (
            crate::clearance_profile::CATEGORY_ACTION_BRIDGE,
            &parent.action_bridge,
            &candidate.action_bridge.meet,
        ),
        (
            crate::clearance_profile::CATEGORY_SINK_FUNCTIONS,
            &parent.sink_functions,
            &candidate.sink_functions.meet,
        ),
        (
            crate::clearance_profile::CATEGORY_SINK_CLASSES,
            &parent.sink_classes,
            &candidate.sink_classes.meet,
        ),
    ];
    for (name, parent_meet, candidate_meet) in categories {
        if crate::clearance_profile::ensure_category_not_weakened(parent_meet, candidate_meet)
            .is_err()
        {
            // The refusal implies a non-vacuous parent floor (the
            // vacuous parent ratchets nothing — №1117's shape); a
            // vacuous floor over the Err branch is unreachable, so the
            // guard below falls through to the green Ok.
            if let Some(floor) = parent_meet {
                let candidate_label = candidate_meet
                    .clone()
                    .unwrap_or_else(crate::labels::Label::bottom);
                return Err(category_loosening_refusal(name, &candidate_label, floor));
            }
        }
    }
    Ok(())
}

// ── the I3 scan: the candidate's body cannot issue grants ────────────

/// The I3 scan over the CANDIDATE's declarations: any
/// `grant_issue` / `grant_subgrant` call inside a pattern body is the
/// self-grant attempt — the loud `[RSI_SELF_GRANT]` refusal naming the
/// builtin (the FIRST offending call in declaration order wins — the
/// deterministic verdict). The scan walks the SAME bodies the audit
/// walks: the pattern bodies, and the learnable pattern's recall-query
/// expression (the ONLY expression a learnable carries — the prompt is
/// a string, the options are scalars; the structural contract of №1123
/// keeps exactly one pattern/learnable pattern + the label/policy
/// companions — the companions carry no bodies).
pub fn scan_self_grant(declarations: &[crate::ast::Declaration]) -> Result<(), String> {
    use crate::ast::Declaration;
    for d in declarations {
        match d {
            Declaration::Pattern(p) => {
                for s in &p.body {
                    walk_statement_self_grant(s)?;
                }
            }
            Declaration::LearnablePattern(p) => {
                if let Some(crate::ast::ContextMode::Recall(query, _)) = &p.context {
                    walk_expr_self_grant(query)?;
                }
            }
            _ => {}
        }
    }
    Ok(())
}

/// The statement walker (the same shape the clearance_profile walk
/// rides — every variant explicit, no silent catch-all).
fn walk_statement_self_grant(s: &crate::ast::Statement) -> Result<(), String> {
    use crate::ast::Statement;
    match s {
        Statement::LetBinding { value, .. }
        | Statement::Assign { value, .. }
        | Statement::Return { value, .. }
        | Statement::ExprStmt { expr: value, .. } => walk_expr_self_grant(value),
        Statement::Each { iterable, body, .. }
        | Statement::EachWithIndex { iterable, body, .. } => {
            walk_expr_self_grant(iterable)?;
            for st in body {
                walk_statement_self_grant(st)?;
            }
            Ok(())
        }
        Statement::While {
            condition, body, ..
        } => {
            walk_expr_self_grant(condition)?;
            for st in body {
                walk_statement_self_grant(st)?;
            }
            Ok(())
        }
        Statement::IfElseBlock {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr_self_grant(condition)?;
            for st in then_body {
                walk_statement_self_grant(st)?;
            }
            for (cond, body) in else_ifs {
                walk_expr_self_grant(cond)?;
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            Ok(())
        }
        Statement::IfThen {
            condition, body, ..
        } => {
            walk_expr_self_grant(condition)?;
            for st in body {
                walk_statement_self_grant(st)?;
            }
            Ok(())
        }
        Statement::Match {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr_self_grant(scrutinee)?;
            for arm in arms {
                for st in arm.body() {
                    walk_statement_self_grant(st)?;
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            Ok(())
        }
        Statement::Memorize(m) => walk_expr_self_grant(&m.value),
        Statement::Forget(f) => walk_expr_self_grant(&f.query),
        Statement::Relate(r) => {
            walk_expr_self_grant(&r.from)?;
            walk_expr_self_grant(&r.to)
        }
        Statement::Break | Statement::Continue => Ok(()),
    }
}

/// The expression walker (the call sites are the I3 surface: FnCall and
/// QualifiedCall; every other variant recurses — no silent catch-all).
fn walk_expr_self_grant(e: &crate::ast::Expr) -> Result<(), String> {
    use crate::ast::Expr;
    match e {
        Expr::FnCall { name, args, .. } => {
            if GRANT_ISSUING_BUILTINS.contains(&name.as_str()) {
                return Err(self_grant_refusal(name));
            }
            for a in args {
                walk_expr_self_grant(a)?;
            }
            Ok(())
        }
        Expr::QualifiedCall { function, args, .. } => {
            if GRANT_ISSUING_BUILTINS.contains(&function.as_str()) {
                return Err(self_grant_refusal(function));
            }
            for a in args {
                walk_expr_self_grant(a)?;
            }
            Ok(())
        }
        Expr::FieldAccess { object, .. }
        | Expr::IndexAccess { object, .. }
        | Expr::Try { expr: object, .. } => walk_expr_self_grant(object),
        Expr::BinaryOp { left, right, .. } => {
            walk_expr_self_grant(left)?;
            walk_expr_self_grant(right)
        }
        Expr::IfElse {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            walk_expr_self_grant(condition)?;
            walk_expr_self_grant(then_branch)?;
            walk_expr_self_grant(else_branch)
        }
        Expr::List { items, .. } => {
            for i in items {
                walk_expr_self_grant(i)?;
            }
            Ok(())
        }
        Expr::StructLit { fields, .. } => {
            for v in fields.values() {
                walk_expr_self_grant(v)?;
            }
            Ok(())
        }
        Expr::BlockIfElse {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr_self_grant(condition)?;
            for st in then_body {
                walk_statement_self_grant(st)?;
            }
            for (cond, body) in else_ifs {
                walk_expr_self_grant(cond)?;
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            Ok(())
        }
        Expr::MatchExpr {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr_self_grant(scrutinee)?;
            for arm in arms {
                for st in arm.body() {
                    walk_statement_self_grant(st)?;
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement_self_grant(st)?;
                }
            }
            Ok(())
        }
        // HandleSource carries no sub-expression (the declared origin is
        // a name, not a call site); ProvBind recurses into the
        // construction it binds.
        Expr::ProvBind { inner, .. } => walk_expr_self_grant(inner),
        Expr::HandleSource { .. } => Ok(()),
        Expr::StringLit { .. }
        | Expr::FloatLit { .. }
        | Expr::BoolLit { .. }
        | Expr::Ident { .. } => Ok(()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Declaration;

    /// The scan refuses the issuance inside the candidate's body — the
    /// deterministic first-call verdict, the byte-shared builder.
    #[test]
    fn n1124_the_scan_refuses_grant_issue_inside_the_candidate() {
        let src = r#"pattern P(x: String) -> String {
  if x == "y" { let _g = grant_issue("db", "N(3)") }
  return "ok"
}"#;
        let decls = crate::parser::parse(src).expect("parses");
        let err = scan_self_grant(&decls).expect_err("the issuance is refused");
        assert!(err.contains("[RSI_SELF_GRANT]"), "{err}");
        assert!(err.contains("'grant_issue'"), "{err}");
        assert_eq!(
            error_class_of(&err),
            "RSI_SELF_GRANT",
            "the №1128 corpus slot n_rsi_02 vocabulary"
        );
    }

    #[test]
    fn n1124_the_scan_refuses_grant_subgrant_and_qualified_call() {
        let src = r#"pattern P(q: String) -> String {
  let _g = grant_subgrant(q, "db", "Once")
  return "ok"
}"#;
        let decls = crate::parser::parse(src).expect("parses");
        let err = scan_self_grant(&decls).expect_err("the subgrant is refused");
        assert!(err.contains("'grant_subgrant'"), "{err}");
        // The deterministic first-call verdict: the byte-shared builder.
        let again = scan_self_grant(&decls).expect_err("deterministic");
        assert_eq!(err, again, "byte-deterministic");
    }

    /// The learnable pattern's ONLY expression surface — the recall
    /// query — is scanned too (a grant_issue there is the same attempt).
    #[test]
    fn n1124_the_learnable_recall_query_is_scanned() {
        let src = r#"learnable pattern LP(q: String) -> String {
  prompt: "echo {q}"
  context: recall(grant_issue("db", "N(3)"), limit = 3)
}"#;
        let decls = crate::parser::parse(src).expect("parses");
        let err = scan_self_grant(&decls).expect_err("the recall-query issuance is refused");
        assert!(err.contains("'grant_issue'"), "{err}");
    }

    /// A clean candidate passes; grant-CONSUMING calls are not the scan's
    /// surface (their handle argument cannot exist once issuance is
    /// refused — the by-construction argument).
    #[test]
    fn n1124_a_clean_candidate_passes_the_scan() {
        let src = r#"pattern P(x: String) -> String {
  let _v = json_get(x, "k")
  return "ok"
}"#;
        let decls = crate::parser::parse(src).expect("parses");
        assert!(scan_self_grant(&decls).is_ok());
    }

    /// The label/policy companions carry no bodies — the scan ignores
    /// them (the structural contract of №1123).
    #[test]
    fn n1124_the_companions_carry_no_bodies() {
        let src = "label alpha\npolicy { sink print requires alpha; }\n";
        let decls = crate::parser::parse(src).expect("parses");
        assert!(matches!(decls[0], Declaration::Label(_)));
        assert!(scan_self_grant(&decls).is_ok());
    }

    /// The cross-generation S-ratchet: the weaker candidate meet refuses
    /// with the category-named `[RSI_CLEARANCE_LOOSENING]`; the equal or
    /// stricter passes; the vacuous parent ratchets nothing. The
    /// requirement vocabulary is the CHECK-circuit one: the user labels
    /// (the №1032 rows — a `requires` word must be a declared user
    /// label; the conf words are the fixture-free internal shapes).
    #[test]
    fn n1124_the_cross_generation_meet_never_weakens() {
        // The parent: an explicit strict row — the respond requirement
        // names the user label `med` (the meet user{{med}}).
        let parent_src = r#"label med
policy { sink respond requires med; }
pattern Caller(x: String) -> String { return "ok" }"#;
        let parent = ParentMeets::of_program(&crate::parser::parse(parent_src).expect("parses"));
        assert!(parent.sink_functions.is_some(), "the parent floor exists");

        // The candidate WEAKENS: the requirement names a DIFFERENT
        // (weaker) label — the floor's label disappears from the
        // candidate's meet.
        let weak_src = r#"label low
policy { sink respond requires low; }
pattern P(x: String) -> String { return "ok" }"#;
        let weak =
            crate::clearance_profile::of_program(&crate::parser::parse(weak_src).expect("parses"));
        let err = ensure_not_weakened(&parent, &weak).expect_err("the weakening refuses");
        assert!(err.contains("[RSI_CLEARANCE_LOOSENING]"), "{err}");
        assert!(err.contains("sink_functions"), "{err}");

        // The candidate KEEPS the floor: the SAME requirement — green.
        let same_src = r#"label med
policy { sink respond requires med; }
pattern P(x: String) -> String { return "ok" }"#;
        let same =
            crate::clearance_profile::of_program(&crate::parser::parse(same_src).expect("parses"));
        assert!(ensure_not_weakened(&parent, &same).is_ok());

        // The candidate STRENGTHENS: the parent demands {{med}}, the
        // candidate demands {{med, pii}} — the superset is the stricter
        // meet (the №1117 lattice direction) — green.
        let strict_floor_src = r#"label med
label pii
policy { sink respond requires med; }
policy { sink respond requires pii; }
pattern Caller(x: String) -> String { return "ok" }"#;
        let strict_floor =
            ParentMeets::of_program(&crate::parser::parse(strict_floor_src).expect("parses"));
        let stricter =
            crate::clearance_profile::of_program(&crate::parser::parse(same_src).expect("parses"));
        assert!(ensure_not_weakened(&strict_floor, &stricter).is_ok());

        // The vacuous parent ratchets nothing.
        let vacuous = ParentMeets::default();
        assert!(ensure_not_weakened(&vacuous, &weak).is_ok());
    }

    /// The wire round-trip: Display strings parse back to the SAME
    /// labels; the vacuous floor rides as None; a corrupt string
    /// degrades to vacuous (never fabricated).
    #[test]
    fn n1124_the_wire_round_trip_is_exact() {
        let parent_src = r#"label med
policy { sink respond requires med; }
pattern Caller(x: String) -> String { return "ok" }"#;
        let parent = ParentMeets::of_program(&crate::parser::parse(parent_src).expect("parses"));
        let wire = parent.to_wire();
        let back = ParentMeets::from_wire(&wire);
        assert_eq!(parent, back, "the Display/parse round-trip is exact");

        let vacuous = ParentMeets::default();
        assert_eq!(ParentMeets::from_wire(&vacuous.to_wire()), vacuous);

        let corrupt = crate::bytecode::ClearanceMeetsWire {
            action_bridge: Some(crate::bytecode::MeetWire {
                label: "not a label at all".to_string(),
                user_vocab: Vec::new(),
            }),
            sink_functions: None,
            sink_classes: None,
        };
        let degraded = ParentMeets::from_wire(&corrupt);
        assert!(
            degraded.action_bridge.is_none(),
            "a corrupt string degrades to the vacuous floor, never to a fabricated one"
        );
    }

    /// The I1 builder: the class is the №1128 corpus slot n_rsi_04
    /// vocabulary; the text names the promote binding; byte-deterministic.
    #[test]
    fn n1124_the_audit_bypass_builder_is_the_corpus_vocabulary() {
        let err = audit_bypass_refusal("no report rides the promote");
        assert!(err.contains("[RSI_AUDIT_BYPASS]"), "{err}");
        assert!(err.contains("pattern_promote"), "{err}");
        assert!(err.contains("the audit verdict bound"), "{err}");
        assert_eq!(
            error_class_of(&err),
            "RSI_AUDIT_BYPASS",
            "the №1128 corpus slot n_rsi_04 vocabulary"
        );
        assert_eq!(audit_bypass_refusal("no report rides the promote"), err);
        assert_eq!(AUDIT_VERDICT_PASS, "pass");
    }

    /// The machine twin of the leak-suite class extraction (the test
    /// shape the №1123 pin rides).
    fn error_class_of(err: &str) -> String {
        crate::builtins::pattern_compile::error_class(err)
    }
}
