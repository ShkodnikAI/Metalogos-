// ── №952 (the audit 12.11, P0): runtime VALUE labels — the second line ──
//
//! The №328 runtime label machinery tracked labels per NAME in a
//! compiler-guided env (`LabelJoin`/`SinkCheck` instructions): where the
//! static lattice was blind, the runtime was blind too — every audit probe
//! of №950/№951 ran to completion on the published v0.39.0. This module is
//! the №952 second line: the label rides the VALUE at runtime on BOTH
//! backends (the tree-walking interpreter and the bytecode VM), seeded by
//! the SSOT classification, propagated by joins at the binding/dispatch
//! sites, and checked by the sink dispatcher with THE SAME clearance rule
//! the static gate applies (`semantic::clearance_failure` — one rule, two
//! lanes, so "the static gate and the runtime agree on the verdict" is a
//! fact, not a slogan).
//!
//! Contract (ADR-0156 §5, the №949 amendment; naryad №952 / gh#1919):
//! - sources (`env`, `secret`, `call_llm`, `http_get`, `query_param`,
//!   `read_file`, … — the SSOT classification) mark the value;
//! - operations and builtins propagate the join (per the classification);
//! - sanitizers strip per the SAME policy the static lane reads
//!   (`escape_html`/`ct_eq` restore the INTEGRITY only — the
//!   confidentiality is the join of the arguments, the A2 rule);
//! - pattern calls, returns, collections, struct fields, `kv`/`mem`/
//!   sessions within the process preserve the label;
//! - a sink checks the value's label and refuses
//!   `[SINK_CLEARANCE_RUNTIME]` with an audit event.
//!
//! The static twin can be silenced with `METALOGOS_STATIC_LABEL_GATE_OFF=1`
//! (a TEST-ONLY flag, loud in the docs): the runtime line alone must then
//! catch every №950/№951 probe on both backends.

use crate::labels::{Conf, Integrity, Label};
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard, OnceLock};

/// The TEST-ONLY static-gate silencer (the №952 "static off" test).
/// `METALOGOS_STATIC_LABEL_GATE_OFF=1` makes `mlog check` skip the
/// sink-clearance findings so a test can prove the RUNTIME line catches
/// the flow alone. Documented as test-only; production runs never set it.
pub fn static_labels_disabled() -> bool {
    std::env::var("METALOGOS_STATIC_LABEL_GATE_OFF").as_deref() == Ok("1")
}

// ── The source→label mapping (the runtime mirror of `semantic::label_source`) ──
//
// The static lane names its sources by hand in `label_source`; this
// mirror maps the SAME families to the SAME labels so the two lanes
// agree wherever static knows the flow. The runtime adds the one thing
// static cannot have: the read of the ACTUAL argument values (the №455
// sensitive-path rule reads the real path, not the literal guess).

fn kind_label(kind: &str) -> Label {
    crate::labels::legacy_taint_label(kind).unwrap_or_else(Label::bottom)
}

fn private_trusted() -> Label {
    Label {
        user: Default::default(),
        conf: Conf::Private,
        integrity: Integrity::Trusted,
        consent: Default::default(),
    }
}

/// The runtime seed label of a source builtin's RETURN value.
/// `args` are the ALREADY-EVALUATED argument values (the runtime can
/// read the actual data where static had to guess from literals).
pub fn source_return_label(fn_name: &str, args: &[crate::interpreter::values::Value]) -> Label {
    // The runtime mirror of `semantic::label_source` — ONLY the hand-named
    // families carry a floor; every other Source-classified builtin
    // (handle constructors, device factories, …) returns BOTTOM, exactly
    // like the static lane (an unnamed source is not a taint source —
    // the classification role alone never raises the label).
    match fn_name {
        // Secret sources (ADR-0154 §5): private/trusted.
        "env" | "secret" => private_trusted(),
        // LLM-output sources (model output is untrusted — ADR-0117).
        "call_llm" | "call_claude" | "call_llm_schema" | "reflex_generate" => {
            kind_label("UserInput")
        }
        // Untrusted-input sources (№268/№N2/№N5/№N6 — the label_source
        // table verbatim).
        "form_data" | "json_body" | "query_param" | "request_header" | "mcp_call"
        // №1035 (ZG-4, ADR-0227 §4): the inbound WebSocket frame text.
        | "ws_message"
        | "html_select" | "html_text" | "html_links" | "feed_parse" | "sitemap_parse"
        | "xml_parse" => kind_label("UserInput"),
        // №1059 (ZG-2, issue #2207, ADR-0233): the metric READ seam — the
        // SAME reserved `internal` word the static lane attaches (the
        // runtime mirror of semantic::label_source; the release is the
        // explicit №1032 row, judged by runtime_user_clearance below).
        "metric_get" | "metric_list" => Label {
            user: [crate::semantic::RESERVED_INTERNAL_LABEL.to_string()]
                .into_iter()
                .collect(),
            conf: crate::labels::Conf::Public,
            integrity: crate::labels::Integrity::Trusted,
            consent: Default::default(),
        },
        // №1123 (issue #2335, ADR-0240 §2): the compiled handle embeds
        // the CALLER-PROVIDED candidate source — the strings of the
        // candidate are external data, so the handle rides the №325
        // ingress default `public, untrusted` (the taint of the source
        // is not lost; the static twin is the `semantic::label_source`
        // row — ONE rule, two lanes).
        "pattern_compile" => kind_label("UserInput"),
        // №325: network/file ingress — untrusted; read_file keeps the
        // №455 sensitive-path rule with the REAL argument value, and
        // since №982 consults the file stream of the store-label
        // sidecar FIRST: a recorded write of THIS path rides the
        // read-back (the stored label — a trusted own-config write
        // reads back trusted); no record = the №325 ingress default
        // (the file outlives the process — someone outside wrote it).
        // №1119 (issue #2330): the read family — `read_file_or` joins
        // the arm EXPLICITLY (the №507 symmetry: the explicit-silence
        // twin labels byte-identically, the RED-then-GREEN asymmetry
        // the naryad pins) — and a read from under the SEAL carries
        // the reserved `sealed` user word ON TOP of the base verdict
        // (the word is contagious through the join semantics; the
        // policy matrix refuses it at the sinks with NO release row).
        // The ACTUAL argument value decides (a dynamic path or a
        // symlink alias resolves exactly here — the VM lane is
        // precise; the static lane pins the literal forms).
        "http_get" => kind_label("UserInput"),
        "read_file" | "read_file_tokens" | "read_file_or" => {
            let path_str = args.first().and_then(|v| match v {
                crate::interpreter::values::Value::String(path) => Some(path.clone()),
                _ => None,
            });
            let sensitive = path_str
                .as_deref()
                .map(crate::builtins::io::sensitive_path_match)
                .unwrap_or(false);
            let sealed = path_str
                .as_deref()
                .map(crate::seal_set::seal_hit_raw)
                .unwrap_or(false);
            let mut label = if sensitive {
                private_trusted()
            } else if let Some(path) = store_key_from_args(args) {
                store_get_return_label("file", &path)
            } else {
                kind_label("UserInput")
            };
            if sealed {
                label
                    .user
                    .insert(crate::semantic::RESERVED_SEALED_LABEL.to_string());
            }
            label
        }
        "kv_get" => {
            // №952: the KV round-trip preserves the label the value
            // carried INTO the store (the sidecar) — the classification
            // floor stays bottom (the №951 owner decision).
            kv_label_lookup_from_args(args)
        }
        // №982: the store axis of the sidecar — the recorded label
        // rides the read-back; no record → `bottom` (the №951 owner
        // decision: an unwritten key is not untrusted data). The
        // stream tags keep mem, session and kv from sharing labels
        // across their store boundaries. THE SIGNATURES DIFFER:
        // mem_get(key) takes the key at #0, session_get(sid, key) at
        // #1 — the per-name index is part of the arm.
        "mem_get" | "mem_get_or" => match store_key_from_args(args) {
            Some(k) => store_get_return_label("mem", &k),
            None => Label::bottom(),
        },
        "session_get" | "session_get_or" => match args.get(1).and_then(|v| match v {
            crate::interpreter::values::Value::String(s) => Some(s.clone()),
            _ => None,
        }) {
            Some(k) => store_get_return_label("session", &k),
            None => Label::bottom(),
        },
        _ => Label::bottom(),
    }
}

// ── The STORE label sidecar (№952's kv contract, generalized by №982) ─
//
// The owner's 19.11 decision (issue #1996): the sidecar is the ONE
// mechanism for label persistence through storage — no write gate. One
// table, stream-tagged keys, the same record point in every runtime
// lane, the same lookup point in `source_return_label`. The miss
// default is PER STREAM: the kv/mem/session stores answer `bottom` (the
// №951 owner decision — an unwritten key is not untrusted data), the
// file stream answers `public, untrusted` (the sidecar is in-process;
// a file nobody in THIS process wrote was written by someone outside —
// that is the definition of untrusted, and the same default the №325
// ingress rule already applies). The kv stream keeps its historical
// bare keys (its records predate the streams).
//
// THE MEASURED BOUNDARY (named in the PR, not hidden): the sidecar lives
// in the process — a write in one run and a read in another share
// nothing. The inter-process form stays open, recorded as the
// threat-model residual (№982).

fn kv_label_table() -> &'static Mutex<HashMap<String, Label>> {
    static KV_LABELS: OnceLock<Mutex<HashMap<String, Label>>> = OnceLock::new();
    KV_LABELS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Record the label a value carried INTO the store (the dispatch
/// wrappers call this with the computed argument label; the empty
/// stream tag is the kv stream's historical bare-key form).
pub fn store_label_record(stream: &str, key: &str, label: &Label) {
    let tagged = if stream.is_empty() {
        key.to_string()
    } else {
        format!("{stream}:{key}")
    };
    if let Ok(mut t) = kv_label_table().lock() {
        t.insert(tagged, label.clone());
    }
}

/// The full label of a store read-back: the recorded label if this
/// process wrote the value, else the stream's default — `bottom` for
/// the stores, `public, untrusted` for the file stream.
pub fn store_get_return_label(stream: &str, key: &str) -> Label {
    let tagged = if stream.is_empty() {
        key.to_string()
    } else {
        format!("{stream}:{key}")
    };
    match kv_label_table()
        .lock()
        .ok()
        .and_then(|t| t.get(&tagged).cloned())
    {
        Some(l) => l,
        None if stream == "file" => kind_label("UserInput"),
        None => Label::bottom(),
    }
}

fn store_key_from_args(args: &[crate::interpreter::values::Value]) -> Option<String> {
    args.first().and_then(|v| match v {
        crate::interpreter::values::Value::String(s) => Some(s.clone()),
        _ => None,
    })
}

/// №982: record the label a value carried INTO a store (kv/mem/session)
/// or a file (write_file/append_file). The dispatch gates call this with
/// the evaluated values (the keys) and the walk's labels (the stored
/// labels) — the one point where BOTH halves exist. THE SIGNATURES ARE
/// PART OF THE TABLE: kv_set(key, value) — the key at #0;
/// mem_set(key, value) — #0; session_set(sid, key, value) — the KEY at
/// #1, the VALUE at #2; write_file/append_file(path, content) — the
/// path at #0. Recording only — NO WRITE GATE (the owner's 19.11
/// decision, issue #1996): the refusal behavior lives in the clearance
/// check, unchanged.
pub fn record_store_write(
    name: &str,
    values: &[crate::interpreter::values::Value],
    labels: &[Label],
) {
    let (stream, key_idx, val_idx): (&str, usize, usize) = if name == crate::recipe_ops::NAME_KV_SET
    {
        ("", 0, 1)
    } else {
        match name {
            "mem_set" => ("mem", 0, 1),
            "session_set" => ("session", 1, 2),
            "write_file" | "append_file" => ("file", 0, 1),
            _ => return,
        }
    };
    if let (Some(crate::interpreter::values::Value::String(key)), Some(label)) =
        (values.get(key_idx), labels.get(val_idx))
    {
        store_label_record(stream, key, label);
    }
}

/// №982: the recorded-label lookup for a store read — `Some` ONLY when
/// THIS process recorded a label for the key (the lift: a trusted
/// own-config write reads back trusted); `None` on a miss — the caller
/// keeps its conservative default (the static source table on the TW
/// lane, the per-stream defaults in `source_return_label` on the VM
/// lane). The №455 sensitive-path verdict is NEVER lifted: a recorded
/// label cannot lower the confidentiality a sensitive path carries.
///
/// №1119 (the CI flake of the wave W-E run 52251092482, the
/// test-integration leg): the recorded fact wins over the STATIC
/// verdict — but the reserved `sealed` word is NOT a fact the record
/// can replace. The runtime mirror (`source_return_label`) joins the
/// word AFTER the store lookup, so the VM answered
/// `…, user(sealed)` and refused; the TW walk answered from THIS
/// table WITHOUT the word, the sink gate let the sealed content reach
/// the builtin, and the program failed on the builtin's own verdict
/// (`WS_NO_CONTEXT`) instead of the clearance refusal — an order-
/// dependent TW/VM divergence (it needed a process that had recorded
/// a `file:<sealed path>` label BEFORE the read — the n1119 binary's
/// write-into test scheduling, the exact CI interleaving). The file-
/// stream branch joins the same word on the same hit condition the
/// sealed read arm applies (`seal_hit_raw`, the literal form) — one
/// rule, two lanes, the parity restored BY CONSTRUCTION.
pub fn store_lookup_recorded(name: &str, args: &[crate::ast::Expr]) -> Option<Label> {
    // The walk's arguments are EXPRESSIONS — the runtime key exists only
    // for a LITERAL argument; a computed key keeps the conservative
    // static default (which matches the VM's miss verdict exactly, so
    // the two lanes never disagree on the class).
    let literal = |i: usize| -> Option<String> {
        args.get(i).and_then(|a| match a {
            crate::ast::Expr::StringLit { value, .. } => Some(value.clone()),
            _ => None,
        })
    };
    let (stream, key): (&str, String) = match name {
        "kv_get" => ("", literal(0)?),
        "mem_get" | "mem_get_or" => ("mem", literal(0)?),
        "session_get" | "session_get_or" => ("session", literal(1)?),
        "read_file" | "read_file_tokens" => {
            let path = literal(0)?;
            if crate::builtins::io::sensitive_path_match(&path) {
                return None;
            }
            // №1119 (the CI flake leg): the recorded fact wins over the
            // static verdict, the SEALED word does not ride the record —
            // it joins ON TOP of whichever base answers, on the same
            // `seal_hit_raw` hit the sealed read arm (semantic.rs, the
            // runtime mirror) applies. The hit check rides the LITERAL
            // form — the same zero-syscall fast path the label sites
            // take (seal_set.rs).
            let sealed_hit = crate::seal_set::seal_hit_raw(&path);
            let tagged = format!("file:{path}");
            let mut label = kv_label_table()
                .lock()
                .ok()
                .and_then(|t| t.get(&tagged).cloned())?;
            if sealed_hit {
                label
                    .user
                    .insert(crate::semantic::RESERVED_SEALED_LABEL.to_string());
            }
            return Some(label);
        }
        _ => return None,
    };
    let tagged = if stream.is_empty() {
        key
    } else {
        format!("{stream}:{key}")
    };
    kv_label_table()
        .lock()
        .ok()
        .and_then(|t| t.get(&tagged).cloned())
}

/// Record the label a value carried INTO the kv store (kv_set, the
/// dispatch wrapper calls this with the computed argument label).
pub fn kv_label_record(key: &str, label: &Label) {
    store_label_record("", key, label);
}

fn kv_label_lookup_from_args(args: &[crate::interpreter::values::Value]) -> Label {
    match store_key_from_args(args) {
        Some(k) => store_get_return_label("", &k),
        None => Label::bottom(),
    }
}

/// The full label of a `kv_get` result: the stored label joined over the
/// classification floor (bottom today — the №951 owner decision).
pub fn kv_get_return_label(args: &[crate::interpreter::values::Value]) -> Label {
    kv_label_lookup_from_args(args)
}

// ── The lift policy (the runtime twin of the static sanitizer rule) ──
//
// A2 (naryad 781): escape_html restores the INTEGRITY only — the
// CONFIDENTIALITY is the join of the arguments (an escaped secret is
// still a secret). ct_eq: the same shape (the verdict is validation
// data, but derived from the compared material). render: NOT a sanitizer
// since №765 (raw slots conduct verbatim) — it propagates the join like
// a pure op. redact: the REDACT_POLICIES table reads target_conf
// («public» restores the public clearance, «private» keeps the value
// private-by-design) — the static lane reads the same table.

pub fn lift_return_label(fn_name: &str, arg_labels: &[Label]) -> Label {
    let joined = arg_labels
        .iter()
        .fold(Label::bottom(), |acc, l| acc.join(l));
    match fn_name {
        "escape_html" | "escape_json" | "escape_js" | "ct_eq" => Label {
            user: Default::default(),
            conf: joined.conf,
            integrity: Integrity::Trusted,
            consent: joined.consent,
        },
        "redact" => {
            // The redact ENGINE decides the target conf; the runtime
            // mirror reads the same policy word the handler applied
            // (arg 1). Unknown/absent → the conservative join (no strip).
            // The policy word is supplied by the caller via
            // `redact_return_label` — here the fallback keeps the join.
            joined
        }
        _ => joined,
    }
}

/// №462 (F2, №1115): the ONE spelling of the redact name lives in this
/// shared module — the TW oracle (`interpreter/labels.rs`) and the VM
/// executor (`vm.rs`) both compare through `is_redact_call`, so the
/// name never appears as a per-lane literal and the TW/VM
/// duplicated-name ratchet stays at zero (ADR-0177 §4: the threshold
/// moves ONLY down; F2 makes the runtime mirror two-lane WITHOUT a new
/// duplicate).
pub const REDACT_NAME: &str = "redact";

/// F2 (№1115, issue #2326, the owner's verdict B): is this the redact
/// call whose runtime mirror is TWO-LANE? Both lanes ask here.
/// №1116 (issue #2327): the body DELEGATES to the unified interceptor
/// registry — the membership is the table's row (the exact-name group
/// `REDACT_ROWS`), not a per-lane literal; the answer is byte-identical
/// with the pre-№1116 matcher (one name, the row wins before the
/// classification families).
pub fn is_redact_call(fn_name: &str) -> bool {
    matches!(
        crate::intercept_registry::resolve(fn_name),
        Some(crate::intercept_registry::InterceptKind::RedactReturnLabel)
    )
}

/// №1122 (issue #2334, ADR-0240 §2): the reified source rides the
/// PATTERN's own label — the join of its parameter annotations
/// (ADR-0154), computed ONCE by `ast::learnable_pattern_label` at the
/// declaration/compile site and stored in canonical Display form. Both
/// lanes parse the SAME stored string (one capture, two lanes). A
/// parse failure degrades to the bottom loudly-but-safely (the stored
/// form is our own canonical Display — the failure is unreachable by
/// construction).
pub fn pattern_source_return_label(pattern_label: &str) -> Label {
    crate::labels::Label::parse(pattern_label).unwrap_or_default()
}

/// `redact(value, policy)` — the result's conf is the policy's
/// target_conf (the REDACT_POLICIES row the handler actually applied).
pub fn redact_return_label(policy_arg: Option<&str>, arg_labels: &[Label]) -> Label {
    let joined = arg_labels
        .iter()
        .fold(Label::bottom(), |acc, l| acc.join(l));
    let target = policy_arg
        .and_then(crate::builtins::string::redact_policy)
        .map(|p| p.target_conf)
        .unwrap_or("private");
    match target {
        "public" => Label {
            user: Default::default(),
            conf: Conf::Public,
            integrity: Integrity::Trusted,
            consent: Default::default(),
        },
        _ => {
            // №1025 (one rule, two lanes — №952): the hash_only policy
            // KEEPS the input confidentiality and restores the integrity
            // — the SAME shape the static lane applies (semantic.rs:
            // `integrity: Trusted, ..input`). The pre-№1025 VM form
            // raised the confidentiality floor to private, which the
            // static lane did not — the two lanes disagreed exactly
            // where the file-sink integrity gate (№1025) reads BOTH.
            let is_hash_only = policy_arg
                .and_then(crate::builtins::string::redact_policy)
                .map(|p| p.name == "hash_only")
                .unwrap_or(false);
            Label {
                user: Default::default(),
                conf: if is_hash_only {
                    joined.conf
                } else {
                    joined.conf.max(Conf::Private)
                },
                integrity: Integrity::Trusted,
                consent: joined.consent,
            }
        }
    }
}

// ── №1033 (а, gh#2138): the crypto round-trip — the label rides the
// payload VERBATIM, not the argument join ─────────────────────────────
//
// The pre-№1033 rule for encrypt/decrypt was the generic join: the KEY
// (a Secret — private/trusted) tainted everything it touched, so the
// plaintext of a `String<public, exact_geo>` came back
// `private, trusted, user(exact_geo)` — the ORIGINAL clearance never
// restored, and the ciphertext itself was stuck (a lift whose
// «ciphertext is safe for untrusted channels» promise the join silently
// broke: nothing private may flow to a network sink, so encrypt() was a
// label trap, not a protection).
//
// The №1033 rule (ADR-0226): the key is a CAPABILITY, not content — it
// does not flow into the payload. encrypt() preserves the source label
// VERBATIM (the ciphertext inherits the original clearance — the fixed
// sinks see public and let it flow, the user-policy rows still gate the
// original dimension); decrypt() restores it VERBATIM (the plaintext is
// the ORIGINAL data at the ORIGINAL sensitivity — the round-trip is
// label-neutral by construction). The MISS default — no label source
// (the argument label is bottom: a literal payload, a cross-process
// store miss) — stays the OLD conservative join floor: the Secret label
// (private, trusted) — the spec's «Secret — дефолт без метки-источника».
//
// ONE helper, THREE lanes (the static expr_label walk, the TW
// label_of_call, the VM builtin_result_label): the same rule the same
// order on every plane, so the two-lanes-agree contract (№952) holds
// for the round-trip too. The Secret sources stay refused through the
// round-trip (private rides verbatim both ways); the round-trip cannot
// LAUNDER a label — it can only return the label the value already had.
pub fn crypto_roundtrip_label(name: &str, arg0: &Label) -> Option<Label> {
    match name {
        "encrypt" | "decrypt" => {
            let miss = *arg0 == Label::bottom();
            Some(if miss {
                private_trusted()
            } else {
                arg0.clone()
            })
        }
        _ => None,
    }
}

// ── The value-variant floor ──────────────────────────────────────────

/// A typed opaque value carries its own secrecy regardless of the walk:
/// `Secret` (Phase 6.4) is private/trusted; everything else starts at
/// `bottom`. WorldState (№355) is NOT floored here — the handle has
/// SANCTIONED consumers (proof_seal/bounds_attach, the sealing contour)
/// and its private-by-default materialization contract lives in the
/// per-builtin typed checks (WORLD_STATE_PRIVATE, №355/№691), not in a
/// blanket label.
pub(crate) fn value_variant_floor(v: &crate::interpreter::values::Value) -> Label {
    use crate::interpreter::values::Value;
    match v {
        Value::Secret(_) => Label {
            user: Default::default(),
            conf: Conf::Private,
            integrity: Integrity::Trusted,
            consent: Default::default(),
        },
        _ => Label::bottom(),
    }
}

// ── The runtime sink check (the ONE clearance rule, two lanes) ───────

/// The verdict rule is the STATIC one — `semantic::clearance_failure` —
/// called verbatim, so a runtime refusal and a static refusal of the same
/// flow agree on the reason class and the verdict. Returns Err with the
/// typed `[SINK_CLEARANCE_RUNTIME]` message when the sink refuses.
/// The №951 B6 family: the REQUEST side of a bidirectional builtin is
/// gated too (confidentiality only) — `http_get("?k=" + env(...))` is a
/// leak even though the builtin classifies as Source.
pub fn is_gated_dispatch(fn_name: &str) -> bool {
    // №1116 (issue #2327): the body DELEGATES to the unified interceptor
    // registry — the membership is the resolver's `PreEvalGate` kind (the
    // request-egress family ∪ every classified Sink, the named SSOTs
    // inside the resolver), not a per-lane copy. Byte-identical: the
    // resolver reproduces this matcher's pre-№1116 answers exactly.
    matches!(
        crate::intercept_registry::resolve(fn_name),
        Some(crate::intercept_registry::InterceptKind::PreEvalGate)
    )
}

/// The pre-evaluation form of the sink gate: the walk's labels only (no
/// values yet). The intercepted dispatch paths (print/http_get/kv_*) call
/// this at the eval arm head — BEFORE the builtin executes.
pub fn gate_labels_only(fn_name: &str, arg_labels: &[Label], advisory: bool) -> Result<(), String> {
    if !is_gated_dispatch(fn_name) {
        return Ok(());
    }
    for (i, label) in arg_labels.iter().enumerate() {
        runtime_sink_check(fn_name, i, label, 0, advisory)?;
        // №1032 (ZG-1) on the TW lane too: the user-clearance matrix at
        // the walk's gate. The VM's dispatcher gate has run this twin
        // since №1032; the TW was blind to the matrix at runtime (the
        // deny/allow/requires rows never fired with the static gate
        // off). №1033 (а) leans on the same twin: the restored user
        // dimension must gate on BOTH backends, and the round-trip's
        // public-conf restore means the fixed-egress check alone no
        // longer covers every refusal the static lane makes.
        runtime_user_clearance(fn_name, label, 0)?;
    }
    Ok(())
}

pub fn runtime_sink_check(
    fn_name: &str,
    arg_index: usize,
    label: &Label,
    line: u32,
    advisory: bool,
) -> Result<(), String> {
    // ── №1059 (ZG-2, issue #2207, ADR-0233): the telemetry NAME rule —
    // the RUNTIME twin of the static walk branch. Argument #0 of the
    // journal-writing telemetry builtins rides the stderr journal
    // verbatim (ADR-0228); a user-label join into the name is the leak
    // (`metric_counter("spot:" + grid_id, 1)`). The name must be a
    // literal (bottom) or a fully public value; the integrity axis stays
    // ungated (the №951 lane reasoning). The verdict is the SAME code
    // string the static lane emits — one rule, two lanes. The telemetry
    // advisory posture: `profile legacy { egress: permissive_with_audit }`
    // keeps the dispatch (the audit event fires) — the same contract the
    // fixed gate below runs.
    if arg_index == 0 && crate::builtins::telemetry::TELEMETRY_NAME_SINKS.contains(&fn_name) {
        let name_clean = label.conf == crate::labels::Conf::Public && label.user.is_empty();
        if !name_clean {
            let message = crate::interpreter::values::coded_error(
                crate::builtins::telemetry::CODE_TELEMETRY_NAME_TAINT,
                format!(
                    "[TELEMETRY_NAME_TAINT] runtime refusal at '{}' (line {}): argument #1 is the journal name — it must be a literal or a public value; the value carries {}",
                    fn_name, line, label
                ),
            );
            if advisory {
                eprintln!("[TELEMETRY_NAME_TAINT][audit-event] {} (audit event: profile legacy / egress permissive_with_audit)", message);
                return Ok(());
            }
            eprintln!("[TELEMETRY_NAME_TAINT][audit-event] {}", message);
            return Err(message);
        }
    }
    if let Some(_reason) = crate::semantic::clearance_failure(fn_name, label) {
        let reason = crate::audit::sink_check_id(fn_name, arg_index, label);
        let message = crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_SINK_CLEARANCE_RUNTIME,
            format!(
                "sink clearance violated at runtime: {} argument #{} carries label '{}' (line {}) — the value-label second line (№952); deny reason class: {}",
                fn_name,
                arg_index,
                label,
                line,
                reason
            ),
        );
        // ADR-0161 §compatibility: `profile legacy { egress:
        // permissive_with_audit }` switches the gate to ADVISORY — the
        // audit event fires and the dispatch proceeds, exactly like the
        // static lane (audit.rs: the Severity::Info downgrade). The
        // posture is the same `profile::resolve(...).permissive()` the
        // static gate reads — the two lanes agree on the posture as well
        // as the verdict (the naryad's own «one rule, two lanes»).
        if advisory {
            eprintln!(
                "[SINK_CLEARANCE][audit-event] {} (audit event: profile legacy / egress permissive_with_audit)",
                message
            );
            return Ok(());
        }
        eprintln!("[SINK_CLEARANCE][audit-event] {}", message);
        return Err(message);
    }
    Ok(())
}

// ── №1032 (ZG-1, gh#2137): the user-clearance policy facts ─────────────
//
// The program-level vocabulary (`label X` names) and the per-sink matrix
// (`policy { sink S ...; }`) ride a replaceable process slot: BOTH
// backends install the facts at program setup (the TW interpreter and
// compile_program), the static audit installs them at check entry — the
// annotation parser (`semantic::parse_label_ann`) reads the vocabulary
// snapshot so `String<public, exact_geo>` parses on every lane.
static USER_VOCAB: Mutex<Option<BTreeSet<String>>> = Mutex::new(None);
static USER_POLICY: Mutex<Option<UserPolicyFacts>> = Mutex::new(None);

// ── №1033 (the landing hotfix, 02.12): the label-state gate ──────────────
//
// The label-policy state above is process-ambient BY DESIGN: the runtime
// twin (`runtime_user_clearance`) and the VM's vocabulary reads
// (`user_vocab`) must stay visible on EVERY thread that executes a
// program — the interpreter's worker threads (learnable) and the test
// servers' handler threads included — so a thread_local here would
// silently weaken exactly the fail-closed paths №525 protects (the
// absent-state is indistinguishable from «the program declares no user
// labels»). But the state is PER-PROGRAM: two concurrent compile windows
// raced it — the second `install_user_policy` swapped the vocabulary
// under the first program's parse/gate walk. The observable defect: the
// leak-suite negatives n46/n47 flipped caught/not-caught across CI runs
// (tests/run_leak_suite.rs runs its two tests concurrently, both
// compiling programs; the annotation parse read a foreign vocabulary and
// dropped the user dimension). The gate serializes every label-state
// window — install → parse → gates → codegen, and the VM-run window —
// process-wide, reentrant per thread (the entries call entries:
// run_program_on_vm → compile_program, audit → check_program_with_root).
static LABEL_GATE: Mutex<()> = Mutex::new(());
thread_local! {
    static LABEL_GATE_DEPTH: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
    static LABEL_GATE_GUARD: std::cell::RefCell<Option<MutexGuard<'static, ()>>> =
        const { std::cell::RefCell::new(None) };
}

/// The reentrant, process-exclusive guard for a label-state window.
/// Acquire at the entry that installs the facts (or that runs a program
/// against them); release on drop (panic-safe). Nested acquisitions on
/// the same thread are free; the mutex serializes across threads.
pub struct LabelGate;

impl Drop for LabelGate {
    fn drop(&mut self) {
        LABEL_GATE_DEPTH.with(|d| {
            let n = d.get();
            if n <= 1 {
                LABEL_GATE_GUARD.with(|c| {
                    c.borrow_mut().take(); // the guard drop releases the mutex
                });
                d.set(0);
            } else {
                d.set(n - 1);
            }
        });
    }
}

pub fn label_gate() -> LabelGate {
    LABEL_GATE_DEPTH.with(|d| {
        let n = d.get();
        if n == 0 {
            let g = LABEL_GATE.lock().unwrap_or_else(|e| e.into_inner());
            LABEL_GATE_GUARD.with(|c| *c.borrow_mut() = Some(g));
        }
        d.set(n + 1);
    });
    LabelGate
}

/// The runtime policy facts (№1032): ranks + rows (the validated view).
/// №1123: `Clone` — the candidate-compile window snapshots and RESTORES
/// the caller's facts (a mid-run candidate parse never clobbers the
/// running program's policy).
#[derive(Clone)]
pub struct UserPolicyFacts {
    pub ranks: std::collections::BTreeMap<String, usize>,
    pub rows: std::collections::BTreeMap<String, Vec<crate::ast::PolicyRule>>,
}

/// Install the №1032 facts from the declaration list (call at EVERY
/// program setup: check, audit, compile, TW run). Replaceable — the
/// facts are per-program, tests swap them freely.
pub fn install_user_policy(declarations: &[crate::ast::Declaration]) {
    let vocab: BTreeSet<String> = declarations
        .iter()
        .filter_map(|d| match d {
            crate::ast::Declaration::Label(l) => Some(l.name.clone()),
            _ => None,
        })
        .collect();
    *USER_VOCAB.lock().unwrap_or_else(|e| e.into_inner()) = Some(vocab);
    let m = crate::semantic::user_matrix_of(declarations);
    *USER_POLICY.lock().unwrap_or_else(|e| e.into_inner()) = Some(UserPolicyFacts {
        ranks: m.ranks,
        rows: m.rows,
    });
}

/// №1123 (issue #2335): the label-state SNAPSHOT — the caller's №1032
/// facts taken before a candidate-compile window. `label_gate` serializes
/// the windows process-wide, but the gate alone does not restore state:
/// the candidate's `parser::parse` installs ITS vocabulary/matrix, and
/// the running program's facts must come back on the way out (the
/// absent-state is indistinguishable from "no user labels" — the fail-
/// closed paths must not see a foreign vocabulary).
#[derive(Clone)]
pub struct UserPolicySnapshot {
    vocab: Option<BTreeSet<String>>,
    policy: Option<UserPolicyFacts>,
}

pub fn snapshot_user_policy() -> UserPolicySnapshot {
    UserPolicySnapshot {
        vocab: USER_VOCAB.lock().unwrap_or_else(|e| e.into_inner()).clone(),
        policy: USER_POLICY
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clone(),
    }
}

/// Restore the snapshot taken by `snapshot_user_policy` (the same window,
/// the caller's facts — idempotent, the replaceable-slot semantics of
/// `install_user_policy`).
pub fn restore_user_policy(snap: UserPolicySnapshot) {
    *USER_VOCAB.lock().unwrap_or_else(|e| e.into_inner()) = snap.vocab;
    *USER_POLICY.lock().unwrap_or_else(|e| e.into_inner()) = snap.policy;
}

/// The vocabulary snapshot for the annotation parser.
pub fn user_vocab() -> BTreeSet<String> {
    USER_VOCAB
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .unwrap_or_default()
}

/// The RUNTIME user-clearance verdict (№1032): the [CLEARANCE] refusal
/// for a value flowing to a gated sink. Grant-covered deny entries check
/// the ADR-0155 ledger (`lookup_active_covering`) — fail-closed: an
/// absent/revoked/expired/consumed grant keeps the refusal.
pub fn runtime_user_clearance(fn_name: &str, label: &Label, line: u32) -> Result<(), String> {
    // ── №1119 (issue #2330): the reserved `sealed` word — the content
    // loaded from under the seal. The branch runs FIRST and refuses
    // UNCONDITIONALLY (before the facts lookup, the conservative
    // default): the seal is the EVALUATOR's capability — the gate
    // reads the holdout, the program never re-uses its content, and
    // NO program policy row releases the word (a `requires sealed` /
    // `allows sealed` row is vocabulary, not a release — the static
    // twin refuses the same way). The release-free route stays the
    // derived-decision form (a boolean computed from the value flows,
    // the word does not). The release vocabulary (the gate lane) is
    // №1126's.
    if label.user.contains(crate::semantic::RESERVED_SEALED_LABEL) {
        let message = crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_USER_CLEARANCE_RUNTIME,
            format!(
                "[CLEARANCE] runtime refusal at '{}' (line {}): {} — the reserved `sealed` word (the sealed holdout content, №1119) may not cross a program sink: the seal is the evaluator's capability, no policy row releases it",
                fn_name,
                line,
                label
            ),
        );
        eprintln!("[USER_CLEARANCE][audit-event] {}", message);
        return Err(message);
    }
    // ── №1059 (ZG-2, issue #2207, ADR-0233): the reserved `internal`
    // word — the metric-read values carry it (source_return_label). The
    // release is the program's EXPLICIT №1032 row (`requires internal` /
    // `allows internal`); a matrix-less program never releases. The
    // verdict rides the EXISTING user-clearance family (the [CLEARANCE]
    // spelling) — the static lane's walk branch and this twin share the
    // message shape. The branch runs BEFORE the facts lookup: the
    // matrix-less program must refuse too (the conservative default).
    if label
        .user
        .contains(crate::semantic::RESERVED_INTERNAL_LABEL)
    {
        let released = USER_POLICY
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .as_ref()
            .and_then(|f| f.rows.get(fn_name))
            .map(|rr| {
                rr.iter().any(|r| {
                    r.requires.as_deref() == Some(crate::semantic::RESERVED_INTERNAL_LABEL)
                        || r.allows
                            .iter()
                            .any(|(n, _)| n == crate::semantic::RESERVED_INTERNAL_LABEL)
                })
            })
            .unwrap_or(false);
        if !released {
            let message = crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_USER_CLEARANCE_RUNTIME,
                format!(
                    "[CLEARANCE] runtime refusal at '{}' (line {}): {} — the reserved `internal` word (the metric read, №1059/ADR-0233) reaches a public sink only through an explicit release row: `policy {{ sink {} requires internal }}`",
                    fn_name,
                    line,
                    label,
                    fn_name
                ),
            );
            eprintln!("[USER_CLEARANCE][audit-event] {}", message);
            return Err(message);
        }
    }
    if std::env::var("RT_DEBUG").is_ok() {
        let facts_rows = match USER_POLICY.lock() {
            Ok(g) => match g.as_ref() {
                Some(x) => x.rows.len(),
                None => 0,
            },
            Err(_) => 0,
        };
        eprintln!(
            "RT: twin name={} label={:?} facts_rows={}",
            fn_name, label, facts_rows
        );
    }
    let facts = USER_POLICY.lock().unwrap_or_else(|e| e.into_inner());
    let Some(facts) = facts.as_ref() else {
        return Ok(());
    };
    let Some(rules) = facts.rows.get(fn_name) else {
        return Ok(());
    };
    for row in rules {
        // requires / allows: the SAME verdict the static lane applies.
        if let Some(msg) =
            crate::semantic::user_clearance_failure(std::slice::from_ref(row), label, &facts.ranks)
        {
            let message = crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_USER_CLEARANCE_RUNTIME,
                format!(
                    "[CLEARANCE] runtime refusal at '{}' (line {}): {} — the policy matrix and the runtime twin agree on the verdict",
                    fn_name, line, msg
                ),
            );
            eprintln!("[USER_CLEARANCE][audit-event] {}", message);
            return Err(message);
        }
        // The grant-covered denies: static skips them, the runtime closes
        // them (fail-closed against the ledger).
        if let Some(g) = &row.unless_grant {
            for l in &row.denies {
                if label.user.contains(l) && crate::grants::lookup_active_covering(g).is_none() {
                    let message = crate::interpreter::values::coded_error(
                        crate::interpreter::values::CODE_USER_CLEARANCE_RUNTIME,
                        format!(
                            "[CLEARANCE] {} -> {} (line {}) — the deny is lifted only by a LIVE grant '{}' (the ADR-0155 ledger holds none)",
                            l, row.sink, line, g
                        ),
                    );
                    eprintln!("[USER_CLEARANCE][audit-event] {}", message);
                    return Err(message);
                }
            }
        }
    }
    Ok(())
}
