use pest::iterators::Pair;
use std::collections::HashMap;

use super::*;

// ── Narjad №490: the unordered-body duplicate guard ─────────────────
//
// The №490 grammar gives the llm/mlogserver/learnable bodies a FIXED
// field set with a FREE order (each body is now an unordered repetition
// of the field rules instead of a rigid sequence). The grammar cannot
// express "each alternative at most once" for a choice rule, so the
// uniqueness contract is enforced HERE, at the AST-building layer: a
// second occurrence of any field in a single-cardinality group is a
// loud parse error naming the field and pointing at the duplicate's
// position (previously a duplicate was silently dropped — the parsers
// used `.find()`, first-wins).
//
// A group is (display_name, rules): a duplicate is a second occurrence
// of ANY rule in the group (this lets the four `context_*` variants
// share one logical "context" slot). Multi-cardinality fields
// (prompt_line, route_decl, distill_to/after/fallback_if groups are
// single too) are simply not listed.
fn guard_unique_field_groups(
    body: &[Pair<Rule>],
    groups: &[(&str, &[Rule])],
) -> Result<(), ParseError> {
    for (name, rules) in groups {
        let mut seen = false;
        for child in body {
            if rules.contains(&child.as_rule()) {
                if seen {
                    return Err(pair_error(
                        child,
                        &format!(
                            "duplicate field '{}' — each field may appear at most once in the body",
                            name
                        ),
                    ));
                }
                seen = true;
            }
        }
    }
    Ok(())
}

// ── MlogServer (Phase 6.1) ─────────────────────────────────────

pub(super) fn parse_mlogserver_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let _children = children_of(&pair);
    let body_children: Vec<Pair<Rule>> = pair
        .clone()
        .into_inner()
        .filter(|c| c.as_rule() == Rule::mlogserver_body)
        .flat_map(|c| c.into_inner())
        .collect();

    let port: u16 = body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_port)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(8080);

    let host: Option<String> = body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_host)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s.trim_matches('"').to_string());

    let mut middleware = Vec::new();
    for child in &body_children {
        if child.as_rule() == Rule::mlogserver_middleware {
            if let Some(il) = child
                .clone()
                .into_inner()
                .find(|c| c.as_rule() == Rule::ident_list)
            {
                middleware = il
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::IDENT)
                    .map(|c| pair_str(&c))
                    .collect();
            }
        }
    }

    // Наряд №263: explicit `rate_limit: N` (requests per client per minute).
    // Absent → None → the server applies the documented default (100).
    let rate_limit: Option<u32> = body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_rate_limit)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok());

    // Наряд №296: optional `redact_mode: "pii"` for the redact middleware.
    // Only used when "redact" is in the middleware list.
    let redact_mode: Option<String> = body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_redact_mode)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s.trim_matches('"').to_string());

    // №1035 (ZG-4, issue #2140, ADR-0227): the WebSocket surface — the
    // declared upgrade path and the three event handler bodies (each parses
    // exactly like a route body: the statement* children, same visitor).
    let ws_path: Option<String> = body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_ws_path)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s.trim_matches('"').to_string());

    // №1058 (ZG-10, issue #2206, ADR-0234): the EXPLICIT jobs storage rung
    // selector — the closed dict "kv" | "pg". Anything else is the loud
    // JOBS_BACKEND_ARG parse refusal naming the allowed values (the task-1
    // contract: the rung changes ONLY by declaration, never by probe).
    let jobs_backend: Option<String> = match body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_jobs_backend)
    {
        Some(child) => {
            let raw = find_child_str(&children_of(child), Rule::STRING_LITERAL)
                .unwrap_or_default()
                .trim_matches('"')
                .to_string();
            if raw != "kv" && raw != "pg" {
                return Err(pair_error(
                    child,
                    &format!(
                        "[JOBS_BACKEND_ARG] mlogserver: the jobs_backend value `{raw}` is outside the closed dict — the allowed values are \"kv\" | \"pg\" (the deterministic default is \"kv\"; ADR-0234 §selector)"
                    ),
                ));
            }
            Some(raw)
        }
        None => None,
    };

    // №1060 (ZG-12, issue #2208): explicit `max_body_bytes: N` — the
    // request-body limit for the multipart ingress lane. Validated ≥ 1
    // loudly at parse (MAX_BODY_BYTES_ARG); absent → the loud documented
    // default (REQUEST_BODY_LIMIT_BYTES = 2 MiB, №255).
    let max_body_bytes: Option<u64> = match body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_max_body_bytes)
    {
        Some(child) => {
            let raw = find_child_str(&children_of(child), Rule::INT).unwrap_or_default();
            let n: u64 = raw
                .parse()
                .map_err(|_| {
                    pair_error(
                        child,
                        &format!(
                            "[MAX_BODY_BYTES_ARG] mlogserver: the max_body_bytes value `{raw}` is not a whole number of bytes (u64)"
                        ),
                    )
                })?;
            if n == 0 {
                return Err(pair_error(
                    child,
                    "[MAX_BODY_BYTES_ARG] mlogserver: max_body_bytes must be ≥ 1 — 0 would refuse every request including the tiny ones; lower the value consciously, not to zero",
                ));
            }
            Some(n)
        }
        None => None,
    };

    // №1064 (MX-004, issue #2214): the opt-in session-auth surface — the
    // closed dict "true" | "false" (the loud SESSION_AUTH_ARG parse
    // refusal naming the allowed values, the jobs_backend convention).
    // Absent → None → the fail-closed default at serve: NO /_auth/*
    // surface exists at all.
    let session_auth: Option<bool> = match body_children
        .iter()
        .find(|c| c.as_rule() == Rule::mlogserver_session_auth)
    {
        Some(child) => {
            let raw = find_child_str(&children_of(child), Rule::STRING_LITERAL)
                .unwrap_or_default()
                .trim_matches('"')
                .to_string();
            match raw.as_str() {
                "true" => Some(true),
                "false" => Some(false),
                _ => {
                    return Err(pair_error(
                        child,
                        &format!(
                            "[SESSION_AUTH_ARG] mlogserver: the session_auth value `{raw}` is outside the closed dict — the allowed values are \"true\" | \"false\" (the fail-closed default is off: no /_auth/* surface; №1064)"
                        ),
                    ))
                }
            }
        }
        None => None,
    };

    let parse_ws_body = |rule: Rule| -> Result<Option<Vec<Statement>>, ParseError> {
        match body_children.iter().find(|c| c.as_rule() == rule) {
            Some(child) => Ok(Some(
                child
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::statement)
                    .map(|c| parse_single_statement(c))
                    .collect::<Result<Vec<_>, _>>()?,
            )),
            None => Ok(None),
        }
    };
    let on_ws_open = parse_ws_body(Rule::mlogserver_on_ws_open)?;
    let on_ws_message = parse_ws_body(Rule::mlogserver_on_ws_message)?;
    let on_ws_close = parse_ws_body(Rule::mlogserver_on_ws_close)?;

    let routes: Vec<RouteDecl> = body_children
        .iter()
        .filter(|c| c.as_rule() == Rule::route_decl)
        .map(|c| parse_route_decl(c.clone()))
        .collect::<Result<_, _>>()?;

    // Narjad №490: the field order is free — duplicates are loud.
    guard_unique_field_groups(
        &body_children,
        &[
            ("port", &[Rule::mlogserver_port]),
            ("host", &[Rule::mlogserver_host]),
            ("middleware", &[Rule::mlogserver_middleware]),
            ("rate_limit", &[Rule::mlogserver_rate_limit]),
            ("redact_mode", &[Rule::mlogserver_redact_mode]),
            // №1035: each WS handler and the path are single-occurrence.
            ("ws_path", &[Rule::mlogserver_ws_path]),
            ("jobs_backend", &[Rule::mlogserver_jobs_backend]),
            ("max_body_bytes", &[Rule::mlogserver_max_body_bytes]),
            ("session_auth", &[Rule::mlogserver_session_auth]),
            ("on_ws_open", &[Rule::mlogserver_on_ws_open]),
            ("on_ws_message", &[Rule::mlogserver_on_ws_message]),
            ("on_ws_close", &[Rule::mlogserver_on_ws_close]),
        ],
    )?;

    Ok(Declaration::MlogServer(MlogServerDecl {
        span,
        port,
        host,
        middleware,
        rate_limit,
        redact_mode,
        ws_path,
        jobs_backend,
        max_body_bytes,
        session_auth,
        on_ws_open,
        on_ws_message,
        on_ws_close,
        routes,
    }))
}

pub(super) fn parse_route_decl(pair: Pair<Rule>) -> Result<RouteDecl, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair.clone().into_inner().collect();
    let path = children
        .iter()
        .find(|c| c.as_rule() == Rule::STRING_LITERAL)
        .map(|c| {
            let s = c.as_str();
            s[1..s.len() - 1].to_string()
        })
        .unwrap_or_default();

    let method = children
        .iter()
        .filter(|c| c.as_rule() == Rule::IDENT)
        .map(|c| pair_str(c))
        .next() // first IDENT after STRING_LITERAL is the HTTP method
        .unwrap_or_else(|| "GET".to_string());

    let mut requires = Vec::new();
    for child in &children {
        if child.as_rule() == Rule::route_requires {
            if let Some(il) = child
                .clone()
                .into_inner()
                .find(|c| c.as_rule() == Rule::ident_list)
            {
                requires = il
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::IDENT)
                    .map(|c| pair_str(&c))
                    .collect();
            }
        }
    }

    let body: Vec<Statement> = pair
        .clone()
        .into_inner()
        .filter(|c| c.as_rule() == Rule::statement)
        .map(|c| parse_single_statement(c))
        .collect::<Result<_, _>>()?;

    Ok(RouteDecl {
        span,
        path,
        method,
        requires,
        body,
    })
}

// ── Template (Phase 6.2) ─────────────────────────────────────

/// Pre-process source to handle template bodies containing `}` (HTML, CSS, JS).
/// Extracts template bodies using balanced brace counting, replaces with safe placeholders,
/// and returns a mapping of placeholder -> actual body content.
/// Uses char_indices() for Unicode-safe byte positioning.
/// Parse a template declaration, restoring the pre-processed body.
pub(super) fn parse_template_decl_with_body(
    pair: Pair<Rule>,
    bodies: &HashMap<String, String>,
) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let params = find_child(&children, Rule::params)
        .map(|p| parse_params(p))
        .unwrap_or_default();
    let return_type = find_child_str(&children, Rule::type_name).unwrap_or_default();

    // The grammar captured the placeholder in template_body_raw
    let body = pair
        .clone()
        .into_inner()
        .find(|c| c.as_rule() == Rule::template_body_raw)
        .map(|c| {
            let placeholder = c.as_str().trim().to_string();
            // Look up the placeholder in our pre-processed bodies map
            if let Some(actual_body) = bodies.get(&placeholder) {
                actual_body.clone()
            } else {
                // Fallback: use the raw text (for templates without } in body)
                placeholder
            }
        })
        .unwrap_or_default();

    Declaration::Template(TemplateDecl {
        span,
        name,
        params,
        return_type,
        body,
    })
}

// ── DB (Phase 6.3) ─────────────────────────────────────

pub(super) fn parse_db_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|c| c.as_rule() == Rule::db_body)
        .flat_map(|c| c.into_inner())
        .collect();

    let url = children
        .iter()
        .find(|c| c.as_rule() == Rule::db_url)
        .and_then(|c| {
            let c_children = children_of(c);
            find_child(&c_children, Rule::expression).and_then(|e| parse_expression(e).ok())
        });

    let pool_size = children
        .iter()
        .find(|c| c.as_rule() == Rule::db_pool)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok());

    let migrate = children
        .iter()
        .find(|c| c.as_rule() == Rule::db_migrate)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s[1..s.len() - 1].to_string());

    Ok(Declaration::Db(DbDecl {
        span,
        url,
        pool_size,
        migrate,
    }))
}

// ── Schema (Problem C: schema-as-code) ──────────────────────────────

// ── Schema (Problem C: schema-as-code) ──────────────────────────────

// №611 (P0 bugfix): the schema parsers now propagate Result — a malformed
// references modifier is a LOUD parse error, never a silent drop.
pub(super) fn parse_schema_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let mut name = String::new();
    let mut tables = Vec::new();

    for child in pair.into_inner() {
        match child.as_rule() {
            Rule::IDENT => name = child.as_str().to_string(),
            Rule::schema_table => {
                tables.push(parse_schema_table(child)?);
            }
            _ => {}
        }
    }

    Ok(Declaration::Schema(SchemaDecl { span, name, tables }))
}

// ── Skill Index (Problem A: tiered skill index) ──────────────────────────

// ── Skill Index (Problem A: tiered skill index) ──────────────────────────

pub(super) fn parse_skill_index_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let mut name = String::new();
    let mut tiers = Vec::new();
    let mut budget: Option<f64> = None;
    let mut truncation: Option<TruncationMode> = None;

    // skill_index_decl = { "skill_index" ~ IDENT ~ LBRACE ~ skill_index_body ~ RBRACE }
    // skill_index_body  = { skill_tier* ~ skill_budget? ~ (COMMA ~ skill_truncation)? }
    // The tiers, budget, truncation are nested inside skill_index_body.
    for child in pair.into_inner() {
        match child.as_rule() {
            Rule::IDENT => name = child.as_str().to_string(),
            Rule::skill_index_body => {
                // Drill into the body wrapper
                for body_child in child.into_inner() {
                    match body_child.as_rule() {
                        Rule::skill_tier => {
                            tiers.push(parse_skill_tier(body_child));
                        }
                        Rule::skill_budget => {
                            let budget_str = body_child.as_str();
                            if let Some(start) = budget_str.find(' ') {
                                let num_part = &budget_str[start + 1..];
                                if let Some(end) = num_part.find(' ') {
                                    if let Ok(val) = num_part[..end].trim().parse::<f64>() {
                                        budget = Some(val);
                                    }
                                }
                            }
                        }
                        Rule::skill_truncation => {
                            let trunc_str = body_child.as_str();
                            if let Some(pos) = trunc_str.find(':') {
                                let mode = trunc_str[pos + 1..].trim();
                                if mode == "whole_skill_only" {
                                    truncation = Some(TruncationMode::WholeSkillOnly);
                                } else {
                                    truncation = Some(TruncationMode::TruncateAtBoundary);
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    Declaration::SkillIndex(SkillIndexDecl {
        span,
        name,
        tiers,
        budget,
        truncation,
    })
}

pub(super) fn parse_skill_tier(pair: Pair<Rule>) -> SkillTier {
    let span = Span::from_pest(pair.as_span());
    let mut level: u32 = 0;
    let mut mode = String::new();
    let mut skills = Vec::new();
    let mut rules = Vec::new();

    // skill_tier_mode is a silent rule (_{}) in grammar.pest, so it won't
    // appear as a child Pair. Extract mode from the raw pair text instead.
    let raw = pair.as_str();
    if raw.contains("when_matches") {
        mode = "when_matches".to_string();
    } else if raw.contains("always") {
        mode = "always".to_string();
    }

    for child in pair.into_inner() {
        match child.as_rule() {
            Rule::INT => {
                level = child.as_str().parse().unwrap_or(0);
            }
            Rule::skill_tier_content => {
                // skill_tier_content = { tier_always_list | tier_matches_list }
                for content_child in child.into_inner() {
                    match content_child.as_rule() {
                        Rule::tier_always_list => {
                            for str_child in content_child.into_inner() {
                                if str_child.as_rule() == Rule::STRING_LITERAL {
                                    let s = str_child.as_str();
                                    skills.push(s[1..s.len() - 1].to_string());
                                } else if str_child.as_rule() == Rule::string_list {
                                    for lit in str_child.into_inner() {
                                        if lit.as_rule() == Rule::STRING_LITERAL {
                                            let s = lit.as_str();
                                            skills.push(s[1..s.len() - 1].to_string());
                                        }
                                    }
                                }
                            }
                        }
                        Rule::tier_matches_list => {
                            for rule_child in content_child.into_inner() {
                                if rule_child.as_rule() == Rule::tier_match_rule {
                                    let rule_span = Span::from_pest(rule_child.as_span());
                                    let mut skill_name = String::new();
                                    let mut triggers = Vec::new();
                                    for inner in rule_child.into_inner() {
                                        match inner.as_rule() {
                                            Rule::tier_match_skill => {
                                                for innermost in inner.into_inner() {
                                                    if innermost.as_rule() == Rule::STRING_LITERAL {
                                                        let s = innermost.as_str();
                                                        skill_name = s[1..s.len() - 1].to_string();
                                                    }
                                                }
                                            }
                                            Rule::tier_match_triggers => {
                                                for trig_child in inner.into_inner() {
                                                    if trig_child.as_rule() == Rule::STRING_LITERAL
                                                    {
                                                        let s = trig_child.as_str();
                                                        triggers
                                                            .push(s[1..s.len() - 1].to_string());
                                                    } else if trig_child.as_rule()
                                                        == Rule::string_list
                                                    {
                                                        for lit in trig_child.into_inner() {
                                                            if lit.as_rule() == Rule::STRING_LITERAL
                                                            {
                                                                let s = lit.as_str();
                                                                triggers.push(
                                                                    s[1..s.len() - 1].to_string(),
                                                                );
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                            _ => {}
                                        }
                                    }
                                    rules.push(SkillTriggerRule {
                                        span: rule_span,
                                        skill: skill_name,
                                        triggers,
                                    });
                                }
                            }
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    SkillTier {
        span,
        level,
        mode,
        skills,
        rules,
    }
}

pub(super) fn parse_schema_table(pair: Pair<Rule>) -> Result<SchemaTable, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let mut table_name = String::new();
    let mut columns = Vec::new();

    for child in pair.into_inner() {
        match child.as_rule() {
            Rule::IDENT => table_name = child.as_str().to_string(),
            Rule::schema_column => {
                columns.push(parse_schema_column(child)?);
            }
            _ => {}
        }
    }

    Ok(SchemaTable {
        span,
        name: table_name,
        columns,
    })
}

pub(super) fn parse_schema_column(pair: Pair<Rule>) -> Result<SchemaColumn, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let mut col_name = String::new();
    let mut col_type = String::new();
    let mut modifiers = Vec::new();
    let mut default_val: Option<String> = None;

    for child in pair.into_inner() {
        match child.as_rule() {
            Rule::IDENT => col_name = child.as_str().to_string(),
            Rule::schema_col_type => col_type = child.as_str().to_string(),
            Rule::schema_modifiers => {
                // Iterate into the modifiers group to get individual schema_modifier pairs
                for mod_child in child.into_inner() {
                    let mod_str = mod_child.as_str();
                    if mod_str == "primary_key" {
                        modifiers.push(ColumnModifier::PrimaryKey);
                    } else if mod_str == "auto_increment" {
                        modifiers.push(ColumnModifier::AutoIncrement);
                    } else if mod_str == "nullable" {
                        modifiers.push(ColumnModifier::Nullable);
                    } else if mod_str.starts_with("references") {
                        // №611 (P0 bugfix): the qualified name inside
                        // references(...) — the dot is the TABLE/FIELD
                        // SEPARATOR, never part of a token. The old split
                        // kept the dot inside a token (`c != '.'`):
                        // `parent.id` stayed ONE token → `idents.len() == 1`
                        // → the modifier was dropped SILENTLY (no REFERENCES
                        // clause in the applied DDL at all), while
                        // `parent . id` yielded three tokens →
                        // `References("parent", ".")` → the broken clause
                        // `REFERENCES parent(.)` (SQL_ERROR at apply, check
                        // green). Now every spacing of `t.f` yields exactly
                        // the pair (t, f); anything else is a LOUD parse
                        // error — never a silent drop (fail-closed armor in
                        // case the grammar ever loosens).
                        let idents: Vec<String> = mod_child
                            .as_str()
                            .split(|c: char| !c.is_alphanumeric() && c != '_')
                            .filter(|s| !s.is_empty() && *s != "references")
                            .map(|s| s.to_string())
                            .collect();
                        if idents.len() == 2 {
                            modifiers.push(ColumnModifier::References(
                                idents[0].clone(),
                                idents[1].clone(),
                            ));
                        } else {
                            return Err(pair_error(
                                &mod_child,
                                &format!(
                                    "the references modifier requires exactly (table.field) — got {} identifier(s) in {:?}",
                                    idents.len(),
                                    mod_child.as_str()
                                ),
                            ));
                        }
                    }
                }
            }
            Rule::schema_default => {
                let default_str = child.as_str();
                // Extract content between parentheses
                if let Some(start) = default_str.find('(') {
                    if let Some(end) = default_str.rfind(')') {
                        default_val = Some(default_str[start + 1..end].to_string());
                    }
                }
            }
            _ => {}
        }
    }

    Ok(SchemaColumn {
        span,
        name: col_name,
        col_type,
        modifiers,
        default: default_val,
    })
}

// ── Memory Config (Phase 7.6) ──────────────────────────────────────

pub(super) fn parse_memory_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|c| c.as_rule() == Rule::memory_body)
        .flat_map(|c| c.into_inner())
        .collect();

    // №508: the field order is free — duplicates are loud (the №490 shape).
    guard_unique_field_groups(
        &children,
        &[
            ("kv", &[Rule::memory_kv_config]),
            ("persist", &[Rule::memory_persist]),
        ],
    )?;

    let persist = children
        .iter()
        .find(|c| c.as_rule() == Rule::memory_persist)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s[1..s.len() - 1].to_string());

    Ok(Declaration::Memory(MemoryDecl { span, persist }))
}

// ── Import (Phase 5.4) ─────────────────────────────────────

// ── Import (Phase 5.4) ─────────────────────────────────────

pub(super) fn parse_import_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // import_decl = { IMPORT_KW ~ import_path ~ (AS_KW ~ IDENT)? }
    // Наряд №206: import_path is a non-atomic rule — pair.as_str() may
    // include trailing whitespace/newlines. Trim to get the clean path.
    let path = find_child_str(&children, Rule::import_path)
        .map(|s| s.trim().to_string())
        .unwrap_or_default();
    let alias = find_child_str(&children, Rule::IDENT);
    Declaration::Import(ImportDecl { span, path, alias })
}

// ── Entity: struct type ─────────────────────────────────────────────

// ── Entity: struct type ─────────────────────────────────────────────

pub(super) fn parse_entity_type_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let fields: Vec<FieldDecl> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::field_decl)
        .map(|c| parse_field_decl(c.clone()))
        .collect();
    Declaration::EntityType(EntityTypeDecl { span, name, fields })
}

pub(super) fn parse_field_decl(pair: Pair<Rule>) -> FieldDecl {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: IDENT, COLON, type_name, [ASSIGN, literal]
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let type_name = find_child_str(&children, Rule::type_name).unwrap_or_default();
    let default =
        find_child(&children, Rule::literal).and_then(|lit| parse_literal_to_expr(&lit).ok());
    FieldDecl {
        span,
        name,
        type_name,
        // Наряд №322 (ADR-0154): optional label annotation.
        label: find_child(&children, Rule::label_ann).map(|p| parse_label_ann(&p)),
        default,
    }
}

// ── Entity: struct instance ─────────────────────────────────────────

/// Process escape sequences in a string literal (without outer quotes).
pub(super) fn parse_entity_record_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: IDENT, type_name, field_init, ...
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let type_name = find_child_str(&children, Rule::type_name).unwrap_or_default();
    let fields: Vec<FieldInit> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::field_init)
        .map(|c| parse_field_init(c.clone()))
        .collect::<Result<_, _>>()?;
    Ok(Declaration::EntityRecord(EntityRecordDecl {
        span,
        name,
        type_name,
        // Наряд №322 (ADR-0154): optional label annotation.
        label: find_child(&children, Rule::label_ann).map(|p| parse_label_ann(&p)),
        fields,
    }))
}

pub(super) fn parse_field_init(pair: Pair<Rule>) -> Result<FieldInit, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: IDENT, COLON, expression
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let expr_pair = find_child(&children, Rule::expression).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::expression in field_init",
        )
    })?;
    let value = parse_expression(expr_pair)?;
    Ok(FieldInit { span, name, value })
}

// ── Entity: simple (M1) ──────────────────────────────────────────────

// ── Entity: simple (M1) ──────────────────────────────────────────────

pub(super) fn parse_entity_simple_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: IDENT, type_name, expression
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let type_name = find_child_str(&children, Rule::type_name).unwrap_or_default();
    let expr_pair = find_child(&children, Rule::expression).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::expression in entity_simple_decl",
        )
    })?;
    let value = parse_expression(expr_pair)?;
    Ok(Declaration::EntitySimple(EntitySimpleDecl {
        span,
        name,
        type_name,
        // Наряд №322 (ADR-0154): optional label annotation.
        label: find_child(&children, Rule::label_ann).map(|p| parse_label_ann(&p)),
        value,
    }))
}

// ── Rule ──────────────────────────────────────────────────────────────

// ── Rule ──────────────────────────────────────────────────────────────

pub(super) fn parse_rule_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: condition (contains/compare), assignment, [INT]
    let condition_pair = &children[0];
    let condition = parse_condition(condition_pair.clone())?;

    // assignment = { IDENT ~ "." ~ IDENT ~ "=" ~ expression }
    // Children: [IDENT(target), IDENT(field), expression(value)]
    let assignment_children = children_of(&children[1]);
    let target = Expr::Ident {
        name: pair_str(&assignment_children[0]),
        span: Span::unknown(),
    };
    let field = pair_str(&assignment_children[1]);
    let value = parse_expression(assignment_children[2].clone())?;

    let priority = find_child_str(&children, Rule::INT)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(0);

    Ok(Declaration::Rule(RuleDecl {
        span,
        condition,
        target,
        field,
        value,
        priority,
    }))
}

pub(super) fn parse_condition(pair: Pair<Rule>) -> Result<Condition, ParseError> {
    match pair.as_rule() {
        Rule::contains_condition => {
            let children = children_of(&pair);
            // Children: expression, CONTAINS_KW, expression
            let left = parse_expression(children[0].clone())?;
            let right = parse_expression(children[2].clone())?;
            Ok(Condition::Contains { left, right })
        }
        Rule::compare_condition => {
            let children = children_of(&pair);
            // Children: expression, compare_op, expression
            Ok(Condition::Compare {
                left: parse_expression(children[0].clone())?,
                op: parse_compare_op(&children[1])?,
                right: parse_expression(children[2].clone())?,
            })
        }
        // №510 (audit 28.09 C-01): the expression-shaped fallback. The
        // `compare_condition` grammar rule can never match a comparison —
        // the greedy left `expression` swallows the compare operator (the
        // expression grammar layers comparisons as infix: compare_expr) —
        // so rule declarations with any comparison operator failed to
        // parse. The condition arrives here as ONE expression; decompose
        // its top-level comparison into Condition::Compare. Anything else
        // at the top level is a loud error, not a silent fallback.
        Rule::condition_expression => {
            let children = children_of(&pair);
            let expr = parse_expression(children[0].clone())?;
            match expr {
                Expr::BinaryOp {
                    left,
                    op: bin_op,
                    right,
                    ..
                } if matches!(
                    bin_op,
                    BinOp::Gt | BinOp::Lt | BinOp::Ge | BinOp::Le | BinOp::Eq | BinOp::Ne
                ) =>
                {
                    Ok(Condition::Compare {
                        left: *left,
                        op: match bin_op {
                            BinOp::Gt => CompareOp::Gt,
                            BinOp::Lt => CompareOp::Lt,
                            BinOp::Ge => CompareOp::Ge,
                            BinOp::Le => CompareOp::Le,
                            BinOp::Eq => CompareOp::Eq,
                            _ => CompareOp::Ne,
                        },
                        right: *right,
                    })
                }
                other => Err(pair_error(
                    &pair,
                    &format!(
                        "rule condition must be a comparison or a `contains` check, got {:?}",
                        other
                    ),
                ))?,
            }
        }
        _ => Err(pair_error(
            &pair,
            "GRAMMAR INVARIANT: unknown condition type",
        ))?,
    }
}

pub(super) fn parse_compare_op(pair: &Pair<Rule>) -> Result<CompareOp, ParseError> {
    match pair.as_str().trim() {
        ">" => Ok(CompareOp::Gt),
        "<" => Ok(CompareOp::Lt),
        ">=" => Ok(CompareOp::Ge),
        "<=" => Ok(CompareOp::Le),
        "==" => Ok(CompareOp::Eq),
        "!=" => Ok(CompareOp::Ne),
        _ => Err(pair_error(
            pair,
            "GRAMMAR INVARIANT: unknown compare operator",
        ))?,
    }
}

// ── Fluid Types (Phase 1) ──────────────────────────────────────────

// ── Fluid Types (Phase 1) ──────────────────────────────────────────

pub(super) fn parse_fluid_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // fluid_decl = { FLUID_KW ~ IDENT ~ "=" ~ fluid_branch ~ ("or" ~ fluid_branch)* }
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    let variants: Vec<FluidVariant> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::fluid_branch)
        .map(|c| parse_fluid_branch(c.clone()))
        .collect::<Result<_, _>>()?;

    Ok(Declaration::Fluid(FluidDecl {
        span,
        name,
        variants,
    }))
}

pub(super) fn parse_fluid_branch(pair: Pair<Rule>) -> Result<FluidVariant, ParseError> {
    let children = children_of(&pair);
    // fluid_branch = { type_name ~ LBRACKET ~ expression ~ RBRACKET ~ LBRACKET ~ FLOAT_LITERAL ~ RBRACKET }
    let type_name = find_child_str(&children, Rule::type_name).unwrap_or_default();

    let exprs: Vec<Pair<Rule>> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::expression)
        .cloned()
        .collect();
    let value = if !exprs.is_empty() {
        parse_expression(exprs[0].clone())?
    } else {
        Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }
    };

    let floats: Vec<&Pair<Rule>> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::FLOAT_LITERAL)
        .collect();
    // The last FLOAT_LITERAL is the confidence (value may also be a float)
    let confidence = floats
        .last()
        .map(|f| f.as_str().parse().unwrap_or(0.0))
        .unwrap_or(0.0);

    Ok(FluidVariant {
        type_name,
        value,
        confidence,
    })
}

// ── Adapt (M5) ──────────────────────────────────────────────────

// ── Adapt (M5) ──────────────────────────────────────────────────

pub(super) fn parse_adapt_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // adapt_decl = { ADAPT_KW ~ IDENT ~ ADD_EXAMPLE_KW ~ "(" ~ expression ~ COMMA ~ expression ~ ")" }
    // Children: IDENT(pattern_name), "(", expression(input), ",", expression(output), ")"
    let pattern_name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    let exprs: Vec<Pair<Rule>> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::expression)
        .cloned()
        .collect();

    let input_example = if !exprs.is_empty() {
        parse_expression(exprs[0].clone())?
    } else {
        Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }
    };
    let output_example = if exprs.len() >= 2 {
        parse_expression(exprs[1].clone())?
    } else {
        Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }
    };

    Ok(Declaration::Adapt(AdaptDecl {
        span,
        pattern_name,
        input_example,
        output_example,
    }))
}

// ── Relate (knowledge graph edge) ──────────────────────────────

// ── Relate (knowledge graph edge) ──────────────────────────────

pub(super) fn parse_relate_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // relate_decl = { RELATE_KW ~ expression ~ "to" ~ expression ~ "as" ~ expression }
    // Children: expression(from), expression(to), expression(relation)
    let exprs: Vec<Pair<Rule>> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::expression)
        .cloned()
        .collect();
    let from = if !exprs.is_empty() {
        parse_expression(exprs[0].clone())?
    } else {
        Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }
    };
    let to = if exprs.len() >= 2 {
        parse_expression(exprs[1].clone())?
    } else {
        Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }
    };

    // Extract relation string from third expression
    let relation = if exprs.len() >= 3 {
        match parse_expression(exprs[2].clone())? {
            Expr::StringLit { value: s, .. } => s,
            _ => String::new(),
        }
    } else {
        String::new()
    };

    Ok(Declaration::Relate(RelateDecl {
        span,
        from,
        to,
        relation,
    }))
}

// ── Hook (ADR-0045) ──────────────────────────────────────────────────

// ── Hook (ADR-0045) ──────────────────────────────────────────────────

pub(super) fn parse_hook_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // hook_decl = { HOOK_KW ~ hook_kind ~ "{" ~ statement* ~ "}" }
    let phase = children
        .iter()
        .find(|c| c.as_rule() == Rule::hook_kind)
        .map(|c| {
            let kind_children = children_of(c);
            if kind_children
                .iter()
                .any(|kc| kc.as_rule() == Rule::BEFORE_PATTERN_KW)
            {
                HookPhase::BeforePattern
            } else if kind_children
                .iter()
                .any(|kc| kc.as_rule() == Rule::AFTER_PATTERN_KW)
            {
                HookPhase::AfterPattern
            } else if kind_children
                .iter()
                .any(|kc| kc.as_rule() == Rule::ON_SESSION_START_KW)
            {
                HookPhase::OnSessionStart
            } else if kind_children
                .iter()
                .any(|kc| kc.as_rule() == Rule::ON_WRITE_KW)
            {
                HookPhase::OnWrite
            } else {
                HookPhase::OnSessionEnd
            }
        })
        .unwrap_or(HookPhase::BeforePattern);

    let body: Vec<Statement> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::statement)
        .map(|c| parse_single_statement(c.clone()))
        .collect::<Result<_, _>>()?;

    Ok(Declaration::Hook(HookDecl { span, phase, body }))
}

// ── DenyEvent handler (Наряд №392) ─────────────────────────────────

/// `on_deny(<sink-class|*>) { <statements> }` — parse the deny-event
/// handler declaration. The class selector is `*` (every sink class) or
/// one of the sink-class words; validity of the word is checked by the
/// semantic pass (loud, with a span), not silently defaulted here.
pub(super) fn parse_on_deny_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // on_deny_decl = { ON_DENY_KW ~ deny_class_word ~ LBRACE ~ statement* ~ RBRACE }
    let class = children
        .iter()
        .find(|c| c.as_rule() == Rule::IDENT || c.as_rule() == Rule::DENY_ALL_CLASS)
        .map(|c| c.as_str().trim().to_string())
        .unwrap_or_else(|| "*".to_string());

    let body: Vec<Statement> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::statement)
        .map(|c| parse_single_statement(c.clone()))
        .collect::<Result<_, _>>()?;

    Ok(Declaration::OnDeny(OnDenyDecl { span, class, body }))
}

// ── Sandbox (P2) ────────────────────────────────────────────────

// ── Sandbox (P2) ────────────────────────────────────────────────

pub(super) fn parse_sandbox_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // sandbox_decl = { SANDBOX_KW ~ IDENT ~ "{" ~ sandbox_body "}" }
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    // №508: the field order is free — duplicates are loud (the №490 shape).
    if let Some(body_pair) = find_child(&children, Rule::sandbox_body) {
        guard_unique_field_groups(
            &children_of(&body_pair),
            &[
                ("allowed", &[Rule::sandbox_allowed]),
                ("forbidden", &[Rule::sandbox_forbidden]),
                ("timeout", &[Rule::sandbox_timeout]),
            ],
        )?;
    }

    let mut allowed = Vec::new();
    let mut forbidden = Vec::new();
    let mut timeout: i64 = 30;

    if let Some(body_pair) = find_child(&children, Rule::sandbox_body) {
        let body_children = children_of(&body_pair);
        // Extract allowed list
        if let Some(al_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::sandbox_allowed)
        {
            let al_children = children_of(al_pair);
            if let Some(il_pair) = al_children.iter().find(|c| c.as_rule() == Rule::ident_list) {
                allowed = il_pair
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::IDENT)
                    .map(|c| pair_str(&c))
                    .collect();
            }
        }
        // Extract forbidden list
        if let Some(fb_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::sandbox_forbidden)
        {
            let fb_children = children_of(fb_pair);
            if let Some(il_pair) = fb_children.iter().find(|c| c.as_rule() == Rule::ident_list) {
                forbidden = il_pair
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::IDENT)
                    .map(|c| pair_str(&c))
                    .collect();
            }
        }
        // Extract timeout
        if let Some(to_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::sandbox_timeout)
        {
            if let Some(int_val) = find_child_str(&children_of(to_pair), Rule::INT) {
                timeout = int_val.parse().unwrap_or(30);
            }
        }
    }

    Ok(Declaration::Sandbox(SandboxDecl {
        span,
        name,
        allowed,
        forbidden,
        timeout,
    }))
}

// ── Mutate (P2) ─────────────────────────────────────────────────

// ── Mutate (P2) ─────────────────────────────────────────────────

pub(super) fn parse_mutate_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // mutate_decl = { MUTATE_KW ~ IDENT ~ "{" ~ mutate_body "}" }
    let pattern_name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    let mut new_examples: Vec<(Expr, Expr)> = Vec::new();
    let mut rollback_threshold: Option<f64> = None;
    let mut rollback_op: Option<CompareOp> = None;
    // №826 (ADR-0216): the metric NAME (the grammar accepts an IDENT —
    // the old `accuracy` literal parses as the registered name).
    let mut rollback_metric: Option<String> = None;

    if let Some(body_pair) = find_child(&children, Rule::mutate_body) {
        let body_children = children_of(&body_pair);
        // Extract add_example pairs
        for ae_pair in body_children
            .iter()
            .filter(|c| c.as_rule() == Rule::mutate_add_example)
        {
            let ae_children = children_of(ae_pair);
            let exprs: Vec<Expr> = ae_children
                .iter()
                .filter(|c| c.as_rule() == Rule::expression)
                .map(|c| parse_expression(c.clone()))
                .collect::<Result<_, _>>()?;
            if exprs.len() >= 2 {
                new_examples.push((exprs[0].clone(), exprs[1].clone()));
            }
        }
        // Extract rollback_if condition
        if let Some(rb_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::mutate_rollback)
        {
            let rb_children = children_of(rb_pair);
            // Find compare_op and FLOAT_LITERAL
            if let Some(op_pair) = rb_children.iter().find(|c| c.as_rule() == Rule::compare_op) {
                rollback_op = Some(parse_compare_op(op_pair)?);
            }
            if let Some(float_pair) = rb_children
                .iter()
                .find(|c| c.as_rule() == Rule::FLOAT_LITERAL)
            {
                rollback_threshold = Some(float_pair.as_str().parse().unwrap_or(0.0));
            }
            // №826 (ADR-0216): the metric NAME — validated against
            // METRIC_REGISTRY at the semantic check, resolved to
            // `accuracy`-free defaulting NOWHERE (the name is present
            // exactly when the clause is).
            if let Some(ident_pair) = rb_children.iter().find(|c| c.as_rule() == Rule::IDENT) {
                rollback_metric = Some(ident_pair.as_str().to_string());
            }
        }
    }

    Ok(Declaration::Mutate(MutateDecl {
        span,
        pattern_name,
        new_examples,
        rollback_threshold,
        rollback_op,
        rollback_metric,
    }))
}

// ── Conversation Config (ADR-0053) ──────────────────────────────────

// ── Conversation Config (ADR-0053) ──────────────────────────────────

pub(super) fn parse_conversation_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|c| c.as_rule() == Rule::conversation_body)
        .flat_map(|c| c.into_inner())
        .collect();

    // №508: the field order is free — duplicates are loud (the №490 shape).
    guard_unique_field_groups(
        &children,
        &[
            ("ttl", &[Rule::conversation_ttl]),
            ("max_messages", &[Rule::conversation_max_messages]),
            ("compress_after", &[Rule::conversation_compress_after]),
        ],
    )?;

    let ttl = children
        .iter()
        .find(|c| c.as_rule() == Rule::conversation_ttl)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(1800);

    let max_messages = children
        .iter()
        .find(|c| c.as_rule() == Rule::conversation_max_messages)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(50);

    let compress_after = children
        .iter()
        .find(|c| c.as_rule() == Rule::conversation_compress_after)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(20);

    Ok(Declaration::Conversation(ConversationDecl {
        span,
        ttl,
        max_messages,
        compress_after,
    }))
}

// ── Context Budget (sqz-inspired P3) ──────────────────────────────

pub(super) fn parse_context_budget_decl(pair: Pair<Rule>) -> Declaration {
    use crate::ast::ContextBudgetDecl;
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|c| c.as_rule() == Rule::context_budget_body)
        .flat_map(|c| c.into_inner())
        .collect();

    let pattern_name = children
        .iter()
        .find(|c| c.as_rule() == Rule::context_budget_pattern)
        .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
        .map(|s| s[1..s.len() - 1].to_string())
        .unwrap_or_default();

    let limit = children
        .iter()
        .find(|c| c.as_rule() == Rule::context_budget_limit)
        .and_then(|c| {
            let expr_children = children_of(c);
            for p in &expr_children {
                let s = p.as_str();
                if s == "limit" || s == ":" {
                    continue;
                }
                if let Ok(v) = s.parse::<f64>() {
                    return Some(v);
                }
            }
            None
        });

    Declaration::ContextBudget(ContextBudgetDecl {
        span,
        pattern_name,
        limit,
    })
}

// ── LLM Config (Наряд №4: Smart LLM Routing) ──────────────────────────

// ── LLM Config (Наряд №4: Smart LLM Routing) ──────────────────────────

pub(super) fn parse_llm_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children: Vec<Pair<Rule>> = pair
        .into_inner()
        .filter(|c| c.as_rule() == Rule::llm_body)
        .flat_map(|c| c.into_inner())
        .collect();

    // Parse providers list
    let mut providers = Vec::new();
    if let Some(pl_pair) = children.iter().find(|c| c.as_rule() == Rule::llm_providers) {
        // Flatten: llm_provider_list -> llm_provider_entry*
        let entries: Vec<Pair<Rule>> = pl_pair
            .clone()
            .into_inner()
            .flat_map(|c| {
                if c.as_rule() == Rule::llm_provider_entry {
                    vec![c]
                } else if c.as_rule() == Rule::llm_provider_list {
                    c.into_inner()
                        .filter(|inner| inner.as_rule() == Rule::llm_provider_entry)
                        .collect()
                } else {
                    vec![]
                }
            })
            .collect();

        for entry_pair in entries {
            let entry_children = children_of(&entry_pair);

            let alias = entry_children
                .iter()
                .find(|c| c.as_rule() == Rule::llm_provider_alias)
                .and_then(|c| find_child_str(&children_of(c), Rule::IDENT))
                .unwrap_or_default();

            let provider = entry_children
                .iter()
                .find(|c| c.as_rule() == Rule::llm_provider_name)
                .and_then(|c| find_child_str(&children_of(c), Rule::IDENT))
                .unwrap_or_default();

            let key = entry_children
                .iter()
                .find(|c| c.as_rule() == Rule::llm_provider_key)
                .and_then(|c| {
                    find_child(&children_of(c), Rule::expression)
                        .and_then(|e| parse_expression(e).ok())
                });

            let url = entry_children
                .iter()
                .find(|c| c.as_rule() == Rule::llm_provider_url)
                .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
                .map(|s| s[1..s.len() - 1].to_string());

            // №819 (#1302): the optional per-provider model — a static
            // STRING_LITERAL (the #1302 canonical shape), quoted form
            // stripped the same way as `url`.
            let model = entry_children
                .iter()
                .find(|c| c.as_rule() == Rule::llm_provider_model)
                .and_then(|c| find_child_str(&children_of(c), Rule::STRING_LITERAL))
                .map(|s| s[1..s.len() - 1].to_string());

            providers.push(LlmProviderEntry {
                span: Span::from_pest(entry_pair.as_span()),
                alias,
                provider,
                key,
                url,
                model,
            });
        }
    }

    // Parse default_model
    let default_model = children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_default_model)
        .and_then(|c| {
            find_child(&children_of(c), Rule::expression).and_then(|e| {
                parse_expression(e).ok().and_then(|expr| {
                    if let Expr::StringLit { value: s, .. } = expr {
                        Some(s)
                    } else {
                        None
                    }
                })
            })
        });

    // Parse failover mode
    let failover = children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_failover)
        .and_then(|c| find_child_str(&children_of(c), Rule::IDENT));

    // Parse circuit_breaker
    let circuit_breaker = children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_circuit_breaker)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(3);

    // Parse timeout
    let timeout = children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_timeout)
        .and_then(|c| find_child_str(&children_of(c), Rule::INT))
        .and_then(|s| s.parse().ok())
        .unwrap_or(30);

    // №757: parse max_tokens — present ⇒ must parse as u32 ≥ 1. Unlike
    // the circuit_breaker/timeout defaults above (silent fallback for a
    // malformed value is pre-existing behavior there), a malformed
    // max_tokens is a LOUD parse error: a silently ignored token ceiling
    // is exactly the failure class the naryad removes (the truncated
    // office report). INT grammar guarantees digits; only range/overflow
    // can fail here.
    let max_tokens = match children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_max_tokens)
    {
        Some(pair) => {
            let raw = find_child_str(&children_of(pair), Rule::INT)
                .ok_or_else(|| pair_error(pair, "llm max_tokens must be an integer"))?;
            match raw.parse::<u32>() {
                Ok(n) if n >= 1 => Some(n),
                Ok(_) => {
                    return Err(pair_error(pair, "llm max_tokens must be >= 1"));
                }
                Err(_) => {
                    return Err(pair_error(pair, "llm max_tokens does not fit u32"));
                }
            }
        }
        None => None,
    };

    // №757: parse temperature — FLOAT_LITERAL or INT shorthand
    // (`temperature: 1` = 1.0). Present ⇒ must land in 0.0..=2.0 (the
    // OpenAI-compatible sampling range); out of range is a LOUD parse
    // error, not a silent clamp.
    let temperature = match children
        .iter()
        .find(|c| c.as_rule() == Rule::llm_temperature)
    {
        Some(pair) => {
            let inner = children_of(pair);
            let raw = find_child_str(&inner, Rule::FLOAT_LITERAL)
                .or_else(|| find_child_str(&inner, Rule::INT))
                .ok_or_else(|| pair_error(pair, "llm temperature must be a number"))?;
            let t: f64 = raw
                .parse()
                .map_err(|_| pair_error(pair, "llm temperature must be a number"))?;
            if !(0.0..=2.0).contains(&t) {
                return Err(pair_error(pair, "llm temperature must be within 0.0..=2.0"));
            }
            Some(t)
        }
        None => None,
    };

    // Narjad №490: the field order is free — duplicates are loud.
    guard_unique_field_groups(
        &children,
        &[
            ("providers", &[Rule::llm_providers]),
            ("default_model", &[Rule::llm_default_model]),
            ("failover", &[Rule::llm_failover]),
            ("circuit_breaker", &[Rule::llm_circuit_breaker]),
            ("timeout", &[Rule::llm_timeout]),
            ("max_tokens", &[Rule::llm_max_tokens]),
            ("temperature", &[Rule::llm_temperature]),
        ],
    )?;

    Ok(Declaration::LlmConfig(LlmConfigDecl {
        span,
        providers,
        default_model,
        failover,
        circuit_breaker,
        timeout,
        max_tokens,
        temperature,
    }))
}

// ── Tool Abstraction (ADR-0054) ──────────────────────────────────────

// ── Tool Abstraction (ADR-0054) ──────────────────────────────────────

pub(super) fn parse_tool_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // tool_decl = { TOOL_KW ~ IDENT ~ "{" ~ tool_method* ~ "}" }
    // First IDENT is the tool name; subsequent children are tool_method nodes.
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    let methods: Vec<ToolMethod> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::tool_method)
        .map(|c| parse_tool_method(c.clone()))
        .collect::<Result<_, _>>()?;

    Ok(Declaration::Tool(ToolDecl {
        span,
        name,
        methods,
    }))
}

pub(super) fn parse_tool_method(pair: Pair<Rule>) -> Result<ToolMethod, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // tool_method = { IDENT ~ "(" ~ params? ~ ")" ~ ARROW ~ type_name ~ LBRACE ~ statement* ~ RBRACE }
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let params = find_child(&children, Rule::params)
        .map(|p| parse_params(p))
        .unwrap_or_default();
    let return_type = find_child_str(&children, Rule::type_name).unwrap_or_default();
    let body: Vec<Statement> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::statement)
        .map(|c| parse_single_statement(c.clone()))
        .collect::<Result<_, _>>()?;
    Ok(ToolMethod {
        span,
        name,
        params,
        return_type,
        // Наряд №324 (ADR-0154 §9): optional effect trail after the return type.
        effects: find_child(&children, Rule::effect_trail)
            .as_ref()
            .map(parse_effect_ann),
        body,
    })
}

// ── Eval Harness (ADR-0050) ──────────────────────────────────────────

// ── Eval Harness (ADR-0050) ──────────────────────────────────────────

pub(super) fn parse_eval_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // eval_decl = { EVAL_KW ~ IDENT ~ "{" ~ eval_body ~ "}" }
    let pattern_name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    // №508: the field order is free — duplicates are loud (the №490 shape).
    if let Some(body_pair) = find_child(&children, Rule::eval_body) {
        guard_unique_field_groups(
            &children_of(&body_pair),
            &[
                ("dataset", &[Rule::eval_dataset]),
                ("metric", &[Rule::eval_metric]),
                ("threshold", &[Rule::eval_threshold]),
            ],
        )?;
    }

    let mut dataset: Vec<(String, String)> = Vec::new();
    let mut metric = "accuracy".to_string();
    let mut threshold: f64 = 0.8;

    if let Some(body_pair) = find_child(&children, Rule::eval_body) {
        let body_children = children_of(&body_pair);

        // Extract dataset: [("input", "expected"), ...]
        if let Some(ds_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::eval_dataset)
        {
            // eval_example is nested inside eval_example_list (if present)
            // or directly in eval_dataset when there's a single example.
            // Flatten both levels to collect all eval_example pairs.
            let examples: Vec<Pair<Rule>> = ds_pair
                .clone()
                .into_inner()
                .flat_map(|c| {
                    if c.as_rule() == Rule::eval_example {
                        vec![c]
                    } else if c.as_rule() == Rule::eval_example_list {
                        c.into_inner()
                            .filter(|inner| inner.as_rule() == Rule::eval_example)
                            .collect()
                    } else {
                        vec![]
                    }
                })
                .collect();
            for ex_pair in examples {
                let strings: Vec<Pair<Rule>> = ex_pair
                    .clone()
                    .into_inner()
                    .filter(|c| c.as_rule() == Rule::STRING_LITERAL)
                    .collect();
                let input = if !strings.is_empty() {
                    unescape_string(strings[0].as_str())
                } else {
                    String::new()
                };
                let expected = if strings.len() >= 2 {
                    unescape_string(strings[1].as_str())
                } else {
                    String::new()
                };
                dataset.push((input, expected));
            }
        }

        // Extract metric: accuracy (or future metrics)
        if let Some(m_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::eval_metric)
        {
            let m_children = children_of(m_pair);
            metric =
                find_child_str(&m_children, Rule::IDENT).unwrap_or_else(|| "accuracy".to_string());
        }

        // Extract threshold: 0.8
        if let Some(t_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::eval_threshold)
        {
            let t_children = children_of(t_pair);
            threshold = find_child_str(&t_children, Rule::FLOAT_LITERAL)
                .and_then(|s| s.parse().ok())
                .unwrap_or(0.8);
        }
    }

    // №508: the dataset field is REQUIRED (the old grammar demanded it
    // positionally; in the free-order body the parser enforces it
    // loudly). The presence of the FIELD is what matters — an explicitly
    // EMPTY `dataset: []` stays the legal PASS-by-convention case (the
    // eval-harness contract pins total=0 → passed=true).
    let body_children: Vec<Pair<Rule>> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::eval_body)
        .flat_map(|c| children_of(c))
        .collect();
    if !body_children
        .iter()
        .any(|c| c.as_rule() == Rule::eval_dataset)
    {
        return Err(pair_error(
            &pair,
            "eval requires a 'dataset' field — a free-order eval body must still carry the dataset",
        ));
    }

    Ok(Declaration::Eval(EvalDecl {
        span,
        pattern_name,
        dataset,
        metric,
        threshold,
    }))
}

// ── Shadow (G6, №1120) ─────────────────────────────────────────────
// shadow_decl = { SHADOW_KW ~ "{" ~ shadow_body ~ "}" }
//
// The typed shadow source. The №508 free-order discipline applies to
// the body: the `source` field is REQUIRED (the grammar cannot express
// per-alternative multiplicity in a free-order body — the same
// parse_eval_decl posture), duplicates refuse loudly
// (guard_unique_field_groups), and the word is the grammar's own
// vocabulary (the unknown words cannot parse at all — the type IS the
// honesty, not a comment).
pub(super) fn parse_shadow_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);

    if let Some(body_pair) = find_child(&children, Rule::shadow_body) {
        guard_unique_field_groups(
            &children_of(&body_pair),
            &[("source", &[Rule::shadow_source_field])],
        )?;
    }

    let source_word = match find_child(&children, Rule::shadow_body) {
        Some(body) => {
            let body_children = children_of(&body);
            match find_child(&body_children, Rule::shadow_source_field) {
                Some(field) => {
                    let field_children = children_of(&field);
                    find_child_str(&field_children, Rule::shadow_source_literal)
                }
                None => None,
            }
        }
        None => None,
    };

    // The REQUIRED-field refusal — loud, at the parse (the RED/GREEN
    // pin: the typed source is the contract, its absence is not a
    // default, it is a refusal).
    let word = match source_word {
        Some(w) => w,
        None => {
            return Err(pair_error(
                &pair,
                "shadow requires a 'source' field — the typed shadow source (sim_env | battery | production) is the contract, not an option",
            ))
        }
    };

    // Fail-closed: the grammar restricts the words, but the mapping
    // never trusts the input — an unknown word is a loud refusal, never
    // a silent default.
    let source = crate::ast::ShadowSource::parse_word(&word).ok_or_else(|| {
        pair_error(
            &pair,
            &format!(
                "shadow: unknown source '{}' — the typed words are sim_env | battery | production",
                word
            ),
        )
    })?;

    Ok(Declaration::Shadow(ShadowDecl { span, source }))
}

// ── Gate block (№1126, plan RSI §4.1) ──────────────────────────────
// gate_decl = { GATE_KW ~ IDENT ~ "{" ~ gate_body ~ "}" }
//
// The №508 free-order body: duplicates refuse loudly
// (guard_unique_field_groups — every field exactly once); the
// REQUIRED-field duty splits by layer — the grammar cannot express
// «security must be present AND equal to audit_pass», so the parse
// accepts its absence and the SEMANTIC check refuses (the pin lives
// in semantic.rs, one shape for both lanes). Sub-blocks (promote
// shadow, budget) have their own duplicate guards.
pub(super) fn parse_gate_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    if let Some(body_pair) = find_child(&children, Rule::gate_body) {
        guard_unique_field_groups(
            &children_of(&body_pair),
            &[
                ("target", &[Rule::gate_target]),
                ("quality", &[Rule::gate_quality]),
                ("regression", &[Rule::gate_regression]),
                ("cost", &[Rule::gate_cost]),
                ("security", &[Rule::gate_security]),
                ("promote", &[Rule::gate_promote]),
                ("budget", &[Rule::gate_budget]),
            ],
        )?;
    }

    // ── target ── (named locals: the pest pairs borrow the walker's
    // temporaries — every extraction stays inside its own scope)
    let mut target = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_target) {
            let fc = children_of(&f);
            target = find_child_str(&fc, Rule::IDENT);
        }
    }

    // ── quality: metric op threshold (on heldout("path")?) ──
    let mut quality = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_quality) {
            let fc = children_of(&f);
            if let Some(expr) = find_child(&fc, Rule::gate_quality_expr) {
                let ec = children_of(&expr);
                let metric = find_child_str(&ec, Rule::IDENT).unwrap_or_default();
                let op = ec
                    .iter()
                    .find(|c| c.as_rule() == Rule::gate_quality_op)
                    .map(|c| c.as_str().to_string())
                    .unwrap_or_default();
                let threshold = find_child_str(&ec, Rule::FLOAT_LITERAL)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
                let mut heldout = None;
                if let Some(h) = find_child(&ec, Rule::gate_heldout_clause) {
                    let hc = children_of(&h);
                    heldout = find_child_str(&hc, Rule::STRING_LITERAL)
                        .map(|s| s.trim_matches('"').to_string());
                }
                quality = Some(crate::ast::GateQuality {
                    metric,
                    op,
                    threshold,
                    heldout,
                });
            }
        }
    }

    // ── regression: suite("path") max_drop: x ──
    let mut regression = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_regression) {
            let fc = children_of(&f);
            if let Some(expr) = find_child(&fc, Rule::gate_regression_expr) {
                let ec = children_of(&expr);
                let suite = find_child_str(&ec, Rule::STRING_LITERAL)
                    .map(|s| s.trim_matches('"').to_string())
                    .unwrap_or_default();
                let max_drop = ec
                    .iter()
                    .rfind(|c| c.as_rule() == Rule::FLOAT_LITERAL)
                    .and_then(|c| c.as_str().parse().ok())
                    .unwrap_or(0.0);
                regression = Some(crate::ast::GateRegression { suite, max_drop });
            }
        }
    }

    // ── cost: fn("label").field op bound ──
    let mut cost = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_cost) {
            let fc = children_of(&f);
            if let Some(expr) = find_child(&fc, Rule::gate_cost_expr) {
                let ec = children_of(&expr);
                let fn_name = find_child_str(&ec, Rule::IDENT).unwrap_or_default();
                let label = find_child_str(&ec, Rule::STRING_LITERAL)
                    .map(|s| s.trim_matches('"').to_string())
                    .unwrap_or_default();
                // The field IDENT rides AFTER the DOT_CHAR — take the
                // LAST IDENT child (the first is the fn name).
                let field = ec
                    .iter()
                    .rfind(|c| c.as_rule() == Rule::IDENT)
                    .map(|c| c.as_str().to_string())
                    .unwrap_or_default();
                let op = ec
                    .iter()
                    .find(|c| c.as_rule() == Rule::gate_cost_op)
                    .map(|c| c.as_str().to_string())
                    .unwrap_or_default();
                let bound = find_child_str(&ec, Rule::FLOAT_LITERAL)
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0.0);
                cost = Some(crate::ast::GateCost {
                    fn_name,
                    label,
                    field,
                    op,
                    bound,
                });
            }
        }
    }

    // ── security: the REQUIRED audit verdict (the semantic pin) ──
    let mut security = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_security) {
            let fc = children_of(&f);
            security = find_child_str(&fc, Rule::IDENT);
        }
    }

    // ── promote: shadow { requests, min_delta, approve, source } ──
    let mut promote = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_promote) {
            let fc = children_of(&f);
            if let Some(shadow) = find_child(&fc, Rule::gate_promote_shadow) {
                promote = Some(parse_gate_promote_shadow(&shadow)?);
            }
        }
    }

    // ── budget: { llm_calls, epochs, wall } ──
    let mut budget = None;
    if let Some(body) = find_child(&children, Rule::gate_body) {
        let bc = children_of(&body);
        if let Some(f) = find_child(&bc, Rule::gate_budget) {
            let fc = children_of(&f);
            if let Some(budget_pair) = find_child(&fc, Rule::gate_budget_body) {
                let inner = children_of(&budget_pair);
                // The №508 free-order discipline INSIDE the budget too.
                guard_unique_field_groups(
                    &inner,
                    &[
                        ("llm_calls", &[Rule::gate_budget_llm_calls]),
                        ("epochs", &[Rule::gate_budget_epochs]),
                        ("wall", &[Rule::gate_budget_wall]),
                    ],
                )?;
                let mut llm_calls = None;
                let mut epochs = None;
                let mut wall = None;
                for field in inner.iter() {
                    let fchildren = children_of(field);
                    match field.as_rule() {
                        Rule::gate_budget_llm_calls => {
                            llm_calls =
                                find_child_str(&fchildren, Rule::INT).and_then(|s| s.parse().ok());
                        }
                        Rule::gate_budget_epochs => {
                            epochs =
                                find_child_str(&fchildren, Rule::INT).and_then(|s| s.parse().ok());
                        }
                        Rule::gate_budget_wall => {
                            if let Some(wv) = find_child(&fchildren, Rule::gate_wall_value) {
                                wall = Some(wv.as_str().to_string());
                            }
                        }
                        _ => {}
                    }
                }
                budget = Some(crate::ast::GateBudget {
                    llm_calls,
                    epochs,
                    wall,
                });
            }
        }
    }

    Ok(Declaration::Gate(crate::ast::GateDecl {
        span,
        name,
        target,
        quality,
        regression,
        cost,
        security,
        promote,
        budget,
    }))
}

/// The promote block's shadow body (№1126) — the №508 free-order
/// discipline INSIDE: every field at most once, duplicates refuse
/// loudly (the same guard the top body rides).
fn parse_gate_promote_shadow(shadow: &Pair<Rule>) -> Result<crate::ast::GatePromote, ParseError> {
    let body = children_of(shadow);
    let mut promote = crate::ast::GatePromote {
        requests: None,
        min_delta: None,
        approve: None,
        source: None,
    };
    if let Some(b) = find_child(&body, Rule::gate_promote_body) {
        let inner = children_of(&b);
        guard_unique_field_groups(
            &inner,
            &[
                ("requests", &[Rule::gate_promote_requests]),
                ("min_delta", &[Rule::gate_promote_min_delta]),
                ("approve", &[Rule::gate_promote_approve]),
                ("source", &[Rule::gate_promote_source]),
            ],
        )?;
        for field in inner.iter() {
            let fc = children_of(field);
            match field.as_rule() {
                Rule::gate_promote_requests => {
                    promote.requests = find_child_str(&fc, Rule::INT).and_then(|s| s.parse().ok());
                }
                Rule::gate_promote_min_delta => {
                    promote.min_delta =
                        find_child_str(&fc, Rule::FLOAT_LITERAL).and_then(|s| s.parse().ok());
                }
                Rule::gate_promote_approve => {
                    promote.approve = find_child_str(&fc, Rule::IDENT);
                }
                Rule::gate_promote_source => {
                    if let Some(w) = find_child_str(&fc, Rule::shadow_source_literal) {
                        promote.source = crate::ast::ShadowSource::parse_word(&w);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(promote)
}

// ── Memorize (M4) ──────────────────────────────────────────────────

// ── Memorize (M4) ──────────────────────────────────────────────────

pub(super) fn parse_memorize_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: expression, ["with", "priority", "=", FLOAT_LITERAL]
    let value = find_child(&children, Rule::expression).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::expression in memorize_decl",
        )
    })?;
    let value = parse_expression(value)?;

    let priority = find_child(&children, Rule::FLOAT_LITERAL)
        .map(|f| f.as_str().parse().unwrap_or(0.5))
        .unwrap_or(0.5);

    Ok(Declaration::Memorize(MemorizeDecl {
        span,
        value,
        priority,
    }))
}

pub(super) fn parse_forget_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: expression, INT, "days"
    let query = find_child(&children, Rule::expression).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::expression in forget_decl",
        )
    })?;
    let query = parse_expression(query)?;

    let days = find_child(&children, Rule::INT)
        .map(|i| i.as_str().parse().unwrap_or(30))
        .unwrap_or(30);

    Ok(Declaration::Forget(ForgetDecl { span, query, days }))
}

// ── Learnable Pattern (M3) ────────────────────────────────────────────

// ── Learnable Pattern (M3) ────────────────────────────────────────────

pub(super) fn parse_learnable_pattern_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    // №1122 (issue #2334, ADR-0240 §2): the reification SSOT — the EXACT
    // source slice the pest rule matched (trailing whitespace trimmed).
    // ONE capture at the parse; both lanes copy this string verbatim
    // into their compiled records, so `pattern_source` is byte-identical
    // on TW and VM by construction and deterministic across calls.
    let decl_source = pair.as_span().as_str().trim_end().to_string();
    let children = children_of(&pair);
    // Children: IDENT, [params], ARROW, type_name, learnable_body
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let params = find_child(&children, Rule::params)
        .map(|p| parse_params(p))
        .unwrap_or_default();
    let return_type = find_child_str(&children, Rule::type_name).unwrap_or_default();
    // Наряд №324 (ADR-0154 §9): optional effect trail after the return type.
    let effects_ann = find_child(&children, Rule::effect_trail)
        .as_ref()
        .map(parse_effect_ann);

    // Extract prompt, context, model, max_tokens, cache, cache_ttl from learnable_body
    let mut prompt = String::new();
    let mut context: Option<ContextMode> = None;
    let mut model: Option<String> = None;
    let mut max_tokens: Option<u32> = None;
    let mut cache = false;
    let mut cache_ttl: u64 = 3600; // default 1 hour
    let mut cache_semantic = false;
    let mut cache_threshold = 0.92f64; // ADR-0135: deliberately high default
    let mut conversation: Option<String> = None;
    let mut context_strategy: ContextStrategy = ContextStrategy::None;
    let mut max_context_tokens: usize = 2000; // default 2000

    if let Some(body_pair) = find_child(&children, Rule::learnable_body) {
        let body_children = children_of(&body_pair);

        // Narjad №490: the field order is free — duplicates are loud.
        // The four context_* variants share one logical "context" slot;
        // prompt_line stays multi-cardinality (the grammar keeps
        // prompt_line* — first-wins is the pinned posture there).
        guard_unique_field_groups(
            &body_children,
            &[
                (
                    "context",
                    &[
                        Rule::context_recall_line,
                        Rule::context_auto_line,
                        Rule::context_none_line,
                        Rule::context_literal_line,
                    ],
                ),
                ("context_strategy", &[Rule::context_strategy_line]),
                ("conversation", &[Rule::conversation_line]),
                ("model", &[Rule::model_line]),
                ("max_tokens", &[Rule::max_tokens_line]),
                ("cache", &[Rule::cache_line]),
                ("cache_ttl", &[Rule::cache_ttl_line]),
                ("cache_semantic", &[Rule::cache_semantic_line]),
                ("cache_threshold", &[Rule::cache_threshold_line]),
                ("max_context_tokens", &[Rule::max_context_tokens_line]),
                ("distill_to", &[Rule::distill_to_line]),
                ("distill_after", &[Rule::distill_after_line]),
                ("fallback_if", &[Rule::fallback_if_line]),
                ("distill_min_accuracy", &[Rule::distill_min_accuracy_line]),
                ("distill_margin", &[Rule::distill_margin_line]),
            ],
        )?;

        // Extract prompt from prompt_line -> expression
        if let Some(pl_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::prompt_line)
        {
            let pl_children = children_of(pl_pair);
            if let Some(expr_pair) = pl_children.iter().find(|c| c.as_rule() == Rule::expression) {
                if let Expr::StringLit { value: s, .. } = parse_expression(expr_pair.clone())? {
                    prompt = s;
                }
            }
        }

        // Extract context: supports recall(...), auto, none, or string literal
        // NOTE: context_line uses _{ } (silent choice), so the inner rule appears
        // directly in body_children, NOT wrapped in a context_line node.
        let ctx_pair = body_children.iter().find(|c| {
            matches!(
                c.as_rule(),
                Rule::context_recall_line
                    | Rule::context_auto_line
                    | Rule::context_none_line
                    | Rule::context_literal_line
            )
        });
        if let Some(inner_pair) = ctx_pair {
            match inner_pair.as_rule() {
                Rule::context_recall_line => {
                    // context: recall(query_expr, limit=N)
                    let inner_children = children_of(inner_pair);
                    let exprs: Vec<Expr> = inner_children
                        .iter()
                        .filter(|c| c.as_rule() == Rule::expression)
                        .cloned()
                        .map(|p| parse_expression(p))
                        .collect::<Result<_, _>>()?;
                    if !exprs.is_empty() {
                        let limit = if exprs.len() >= 2 {
                            if let Expr::FloatLit { value: n, .. } = exprs[1].clone() {
                                Some(n as usize)
                            } else {
                                None
                            }
                        } else {
                            None
                        };
                        context = Some(ContextMode::Recall(exprs[0].clone(), limit));
                    }
                }
                Rule::context_auto_line => {
                    // context: auto → recall(first_param, limit=5)
                    context = Some(ContextMode::Auto);
                }
                Rule::context_none_line => {
                    // context: none → explicitly no context
                    context = Some(ContextMode::None);
                }
                Rule::context_literal_line => {
                    // context: "some string" or context: expr
                    let inner_children = children_of(inner_pair);
                    if let Some(expr_pair) = inner_children
                        .iter()
                        .find(|c| c.as_rule() == Rule::expression)
                    {
                        if let Expr::StringLit { value: s, .. } =
                            parse_expression(expr_pair.clone())?
                        {
                            context = Some(ContextMode::Literal(s));
                        }
                    }
                }
                _ => {}
            }
        }

        // Extract conversation: "current" or conversation: <expr> (ADR-0053)
        if let Some(conv_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::conversation_line)
        {
            let conv_children = children_of(conv_pair);
            if let Some(expr_pair) = conv_children
                .iter()
                .find(|c| c.as_rule() == Rule::expression)
            {
                if let Expr::StringLit { value: s, .. } = parse_expression(expr_pair.clone())? {
                    conversation = Some(s);
                }
            }
        }

        // Extract model: "haiku" (ADR-0048)
        if let Some(m_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::model_line)
        {
            let m_children = children_of(m_pair);
            if let Some(expr_pair) = m_children.iter().find(|c| c.as_rule() == Rule::expression) {
                if let Expr::StringLit { value: s, .. } = parse_expression(expr_pair.clone())? {
                    model = Some(s);
                }
            }
        }

        // Extract max_tokens: N
        if let Some(mt_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::max_tokens_line)
        {
            let mt_children = children_of(mt_pair);
            if let Some(expr_pair) = mt_children.iter().find(|c| c.as_rule() == Rule::expression) {
                if let Expr::FloatLit { value: n, .. } = parse_expression(expr_pair.clone())? {
                    max_tokens = Some(n as u32);
                }
            }
        }

        // Extract cache: true/false
        if let Some(c_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::cache_line)
        {
            let c_str = c_pair.as_str().trim();
            // cache_line = { "cache" ~ ":" ~ BOOL_LITERAL }
            // Extract the boolean value after the colon
            if let Some(colon_pos) = c_str.find(':') {
                let val_str = c_str[colon_pos + 1..].trim();
                cache = val_str == "true";
            }
        }

        // Extract cache_semantic: true/false (Наряд №273, ADR-0135)
        if let Some(sem_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::cache_semantic_line)
        {
            let sem_children = children_of(sem_pair);
            // cache_semantic_line = { "cache_semantic" ~ ":" ~ BOOL_LITERAL }
            let val_str = sem_children
                .iter()
                .filter(|c| c.as_rule() == Rule::BOOL_LITERAL)
                .map(|c| pair_str(c))
                .next()
                .unwrap_or_default();
            cache_semantic = val_str == "true";
        }

        // Extract cache_threshold: 0.92 (Наряд №273, ADR-0135)
        if let Some(thr_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::cache_threshold_line)
        {
            let thr_children = children_of(thr_pair);
            // cache_threshold_line = { "cache_threshold" ~ ":" ~ FLOAT_LITERAL }
            let val_str = thr_children
                .iter()
                .filter(|c| c.as_rule() == Rule::FLOAT_LITERAL)
                .map(|c| pair_str(c))
                .next()
                .unwrap_or_default();
            match val_str.parse::<f64>() {
                Ok(v) if v > 0.0 && v <= 1.0 => cache_threshold = v,
                Ok(v) => {
                    return Err(pair_error(
                        thr_pair,
                        &format!(
                            "cache_threshold must be in (0, 1], got {} — a wrong threshold either never hits or always hits",
                            v
                        ),
                    ))
                }
                Err(e) => {
                    return Err(pair_error(
                        thr_pair,
                        &format!("cache_threshold: cannot parse '{}' as a float: {}", val_str, e),
                    ))
                }
            }
        }

        // Extract cache_ttl: N.minutes
        if let Some(ttl_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::cache_ttl_line)
        {
            let ttl_children = children_of(ttl_pair);
            // cache_ttl_line = { "cache_ttl" ~ ":" ~ expression ~ "." ~ IDENT }
            let exprs: Vec<Expr> = ttl_children
                .iter()
                .filter(|c| c.as_rule() == Rule::expression)
                .cloned()
                .map(|p| parse_expression(p))
                .collect::<Result<_, _>>()?;
            let unit_ident = ttl_children
                .iter()
                .filter(|c| c.as_rule() == Rule::IDENT)
                .map(|c| pair_str(c))
                .next()
                .unwrap_or_default();
            if let Some(Expr::FloatLit { value: n, .. }) = exprs.first() {
                let n_val = *n as u64;
                cache_ttl = match unit_ident.as_str() {
                    "seconds" | "second" => n_val,
                    "minutes" | "minute" => n_val * 60,
                    "hours" | "hour" => n_val * 3600,
                    "days" | "day" => n_val * 86400,
                    _ => n_val * 60, // default to minutes
                };
            }
        }

        // Extract context_strategy: none | auto | compress (ADR-0055)
        if let Some(cs_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::context_strategy_line)
        {
            let cs_str = cs_pair.as_str().trim();
            // context_strategy_line = { "context_strategy" ~ ":" ~ context_strategy_value }
            if let Some(colon_pos) = cs_str.find(':') {
                let val_str = cs_str[colon_pos + 1..].trim();
                context_strategy = match val_str {
                    "auto" => ContextStrategy::Auto,
                    "compress" => ContextStrategy::Compress,
                    _ => ContextStrategy::None,
                };
            }
        }

        // Extract max_context_tokens: N (ADR-0055)
        if let Some(mct_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::max_context_tokens_line)
        {
            if let Some(int_val) = find_child_str(&children_of(mct_pair), Rule::INT) {
                max_context_tokens = int_val.parse().unwrap_or(2000);
            }
        }

        // Наряд №181 (ADR-0117): extract distill_to / distill_after / fallback_if.
        // reflex_field is a silent rule `_{ ... }`, so the inner rules
        // (distill_to_line, distill_after_line, fallback_if_line) appear
        // directly in body_children — same pattern as context_line.
        // The three fields can appear in any order (the grammar uses
        // `reflex_field*` not a fixed sequence).
        let mut distill_to: Option<String> = None;
        let mut distill_after: usize = 0;
        let mut fallback_if: Option<(crate::ast::CompareOp, f64)> = None;
        let mut distill_min_accuracy: Option<f64> = None;
        let mut distill_margin: Option<f64> = None;

        if let Some(dt_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::distill_to_line)
        {
            let dt_children = children_of(dt_pair);
            if let Some(name_val) = find_child_str(&dt_children, Rule::IDENT) {
                distill_to = Some(name_val);
            }
        }

        if let Some(da_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::distill_after_line)
        {
            if let Some(int_val) = find_child_str(&children_of(da_pair), Rule::INT) {
                distill_after = int_val.parse().unwrap_or(0);
            }
        }

        if let Some(dma_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::distill_min_accuracy_line)
        {
            // distill_min_accuracy_line = { "distill_min_accuracy" ~ COLON ~ FLOAT_LITERAL }
            if let Some(val) = children_of(dma_pair)
                .iter()
                .find(|c| c.as_rule() == Rule::FLOAT_LITERAL)
                .and_then(|c| c.as_str().parse::<f64>().ok())
            {
                distill_min_accuracy = Some(val);
            }
        }

        if let Some(dmg_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::distill_margin_line)
        {
            // distill_margin_line = { "distill_margin" ~ COLON ~ FLOAT_LITERAL }
            if let Some(val) = children_of(dmg_pair)
                .iter()
                .find(|c| c.as_rule() == Rule::FLOAT_LITERAL)
                .and_then(|c| c.as_str().parse::<f64>().ok())
            {
                distill_margin = Some(val);
            }
        }

        if let Some(fi_pair) = body_children
            .iter()
            .find(|c| c.as_rule() == Rule::fallback_if_line)
        {
            // fallback_if_line = { "fallback_if" ~ COLON ~ "confidence" ~ compare_op ~ FLOAT_LITERAL }
            // compare_op is atomic (@{ ... }), so it appears as a leaf pair
            // whose as_str() is the operator string. FLOAT_LITERAL is a
            // normal rule.
            let fi_children = children_of(fi_pair);
            let op_str = fi_children
                .iter()
                .find(|c| c.as_rule() == Rule::compare_op)
                .map(|c| c.as_str().to_string());
            let float_val = fi_children
                .iter()
                .find(|c| c.as_rule() == Rule::FLOAT_LITERAL)
                .and_then(|c| c.as_str().parse::<f64>().ok());
            if let (Some(op_str), Some(val)) = (op_str, float_val) {
                let op = match op_str.as_str() {
                    ">" => crate::ast::CompareOp::Gt,
                    "<" => crate::ast::CompareOp::Lt,
                    ">=" => crate::ast::CompareOp::Ge,
                    "<=" => crate::ast::CompareOp::Le,
                    "==" => crate::ast::CompareOp::Eq,
                    "!=" => crate::ast::CompareOp::Ne,
                    _ => crate::ast::CompareOp::Lt, // safe default for `confidence < N`
                };
                fallback_if = Some((op, val));
            }
        }
        // Build the DistillConfig only if distill_to is set (the other two
        // fields have sensible defaults: distill_after=0 → train on first
        // call; fallback_if=None → never fall back to LLM once distilled).
        // Note: distill_to is consumed by map; we extract the name via clone
        // to also pass it to LearnablePatternDecl.
        let distill_to_for_decl = distill_to.clone();
        let distill_config =
            distill_to.map(|reflex_name| crate::interpreter::types::DistillConfig {
                reflex_name,
                distill_after,
                fallback_if,
                // №456: the holdout-accuracy gate — explicit
                // `distill_min_accuracy` or the 0.85 default.
                min_accuracy: distill_min_accuracy.unwrap_or(0.85),
                // №485: the majority-baseline margin (the 0.05 default).
                margin: distill_margin.unwrap_or(0.05),
                mode: crate::interpreter::types::DistillMode::Teaching,
            });
        let _ = distill_config; // built but stored via the `distill` field at runtime

        Ok(Declaration::LearnablePattern(LearnablePatternDecl {
            span,
            name,
            params,
            return_type,
            prompt,
            context,
            context_strategy,
            max_context_tokens,
            model,
            max_tokens,
            cache,
            cache_ttl,
            cache_semantic,
            cache_threshold,
            conversation,
            distill_to: distill_to_for_decl,
            distill_after,
            fallback_if,
            distill_min_accuracy,
            distill_margin,
            effects: effects_ann,
            source: decl_source,
        }))
    } else {
        Ok(Declaration::LearnablePattern(LearnablePatternDecl {
            span,
            name,
            params,
            return_type,
            prompt,
            context,
            context_strategy,
            max_context_tokens,
            model,
            max_tokens,
            cache,
            cache_ttl,
            cache_semantic,
            cache_threshold,
            conversation,
            distill_to: None,
            distill_after: 0,
            fallback_if: None,
            distill_min_accuracy: None,
            distill_margin: None,
            effects: effects_ann,
            source: decl_source,
        }))
    }
}

// ── Pattern ──────────────────────────────────────────────────────────

// ── Pattern ──────────────────────────────────────────────────────────

pub(super) fn parse_pattern_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Children: IDENT, params, ARROW, type_name, pattern_body
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let params = find_child(&children, Rule::params)
        .map(|p| parse_params(p))
        .unwrap_or_default();
    let return_type = find_child_str(&children, Rule::type_name).unwrap_or_default();
    let body = find_child(&children, Rule::pattern_body)
        .map(|p| parse_pattern_body(p))
        .transpose()?
        .unwrap_or_default();
    Ok(Declaration::Pattern(PatternDecl {
        span,
        name,
        params,
        return_type,
        // Наряд №324 (ADR-0154 §9): optional effect trail after the return type.
        effects: find_child(&children, Rule::effect_trail)
            .as_ref()
            .map(parse_effect_ann),
        body,
    }))
}

// ── Flow ──────────────────────────────────────────────────────────────
// flow_decl = { "flow" ~ IDENT ~ "{" ~ flow_pipeline ~ branch_def* ~ "}" }
// flow_pipeline = { "input" ":" type_name "=" expression ~ flow_step* ~ ARROW ~ "output" }
// flow_step     = { ARROW ~ (checkpoint_call | step_ident) }
// checkpoint_call = { "checkpoint" ~ "(" ~ STRING_LITERAL ~ ")" }
// branch_def    = { step_ident ~ "{" ~ branch* ~ "}" }

pub(super) fn parse_flow_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();

    // children: IDENT, flow_pipeline, [branch_def, ...]
    let pipeline_pair = find_child(&children, Rule::flow_pipeline).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::flow_pipeline in flow_decl",
        )
    })?;
    let pipeline_children = children_of(&pipeline_pair);

    let mut input_type = String::new();
    let mut source: Option<Expr> = None;
    let mut pipeline_steps: Vec<String> = Vec::new();
    let mut checkpoints: HashMap<String, usize> = HashMap::new();

    // Walk pipeline children: type_name, expression, flow_step*, ARROW
    let mut i = 0;
    // First: type_name
    if i < pipeline_children.len() && pipeline_children[i].as_rule() == Rule::type_name {
        let tn_inner = children_of(&pipeline_children[i]);
        input_type = pair_str(&tn_inner[0]);
        i += 1;
    }
    // Second: expression (source)
    if i < pipeline_children.len() && pipeline_children[i].as_rule() == Rule::expression {
        source = Some(parse_expression(pipeline_children[i].clone())?);
        i += 1;
    }
    // Remaining: flow_step* then final ARROW -> output
    while i < pipeline_children.len() {
        if pipeline_children[i].as_rule() == Rule::flow_step {
            let step_children = children_of(&pipeline_children[i]);
            // flow_step = { ARROW ~ (checkpoint_call | step_ident) }
            for sc in &step_children {
                if sc.as_rule() == Rule::step_ident {
                    pipeline_steps.push(pair_str(sc));
                } else if sc.as_rule() == Rule::checkpoint_call {
                    // checkpoint("name") — maps to the PRECEDING step index
                    let full = sc.as_str(); // e.g., 'checkpoint("mid")'
                                            // Extract the checkpoint name between quotes
                    let cp_name = if let Some(s) = full.find('"') {
                        if let Some(e) = full.rfind('"') {
                            if e > s + 1 {
                                full[s + 1..e].to_string()
                            } else {
                                String::new()
                            }
                        } else {
                            String::new()
                        }
                    } else {
                        String::new()
                    };
                    // Checkpoint fires AFTER the last pipeline step added
                    let step_idx = if pipeline_steps.is_empty() {
                        0
                    } else {
                        pipeline_steps.len() - 1
                    };
                    checkpoints.insert(cp_name, step_idx);
                }
            }
            i += 1;
        } else if pipeline_children[i].as_rule() == Rule::ARROW {
            // Final ARROW before "output" — skip
            i += 1;
        } else {
            i += 1;
        }
    }

    // №967 (gh#1954, ADR-0154 §13.8 п.2 — form (а)): the optional §3
    // label_ann on the pipeline terminator — the CHECKABLE idiom claim
    // (`-> output<public, untrusted>`). Strictly additive grammar: the
    // pair exists only when the author wrote the annotation; the claim
    // itself is verified in the semantic walk (§12.2 — the declared set
    // must cover the computed edge; a weaker claim is the loud mismatch
    // error), never here.
    let output_ann = find_child(&pipeline_children, Rule::label_ann).map(|p| parse_label_ann(&p));

    // Parse branch_def blocks after the pipeline
    let mut branch_defs: Vec<(String, Vec<Branch>)> = Vec::new();
    for child in &children {
        if child.as_rule() == Rule::branch_def {
            let bd_children = children_of(child);
            let step_name = pair_str(&bd_children[0]); // step_ident
            let branches: Vec<Branch> = bd_children
                .iter()
                .filter(|c| c.as_rule() == Rule::branch)
                .map(|c| parse_branch(c.clone()))
                .collect::<Result<_, _>>()?;
            branch_defs.push((step_name, branches));
        }
    }

    Ok(Declaration::Flow(FlowDecl {
        span,
        name: name.clone(),
        input_type,
        source: source.unwrap_or_else(|| Expr::StringLit {
            value: String::new(),
            span: Span::unknown(),
        }),
        pipeline: pipeline_steps.clone(),
        branch_defs,
        checkpoints: checkpoints.clone(),
        output_ann,
    }))
}

pub(super) fn parse_branch(pair: Pair<Rule>) -> Result<Branch, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // branch = { IDENT ~ "(" ~ branch_condition ~ ")" ~ ARROW ~ step_ident }
    let label = pair_str(&children[0]);
    let cond_pair = find_child(&children, Rule::branch_condition).ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected Rule::branch_condition in branch",
        )
    })?;
    let target = pair_str(children.last().ok_or_else(|| {
        pair_error(
            &pair,
            "GRAMMAR INVARIANT: expected step_ident at end of branch",
        )
    })?);
    Ok(Branch {
        span,
        label,
        condition: parse_branch_condition(cond_pair)?,
        target,
    })
}

pub(super) fn parse_branch_condition(pair: Pair<Rule>) -> Result<BranchCondition, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // branch_condition = { IDENT ~ "." ~ IDENT ~ compare_op ~ expression }
    // Children: [IDENT(target), IDENT(field), compare_op, expression(threshold)]
    Ok(BranchCondition {
        span,
        target: Expr::Ident {
            name: pair_str(&children[0]),
            span: Span::unknown(),
        },
        field: pair_str(&children[1]),
        op: parse_compare_op(&children[2])?,
        threshold: parse_expression(children[3].clone())?,
    })
}

// ── Type Alias (Наряд №119) ─────────────────────────────────────

/// `type Token = Secret`
pub(super) fn parse_type_alias_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let alias = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let target = find_child_str(&children, Rule::type_name).unwrap_or_default();
    Declaration::TypeAlias(TypeAliasDecl {
        span,
        alias: alias.to_string(),
        target: target.to_string(),
    })
}

// ── Test Declaration (Наряд №120) ─────────────────────────────────

/// `test "name" { <statements> }`
pub(super) fn parse_test_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // Narjad №493, anchor 7: pass the raw STRING_LITERAL lexeme (with the
    // outer double quotes intact) — unescape_string is the single source
    // of truth for the quote-strip + escape handling, and the previous
    // `.trim_matches('"')` panicked on one-char literals (`"p"` → `p`
    // → slice out of bounds inside unescape_string).
    let name = find_child_str(&children, Rule::STRING_LITERAL)
        .map(|s| unescape_string(&s))
        .unwrap_or_default();
    let body: Vec<Statement> = children
        .iter()
        .filter(|c| c.as_rule() == Rule::statement)
        .filter_map(|s| parse_single_statement(s.clone()).ok())
        .collect();
    Declaration::Test(TestDecl { span, name, body })
}

// ── Expressions ─────────────────────────────────────────────────────

// ── Наряд №178: reflex declaration parser ──────────────────────────
// reflex Name { input: embedding(dim) layers: [dense(8, "relu")] labels: ["a"] seed: 42 }

pub(super) fn parse_reflex_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let children = children_of(&pair);
    // Note: children[0] is REFLEX_KW (atomic `@{ "reflex" }` — included in
    // into_inner() as a leaf pair). The IDENT (model name) is the child
    // whose rule is Rule::IDENT. Наряд №179b: previously this used
    // children[0] which silently registered every model with the literal
    // name "reflex" — that broke `reflex_train(ModelName, ...)` lookups
    // for any model whose source name wasn't "reflex".
    let name = find_child_str(&children, Rule::IDENT)
        .ok_or_else(|| pair_error(&pair, "reflex_decl: missing IDENT (model name)"))?;
    let mut input_dim = 0;
    let mut layers: Vec<crate::ast::ReflexLayerSpec> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut seed: u64 = 0;
    let mut has_seed = false;
    let mut has_input = false;

    for child in &children {
        match child.as_rule() {
            Rule::reflex_input => {
                let input_children = children_of(child);
                // input_children: ["embedding", "(", INT, ")"]
                // Find the INT
                for ic in input_children {
                    if ic.as_rule() == Rule::INT {
                        input_dim = ic.as_str().parse::<usize>().unwrap_or(0);
                        has_input = true;
                    }
                }
            }
            Rule::reflex_layers => {
                let layer_children = children_of(child);
                for lc in layer_children {
                    if lc.as_rule() == Rule::layer_spec {
                        let ls_children = children_of(&lc);
                        // ls_children[0] = IDENT (layer name)
                        // rest may contain layer_arg_list (non-silent rule)
                        let layer_name = pair_str(&ls_children[0]).to_string();
                        let mut args: Vec<String> = Vec::new();
                        for ls_child in &ls_children[1..] {
                            match ls_child.as_rule() {
                                Rule::layer_arg_list => {
                                    // Extract args from layer_arg_list
                                    let arg_children = children_of(ls_child);
                                    for ac in arg_children {
                                        if ac.as_rule() == Rule::layer_arg {
                                            let s = ac.as_str();
                                            // Remove quotes if string literal
                                            let s = s.trim_matches('"');
                                            args.push(s.to_string());
                                        }
                                    }
                                }
                                Rule::layer_arg => {
                                    let s = ls_child.as_str().trim_matches('"');
                                    args.push(s.to_string());
                                }
                                _ => {}
                            }
                        }
                        layers.push(crate::ast::ReflexLayerSpec {
                            name: layer_name,
                            args,
                        });
                    }
                }
            }
            Rule::reflex_labels => {
                let label_children = children_of(child);
                for lc in label_children {
                    if lc.as_rule() == Rule::STRING_LITERAL {
                        let s = lc.as_str();
                        // Remove surrounding quotes
                        let s = &s[1..s.len() - 1];
                        labels.push(s.to_string());
                    }
                }
            }
            Rule::reflex_seed => {
                let seed_children = children_of(child);
                for sc in seed_children {
                    if sc.as_rule() == Rule::INT {
                        seed = sc.as_str().parse::<u64>().unwrap_or(0);
                        has_seed = true;
                    }
                }
            }
            _ => {}
        }
    }

    if !has_input {
        return Err(pair_error(
            &pair,
            "reflex: 'input' field is required (e.g. input: embedding(128))",
        ));
    }

    if !has_seed {
        return Err(pair_error(
            &pair,
            "reflex: 'seed' field is required — deterministic weight init",
        ));
    }

    Ok(Declaration::Reflex(crate::ast::ReflexDecl {
        span: Span::from_pest(pair.as_span()),
        name,
        input_dim,
        layers,
        labels,
        seed,
    }))
}

// ── Наряд №183: reflex_seq declaration parser ───────────────────────
// reflex_seq Name { input: embedding(dim) seq_len: L layers: [attention(...)] seed: N }
//
// Mirrors parse_reflex_decl (Наряд №178) but for sequence models:
// - Adds `seq_len` field (reflex_seq_len grammar rule).
// - Does NOT carry `labels` (sequence models are forward-only in this
//   stage; training integration is the next naryad).
// - Layers must resolve against `SEQUENCE_LAYER_REGISTRY` at runtime;
//   the parser only checks field presence here, the registry check
//   happens at construction time (compile error if candle is off or
//   if a layer name only exists in `LAYER_REGISTRY`).

pub(super) fn parse_reflex_seq_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let children = children_of(&pair);
    // Note: children[0] is REFLEX_SEQ_KW (atomic `@{ "reflex_seq" }` —
    // included in into_inner() as a leaf pair). The IDENT (model name) is
    // found via find_child_str, same pattern as parse_reflex_decl.
    let name = find_child_str(&children, Rule::IDENT)
        .ok_or_else(|| pair_error(&pair, "reflex_seq_decl: missing IDENT (model name)"))?;
    let mut input_dim = 0;
    let mut seq_len = 0;
    let mut layers: Vec<crate::ast::ReflexLayerSpec> = Vec::new();
    let mut labels: Vec<String> = Vec::new();
    let mut seed: u64 = 0;
    let mut has_seed = false;
    let mut has_input = false;
    let mut has_seq_len = false;
    let mut has_labels = false;

    for child in &children {
        match child.as_rule() {
            Rule::reflex_input => {
                let input_children = children_of(child);
                for ic in input_children {
                    if ic.as_rule() == Rule::INT {
                        input_dim = ic.as_str().parse::<usize>().unwrap_or(0);
                        has_input = true;
                    }
                }
            }
            Rule::reflex_seq_len => {
                let len_children = children_of(child);
                for lc in len_children {
                    if lc.as_rule() == Rule::INT {
                        seq_len = lc.as_str().parse::<usize>().unwrap_or(0);
                        has_seq_len = true;
                    }
                }
            }
            Rule::reflex_layers => {
                let layer_children = children_of(child);
                for lc in layer_children {
                    if lc.as_rule() == Rule::layer_spec {
                        let ls_children = children_of(&lc);
                        let layer_name = pair_str(&ls_children[0]).to_string();
                        let mut args: Vec<String> = Vec::new();
                        for ls_child in &ls_children[1..] {
                            match ls_child.as_rule() {
                                Rule::layer_arg_list => {
                                    let arg_children = children_of(ls_child);
                                    for ac in arg_children {
                                        if ac.as_rule() == Rule::layer_arg {
                                            let s = ac.as_str().trim_matches('"');
                                            args.push(s.to_string());
                                        }
                                    }
                                }
                                Rule::layer_arg => {
                                    let s = ls_child.as_str().trim_matches('"');
                                    args.push(s.to_string());
                                }
                                _ => {}
                            }
                        }
                        layers.push(crate::ast::ReflexLayerSpec {
                            name: layer_name,
                            args,
                        });
                    }
                }
            }
            Rule::reflex_labels => {
                let label_children = children_of(child);
                for lc in label_children {
                    if lc.as_rule() == Rule::STRING_LITERAL {
                        let s = lc.as_str();
                        // Remove surrounding quotes (same pattern as parse_reflex_decl)
                        let s = &s[1..s.len() - 1];
                        labels.push(s.to_string());
                    }
                }
                has_labels = true;
            }
            Rule::reflex_seed => {
                let seed_children = children_of(child);
                for sc in seed_children {
                    if sc.as_rule() == Rule::INT {
                        seed = sc.as_str().parse::<u64>().unwrap_or(0);
                        has_seed = true;
                    }
                }
            }
            _ => {}
        }
    }

    if !has_input {
        return Err(pair_error(
            &pair,
            "reflex_seq: 'input' field is required (e.g. input: embedding(64))",
        ));
    }

    if !has_seq_len {
        return Err(pair_error(
            &pair,
            "reflex_seq: 'seq_len' field is required (e.g. seq_len: 16)",
        ));
    }

    if !has_seed {
        return Err(pair_error(
            &pair,
            "reflex_seq: 'seed' field is required — deterministic weight init",
        ));
    }

    // Наряд №185 / ADR-0117 §3: labels is REQUIRED for reflex_seq.
    // Symmetric to the same closed-set constraint that applies to plain
    // `reflex` when used as a distillation target. Free-form generation
    // (no labels, predict next token) is explicitly out of scope.
    if !has_labels || labels.is_empty() {
        return Err(pair_error(
            &pair,
            "reflex_seq: 'labels' field is required (closed-set classification per ADR-0117 §3). \
             Example: labels: [\"positive\", \"negative\"]. \
             Free-form generation is out of scope — use plain text patterns for that.",
        ));
    }

    Ok(Declaration::ReflexSeq(crate::ast::ReflexSeqDecl {
        span: Span::from_pest(pair.as_span()),
        name,
        input_dim,
        seq_len,
        layers,
        labels,
        seed,
    }))
}

// ── Наряд №193 (ADR-0120): reflex_gen — text generation ────────────

pub(super) fn parse_reflex_gen_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT)
        .ok_or_else(|| pair_error(&pair, "reflex_gen_decl: missing IDENT (model name)"))?;
    let mut input_dim = 0;
    let mut vocab_size = 0;
    let mut layers: Vec<crate::ast::ReflexLayerSpec> = Vec::new();
    let mut seed: u64 = 0;
    let mut has_seed = false;
    let mut has_input = false;
    let mut has_vocab = false;

    for child in &children {
        match child.as_rule() {
            Rule::reflex_input => {
                let input_children = children_of(child);
                for ic in input_children {
                    if ic.as_rule() == Rule::INT {
                        input_dim = ic.as_str().parse::<usize>().unwrap_or(0);
                        has_input = true;
                    }
                }
            }
            Rule::reflex_vocab_size => {
                let vocab_children = children_of(child);
                for vc in vocab_children {
                    if vc.as_rule() == Rule::INT {
                        vocab_size = vc.as_str().parse::<usize>().unwrap_or(0);
                        has_vocab = true;
                    }
                }
            }
            Rule::reflex_layers => {
                let layer_children = children_of(child);
                for lc in layer_children {
                    if lc.as_rule() == Rule::layer_spec {
                        let ls_children = children_of(&lc);
                        let layer_name = pair_str(&ls_children[0]).to_string();
                        let mut args: Vec<String> = Vec::new();
                        for ls_child in &ls_children[1..] {
                            match ls_child.as_rule() {
                                Rule::layer_arg_list => {
                                    let arg_children = children_of(ls_child);
                                    for ac in arg_children {
                                        if ac.as_rule() == Rule::layer_arg {
                                            let s = ac.as_str().trim_matches('"');
                                            args.push(s.to_string());
                                        }
                                    }
                                }
                                Rule::layer_arg => {
                                    let s = ls_child.as_str().trim_matches('"');
                                    args.push(s.to_string());
                                }
                                _ => {}
                            }
                        }
                        layers.push(crate::ast::ReflexLayerSpec {
                            name: layer_name,
                            args,
                        });
                    }
                }
            }
            Rule::reflex_seed => {
                let seed_children = children_of(child);
                for sc in seed_children {
                    if sc.as_rule() == Rule::INT {
                        seed = sc.as_str().parse::<u64>().unwrap_or(0);
                        has_seed = true;
                    }
                }
            }
            _ => {}
        }
    }

    if !has_input {
        return Err(pair_error(
            &pair,
            "reflex_gen: 'input' field is required (e.g. input: embedding(64))",
        ));
    }
    if !has_vocab {
        return Err(pair_error(
            &pair,
            "reflex_gen: 'vocab_size' field is required (e.g. vocab_size: 100)",
        ));
    }
    if !has_seed {
        return Err(pair_error(
            &pair,
            "reflex_gen: 'seed' field is required — deterministic weight init",
        ));
    }

    Ok(Declaration::ReflexGen(crate::ast::ReflexGenDecl {
        span: Span::from_pest(pair.as_span()),
        name,
        input_dim,
        vocab_size,
        layers,
        seed,
    }))
}

// ── Наряд №238 (Vision R4.1): vision declaration parser ────────────
// vision "poster" { model: "z-image-turbo" steps: 8 width: 1024
//                   height: 1024 seed: 42 policy: safe profile: fp16 }
//
// Mirrors parse_reflex_decl (Наряд №178) with three vision-specific
// strictness rules from the naryad:
// - duplicate field inside the block = loud parse error with position,
//   no silent overwrite (Block 1.1);
// - unknown field = loud error naming the field (captured by the
//   `vision_unknown_field` grammar rule; a known field with a wrong
//   value shape also lands here and gets its own message) (Block 1.3);
// - policy/profile values outside their enums = parse-stage error
//   (ADR-0124 SSOT: profile = fp16 | fp8 | gguf-q4; R4.1 policy = safe).
//   Semantic validation does NOT re-validate the enums (Block 1.3).
//
// Six fields are REQUIRED (loud error when missing) — no defaulting
// contract (reflex precedent: required input/seed). EXCEPTION — `policy`
// (Наряд №241 Block 3.1): ADR-0125 (SSOT, Accepted 2026-09-07, ДО R4.1)
// specifies "`vision { }` block without `policy:` — warning"; a missing
// policy parses as `None` (audit Warning VISION_POLICY_MISSING + manifest
// "policy": "unspecified"), while a PRESENT policy is still enum-checked
// loudly (R5 accepts only `safe`).

/// Parse a `u32` field value with a loud out-of-range error (no silent
/// `unwrap_or(0)` — that would corrupt the value, violating Block 2.4).
fn parse_vision_u32_field(pair: &Pair<Rule>, field: &str, raw: &str) -> Result<u32, ParseError> {
    raw.parse::<u32>().map_err(|_| {
        pair_error(
            pair,
            &format!(
                "vision: value {} is out of range for '{}' (expected u32)",
                raw, field
            ),
        )
    })
}

/// Same as [`parse_vision_u32_field`] for `u64` (the `seed` field).
fn parse_vision_u64_field(pair: &Pair<Rule>, field: &str, raw: &str) -> Result<u64, ParseError> {
    raw.parse::<u64>().map_err(|_| {
        pair_error(
            pair,
            &format!(
                "vision: value {} is out of range for '{}' (expected u64)",
                raw, field
            ),
        )
    })
}

pub(super) fn parse_vision_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let children = children_of(&pair);
    // children[0] is VISION_KW (atomic leaf). The name is the first
    // STRING_LITERAL child — a STRING per plan-pillar §3
    // (`vision "poster" { … }`), unlike `reflex` (IDENT name).
    let name = find_child_str(&children, Rule::STRING_LITERAL)
        .ok_or_else(|| pair_error(&pair, "vision_decl: missing STRING (declaration name)"))?
        .trim_matches('"')
        .to_string();

    let mut model: Option<String> = None;
    let mut steps: Option<u32> = None;
    let mut width: Option<u32> = None;
    let mut height: Option<u32> = None;
    let mut seed: Option<u64> = None;
    let mut policy: Option<crate::ast::VisionPolicy> = None;
    let mut profile: Option<crate::ast::VisionProfile> = None;

    for child in &children {
        match child.as_rule() {
            Rule::vision_model => {
                if model.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'model' — each field may appear only once",
                    ));
                }
                let raw =
                    find_child_str(&children_of(child), Rule::STRING_LITERAL).ok_or_else(|| {
                        pair_error(child, "vision: field 'model' requires a string value")
                    })?;
                model = Some(raw.trim_matches('"').to_string());
            }
            Rule::vision_steps => {
                if steps.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'steps' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::INT).ok_or_else(|| {
                    pair_error(child, "vision: field 'steps' requires an integer value")
                })?;
                steps = Some(parse_vision_u32_field(child, "steps", &raw)?);
            }
            Rule::vision_width => {
                if width.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'width' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::INT).ok_or_else(|| {
                    pair_error(child, "vision: field 'width' requires an integer value")
                })?;
                width = Some(parse_vision_u32_field(child, "width", &raw)?);
            }
            Rule::vision_height => {
                if height.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'height' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::INT).ok_or_else(|| {
                    pair_error(child, "vision: field 'height' requires an integer value")
                })?;
                height = Some(parse_vision_u32_field(child, "height", &raw)?);
            }
            Rule::vision_seed => {
                if seed.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'seed' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::INT).ok_or_else(|| {
                    pair_error(child, "vision: field 'seed' requires an integer value")
                })?;
                seed = Some(parse_vision_u64_field(child, "seed", &raw)?);
            }
            Rule::vision_policy => {
                if policy.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'policy' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::vision_ident_val).ok_or_else(
                    || pair_error(child, "vision: field 'policy' requires an identifier value"),
                )?;
                policy = Some(match raw.as_str() {
                    "safe" => crate::ast::VisionPolicy::Safe,
                    other => {
                        return Err(pair_error(
                            child,
                            &format!(
                                "vision: unknown policy '{}' (R4.1 accepts only: safe)",
                                other
                            ),
                        ))
                    }
                });
            }
            Rule::vision_profile => {
                if profile.is_some() {
                    return Err(pair_error(
                        child,
                        "vision: duplicate field 'profile' — each field may appear only once",
                    ));
                }
                let raw = find_child_str(&children_of(child), Rule::vision_ident_val).ok_or_else(
                    || {
                        pair_error(
                            child,
                            "vision: field 'profile' requires an identifier value",
                        )
                    },
                )?;
                profile = Some(match raw.as_str() {
                    "fp16" => crate::ast::VisionProfile::Fp16,
                    "fp8" => crate::ast::VisionProfile::Fp8,
                    "gguf-q4" => crate::ast::VisionProfile::GgufQ4,
                    other => {
                        return Err(pair_error(
                            child,
                            &format!(
                            "vision: unknown profile '{}' (ADR-0124 accepts: fp16 | fp8 | gguf-q4)",
                            other
                        ),
                        ))
                    }
                });
            }
            Rule::vision_unknown_field => {
                // The grammar captures any `ident: value` shape that did not
                // match a known field. Two cases, both loud with position:
                // - known field name with a wrong value shape
                // - truly unknown field
                let field_pair = children_of(child)
                    .into_iter()
                    .find(|c| c.as_rule() == Rule::IDENT)
                    .ok_or_else(|| pair_error(child, "vision: malformed field"))?;
                let field_name = field_pair.as_str();
                const KNOWN_FIELDS: &[&str] = &[
                    "model", "steps", "width", "height", "seed", "policy", "profile",
                ];
                if KNOWN_FIELDS.contains(&field_name) {
                    return Err(pair_error(
                        &field_pair,
                        &format!(
                            "vision: field '{}' has a value of the wrong shape for its type",
                            field_name
                        ),
                    ));
                }
                return Err(pair_error(
                    &field_pair,
                    &format!(
                        "vision: unknown field '{}' (known fields: model, steps, width, height, seed, policy, profile)",
                        field_name
                    ),
                ));
            }
            _ => {}
        }
    }

    // Required fields — loud errors, no silent defaults (reflex
    // precedent: required input/seed). `policy` is the deliberate
    // exception (Наряд №241 Block 3.1, ADR-0125 SSOT): missing = None →
    // audit Warning VISION_POLICY_MISSING; present = enum-checked above.
    let model = model.ok_or_else(|| pair_error(&pair, "vision: 'model' field is required"))?;
    let steps = steps.ok_or_else(|| pair_error(&pair, "vision: 'steps' field is required"))?;
    let width = width.ok_or_else(|| pair_error(&pair, "vision: 'width' field is required"))?;
    let height = height.ok_or_else(|| pair_error(&pair, "vision: 'height' field is required"))?;
    let seed = seed.ok_or_else(|| {
        pair_error(
            &pair,
            "vision: 'seed' field is required — deterministic generation",
        )
    })?;
    let profile =
        profile.ok_or_else(|| pair_error(&pair, "vision: 'profile' field is required"))?;

    Ok(Declaration::Vision(crate::ast::VisionDecl {
        span: Span::from_pest(pair.as_span()),
        name,
        model,
        steps,
        width,
        height,
        seed,
        policy,
        profile,
    }))
}

// ── Compatibility profile (Наряд №325, ADR-0161) ────────────────────────

/// `profile legacy { egress: permissive_with_audit }` — parse the
/// program-level compatibility profile (shape-only grammar; option
/// words validated by semantic / profile.rs).
/// Наряд №332 (ADR-0164): `origin name { field: value, ... }`.
pub(super) fn parse_origin_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let mut fields: Vec<(String, String)> = Vec::new();
    for c in children
        .iter()
        .filter(|c| c.as_rule() == Rule::origin_field)
    {
        let oc = children_of(c);
        // origin_field = { IDENT ~ COLON ~ (STRING_LITERAL | IDENT) }:
        // first IDENT is the KEY, the following STRING/IDENT is the VALUE
        // (same shape as profile_option).
        let mut parts = oc
            .iter()
            .filter(|p| matches!(p.as_rule(), Rule::IDENT | Rule::STRING_LITERAL));
        let key = parts
            .next()
            .map(|k| k.as_str().to_string())
            .unwrap_or_default();
        let value = parts
            .next()
            .map(|v| {
                let raw = v.as_str().to_string();
                if v.as_rule() == Rule::STRING_LITERAL {
                    raw.trim_matches('"').to_string()
                } else {
                    raw
                }
            })
            .unwrap_or_default();
        fields.push((key, value));
    }
    Declaration::Origin(OriginDecl { span, name, fields })
}

// ── №1032 (ZG-1, gh#2137): the user-label vocabulary + the matrix ──────

/// №1032: parse `label exact_geo` — one user-declared confidentiality
/// label. The grammar guarantees the shape (LABEL_KW ~ IDENT); the name
/// is validated by the semantic layer (a duplicate declaration and a
/// reserved word are loud refusals there).
pub(super) fn parse_label_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    Declaration::Label(LabelDecl { span, name })
}

/// №1032: parse the `policy { ... }` block — the per-sink clearance
/// matrix. Each row: `sink <name> [requires C] [allows L(mod)?, ...]
/// [denies L, ...] [unless grant(G)];` — the grammar guarantees at
/// least ONE action per row; the semantic layer validates the words.
pub(super) fn parse_policy_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let mut rules: Vec<PolicyRule> = Vec::new();
    for rc in children.iter().filter(|c| c.as_rule() == Rule::policy_rule) {
        let rspan = Span::from_pest(rc.as_span());
        let rchildren = children_of(rc);
        let mut parts = rchildren.iter();
        // The first IDENT is the sink name (policy_rule = POLICY_SINK_KW ~ IDENT ~ ...).
        let sink = parts
            .find(|p| p.as_rule() == Rule::IDENT)
            .map(|p| p.as_str().to_string())
            .unwrap_or_default();
        let mut requires: Option<String> = None;
        let mut allows: Vec<(String, Option<String>)> = Vec::new();
        let mut denies: Vec<String> = Vec::new();
        let mut unless_grant: Option<String> = None;
        for part in rchildren.iter() {
            match part.as_rule() {
                Rule::policy_requires => {
                    let pc = children_of(part);
                    requires = pc
                        .iter()
                        .find(|p| p.as_rule() == Rule::IDENT)
                        .map(|p| p.as_str().to_string());
                }
                Rule::policy_allows | Rule::policy_denies => {
                    let is_allows = part.as_rule() == Rule::policy_allows;
                    for item in children_of(part)
                        .iter()
                        .filter(|p| p.as_rule() == Rule::policy_label_item)
                    {
                        let ic = children_of(item);
                        let name = ic
                            .iter()
                            .find(|p| p.as_rule() == Rule::IDENT)
                            .map(|p| p.as_str().to_string())
                            .unwrap_or_default();
                        // The optional `(mod)` — the required transform.
                        let modifier = ic
                            .iter()
                            .find(|p| p.as_rule() == Rule::policy_label_mod)
                            .and_then(|m| {
                                children_of(m)
                                    .iter()
                                    .find(|p| p.as_rule() == Rule::IDENT)
                                    .map(|p| p.as_str().to_string())
                            });
                        if is_allows {
                            allows.push((name, modifier));
                        } else {
                            denies.push(name);
                        }
                    }
                }
                Rule::policy_unless => {
                    let pc = children_of(part);
                    unless_grant = pc
                        .iter()
                        .find(|p| p.as_rule() == Rule::IDENT)
                        .map(|p| p.as_str().to_string());
                }
                _ => {}
            }
        }
        rules.push(PolicyRule {
            span: rspan,
            sink,
            requires,
            allows,
            denies,
            unless_grant,
        });
    }
    Declaration::Policy(PolicyDecl { span, rules })
}

/// №801 (gh#1548): parse the MCP policy declaration —
/// `mcp_policy { tool "upstream.name" source "private"; ... }`.
/// The kind word comes through the silent `policy_kind` rule (the
/// matched text IS the class); the labels stay STRINGS here — the
/// Label-annotation validation lives in the semantic check (the
/// unknown-word refusal carries the line span there).
pub(super) fn parse_mcp_policy_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let mut entries: Vec<crate::ast::McpPolicyEntry> = Vec::new();
    for c in children_of(&pair) {
        if c.as_rule() != Rule::policy_entry {
            continue;
        }
        let entry_span = Span::from_pest(c.as_span());
        let ec = children_of(&c);
        let mut words: Vec<String> = Vec::new();
        let mut kind_word = String::new();
        for part in &ec {
            match part.as_rule() {
                Rule::STRING_LITERAL => words.push(pair_str(part).trim_matches('"').to_string()),
                Rule::policy_kind => kind_word = part.as_str().to_string(),
                _ => {}
            }
        }
        if words.len() != 2 || kind_word.is_empty() {
            return Err(pair_error(
                &c,
                &format!(
                    "mcp_policy entry must be `tool \"upstream.name\" source|sink \"<label>\";` (got {} string part(s), kind {:?})",
                    words.len(),
                    kind_word
                ),
            ));
        }
        let kind = match kind_word.as_str() {
            "source" => crate::ast::McpPolicyKind::Source,
            "sink" => crate::ast::McpPolicyKind::Sink,
            other => {
                return Err(pair_error(
                    &c,
                    &format!(
                        "mcp_policy entry kind must be `source` or `sink`, got `{}`",
                        other
                    ),
                ));
            }
        };
        entries.push(crate::ast::McpPolicyEntry {
            span: entry_span,
            tool: words[0].clone(),
            kind,
            label: words[1].clone(),
        });
    }
    Ok(Declaration::McpPolicy(crate::ast::McpPolicyDecl {
        span,
        entries,
    }))
}

pub(super) fn parse_profile_decl(pair: Pair<Rule>) -> Declaration {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    let name = find_child_str(&children, Rule::IDENT).unwrap_or_default();
    let mut options: Vec<(String, String)> = Vec::new();
    for c in children
        .iter()
        .filter(|c| c.as_rule() == Rule::profile_option)
    {
        let oc = children_of(c);
        // profile_option = { IDENT ~ COLON ~ (STRING_LITERAL | IDENT) }:
        // the first IDENT is the KEY, the following STRING/IDENT is the
        // VALUE (find_child_str would return the key twice).
        let words: Vec<String> = oc
            .iter()
            .filter(|c| c.as_rule() == Rule::STRING_LITERAL || c.as_rule() == Rule::IDENT)
            .map(pair_str)
            .collect();
        if words.len() >= 2 {
            options.push((words[0].clone(), words[1].trim_matches('"').to_string()));
        }
    }
    Declaration::Profile(crate::ast::ProfileDecl {
        span,
        name,
        options,
    })
}

// ── №947 (ADR-0223, W3 §13.12): the spec declaration ────────────────

/// `spec Name { pattern: ..., prompt: "...", distill_after: N,
/// fallback_if: confidence > 0.7, min_accuracy: 0.85, margin: 0.05 }`
/// (ADR-0223 §2.1). The field set is fixed, the order is free, each field
/// at most once (the №490 form): a repeated field is a loud parse error
/// naming the field — never a silent last-wins. Every field optional —
/// the `AttestSpecInput` `Option`s 1:1 (the hash-SSOT record; the
/// canonization does not move, ADR-0223 §2.5).
pub(super) fn parse_spec_decl(pair: Pair<Rule>) -> Result<Declaration, ParseError> {
    let span = Span::from_pest(pair.as_span());
    let children = children_of(&pair);
    // children[0] is SPEC_KW (atomic `@{ "spec" }` — included in
    // into_inner() as a leaf pair, the REFLEX_KW note verbatim); the
    // IDENT (spec name) is the child whose rule is Rule::IDENT.
    let name = find_child_str(&children, Rule::IDENT)
        .ok_or_else(|| pair_error(&pair, "spec_decl: missing IDENT (spec name)"))?;
    let mut pattern_name: Option<String> = None;
    let mut prompt: Option<String> = None;
    let mut distill_after: Option<usize> = None;
    let mut fallback_if: Option<(String, CompareOp, f64)> = None;
    let mut min_accuracy: Option<f64> = None;
    let mut margin: Option<f64> = None;
    for child in &children {
        match child.as_rule() {
            Rule::spec_pattern_line => {
                if pattern_name.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'pattern' — each field may appear at most once (the №490 form)",
                    ));
                }
                pattern_name = Some(find_child_str(&children_of(child), Rule::IDENT).ok_or_else(
                    || {
                        pair_error(
                            child,
                            "spec: field 'pattern' needs an IDENT (the learnable pattern name)",
                        )
                    },
                )?);
            }
            Rule::spec_prompt_line => {
                if prompt.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'prompt' — each field may appear at most once (the №490 form)",
                    ));
                }
                prompt = Some(
                    find_child_str(&children_of(child), Rule::STRING_LITERAL)
                        .ok_or_else(|| {
                            pair_error(child, "spec: field 'prompt' needs a STRING literal")
                        })?
                        .trim_matches('"')
                        .to_string(),
                );
            }
            Rule::spec_distill_after_line => {
                if distill_after.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'distill_after' — each field may appear at most once (the №490 form)",
                    ));
                }
                let int_str = find_child_str(&children_of(child), Rule::INT)
                    .ok_or_else(|| pair_error(child, "spec: field 'distill_after' needs an INT"))?;
                distill_after = Some(int_str.parse::<usize>().map_err(|_| {
                    pair_error(
                        child,
                        "spec: field 'distill_after' is out of range for usize — refusing loudly (ADR-0223 §2.2 guard 5)",
                    )
                })?);
            }
            Rule::spec_fallback_if_line => {
                if fallback_if.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'fallback_if' — each field may appear at most once (the №490 form)",
                    ));
                }
                let fc = children_of(child);
                let metric = find_child_str(&fc, Rule::IDENT).ok_or_else(|| {
                    pair_error(
                        child,
                        "spec: field 'fallback_if' needs an IDENT (the metric)",
                    )
                })?;
                let op = fc
                    .iter()
                    .find(|c| c.as_rule() == Rule::compare_op)
                    .ok_or_else(|| {
                        pair_error(child, "spec: field 'fallback_if' needs a compare operator")
                    })
                    .and_then(parse_compare_op)?;
                let value_str = find_child_str(&fc, Rule::FLOAT_LITERAL).ok_or_else(|| {
                    pair_error(child, "spec: field 'fallback_if' needs a FLOAT threshold")
                })?;
                let value = value_str.parse::<f64>().map_err(|_| {
                    pair_error(
                        child,
                        "spec: field 'fallback_if' threshold is not a finite FLOAT — refusing loudly (ADR-0223 §2.2 guard 4)",
                    )
                })?;
                if !value.is_finite() {
                    return Err(pair_error(
                        child,
                        "spec: field 'fallback_if' threshold is not finite (NaN/inf) — refusing loudly (ADR-0223 §2.2 guard 4)",
                    ));
                }
                // The metric IDENT rides to the semantic check, which
                // pins it to `confidence` (ADR-0223 §2.2 guard 3 — the
                // AttestSpecInput machine truth); the parser keeps it.
                fallback_if = Some((metric, op, value));
            }
            Rule::spec_min_accuracy_line => {
                if min_accuracy.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'min_accuracy' — each field may appear at most once (the №490 form)",
                    ));
                }
                let v = find_child_str(&children_of(child), Rule::FLOAT_LITERAL)
                    .ok_or_else(|| {
                        pair_error(child, "spec: field 'min_accuracy' needs a FLOAT")
                    })?
                    .parse::<f64>()
                    .map_err(|_| {
                        pair_error(
                            child,
                            "spec: field 'min_accuracy' is not a finite FLOAT — refusing loudly (ADR-0223 §2.2 guard 4)",
                        )
                    })?;
                if !v.is_finite() {
                    return Err(pair_error(
                        child,
                        "spec: field 'min_accuracy' is not finite (NaN/inf) — refusing loudly (ADR-0223 §2.2 guard 4)",
                    ));
                }
                min_accuracy = Some(v);
            }
            Rule::spec_margin_line => {
                if margin.is_some() {
                    return Err(pair_error(
                        child,
                        "spec: duplicate field 'margin' — each field may appear at most once (the №490 form)",
                    ));
                }
                let v = find_child_str(&children_of(child), Rule::FLOAT_LITERAL)
                    .ok_or_else(|| pair_error(child, "spec: field 'margin' needs a FLOAT"))?
                    .parse::<f64>()
                    .map_err(|_| {
                        pair_error(
                            child,
                            "spec: field 'margin' is not a finite FLOAT — refusing loudly (ADR-0223 §2.2 guard 4)",
                        )
                    })?;
                if !v.is_finite() {
                    return Err(pair_error(
                        child,
                        "spec: field 'margin' is not finite (NaN/inf) — refusing loudly (ADR-0223 §2.2 guard 4)",
                    ));
                }
                margin = Some(v);
            }
            _ => {}
        }
    }
    Ok(Declaration::Spec(crate::ast::SpecDecl {
        span,
        name,
        pattern_name,
        prompt,
        distill_after,
        fallback_if,
        min_accuracy,
        margin,
    }))
}
