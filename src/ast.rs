// ── AST types for METALOGOS ────────────────────────────────────────

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fmt;

use crate::interpreter::Value;

/// Source span: line/column position in the source code.
/// Lines are 1-indexed, columns are 0-indexed (matches pest parser convention).
/// Populated from `pest::Span` during parsing via `Span::from_pest()`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    /// 1-indexed start line.
    pub start_line: u32,
    /// 0-indexed start column.
    pub start_col: u32,
    /// 1-indexed end line.
    pub end_line: u32,
    /// 0-indexed end column.
    pub end_col: u32,
}

impl Span {
    pub fn new(start_line: u32, start_col: u32, end_line: u32, end_col: u32) -> Self {
        Self {
            start_line,
            start_col,
            end_line,
            end_col,
        }
    }

    /// Zero-span placeholder for programmatic constructions (tests, server-generated code).
    pub fn unknown() -> Self {
        Self {
            start_line: 0,
            start_col: 0,
            end_line: 0,
            end_col: 0,
        }
    }

    /// Convert a `pest::Span` into an `ast::Span`.
    /// pest uses 1-indexed lines and 0-indexed columns — same convention.
    pub fn from_pest(span: pest::Span) -> Self {
        Self {
            start_line: span.start_pos().line_col().0 as u32,
            start_col: span.start_pos().line_col().1 as u32,
            end_line: span.end_pos().line_col().0 as u32,
            end_col: span.end_pos().line_col().1 as u32,
        }
    }
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.start_line == self.end_line {
            // Single-line span: show compact "line:col" format.
            write!(f, "{}:{}", self.start_line, self.start_col)
        } else {
            // Multi-line span: show full range.
            write!(
                f,
                "{}:{}-{}:{}",
                self.start_line, self.start_col, self.end_line, self.end_col
            )
        }
    }
}

/// Top-level declaration in a .mlog program.
#[derive(Debug, Clone)]
pub enum Declaration {
    /// `mlogserver { port: 8080, middleware: [...], route ... }` (Phase 6.1)
    MlogServer(MlogServerDecl),
    /// `template Name(params) -> Html { <html>...</html> }` (Phase 6.2)
    Template(TemplateDecl),
    /// `db { url: ..., pool_size: 10 }` (Phase 6.3)
    Db(DbDecl),
    /// `schema name { table T { col: Type modifiers... } ... }` (Problem C)
    Schema(SchemaDecl),
    /// `skill_index osp { tier 1 always [...], tier 2 when_matches [...], budget: 25000 tokens, truncation: whole_skill_only }` (Problem A)
    SkillIndex(SkillIndexDecl),
    /// `memory { persist: "./data/memory.db" }` (Phase 7.6)
    Memory(MemoryDecl),
    /// `import std/string as str` or `import ./my_utils`
    Import(ImportDecl),
    /// `entity TypeName { field: Type = default, ... }`
    EntityType(EntityTypeDecl),
    /// `entity name: TypeName = { field: value, ... }`
    EntityRecord(EntityRecordDecl),
    /// `entity greeting: String = "Hello"` (M1 simple)
    EntitySimple(EntitySimpleDecl),
    /// `rule If(...) then ... with priority=N`
    Rule(RuleDecl),
    /// `memorize "fact" with priority=0.9`
    Memorize(MemorizeDecl),
    /// `forget "query" after 30.days`
    Forget(ForgetDecl),
    /// `fluid x = Float[42.0][0.9] or String["answer"][0.1]`
    Fluid(FluidDecl),
    /// `adapt PatternName add_example("input", "output")`
    Adapt(AdaptDecl),
    /// `relate "from" to "to" as "relation"`
    Relate(RelateDecl),
    /// `sandbox name { allowed: [...], forbidden: [...], timeout: N }`
    Sandbox(SandboxDecl),
    /// `hook before_pattern { <statements> }` or `hook after_pattern { <statements> }` (ADR-0045)
    Hook(HookDecl),
    /// `on_deny(<sink-class|*>) { <statements> }` — the deny-event handler (Наряд №392)
    OnDeny(OnDenyDecl),
    /// `mutate PatternName { add_example(...) rollback_if: accuracy op threshold }`
    Mutate(MutateDecl),
    /// `eval PatternName { dataset: [("input", "expected"), ...] metric: accuracy threshold: 0.8 }`
    /// (ADR-0050: eval harness)
    Eval(EvalDecl),
    /// `shadow { source: sim_env | battery | production }` (№1120, G6:
    /// the typed shadow source — honesty in the type)
    Shadow(ShadowDecl),
    /// `gate Name { target, quality, regression, cost, security,
    /// promote, budget }` (№1126, plan RSI §4.1 — the improvement
    /// contract)
    Gate(GateDecl),
    /// `test "name" { <statements> }` (Наряд №120)
    /// Isolated test block: runs statements, catches assert_* failures.
    Test(TestDecl),
    /// `pattern Name(params) -> Type { body }`
    Pattern(PatternDecl),
    /// `learnable pattern Name(params) -> Type { prompt: "..." }`
    LearnablePattern(LearnablePatternDecl),
    /// `flow Name { input: Type = expr -> steps -> output }`
    Flow(FlowDecl),
    /// `conversation { ttl: 1800  max_messages: 50  compress_after: 20 }` (ADR-0053)
    Conversation(ConversationDecl),
    /// `tool Name { method(params) -> Type { body } ... }` (ADR-0054)
    /// Groups related operations under a namespace.
    /// tool.method(args) resolves via QualifiedCall.
    Tool(ToolDecl),
    /// `llm { providers: [...], default_model: "...", failover: auto, circuit_breaker: 3, timeout: 30 }`
    /// (Наряд №4: Smart LLM Routing)
    LlmConfig(LlmConfigDecl),
    /// `context_budget { pattern: "name", limit: 4096 }` (sqz-inspired P3)
    ContextBudget(ContextBudgetDecl),
    /// `type Token = Secret` (Наряд №119: type aliases)
    TypeAlias(TypeAliasDecl),
    /// `reflex Name { input: embedding(dim) layers: [...] labels: [...] seed: N }`
    /// (Наряд №178: Reflex pillar, ADR-0114)
    Reflex(ReflexDecl),
    /// `reflex_seq Name { input: embedding(dim) seq_len: L layers: [attention(...)] seed: N }`
    /// (Наряд №183: sequence-model extension, ADR-0119 — separate from
    /// `reflex` classification path; layers must resolve to
    /// `SEQUENCE_LAYER_REGISTRY`, mixing with Dense is a compile error.)
    ReflexSeq(ReflexSeqDecl),
    /// Наряд №193 (ADR-0120): text generation model.
    ReflexGen(ReflexGenDecl),
    /// `vision "name" { model: "..." steps: N width: N height: N seed: N policy: safe profile: fp16 }`
    /// (Наряд №238, Vision R4.1; ADR-0122/ADR-0124). Image-generation
    /// declaration — grammar mirrors `reflex { }`, name is a STRING
    /// (plan-pillar §3 example). Dispatch is R4.2 (наряд №238 §0: builtins
    /// untouched in R4.1); semantic validation (model SSOT, numeric
    /// contracts) lives in `src/semantic.rs`.
    Vision(VisionDecl),
    /// `profile legacy { egress: permissive_with_audit }` (Наряд №325,
    /// ADR-0161): a program-level compatibility profile. Under `legacy`
    /// the №325 `SINK_CLEARANCE` gate runs in advisory mode — every
    /// violation becomes an audit event instead of a compile error.
    Profile(ProfileDecl),
    /// №801 (gh#1548): the MCP policy — the upstream tool classes for
    /// the floating session label (the gateway G2).
    McpPolicy(McpPolicyDecl),
    Origin(OriginDecl),
    /// `spec Name { pattern: ..., prompt: "...", ... }` (№947, ADR-0223
    /// — W3 §13.12): the code-level declaration of the attestation spec.
    /// The fields are the `AttestSpecInput` vocabulary 1:1 (the hash-SSOT
    /// record — ADR-0223 §2.5: the canonization does not move); NO new
    /// Value variants (the W1 rule). The compile contract: pass-1 registry
    /// (the `reflex_decls` architecton) + the `spec_of` accessor.
    Spec(SpecDecl),
    /// №1032 (ZG-1, gh#2137): `label exact_geo` — one user-declared
    /// confidentiality label; the declared names form the program's
    /// user-label vocabulary (label_ann words that match a declared
    /// name annotate values with that label; policy rules reference
    /// them in the matrix).
    Label(LabelDecl),
    /// №1032: `policy { sink S ...; }` — the per-sink clearance matrix.
    Policy(PolicyDecl),
}

/// A program-level compatibility profile (Наряд №325, ADR-0161).
/// `profile legacy { egress: permissive_with_audit }` — the only shape
/// in this slice: named `legacy`, one option map (words validated by
/// semantic).
#[derive(Debug, Clone)]
pub struct ProfileDecl {
    pub span: Span,
    /// Profile name, e.g. `legacy`.
    pub name: String,
    /// Options, e.g. `egress → permissive_with_audit`.
    pub options: Vec<(String, String)>,
}

/// №801 (gh#1548, wave 65 — the gateway G2, the C1 (b) owner decision):
/// the MCP policy — the UPSTREAM tool classes the floating session label
/// reads. `mcp_policy { tool "upstream.name" source "private"; }` — each
/// entry classifies ONE upstream tool as a Source (the result label
/// JOINs the session label on success) or a Sink (the session label must
/// FLOW TO the clearance before the call). The label is a Label
/// annotation (ADR-0154 §3: the conf word REQUIRED, the integrity
/// defaults trusted) — validated by `mlog check` (semantic).
#[derive(Debug, Clone)]
pub struct McpPolicyDecl {
    pub span: Span,
    /// The entries, in declaration order.
    pub entries: Vec<McpPolicyEntry>,
}

/// One `tool "upstream.name" <kind> "<label>"` entry.
#[derive(Debug, Clone)]
pub struct McpPolicyEntry {
    pub span: Span,
    /// The full upstream tool name (`upstream.tool` — a bare name is the
    /// local-tool namespace, refused by the semantic check: the local
    /// tools' policy compiles from the body, №394).
    pub tool: String,
    /// Source (ingress; the label JOINS) or Sink (egress; the label is
    /// the required clearance).
    pub kind: McpPolicyKind,
    /// The Label annotation text ("private", "public, untrusted") —
    /// parsed and validated by the semantic check.
    pub label: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum McpPolicyKind {
    Source,
    Sink,
}

/// Наряд №332 (ADR-0164): perception origin declaration —
/// `origin name { kind: camera|file|generation, media: image|audio|
/// video_frame|video_segment, label: public|consented|private, path: "..."
/// }`. The declared SOURCE of perception handles; the origin-chain rule
/// ("a handle without origin is not constructed", §7.4) is enforced
/// statically in semantic.rs. `path` is required for `kind: file` (the
/// file-backed capture reads it through the io sandbox at runtime);
/// `kind: camera` runs against real hardware — a loud PARKED boundary
/// (№294 class) at runtime, the static chain still applies.
#[derive(Debug, Clone)]
pub struct OriginDecl {
    pub span: Span,
    pub name: String,
    pub fields: Vec<(String, String)>,
}

// ── №1032 (ZG-1, gh#2137): user labels + the clearance matrix ──────────

/// `label exact_geo` (№1032) — one user-declared confidentiality label.
#[derive(Debug, Clone)]
pub struct LabelDecl {
    pub span: Span,
    /// The declared label name, e.g. `exact_geo`.
    pub name: String,
}

/// One rule line of the `policy { }` block (№1032): a row of the
/// per-sink clearance matrix. Shape:
/// `sink <name> [requires <C>] [allows <L(mod)?>, ...] [denies <L>, ...]
///  [unless grant(<G>)];`
#[derive(Debug, Clone)]
pub struct PolicyRule {
    pub span: Span,
    /// The sink builtin name the row keys on, e.g. `respond`.
    pub sink: String,
    /// `requires C` — the sink demands a user clearance at least C
    /// (the declaration-order lattice; the ADR pins the semantics).
    pub requires: Option<String>,
    /// `allows L(mod)?` — the CLOSED posture: the listed user labels are
    /// the only ones allowed to flow; the optional modifier names the
    /// required transform (e.g. `exact_geo(encrypted)`), recorded in the
    /// refusal message (the transform-tracking lands with №1033/№1034).
    pub allows: Vec<(String, Option<String>)>,
    /// `denies L, ...` — the listed user labels are refused at this sink
    /// (the loud `[CLEARANCE] <label> -> <sink>` verdict).
    pub denies: Vec<String>,
    /// `unless grant(G)` — the deny is lifted when the named grant is
    /// LIVE in the ledger (ADR-0155; absent/revoked/expired/consumed
    /// keeps the refusal — fail-closed). Such a row is RUNTIME-enforced
    /// (the static lane cannot prove a ledger state) — the ADR pins it.
    pub unless_grant: Option<String>,
}

/// `policy { ... }` (№1032) — the per-sink clearance matrix declaration.
#[derive(Debug, Clone)]
pub struct PolicyDecl {
    pub span: Span,
    /// The rows, in declaration order.
    pub rules: Vec<PolicyRule>,
}

impl Declaration {
    /// Primary name of this declaration, if it defines a named symbol.
    /// Returns `None` for singleton/config declarations (db, memory, etc.)
    /// and action declarations (rule, memorize, forget, relate).
    pub fn name(&self) -> Option<&str> {
        match self {
            // №1032: a `label X` declares the vocabulary name X; the
            // policy block is a singleton matrix (no symbol).
            Declaration::Label(d) => Some(&d.name),
            Declaration::Policy(_) => None,
            Declaration::McpPolicy(_) => None,
            Declaration::Template(d) => Some(&d.name),
            Declaration::SkillIndex(d) => Some(&d.name),
            Declaration::Schema(d) => Some(&d.name),
            Declaration::EntityType(d) => Some(&d.name),
            Declaration::EntityRecord(d) => Some(&d.name),
            Declaration::EntitySimple(d) => Some(&d.name),
            Declaration::Fluid(d) => Some(&d.name),
            Declaration::Sandbox(d) => Some(&d.name),
            Declaration::Pattern(d) => Some(&d.name),
            Declaration::LearnablePattern(d) => Some(&d.name),
            Declaration::Flow(d) => Some(&d.name),
            Declaration::Tool(d) => Some(&d.name),
            Declaration::Import(d) => d.alias.as_deref().or(Some(&d.path)),
            Declaration::Adapt(d) => Some(&d.pattern_name),
            Declaration::Mutate(d) => Some(&d.pattern_name),
            Declaration::Eval(d) => Some(&d.pattern_name),
            // №1120: the shadow declaration is anonymous — it names a
            // SOURCE, not a target (the typed G6 posture).
            Declaration::Shadow(_) => None,
            Declaration::Gate(d) => Some(&d.name),
            Declaration::Test(d) => Some(&d.name),
            Declaration::ContextBudget(d) => Some(&d.pattern_name),
            Declaration::TypeAlias(d) => Some(&d.alias),
            Declaration::Reflex(d) => Some(&d.name),
            Declaration::ReflexSeq(d) => Some(&d.name),
            Declaration::ReflexGen(d) => Some(&d.name),
            Declaration::Vision(d) => Some(&d.name),
            // №947 (ADR-0223): the spec declares a named attestation spec.
            Declaration::Spec(d) => Some(&d.name),
            // №332: the origin declares a named provenance source.
            Declaration::Origin(d) => Some(&d.name),
            // №325: the profile names a mode, not a symbol.
            Declaration::Profile(_) => None,
            // No name: singleton/config/action declarations
            Declaration::MlogServer(_)
            | Declaration::Db(_)
            | Declaration::Memory(_)
            | Declaration::Rule(_)
            | Declaration::Memorize(_)
            | Declaration::Forget(_)
            | Declaration::Relate(_)
            | Declaration::Hook(_)
            // №392: the deny handler declares no symbol; its class selector
            // is a gate vocabulary word, not a name.
            | Declaration::OnDeny(_)
            | Declaration::Conversation(_)
            | Declaration::LlmConfig(_) => None,
        }
    }

    /// Human-readable kind string for this declaration (for LSP hover/completion).
    pub fn kind_str(&self) -> &'static str {
        match self {
            Declaration::McpPolicy(_) => "mcp_policy",
            Declaration::MlogServer(_) => "mlogserver",
            Declaration::Template(_) => "template",
            Declaration::Db(_) => "db",
            Declaration::Schema(_) => "schema",
            Declaration::SkillIndex(_) => "skill_index",
            Declaration::Memory(_) => "memory",
            Declaration::Import(_) => "import",
            Declaration::EntityType(_) => "entity_type",
            Declaration::EntityRecord(_) => "entity_record",
            Declaration::EntitySimple(_) => "entity",
            Declaration::Rule(_) => "rule",
            Declaration::Memorize(_) => "memorize",
            Declaration::Forget(_) => "forget",
            Declaration::Fluid(_) => "fluid",
            Declaration::Adapt(_) => "adapt",
            Declaration::Relate(_) => "relate",
            Declaration::Sandbox(_) => "sandbox",
            Declaration::Hook(_) => "hook",
            Declaration::OnDeny(_) => "on_deny",
            Declaration::Mutate(_) => "mutate",
            Declaration::Eval(_) => "eval",
            Declaration::Shadow(_) => "shadow",
            Declaration::Gate(_) => "gate",
            Declaration::Test(_) => "test",
            Declaration::Pattern(_) => "pattern",
            Declaration::LearnablePattern(_) => "learnable_pattern",
            Declaration::Flow(_) => "flow",
            Declaration::Conversation(_) => "conversation",
            Declaration::Tool(_) => "tool",
            Declaration::LlmConfig(_) => "llm_config",
            Declaration::ContextBudget(_) => "context_budget",
            Declaration::TypeAlias(_) => "type_alias",
            Declaration::Reflex(_) => "reflex",
            Declaration::ReflexSeq(_) => "reflex_seq",
            Declaration::ReflexGen(_) => "reflex_gen",
            Declaration::Vision(_) => "vision",
            Declaration::Profile(_) => "profile",
            Declaration::Origin(_) => "origin",
            Declaration::Label(_) => "label",
            Declaration::Policy(_) => "policy",
            Declaration::Spec(_) => "spec",
        }
    }

    /// Type signature as a human-readable string (for LSP hover).
    /// Shows the declaration keyword, name (if any), and key type info.
    pub fn type_info(&self) -> String {
        match self {
            Declaration::Template(d) => format!("template {}({}) -> Html", d.name, d.params.len()),
            Declaration::SkillIndex(d) => {
                format!(
                    "skill_index {} ({} tiers, budget: {:?})",
                    d.name,
                    d.tiers.len(),
                    d.budget
                )
            }
            Declaration::Schema(d) => format!("schema {} ({} tables)", d.name, d.tables.len()),
            Declaration::EntityType(d) => {
                format!("entity {} {{ {} fields }}", d.name, d.fields.len())
            }
            Declaration::EntityRecord(d) => {
                format!("entity {} = {{ {} fields }}", d.name, d.fields.len())
            }
            Declaration::EntitySimple(d) => {
                format!("entity {}: {}", d.name, d.type_name)
            }
            Declaration::Rule(d) => format!("rule If({:?}) then {:?}", d.condition, d.target),
            Declaration::Memorize(d) => {
                format!("memorize {{ ... }} with priority={}", d.priority)
            }
            Declaration::Forget(d) => format!("forget {{ ... }} after {}.days", d.days),
            Declaration::Fluid(d) => {
                let variants: Vec<String> = d
                    .variants
                    .iter()
                    .map(|v| format!("{}[{}]", v.type_name, v.confidence))
                    .collect();
                format!("fluid {} = {}", d.name, variants.join(" | "))
            }
            Declaration::Adapt(d) => format!("adapt {} add_example(...)", d.pattern_name),
            Declaration::Relate(d) => {
                format!("relate {{ ... }} to {{ ... }} as \"{}\"", d.relation)
            }
            Declaration::Sandbox(d) => {
                format!("sandbox {} {{ allowed: {} }}", d.name, d.allowed.len())
            }
            Declaration::Hook(d) => format!("hook {:?}", d.phase),
            Declaration::Mutate(d) => format!("mutate {} {{ ... }}", d.pattern_name),
            Declaration::Eval(d) => format!(
                "eval {} {{ metric: {}, threshold: {} }}",
                d.pattern_name, d.metric, d.threshold
            ),
            Declaration::Shadow(d) => format!("shadow {{ source: {} }}", d.source.as_word()),
            Declaration::Gate(d) => format!(
                "gate {} {{ target: {}, security: {} }}",
                d.name,
                d.target.as_deref().unwrap_or("?"),
                d.security.as_deref().unwrap_or("?")
            ),
            Declaration::Pattern(d) => {
                let params: Vec<String> = d
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, p.type_name))
                    .collect();
                format!(
                    "pattern {}({}) -> {}",
                    d.name,
                    params.join(", "),
                    d.return_type
                )
            }
            Declaration::LearnablePattern(d) => {
                let params: Vec<String> = d
                    .params
                    .iter()
                    .map(|p| format!("{}: {}", p.name, p.type_name))
                    .collect();
                format!(
                    "learnable pattern {}({}) -> {}",
                    d.name,
                    params.join(", "),
                    d.return_type
                )
            }
            Declaration::Flow(d) => format!("flow {} {{ ... }}", d.name),
            Declaration::Conversation(_) => {
                "conversation { ttl, max_messages, compress_after }".to_string()
            }
            Declaration::Tool(d) => format!("tool {} {{ {} methods }}", d.name, d.methods.len()),
            Declaration::LlmConfig(d) => {
                // №757: the display names the new limits when present —
                // the honest summary of what the block actually carries.
                let limits = match (d.max_tokens, d.temperature) {
                    (Some(mt), Some(t)) => format!(", max_tokens: {}, temperature: {}", mt, t),
                    (Some(mt), None) => format!(", max_tokens: {}", mt),
                    (None, Some(t)) => format!(", temperature: {}", t),
                    (None, None) => String::new(),
                };
                format!(
                    "llm {{ {} providers, default: {:?}, failover: {:?}{} }}",
                    d.providers.len(),
                    d.default_model,
                    d.failover,
                    limits
                )
            }
            Declaration::ContextBudget(d) => {
                let limit_str = d
                    .limit
                    .map(|l| l.to_string())
                    .unwrap_or_else(|| "unlimited".to_string());
                format!(
                    "context_budget {{ pattern: {}, limit: {} }}",
                    d.pattern_name, limit_str
                )
            }
            Declaration::Reflex(d) => {
                format!(
                    "reflex {} {{ input: {}, layers: {}, labels: {}, seed: {} }}",
                    d.name,
                    d.input_dim,
                    d.layers.len(),
                    d.labels.len(),
                    d.seed
                )
            }
            Declaration::ReflexSeq(d) => {
                format!(
                    "reflex_seq {} {{ input: {}, seq_len: {}, layers: {}, seed: {} }}",
                    d.name,
                    d.input_dim,
                    d.seq_len,
                    d.layers.len(),
                    d.seed
                )
            }
            Declaration::ReflexGen(d) => {
                format!(
                    "reflex_gen {} {{ input: {}, vocab_size: {}, layers: {}, seed: {} }}",
                    d.name,
                    d.input_dim,
                    d.vocab_size,
                    d.layers.len(),
                    d.seed
                )
            }
            Declaration::Vision(d) => {
                format!(
                    "vision \"{}\" {{ model: {}, {}x{}, steps: {}, seed: {} }}",
                    d.name, d.model, d.width, d.height, d.steps, d.seed
                )
            }
            Declaration::Profile(d) => {
                format!("profile {} ({} options)", d.name, d.options.len())
            }
            Declaration::Origin(d) => format!("origin {} {{ {} fields }}", d.name, d.fields.len()),
            Declaration::TypeAlias(d) => {
                format!("type {} = {}", d.alias, d.target)
            }
            Declaration::MlogServer(d) => {
                format!(
                    "mlogserver {{ port: {}, {} routes }}",
                    d.port,
                    d.routes.len()
                )
            }
            Declaration::Db(d) => {
                format!("db {{ url: {:?}, pool_size: {:?} }}", d.url, d.pool_size)
            }
            Declaration::Memory(d) => {
                format!("memory {{ persist: {:?} }}", d.persist)
            }
            Declaration::Import(d) => match &d.alias {
                Some(a) => format!("import {} as {}", d.path, a),
                None => format!("import {}", d.path),
            },
            Declaration::Test(d) => {
                format!("test \"{}\" {{ {} statements }}", d.name, d.body.len())
            }
            // №392: the deny handler's type signature is its class selector.
            Declaration::OnDeny(d) => format!("on_deny({})", d.class),
            // №1032: the signature is the vocabulary/matrix shape.
            Declaration::Label(d) => format!("label {}", d.name),
            Declaration::Policy(d) => {
                format!("policy {{ {} rules }}", d.rules.len())
            }
            // №801: the policy signature is its entry count.
            Declaration::McpPolicy(d) => {
                format!("mcp_policy {{ {} entries }}", d.entries.len())
            }
            // №947 (ADR-0223): the spec signature is its field vocabulary.
            Declaration::Spec(d) => {
                let n = d.pattern_name.is_some() as usize
                    + d.prompt.is_some() as usize
                    + d.distill_after.is_some() as usize
                    + d.fallback_if.is_some() as usize
                    + d.min_accuracy.is_some() as usize
                    + d.margin.is_some() as usize;
                format!("spec {} {{ {}/6 fields }}", d.name, n)
            }
        }
    }

    /// Source span of this declaration.
    pub fn span(&self) -> &Span {
        match self {
            Declaration::McpPolicy(d) => &d.span,
            Declaration::Spec(d) => &d.span,
            Declaration::MlogServer(d) => &d.span,
            Declaration::Template(d) => &d.span,
            Declaration::Db(d) => &d.span,
            Declaration::Schema(d) => &d.span,
            Declaration::SkillIndex(d) => &d.span,
            Declaration::Memory(d) => &d.span,
            Declaration::Import(d) => &d.span,
            Declaration::EntityType(d) => &d.span,
            Declaration::EntityRecord(d) => &d.span,
            Declaration::EntitySimple(d) => &d.span,
            Declaration::Rule(d) => &d.span,
            Declaration::Memorize(d) => &d.span,
            Declaration::Forget(d) => &d.span,
            Declaration::Fluid(d) => &d.span,
            Declaration::Adapt(d) => &d.span,
            Declaration::Relate(d) => &d.span,
            Declaration::Sandbox(d) => &d.span,
            Declaration::Hook(d) => &d.span,
            Declaration::Mutate(d) => &d.span,
            Declaration::Eval(d) => &d.span,
            Declaration::Shadow(d) => &d.span,
            Declaration::Gate(d) => &d.span,
            Declaration::Test(d) => &d.span,
            Declaration::Pattern(d) => &d.span,
            Declaration::LearnablePattern(d) => &d.span,
            Declaration::Flow(d) => &d.span,
            Declaration::Conversation(d) => &d.span,
            Declaration::Tool(d) => &d.span,
            Declaration::LlmConfig(d) => &d.span,
            Declaration::ContextBudget(d) => &d.span,
            Declaration::TypeAlias(d) => &d.span,
            Declaration::Reflex(d) => &d.span,
            Declaration::ReflexSeq(d) => &d.span,
            Declaration::ReflexGen(d) => &d.span,
            Declaration::Vision(d) => &d.span,
            Declaration::Profile(d) => &d.span,
            Declaration::Origin(d) => &d.span,
            Declaration::Label(d) => &d.span,
            Declaration::Policy(d) => &d.span,
            // №392: the deny handler carries its own span.
            Declaration::OnDeny(d) => &d.span,
        }
    }
}

// ── LLM Config (Наряд №4: Smart LLM Routing) ──────────────────────────────

/// A single provider entry in the `llm { providers: [...] }` list.
#[derive(Debug, Clone)]
pub struct LlmProviderEntry {
    pub span: Span,
    /// User-chosen alias for this provider (e.g. "primary", "fast", "fallback").
    pub alias: String,
    /// Provider type: "anthropic", "openai", "ollama", "groq", "cerebras", etc.
    pub provider: String,
    /// API key: either a literal string or env("KEY") expression.
    pub key: Option<Expr>,
    /// Custom base URL (for "custom" provider or proxy overrides).
    pub url: Option<String>,
    /// №819 (#1302): the provider's own model name. `None` → the call
    /// model → the `default_model` fallback (the pre-№819 behavior for
    /// entries without the field). Resolved PER PROVIDER in the
    /// failover loops (llm.rs) — a mixed provider set no longer shares
    /// one foreign model name.
    pub model: Option<String>,
}

/// `llm { providers: [...], default_model: "...", failover: auto, circuit_breaker: 3, timeout: 30 }`
/// Configures smart LLM routing with failover and circuit breaker.
/// If absent → backward compatible (env vars, single provider via create_llm_backend()).
#[derive(Debug, Clone)]
pub struct LlmConfigDecl {
    pub span: Span,
    /// Ordered list of provider entries (priority = order).
    pub providers: Vec<LlmProviderEntry>,
    /// Default model name/alias.
    pub default_model: Option<String>,
    /// Failover mode: "auto" or "manual".
    pub failover: Option<String>,
    /// Number of consecutive failures before circuit breaker opens.
    pub circuit_breaker: u32,
    /// Timeout in seconds per provider call.
    pub timeout: u32,
    /// №757: block-level generation ceiling (`max_tokens: N`) sent to
    /// providers on every call/stream through this config. `None` → the
    /// env fallback (METALOGOS_LLM_MAX_TOKENS), then the crate default
    /// (DEFAULT_LLM_MAX_TOKENS = 4096 — raised from the former hard-coded
    /// 1024 by №757). Validated ≥ 1 loudly at parse time.
    pub max_tokens: Option<u32>,
    /// №757: block-level sampling temperature (`temperature: X`) sent on
    /// the OpenAI-compatible branches (Anthropic/others untouched).
    /// `None` → 0.0 (the former hard-coded value — no default change).
    /// Validated 0.0..=2.0 loudly at parse time.
    pub temperature: Option<f64>,
}

// ── MlogServer (Phase 6.1) ──────────────────────────────────────

/// `mlogserver { port: 8080, middleware: [...], route ... { body } }`
#[derive(Debug, Clone)]
pub struct MlogServerDecl {
    pub span: Span,
    pub port: u16,
    pub host: Option<String>,
    pub middleware: Vec<String>,
    /// Наряд №263: `rate_limit: N` — requests per client per minute before 429.
    /// `None` → the documented default 100 (DEFAULT_RATE_LIMIT_PER_MINUTE in server.rs).
    pub rate_limit: Option<u32>,
    /// Наряд №296: `redact_mode: "pii"` — opt-in redact middleware mode.
    /// Only used when "redact" is in middleware list. Defaults to "all".
    pub redact_mode: Option<String>,
    /// №1035 (ZG-4, issue #2140, ADR-0227): `ws_path: "/ws"` — the declared
    /// WebSocket upgrade endpoint. `None` → no WS surface (the program that
    /// declares no ws_path serves NO upgrade route — fail-closed default).
    pub ws_path: Option<String>,
    /// №1058 (ZG-10, issue #2206, ADR-0234): `jobs_backend: "kv" | "pg"` —
    /// the EXPLICIT jobs storage rung selector. `None` → the deterministic
    /// KV rung (the closed dict is validated at parse: anything else is a
    /// loud JOBS_BACKEND_ARG refusal). The implicit pg_live() switch is
    /// retired — the rung changes ONLY by declaration.
    pub jobs_backend: Option<String>,
    /// №1060 (ZG-12, issue #2208): `max_body_bytes: N` — the explicit request
    /// body limit for the multipart ingress lane. `None` → the loud
    /// documented default (REQUEST_BODY_LIMIT_BYTES = 2 MiB, №255); a body
    /// over the limit is REFUSED with 413 and the connection closed — never
    /// silently truncated. Validated ≥ 1 loudly at parse time.
    pub max_body_bytes: Option<u64>,
    /// №1064 (MX-004, issue #2214): `session_auth: "true"` — the opt-in
    /// session-auth surface for `mlog serve` (registration, argon2id
    /// password hashes, the HttpOnly `_mlog_session` cookie, the reserved
    /// `/_auth/*` endpoints). `None` → the fail-closed default: NO auth
    /// surface exists, the reserved prefix is not claimed, the program's
    /// routes are the whole world (exactly the pre-№1064 behavior).
    pub session_auth: Option<bool>,
    /// №1035: `on_ws_open { ... }` — runs once per accepted connection, in
    /// the serve-route context (ADR-0227 §3: the same exec-deny guard).
    pub on_ws_open: Option<Vec<Statement>>,
    /// №1035: `on_ws_message { ... }` — runs per inbound text frame; the
    /// frame text is bound as `ws_message()` (classified Untrusted — the
    /// n49 negative pins the untrusted→exec refusal).
    pub on_ws_message: Option<Vec<Statement>>,
    /// №1035: `on_ws_close { ... }` — runs once per closed connection.
    pub on_ws_close: Option<Vec<Statement>>,
    pub routes: Vec<RouteDecl>,
}

impl MlogServerDecl {
    /// №1035 (ZG-4, issue #2140, ADR-0227): the declared WS handler
    /// bodies — every body-walking pass (the label/sink walk, the
    /// string walk, the scopes, the tainted-memory walk) treats them
    /// exactly like the route bodies: the WS surface is first-class.
    pub fn ws_bodies(&self) -> impl Iterator<Item = &Vec<Statement>> {
        [&self.on_ws_open, &self.on_ws_message, &self.on_ws_close]
            .into_iter()
            .filter_map(|b| b.as_ref())
            .filter(|b| !b.is_empty())
    }
}

/// `route "/path" method=GET requires=[admin] { body }`
#[derive(Debug, Clone)]
pub struct RouteDecl {
    pub span: Span,
    pub path: String,
    pub method: String,        // "GET", "POST", "PUT", "DELETE"
    pub requires: Vec<String>, // role names
    pub body: Vec<Statement>,
}

// ── Template (Phase 6.2) ──────────────────────────────────────

/// `template Page(title: String, body: String) -> Html { <html>...</html> }`
#[derive(Debug, Clone)]
pub struct TemplateDecl {
    pub span: Span,
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: String,
    pub body: String, // Raw template body with {{ var }} placeholders
}

// ── DB (Phase 6.3) ──────────────────────────────────────

/// `db { url: expr, pool_size: 10, migrate: "./migrations" }`
#[derive(Debug, Clone)]
pub struct DbDecl {
    pub span: Span,
    pub url: Option<Expr>,
    pub pool_size: Option<u32>,
    pub migrate: Option<String>,
}

// ── Skill Index (Problem A: tiered skill index) ──────────────────────

/// A trigger rule for tier 2/3: match skill if any trigger appears in query.
#[derive(Debug, Clone)]
pub struct SkillTriggerRule {
    pub span: Span,
    pub skill: String,
    pub triggers: Vec<String>,
}

/// A tier within a skill_index.
#[derive(Debug, Clone)]
pub struct SkillTier {
    pub span: Span,
    pub level: u32,
    pub mode: String,                 // "always" or "when_matches"
    pub skills: Vec<String>, // for "always": skill names; for "when_matches": not used directly
    pub rules: Vec<SkillTriggerRule>, // for "when_matches": trigger rules
}

/// Truncation mode for fit_to_budget.
#[derive(Debug, Clone)]
pub enum TruncationMode {
    WholeSkillOnly,
    TruncateAtBoundary,
}

/// `skill_index osp { tier 1 always [...], tier 2 when_matches [...], budget: 25000 tokens, truncation: whole_skill_only }`
#[derive(Debug, Clone)]
pub struct SkillIndexDecl {
    pub span: Span,
    pub name: String,
    pub tiers: Vec<SkillTier>,
    pub budget: Option<f64>,
    pub truncation: Option<TruncationMode>,
}

// ── Schema (Problem C: schema-as-code) ──────────────────────────────

/// Column modifier for schema table definitions.
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnModifier {
    PrimaryKey,
    AutoIncrement,
    Nullable,
    /// references(table.field)
    References(String, String),
}

/// Column definition inside a schema table.
#[derive(Debug, Clone)]
pub struct SchemaColumn {
    pub span: Span,
    pub name: String,
    pub col_type: String,
    pub modifiers: Vec<ColumnModifier>,
    pub default: Option<String>, // Raw SQL default expression
}

/// Table definition inside a schema block.
#[derive(Debug, Clone)]
pub struct SchemaTable {
    pub span: Span,
    pub name: String,
    pub columns: Vec<SchemaColumn>,
}

/// `schema osp_analysis { table analysis { id: Int primary_key auto_increment, ... } }`
#[derive(Debug, Clone)]
pub struct SchemaDecl {
    pub span: Span,
    pub name: String,
    pub tables: Vec<SchemaTable>,
}

/// №611 (P0 bugfix): map Metalogos column types to SQLite column types —
/// the SINGLE SOURCE OF TRUTH for every DDL renderer. The behavior
/// standard is the interpreter's apply path (interpreter/db.rs), the
/// surface a program actually runs on: `Int` → INTEGER, `Float` → REAL,
/// `String`/`Text`/`DateTime` → TEXT, `Bool` → INTEGER, anything else →
/// TEXT. A check-time dry-run (semantic.rs) only guarantees what the
/// apply-time execution will do if both render from this one mapping.
///
/// NOTE (№611 observation, not fixed here — out of naryad boundaries):
/// the VM compiler's own inline renderer (compiler.rs) still maps
/// `Float` → INTEGER; a follow-up naryad should converge it onto this
/// SSOT so both backends emit the identical DDL.
pub fn mlog_type_to_sql(t: &str) -> &'static str {
    match t {
        "Int" => "INTEGER",
        "Float" => "REAL",
        "String" | "Text" => "TEXT",
        "Bool" => "INTEGER",
        "DateTime" => "TEXT",
        _ => "TEXT",
    }
}

/// №611 (P0 bugfix): the SSOT renderer of one schema-as-code table →
/// the SQLite DDL statement (`CREATE TABLE IF NOT EXISTS …`). Both the
/// interpreter apply (interpreter/db.rs apply_schema) and the `mlog
/// check` dry-run (semantic.rs) MUST render from this ONE function —
/// the check only guarantees the apply when both produce the same
/// string from the same AST.
pub fn schema_table_ddl(table: &SchemaTable) -> String {
    let mut col_defs = Vec::new();
    for col in &table.columns {
        let mut def = format!("{} {}", col.name, mlog_type_to_sql(&col.col_type));
        for modifier in &col.modifiers {
            match modifier {
                ColumnModifier::PrimaryKey => def.push_str(" PRIMARY KEY"),
                ColumnModifier::AutoIncrement => def.push_str(" AUTOINCREMENT"),
                ColumnModifier::Nullable => def.push_str(" NULL"),
                ColumnModifier::References(ref_table, ref_field) => {
                    def.push_str(&format!(" REFERENCES {}({})", ref_table, ref_field));
                }
            }
        }
        if let Some(default_val) = &col.default {
            if default_val == "now()" {
                def.push_str(" DEFAULT (datetime('now'))");
            } else {
                // Strip quotes if present
                let val = default_val.trim_matches('"');
                def.push_str(&format!(" DEFAULT '{}'", val));
            }
        }
        col_defs.push(def);
    }
    format!(
        "CREATE TABLE IF NOT EXISTS {} ({})",
        table.name,
        col_defs.join(", ")
    )
}

/// №1058 (ZG-10, issue #2206, ADR-0234): the Postgres twin of the
/// schema-as-code SSOT renderer — the same AST, the PG dialect. The jobs
/// pg rung renders the DECLARED jobs table from this one function (the
/// owner decision D-1(a): the language owns the DDL — the declaration is
/// the source, the rung creates ADDITIVELY only: `CREATE TABLE IF NOT
/// EXISTS`, never ALTER/DROP). The column names are grammar IDENT tokens
/// (no quote/space injection surface by construction); the same
/// compile-time dry-run (semantic.rs) validates the rendering shape.
pub fn mlog_type_to_pg(t: &str) -> &'static str {
    match t {
        "Int" => "BIGINT",
        "Float" => "DOUBLE PRECISION",
        "String" | "Text" => "TEXT",
        "Bool" => "BOOLEAN",
        "DateTime" => "TIMESTAMPTZ",
        _ => "TEXT",
    }
}

pub fn schema_table_ddl_pg(qualified_table: &str, table: &SchemaTable) -> String {
    let mut col_defs = Vec::new();
    for col in &table.columns {
        let mut def = format!("{} {}", col.name, mlog_type_to_pg(&col.col_type));
        for modifier in &col.modifiers {
            match modifier {
                ColumnModifier::PrimaryKey => def.push_str(" PRIMARY KEY"),
                ColumnModifier::AutoIncrement => def.push_str(" GENERATED BY DEFAULT AS IDENTITY"),
                // PG columns are nullable by default — the explicit
                // modifier renders nothing (the SQLite twin emits NULL).
                ColumnModifier::Nullable => {}
                ColumnModifier::References(ref_table, ref_field) => {
                    def.push_str(&format!(" REFERENCES {}({})", ref_table, ref_field));
                }
            }
        }
        if let Some(default_val) = &col.default {
            if default_val == "now()" {
                def.push_str(" DEFAULT now()");
            } else {
                // Strip quotes if present
                let val = default_val.trim_matches('"');
                def.push_str(&format!(" DEFAULT '{}'", val));
            }
        }
        col_defs.push(def);
    }
    format!(
        "CREATE TABLE IF NOT EXISTS {} ({})",
        qualified_table,
        col_defs.join(", ")
    )
}

// ── Memory Config (Phase 7.6) ──────────────────────────────

/// `memory { persist: "./data/memory.db" }`
/// Without persist → in-memory stores (backward compatible).
/// With persist → SQLite, auto-creates file and directories.
#[derive(Debug, Clone)]
pub struct MemoryDecl {
    pub span: Span,
    /// Path to SQLite database file. If None, uses in-memory stores.
    pub persist: Option<String>,
}

// ── Import (Phase 5.4) ─────────────────────────────────────

/// `import std/string as str` or `import ./my_utils`
#[derive(Debug, Clone)]
pub struct ImportDecl {
    pub span: Span,
    /// Module path: "std/string", "./my_utils", "pkg/utils"
    pub path: String,
    /// Optional alias: `as str` → Some("str"). Without `as` → None (global merge).
    pub alias: Option<String>,
}

// ── Entity types ────────────────────────────────────────────────────

/// `entity Message { text: String, urgency: Float = 0.0 }`
#[derive(Debug, Clone)]
pub struct EntityTypeDecl {
    pub span: Span,
    pub name: String,
    pub fields: Vec<FieldDecl>,
}

#[derive(Debug, Clone)]
pub struct FieldDecl {
    pub span: Span,
    pub name: String,
    pub type_name: String,
    /// Наряд №322 (ADR-0154): optional label annotation on the field's
    /// type (e.g. `content: String<private>`).
    pub label: Option<LabelAnn>,
    pub default: Option<Expr>,
}

/// `entity m: Message = { text: "срочно нужна помощь", urgency: 0.0 }`
#[derive(Debug, Clone)]
pub struct EntityRecordDecl {
    pub span: Span,
    pub name: String,
    pub type_name: String,
    /// Наряд №322 (ADR-0154): optional label annotation on the
    /// entity's type (e.g. `entity m: Message<private> = { ... }`).
    pub label: Option<LabelAnn>,
    pub fields: Vec<FieldInit>,
}

#[derive(Debug, Clone)]
pub struct FieldInit {
    pub span: Span,
    pub name: String,
    pub value: Expr,
}

/// `entity greeting: String = "Hello, Metalogos!"` (M1)
#[derive(Debug, Clone)]
pub struct EntitySimpleDecl {
    pub span: Span,
    pub name: String,
    pub type_name: String,
    /// Наряд №322 (ADR-0154): optional label annotation on the
    /// entity's type (e.g. `entity k: String<private> = ...`).
    pub label: Option<LabelAnn>,
    pub value: Expr,
}

// ── Rule ──────────────────────────────────────────────────────────────

/// `rule If(m.text contains "срочно") then m.urgency = 0.9 with priority=10`
#[derive(Debug, Clone)]
pub struct RuleDecl {
    pub span: Span,
    pub condition: Condition,
    pub target: Expr,
    pub field: String,
    pub value: Expr,
    pub priority: i32,
}

#[derive(Debug, Clone)]
pub enum Condition {
    Contains {
        left: Expr,
        right: Expr,
    },
    Compare {
        left: Expr,
        op: CompareOp,
        right: Expr,
    },
}

/// №369: Serialize/Deserialize so Compare arms can ride inside bytecode
/// `Instruction::MatchTest` (.mbc parity); PartialEq for golden compile tests.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum CompareOp {
    Gt,
    Lt,
    Ge,
    Le,
    Eq,
    Ne,
}

impl CompareOp {
    /// The canonical lowercase operator word — the `AttestSpecInput`
    /// record vocabulary («lt" | "le" | "gt" | "ge" | "eq" | "ne"»,
    /// `src/nn/attest.rs:124` — the hash-SSOT record form). The word is a
    /// property of THE OPERATOR, so the mapping lives beside the enum;
    /// `builtins/attest.rs::compare_op_word` (the TW lane surface)
    /// delegates here — the single conversion, no second table. №947
    /// (ADR-0223 §2.1): the bytecode layer reads THIS method, never
    /// `builtins` — the C4 acyclicity ratchet keeps the IR layer free of
    /// runtime-layer edges.
    pub fn canonical_word(&self) -> &'static str {
        match self {
            CompareOp::Gt => "gt",
            CompareOp::Lt => "lt",
            CompareOp::Ge => "ge",
            CompareOp::Le => "le",
            CompareOp::Eq => "eq",
            CompareOp::Ne => "ne",
        }
    }
}

impl fmt::Display for CompareOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CompareOp::Gt => write!(f, ">"),
            CompareOp::Lt => write!(f, "<"),
            CompareOp::Ge => write!(f, ">="),
            CompareOp::Le => write!(f, "<="),
            CompareOp::Eq => write!(f, "=="),
            CompareOp::Ne => write!(f, "!="),
        }
    }
}

// ── Fluid Types (Phase 1) ─────────────────────────────────────

/// `fluid x = Float[42.0][0.9] or String["answer"][0.1]`
/// A superposition of typed variants with confidence scores.
#[derive(Debug, Clone)]
pub struct FluidDecl {
    pub span: Span,
    pub name: String,
    pub variants: Vec<FluidVariant>,
}

/// A single variant in a fluid declaration: type + value + confidence.
#[derive(Debug, Clone)]
pub struct FluidVariant {
    pub type_name: String,
    pub value: Expr,
    pub confidence: f64,
}

// ── Adapt (M5) ────────────────────────────────────────────────

/// `adapt PatternName add_example("input", "output")`
#[derive(Debug, Clone)]
pub struct AdaptDecl {
    pub span: Span,
    pub pattern_name: String,
    pub input_example: Expr,
    pub output_example: Expr,
}

// ── Relate (knowledge graph edge) ──────────────────────────────

/// `relate "from" to "to" as "relation"`
#[derive(Debug, Clone)]
pub struct RelateDecl {
    pub span: Span,
    pub from: Expr,
    pub to: Expr,
    pub relation: String,
}

// ── Sandbox (P2) ────────────────────────────────────────────────

/// `sandbox name { allowed: [...], forbidden: [...], timeout: N }`
#[derive(Debug, Clone)]
pub struct SandboxDecl {
    pub span: Span,
    pub name: String,
    pub allowed: Vec<String>,
    pub forbidden: Vec<String>,
    pub timeout: i64,
}

// ── Hook (ADR-0045 + O-2): lifecycle hooks ──────────────────────────────

/// Hook phase: 5 lifecycle points inspired by obsidian-mind.
/// before_pattern / after_pattern fire around every pattern invocation (ADR-0045).
/// on_session_start fires once at interpreter run() entry.
/// on_write fires before every mutating builtin (mem_set, mtree_store, db_execute, write_file, append_file).
/// on_session_end fires once at interpreter run() exit.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HookPhase {
    /// Execute statements BEFORE the pattern is invoked.
    BeforePattern,
    /// Execute statements AFTER the pattern returns.
    AfterPattern,
    /// Execute statements once at session start (beginning of run()).
    OnSessionStart,
    /// Execute statements BEFORE every write builtin (mem_set, mtree_store, db_execute, write_file, append_file).
    OnWrite,
    /// Execute statements once at session end (end of run()).
    OnSessionEnd,
}

/// `hook before_pattern { <statements> }` or `hook after_pattern { <statements> }`
/// `hook on_session_start { <statements> }` or `hook on_write { <statements> }` or `hook on_session_end { <statements> }`
/// Variables available in hook body depend on phase:
///   pattern hooks: pattern_name (String), args (List), result (after only), confidence (after only)
///   on_write: target (String), args (List)
#[derive(Debug, Clone)]
pub struct HookDecl {
    pub span: Span,
    pub phase: HookPhase,
    pub body: Vec<Statement>,
}

// ── DenyEvent handler (Наряд №392) ─────────────────────────────────

/// `on_deny(<sink-class|*>) { <statements> }` — the deny-event handler.
///
/// The body runs when a runtime security gate refuses an action (the VM
/// sink-clearance twin, a grant refusal on an irreversible action). Inside
/// the body, `deny_event()` returns the typed `DenyEvent` struct and
/// `deny_reason()` its reason word, so the program can log, notify, or
/// degrade instead of dying on the loud default error.
///
/// Double protection (№392 §4): the handler runs AFTER the gate has
/// already refused the action — it can only handle the refusal (observe,
/// degrade), never re-allow the refused action. Without a covering
/// handler the loud default error is unchanged.
#[derive(Debug, Clone)]
pub struct OnDenyDecl {
    pub span: Span,
    /// Sink class covered: `"*"` (every class) or one of the sink-class
    /// words (`voice`, `exec`, `vcs`, `network`, `output`, `file`,
    /// `memory`, `db`) — the same mapping the №325 gate uses.
    pub class: String,
    pub body: Vec<Statement>,
}

// ── Mutate (P2) ─────────────────────────────────────────────────

/// `mutate PatternName { add_example("in", "out") rollback_if: METRIC op threshold }`
///
/// №826 (ADR-0216): METRIC is a registry NAME (the old literal-accuracy
/// form parses as the registered name `accuracy`). `None` = no
/// `rollback_if` clause; `Some(name)` with an unregistered name is a
/// loud semantic refusal (never a silent fallback).
#[derive(Debug, Clone)]
pub struct MutateDecl {
    pub span: Span,
    pub pattern_name: String,
    pub new_examples: Vec<(Expr, Expr)>,
    pub rollback_threshold: Option<f64>,
    pub rollback_op: Option<CompareOp>,
    /// №826 (ADR-0216): the gating metric's registry name (present
    /// exactly when the `rollback_if` clause is present).
    pub rollback_metric: Option<String>,
}

// ── Test Declaration (Наряд №120) ──────────────────────────────────────

/// `test "name" { <statements> }`
/// Isolated test block. Statements execute in sequence;
/// assert_eq/assert_contains failures are caught per-test.
#[derive(Debug, Clone)]
pub struct TestDecl {
    pub span: Span,
    /// Human-readable test name (from the string literal).
    pub name: String,
    /// Statements to execute inside the test block.
    pub body: Vec<Statement>,
}

// ── Eval Harness (ADR-0050) ────────────────────────────────────────

/// `eval PatternName { dataset: [("input", "expected"), ...] metric: accuracy threshold: 0.8 }`
/// Evaluates a learnable pattern against a labeled dataset and reports accuracy.
#[derive(Debug, Clone)]
pub struct EvalDecl {
    pub span: Span,
    /// Name of the learnable pattern to evaluate.
    pub pattern_name: String,
    /// Test dataset: list of (input_string, expected_label) pairs.
    pub dataset: Vec<(String, String)>,
    /// Evaluation metric. Currently only "accuracy" is supported.
    pub metric: String,
    /// Minimum acceptable accuracy (0.0..1.0). Eval fails if accuracy < threshold.
    pub threshold: f64,
}

// ── Shadow (G6, №1120) ─────────────────────────────────────────────
/// `shadow { source: sim_env | battery | production }` — the typed
/// shadow source (honesty in the TYPE, not in a comment).
///
/// The words are the grammar's OWN vocabulary: `sim_env` (the DR-1
/// simulated environment — the №1070/№1072 `sim_*` surface) and
/// `battery` (the REAL golden-task battery — the №375 measurement)
/// are real deterministic measurements; `production` parses but
/// refuses loudly at the semantic check (the LIM-RSI-6 pin, until
/// RSI-3). `mock` is deliberately NOT a word here — a mock run is not
/// a measurement source, that IS the ADR-0112 posture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShadowSource {
    /// The simulated environment lane (the DR-1 `sim_*` tools) — a real
    /// deterministic measurement, never a mock.
    SimEnv,
    /// The golden-task battery (the №375 real measurement) — a real
    /// deterministic measurement, never a mock.
    Battery,
    /// The production traffic lane — refuses loudly (`LIM-RSI-6`)
    /// until RSI-3.
    Production,
}

impl ShadowSource {
    /// The literal word — EXACTLY the byte string the grammar accepts;
    /// every shadow report carries it as the `shadow_source` field
    /// value (the «uncalibrated» precedent: the honest literal travels
    /// with the report, never a comment).
    pub fn as_word(&self) -> &'static str {
        match self {
            ShadowSource::SimEnv => "sim_env",
            ShadowSource::Battery => "battery",
            ShadowSource::Production => "production",
        }
    }

    /// The parse-side inverse of `as_word` (fail-closed: an unknown
    /// word never becomes a source).
    pub fn parse_word(word: &str) -> Option<Self> {
        match word {
            "sim_env" => Some(ShadowSource::SimEnv),
            "battery" => Some(ShadowSource::Battery),
            "production" => Some(ShadowSource::Production),
            _ => None,
        }
    }
}

/// `shadow { source: <word> }` (№1120) — the typed shadow declaration.
#[derive(Debug, Clone)]
pub struct ShadowDecl {
    pub span: Span,
    /// The typed source — the field is REQUIRED (the parse refuses
    /// loudly without it; the №508 free-order discipline).
    pub source: ShadowSource,
}

// ── Gate block (№1126, plan RSI §4.1) ──────────────────────────────
/// The `quality` field: `macro_f1 >= 0.85 on heldout("path")` — the
/// metric name is METRIC_REGISTRY-checked at the semantic pass (№826),
/// the heldout path (when declared) harvests into the seal-set (№1119).
#[derive(Debug, Clone)]
pub struct GateQuality {
    pub metric: String,
    /// ">=" | ">" — the grammar-restricted comparison.
    pub op: String,
    pub threshold: f64,
    /// The holdout path — the seal-set harvest (№1126: the №1119
    /// deferred syntax slot).
    pub heldout: Option<String>,
}

/// The `regression` field: `suite("path") max_drop: 0.02` — the
/// anti-forgetting rail.
#[derive(Debug, Clone)]
pub struct GateRegression {
    pub suite: String,
    pub max_drop: f64,
}

/// The `cost` field: `dt_cost_total("label").total <= 1.0` — the №1071
/// aggregate; the fn name and the field are pinned at the semantic
/// pass (the contract shape, fail-closed).
#[derive(Debug, Clone)]
pub struct GateCost {
    pub fn_name: String,
    pub label: String,
    pub field: String,
    /// "<=" | "<" — the grammar-restricted comparison.
    pub op: String,
    pub bound: f64,
}

/// The `promote` field: `shadow { requests, min_delta, approve, source }`
/// — the №1120 typed WORDS ride (`shadow_source_literal`), but the
/// block shape is the promote's OWN (the standalone №1120 shadow stays
/// source-only — its pin holds). `approve` must be the operator
/// dictionary word (the semantic pin — the I6 unlock vocabulary).
#[derive(Debug, Clone)]
pub struct GatePromote {
    pub requests: Option<u64>,
    pub min_delta: Option<f64>,
    pub approve: Option<String>,
    pub source: Option<ShadowSource>,
}

/// The `budget` field: `{ llm_calls: 500, epochs: 50, wall: 2.hours }` —
/// the caps land in the gate report; the EXECUTION of the budget is
/// №1127 (this naryad transports the declaration).
#[derive(Debug, Clone)]
pub struct GateBudget {
    pub llm_calls: Option<u64>,
    pub epochs: Option<u64>,
    /// The declared literal form, e.g. `"2.hours"` (amount + unit word).
    pub wall: Option<String>,
}

/// `gate Name { target, quality, regression, cost, security, promote,
/// budget }` (№1126, plan RSI §4.1) — the improvement-contract block.
/// The №508 free-order body; the `security` field is REQUIRED and
/// pinned to the literal `audit_pass` at the semantic check (the
/// removal/disabling is impossible — the naryad pin).
#[derive(Debug, Clone)]
pub struct GateDecl {
    pub span: Span,
    pub name: String,
    pub target: Option<String>,
    pub quality: Option<GateQuality>,
    pub regression: Option<GateRegression>,
    pub cost: Option<GateCost>,
    /// The REQUIRED audit verdict — the semantic pin forces the exact
    /// literal `audit_pass` (full check + the №1123/№1124 ratchet).
    pub security: Option<String>,
    pub promote: Option<GatePromote>,
    pub budget: Option<GateBudget>,
}

// ── Memory (M4) ────────────────────────────────────────────────

/// `memorize "fact" with priority=0.9`
#[derive(Debug, Clone)]
pub struct MemorizeDecl {
    pub span: Span,
    pub value: Expr,
    pub priority: f64,
}

/// `forget "query" after 30.days`
#[derive(Debug, Clone)]
pub struct ForgetDecl {
    pub span: Span,
    pub query: Expr,
    pub days: i64,
}

// ── Tool Abstraction (ADR-0054) ──────────────────────────────────────

/// `tool telegram { send(...) -> ... { ... } get_updates(...) -> ... { ... } }`
/// A named group of methods, each compiled as a namespace-isolated pattern.
/// tool.method(args) resolves via QualifiedCall, same as module.pattern().
#[derive(Debug, Clone)]
pub struct ToolDecl {
    pub span: Span,
    /// Tool name (e.g., "telegram", "math_api").
    pub name: String,
    /// Methods inside the tool. Each is effectively a pattern.
    pub methods: Vec<ToolMethod>,
}

/// A single method inside a tool declaration.
/// Structurally identical to a PatternDecl but scoped under a tool namespace.
#[derive(Debug, Clone)]
pub struct ToolMethod {
    pub span: Span,
    /// Method name (e.g., "send", "get_updates").
    pub name: String,
    /// Parameters with types.
    pub params: Vec<Param>,
    /// Return type name.
    pub return_type: String,
    /// Наряд №324: optional effect trail — `⟨io, audit⟩` (ADR-0154 §9).
    pub effects: Option<EffectAnn>,
    /// Method body (list of statements).
    pub body: Vec<Statement>,
}

// ── Conversation Config (ADR-0053) ──────────────────────────────────────

/// `conversation { ttl: 1800  max_messages: 50  compress_after: 20 }`
/// Configures conversation state management for the interpreter.
#[derive(Debug, Clone)]
pub struct ConversationDecl {
    pub span: Span,
    /// Time-to-live in seconds. Default: 1800 (30 minutes).
    /// Conversations inactive longer than this are auto-cleaned.
    pub ttl: u64,
    /// Maximum number of messages per conversation. Default: 50.
    pub max_messages: usize,
    /// After this many messages, older messages are compressed via LLM summarization.
    /// Default: 20.
    pub compress_after: usize,
}

// ── Context Budget (sqz-inspired P3) ────────────────────────────────

/// Token budget for a learnable pattern's LLM call.
/// `context_budget { pattern: "summarize_text", limit: 4096 }`
#[derive(Debug, Clone)]
pub struct ContextBudgetDecl {
    pub span: Span,
    /// Name of the learnable pattern this budget applies to.
    pub pattern_name: String,
    /// Maximum token count for the prompt. Evaluated at runtime.
    /// If None, no limit is enforced (budget is informational only).
    pub limit: Option<f64>,
}

// ── Type Alias (Наряд №119) ────────────────────────────────────────

/// `type Token = Secret` — creates an opaque alias for an existing type.
/// The alias inherits all semantics of the target type (e.g. Secret protection).
#[derive(Debug, Clone)]
pub struct TypeAliasDecl {
    pub span: Span,
    /// The alias name being defined (e.g. "Token").
    pub alias: String,
    /// The target type name (e.g. "Secret").
    pub target: String,
}

// ── Reflex declaration (Наряд №178, ADR-0114) ──────────────────────

/// `reflex Name { input: embedding(dim) layers: [...] labels: [...] seed: N }`
#[derive(Debug, Clone)]
pub struct ReflexDecl {
    pub span: Span,
    pub name: String,
    pub input_dim: usize,
    pub layers: Vec<ReflexLayerSpec>,
    pub labels: Vec<String>,
    pub seed: u64,
}

// ── Spec declaration (№947, ADR-0223 — W3 §13.12) ───────────────────

/// `spec Name { pattern: ..., prompt: "...", distill_after: N,
/// fallback_if: confidence > 0.7, min_accuracy: 0.85, margin: 0.05 }`
///
/// The code-level declaration of the attestation spec (ADR-0223 §2.1):
/// the fields are the `AttestSpecInput` vocabulary 1:1 (the hash-SSOT
/// record, `src/nn/attest.rs:124` — the canonization does not move, §2.5).
/// `fallback_if` carries (the LHS metric IDENT, the AST compare
/// operator, the threshold) — the metric is validated to be `confidence`
/// at the semantic check (ADR-0223 §2.2 guard 3 — the AttestSpecInput
/// machine truth: the record stores the operator word + value, the
/// runtime fallback gate is confidence-based), and the canonical word
/// conversion is the single compile-time point (`compare_op_word`).
/// Every field optional — `AttestSpecInput`'s `Option`s; no new Value
/// variants (the W1 rule).
#[derive(Debug, Clone)]
pub struct SpecDecl {
    pub span: Span,
    pub name: String,
    pub pattern_name: Option<String>,
    pub prompt: Option<String>,
    pub distill_after: Option<usize>,
    pub fallback_if: Option<(String, CompareOp, f64)>,
    pub min_accuracy: Option<f64>,
    pub margin: Option<f64>,
}

/// A single layer specification in a reflex declaration.
/// e.g. `dense(8, "relu")` → { name: "dense", args: ["8", "relu"] }
#[derive(Debug, Clone)]
pub struct ReflexLayerSpec {
    pub name: String,
    pub args: Vec<String>,
}

// ── reflex_seq declaration (Наряд №183, ADR-0119) ──────────────────

/// `reflex_seq Name { input: embedding(dim) seq_len: L layers: [attention(...)] labels: [...] seed: N }`
///
/// Separate from `ReflexDecl` (Наряд №178) per ADR-0119: a model is
/// EITHER classification (`reflex`, Dense-only, Наряды №177–182) OR
/// sequence (`reflex_seq`, SequenceLayer-only) — mixing the two
/// categories in one declaration is a compile-time error, caught at
/// parse time by routing sequence-only layers through `reflex_seq`.
///
/// `seq_len` is the fixed sequence length the model expects at forward
/// time. (Variable-length sequences are a future-naryad concern; this
/// initial implementation requires the length to be declared upfront,
/// matching how `input_dim` is declared upfront in `ReflexDecl`.)
///
/// Наряд №185: `labels` is REQUIRED for `reflex_seq`. A `reflex_seq`
/// model classifies the WHOLE sequence into one label from a closed
/// set (mean pooling + Dense classification head). Free-form token
/// generation is explicitly out of scope per ADR-0117 — symmetric
/// to the same constraint that already applies to plain `reflex`.
#[derive(Debug, Clone)]
pub struct ReflexSeqDecl {
    pub span: Span,
    pub name: String,
    pub input_dim: usize,
    /// Fixed sequence length — must match input's first dim at forward time.
    pub seq_len: usize,
    /// Layer specs — each must resolve against `SEQUENCE_LAYER_REGISTRY`
    /// at construction time (compile error if a name appears here that
    /// only exists in `LAYER_REGISTRY` — the mixed-category case).
    pub layers: Vec<ReflexLayerSpec>,
    /// Closed label set for the classification head. Required per
    /// Наряд №185 / ADR-0117 §3 (closed-set constraint symmetric with
    /// plain `reflex`). Empty list is a parse-time error, not silently
    /// accepted.
    pub labels: Vec<String>,
    pub seed: u64,
}

// ── reflex_gen declaration (Наряд №193, ADR-0120) ────────────────

/// `reflex_gen Name { input: embedding(dim) vocab_size: V layers: [...] seed: N }`
///
/// Text generation model — open-ended autoregressive decoding, NOT
/// closed-set classification. Projects to `vocab_size` logits per
/// position, uses KV-cache for O(N) generation.
///
/// Per ADR-0120: tokenization is out of scope. `reflex_generate`
/// operates on pre-tokenized integer sequences (Vec<u32> token IDs).
#[derive(Debug, Clone)]
pub struct ReflexGenDecl {
    pub span: Span,
    pub name: String,
    pub input_dim: usize,
    /// Vocabulary size — number of token IDs the model can output.
    /// Final layer projects to this many logits (not labels.len()).
    pub vocab_size: usize,
    /// Layer specs — resolve against SEQUENCE_LAYER_REGISTRY (same
    /// as reflex_seq). Typically transformer_block layers.
    pub layers: Vec<ReflexLayerSpec>,
    pub seed: u64,
}

/// Usage policy for a `vision { }` declaration (Наряд №238, Vision R4.1).
///
/// ADR-0122 §3 (explicit non-scope: NCII) + ADR-0125 (provenance gates):
/// the policy field makes honest use explicit at the language level.
/// R4.1 carries exactly one value — `safe`.
///
/// Наряд №241 (R5, Block 3.1): the field is OPTIONAL on the parser —
/// ADR-0125 (Accepted 2026-09-07, ДО R4.1) is the SSOT and says
/// "`vision { }` block without `policy:` — warning". A missing policy is
/// not a parse error anymore: it parses as `None`, the audit emits the
/// `VISION_POLICY_MISSING` Warning, and the provenance manifest records
/// the honest marker `"policy": "unspecified"`. All other six fields
/// remain required (loud parse errors, no silent defaults).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionPolicy {
    /// `policy: safe` — the only policy value in R4.1.
    Safe,
}

/// VRAM/compute profile for a `vision { }` declaration (Наряд №238).
///
/// SSOT = ADR-0124 (L34): `fp16 | fp8 | gguf-q4`. The parser enforces
/// the enum (unknown value = parse error); `gguf-q4` contains a hyphen,
/// which is why the grammar uses `vision_ident_val` (IDENT + '-') instead
/// of bare IDENT.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VisionProfile {
    /// `profile: fp16` — half-precision weights.
    Fp16,
    /// `profile: fp8` — 8-bit quantized weights.
    Fp8,
    /// `profile: gguf-q4` — 4-bit GGUF quantization.
    GgufQ4,
}

/// `vision "name" { model: "..." steps: N width: N height: N seed: N policy: safe profile: fp16 }`
/// (Наряд №238, Vision R4.1; ADR-0122/ADR-0124).
///
/// Field semantics (validated in `src/semantic.rs`):
/// - `model` — must name a model from `crate::vision::KNOWN_VISION_MODELS`
///   (SSOT list; R4.1 = exactly `["z-image-turbo"]`).
/// - `steps` — inference steps, `>= 1`; `8` is the recommended distilled-NFE
///   count (values other than 8 produce a semantic warning, not an error).
/// - `width`/`height` — output size in pixels, multiple of 16, 256..=4096
///   (VAE latent constraint).
/// - `seed` — any `u64`; fixed seed = reproducible output by construction
///   (ADR-0124 determinism contract).
#[derive(Debug, Clone)]
pub struct VisionDecl {
    pub span: Span,
    /// Declaration name — a STRING per plan-pillar §3 (`vision "poster" { … }`).
    pub name: String,
    /// Model id — must be in `KNOWN_VISION_MODELS` (semantic check).
    pub model: String,
    /// Inference steps (>= 1; recommended 8 — distilled NFE).
    pub steps: u32,
    /// Output width in pixels (multiple of 16, 256..=4096).
    pub width: u32,
    /// Output height in pixels (multiple of 16, 256..=4096).
    pub height: u32,
    /// Fixed seed — reproducibility by construction (ADR-0124).
    pub seed: u64,
    /// Usage policy (R4.1: only `safe`).
    /// Наряд №241 (Block 3.1, ADR-0125 SSOT): `None` = the field was
    /// omitted — audit Warning `VISION_POLICY_MISSING`, manifest records
    /// `"policy": "unspecified"`.
    pub policy: Option<VisionPolicy>,
    /// VRAM/compute profile (ADR-0124: fp16 | fp8 | gguf-q4).
    pub profile: VisionProfile,
}

/// Maximum depth for type alias chain resolution to prevent infinite loops.
pub const TYPE_ALIAS_MAX_DEPTH: usize = 10;

/// Build a map of type alias → target type from a list of declarations.
/// Returns (alias_map, errors) where errors contains any cycle or duplicate messages.
pub fn build_type_alias_map(
    declarations: &[Declaration],
) -> (HashMap<String, String>, Vec<String>) {
    let mut map = HashMap::new();
    let mut errors = Vec::new();
    for decl in declarations {
        if let Declaration::TypeAlias(ta) = decl {
            if map.contains_key(&ta.alias) {
                errors.push(format!("duplicate type alias: {}", ta.alias));
            } else {
                map.insert(ta.alias.clone(), ta.target.clone());
            }
        }
    }
    // Detect cycles by attempting to resolve each alias
    let aliases: Vec<String> = map.keys().cloned().collect();
    for alias in &aliases {
        if let Err(e) = resolve_type_alias(&map, alias) {
            if !errors.iter().any(|err| err.contains(alias)) {
                errors.push(e);
            }
        }
    }
    (map, errors)
}

/// Resolve a type name through alias chains.
/// Returns the final concrete type name, or an error if a cycle is detected.
pub fn resolve_type_alias(
    aliases: &HashMap<String, String>,
    type_name: &str,
) -> Result<String, String> {
    let mut current = type_name.to_string();
    for _ in 0..TYPE_ALIAS_MAX_DEPTH {
        if let Some(target) = aliases.get(&current) {
            current = target.clone();
        } else {
            return Ok(current);
        }
    }
    Err(format!("cyclic type alias: {} (depth exceeded)", type_name))
}

// ── Learnable Pattern (M3) ────────────────────────────────────────────

/// Context mode for learnable pattern context auto-loading (ADR-0046).
/// Controls how relevant memories are injected into the system prompt.
#[derive(Debug, Clone)]
pub enum ContextMode {
    /// No context loading — default for backward compatibility.
    None,
    /// Auto mode: recall(first_param_value, limit=5).
    /// Uses the first parameter's runtime value as the recall query.
    Auto,
    /// Explicit recall with query expression and optional limit.
    /// `context: recall(text, limit=5)` → Recall(Expr::Ident { name: "text", span: Span::unknown() }, Some(5))
    Recall(Expr, Option<usize>),
    /// Static string literal: prepended as-is to the prompt.
    /// `context: "Always respond in Russian"` → Literal("Always respond in Russian")
    Literal(String),
}

/// Context strategy for learnable pattern context compression (ADR-0055).
/// Controls how recalled context is processed before injection.
#[derive(Debug, Clone, PartialEq)]
pub enum ContextStrategy {
    /// No context modification — default for backward compatibility.
    None,
    /// Recall and inject top-N results as-is (existing behavior).
    Auto,
    /// Recall top-N results; if total size exceeds max_context_tokens,
    /// call LLM to compress/summarize the context before injection.
    Compress,
}

/// `learnable pattern Classify(text: String) -> Category {
///   prompt: "Классифицируй сообщение: question | complaint | greeting"
///   context: recall(text, limit=5)   // optional
///   context: auto                    // optional — recall(first_param, limit=5)
///   context: none                    // optional — explicit no context (default)
///   context: "Always respond in Russian"  // optional — static context literal
///   max_tokens: 4000                 // optional
///   cache: true                      // optional — enable LLM response caching
///   cache_ttl: 60.minutes            // optional — time-to-live for cached responses
///   model: "haiku"                   // optional — per-pattern model override (ADR-0048)
///   context_strategy: compress        // optional — context compression mode (ADR-0055)
///   max_context_tokens: 2000          // optional — max tokens for context before compression
///   conversation: current            // optional — conversation binding (ADR-0053)
/// }`
#[derive(Debug, Clone)]
pub struct LearnablePatternDecl {
    pub span: Span,
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: String,
    pub prompt: String,
    /// Optional context auto-loading mode.
    /// - None: no context (default, backward compatible)
    /// - Auto: recall(first_param, limit=5)
    /// - Recall(query_expr, limit): explicit recall
    /// - Literal(string): static text prepended to prompt
    pub context: Option<ContextMode>,
    /// Optional context compression strategy (ADR-0055).
    /// - None: no compression (default, backward compatible)
    /// - Auto: inject recalled facts as-is
    /// - Compress: compress facts via LLM if they exceed max_context_tokens
    pub context_strategy: ContextStrategy,
    /// Optional max context tokens for compression threshold (ADR-0055).
    /// When context_strategy is Compress and the recalled context exceeds
    /// this many estimated tokens, the context is compressed via LLM.
    /// Default: 2000.
    pub max_context_tokens: usize,
    /// Optional max_tokens for LLM backend.
    pub max_tokens: Option<u32>,
    /// Enable LLM response caching. When true, identical (prompt + args) calls
    /// return cached response without hitting the LLM backend.
    pub cache: bool,
    /// Cache time-to-live in seconds. Default 3600 (1 hour) when cache is enabled.
    pub cache_ttl: u64,
    /// Наряд №273 (ADR-0135): semantic cache — on an exact-hash miss, embed the
    /// input and hit the cached response whose stored embedding is cosine-close
    /// (≥ cache_threshold). Requires persistence (loud config error otherwise):
    /// in-memory vectors are deliberately not kept. Default false —
    /// back-compatible with ADR-0047.
    pub cache_semantic: bool,
    /// Наряд №273 (ADR-0135): cosine threshold for cache_semantic hits.
    /// Default 0.92 — deliberately high (false-hit anti-risk); 0 < t <= 1.
    pub cache_threshold: f64,
    /// Optional per-pattern model override (ADR-0048).
    /// When set, this model name is passed to the LLM backend instead of
    /// the global METALOGOS_LLM_MODEL. Used for cost-aware routing.
    pub model: Option<String>,
    /// Optional conversation binding (ADR-0053).
    /// When set (e.g., `conversation: current`), the learnable pattern
    /// automatically injects conversation history as multi-turn messages.
    pub conversation: Option<String>,
    /// Наряд №181 (ADR-0117): distillation target — the name of a `reflex`
    /// declaration this pattern distills its LLM traffic into.
    /// None = no distillation (default, backward-compatible LLM-only path).
    /// Some("X") = enable TEACHING→DISTILLED cycle with reflex X.
    pub distill_to: Option<String>,
    /// Наряд №181: minimum number of accumulated examples before training
    /// the reflex head. While count < distill_after, pattern stays in
    /// TEACHING mode (calls LLM, records each example).
    pub distill_after: usize,
    /// Наряд №181: confidence threshold below which DISTILLED mode falls
    /// back to LLM. Form: (operator, threshold_value).
    /// E.g. `fallback_if: confidence < 0.85` → (Lt, 0.85).
    /// None = no fallback (always return local prediction once DISTILLED).
    pub fallback_if: Option<(CompareOp, f64)>,
    /// №456: the minimum holdout accuracy required before the distill
    /// switch is allowed (`distill_min_accuracy: <float>`). None in the
    /// AST → the runtime default 0.85 applies (the DistillConfig carries
    /// the resolved value).
    pub distill_min_accuracy: Option<f64>,
    /// №485: the required accuracy MARGIN over the majority baseline —
    /// a model that only predicts the most-frequent class must NOT pass
    /// the holdout gate even when its raw accuracy clears min_accuracy.
    /// None in the AST = the 0.05 default applies at the runtime site.
    pub distill_margin: Option<f64>,
    /// Наряд №324: optional effect trail — `⟨io, audit⟩` (ADR-0154 §9).
    /// A learnable pattern is an LLM source by construction ({io}); the
    /// trail, when declared, gates what its CALLERS may assume.
    pub effects: Option<EffectAnn>,
    /// Наряд №1122 (issue #2334, ADR-0240 §2): the parse-time capture of
    /// the declaration's own source text (`pair.as_span().as_str()`,
    /// trailing whitespace trimmed) — the reification SSOT for the
    /// read-only `pattern_source` builtin. ONE fill point (the parser):
    /// both lanes copy the SAME string into their compiled records
    /// (`CompiledLearnable.source` / `CompiledLearnableInfo.source`), so
    /// TW/VM parity is byte-identical by construction and repeated
    /// calls are deterministic. Read-only: nothing ever writes back.
    pub source: String,
}

/// №1122 (issue #2334, ADR-0154): the value label of a learnable
/// pattern's reified source — the componentwise JOIN of its parameter
/// label annotations (the taint of the source must not be lost by the
/// reification: a pattern that consumes `String<private>` re-exports a
/// `private`-carrying source string). ONE shared function over the AST
/// decl: the TW lane and the VM compiler call it at their declaration
/// sites, so both lanes store byte-identical canonical Display strings.
/// No annotation anywhere → the bottom (`public, trusted`) — an
/// unannotated pattern is not a taint source (the source_return_label
/// doctrine, №952).
pub fn learnable_pattern_label(params: &[Param]) -> String {
    let mut joined = crate::labels::Label::bottom();
    for p in params {
        if let Some(ann) = &p.label {
            if let Ok(l) = crate::labels::Label::parse(&ann.raw) {
                joined = joined.join(&l);
            }
        }
    }
    joined.to_string()
}

// Наряд №181: extend the existing CompareOp (defined at line 635) with
// a `compare` method for runtime evaluation in fallback_if checks.
// We add it here as an impl block instead of modifying the original
// enum definition — keeps the diff localized.
impl CompareOp {
    /// Apply the operator to two f64 values (Наряд №181: used by
    /// `fallback_if: confidence OP value` in distillation logic).
    pub fn compare(self, lhs: f64, rhs: f64) -> bool {
        match self {
            CompareOp::Gt => lhs > rhs,
            CompareOp::Lt => lhs < rhs,
            CompareOp::Ge => lhs >= rhs,
            CompareOp::Le => lhs <= rhs,
            CompareOp::Eq => lhs == rhs,
            CompareOp::Ne => lhs != rhs,
        }
    }
}

// ── Pattern (M1, unchanged) ─────────────────────────────────────────

#[derive(Debug, Clone)]
pub struct PatternDecl {
    pub span: Span,
    pub name: String,
    pub params: Vec<Param>,
    pub return_type: String,
    /// Наряд №324 (ADR-0154 §9): optional effect trail — `⟨io, audit⟩`.
    /// `None` = not declared: the gate does not apply to this pattern
    /// (zero delta for existing programs).
    pub effects: Option<EffectAnn>,
    pub body: Vec<Statement>,
}

#[derive(Debug, Clone)]
pub struct Param {
    pub span: Span,
    pub name: String,
    pub type_name: String,
    /// Наряд №322 (ADR-0154): optional label annotation — the raw text
    /// between `<` and `>` (e.g. `"private, untrusted"`). `type_name`
    /// stays the bare type ("String") — semantic analysis validates the
    /// annotation via `crate::labels::Label::parse`.
    pub label: Option<LabelAnn>,
}

/// A label annotation as written in source (`String<private>`).
/// Deliberately unvalidated at parse time — the grammar guarantees the
/// word-list SHAPE (bare words and `consent(...)` parts), semantic
/// analysis parses the words via `labels::Label::parse` and reports
/// unknown words with this span (Наряд №322 task 2). This split keeps
/// the word table in one place and makes the semantic validation
/// reachable and testable (no dead code).
#[derive(Debug, Clone)]
pub struct LabelAnn {
    pub span: Span,
    /// Raw annotation body, e.g. `"private, untrusted, consent(gdpr)"`.
    pub raw: String,
}

// ── Effect trail (Наряд №324, ADR-0154 §9) ─────────────────────

/// A named effect a pattern body can perform (closed set, №324):
/// - `Io` — data crosses the expression boundary (№316 `Source`/`Sink`
///   builtins: network, files, env, clock, LLM calls, channels, print);
/// - `Audit` — a persistent, auditable write (Sink builtins with a
///   non-pure reversibility — state/db/file/memory writes, delivery —
///   plus the `memorize`/`forget`/`relate` statements).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Effect {
    Io,
    Audit,
    /// Directed audio INPUT (№352, ADR-0174 §3.1): the audio flows INTO
    /// the program (STT-class surfaces). A pattern using a direction it
    /// did not declare is a COMPILE error (the №324 trail gate).
    Listen,
    /// Directed audio OUTPUT (№352, ADR-0174 §3.1): the audio flows OUT
    /// of the program (TTS-class surfaces).
    Speak,
}

impl Effect {
    /// Canonical word (ADR-0154 §9).
    pub fn word(self) -> &'static str {
        match self {
            Effect::Io => "io",
            Effect::Audit => "audit",
            Effect::Listen => "listen",
            Effect::Speak => "speak",
        }
    }

    /// Parse one effect word; `None` for anything unknown — the caller
    /// turns that into a loud semantic error.
    pub fn parse_word(word: &str) -> Option<Effect> {
        match word {
            "io" => Some(Effect::Io),
            "audit" => Some(Effect::Audit),
            "listen" => Some(Effect::Listen),
            "speak" => Some(Effect::Speak),
            _ => None,
        }
    }
}

/// A set of effects: `BTreeSet` for a deterministic display order
/// (`audit, io`), join = union (a body that does more can only grow).
pub type EffectSet = std::collections::BTreeSet<Effect>;

/// Renders as `⟨io, audit⟩` (canonical word order, BTreeSet order).
pub fn format_effect_set(effects: &EffectSet) -> String {
    let words: Vec<&str> = effects.iter().map(|e| e.word()).collect();
    format!("⟨{}⟩", words.join(", "))
}

/// The declared effect trail in a signature — `pattern P(...) -> T ⟨io, audit⟩`.
/// Deliberately unvalidated at parse time — the grammar guarantees the
/// SHAPE (a comma list of bare words inside `⟨…⟩`), semantic analysis
/// validates the WORDS (only `io`/`audit` exist) with the annotation's
/// span — same division of labor as `LabelAnn` (№322).
#[derive(Debug, Clone)]
pub struct EffectAnn {
    pub span: Span,
    /// Raw trail body, e.g. `"io, audit"`; empty string for `⟨⟩` (the
    /// pure/zero-effect declaration).
    pub raw: String,
}

#[derive(Debug, Clone)]
pub enum Statement {
    LetBinding {
        name: String,
        value: Expr,
        mutable: bool,
        span: Span,
        // №1027 (M1-6b): the optional type+label annotation —
        // `let x: String<public, untrusted> = ...`. Both are None for the
        // unannotated let (the corpus default); the label words are
        // validated in the semantic layer (the LabelAnn split, №322 task
        // 2), and the annotation may only STRENGTHEN the actual label
        // (the downgrade is a loud semantic error, №1027).
        type_name: Option<String>,
        label_ann: Option<LabelAnn>,
    },
    Assign {
        name: String,
        value: Expr,
        span: Span,
    },
    Each {
        variable: String,
        iterable: Expr,
        body: Vec<Statement>,
        span: Span,
    },
    /// `each i, item in list { ... }` — iteration with index (Наряд №17.3)
    EachWithIndex {
        index_var: String,
        item_var: String,
        iterable: Expr,
        body: Vec<Statement>,
        span: Span,
    },
    While {
        condition: Expr,
        body: Vec<Statement>,
        span: Span,
    },
    /// Block-style if: `if expr { stmts } else if expr { stmts } else { stmts }` (v0.5.0)
    IfElseBlock {
        condition: Expr,
        then_body: Vec<Statement>,
        else_ifs: Vec<(Expr, Vec<Statement>)>,
        else_body: Option<Vec<Statement>>,
        span: Span,
    },
    /// Single-branch if-then (no else): `if expr then { stmts }` (Phase 7.7)
    IfThen {
        condition: Box<Expr>,
        body: Vec<Statement>,
        span: Span,
    },
    Return {
        value: Expr,
        span: Span,
    },
    /// Bare expression statement: `respond("ok")`, `http_post(...)` etc.
    /// The expression is evaluated for side effects; result is discarded unless in route context.
    ExprStmt {
        expr: Expr,
        span: Span,
    },
    /// Match statement: `match expr { "val" then { stmts } ... else { stmts } }` (Наряд №14)
    /// Supports: exact string, starts_with, contains, comparison arms.
    Match {
        scrutinee: Expr,
        arms: Vec<MatchArm>,
        else_body: Option<Vec<Statement>>,
        span: Span,
    },
    /// Break: exit the innermost each/while loop (Наряд №17)
    Break,
    /// Continue: skip to the next iteration of the innermost each/while loop (Наряд №17)
    Continue,
    /// Наряд №266: `memorize <expr> [with priority=F]` as a STATEMENT inside
    /// pattern/route/hook/tool/test bodies. Same payload and semantics as the
    /// top-level `Declaration::Memorize` (session memory write).
    Memorize(MemorizeDecl),
    /// Наряд №266: `forget <expr> after N.days` as a statement — same payload
    /// and semantics as the top-level `Declaration::Forget` (memory expiry).
    Forget(ForgetDecl),
    /// Наряд №266: `relate <expr> to <expr> as "<relation>"` as a statement —
    /// same payload and semantics as the top-level `Declaration::Relate`
    /// (knowledge-graph edge).
    Relate(RelateDecl),
}

impl Statement {
    /// Returns the source span of this statement (Наряд №392: the deny
    /// analyzer reports exhaustive-match errors at the Match statement).
    pub fn span(&self) -> &Span {
        match self {
            Statement::LetBinding { span, .. }
            | Statement::Assign { span, .. }
            | Statement::Each { span, .. }
            | Statement::EachWithIndex { span, .. }
            | Statement::While { span, .. }
            | Statement::IfElseBlock { span, .. }
            | Statement::IfThen { span, .. }
            | Statement::Return { span, .. }
            | Statement::ExprStmt { span, .. }
            | Statement::Match { span, .. } => span,
            Statement::Break | Statement::Continue => {
                static UNKNOWN: std::sync::OnceLock<Span> = std::sync::OnceLock::new();
                UNKNOWN.get_or_init(Span::unknown)
            }
            Statement::Memorize(m) => &m.span,
            Statement::Forget(f) => &f.span,
            Statement::Relate(r) => &r.span,
        }
    }
}

/// A single match arm: pattern + body.
/// Supports exact string, starts_with, contains, and comparison operators.
#[derive(Debug, Clone)]
pub enum MatchArm {
    /// `"literal" then { stmts }`
    Exact(String, Vec<Statement>),
    /// `starts_with "prefix" then { stmts }`
    StartsWith(String, Vec<Statement>),
    /// `contains "substr" then { stmts }`
    Contains(String, Vec<Statement>),
    /// `> expr then { stmts }`, `>= expr then { stmts }`, etc.
    Compare(CompareOp, Expr, Vec<Statement>),
}

impl MatchArm {
    /// The arm's body statements (shared by TW and VM execution paths).
    pub fn body(&self) -> &[Statement] {
        match self {
            MatchArm::Exact(_, b)
            | MatchArm::StartsWith(_, b)
            | MatchArm::Contains(_, b)
            | MatchArm::Compare(_, _, b) => b,
        }
    }

    /// №369: the SHARED arm-matching predicate — the single source of truth
    /// used by BOTH the TW interpreter and the bytecode VM, so the two
    /// backends cannot drift. Exact/starts_with/contains compare the
    /// scrutinee's Display string form; compare arms use numeric-first,
    /// string-fallback value comparison (the historical TW `compare_values`).
    /// `threshold` is only consulted by Compare arms.
    pub fn matches_value(&self, scrutinee: &Value, threshold: &Value) -> bool {
        let s = format!("{}", scrutinee);
        match self {
            MatchArm::Exact(v, _) => s == *v,
            MatchArm::StartsWith(p, _) => s.starts_with(p.as_str()),
            MatchArm::Contains(sub, _) => s.contains(sub.as_str()),
            MatchArm::Compare(op, _, _) => Self::compare_values(scrutinee, op, threshold),
        }
    }

    /// №369: shared comparison semantics (moved verbatim from the TW
    /// interpreter — numeric first via `as_float`, string fallback via
    /// Display). Total: never errors; the old `unwrap_or_default()` call
    /// site could only produce `false` on an Err that could not happen.
    pub fn compare_values(left: &Value, op: &CompareOp, right: &Value) -> bool {
        // Try numeric comparison first
        let left_f = left.as_float().ok();
        let right_f = right.as_float().ok();
        if let (Some(lf), Some(rf)) = (left_f, right_f) {
            return match op {
                CompareOp::Gt => lf > rf,
                CompareOp::Lt => lf < rf,
                CompareOp::Ge => lf >= rf,
                CompareOp::Le => lf <= rf,
                CompareOp::Eq => lf == rf,
                CompareOp::Ne => lf != rf,
            };
        }
        // Fall back to string comparison
        let ls = format!("{}", left);
        let rs = format!("{}", right);
        match op {
            CompareOp::Eq => ls == rs,
            CompareOp::Ne => ls != rs,
            CompareOp::Gt => ls > rs,
            CompareOp::Lt => ls < rs,
            CompareOp::Ge => ls >= rs,
            CompareOp::Le => ls <= rs,
        }
    }
}

// ── Flow (M1 + M2 branching) ────────────────────────────────────────
// Pipeline is a simple list of step names; branch definitions are
// separate named blocks that appear after the pipeline line.
// ADR-0056: checkpoint("name") markers save flow state at that point.

#[derive(Debug, Clone)]
pub struct FlowDecl {
    pub span: Span,
    pub name: String,
    pub input_type: String,
    pub source: Expr,
    /// Pipeline step names (e.g. ["Classify"] from `-> Classify` in pipeline)
    pub pipeline: Vec<String>,
    /// Named branch definitions: (step_name, [Branch])
    pub branch_defs: Vec<(String, Vec<Branch>)>,
    /// ADR-0056: Checkpoint markers — maps checkpoint name to the pipeline step index
    /// AFTER which the checkpoint fires. E.g., checkpoint("mid") after Step1
    /// with pipeline ["Step1", "Step2"] → checkpoints = {"mid": 0}
    pub checkpoints: HashMap<String, usize>,
    /// №967 (gh#1954, ADR-0154 §13.8 п.2 — form (а)): the CHECKABLE idiom
    /// claim on the pipeline terminator — `-> output<public, untrusted>`.
    /// The declaration names the INTEGRITY display intent (model, remote
    /// or own-file data printed on purpose); it never waives the
    /// confidentiality half (№965) — a declared conf word other than
    /// `public` is the loud §12.2 mismatch error, and a declared set
    /// weaker than the computed edge is refused (the annotation cannot
    /// become a silencer).
    pub output_ann: Option<LabelAnn>,
}

#[derive(Debug, Clone)]
pub struct Branch {
    pub span: Span,
    pub label: String,
    pub condition: BranchCondition,
    pub target: String,
}

/// Condition inside a flow branch: `m.urgency > 0.8`
#[derive(Debug, Clone)]
pub struct BranchCondition {
    pub span: Span,
    pub target: Expr,
    pub field: String,
    pub op: CompareOp,
    pub threshold: Expr,
}

// ── Expressions ─────────────────────────────────────────────────────

#[derive(Debug, Clone)]
pub enum Expr {
    StringLit {
        value: String,
        span: Span,
    },
    FloatLit {
        value: f64,
        span: Span,
    },
    BoolLit {
        value: bool,
        span: Span,
    },
    Ident {
        name: String,
        span: Span,
    },
    FieldAccess {
        object: Box<Expr>,
        field: String,
        span: Span,
    },
    FnCall {
        name: String,
        args: Vec<Expr>,
        span: Span,
    },
    /// Qualified call: `module.function(args)` — resolved through namespace imports.
    QualifiedCall {
        module: String,
        function: String,
        args: Vec<Expr>,
        span: Span,
    },
    BinaryOp {
        left: Box<Expr>,
        op: BinOp,
        right: Box<Expr>,
        span: Span,
    },
    IfElse {
        condition: Box<Expr>,
        then_branch: Box<Expr>,
        else_branch: Box<Expr>,
        span: Span,
    },
    List {
        items: Vec<Expr>,
        span: Span,
    },
    /// Index access: `list[index]` or `struct["field"]` (v0.5.0)
    IndexAccess {
        object: Box<Expr>,
        index: Box<Expr>,
        span: Span,
    },
    /// Struct literal: `{key: val, ...}` — creates a Struct value inline
    StructLit {
        fields: HashMap<String, Expr>,
        span: Span,
    },
    /// Block if/else as expression: `if cond { stmts } else { stmts }` (Наряд №14 P0-3)
    /// Value is the last expression in the matched branch. Returns Unit if no non-Unit expr.
    BlockIfElse {
        condition: Box<Expr>,
        then_body: Vec<Statement>,
        else_ifs: Vec<(Box<Expr>, Vec<Statement>)>,
        else_body: Option<Vec<Statement>>,
        span: Span,
    },
    /// Match as expression: `let x = match y { ... }` (№173b grammar, №369 semantics).
    /// Value is the last expression of the matched arm's body (REFERENCE §Match:
    /// "Match returns the value of the last expression in the selected arm").
    /// Unit when nothing matched and there is no else. Arms are preserved
    /// end-to-end so both backends (TW + VM) execute identical semantics.
    MatchExpr {
        scrutinee: Box<Expr>,
        arms: Vec<MatchArm>,
        else_body: Option<Vec<Statement>>,
        span: Span,
    },
    /// Try expression: `try expr` — returns Unit on error instead of propagating (Наряд №14 P1-4)
    Try {
        expr: Box<Expr>,
        span: Span,
    },
    /// Наряд №332 (ADR-0164 §7.4): HandleSource — `source <origin>`.
    /// Produces a perception handle bound to a DECLARED origin
    /// (kinds camera | file; generation handles come from Lift+ProvBind
    /// or vision_generate's manifest). Legal only as a binding
    /// initializer (the origin rule needs a trackable construction site).
    HandleSource {
        origin: String,
        span: Span,
    },
    /// Наряд №332 (ADR-0164 §7.4): ProvBind — `from <origin> <construction>`.
    /// Binds the provenance of a NEWLY constructed media handle to a
    /// declared origin; the Lift node (media_store_*) is legal ONLY
    /// under this bind (the origin-chain rule).
    ProvBind {
        origin: String,
        inner: Box<Expr>,
        span: Span,
    },
}

#[derive(Debug, Clone, Copy)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Gt,
    Lt,
    Ge,
    Le,
    Eq,
    Ne,
    And,
    Or,
}

impl fmt::Display for BinOp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BinOp::Add => write!(f, "+"),
            BinOp::Sub => write!(f, "-"),
            BinOp::Mul => write!(f, "*"),
            BinOp::Div => write!(f, "/"),
            BinOp::Gt => write!(f, ">"),
            BinOp::Lt => write!(f, "<"),
            BinOp::Ge => write!(f, ">="),
            BinOp::Le => write!(f, "<="),
            BinOp::Eq => write!(f, "=="),
            BinOp::Ne => write!(f, "!="),
            BinOp::And => write!(f, "and"),
            BinOp::Or => write!(f, "or"),
        }
    }
}

impl Expr {
    /// Returns the source span of this expression.
    pub fn span(&self) -> &Span {
        match self {
            Expr::StringLit { span, .. }
            | Expr::FloatLit { span, .. }
            | Expr::BoolLit { span, .. }
            | Expr::Ident { span, .. }
            | Expr::FieldAccess { span, .. }
            | Expr::FnCall { span, .. }
            | Expr::QualifiedCall { span, .. }
            | Expr::BinaryOp { span, .. }
            | Expr::IfElse { span, .. }
            | Expr::List { span, .. }
            | Expr::IndexAccess { span, .. }
            | Expr::HandleSource { span, .. }
            | Expr::ProvBind { span, .. }
            | Expr::StructLit { span, .. }
            | Expr::BlockIfElse { span, .. }
            | Expr::MatchExpr { span, .. }
            | Expr::Try { span, .. } => span,
        }
    }
}

// ── Opaque type markers (used by semantic analysis) ──────────────────

/// Types that are opaque: cannot be printed, concatenated, or converted to String.
/// Used by semantic analysis to enforce security constraints.
pub const OPAQUE_TYPES: &[&str] = &[
    "Html",      // Phase 6.2: type-safe HTML, XSS prevention
    "Query",     // Phase 6.3: parameterized SQL, injection prevention
    "Secret",    // Phase 6.4: opaque secret (env vars, passwords)
    "Encrypted", // Phase 6.4: encrypted data
    "Hash",      // Phase 6.4: password hash (argon2)
    "Session",   // Phase 6.5: server session data
];

/// Check if a type name is an opaque type.
pub fn is_opaque_type(type_name: &str) -> bool {
    OPAQUE_TYPES.contains(&type_name)
}
