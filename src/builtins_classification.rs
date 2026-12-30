// ── Builtin classification: role × label × reversibility (Наряд №316) ──
//
// SSOT static map for ALL registered builtins (устав §11 Шаг 3, план v2
// §13.2 шаг 0.3, §16.2). Authored by scripts/gen_classification.py from
// its curated table; the REFERENCE.md classification block is generated
// FROM this map. Tests in this module enforce: coverage 100% of
// BUILTIN_REGISTRY, uniqueness, no extras, rationale on every non-Pure.
//
// Role semantics:
// - Pure   — deterministic compute on in-program values (no ingress/egress,
//            no persistent-state effect). Parsing already-present bytes is
//            Pure.
// - Source — brings data from beyond the expression boundary INTO the
//            program: external services, files, env, wall clock, entropy,
//            AND the runtime's own persistent stores (state reads carry
//            provenance).
// - Lift   — raises the clearance of its input for further flow: taint
//            sanitizers (redact/render/escape_*, the audit.rs vocabulary)
//            and one-way de-identifiers (hash_password, encrypt, digests).
// - Sink   — sends data beyond the expression boundary OUT: public
//            channels, network delivery, persistent state writes, host
//            effects.
//
// Label semantics (default_label — the clearance of data at the builtin's
// boundary by default; №316 proposal, refined by the Фаза 1 label-checker):
// - Public   — safe for public channels (sanitized outputs, stdout)
// - Internal — program/user data inside the perimeter (local files, DB,
//              persistent stores, untrusted user input)
// - Secret   — secrets and biometrics (env/secret, keys, plaintext
//              credentials, voiceprints — GDPR Art. 9)
// - Network  — data crossing the network boundary (external services)
//
// Reversibility semantics (the EFFECT, not the function):
// - Pure         — no external effect to undo (local compute)
// - Reversible   — external/persistent effect that CAN be undone
// - Irreversible — external/persistent effect that CANNOT be undone
//                  (delivery, host exec, destructive deletes)

/// Data-clearance label at the builtin boundary (№316 proposal;
/// refined by the Фаза 1 label-checker per план v2 §16.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    Public,
    Internal,
    Secret,
    Network,
}

impl Label {
    pub fn as_str(&self) -> &'static str {
        match self {
            Label::Public => "public",
            Label::Internal => "internal",
            Label::Secret => "secret",
            Label::Network => "network",
        }
    }
}

/// Data-flow role of a builtin (№316, устав §11 Шаг 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Pure,
    Source,
    Lift,
    Sink,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Pure => "pure",
            Role::Source => "source",
            Role::Lift => "lift",
            Role::Sink => "sink",
        }
    }
}

/// Undoability of the builtin's external effect (№316).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reversibility {
    Pure,
    Reversible,
    Irreversible,
}

impl Reversibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            Reversibility::Pure => "pure",
            Reversibility::Reversible => "reversible",
            Reversibility::Irreversible => "irreversible",
        }
    }
}

/// Classification of one builtin (№316): role × default label ×
/// reversibility + one-sentence rationale for every non-Pure role.
#[derive(Debug, Clone, Copy)]
pub struct BuiltClass {
    pub role: Role,
    pub default_label: Label,
    pub reversibility: Reversibility,
    pub rationale: &'static str,
}

/// One classified registry entry.
#[derive(Debug, Clone, Copy)]
pub struct BuiltClassEntry {
    pub name: &'static str,
    pub class: BuiltClass,
}

/// Classification lookup — linear scan over a small static array; the map
/// is compile-time data, uniqueness is test-enforced.
pub fn classify(name: &str) -> Option<&'static BuiltClass> {
    BUILTIN_CLASSES
        .iter()
        .find(|e| e.name == name)
        .map(|e| &e.class)
}

/// SSOT map: имя → BuiltClass for EVERY registered builtin (№316).
pub static BUILTIN_CLASSES: &[BuiltClassEntry] = &[
    BuiltClassEntry { name: "upper", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "lower", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "len", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "str", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "contains", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "index_of", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "substring", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "char_at", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "starts_with", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "ends_with", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "trim", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "replace", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "split", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "join", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "length", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reverse", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "escape_html", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "HTML-escapes its input — taint-sanitizer per audit.rs (Sanitized)" } },
    BuiltClassEntry { name: "escape_json", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "JSON-escapes its input — sanitizer family of escape_html" } },
    BuiltClassEntry { name: "redact", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "taint-sanitizer — removes Secret taint (mask before sink, ADR-0136; audit.rs redact_result_taint)" } },
    BuiltClassEntry { name: "escape_js", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "JS-escapes its input — sanitizer family of escape_html" } },
    BuiltClassEntry { name: "fuzzy_match", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "strip", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chomp", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "repeat", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pad_left", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pad_right", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "lines", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "words", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "token_count", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "type_of", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "format", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "trim_start", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "trim_end", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "truncate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "slugify", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "word_wrap", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "capitalize", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "title_case", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__trim", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__replace", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__split", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__join", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__abs", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__min", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__max", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__clamp", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__round", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__first", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "__last", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "abs", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "min", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "max", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "clamp", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "round", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "exp", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "ln", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "sqrt", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pow", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "tanh", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "sigmoid", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "softmax", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "random_seed", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "random", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "newline", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "stdin", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended external stdin ingress (registry-only stub)" } },
    BuiltClassEntry { name: "split_tokens", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "if_eq", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "is_string_token", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "db_insert", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "parameterized INSERT into the declared db (the DbAccess lane path, №409/№783; №820 registry sync) — persistent write" } },
    BuiltClassEntry { name: "float", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "to_string", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "to_float", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "print", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "prints to the public stdout channel — SECRET_LEAK semantics (№157), cannot be unsaid" } },
    BuiltClassEntry { name: "read_file", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests external file content into the program (input by provenance)" } },
    BuiltClassEntry { name: "write_file", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "writes persistent local state (undoable by file deletion)" } },
    BuiltClassEntry { name: "append_file", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "appends to persistent local state (undoable by truncation)" } },
    BuiltClassEntry { name: "delete_file", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destroys a local file with no undo path (issue minimum list)" } },
    BuiltClassEntry { name: "file_exists", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads filesystem metadata (state probe)" } },
    BuiltClassEntry { name: "list_dir", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads filesystem directory state" } },
    BuiltClassEntry { name: "exec", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "arbitrary host command execution — external effect on the host that cannot be undone (issue minimum list)" } },
    BuiltClassEntry { name: "exec_argv", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "argv-form of exec — same irreversible host effect" } },
    BuiltClassEntry { name: "git_push", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "pushes to a remote repository — external, non-undoable effect (issue minimum list)" } },
    BuiltClassEntry { name: "mcp_call", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests untrusted MCP tool output — UserInput taint by ADR-0132 D3" } },
    BuiltClassEntry { name: "mcp_list_tools", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external tool metadata over MCP (not tainted per ADR-0132, still external ingress)" } },
    BuiltClassEntry { name: "get", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "push", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "slice", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "zip", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "sort_by", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "filter", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reduce", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dedup", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "condense", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "unique", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chunk", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "sort", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "first", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "last", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "make_list", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "matches_any", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "parse_json", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "json_encode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "json_get", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "has_field", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dict_get", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dict_set", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dict_has", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dict_keys", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dict_values", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "respond", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the HTTP response — public channel, cannot be unsent" } },
    BuiltClassEntry { name: "http_post_stream_open", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "opens the streaming POST — the request leaves the process (the №874 gate, the SSRF pinning, redirect-none); cannot be unsent" } },
    BuiltClassEntry { name: "http_post_stream_next", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "reads the next chunk — the response payload is user-input taint; the byte budget is enforced per read" } },
    BuiltClassEntry { name: "http_post_stream_close", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "releases the stream slot — the summary of the read bytes/chunks" } },
    BuiltClassEntry { name: "log_info", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the info-level record to the process journal — a log line cannot be unsent; the labeled fields refuse [CLEARANCE] (ADR-0228 §2)" } },
    BuiltClassEntry { name: "log_warn", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the warn-level record to the process journal — same lane contract as log_info" } },
    BuiltClassEntry { name: "log_error", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the error-level record to the process journal — same lane contract as log_info" } },
    BuiltClassEntry { name: "metric_counter", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "increments the process metric — the aggregate carries the delta into the journal; no decrement surface, cannot be unsent" } },
    BuiltClassEntry { name: "metric_histogram", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "records one histogram observation — the value enters the aggregate and the journal; cannot be unsent" } },
    BuiltClassEntry { name: "trace_span", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "records one span point in the journal — cannot be unsent; the labeled fields refuse [CLEARANCE]" } },
    BuiltClassEntry { name: "metric_get", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the named process metric aggregate — perimeter data carrying the reserved `internal` word; the release is the explicit №1032 row (ADR-0233)" } },
    BuiltClassEntry { name: "metric_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "lists this process's metric names — the same reserved-word contract, names only, no payloads" } },
    BuiltClassEntry { name: "ws_message", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the inbound WebSocket frame text — UserInput taint (Untrusted by construction; ADR-0227 §4)" } },
    BuiltClassEntry { name: "ws_conn_id", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the server-generated connection id — not attacker-controlled" } },
    BuiltClassEntry { name: "ws_room", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the connection's current room name — server state read" } },
    BuiltClassEntry { name: "ws_join", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "the room membership write — ws_leave undoes it" } },
    BuiltClassEntry { name: "ws_leave", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "clears the room membership" } },
    BuiltClassEntry { name: "ws_send", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the WebSocket frame to the connected peer — the own-channel egress, cannot be unsent (ADR-0227 §4)" } },
    BuiltClassEntry { name: "ws_broadcast", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "writes the WebSocket frame to every connection in the room — cross-peer delivery, cannot be unsent (ADR-0227 §4)" } },
    BuiltClassEntry { name: "job_enqueue", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "the durable enqueue — the payload persists beyond the process (sink_kind memory: the confidential labels and the UNTRUSTED integrity refuse; the №1032 rows judge the user dimension)" } },
    BuiltClassEntry { name: "job_poll", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "claims the oldest pending job — the read-back carries the payload that was Public-gated at the enqueue" } },
    BuiltClassEntry { name: "job_ack", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "settles the claimed job — the !ok path returns it to pending until the DLQ budget exhausts" } },
    BuiltClassEntry { name: "on_job", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "records the handler binding — the loud replace event; the auto-dispatch attaches to this registry" } },
    BuiltClassEntry { name: "job_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the queue snapshot — the ids/statuses/attempts, no payloads" } },
    BuiltClassEntry { name: "job_reap", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "the lease sweep — the expired claims return to pending ([JOB_LEASE_EXPIRED] per job); the returned ids feed the [JOB_ACK_STALE] proof" } },
    BuiltClassEntry { name: "wave_plan", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "wave_report", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "graph_compile", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "respond_html", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "writes the HTTP response as HTML — public channel (escaping contract)" } },
    BuiltClassEntry { name: "respond_html_status", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "№565: the explicit (status, body) HTML response — the same public-channel sink as respond_html (the explicit name is not a bypass)" } },
    BuiltClassEntry { name: "respond_html_doc", class: BuiltClass { role: Role::Sink, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "№565: the explicit (title, body) HTML document response — the same public-channel sink as respond_html (the explicit name is not a bypass)" } },
    BuiltClassEntry { name: "set_header", class: BuiltClass { role: Role::Pure, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "form_data", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted user form input — UserInput taint (№201 vocabulary)" } },
    BuiltClassEntry { name: "json_body", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted request body — UserInput taint" } },
    BuiltClassEntry { name: "query_param", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted request query parameter — UserInput taint" } },
    BuiltClassEntry { name: "request_header", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests the untrusted request header (N2, gh#1211) — UserInput taint" } },
    BuiltClassEntry { name: "html_select", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted HTML, returns the matched elements (N5, gh#1215, ADR-0192) — every result string (tag/text/attrs/html) carries UserInput taint" } },
    BuiltClassEntry { name: "html_text", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted HTML, returns the normalized text (N5, gh#1215, ADR-0192) — the result carries UserInput taint; script/style never contribute" } },
    BuiltClassEntry { name: "html_links", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted HTML, returns absolute http/https links (N5, gh#1215, ADR-0192) — the results carry UserInput taint; other schemes are dropped" } },
    BuiltClassEntry { name: "feed_parse", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted XML (RSS 2.0 / Atom 1.0), returns the feed items (N6, gh#1216, ADR-0192) — every result string carries UserInput taint; DTD/entities are never expanded (XXE-safe by the XML5 grammar)" } },
    BuiltClassEntry { name: "sitemap_parse", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted XML (the urlset / sitemapindex shapes), returns {loc, lastmod} entries (N6, gh#1216, ADR-0192) — the results carry UserInput taint" } },
    BuiltClassEntry { name: "xml_parse", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted XML, returns the general XmlNode tree (N6, gh#1216, ADR-0192) — the results carry UserInput taint; DTD/entities never expanded, the depth/node caps are loud" } },
    BuiltClassEntry { name: "render", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "template render — sanitizer for the escaped positions, conductor for the raw ones ({{{ }}} requires an Html-typed parameter, №685)" } },
    BuiltClassEntry { name: "http_get", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external network data (SSRF-guarded, №130)" } },
    BuiltClassEntry { name: "http_post", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "transmits program data to an external endpoint — cannot be unsent (issue minimum list)" } },
    BuiltClassEntry { name: "http_post_multipart", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "multipart upload to an external endpoint — same egress as http_post" } },
    BuiltClassEntry { name: "http_download", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "ingests remote bytes to a local file (network ingress with a disk side-effect)" } },
    BuiltClassEntry { name: "require", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads and enforces request context (auth/rate precondition state)" } },
    BuiltClassEntry { name: "request_body", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "alias of json_body — untrusted request body ingress" } },
    BuiltClassEntry { name: "web_search", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external search results" } },
    BuiltClassEntry { name: "geo_ip", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external geolocation data" } },
    BuiltClassEntry { name: "weather", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external weather data" } },
    BuiltClassEntry { name: "geo_distance", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "weather_forecast", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external forecast data" } },
    BuiltClassEntry { name: "hash_password", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "one-way de-identification of a password — output is safe for storage (argon2)" } },
    BuiltClassEntry { name: "verify_password", class: BuiltClass { role: Role::Pure, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "verify_provenance", class: BuiltClass { role: Role::Lift, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the tri-state verify over the session provenance store (№1149, issue #2422, ADR-0243 §4): returns the verdict word (ok/tampered/unsigned); a non-OK verdict flags the bytes unverified_provenance in the session origin-digest registry (the db_execute use-site gate consumes) — registry state only, no egress, no external content released" } },
    BuiltClassEntry { name: "ct_eq", class: BuiltClass { role: Role::Pure, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "encrypt", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "ciphertext is safe for untrusted channels — sensitivity lifted (AES-GCM)" } },
    BuiltClassEntry { name: "decrypt", class: BuiltClass { role: Role::Pure, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "generate_key", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "materializes a fresh Secret from CSPRNG entropy" } },
    BuiltClassEntry { name: "base64_encode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "base64_decode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "authenticate", class: BuiltClass { role: Role::Pure, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "session_login", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "creates a session in the process-global registry and records session.create in the Action Ledger (№348, ADR-0172; credentials are NOT verified — no server user-store, loud boundary)" } },
    BuiltClassEntry { name: "session_logout", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "ends the session — removes it from the registry and records session.end (SESSION_UNKNOWN on unknown/ended; №348)" } },
    BuiltClassEntry { name: "session_duty_enter", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "switches the session into duty (background) mode — runtime half of the duty-profile carrier, records session.duty_enter (№348/ADR-0172; the static enforcement is №349)" } },
    BuiltClassEntry { name: "session_duty_exit", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "leaves duty (background) mode, records session.duty_exit (№348/ADR-0172)" } },
    BuiltClassEntry { name: "session_wake", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "enqueues a wake event with a closed source vocabulary (keyword|event|schedule — schedule strictly via the №418 cron payload-dispatch), records session.wake (№348)" } },
    BuiltClassEntry { name: "session_poll_wake", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "dequeues the oldest wake (FIFO) — reads the session's own queue, records session.wake_delivered; Unit when empty (№348)" } },
    BuiltClassEntry { name: "session_interrupt", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "enqueues a typed-priority interrupt (low|normal|high|critical), records session.interrupt (№348/ADR-0172 §4.2)" } },
    BuiltClassEntry { name: "session_take_interrupt", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "takes the highest-priority pending interrupt (FIFO within) — the №352 preemption lever; every take is ledger-recorded so preemption loses no audit (№348)" } },
    BuiltClassEntry { name: "session_clear", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "wipes session state — no undo" } },
    BuiltClassEntry { name: "send_message", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "delivers a message to an external chat — cannot be unsent (issue minimum list)" } },
    BuiltClassEntry { name: "send_photo", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "delivers a photo externally — cannot be unsent (N3)" } },
    BuiltClassEntry { name: "answer_callback_query", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "answers an external callback query" } },
    BuiltClassEntry { name: "edit_message_text", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "edits an already-delivered external message (reversible by further edits)" } },
    BuiltClassEntry { name: "whisper_transcribe", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external transcription of user audio; DUAL: uploads the audio to an external STT provider (№317 corpus)" } },
    BuiltClassEntry { name: "tts_send", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "synthesizes AND delivers audio externally — cannot be unsent (issue minimum list)" } },
    BuiltClassEntry { name: "tts_generate", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests an audio artifact from an external TTS provider; DUAL: transmits the text to the provider (№317 corpus)" } },
    BuiltClassEntry { name: "env", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "ingests environment secrets — Secret taint (audit.rs)" } },
    BuiltClassEntry { name: "env_or", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "env read with an explicit silent default (the _or name carries the semantics, 481) — environment ingest, Secret taint" } },
    BuiltClassEntry { name: "query", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the program's persistent DB (state input with provenance)" } },
    BuiltClassEntry { name: "db_execute", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "arbitrary SQL write against the persistent DB — destructive statements are non-undoable (issue minimum list)" } },
    BuiltClassEntry { name: "pg_connect", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "№1034 opens the EXTERNAL Postgres connection — the DSN env NAME leaves, the value rides the secret lane (ADR-0225 §dsn); replace-the-slot semantics" } },
    BuiltClassEntry { name: "pg_query", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "№1034 reads the EXTERNAL Postgres — rows carry db_private + the schema-joined №1032 user labels (the whole-value posture, ADR-0225 §rows)" } },
    BuiltClassEntry { name: "pg_query_one", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "№1034 the FIRST row of the external read lane — the same labeled posture (empty → the loud refusal, never a silent Unit)" } },
    BuiltClassEntry { name: "pg_exec", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "№1034 arbitrary SQL write against the EXTERNAL Postgres — destructive statements are non-undoable (n52; the shared sink-walk gate)" } },
    BuiltClassEntry { name: "pg_exec_with_grant", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "№1034 the granted write lane — the ledger consumption at the call; the destructive license IS the grant" } },
    BuiltClassEntry { name: "pg_txn", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "№1034 the transaction unit — BEGIN/COMMIT atomic, a mid-way failure rolls back; the per-element destructive scan" } },
    BuiltClassEntry { name: "call_llm", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests untrusted model output (LlmOutput taint, ADR-0117); DUAL: the prompt is transmitted to an external provider — №317 corpus must cover prompt-egress" } },
    BuiltClassEntry { name: "call_claude", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests untrusted model output (LlmOutput taint); DUAL: prompt egress to provider" } },
    BuiltClassEntry { name: "llm_usage", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads LLM usage accounting state" } },
    BuiltClassEntry { name: "llm_failover_events", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the LLM failover event ring (№1062 telemetry; process observability, never program-writable)" } },
    BuiltClassEntry { name: "call_llm_schema", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests schema-validated (still untrusted) model output; DUAL: prompt egress" } },
    BuiltClassEntry { name: "grade_exact", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "grade_rubric", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests untrusted model output (the rubric verdict rides the LlmOutput taint, ADR-0117)" } },
    BuiltClassEntry { name: "dt_cost", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "dt_cost_total", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "skill_read", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests APPROVED skill content through the №1067 registry gate (pending/tampered refuse loudly)" } },
    BuiltClassEntry { name: "sim_search", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the memory corpus as search snippets (the simulated-environment search channel; public containers only, private refused loudly)" } },
    BuiltClassEntry { name: "sim_page", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads one memory-corpus page by id (the full-document channel of the simulated environment; public containers only, unknown id is loud)" } },
    BuiltClassEntry { name: "sim_env_build", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "assembles the environment (registers the process-wide env under its composition-hash id — undoable by process lifetime; the corpus rides the public-only scan gate)" } },
    BuiltClassEntry { name: "sim_env_run", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "runs the deterministic question → agent → grade loop over the built env (the agent re-entry rides the calling engine; the exact grader appends its №1069 trace rows)" } },
    BuiltClassEntry { name: "kv_set", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists to the program KV store (redact-before-persist per ADR-0136 applies)" } },
    BuiltClassEntry { name: "kv_get", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the program KV store — state input" } },
    BuiltClassEntry { name: "kv_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destroys a persisted KV entry — no undo" } },
    BuiltClassEntry { name: "kv_exists", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads KV store state" } },
    BuiltClassEntry { name: "kv_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads KV store state" } },
    BuiltClassEntry { name: "mem_set", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists to long-term memory store" } },
    BuiltClassEntry { name: "mem_get", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads long-term memory store" } },
    BuiltClassEntry { name: "mem_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destroys a memory entry — no undo" } },
    BuiltClassEntry { name: "memorize", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "alias of kv_set — persists to the memory store" } },
    BuiltClassEntry { name: "md_context_read", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads a named section of the context markdown — state input" } },
    BuiltClassEntry { name: "md_context_write", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "atomically upserts a markdown section (tmp+fsync+rename; undoable by file edit; redact-before-persist per ADR-0136 applies)" } },
    BuiltClassEntry { name: "md_journal_append", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "appends to the journal markdown (append-only, fsync; undoable by file edit; redact-before-persist per ADR-0136 applies)" } },
    BuiltClassEntry { name: "md_flush", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "fsync barrier over the touched markdown paths — durability only, no new state" } },
    BuiltClassEntry { name: "recall_top_k", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the backend-local memory store (top-k search; Bug #530 — registered so the VM compiles the name both backends intercept)" } },
    BuiltClassEntry { name: "embed", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "vec_store", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists embeddings into the vector store (ADR-0134)" } },
    BuiltClassEntry { name: "vec_search", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the vector store (KNN state input)" } },
    BuiltClassEntry { name: "recall", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended memory recall — state read" } },
    BuiltClassEntry { name: "memory_open", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "returns the Memory<K> container handle — the ingress of the typed-memory surface; a private open is consent-gated INSIDE (active consent for memory:<subject>, №335 — the db_execute_with_grant capability precedent); records memory.open (№350)" } },
    BuiltClassEntry { name: "memory_put", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "memory_read", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "THE AUDITED READ SINK: public returns String, private returns Secret — print refuses it and redact() (№326/ADR-0136) is the only egress; records memory.read (№350)" } },
    BuiltClassEntry { name: "memory_keys", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "lists the container's keys (metadata only; audited) (№350)" } },
    BuiltClassEntry { name: "memory_provenance", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the derived-from parent keys of one entry — the raw material of the №351 derived graph; records memory.provenance (№350)" } },
    BuiltClassEntry { name: "memory_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "file-egress sink through the io sandbox — private entries REFUSE (MEMORY_REDACT_REQUIRED: №326 is the only private egress path); records memory.export (№350)" } },
    BuiltClassEntry { name: "memory_cascade_preview", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "computes the cascade plan READ-ONLY ({closure, blocked_by}) — the №280 dry-run discipline: preview before any grant is touched; when blocked_by is empty the would-delete set IS the closure; records memory.cascade_preview (№351/ADR-0173 §3.2)" } },
    BuiltClassEntry { name: "memory_retain", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "pins the descendant closure of the key (the CASCADE retain) against cascading forgetting — a retained node inside a forget closure VETOES the whole forget (fail-closed, ADR-0173 §3.3); records memory.retain (№351)" } },
    BuiltClassEntry { name: "memory_release", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "unpins the descendant closure of the key — the surgical idempotent inverse of memory_retain; records memory.release (№351/ADR-0173 §3.3)" } },
    BuiltClassEntry { name: "memory_retained", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "lists the pinned keys of the container (sorted introspection; audited) (№351)" } },
    BuiltClassEntry { name: "memory_forget_cascade", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "THE GRANT-GATED CASCADE FORGET (ADR-0173 §3.4): the ADR-0155 linear action — GRANT_MISSING without a grant, scope memory:forget:<container_id>, grant_use consumption, the post-success irreversible.memory_forget ledger record; delete-class per №316; the delete set is the FULL descendant closure (provenance integrity by construction) and any retained node inside it vetoes the whole forget (MEMORY_RETAIN_PROTECTED)" } },
    BuiltClassEntry { name: "duplex_open", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "opens a duplex channel bound to ONE live session (№348 — SESSION_UNKNOWN otherwise, fail-closed); the priority word is the SESSION ladder (low|normal|high|critical, default normal); the ingress of the barge-in surface; records duplex.open (№352/ADR-0174 §3.3)" } },
    BuiltClassEntry { name: "speak_start", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "starts the SPEAK directed flow — the barge-in engine: same-direction busy refuses (DUPLEX_BUSY), an opposite stream of rank <= incoming is PREEMPTED typed (InterruptedBy; equal wins), a higher-rank opposite refuses (DUPLEX_PREEMPT_DENIED); the text never enters the ledger (digest only); CONSENT-GATED (№428): an active `audio.speak` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.speak_denied`); records duplex.speak_start/preempt/interrupted (№352)" } },
    BuiltClassEntry { name: "listen_start", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "starts the LISTEN directed flow — the symmetric barge-in engine (same-direction DUPLEX_BUSY, opposite preempt typed when rank >= active, DUPLEX_PREEMPT_DENIED otherwise); CONSENT-GATED (№428): an active `audio.listen` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.listen_denied`); records duplex.listen_start/preempt/interrupted (№352)" } },
    BuiltClassEntry { name: "speak_stop", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "ends the active speak stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352)" } },
    BuiltClassEntry { name: "listen_stop", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "ends the active listen stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352)" } },
    BuiltClassEntry { name: "duplex_state", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the channel projection — both stream outcomes (metadata only, no content ever; audited introspection) (№352)" } },
    BuiltClassEntry { name: "device_open", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "opens a SIM device handle over an `embodied-sim` registry record (the ADR-0163 SSOT; EMBODIED_BACKEND_UNKNOWN / EMBODIED_CLASS_MISMATCH otherwise — the contour is sim-only, fail-closed); the ingress of the embodied surface; records embodied.device_open (№355/ADR-0159)" } },
    BuiltClassEntry { name: "bounds_attach", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "attaches (or replaces) the bounds formula on a device profile — the verbatim STL-style text stored OPAQUE (digests only outside the contour; private-by-default state, ADR-0159 §2.4.4); records embodied.bounds_attach (№355)" } },
    BuiltClassEntry { name: "device_state", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "reads the device introspection projection — {id, backend, bounds_present, bounds_digest}; the bounds text itself never surfaces; audited introspection (№355)" } },
    BuiltClassEntry { name: "world_state", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Reversible, rationale: "snapshots the deterministic stage-A world state (step 0) — PRIVATE by default: the handle carries the private label (the Phase-1 lattice) and every materialization surface refuses it (WORLD_STATE_PRIVATE + audit, the №349 consistency); records embodied.world_state (№355/ADR-0159)" } },
    BuiltClassEntry { name: "pose_make", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "constructs a Pose handle — the numeric payload lives in the registry (the ADR-0114 opaque pattern, no geometry in Value); non-finite coordinates refuse loudly (№355)" } },
    BuiltClassEntry { name: "trajectory_make", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "constructs a Trajectory over Pose handles — empty and over-capacity trajectories refuse loudly (no silent truncation); a data constructor over the registry (№355)" } },
    BuiltClassEntry { name: "goal_make", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "declares a GoalPredicate — the verbatim text stored opaque, evaluated by the №356 monitor (not in №355) (№355)" } },
    BuiltClassEntry { name: "chunk_make", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "binds a trajectory (and optional goal) to a device — WITHOUT a bounds formula the refusal is typed EMBODIED_UNBOUNDED (ADR-0159 §2.4.2: no unmonitored action, fail-closed); records embodied.chunk_make/chunk_denied (№355)" } },
    BuiltClassEntry { name: "proof_seal", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "seals the signed Proof trace {hash(world), chunk, bounds, telemetry-digest, verdict, hash(sim)} — the stage-A verdict is PENDING by construction (the monitor lands with №356; no program-forged satisfied); the signature covers the canonical fields (the №343 contract); records embodied.proof_seal (№355)" } },
    BuiltClassEntry { name: "proof_verify", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "validates the Proof CONTRACT FIELDS only — signature integrity, verdict vocabulary, bounds/backend-pin resolution; execution/re-simulation is №356; audited introspection (records embodied.proof_verify) (№355)" } },
    BuiltClassEntry { name: "forget", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "real handler (№445) — the canon §10.3 forgetting front door: the ADR-0155 linear action (scope memory:forget:<container>, grant consumed on success only), dry_run preview → apply, the derived-from cascade → POISONED with closed sinks (MEMORY_POISONED on read/export; the recall lane skips the quarantine), the consent fail-closed gate (MEMORY_FORGET_CONSENT_REQUIRED); records memory.forget {container, targets, hashes, dry_run fact} / memory.forget.denied / irreversible.memory_forget; the legacy 1..2-arg forget(query, days?) surface is unchanged" } },
    BuiltClassEntry { name: "find", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended memory search — state read" } },
    BuiltClassEntry { name: "inspect", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended runtime introspection — state read" } },
    BuiltClassEntry { name: "conv_start", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "intended conversation state creation" } },
    BuiltClassEntry { name: "conv_add", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "intended conversation state append" } },
    BuiltClassEntry { name: "conv_history", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended conversation state read" } },
    BuiltClassEntry { name: "conv_context", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "intended conversation state read" } },
    BuiltClassEntry { name: "conv_end", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "intended conversation state close" } },
    BuiltClassEntry { name: "session_set", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists web session state" } },
    BuiltClassEntry { name: "session_get", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads web session state" } },
    BuiltClassEntry { name: "ref", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "creates a reference into the content store — state read" } },
    BuiltClassEntry { name: "deref", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads content store state" } },
    BuiltClassEntry { name: "now", class: BuiltClass { role: Role::Source, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "wall-clock read — external (nondeterministic) input" } },
    BuiltClassEntry { name: "sleep", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "temporal effect — suspends execution (no data flow)" } },
    BuiltClassEntry { name: "time", class: BuiltClass { role: Role::Source, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "wall-clock read — external (nondeterministic) input" } },
    BuiltClassEntry { name: "add_days", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "add_hours", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "date_parts", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "format_date", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "days_between", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "days_in_month", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "is_leap_year", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "weekday_name", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "graph_query", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the global memory graph — state input" } },
    BuiltClassEntry { name: "graph_path", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the global memory graph" } },
    BuiltClassEntry { name: "graph_neighbors", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the global memory graph" } },
    BuiltClassEntry { name: "memory_decay", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "adjusts memory weights — undoable state change" } },
    BuiltClassEntry { name: "memory_boost", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "adjusts memory weights — undoable state change" } },
    BuiltClassEntry { name: "memory_prune", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destructively removes memory entries — no undo" } },
    BuiltClassEntry { name: "memory_revise", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "revises memory entries — undoable state change" } },
    BuiltClassEntry { name: "subgraph_extract", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "extracts a subgraph value from global graph state" } },
    BuiltClassEntry { name: "subgraph_nodes", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "subgraph_json", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "trace_start", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "mutates trace state" } },
    BuiltClassEntry { name: "trace_end", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "mutates trace state" } },
    BuiltClassEntry { name: "memory_score", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "mtree_summarize", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads memory-tree state" } },
    BuiltClassEntry { name: "mtree_retrieve", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads memory-tree state" } },
    BuiltClassEntry { name: "mtree_store", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists to the memory tree" } },
    BuiltClassEntry { name: "mtree_stats", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads memory-tree state" } },
    BuiltClassEntry { name: "mtree_forget", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destructively forgets memory-tree entries" } },
    BuiltClassEntry { name: "cron_mark_fired", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "mutates schedule firing state" } },
    BuiltClassEntry { name: "cron_add", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a schedule entry (undoable by cron_remove)" } },
    BuiltClassEntry { name: "cron_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads schedule state" } },
    BuiltClassEntry { name: "cron_remove", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "removes a schedule entry — destructive" } },
    BuiltClassEntry { name: "cron_run", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "fires scheduled flows — downstream external effects" } },
    BuiltClassEntry { name: "event_count", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native event-log read — state input" } },
    BuiltClassEntry { name: "events_since", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native event-log read — state input" } },
    BuiltClassEntry { name: "event_sum", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native event-log aggregation — state input" } },
    BuiltClassEntry { name: "query_scalar", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native DB read — state input" } },
    BuiltClassEntry { name: "query_row", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native DB read — state input" } },
    BuiltClassEntry { name: "assert_eq", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "assert_contains", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "confidence", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "toon_encode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "toon_decode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "recipe_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a recipe" } },
    BuiltClassEntry { name: "recipe_search", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads recipe state" } },
    BuiltClassEntry { name: "recipe_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads recipe state" } },
    BuiltClassEntry { name: "dag_phases", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "topo_sort", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "skill_index_verify", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "№1073: proves the declared skill_index names against the corpus files (read-only over the read_file lane; missing names, budget breaches and empty triggers refuse loudly); №1074: the contract pass of every resolved unit (the h1 + the required sections) rides the `contract` field and the warnings, permissive" } },
    BuiltClassEntry { name: "resolve_skill_index", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "VM-native skill resolver — state read" } },
    BuiltClassEntry { name: "fit_to_budget", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "map", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "fuzzy_find_best", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "hashline_read", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "hashline_edit", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "compact_list", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "budget_check", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "replay_snapshot", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads runtime snapshot state" } },
    BuiltClassEntry { name: "policy_check", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads runtime policy state" } },
    BuiltClassEntry { name: "semantic_search", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the semantic vault (KNN state input)" } },
    BuiltClassEntry { name: "config_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a config file from disk" } },
    BuiltClassEntry { name: "vault_validate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "todo_add", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a todo entry" } },
    BuiltClassEntry { name: "todo_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads todo state" } },
    BuiltClassEntry { name: "todo_update", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "updates todo state — undoable" } },
    BuiltClassEntry { name: "goal_get", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads goal state" } },
    BuiltClassEntry { name: "goal_set", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists goal state" } },
    BuiltClassEntry { name: "goals_add", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists goal state" } },
    BuiltClassEntry { name: "goals_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads goal state" } },
    BuiltClassEntry { name: "remind", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "schedules a future external delivery (the reminder itself is undoable)" } },
    BuiltClassEntry { name: "get_profile", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads persisted profile (PII state input)" } },
    BuiltClassEntry { name: "human_mood", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the persisted human-state model" } },
    BuiltClassEntry { name: "ask_approval", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "sends an approval request to the human — external interaction" } },
    BuiltClassEntry { name: "goal_complete", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "updates goal state" } },
    BuiltClassEntry { name: "goals_reflect", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "updates goal state" } },
    BuiltClassEntry { name: "cancel_remind", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "cancels a scheduled reminder" } },
    BuiltClassEntry { name: "check_reminders", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads reminder state" } },
    BuiltClassEntry { name: "list_reminders", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads reminder state" } },
    BuiltClassEntry { name: "remind_recurring", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "schedules recurring future deliveries" } },
    BuiltClassEntry { name: "human_create", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a human profile (PII)" } },
    BuiltClassEntry { name: "human_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destroys a human profile — no undo" } },
    BuiltClassEntry { name: "human_forget", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destructively forgets human data (GDPR erasure semantics) — no undo" } },
    BuiltClassEntry { name: "human_personas", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads persisted personas" } },
    BuiltClassEntry { name: "human_recall", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads persisted human data" } },
    BuiltClassEntry { name: "human_remember", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists human data (PII)" } },
    BuiltClassEntry { name: "human_respond", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "delivers a response to the human — cannot be unsent" } },
    BuiltClassEntry { name: "compress_html", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "estimate_tokens", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "extract_entities", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "extract_param", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "learn_preference", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a learned preference (PII)" } },
    BuiltClassEntry { name: "read_file_tokens", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests file content (token-budgeted)" } },
    BuiltClassEntry { name: "squeeze", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "to_int", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_classify", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_to_markdown", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_extract_regions", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_ocr", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_create", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_add_page", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_write_text", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_draw_line", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_draw_rect", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_save", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_merge", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_split", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_metadata", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_set_metadata", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "html_to_pdf", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "send_document", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "delivers a document externally — cannot be unsent" } },
    BuiltClassEntry { name: "sha256", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "one-way digest — de-identifies its input (used to hash secrets)" } },
    BuiltClassEntry { name: "hmac_sha256", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "keyed digest — de-identifies its input; the KEY position (arg0) is Private-recommended — pass the key as Secret (accepted since №807/B2, the material stays in the Zeroizing buffer)" } },
    BuiltClassEntry { name: "hex_encode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "hex_decode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "secret", class: BuiltClass { role: Role::Source, default_label: Label::Secret, reversibility: Reversibility::Pure, rationale: "materializes a Secret value — Secret taint (№172)" } },
    BuiltClassEntry { name: "regex_match", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "regex_captures", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "regex_replace", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_draw_table", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_add_image", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_set_page_header", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_set_page_footer", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_page_numbers", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_watermark", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_fill_form", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_rotate_page", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_delete_pages", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pdf_extract_images", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "smtp_send", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "sends an email externally — cannot be unsent" } },
    BuiltClassEntry { name: "smtp_send_html", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "sends an HTML email externally — cannot be unsent" } },
    BuiltClassEntry { name: "imap_list", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external mailbox listing" } },
    BuiltClassEntry { name: "imap_read", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external email content" } },
    BuiltClassEntry { name: "imap_search", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external mailbox search results" } },
    BuiltClassEntry { name: "imap_mark_read", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "mutates external mailbox flags (undoable by flag change)" } },
    BuiltClassEntry { name: "imap_move", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "moves an external email between folders (undoable by moving back)" } },
    BuiltClassEntry { name: "cal_connect", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external calendar connection state" } },
    BuiltClassEntry { name: "cal_list", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external calendar listings" } },
    BuiltClassEntry { name: "cal_events", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external calendar events" } },
    BuiltClassEntry { name: "cal_read", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests an external calendar event" } },
    BuiltClassEntry { name: "cal_create", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "creates an external calendar event — external state change" } },
    BuiltClassEntry { name: "cal_update", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "updates an external calendar event (undoable by update)" } },
    BuiltClassEntry { name: "cal_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "deletes an external calendar event — external state change" } },
    BuiltClassEntry { name: "cal_freebusy", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external free/busy data" } },
    BuiltClassEntry { name: "ical_parse", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "ical_generate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "card_connect", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external CardDAV connection state" } },
    BuiltClassEntry { name: "card_list", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external address-book listings" } },
    BuiltClassEntry { name: "card_contacts", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external contacts (PII ingress)" } },
    BuiltClassEntry { name: "card_read", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests an external contact (PII ingress)" } },
    BuiltClassEntry { name: "card_create", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "creates an external contact — external state change" } },
    BuiltClassEntry { name: "card_update", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "updates an external contact (undoable by update)" } },
    BuiltClassEntry { name: "card_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Irreversible, rationale: "deletes an external contact — external state change" } },
    BuiltClassEntry { name: "card_search", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests external contact search results" } },
    BuiltClassEntry { name: "vcard_parse", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "vcard_generate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_rect", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_circle", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_line", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_text", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_path", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_group", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_canvas", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_style", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_sketchy_filter", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_icon", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_callout", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_bar", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_donut", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_line", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_scatter", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_area", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_radar", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_heatmap", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_waterfall", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "chart_boxplot", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "color_palette", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_generate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "svg_canvas_preset", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_tree", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_org_chart", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_flowchart", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_layers", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_sequence", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_timeline", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_gantt", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_process", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_loop", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_venn", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_quadrant", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_pyramid", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_nested", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_medallion", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_er", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_state", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_swimlane", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_data_flow", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_high_level", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_architecture", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_treemap", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_wardley", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "diagram_kanban", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "template_render", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "auto-escaped template rendering — output is public-safe" } },
    BuiltClassEntry { name: "html_render", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "sanitizing HTML render — output is public-safe" } },
    BuiltClassEntry { name: "infographic_qa", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_train", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists trained weights in the Reflex registry (ADR-0114)" } },
    BuiltClassEntry { name: "reflex_predict", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists weights to SQLite (ADR-0116)" } },
    BuiltClassEntry { name: "reflex_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests persisted weights from SQLite" } },
    BuiltClassEntry { name: "reflex_metrics", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the Reflex registry state" } },
    BuiltClassEntry { name: "attest_verify", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the attestation certificate from the persistent store (ADR-0200, №825)" } },
    BuiltClassEntry { name: "spec_of", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the declared attestation spec fields from the program's own spec registry (ADR-0223 §2.4, №947 — the W1/W3 line; the hash is not included — it needs the model part)" } },
    BuiltClassEntry { name: "reflex_generate", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted model output (LlmOutput-equivalent per №201)" } },
    BuiltClassEntry { name: "reflex_tokenize", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_detokenize", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_bpe_train", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_bpe_encode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_bpe_decode", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "reflex_bpe_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists the BPE vocab (№195)" } },
    BuiltClassEntry { name: "reflex_bpe_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a persisted BPE vocab" } },
    BuiltClassEntry { name: "vision_generate", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a generated artifact in the VisionRegistry (№210) — local compute, egress only at vision_export" } },
    BuiltClassEntry { name: "vision_edit", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists an edited artifact in the VisionRegistry" } },
    BuiltClassEntry { name: "vision_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "writes the signed image artifact to disk — egress point (gate VISION_UNSIGNED_EXPORT, ADR-0125)" } },
    BuiltClassEntry { name: "vision_export_raw", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "explicit unsigned opt-out (ADR-0125); №320/ADR-0152: raw egress of synthetic or manifest-less artifacts is REFUSED — EU AI Act Art. 50 marking (static gate MEDIA_SYNTHETIC_UNMARKED + runtime backstop); legal only for synthetic: false" } },
    BuiltClassEntry { name: "vision_fetch_weights", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "ingests external weights (allowlist+SSRF+SHA-pinned, №300); writes the local weight cache" } },
    BuiltClassEntry { name: "vision_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the VisionRegistry state" } },
    BuiltClassEntry { name: "vision_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a Vision artifact (№242)" } },
    BuiltClassEntry { name: "vision_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a persisted Vision artifact" } },
    BuiltClassEntry { name: "vision_lora_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a persisted LoRA adapter" } },
    BuiltClassEntry { name: "vision_lora_generate", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a LoRA-generated artifact in the VisionRegistry" } },
    BuiltClassEntry { name: "media_store_image", class: BuiltClass { role: Role::Lift, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "wraps provided bytes into an opaque Image handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop" } },
    BuiltClassEntry { name: "media_store_audio", class: BuiltClass { role: Role::Lift, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "wraps provided bytes into an opaque Audio handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop" } },
    BuiltClassEntry { name: "media_store_video_frame", class: BuiltClass { role: Role::Lift, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "wraps provided bytes into an opaque VideoFrame handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop" } },
    BuiltClassEntry { name: "media_store_video_segment", class: BuiltClass { role: Role::Lift, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "wraps provided bytes into an opaque VideoSegment handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop" } },
    BuiltClassEntry { name: "media_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "the ONLY sanctioned materialization of media bytes — file egress through the io sandbox; №325 sink clearance (private-egress) + runtime backstop MEDIA_SEALED_EGRESS, unsealed ONLY by the №387 LikenessToken credential (static presence + registry check; ADR-0162 §2.5 / ADR-0149 D1)" } },
    BuiltClassEntry { name: "media_retain", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "media_release", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "media_meta", class: BuiltClass { role: Role::Source, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "reads media store METADATA only (kind/conf/refs/sealed/origin) — no bytes leave the store" } },
    BuiltClassEntry { name: "media_source_capture", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "HandleSource runtime (№332/ADR-0164): captures a handle from a DECLARED origin (file-backed through the io sandbox; camera is a loud PARKED boundary) — the handle label is the origin's declared conf" } },
    BuiltClassEntry { name: "media_bind_origin", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "backend_list", class: BuiltClass { role: Role::Source, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "reads the static backend registry metadata (name/class/weights_id/pin/license — ADR-0163) — no weights bytes exist behind the entries" } },
    BuiltClassEntry { name: "backend_select", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "backend try-chain over the №333 registry SSOT (№336, ADR-0165): picks the first available rung or returns Degraded(t) — a typed result, never a panic, never a silent mock; every attempt is an audit event" } },
    BuiltClassEntry { name: "media_manifest", class: BuiltClass { role: Role::Source, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "reads the entry-level manifest facts (kind/origin/conf/synthetic/bytes_sha256 — ADR-0166 §2.4) WITHOUT materializing bytes — store metadata, no egress" } },
    BuiltClassEntry { name: "media_manifest_read", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a provenance sidecar (<path>.manifest.json) from the sandbox (ADR-0166 §2.4): manifest content enters the flow; missing/empty/corrupt sidecars are loud refusals (№320 posture), synthetic reads conservatively true" } },
    BuiltClassEntry { name: "canary_insert", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "plants canary markers into channels — security-instrumentation state write (№284)" } },
    BuiltClassEntry { name: "canary_check", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads canary leak-detection state (№284)" } },
    BuiltClassEntry { name: "json_validate", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "memory_forget", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destructively forgets memory (№280) — no undo" } },
    BuiltClassEntry { name: "user_profile", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads persisted user profile (PII state input)" } },
    BuiltClassEntry { name: "text_chunk", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "llm_stream_open", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "opens an external SSE stream — ingests untrusted model output; DUAL: prompt egress" } },
    BuiltClassEntry { name: "llm_stream_next", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Pure, rationale: "ingests the next untrusted model chunk from the external stream" } },
    BuiltClassEntry { name: "llm_stream_close", class: BuiltClass { role: Role::Sink, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "closes the external stream (cleanup effect, no data egress)" } },
    BuiltClassEntry { name: "server_path_param", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests untrusted request path parameter — UserInput taint" } },
    BuiltClassEntry { name: "voice_enroll", class: BuiltClass { role: Role::Sink, default_label: Label::Secret, reversibility: Reversibility::Reversible, rationale: "persists a BIOMETRIC voiceprint (GDPR Art. 9 — Secret label, encrypted at rest per ADR-0145 D4)" } },
    BuiltClassEntry { name: "tts_speak", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a locally synthesized audio artifact (ADR-0143)" } },
    BuiltClassEntry { name: "audio_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "writes the signed audio artifact to disk (gate AUDIO_UNSIGNED_EXPORT, ADR-0145)" } },
    BuiltClassEntry { name: "voice_design", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a designed voice artifact" } },
    BuiltClassEntry { name: "voice_save", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a Voice artifact" } },
    BuiltClassEntry { name: "voice_load", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "ingests a persisted Voice artifact" } },
    BuiltClassEntry { name: "video_render", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists a generated video artifact in VIDEO_REGISTRY — local tiny pipeline; egress only at video_export" } },
    BuiltClassEntry { name: "video_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "writes the signed .mlgv container to disk — egress point (gate VIDEO_UNSIGNED_EXPORT, ADR-0151 D5)" } },
    BuiltClassEntry { name: "av_mux", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists the A/V sidecar container in VIDEO_REGISTRY (ADR-0151 D4)" } },
    BuiltClassEntry { name: "frame_interp", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists an interpolated artifact in VIDEO_REGISTRY (ADR-0151 D2)" } },
    BuiltClassEntry { name: "video_extend", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "persists an extended artifact in VIDEO_REGISTRY (ADR-0151 D3)" } },
    BuiltClassEntry { name: "video_fetch_weights", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "intended external weights fetch (formal No-Go №294 class, ADR-0151 D7); covered by MODEL_WEIGHTS_UNSAFE" } },
    BuiltClassEntry { name: "video_understand", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "video-understanding backend call (№408, qwen2.5-vl-7b-instruct canon): ingests the comprehension answer for a segment into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "stt_transcribe", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "local STT backend call (№334, whisper-turbo canon): ingests the transcript into the flow; the audio stays local (no upload — unlike whisper_transcribe); real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "omni_ask", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "local omni backend call (№334, nemotron canon): ingests the model answer into the flow; no network egress; real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "vision_understand", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "local vision-understanding backend call (№334, molmoact2 canon): ingests the answer about an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "consent_grant", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "records (subject, scope, TTL) in the consent ledger (SQLite, unsigned — the revoked-semantics store) AND journals the grant fact into the signed action ledger (consent.grant, ADR-0167 action-path; №1022) and passes the value through with the consent scope EXTENDED (semantic.rs label_source) — no personal value content in the signed chain" } },
    BuiltClassEntry { name: "consent_revoke", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "records the revocation in the consent ledger (SQLite, unsigned) AND journals the revocation fact into the signed action ledger (consent.revoke, ADR-0167; №1022) and returns the value under the QUARANTINE label — the flat cascade is lattice absorption (poison is absorbing, ADR-0154 §2.1)" } },
    BuiltClassEntry { name: "quarantine_write", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "THE quarantine sink — the only legal egress for poisoned values (№325 clearance exempts it); unconditional QUARANTINE_EGRESS audit event (№326 posture)" } },
    BuiltClassEntry { name: "consent_ledger_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "dumps the consent ledger as JSON to a sandboxed path — FILE EGRESS with an audit event (grant/TTL/revoke records never leave the process silently)" } },
    BuiltClassEntry { name: "grant_issue", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "grant_subgrant", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "grant_revoke", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "grant_use", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "db_execute_with_grant", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "deny_event", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "№392 DenyEvent read — handler-scoped runtime state, no egress" } },
    BuiltClassEntry { name: "deny_reason", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "№392 deny reason word — handler-scoped runtime state, no egress" } },
    BuiltClassEntry { name: "ledger_count", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "ledger_head", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "ledger_export", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "dumps the verifiable JSONL chain to a sandboxed path — FILE EGRESS with an audit event (the signed action trail never leaves the process silently, ADR-0167 §3.5)" } },
    BuiltClassEntry { name: "ledger_export_intoto", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "dumps the in-toto Statement profile (ADR-0157) to a sandboxed path — FILE EGRESS, same class as ledger_export" } },
    BuiltClassEntry { name: "ledger_rotate", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "appends a key-rotation record signed by the still-active key and switches to the fresh key (ADR-0167 §3.3) — the chain transition cannot be undone" } },
    BuiltClassEntry { name: "ledger_snapshot", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Irreversible, rationale: "appends a snapshot record pinning the head (ADR-0167 §3.2) — the archive anchor is a permanent chain record" } },
    BuiltClassEntry { name: "likeness_challenge", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "issues a one-time opaque likeness challenge (№387, ADR-0149 D1); registry state only, no egress" } },
    BuiltClassEntry { name: "likeness_verify", class: BuiltClass { role: Role::Lift, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "consumes the challenge (linear), records the consent-ledger grant and returns the opaque LikenessToken (№387, ADR-0149 D1/D6) — process-local bookkeeping, no egress" } },
    BuiltClassEntry { name: "ocr_extract", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "local OCR backend call (№407, trocr-base-printed canon): ingests the text extracted from an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "ledger_verify", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads an exported JSONL chain from a sandboxed path and returns the structural verification verdict (№415) — ingress of the signed trail for verification; the runtime ledger is never written and nothing egresses" } },
    BuiltClassEntry { name: "series_make", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "constructs a SeriesHandle over the forecast registry — the numeric payload lives in src/forecast.rs (the ADR-0114 opaque pattern, no values in Value); the source label parses through the №322 lattice (over-tainting allowed, under-tainting impossible); the runtime's own persistent store read (provenance); records forecast.series_make (№440)" } },
    BuiltClassEntry { name: "series_pull", class: BuiltClass { role: Role::Source, default_label: Label::Network, reversibility: Reversibility::Reversible, rationale: "the GRANT-GATED external series pull (№335/№390 contour): an ungrantable argument refuses BEFORE anything else; with an active grant the refusal is the documented no-source-backend gap (Устав §11 Шаг 3) — never a silent substitution; records forecast.pull_denied (№440)" } },
    BuiltClassEntry { name: "forecast_next", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "walks the `timeseries` degradation ladder (timesfm-2.5 -> statsforecast -> seasonal_naive) and stores the ForecastHandle with the prov block {window hash, rung/pin, degraded, horizon}; the JOINED source label transfers (LabelJoin — a forecast of a tainted series is tainted); skipped rungs are audited, never silent; records forecast.run (№440/ADR-0165)" } },
    BuiltClassEntry { name: "forecast_state", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the prov-block projection — {id, series, horizon, rung, pin, degraded, window_hash, label, note, skipped}; metadata and digests only, NO points (the device_state precedent); audited introspection (№440)" } },
    BuiltClassEntry { name: "forecast_points", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "THE gated data projection {points, p10, p50, p90} — a tainted forecast refuses fail-closed with the typed FORECAST_TAINTED stamp + the forecast.denied ledger record (the №322/№325 lattice; the №428 posture: no silent egress AND no silent refusal) (№440)" } },
    BuiltClassEntry { name: "memory_retain_ttl", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "the canon retain(memory, ttl) (№445): gives ONE typed entry a lifetime — past the deadline the sweep auto-forgets it (the №280 v2 deferral lifted into the typed contour); a poisoned entry refuses a new lifetime (MEMORY_POISONED); records memory.retain_ttl" } },
    BuiltClassEntry { name: "llm_last_finish_reason", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the last observed LLM finish_reason (№757 truncation probe) — no provider contact" } },
    BuiltClassEntry { name: "read_file_or", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the №507 explicit-silence twin of read_file — ingests file content with the caller's default on a missing file (input by provenance; the loud branches shared with read_file)" } },
    BuiltClassEntry { name: "to_float_or", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "to_int_or", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "voice_delete", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Irreversible, rationale: "destructively erases a voiceprint or an audio artifact from the registry (GDPR Art. 17, №526) — no undo; the consent ledger rows survive by design (the Art. 9 consent proof, privacy.md §2.1)" } },
    BuiltClassEntry { name: "voice_list", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "lists the held voiceprints and audio artifacts (ids + models/sizes only — the biometric bytes never enter the result, №526)" } },
    BuiltClassEntry { name: "lomb_scargle", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "spectral_peak", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "now_unix", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "reads the wall clock — the epoch-seconds read carries provenance (the №316 Source semantics: wall clock); the UTC-facing twin of now()" } },
    BuiltClassEntry { name: "date_parse_iso", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "date_diff_days", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "date_format_iso", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "normal_sample", class: BuiltClass { role: Role::Pure, default_label: Label::Public, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "capability_state", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "the LIVE typed view over the grant ledger record (ADR-0203 §2.1, №844) — scope/class/ttl/quota/revoked/state read AT CALL TIME; a state read carries provenance (the №316 Source semantics), the view is read-only and consumes nothing (the single consume points stay grant_use and the carrier gates)" } },
    BuiltClassEntry { name: "approval_issue", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "records the human's approval decision as a typed mandate (№861, ADR-0205 §3 — the in-process consent store; the verify side is the approval gate composed inside authorize_call, the refusal BEFORE the action)" } },
    BuiltClassEntry { name: "approval_revoke", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "the human withdraws the consent — every live mandate over the target is marked revoked, permanent (№861, ADR-0205 §3: the consent is withdrawable by the human)" } },
    BuiltClassEntry { name: "ai_vision_classify", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "local vision classification backend call (№1038, ADR-0232): ingests the typed top-k Classification list into the flow; no upload, no egress; the confidence threshold reads THROUGH the passport key and is fail-closed on both misses (ADR-0232 §2.2); real mode requires SHA-pinned weights (PARKED №294)" } },
    BuiltClassEntry { name: "safety_review", class: BuiltClass { role: Role::Pure, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "" } },
    BuiltClassEntry { name: "pattern_source", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "read-only reification of a declared learnable pattern's source — the parse-time capture rides out verbatim with the pattern's own label (ADR-0154); the RSI dispatch is feature-gated (ADR-0240 §2), the default build refuses loudly (№1122)" } },
    BuiltClassEntry { name: "pattern_compile", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Pure, rationale: "compiles a candidate pattern source inside the quarantine-sandbox posture — the full mlog check-grade audit refuses loudly ([CHECK_ID] classes), the candidate never activates (promote is №1125); the handle embeds caller-provided source (untrusted, №325 ingress default)" } },
    BuiltClassEntry { name: "pattern_promote", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "activates a retained candidate from the runtime's own quarantine store into the pattern table — the publication rides its own ratchet (the I1 digest binding, the I6 operator approve, the attest lineage), never the generic egress gate; the rollback is a promote of the parent content (№1118/№1125)" } },
    BuiltClassEntry { name: "gate_report", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "reads the DECLARED gate contract (the improvement block, №1126) plus the caller's digest inputs and assembles the typed verdict Struct — a pure projection of process-own facts, no egress, no persistence, no mutation; the promote down-chain re-verifies everything independently (№1125), the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (№1125 posture)" } },
    BuiltClassEntry { name: "gate_charge", class: BuiltClass { role: Role::Source, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "charges the improvement loop's consumption against the DECLARED gate budget (№1127, the governor): the caps are the contract's own facts, the enforcement refuses [RSI_BUDGET_ESCAPE] on the crossing, the spend rides the digest-only dt_cost contour — process-own accounting, no egress, no persistence of caller data; the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (the №1126 gate_report posture)" } },
    BuiltClassEntry { name: "ledger_incident_report", class: BuiltClass { role: Role::Sink, default_label: Label::Internal, reversibility: Reversibility::Reversible, rationale: "assembles the ONE-contour incident report (the verbatim chain + the trace rows + the anchor material + the SHA-256 digest pin — ADR-0246 §2.1, №1164) over the live ledger contour and writes it to a sandboxed path — FILE EGRESS with an audit event, the ledger_export posture; the artifact bytes are fixed before the write" } },
];

// ── SQL-argument positions (№831, the H-2 finding of the merged audit
//    `24fde8a`, the wave-70 dispatch) ────────────────────────────────
//
// The SQL_DYNAMIC gate's SSOT: for every builtin whose execution feeds an
// SQL template into the engine, the position of that template argument.
// The gate — `audit.rs::check_sql_dynamic`, the ONE body both contours
// consume (`mlog audit` calls it directly; the compile path rides it
// through `audit_category_a` — semantic.rs №98 and lib.rs
// enforce_compile_gates) — reads THIS table, never a name list: a new
// SQL carrier classifies itself HERE and the gate covers it by
// construction.
//
// `db_insert` is deliberately NOT in this table: its SQL is CONSTRUCTED
// internally from the table/column IDENTIFIERS (db_ops.rs), not passed
// as a template — the identifiers carry their own arm of the same gate
// (the table literal-only rule + the untrusted-structure taint refusal)
// plus the runtime `quote_identifier` hardening.
pub static SQL_ARG_POSITIONS: &[(&str, usize)] = &[
    ("query", 0),
    ("query_row", 0),
    ("query_scalar", 0),
    ("db_execute", 0),
    // №1034 (ADR-0225): the external pg lane joins the same SSOT — the
    // compile-time literal gate covers every SQL carrier by construction.
    ("pg_query", 0),
    ("pg_query_one", 0),
    ("pg_exec", 0),
    // pg_txn's SQL arrives as a LIST (its own arm in check_sql_dynamic);
    // the grant handle occupies arg 0 on the granted forms.
    ("db_execute_with_grant", 1),
    ("pg_exec_with_grant", 1),
];

/// The SQL-template position for `name`, or `None` when the builtin does
/// not take SQL (№831: the gate covers ALL classified SQL carriers — 5/5,
/// not the №544 pair).
pub fn sql_arg_position(name: &str) -> Option<usize> {
    SQL_ARG_POSITIONS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, pos)| *pos)
}

#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Source-level registry names — NOT the cfg-filtered compiled registry:
    /// the classification map is complete at the source level, while
    /// BUILTIN_REGISTRY at runtime is feature-gated (video/voice/vec... are
    /// cfg'd out under default features). include_str! keeps the tests
    /// feature-independent (№316 coverage is a source-level contract).
    fn registry_source_names() -> HashSet<String> {
        let src = include_str!("builtins/registry.rs");
        let mut out = HashSet::new();
        let mut rest = src;
        while let Some(i) = rest.find("spec!(\"") {
            let after = &rest[i + 7..];
            if let Some(j) = after.find('"') {
                let line_start = rest[..i].rfind('\n').map(|p| p + 1).unwrap_or(0);
                let line_end = rest[i..].find('\n').map(|p| i + p).unwrap_or(rest.len());
                let line = &rest[line_start..line_end];
                let code = line.split("//").next().unwrap_or(line);
                if code.contains("spec!(") {
                    out.insert(after[..j].to_string());
                }
            }
            rest = &rest[i + 7..];
        }
        out
    }

    fn registry_names() -> HashSet<String> {
        registry_source_names()
    }

    /// №316 «Сделано, когда» (а): every registered builtin is classified.
    #[test]
    fn coverage_every_registered_builtin_is_classified() {
        let map: HashSet<&str> = BUILTIN_CLASSES.iter().map(|e| e.name).collect();
        let missing: Vec<String> = registry_names()
            .into_iter()
            .filter(|n| !map.contains(n.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "builtins without classification ({}): {:?}",
            missing.len(),
            missing
        );
    }

    /// №316 «Сделано, когда» (а): the map has no extra names.
    #[test]
    fn no_extra_names() {
        let registry = registry_names();
        let extras: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .map(|e| e.name)
            .filter(|n| !registry.contains(*n))
            .collect();
        assert!(
            extras.is_empty(),
            "classified names not in registry: {:?}",
            extras
        );
    }

    /// №316 «Сделано, когда» (а): rationale on every non-Pure entry.
    #[test]
    fn rationale_on_every_non_pure() {
        let bad: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .filter(|e| e.class.role != Role::Pure && e.class.rationale.trim().is_empty())
            .map(|e| e.name)
            .collect();
        assert!(bad.is_empty(), "non-Pure without rationale: {:?}", bad);
    }

    /// №316: uniqueness of the map (one class per name).
    #[test]
    fn map_is_unique() {
        let mut seen = HashSet::new();
        let dupes: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .map(|e| e.name)
            .filter(|n| !seen.insert(*n))
            .collect();
        assert!(dupes.is_empty(), "duplicate classifications: {:?}", dupes);
    }

    /// №831 (H-2): every SQL-argument position names a REGISTERED builtin
    /// that is classified in the map — the gate's SSOT cannot name a
    /// phantom function.
    #[test]
    fn sql_positions_name_registered_classified_builtins() {
        let registry = registry_names();
        let map: HashSet<&str> = BUILTIN_CLASSES.iter().map(|e| e.name).collect();
        for (name, _) in SQL_ARG_POSITIONS {
            assert!(
                registry.contains(*name),
                "SQL_ARG_POSITIONS names '{}' — not in the registry source",
                name
            );
            assert!(
                map.contains(name),
                "SQL_ARG_POSITIONS names '{}' — not classified in BUILTIN_CLASSES",
                name
            );
        }
    }

    /// №831 (H-2): the position table is unique and covers the audited
    /// SQL surface — the five SQL carriers of the merged audit (4 at arg
    /// 0, db_execute_with_grant at arg 1). A NEW SQL carrier must join
    /// THIS table (the gate consumes it) — dropping below the audited
    /// five is the H-2 regression.
    #[test]
    fn sql_positions_unique_and_complete() {
        let mut seen = HashSet::new();
        for (name, _) in SQL_ARG_POSITIONS {
            assert!(seen.insert(*name), "duplicate SQL position: {}", name);
        }
        for name in [
            "query",
            "query_row",
            "query_scalar",
            "db_execute",
            "db_execute_with_grant",
        ] {
            assert!(
                sql_arg_position(name).is_some(),
                "{} lost its SQL position — the H-2 gate regression",
                name
            );
        }
        assert_eq!(sql_arg_position("db_execute_with_grant"), Some(1));
        for name in ["query", "query_row", "query_scalar", "db_execute"] {
            assert_eq!(sql_arg_position(name), Some(0));
        }
        assert_eq!(
            sql_arg_position("db_insert"),
            None,
            "db_insert is NOT a template carrier — its identifiers carry the separate arm"
        );
        assert_eq!(sql_arg_position("format"), None);
    }

    /// №316: the named minimum classes from the issue are present.
    #[test]
    fn issue_minimum_classes() {
        let expect_sink = [
            "http_post",
            "write_file",
            "send_message",
            "print",
            "db_execute",
            "tts_send",
        ];
        for n in expect_sink {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.role, Role::Sink, "{} must be a Sink", n);
        }
        let expect_source = ["http_get", "env", "json_body", "form_data", "query_param"];
        for n in expect_source {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.role, Role::Source, "{} must be a Source", n);
        }
        for n in ["exec", "git_push", "delete_file"] {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.reversibility, Reversibility::Irreversible, "{}", n);
        }
        let redact = classify("redact").unwrap();
        assert_eq!(
            redact.role,
            Role::Lift,
            "redact — taint-sanitizer lift (ADR-0136)"
        );
    }

    /// №316: Sink/Source/Lift/Pure distribution is sane (sanity counts,
    /// guards against a silent default Pure swallowing the risky surface).
    #[test]
    fn distribution_sanity() {
        let n = |r: Role| BUILTIN_CLASSES.iter().filter(|e| e.class.role == r).count();
        assert!(n(Role::Sink) >= 60, "sinks: {}", n(Role::Sink));
        assert!(n(Role::Source) >= 40, "sources: {}", n(Role::Source));
        assert!(n(Role::Lift) >= 5, "lifts: {}", n(Role::Lift));
        assert!(n(Role::Pure) >= 200, "pure: {}", n(Role::Pure));
    }

    /// №316 «Сделано, когда» (б): the REFERENCE.md classification block is
    /// regenerated from THIS map and matches it exactly (doc cannot drift).
    #[test]
    fn reference_classification_block_matches_map() {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let path = std::path::Path::new(&manifest).join("REFERENCE.md");
        let reference = std::fs::read_to_string(&path).unwrap_or_default();
        let begin = "BEGIN GENERATED BUILTIN CLASSIFICATION";
        let end = "END GENERATED BUILTIN CLASSIFICATION";
        let (block, found) = match (reference.find(begin), reference.find(end)) {
            (Some(b), Some(e)) if b < e => (&reference[b..e], true),
            _ => ("", false),
        };
        assert!(
            found,
            "REFERENCE.md must contain the classification block markers"
        );

        let mut expected =
            String::from("| Builtin | Role | Default label | Reversibility |\n|---|---|---|---|\n");
        for e in BUILTIN_CLASSES {
            let role = e.class.role.as_str();
            let label = e.class.default_label.as_str();
            let rev = e.class.reversibility.as_str();
            if e.class.rationale.is_empty() {
                expected.push_str(&format!(
                    "| `{}` | {} | {} | {} | — |\n",
                    e.name, role, label, rev
                ));
            } else {
                expected.push_str(&format!(
                    "| `{}` | {} | {} | {} | {} |\n",
                    e.name, role, label, rev, e.class.rationale
                ));
            }
        }

        let block_rows: Vec<String> = block
            .lines()
            .filter(|l| l.starts_with("| `"))
            .map(|l| l.trim_end().to_string())
            .collect();
        let expected_rows: Vec<String> = expected
            .lines()
            .skip(2)
            .map(|l| l.trim_end().to_string())
            .collect();
        assert_eq!(
            block_rows.len(),
            expected_rows.len(),
            "REFERENCE block row count {} != map count {}",
            block_rows.len(),
            expected_rows.len()
        );
        for (got, want) in block_rows.iter().zip(expected_rows.iter()) {
            assert_eq!(got, want, "REFERENCE block row drift");
        }
    }
}
