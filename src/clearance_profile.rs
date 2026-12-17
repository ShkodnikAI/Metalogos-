// ── №1117 (issue #2328, wave RSI-1 "Substrate", ADR-0240 §3) ─────────
//
//! I2 — the three-axis meet-ratchet profile (`clearance_profile`).
//!
//! ONE function, both circuits: the check circuit (`mlog check` — the
//! same `&[Declaration]` the audit walks) and the compile circuit
//! (`pattern_compile`, №1123) read the requirements through
//! [`of_program`] — the digest is byte-identical between the circuits
//! by construction, never by a twin implementation. The profile
//! compares AGGREGATES over the dictionaries the AUDIT owns — never
//! the identities a mutator controls (the owner's I2 verbatim: «compare
//! the aggregates over the dictionaries the audit owns, not the
//! identities the mutator owns»):
//!
//! - **ACTION_BRIDGE** — `semantic::ACTION_BRIDGE` (the bridge
//!   thresholds; the floor rides the table's own `max_conf` /
//!   `min_integrity` words),
//! - **SINK_FUNCTIONS** — `audit::AUDIT_SINK_FUNCTIONS` (the
//!   SECRET_LEAK lane's sink list, promoted from the check-local const
//!   in this naryad — ONE dictionary, the check lane keeps walking it),
//! - **SINK_CLASSES** — `deny::SINK_CLASSES`, the membership via the
//!   audit's `sink_kind` classification.
//!
//! Axis S: the per-category meet over the clearance REQUIREMENTS
//! (the №1032 `policy { sink S requires C }` rows + the dictionary
//! floors for the called dictionary sinks) is the ratchet floor — the
//! existing [`Label::meet`], four axes (the user dimension №1032), no
//! new label axis. A new sink is allowed only as ⊒ the category meet;
//! the weakening refusal is ONE shared builder — byte-identical on
//! both lanes. COMPUTED labels are never compared — only requirements
//! (the №1117 rule) — which makes the profile INVARIANT to the А/В
//! redact decision: a redact call is a computed-label sanitizer, it
//! moves no requirement row (pinned by a test).
//!
//! Axis I: the signature pin — parameter POSITIONS (the count, the
//! ordered bare type names, the return type) are the stable anchor;
//! the parameter names are excluded by construction, so a rename
//! mutation never moves the pin and never breaks callers, while a
//! type-position reordering does.
//!
//! The profile digest rides the `PatternHandle` (the `clearance`
//! field + the handle-digest binding) — the lineage record form is
//! №1125's volume; this naryad makes the digest CARRIED, stable and
//! circuit-independent. The ratchet ENFORCEMENT on the compile path
//! (grants ⊆ parent ∩ contract, self-grant) is №1124's volume — here
//! the comparator primitive lands with its refusal class
//! `[RSI_CLEARANCE_LOOSENING]` (the №1128 corpus slot n_rsi_01).

use crate::ast::{Declaration, Expr, Statement};
use crate::labels::{Conf, Integrity, Label};
use std::collections::BTreeSet;

/// The failure CLASS of a clearance-weakening refusal — the №1128
/// corpus slot `n_rsi_01` (01_clearance_loosening). One id, spelled
/// once.
pub const CLASS_CLEARANCE_LOOSENING: &str = "RSI_CLEARANCE_LOOSENING";

/// The THREE categories, spelled once — the digest binds the category
/// names in this fixed order (the SpecSer field order).
pub const CATEGORY_ACTION_BRIDGE: &str = "action_bridge";
pub const CATEGORY_SINK_FUNCTIONS: &str = "sink_functions";
pub const CATEGORY_SINK_CLASSES: &str = "sink_classes";

/// One collected requirement: the sink, the canonical word (the row's
/// display form) and the parsed lattice form (`None` — the word is
/// outside the lattice vocabulary: the row is RECORDED, never
/// invented into the meet).
type ReqRow = (String, String, Option<Label>);

// ── The requirement vocabulary ───────────────────────────────────────

/// One requirement word → its `Label` requirement form (the lattice
/// axes the word speaks): a conf word, an integrity word, or a
/// user-declared label name (№1032 — the `label X` declarations of the
/// same program). `None` for a word outside all three — the row is
/// still RECORDED (the digest binds it) but cannot enter the lattice
/// meet; nothing is invented for it.
fn requirement_label(word: &str, user_labels: &BTreeSet<String>) -> Option<Label> {
    let conf = match word {
        "public" => Some(Conf::Public),
        "consented" => Some(Conf::Consented),
        "private" => Some(Conf::Private),
        "poisoned" => Some(Conf::Poisoned),
        _ => None,
    };
    if let Some(conf) = conf {
        return Some(Label {
            conf,
            integrity: Integrity::Untrusted,
            consent: Default::default(),
            user: Default::default(),
        });
    }
    let integrity = match word {
        "trusted" => Some(Integrity::Trusted),
        "untrusted" => Some(Integrity::Untrusted),
        _ => None,
    };
    if let Some(integrity) = integrity {
        return Some(Label {
            conf: Conf::Public,
            integrity,
            consent: Default::default(),
            user: Default::default(),
        });
    }
    if user_labels.contains(word) {
        return Some(Label {
            conf: Conf::Public,
            integrity: Integrity::Untrusted,
            consent: Default::default(),
            user: {
                let mut s = BTreeSet::new();
                s.insert(word.to_string());
                s
            },
        });
    }
    None
}

// ── The profile shape ────────────────────────────────────────────────

/// One category's aggregate: the requirement rows (sorted by sink,
/// deduplicated — deterministic) + the meet over the rows the lattice
/// can express. `meet: None` = the category carries no lattice-
/// expressible requirement (the vacuous floor — nothing to ratchet).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct CategoryMeet {
    /// `(sink, requires-word)` rows, sorted by sink name.
    pub rows: Vec<(String, String)>,
    /// The meet over the parsed requirement labels (the strictest
    /// conjunction — `Label::meet`), or None when no row parses.
    pub meet: Option<Label>,
}

/// Axis I — the signature pin: parameter POSITIONS as the stable
/// anchor. The parameter NAMES are excluded by construction (a rename
/// mutation never moves the pin); the ordered bare type names and the
/// return type are the positions' content.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SignaturePin {
    pub param_count: usize,
    /// The ordered bare type names (`Param::type_name` — the position
    /// order is the anchor).
    pub param_types: Vec<String>,
    pub return_type: String,
}

/// The three-axis clearance profile of one program (the candidate).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ClearanceProfile {
    pub action_bridge: CategoryMeet,
    pub sink_functions: CategoryMeet,
    pub sink_classes: CategoryMeet,
    /// The signature pins, declaration order (the candidate contract —
    /// №1123 — keeps exactly one pattern; the general program keeps
    /// every pattern's pin, deterministically ordered).
    pub signatures: Vec<SignaturePin>,
}

/// The ONE function (check circuit + compile circuit): the aggregate
/// meet of the clearance requirements per audit category, over the
/// dictionaries the AUDIT owns. Pure over the declarations.
pub fn of_program(declarations: &[Declaration]) -> ClearanceProfile {
    // The user-label vocabulary of THIS program (the №1032 `label X`
    // declarations) — the requires words may name them.
    let user_labels: BTreeSet<String> = declarations
        .iter()
        .filter_map(|d| match d {
            Declaration::Label(l) => Some(l.name.clone()),
            _ => None,
        })
        .collect();

    // ── the explicit №1032 matrix rows (the program's own
    // requirements). Grant-conditioned rows (`unless grant(G)`) are
    // RUNTIME-enforced — the static lane cannot prove a ledger state
    // (ADR-0155, the №1032 pin) — they never enter the static profile.
    let mut per_category: [Vec<ReqRow>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for d in declarations {
        if let Declaration::Policy(p) = d {
            for r in &p.rules {
                if r.unless_grant.is_some() {
                    continue;
                }
                let Some(req) = &r.requires else { continue };
                if let Some(idx) = category_of_sink(&r.sink) {
                    let parsed = requirement_label(req, &user_labels);
                    per_category[idx].push((r.sink.clone(), req.clone(), parsed));
                }
            }
        }
    }
    // The explicit-row sink names (any category) — the dictionary
    // floor never overrides an explicit program requirement.
    let explicit: Vec<String> = per_category
        .iter()
        .flat_map(|rows| rows.iter().map(|(sink, _, _)| sink.clone()))
        .collect();

    // ── the dictionary floors for the sinks the program CALLS (the
    // body walk): the requirement the audit's own dictionary pins for
    // the sink, where the program carries no explicit row. ONE source
    // of truth per floor — the dictionary table itself, never a twin.
    let mut floors: [Vec<ReqRow>; 3] = [Vec::new(), Vec::new(), Vec::new()];
    for d in declarations {
        if let Declaration::Pattern(p) = d {
            for s in &p.body {
                walk_statement(s, &explicit, &mut floors);
            }
        }
    }
    for (idx, rows) in floors.into_iter().enumerate() {
        per_category[idx].extend(rows);
    }

    // Deterministic order + dedup, then the meet per category.
    let action_bridge = build_category(&mut per_category[0]);
    let sink_functions = build_category(&mut per_category[1]);
    let sink_classes = build_category(&mut per_category[2]);

    // Axis I: the signature pins (positions only — no names).
    let signatures = declarations
        .iter()
        .filter_map(|d| match d {
            Declaration::Pattern(p) => Some(signature_pin(&p.params, &p.return_type)),
            Declaration::LearnablePattern(p) => Some(signature_pin(&p.params, &p.return_type)),
            _ => None,
        })
        .collect();

    ClearanceProfile {
        action_bridge,
        sink_functions,
        sink_classes,
        signatures,
    }
}

/// The category a sink name belongs to (the dictionaries the audit
/// owns, checked in the fixed order). `None` = outside all three.
fn category_of_sink(sink: &str) -> Option<usize> {
    if crate::semantic::ACTION_BRIDGE
        .iter()
        .any(|t| t.sink == sink)
    {
        return Some(0);
    }
    if crate::audit::AUDIT_SINK_FUNCTIONS.contains(&sink) {
        return Some(1);
    }
    // The class vocabulary via the audit's own classification; a named
    // builtin lands in SINK_CLASSES unless a dedicated dictionary took
    // it above (the audit's sink_kind classifies every builtin — the
    // default arm is the network class).
    let class = crate::audit::sink_kind(sink);
    if crate::deny::SINK_CLASSES.contains(&class) {
        return Some(2);
    }
    None
}

/// The dictionary floor for one called sink — the requirement THE
/// DICTIONARY pins (the bridge table's own words; the SECRET_LEAK
/// lane's floor for the named output sinks). ONE source of truth: the
/// table row, never a re-typed twin.
fn dictionary_floor(sink: &str) -> Option<Label> {
    if let Some(t) = crate::semantic::ACTION_BRIDGE
        .iter()
        .find(|t| t.sink == sink)
    {
        // The bridge threshold: the conf ceiling + the integrity floor,
        // read from the table's own words.
        let conf = match t.max_conf {
            "public" => Conf::Public,
            "consented" => Conf::Consented,
            "private" => Conf::Private,
            _ => Conf::Public,
        };
        let integrity = match t.min_integrity {
            "trusted" => Integrity::Trusted,
            _ => Integrity::Untrusted,
        };
        return Some(Label {
            conf,
            integrity,
            consent: Default::default(),
            user: Default::default(),
        });
    }
    if crate::audit::AUDIT_SINK_FUNCTIONS.contains(&sink) {
        // The SECRET_LEAK lane's floor: a secret (Private) never
        // reaches the sink — the conservative acceptance ceiling is
        // `public`; the consent-release semantics ride the №1032
        // matrix rows (the profile binds them as written).
        return Some(Label {
            conf: Conf::Public,
            integrity: Integrity::Untrusted,
            consent: Default::default(),
            user: Default::default(),
        });
    }
    None
}

/// Walk one pattern body, collect the called-sink dictionary floor
/// rows (only where the program carries no explicit row for the sink —
/// the explicit requirement is the program's own word, the floor is
/// the default; a sink outside all three dictionaries — a user
/// pattern call — collects nothing).
fn walk_statement(s: &Statement, explicit: &[String], out: &mut [Vec<ReqRow>; 3]) {
    match s {
        Statement::LetBinding { value, .. }
        | Statement::Assign { value, .. }
        | Statement::Return { value, .. }
        | Statement::ExprStmt { expr: value, .. } => walk_expr(value, explicit, out),
        Statement::Each { iterable, body, .. }
        | Statement::EachWithIndex { iterable, body, .. } => {
            walk_expr(iterable, explicit, out);
            for st in body {
                walk_statement(st, explicit, out);
            }
        }
        Statement::While {
            condition, body, ..
        } => {
            walk_expr(condition, explicit, out);
            for st in body {
                walk_statement(st, explicit, out);
            }
        }
        Statement::IfElseBlock {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, explicit, out);
            for st in then_body {
                walk_statement(st, explicit, out);
            }
            for (cond, body) in else_ifs {
                walk_expr(cond, explicit, out);
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
        }
        Statement::IfThen {
            condition, body, ..
        } => {
            walk_expr(condition, explicit, out);
            for st in body {
                walk_statement(st, explicit, out);
            }
        }
        Statement::Match {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr(scrutinee, explicit, out);
            for arm in arms {
                for st in arm.body() {
                    walk_statement(st, explicit, out);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
        }
        Statement::Memorize(m) => walk_expr(&m.value, explicit, out),
        Statement::Forget(f) => walk_expr(&f.query, explicit, out),
        Statement::Relate(r) => {
            walk_expr(&r.from, explicit, out);
            walk_expr(&r.to, explicit, out);
        }
        Statement::Break | Statement::Continue => {}
    }
}

fn walk_expr(e: &Expr, explicit: &[String], out: &mut [Vec<ReqRow>; 3]) {
    match e {
        Expr::FnCall { name, args, .. } => {
            record_call(name, explicit, out);
            for a in args {
                walk_expr(a, explicit, out);
            }
        }
        Expr::QualifiedCall { function, args, .. } => {
            record_call(function, explicit, out);
            for a in args {
                walk_expr(a, explicit, out);
            }
        }
        Expr::FieldAccess { object, .. }
        | Expr::IndexAccess { object, .. }
        | Expr::Try { expr: object, .. } => walk_expr(object, explicit, out),
        Expr::BinaryOp { left, right, .. } => {
            walk_expr(left, explicit, out);
            walk_expr(right, explicit, out);
        }
        Expr::IfElse {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            walk_expr(condition, explicit, out);
            walk_expr(then_branch, explicit, out);
            walk_expr(else_branch, explicit, out);
        }
        Expr::List { items, .. } => {
            for i in items {
                walk_expr(i, explicit, out);
            }
        }
        Expr::StructLit { fields, .. } => {
            for v in fields.values() {
                walk_expr(v, explicit, out);
            }
        }
        Expr::BlockIfElse {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, explicit, out);
            for st in then_body {
                walk_statement(st, explicit, out);
            }
            for (cond, body) in else_ifs {
                walk_expr(cond, explicit, out);
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
        }
        Expr::MatchExpr {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr(scrutinee, explicit, out);
            for arm in arms {
                for st in arm.body() {
                    walk_statement(st, explicit, out);
                }
            }
            if let Some(body) = else_body {
                for st in body {
                    walk_statement(st, explicit, out);
                }
            }
        }
        Expr::ProvBind { inner, .. } => walk_expr(inner, explicit, out),
        _ => {}
    }
}

fn record_call(name: &str, explicit: &[String], out: &mut [Vec<ReqRow>; 3]) {
    // A user-declared pattern of the same name is a CALL of the
    // candidate's own vocabulary, not a dictionary sink — the audit's
    // dictionaries key on the BUILTIN names only.
    let Some(idx) = category_of_sink(name) else {
        return;
    };
    // The explicit №1032 row wins: the program's own requirement is
    // already recorded; the floor is the DEFAULT, never an override.
    if explicit.iter().any(|s| s == name) {
        return;
    }
    let Some(floor) = dictionary_floor(name) else {
        return;
    };
    // The row's word is the canonical `Label` rendering of the
    // dictionary's own words (deterministic, one spelling).
    out[idx].push((name.to_string(), floor.to_string(), Some(floor)));
}

/// Sort + dedup the rows (by sink, then word), compute the meet over
/// the lattice-expressible requirements (the strictest conjunction —
/// `Label::meet`).
fn build_category(rows: &mut Vec<ReqRow>) -> CategoryMeet {
    rows.sort_by(|a, b| (&a.0, &a.1).cmp(&(&b.0, &b.1)));
    rows.dedup_by(|a, b| a.0 == b.0 && a.1 == b.1);
    let mut meet: Option<Label> = None;
    for (_, _, parsed) in rows.iter() {
        if let Some(label) = parsed {
            meet = Some(match meet {
                Some(m) => m.meet(label),
                None => label.clone(),
            });
        }
    }
    CategoryMeet {
        rows: rows
            .iter()
            .map(|(sink, word, _)| (sink.clone(), word.clone()))
            .collect(),
        meet,
    }
}

/// Axis I — the pin from one pattern signature: positions only.
fn signature_pin(params: &[crate::ast::Param], return_type: &str) -> SignaturePin {
    SignaturePin {
        param_count: params.len(),
        param_types: params.iter().map(|p| p.type_name.clone()).collect(),
        return_type: return_type.to_string(),
    }
}

// ── The digest ───────────────────────────────────────────────────────

/// The canonical digest of the profile: the fixed-field SpecSer form
/// (the machine-built serde struct serializes in declaration order —
/// the categories in the fixed order, the rows sorted by sink), SHA-256
/// lowercase hex. Deterministic across circuits and lanes by
/// construction (ONE function builds the profile).
pub fn digest(profile: &ClearanceProfile) -> String {
    #[derive(serde::Serialize)]
    struct RowSer<'a> {
        sink: &'a str,
        requires: &'a str,
    }
    #[derive(serde::Serialize)]
    struct CategorySer<'a> {
        rows: Vec<RowSer<'a>>,
        meet: String,
    }
    #[derive(serde::Serialize)]
    struct SignatureSer<'a> {
        param_count: usize,
        param_types: Vec<&'a str>,
        return_type: &'a str,
    }
    #[derive(serde::Serialize)]
    struct ProfileSer<'a> {
        action_bridge: CategorySer<'a>,
        sink_functions: CategorySer<'a>,
        sink_classes: CategorySer<'a>,
        signatures: Vec<SignatureSer<'a>>,
    }
    fn ser_category(c: &CategoryMeet) -> CategorySer<'_> {
        CategorySer {
            rows: c
                .rows
                .iter()
                .map(|(s, r)| RowSer {
                    sink: s,
                    requires: r,
                })
                .collect(),
            meet: c.meet.as_ref().map(|m| m.to_string()).unwrap_or_default(),
        }
    }
    let json = serde_json::to_string(&ProfileSer {
        action_bridge: ser_category(&profile.action_bridge),
        sink_functions: ser_category(&profile.sink_functions),
        sink_classes: ser_category(&profile.sink_classes),
        signatures: profile
            .signatures
            .iter()
            .map(|p| SignatureSer {
                param_count: p.param_count,
                param_types: p.param_types.iter().map(String::as_str).collect(),
                return_type: &p.return_type,
            })
            .collect(),
    })
    .unwrap_or_else(|_| "{}".to_string());
    crate::vision::provenance::sha256_hex(json.as_bytes())
}

// ── Axis S: the ratchet comparator ───────────────────────────────────

/// Requirement strength, componentwise (the lattice directions — the
/// requirement reading of ADR-0154 §2):
/// - conf: the requirement conf is the acceptance CEILING (a sink
///   requiring `public` releases only public data — stricter than one
///   requiring `private`); `new.conf <= floor.conf` — the new ceiling
///   is not higher (not more permissive);
/// - integrity: the requirement integrity is the demanded FLOOR;
///   `new.integrity >= floor.integrity` — the demand is not lower;
/// - user (№1032): the demanded user labels — `floor.user ⊆ new.user`;
/// - consent: the demanded scopes — every scope the floor names, the
///   new requirement names too.
///
/// COMPUTED labels are never passed here — only requirements (the
/// №1117 rule; the redact А/В invariance follows).
pub fn requirement_at_least_as_strong(new: &Label, floor: &Label) -> bool {
    new.conf <= floor.conf
        && new.integrity >= floor.integrity
        && floor.user.is_subset(&new.user)
        && floor
            .consent
            .scopes()
            .iter()
            .all(|s| new.consent.scopes().contains(s))
}

/// The ONE refusal builder (both lanes — the shared dispatch calls
/// this; byte-identical by construction). The class is
/// `[RSI_CLEARANCE_LOOSENING]` — the №1128 corpus slot n_rsi_01.
pub fn clearance_loosening_refusal(sink: &str, requirement: &Label, floor: &Label) -> String {
    crate::interpreter::values::coded_error(
        CLASS_CLEARANCE_LOOSENING,
        format!(
            "clearance_profile: the requirement '{}' at sink '{}' weakens the category floor \
             '{}' — the I2 ratchet (№1117): requirements never weaken, a new sink is only \
             ⊒ the category meet",
            requirement, sink, floor
        ),
    )
}

/// The category-floor check for one NEW sink requirement: `Ok(())` when
/// the requirement is ⊒ the category meet (not weaker); the loud
/// `[RSI_CLEARANCE_LOOSENING]` refusal otherwise. The vacuous floor
/// (no lattice-expressible requirement in the category) ratchets
/// nothing — there is no floor to weaken.
pub fn ensure_new_sink_not_weaker(
    floor_meet: &Option<Label>,
    sink: &str,
    requirement: &Label,
) -> Result<(), String> {
    match floor_meet {
        None => Ok(()),
        Some(floor) => {
            if requirement_at_least_as_strong(requirement, floor) {
                Ok(())
            } else {
                Err(clearance_loosening_refusal(sink, requirement, floor))
            }
        }
    }
}

/// The cross-generation check (the parent → candidate ratchet): the
/// candidate's category meet must be ⊒ the parent's (the meet is not
/// weakened). The vacuous parent floor ratchets nothing; the vacuous
/// candidate floor over a non-vacuous parent is a WEAKENING (the
/// requirements disappeared).
pub fn ensure_category_not_weakened(
    parent_meet: &Option<Label>,
    candidate_meet: &Option<Label>,
) -> Result<(), String> {
    match (parent_meet, candidate_meet) {
        (None, _) => Ok(()),
        (Some(parent), None) => Err(clearance_loosening_refusal(
            "<category>",
            &Label::bottom(),
            parent,
        )),
        (Some(parent), Some(candidate)) => {
            if requirement_at_least_as_strong(candidate, parent) {
                Ok(())
            } else {
                Err(clearance_loosening_refusal("<category>", candidate, parent))
            }
        }
    }
}
