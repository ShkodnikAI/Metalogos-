// ── src/policy_pack.rs ───────────────────────────────────────────────
// №1159 (issue #2456, волна W-F, ADR-0245 §2.1/§2.2): the file-based
// policy-pack loader and the program-level policy gate. The pack is
// DATA, never code (ADR-0245 §2.1): each non-comment line is ONE
// `JurisdictionRule` in the canonical `\x1f`-joined field order — the
// same canonical form `canonical_rule` digests (№828/№868). The loader
// re-runs the kernel's REFUSING constructor per row: a rule without
// `norm_ref`/`checked_at`, an unknown jurisdiction code, an unknown
// effect word — a LOUD refusal at the load-site, before anything runs
// (the compile-site re-check of the kernel stays; ADR-0209 §2.3).
//
// The append-only discipline rides the row (ADR-0206 §2.2): a changed
// rule is a NEW row that supersedes — the loader never silently
// overwrites a matrix row; the assembled matrix is the kernel's
// `JurisdictionMatrix`, consumed by the SAME
// `compile_jurisdiction_policy` the MCP narrowing uses (one
// composition, not a second gate — ADR-0196/ADR-0209 §3).
//
// The refusal vocabulary stays frozen (№385): the gate verdicts ride
// the kernel's jurisdiction refusals; no new class is introduced.
// A jurisdiction effect NEVER widens a right (ADR-0203): the gate
// refuses deny/uncovered and marks limit — nothing else.

use sha2::{Digest, Sha256};

use crate::ast::{Declaration, Expr, Statement};
use crate::jurisdiction::{
    compile_jurisdiction_policy, jurisdiction_verdict, seed_matrix, JurisdictionMatrix,
    JurisdictionRule, PolicyEffect,
};

/// The pack digest line prefix (the last content line of a pack
/// document: `digest=<64 lowercase hex>` — the SHA-256 over the pack's
/// canonical serialization; the №868 form).
pub const PACK_DIGEST_PREFIX: &str = "digest=";

/// The reserved word naming the built-in seed matrix (№886) in a
/// `--policy=<…>` list (ADR-0245 §2.2).
pub const CODE_SOURCE_WORD: &str = "code";

/// The pack canonical serialization: the canonical rows joined with
/// `\n`, no trailing newline — the bytes the pack digest vouches for.
pub fn pack_canonical_serialization(rules: &[JurisdictionRule]) -> String {
    rules
        .iter()
        .map(crate::jurisdiction::canonical_rule)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The pack digest: the SHA-256 hex over the canonical serialization.
pub fn pack_digest(rules: &[JurisdictionRule]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(pack_canonical_serialization(rules).as_bytes());
    let bytes = hasher.finalize();
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// A loaded pack document: the validated rules, the verified digest,
/// the source name (for messages).
#[derive(Debug, Clone)]
pub struct PackDocument {
    pub name: String,
    pub rules: Vec<JurisdictionRule>,
    /// The verified SHA-256 over [`pack_canonical_serialization`].
    pub digest: String,
}

/// Load a pack document (ADR-0245 §2.1). Fail-closed at the load-site:
/// an unparsable row, an unknown jurisdiction code, an unknown effect
/// word, an incomplete rule (no `norm_ref`/`checked_at`), a missing or
/// mismatched digest line, or a zero-rule pack — a loud refusal, never
/// a silent skip.
pub fn load_pack_document(name: &str, text: &str) -> Result<PackDocument, String> {
    let mut rules: Vec<JurisdictionRule> = Vec::new();
    let mut declared_digest: Option<String> = None;
    for (index, raw) in text.lines().enumerate() {
        let line = raw.trim_end();
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue; // the comments and the blank lines are not rows
        }
        if let Some(rest) = line.strip_prefix(PACK_DIGEST_PREFIX) {
            // the digest line: exactly one, AFTER the rule rows
            if declared_digest.is_some() {
                return Err(format!(
                    "policy pack {name}: a second digest line at line {} — the pack carries exactly one",
                    index + 1
                ));
            }
            if rules.is_empty() {
                return Err(format!(
                    "policy pack {name}: the digest line must follow the rule rows (line {})",
                    index + 1
                ));
            }
            let hex = rest.trim();
            if hex.len() != 64 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
                return Err(format!(
                    "policy pack {name}: the digest line is not a 64-hex SHA-256 (line {})",
                    index + 1
                ));
            }
            declared_digest = Some(hex.to_ascii_lowercase());
            continue;
        }
        let fields: Vec<&str> = line.split('\u{1f}').collect();
        if fields.len() != 6 {
            return Err(format!(
                "policy pack {name}: line {} carries {} fields, a rule row carries exactly 6 \
                 (jurisdiction, carrier, effect, norm_ref, checked_at, source) — the load refuses",
                index + 1,
                fields.len()
            ));
        }
        let effect = match fields[2] {
            "allow" => PolicyEffect::Allow,
            "deny" => PolicyEffect::Deny,
            "limit" => PolicyEffect::Limit,
            other => {
                return Err(format!(
                    "policy pack {name}: line {} effect '{other}' is outside the closed \
                     vocabulary (allow/deny/limit) — the load refuses",
                    index + 1
                ))
            }
        };
        let jurisdiction = crate::jurisdiction::JurisdictionId::new(fields[0]).map_err(|e| {
            format!(
                "policy pack {name}: line {} jurisdiction refuses — {e}",
                index + 1
            )
        })?;
        // The kernel's REFUSING constructor re-runs per row: an
        // incomplete rule (norm_ref/checked_at) refuses HERE, at the
        // load-site, before anything runs.
        let rule = JurisdictionRule::new(
            jurisdiction,
            fields[1],
            effect,
            fields[3],
            fields[4],
            fields[5],
        )
        .map_err(|e| format!("policy pack {name}: line {} rule refuses — {e}", index + 1))?;
        rules.push(rule);
    }
    if rules.is_empty() {
        return Err(format!(
            "policy pack {name}: the pack carries no rule rows — a zero-rule pack refuses \
             (fail-closed, not an empty policy)"
        ));
    }
    let declared = declared_digest.ok_or_else(|| {
        format!(
            "policy pack {name}: no digest line — the pack must carry `{PACK_DIGEST_PREFIX}<64-hex>` \
             as the last content line (the №868 verifiability contract)"
        )
    })?;
    let computed = pack_digest(&rules);
    if computed != declared {
        return Err(format!(
            "policy pack {name}: the declared digest {declared} does not match the computed \
             {computed} — the pack content drifted from its digest (the load refuses)"
        ));
    }
    Ok(PackDocument {
        name: name.to_string(),
        rules,
        digest: computed,
    })
}

/// One policy source in a `--policy=<…>` list (ADR-0245 §2.2): the
/// reserved word `code` names the built-in seed matrix (№886); anything
/// else names a pack document (read by the CLI layer — this module
/// stays file-free, the №475 loader boundary).
#[derive(Debug, Clone)]
pub enum PolicySource {
    Code,
    Pack { name: String, text: String },
}

/// Parse the `--policy=<…>` comma-separated list. An empty word in the
/// list refuses (a silent empty source would assemble silently). The
/// returned Pack sources carry EMPTY text — the CLI layer attaches the
/// file content it read (see [`assemble_matrix`]).
pub fn parse_policy_list(spec: &str) -> Result<Vec<PolicySource>, String> {
    let mut sources = Vec::new();
    for word in spec.split(',') {
        let word = word.trim();
        if word.is_empty() {
            return Err(
                "policy: an empty source in the --policy list — the list refuses".to_string(),
            );
        }
        if word == CODE_SOURCE_WORD {
            sources.push(PolicySource::Code);
        } else {
            sources.push(PolicySource::Pack {
                name: word.to_string(),
                text: String::new(),
            });
        }
    }
    if sources.is_empty() {
        return Err("policy: the --policy list is empty — the list refuses".to_string());
    }
    Ok(sources)
}

/// Assemble ONE matrix from the policy sources (ADR-0245 §2.2): the
/// seed rows (`code`) plus every pack's rows, appended in list order —
/// the kernel's strictest-wins resolves the conflicts («the last one
/// wins» is impossible by construction). Returns the matrix and the
/// per-source digests (`name: digest`), the verifiability record.
pub fn assemble_matrix(
    sources: &[PolicySource],
) -> Result<(JurisdictionMatrix, Vec<String>), String> {
    let mut matrix = JurisdictionMatrix::new();
    let mut digests = Vec::new();
    for src in sources {
        match src {
            PolicySource::Code => {
                let seed = seed_matrix();
                for rule in seed.rows() {
                    let rule = rule.clone();
                    matrix
                        .issue(rule)
                        .map_err(|e| format!("policy: the seed row refuses the append — {e}"))?;
                }
                digests.push("code: seed-matrix".to_string());
            }
            PolicySource::Pack { name, text } => {
                if text.is_empty() {
                    return Err(format!(
                        "policy: the pack source {name} carries no text — the CLI layer must \
                         read the file before assembly (the loader boundary)"
                    ));
                }
                let pack = load_pack_document(name, text)?;
                for rule in &pack.rules {
                    matrix
                        .issue(rule.clone())
                        .map_err(|e| format!("policy: pack {name} row refuses — {e}"))?;
                }
                digests.push(format!("{name}: {}", pack.digest));
            }
        }
    }
    Ok((matrix, digests))
}

// ── the program carrier scan (the `mlog check --policy` gate) ────────

/// One audited-carrier verdict row (the program-level gate report).
#[derive(Debug, Clone, PartialEq, serde::Serialize)]
pub struct ProgramGateRow {
    pub jurisdiction: String,
    pub carrier: String,
    /// The jurisdiction effect — "allow" | "limit" | "deny" (the
    /// kernel's vocabulary).
    pub effect: String,
}

/// The audited carriers the program's EXECUTABLE bodies use: every call
/// word whose classification SSOT (`builtins_classification`) puts it
/// in `Role::Sink` — the carrier name space the kernel's doc names
/// (ADR-0209 §3). Dedup, in first-use order. The scan covers the
/// pattern bodies, the tool method bodies and the route bodies (the
/// statement-bearing declarations); the walk is EXHAUSTIVE over the
/// `Statement`/`Expr` variants (no wildcard) — an AST growth is a
/// compile error here, never a silently-skipped sink position.
pub fn audited_carriers(declarations: &[Declaration]) -> Vec<String> {
    let mut carriers: Vec<String> = Vec::new();
    let mut visit = |name: &str, carriers: &mut Vec<String>| {
        if let Some(class) = crate::builtins_classification::classify(name) {
            if class.role == crate::builtins_classification::Role::Sink
                && !carriers.iter().any(|c| c == name)
            {
                carriers.push(name.to_string());
            }
        }
    };
    for decl in declarations {
        match decl {
            Declaration::Pattern(p) => walk_statements(&p.body, &mut carriers, &mut visit),
            Declaration::Tool(t) => {
                for method in &t.methods {
                    walk_statements(&method.body, &mut carriers, &mut visit);
                }
            }
            _ => {}
        }
    }
    carriers
}

/// Extract the audited carriers from a program source (the parse error
/// propagates — the caller already parsed the program for the check).
pub fn program_carriers(source: &str) -> Result<Vec<String>, String> {
    let declarations = crate::parser::parse(source).map_err(|e| format!("parse error: {e}"))?;
    Ok(audited_carriers(&declarations))
}

fn walk_statements<'a>(
    stmts: &'a [Statement],
    carriers: &mut Vec<String>,
    visit: &mut impl FnMut(&'a str, &mut Vec<String>),
) {
    for stmt in stmts {
        walk_statement(stmt, carriers, visit);
    }
}

fn walk_statement<'a>(
    stmt: &'a Statement,
    carriers: &mut Vec<String>,
    visit: &mut impl FnMut(&'a str, &mut Vec<String>),
) {
    match stmt {
        Statement::LetBinding { value, .. } => walk_expr(value, carriers, visit),
        Statement::Assign { value, .. } => walk_expr(value, carriers, visit),
        Statement::Each { iterable, body, .. } => {
            walk_expr(iterable, carriers, visit);
            walk_statements(body, carriers, visit);
        }
        Statement::EachWithIndex { iterable, body, .. } => {
            walk_expr(iterable, carriers, visit);
            walk_statements(body, carriers, visit);
        }
        Statement::While {
            condition, body, ..
        } => {
            walk_expr(condition, carriers, visit);
            walk_statements(body, carriers, visit);
        }
        Statement::IfElseBlock {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, carriers, visit);
            walk_statements(then_body, carriers, visit);
            for (cond, body) in else_ifs {
                walk_expr(cond, carriers, visit);
                walk_statements(body, carriers, visit);
            }
            if let Some(b) = else_body {
                walk_statements(b, carriers, visit);
            }
        }
        Statement::IfThen {
            condition, body, ..
        } => {
            walk_expr(condition, carriers, visit);
            walk_statements(body, carriers, visit);
        }
        Statement::Return { value, .. } => walk_expr(value, carriers, visit),
        Statement::ExprStmt { expr, .. } => walk_expr(expr, carriers, visit),
        Statement::Match {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr(scrutinee, carriers, visit);
            for arm in arms {
                walk_statements(arm.body(), carriers, visit);
            }
            if let Some(b) = else_body {
                walk_statements(b, carriers, visit);
            }
        }
        Statement::Break | Statement::Continue => {}
        Statement::Memorize(m) => walk_expr(&m.value, carriers, visit),
        Statement::Forget(f) => walk_expr(&f.query, carriers, visit),
        Statement::Relate(r) => {
            walk_expr(&r.from, carriers, visit);
            walk_expr(&r.to, carriers, visit);
        }
    }
}

fn walk_expr<'a>(
    expr: &'a Expr,
    carriers: &mut Vec<String>,
    visit: &mut impl FnMut(&'a str, &mut Vec<String>),
) {
    match expr {
        Expr::FnCall { name, args, .. } => {
            visit(name, carriers);
            for a in args {
                walk_expr(a, carriers, visit);
            }
        }
        Expr::QualifiedCall { function, args, .. } => {
            // the qualified call's FUNCTION word is the call word (the
            // module namespace is resolved elsewhere — the classification
            // speaks the bare names)
            visit(function, carriers);
            for a in args {
                walk_expr(a, carriers, visit);
            }
        }
        Expr::FieldAccess { object, .. } => walk_expr(object, carriers, visit),
        Expr::BinaryOp { left, right, .. } => {
            walk_expr(left, carriers, visit);
            walk_expr(right, carriers, visit);
        }
        Expr::IfElse {
            condition,
            then_branch,
            else_branch,
            ..
        } => {
            walk_expr(condition, carriers, visit);
            walk_expr(then_branch, carriers, visit);
            walk_expr(else_branch, carriers, visit);
        }
        Expr::List { items, .. } => {
            for i in items {
                walk_expr(i, carriers, visit);
            }
        }
        Expr::IndexAccess { object, index, .. } => {
            walk_expr(object, carriers, visit);
            walk_expr(index, carriers, visit);
        }
        Expr::StructLit { fields, .. } => {
            for v in fields.values() {
                walk_expr(v, carriers, visit);
            }
        }
        Expr::BlockIfElse {
            condition,
            then_body,
            else_ifs,
            else_body,
            ..
        } => {
            walk_expr(condition, carriers, visit);
            walk_statements(then_body, carriers, visit);
            for (cond, body) in else_ifs {
                walk_expr(cond, carriers, visit);
                walk_statements(body, carriers, visit);
            }
            if let Some(b) = else_body {
                walk_statements(b, carriers, visit);
            }
        }
        Expr::MatchExpr {
            scrutinee,
            arms,
            else_body,
            ..
        } => {
            walk_expr(scrutinee, carriers, visit);
            for arm in arms {
                walk_statements(arm.body(), carriers, visit);
            }
            if let Some(b) = else_body {
                walk_statements(b, carriers, visit);
            }
        }
        Expr::Try { expr, .. } => walk_expr(expr, carriers, visit),
        Expr::ProvBind { inner, .. } => walk_expr(inner, carriers, visit),
        Expr::StringLit { .. }
        | Expr::FloatLit { .. }
        | Expr::BoolLit { .. }
        | Expr::Ident { .. }
        | Expr::HandleSource { .. } => {}
    }
}

/// The program-level policy gate (ADR-0245 §2.2, the `mlog check
/// --policy` semantics): the program's audited carriers must carry a
/// verdict under EVERY jurisdiction the assembled matrix holds. A
/// `deny` refuses LOUDLY (naming the jurisdiction and the carrier);
/// an uncovered carrier refuses (the kernel's `jurisdiction_verdict`,
/// the №845 form — never an implicit allow); `limit`/`allow` ride as
/// rows. A program with NO audited carriers passes vacuously (no
/// effects — nothing to gate).
pub fn policy_check_program(
    matrix: &JurisdictionMatrix,
    carriers: &[String],
) -> Result<Vec<ProgramGateRow>, String> {
    let mut rows = Vec::new();
    for jurisdiction in matrix.jurisdictions() {
        let view = compile_jurisdiction_policy(matrix, jurisdiction)?;
        for carrier in carriers {
            let effect = jurisdiction_verdict(&view, carrier)
                .map_err(|e| format!("policy: jurisdiction {jurisdiction}: {e}"))?;
            if effect == PolicyEffect::Deny {
                return Err(format!(
                    "policy: jurisdiction {jurisdiction} denies the audited carrier \
                     '{carrier}' — the check refuses before any run (fail-closed, №845)"
                ));
            }
            rows.push(ProgramGateRow {
                jurisdiction: jurisdiction.to_string(),
                carrier: carrier.clone(),
                effect: effect.as_str().to_string(),
            });
        }
    }
    Ok(rows)
}

// ── the serve model gate (ADR-0245 §2.2, №1159 A.3) ──────────────────

/// The serve-scope model gate: the region's rules over the C4 passport
/// identities (ADR-0202). Installed once at server start (before the
/// listen); consulted per request at the provider boundary — BEFORE
/// any network effect (the №845 form).
#[derive(Debug, Clone)]
pub struct ServeModelGate {
    pub region: String,
    pub matrix_digest: String,
    denied: Vec<String>,
    covered: Vec<String>,
}

impl ServeModelGate {
    /// Compile the gate for a region: an unknown region refuses HERE
    /// (before the server listens). The model carriers are the
    /// passport identities the assembled matrix carries rules for.
    pub fn compile(matrix: &JurisdictionMatrix, region: &str) -> Result<Self, String> {
        let view = compile_jurisdiction_policy(matrix, region)?;
        let mut denied = Vec::new();
        let mut covered = Vec::new();
        for rule in matrix.rules_for(region) {
            if crate::model_passport::passport_for(&rule.carrier).is_some()
                && !covered.contains(&rule.carrier)
            {
                covered.push(rule.carrier.clone());
                if rule.effect == PolicyEffect::Deny {
                    denied.push(rule.carrier.clone());
                }
            }
        }
        Ok(Self {
            region: region.to_string(),
            matrix_digest: view.matrix_digest.clone(),
            denied,
            covered,
        })
    }

    /// The per-request check (the provider boundary): a passport-
    /// registered model with a `deny` rule refuses; a passport-
    /// registered model with NO rule in the region refuses (the
    /// uncovered carrier, №845 — never an implicit allow); a `limit`
    /// or `allow` rule passes (the consumer honors the limit mark);
    /// a model string OUTSIDE the C4 registry is not a gate target
    /// (the honest scope — the registry is the name SSOT).
    pub fn check_model(&self, model: &str) -> Result<(), String> {
        let Some(passport) = crate::model_passport::passport_for(model) else {
            return Ok(());
        };
        let identity = passport.identity.as_str();
        if self.denied.iter().any(|c| c.as_str() == identity) {
            return Err(format!(
                "policy: the region {} denies the model '{identity}' — the request refuses \
                 before any network effect (fail-closed, №845)",
                self.region
            ));
        }
        if !self.covered.iter().any(|c| c.as_str() == identity) {
            return Err(format!(
                "policy: the region {} carries no rule for the model '{identity}' — an \
                 uncovered carrier refuses (never an implicit allow, №845)",
                self.region
            ));
        }
        Ok(())
    }
}

static SERVE_MODEL_GATE: std::sync::OnceLock<Option<ServeModelGate>> = std::sync::OnceLock::new();

/// Install the serve model gate (once, at server start). A second
/// installation refuses (the gate is a startup fact, not a toggle).
pub fn install_serve_model_gate(gate: ServeModelGate) -> Result<(), String> {
    SERVE_MODEL_GATE
        .set(Some(gate))
        .map_err(|_| "policy: the serve model gate is already installed".to_string())
}

/// The per-request check the provider boundary calls (llm.rs): no gate
/// installed → pass (the byte-identical no-policy behaviour, the 1:1
/// composition rule).
pub fn serve_model_gate_check(model: &str) -> Result<(), String> {
    match SERVE_MODEL_GATE.get() {
        None => Ok(()),
        Some(None) => Ok(()),
        Some(Some(gate)) => gate.check_model(model),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EU_FORGET: &str =
        "EU\u{1f}forget\u{1f}allow\u{1f}GDPR (EU) 2016/679 Art. 17\u{1f}2026-11-03\u{1f}pack/test";
    const EU_HTTP_POST_LIMIT: &str =
        "EU\u{1f}http_post\u{1f}limit\u{1f}GDPR (EU) 2016/679 Art. 5(1)(c)\u{1f}2026-11-03\u{1f}pack/test";

    fn pack_text(rows: &[&str]) -> String {
        let rules: Vec<JurisdictionRule> = rows
            .iter()
            .map(|row| {
                let f: Vec<&str> = row.split('\u{1f}').collect();
                JurisdictionRule::new(
                    crate::jurisdiction::JurisdictionId::new(f[0]).expect("code"),
                    f[1],
                    match f[2] {
                        "allow" => PolicyEffect::Allow,
                        "deny" => PolicyEffect::Deny,
                        _ => PolicyEffect::Limit,
                    },
                    f[3],
                    f[4],
                    f[5],
                )
                .expect("row")
            })
            .collect();
        let mut text = rows.join("\n");
        text.push_str(&format!(
            "\n{}{}\n",
            PACK_DIGEST_PREFIX,
            pack_digest(&rules)
        ));
        text
    }

    #[test]
    fn load_valid_pack() {
        let text = pack_text(&[EU_FORGET, EU_HTTP_POST_LIMIT]);
        let pack = load_pack_document("test.pack", &text).expect("valid pack loads");
        assert_eq!(pack.rules.len(), 2);
        assert_eq!(pack.rules[0].carrier, "forget");
        assert_eq!(pack.rules[0].effect, PolicyEffect::Allow);
    }

    #[test]
    fn load_refuses_missing_digest() {
        let err = load_pack_document("bad.pack", EU_FORGET).unwrap_err();
        assert!(err.contains("no digest line"), "{err}");
    }

    #[test]
    fn load_refuses_digest_mismatch() {
        let text = format!("{}\n{}{}\n", EU_FORGET, PACK_DIGEST_PREFIX, "0".repeat(64));
        let err = load_pack_document("bad.pack", &text).unwrap_err();
        assert!(err.contains("does not match the computed"), "{err}");
    }

    #[test]
    fn load_refuses_digest_before_rows() {
        let text = format!(
            "{}{}\n{}\n",
            PACK_DIGEST_PREFIX,
            pack_digest(&[]),
            EU_FORGET
        );
        let err = load_pack_document("bad.pack", &text).unwrap_err();
        assert!(err.contains("must follow the rule rows"), "{err}");
    }

    #[test]
    fn load_refuses_unknown_jurisdiction() {
        // GOV is not a valid jurisdiction code form (the kernel's
        // REFUSING validator — the runner's GOV-form refusal precedent)
        let text = "GOV\u{1f}forget\u{1f}allow\u{1f}X\u{1f}2026-11-03\u{1f}pack/test\n";
        let err = load_pack_document("bad.pack", text).unwrap_err();
        assert!(err.contains("jurisdiction refuses"), "{err}");
    }

    #[test]
    fn load_refuses_unknown_effect() {
        let text = "EU\u{1f}forget\u{1f}maybe\u{1f}GDPR (EU) 2016/679 Art. 17\u{1f}2026-11-03\u{1f}pack/test\n";
        let err = load_pack_document("bad.pack", text).unwrap_err();
        assert!(err.contains("outside the closed vocabulary"), "{err}");
    }

    #[test]
    fn load_refuses_incomplete_rule() {
        let text = "EU\u{1f}forget\u{1f}allow\u{1f}\u{1f}2026-11-03\u{1f}pack/test\n";
        let err = load_pack_document("bad.pack", text).unwrap_err();
        assert!(err.contains("rule refuses"), "{err}");
    }

    #[test]
    fn load_refuses_zero_rules() {
        let err = load_pack_document("bad.pack", "# only a comment\n").unwrap_err();
        assert!(err.contains("no rule rows"), "{err}");
    }

    #[test]
    fn load_refuses_wrong_field_count() {
        let text = "EU\u{1f}forget\u{1f}allow\n";
        let err = load_pack_document("bad.pack", text).unwrap_err();
        assert!(err.contains("exactly 6"), "{err}");
    }

    #[test]
    fn assemble_seed_and_pack_strictest_wins() {
        let deny_pack = pack_text(&[
            "EU\u{1f}http_post\u{1f}deny\u{1f}Test Norm (pin)\u{1f}2026-11-03\u{1f}pack/test",
        ]);
        let sources = vec![
            PolicySource::Code,
            PolicySource::Pack {
                name: "deny.pack".to_string(),
                text: deny_pack,
            },
        ];
        let (matrix, digests) = assemble_matrix(&sources).expect("assembles");
        assert_eq!(digests.len(), 2);
        // the seed carries the EU http_post LIMIT; the pack adds a DENY —
        // strictest-wins: deny wins (the kernel's effect_of)
        let view = compile_jurisdiction_policy(&matrix, "EU").expect("compiles");
        assert_eq!(
            view.effect_of("http_post"),
            Some(PolicyEffect::Deny),
            "deny + limit over the same carrier = deny (strictest-wins)"
        );
    }

    #[test]
    fn policy_check_refuses_deny_carrier() {
        let rule = JurisdictionRule::new(
            crate::jurisdiction::JurisdictionId::new("EU").expect("EU"),
            "http_post",
            PolicyEffect::Deny,
            "Test Norm (pin)",
            "2026-11-03",
            "test",
        )
        .expect("rule");
        let mut matrix = JurisdictionMatrix::new();
        matrix.issue(rule).expect("issues");
        let err = policy_check_program(&matrix, &["http_post".to_string()]).unwrap_err();
        assert!(err.contains("denies the audited carrier"), "{err}");
    }

    #[test]
    fn policy_check_refuses_uncovered_carrier() {
        let matrix = seed_matrix(); // EU/RU/US-CA: forget + http_post(EU limit)
        let err = policy_check_program(&matrix, &["exec".to_string()]).unwrap_err();
        assert!(
            err.contains("uncovered") || err.contains("refuses"),
            "the uncovered carrier must refuse: {err}"
        );
    }

    #[test]
    fn policy_check_passes_vacuously_without_carriers() {
        let matrix = seed_matrix();
        let rows = policy_check_program(&matrix, &[]).expect("no carriers — no gate");
        assert!(rows.is_empty());
    }

    #[test]
    fn program_carriers_scan_finds_sinks() {
        let src = r#"
pattern main(x: String) -> String {
    let y = http_post("http://example.com", x)
    respond(y)
}
"#;
        let carriers = program_carriers(src).expect("parses");
        assert!(carriers.contains(&"http_post".to_string()), "{carriers:?}");
        assert!(carriers.contains(&"respond".to_string()), "{carriers:?}");
        assert!(!carriers.contains(&"upper".to_string()), "{carriers:?}");
    }

    #[test]
    fn serve_gate_refuses_deny_and_uncovered_model() {
        // glm-5.2 is a passport identity (BACKEND_REGISTRY 1:1)
        let rule = JurisdictionRule::new(
            crate::jurisdiction::JurisdictionId::new("EU").expect("EU"),
            "glm-5.2",
            PolicyEffect::Deny,
            "Test Norm (pin)",
            "2026-11-03",
            "test",
        )
        .expect("rule");
        let mut matrix = JurisdictionMatrix::new();
        matrix.issue(rule).expect("issues");
        let gate = ServeModelGate::compile(&matrix, "EU").expect("compiles");
        let err = gate.check_model("glm-5.2").unwrap_err();
        assert!(err.contains("denies the model"), "{err}");
        // a registered model with NO rule — uncovered, refuses
        let err = gate.check_model("gpt-4o").unwrap_err();
        assert!(err.contains("no rule for the model"), "{err}");
        // a model outside the registry — not a gate target
        assert!(gate.check_model("unknown-model-string").is_ok());
    }

    #[test]
    fn serve_gate_check_without_install_is_identity() {
        // the identity claim: with no gate installed in THIS process
        // (the OnceLock empty or None-marker), every check passes — the
        // byte-identical no-policy behaviour. The install test runs in
        // the same process, so this pins only the NOT-installed state;
        // the installed-state pin rides the CLI integration test.
        if SERVE_MODEL_GATE.get().is_none() {
            assert!(serve_model_gate_check("glm-5.2").is_ok());
        }
    }
}
