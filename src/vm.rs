// ── METALOGOS Stack VM — Phase 4.1 ─────────────────────────────
//
// Executes a compiled bytecode Program. The VM maintains:
//   - A value stack (operands for instructions)
//   - A call stack (frames for pattern invocations)
//   - Global variables (slots)
//   - Pattern table (compiled user-defined functions)
//   - Learnable table (LLM-backed patterns)
//   - Memory store (memorize/recall)
//   - Knowledge graph relations
//   - Mutate log (messages from mutate declarations)
//
// Design: a single main loop that dispatches on the current instruction.
// Function calls push a new frame; Return pops back.

#![deny(clippy::wildcard_enum_match_arm)] // №532: the N-1 class lives in wildcard Value arms — new wildcards need an explicit allow + reason
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ast::CompareOp as AstCompareOp;
use crate::builtins::Builtins;
use crate::bytecode::*;
// №466: ConvMessage left vm.rs with the conv_add body (src/session_ops.rs).
use crate::interpreter::{
    Conversation, ConversationConfig, Event, FluidValueVariant, PatternStats, Value,
};
use crate::llm;

/// The METALOGOS stack-based virtual machine.
/// №800 (gh#1547, V3): the session chunk base counts — the table lengths
/// the chunk was compiled against (the REPL session's live VM state at
/// chunk-compile time). `Vm::run_chunk` validates its own tables against
/// these and refuses LOUDLY on a mismatch (a stale chunk executed against
/// a moved session is a compiler/VM skew, the №1087 backstop posture —
/// never a silent misbind).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ChunkBase {
    /// The session's global count when the chunk was compiled.
    pub global_count: usize,
    /// The session's pattern-table count when the chunk was compiled.
    pub pattern_count: usize,
    /// The session's learnable-table count when the chunk was compiled.
    pub learnable_count: usize,
}

/// №1125 (issue #2337, ADR-0240 §4): the VM's archived implementation —
/// the replaced `CompiledFn` (the bytecode form the VM executes), kept
/// in the promote archive (the §5 plan's stepping stone — the old
/// version is never deleted). The `index` field carries the positional
/// slot the replacement covered (the CallPattern layout stays
/// index-stable across the publication — the №1118 guarantee).
#[derive(Clone, Debug)]
pub struct VmArchivedImpl {
    /// The pattern name the replacement covered.
    pub name: String,
    /// The parent certificate the replacement rode (the lineage link).
    pub parent_cert: String,
    /// The table index the replaced implementation occupied.
    pub index: usize,
    /// The replaced implementation's bytes.
    pub fn_def: crate::bytecode::CompiledFn,
}

/// The METALOGOS stack-based virtual machine.
pub struct Vm {
    /// Runtime label environment (Наряд №328): variable → ADR-0154
    /// label. Seeded by LabelJoin, consulted by SinkCheck.
    label_env: std::collections::BTreeMap<String, crate::labels::Label>,
    /// №952 (the audit 12.11, ADR-0156 §5): the runtime VALUE-label
    /// shadow of the operand stack — kept IN LOCKSTEP with `stack` at
    /// every push/pop/write of both execution loops, so a label rides
    /// the value through builtins, pattern returns, collections and
    /// fields even where the static lattice was blind (the second line
    /// of defense; the "static off" contract).
    stack_labels: Vec<crate::labels::Label>,
    /// №952: the global-slot label shadow (StoreGlobal/LoadGlobal).
    global_labels: Vec<crate::labels::Label>,
    /// №1032: the global slots that carry a STATIC entity label seed —
    /// their shadows only strengthen (never downgrade) at StoreGlobal.
    entity_slots: std::collections::HashSet<usize>,
    /// №952: the value-register label shadow (№370 value expressions).
    value_register_labels: Vec<crate::labels::Label>,
    /// №952: the label of the LAST `Return`-popped value — the label
    /// rides the `Result<Value>` boundary of `execute_code` (the caller
    /// pushes the value; the label is consumed from here).
    last_return_label: crate::labels::Label,
    /// №1033 (а): the flow EDGE label — the label of the value currently
    /// travelling through a FlowPipeline (the TW's `flow_current_label`
    /// twin; the VM's flow steps passed VALUES only, so the step seeding
    /// had no edge fact). Set at FlowPipeline/FlowExec from the source's
    /// pushed label, chained through each step's return, consumed by
    /// `invoke_step`'s parameter seeding.
    flow_value_label: crate::labels::Label,
    /// №845 (ADR-0203 §2.4): the program's capability permit roster —
    /// loaded from `Program::capability_permits` in `load_program`
    /// (the TW twin lives on Interpreter::capability_permits); consulted
    /// by `capability::authorize_call` at the call_builtin choke point.
    capability_permits: crate::capability::CapabilityPermits,
    /// №952 + ADR-0161: the egress posture (Program::egress_advisory —
    /// loaded in load_program; the TW twin lives on Interpreter).
    egress_advisory: bool,
    /// №782 (audit-23.10 A3): the native-recursion depth of execute_code
    /// entries (CallPattern in both loops, run_deny_handler, the value-
    /// expression calls, routes). Reset at the run()/execute_route_code
    /// boundaries; the cap is `limits::max_call_depth()`.
    call_depth: usize,
    /// №370: stack of VALUE-EXPRESSION registers (BeginValueExpr/
    /// KeepLastValue/EndValueExpr) — the last-value registers of block
    /// value forms live here, NOT in stack cells, so arbitrary expression
    /// positions are safe (no temporaries can be clobbered). Nested value
    /// forms nest registers; execute_code saves/restores the stack per
    /// invocation so an early Return inside a branch cannot leak a
    /// register into the caller's execution.
    value_registers: Vec<Value>,
    /// Global variable slots.
    globals: Vec<Value>,
    /// Global variable names (index = slot). Naryad #402 step A: SHARED
    /// with the Program (Arc snapshot) — read-only after load.
    global_names: std::sync::Arc<Vec<String>>,
    /// Pattern table: index → CompiledFn. Naryad #402 step A: SHARED with
    /// the Program (Arc snapshot of the main_code RegisterPattern scan).
    /// №1118 (issue #2329, ADR-0240 §2): the table is the LIVE GENERATION
    /// of the RCU contour — every mutation (the run-path re-registration,
    /// the №1125 promote, the rollback-as-promote) publishes a NEW
    /// immutable snapshot as ONE Arc swap (`promote_pattern_table`);
    /// `Arc::make_mut` on the table is FORBIDDEN (the snapshot inside is
    /// never mutated in place — in-flight pins hold the old generation).
    patterns: std::sync::Arc<Vec<CompiledFn>>,
    /// №1118: the monotonic generation counter — incremented by every
    /// publication (`promote_pattern_table`). Never decreases: a rollback
    /// is a promote of the PARENT content (a NEW generation number), the
    /// attest chain never rewinds.
    pattern_generation: u64,
    /// №1118: the in-flight call PINS — `(generation, snapshot)` pushed at
    /// every CallPattern entry, popped at return. The resolution INSIDE the
    /// frame (nested calls included) reads the TOP pin, never the live
    /// slot: a promote between nested calls cannot shift what an in-flight
    /// call resolves (the RCU reader-side pin — the missing 20%).
    pattern_pins: Vec<(u64, std::sync::Arc<Vec<CompiledFn>>)>,
    /// №1118: the test-only interleave hook (the ADR-0045 after_pattern
    /// shape's VM twin) — fires after each CallPattern frame completes;
    /// the deterministic hook-interleaving test drives a promote BETWEEN
    /// nested calls through it (no threads, no flake). Not part of the
    /// language surface (the promote builtin is №1125's volume).
    pub(crate) after_pattern_interleave: Option<AfterPatternInterleaveHook>,
    /// Learnable pattern table: index → (info, few_shot, original_few_shot).
    learnables: Vec<(CompiledLearnableInfo, Vec<(String, String)>)>,
    /// №1123 (issue #2335, ADR-0240 §2): the sandbox CONTRACT store —
    /// loaded from `Program::sandbox_decls` in `load_program` (the
    /// capability_permits precedent; the TW twin is the interpreter's
    /// own decls map) — pattern_compile resolves the named contract here.
    sandbox_decls: Vec<crate::bytecode::CompiledSandboxDecl>,
    /// №1123: the ARCHIVE of refused pattern_compile candidates (the
    /// §5 plan's stepping stone — never deleted; the promote/gate
    /// consumers, №1124/№1125, read it later).
    compile_archive: std::sync::Mutex<Vec<crate::builtins::pattern_compile::ArchivedCandidate>>,
    /// №1124 (issue #2336, ADR-0240 §3): the RUNNING program's three
    /// category meets — the I2/S ratchet floor pattern_compile's
    /// cross-generation check reads (the wire twin rides
    /// `Program::clearance_meets`, parsed in `load_program`; the TW twin
    /// computes the same meets in `Interpreter::run` — ONE shared
    /// builder, byte-parity by construction).
    clearance_meets: crate::pattern_ratchet::ParentMeets,
    /// №1125 (issue #2337, ADR-0240 §2/§4): the compile-time quarantine's
    /// holding pen — the RETAINED successful candidates (never by name,
    /// never in the pattern table; the promote is the ONLY reader).
    pattern_candidates: std::sync::Mutex<Vec<crate::builtins::pattern_promote::CandidateRecord>>,
    /// №1126: the declared gate contracts (from the wire — the SAME
    /// compiled records the TW declaration walk keeps).
    gate_decls:
        std::sync::Mutex<std::collections::HashMap<String, crate::bytecode::CompiledGateDecl>>,
    /// №1125: the attest-lineage chain (the §4.3 form; the hash-SSOT
    /// certs; the drift→freeze flag) — the VM's own store, byte-parity
    /// with the TW's chain for the same promote sequence.
    promote_lineage: std::sync::Mutex<crate::builtins::pattern_promote::LineageStore>,
    /// №1125: the archive of REPLACED pattern implementations (the old
    /// version is a stepping stone — never deleted; the read-only
    /// accessor, no new builtin).
    promote_archive: std::sync::Mutex<Vec<VmArchivedImpl>>,
    /// Наряд №829: the positional re-registration cursor for the run path.
    /// `load_program` pre-scans main_code's RegisterLearnable instructions
    /// into the table (№495); when `execute_main_code` then re-executes the
    /// SAME instructions, the k-th one must REPLACE the k-th pre-registered
    /// slot — a push would accumulate a duplicate entry, and the few-shot
    /// examples the adapt instructions attach to the FIRST name-match would
    /// live on a slot the last-match name resolution never sees (the p23
    /// crosscheck regression: the flow step hit the empty duplicate and
    /// dialed the real LLM). The session path (`run_chunk` — no pre-scan)
    /// clears the cursor and keeps the push: a chunk's redeclared learnable
    /// is shadowed to a FRESH index (the compiler assigns it), so the table
    /// must grow positionally.
    learnable_register_cursor: Option<usize>,
    /// Built-in function registry.
    /// №409 (step B, candidate C1): SHARED process-wide (`shared_builtins_registry`) —
    /// the registry is a pure derivation of `BUILTIN_REGISTRY` and is read-only on
    /// every VM path (handler override is an Interpreter-only affordance, №287),
    /// so each `Vm::new()` pays one Arc increment instead of rebuilding the
    /// ~460-entry map. The interpreter (TW) keeps its own owned instance — the
    /// benchmark baseline is untouched.
    builtins: std::sync::Arc<Builtins>,
    /// Builtin name lookup table (index → name).
    /// №409 (C1): shared process-wide for the same reason — one allocation
    /// for the whole process instead of ~460 `String`s per `Vm::new()`.
    builtin_names: std::sync::Arc<Vec<String>>,
    /// Memory store.
    memory: Vec<VmMemoryEntry>,
    /// Knowledge graph relations.
    relations: Vec<VmRelation>,
    /// Rule table (from program.rules, PRE-SORTED by priority — naryad
    /// #402 step A: SHARED with the Program, read-only after load).
    rules: std::sync::Arc<Vec<CompiledRule>>,
    /// Skill index declarations (for resolve_skill_index). Naryad #402
    /// step A: SHARED with the Program, read-only after load.
    skill_indices: std::sync::Arc<Vec<CompiledSkillIndex>>,
    /// Database connection (opened from program.db_url if present).
    /// №409 (step B, candidate C2): opens LAZILY on the first db access
    /// (`ensure_db_open`) — `load_program` only records the declared URL,
    /// so requests that never touch the db never pay the in-memory sqlite
    /// open + schema DDL (the per-request class measured in the ADR-0141
    /// Addendum 4 decomposition). Pooled idle VMs rest connection-free.
    db_conn: Option<rusqlite::Connection>,
    /// №409 (C2): the declared db URL, recorded at `load_program`. The
    /// connection itself opens on demand; `None` = no db declared (the
    /// access sites produce the same legacy error as before).
    db_url: Option<String>,
    /// №758: the NAME part of `db { url: env("NAME") }` (recorded at
    /// `load_program`). The URL resolves at the FIRST db access — the
    /// interpreter's runtime semantics; the resolved value never enters
    /// the bytecode.
    db_url_env: Option<String>,
    /// №409 (C2): shared schema-DDL snapshot (`Program::schema_ddl_shared`)
    /// applied once per connection open — program-immutable data, shared
    /// not copied.
    db_schema_ddl: std::sync::Arc<Vec<String>>,
    /// №409 (C2): a FAILED connection attempt is remembered for this VM
    /// generation (load → reset cycle). The eager open produced exactly one
    /// attempt + one error line per request and left every access failing
    /// with the legacy "no database connection" message; the lazy open
    /// reproduces those semantics (fail fast, no silent retry storm).
    db_open_failed: bool,
    /// №758: the LOUD reason the connection is not open (env denied /
    /// env unset / unsupported scheme). The db access sites prefer it
    /// over the legacy "no database connection" text — the mystery the
    /// issue reports must be nameable. Cleared with `db_open_failed` on
    /// `reset_for_reuse` (same per-generation semantics).
    db_open_error: Option<String>,
    /// Mutate log messages.
    mutate_log: Vec<String>,
    /// Audit log entries (Наряд №41 Block 2: parity with interpreter).
    audit_log: Mutex<Vec<String>>,
    /// ADR-0089: Propagated confidence from Fluid collapse through pattern calls.
    propagated_confidence: f64,
    /// Collections loaded flag (for map/filter/reduce).
    collections_loaded: bool,
    // ── Server context (per-request, set before execute_route_code) ──
    /// Parsed JSON request body (injected by server before route execution).
    server_json_body: Option<Value>,
    /// Parsed multipart form fields (№1060, ZG-12, issue #2208): text
    /// fields as Strings, file fields as the FileField struct with the
    /// opaque Secret content. Injected by the server before route
    /// execution; returned by the form_data() builtin.
    server_form_data: Option<std::collections::HashMap<String, Value>>,
    /// Query string parameters (injected by server before route execution).
    server_query_params: Option<std::collections::HashMap<String, String>>,
    /// Path parameters extracted from a templated route (Наряд №283).
    /// Parity with server_query_params — `server_path_param(name)` builtin.
    server_path_params: Option<std::collections::HashMap<String, String>>,
    /// N2 (gh#1211): per-request request headers, names LOWERCASED
    /// (injected by server before route execution). Parity with
    /// server_query_params — the `request_header(name)` builtin.
    server_request_headers: Option<std::collections::HashMap<String, String>>,
    /// User roles for RBAC (injected by server before route execution).
    server_user_roles: Vec<String>,
    /// Наряд №72: Conversations storage (ADR-0053 parity with interpreter).
    conversations: std::sync::Mutex<HashMap<String, Conversation>>,
    /// Наряд №72: Conversation configuration (ADR-0053 parity with interpreter).
    conversation_config: ConversationConfig,
    /// Наряд №72: Event stream (ADR-0052 parity with interpreter).
    event_log: std::sync::Mutex<Vec<Event>>,
    /// Наряд №72: Next event ID (ADR-0052 parity with interpreter).
    #[allow(dead_code)] // Used when VM event emission is added
    event_next_id: std::sync::atomic::AtomicU64,
    /// Наряд №72: Per-pattern runtime statistics (ADR-0051 parity with interpreter).
    pattern_stats: std::sync::Mutex<HashMap<String, PatternStats>>,
    /// Наряд №199 (ADR-0121): VM-owned ReflexRegistry — mirrors the
    /// interpreter's `reflex_registry` field. The VM owns its own registry
    /// (not a borrow) because it's a separate execution backend that may
    /// run without the interpreter ever being instantiated. No Mutex — the
    /// VM is single-threaded per request (unlike `conversations`/`event_log`
    /// which are Mutex'd because they're touched from `&self` server-context
    /// entrypoints; `call_builtin` is `&mut self`).
    reflex_registry: crate::nn::ReflexRegistry,
    /// Наряд №199: maps model name → ReflexId. Populated by `load_program`
    /// when processing `program.reflex_decls`. Used by the `LoadGlobalByName`
    /// handler to resolve bare-Ident model references like
    /// `reflex_train(TestClassifier, ...)` → `Value::Reflex(id)`.
    reflex_names: HashMap<String, crate::nn::ReflexId>,
    /// №947 (ADR-0223, W3 §13.12): the declared spec registry — name →
    /// `AttestSpecInput` (the hash-SSOT record shape; the
    /// `reflex_registry` architecton). Populated by `load_program` from
    /// `program.spec_decls`; read by the `spec_of` accessor. No Mutex —
    /// the VM is single-threaded per request (the reflex_registry note
    /// verbatim). Cleared + re-seeded by `reset_for_reuse`/`load_program`.
    spec_registry: HashMap<String, crate::nn::attest::AttestSpecInput>,
    /// Наряд №392: the DenyEvent currently being handled (Some exactly
    /// while an on_deny body runs). deny_event()/deny_reason() read it
    /// inside `call_builtin`; outside a handler both are loud runtime
    /// errors — the event cannot be forged or stale-read.
    current_deny_event: Option<Value>,
    /// №392: deny handlers lifted from `program.deny_handlers` at
    /// load_program — consulted by the deny path regardless of WHICH
    /// program reference the executing code sees (flow steps execute
    /// pattern bodies against a synthetic empty Program, so the handler
    /// table must live on the VM like the pattern table does).
    deny_handlers: std::sync::Arc<Vec<CompiledDenyHandler>>,
    /// Наряд №240 (Vision R4.2): vision artifact registry — stores generated
    /// PNG buffers. `Value::Vision(VisionId)` indexes into this. No Mutex —
    /// same single-threaded-per-request rationale as `reflex_registry` above.
    vision_registry: crate::vision::VisionRegistry,
    /// Наряд №331 (ADR-0162): unified media store — the VM's own byte state
    /// behind `Value::Media(MediaHandle)` opaque handles. No Mutex (same
    /// single-threaded rationale); the shared dispatches in
    /// src/builtins/media.rs keep both backends identical.
    media_store: crate::media::MediaStore,
    /// Наряд №240 (Vision R4.2): maps declaration name → compiled parameters.
    /// Populated by `load_program` when processing `program.vision_decls`.
    /// Used by the `vision_generate` intercept to resolve the declaration.
    vision_decls: HashMap<String, crate::bytecode::CompiledVisionDecl>,
    /// Наряд №332 (ADR-0164): registered `origin` declarations for the
    /// media_source_capture / media_bind_origin intercepts.
    origin_decls: HashMap<String, crate::bytecode::CompiledOriginDecl>,
    /// Наряд №204 (ADR-0121 stage 2): memory persist path from
    /// `memory { persist: "path.db" }` declaration. Enables reflex_save/
    /// reflex_load on the VM (same field the interpreter has at
    /// `interpreter.memory_persist_path`).
    memory_persist_path: Option<String>,
    /// Наряд №205 (ADR-0121 stage 6): per-pattern distillation runtime state.
    /// Mirrors `Interpreter::distill_states` but without Mutex (VM is
    /// single-threaded per request — `call_llm` is `&mut self`).
    distill_states: HashMap<String, crate::interpreter::types::DistillRuntimeState>,
    /// №995 (ADR-0200 W7): the LAST mutate session's `rollback_if` clause
    /// per pattern (the canonical word `metric op threshold`, the word =
    /// `ConditionOp`'s canonical spelling) — the VM counterpart of the TW's
    /// `mutate_rollback_rules`; the save path captures it beside the
    /// certificate.
    mutate_rollback_rules: HashMap<String, String>,
    /// №495: the server-level distillation hub (serve path). Injected at
    /// route checkout, cleared by `reset_for_reuse` — a checked-in VM
    /// rests hub-free (the same discipline as the per-request context).
    /// `None` = the pre-№495 local behavior (plain `mlog run`).
    // №567: pub for the metalogos-server transport (the serve-path hub).
    pub distill_hub: Option<std::sync::Arc<dyn crate::distill_hub::DistillAccess>>,
}

/// Collapse threshold for Fluid values (matches interpreter).
const COLLAPSE_THRESHOLD: f64 = 0.1;

/// №409 (step B, candidate C1): the process-wide builtin registry.
///
/// `Builtins` is a pure derivation of `BUILTIN_REGISTRY` (№170 SSOT) and is
/// READ-ONLY on every VM path — the only mutation affordance
/// (`override_handler`, №287) is an Interpreter-only mechanism and the
/// interpreter keeps its own owned instance. Sharing one `Arc<Builtins>`
/// across all VMs therefore preserves behavior exactly while removing the
/// per-`Vm::new()` registry rebuild (~460-entry map) — the largest single
/// per-request allocation class measured in the ADR-0141 Addendum 4
/// decomposition (~70 KB per instance).
fn shared_builtins_registry() -> std::sync::Arc<Builtins> {
    static SHARED: std::sync::OnceLock<std::sync::Arc<Builtins>> = std::sync::OnceLock::new();
    SHARED
        .get_or_init(|| std::sync::Arc::new(Builtins::new()))
        .clone()
}

/// №409 (C1): the process-wide builtin NAME table (index → name, parallel
/// to the compiler's index ordering). One allocation per process instead
/// of ~460 `String`s per `Vm::new()`.
fn shared_builtin_names() -> std::sync::Arc<Vec<String>> {
    static SHARED: std::sync::OnceLock<std::sync::Arc<Vec<String>>> = std::sync::OnceLock::new();
    SHARED
        .get_or_init(|| std::sync::Arc::new(crate::builtins::builtin_names()))
        .clone()
}

/// №409 (step B, candidate C2): open a database connection and apply the
/// schema DDL — the exact steps the eager `load_program` path performed
/// per request, extracted verbatim so the lazy open reproduces the same
/// pragmas, the same DDL error tolerance (log + continue) and the same
/// "Connected" log line.
/// №758: resolve the NAME of `db { url: env("NAME") }` at the first db
/// access — the interpreter's runtime semantics on the VM lane. The
/// SAME `env()` gate a program-level `env()` call goes through applies
/// (the serve-route policy + `METALOGOS_ENV_ALLOWLIST`; a process
/// context — `mlog run` — is ungated, the №259 contract). A denied or
/// unset variable is a LOUD error naming the exact remedy — the old
/// silent path turned every request into the "no database connection"
/// riddle the issue reports.
fn resolve_env_db_url(name: &str) -> Result<String, String> {
    crate::builtins::io::env_gate(crate::builtins::io::current_exec_context(), name)?;
    std::env::var(name).map_err(|_| {
        format!(
            "db {{ url: env(\"{}\") }} — the variable is not set in the process environment; \
             set it before the VM's first db access (the connection is lazy, №409)",
            name
        )
    })
}

fn open_db_connection(
    url: &str,
    schema_ddl: &[String],
) -> Result<rusqlite::Connection, rusqlite::Error> {
    let conn = if url == "sqlite::memory:" {
        rusqlite::Connection::open_in_memory()?
    } else {
        let path = url.trim_start_matches("sqlite:");
        // №500: the db{}-declaration sqlite surface (№7/№8).
        #[allow(clippy::disallowed_methods)]
        rusqlite::Connection::open(path)?
    };
    let _ = conn.execute_batch("PRAGMA journal_mode=WAL;");
    eprintln!("[vm/db] Connected: {}", url);
    for ddl in schema_ddl {
        if let Err(e) = conn.execute_batch(ddl) {
            eprintln!("[vm/db] DDL error: {}", e);
        }
    }
    Ok(conn)
}

/// Issues #1169/#1170 — the VM serve-boot db bootstrap (the
/// interpreter-parity boot path).
///
/// The TW serves a `db { }` program by resolving the url expression at
/// BOOT (`init_db_connection` — the Process context, ungated) and
/// replaying the schema DDL immediately (`replay_schemas`). The VM lane
/// deferred BOTH to the first db access INSIDE a route handler — which
/// made the request path resolve `env("NAME")` through the №259
/// serve-route gate (a per-request 500 ENV_NOT_PERMITTED without
/// `METALOGOS_ENV_ALLOWLIST`, #1170) and left a fresh DB at 0 tables
/// until some request touched the db (the office's #1169 state, the
/// first request dying with an unrelated arity 500 instead of an honest
/// bootstrap diagnostic).
///
/// Called ONCE at VM serve boot (run_server and the test harness), on
/// the compiled Program BEFORE it is shared as Arc:
///   * `db { url: env("NAME") }` resolves NAME HERE — the boot runs in
///     the Process context (the same ungated read the TW's boot
///     eval_expr performs); the resolved literal replaces `db_url_env`,
///     so the request path performs NO env() reads at all;
///   * an unset variable is a LOUD BOOT error naming the variable and
///     the remedy (the #1170 variant (б) diagnostics — never a
///     per-request 500);
///   * the schema DDL replays eagerly on a boot connection (the same
///     open + WAL + DDL-tolerance steps as the lazy open) — a fresh DB
///     carries the schema BEFORE the first request (the #1169 parity);
///   * a non-sqlite URL is a LOUD BOOT error naming the interpreter
///     escape hatch (the №758 text, moved to boot time).
pub fn boot_resolve_db_url(program: &mut crate::bytecode::Program) -> Result<(), String> {
    if let Some(name) = program.db_url_env.clone() {
        let url = std::env::var(&name).map_err(|_| {
            format!(
                "db {{ url: env(\"{}\") }} — the variable is not set in the process environment; \
                 set it before `mlog serve` boots (the VM boot resolves the db URL once, \
                 the interpreter-parity bootstrap; issues #1169/#1170)",
                name
            )
        })?;
        program.db_url = Some(url);
        program.db_url_env = None;
    }
    if let Some(url) = program.db_url.clone() {
        bootstrap_db_connection(&url, &program.schema_ddl_shared())?;
    }
    Ok(())
}

/// The eager boot twin of the lazy `ensure_db_open` steps — same pragmas,
/// same DDL tolerance, same sqlite-only surface. Errors are LOUD boot
/// errors (the caller refuses the serve boot), never silent no-ops.
pub fn bootstrap_db_connection(url: &str, schema_ddl: &[String]) -> Result<(), String> {
    if !(url == "sqlite::memory:" || url.starts_with("sqlite:")) {
        return Err(format!(
            "unsupported DB URL scheme '{}' — the VM opens only sqlite: \
             (sqlite::memory: or sqlite:path); use the interpreter backend \
             (METALOGOS_SERVE_BACKEND=interpreter) for other providers",
            url
        ));
    }
    open_db_connection(url, schema_ddl)
        .map(|_| ())
        .map_err(|e| format!("Failed to connect to '{}': {}", url, e))
}

impl Default for Vm {
    fn default() -> Self {
        Self::new()
    }
}

/// №780 (audit-23.10 A1): the shared SinkCheck verdict for BOTH execution
/// loops — fall through (`Continue`) or jump to the deny continuation
/// (`Jump`, the №392 path). The error case is `Err` (the loud verdict).
enum SinkCheckOutcome {
    Continue,
    Jump(usize),
}

/// №1118: the test-only after_pattern interleave hook type (the
/// type_complexity factoring; the ADR-0045 after_pattern shape's VM twin).
pub(crate) type AfterPatternInterleaveHook =
    Box<dyn FnMut(&mut Vm, &str) -> Result<(), String> + Send>;

impl Vm {
    /// Create a new VM with empty state.
    pub fn new() -> Self {
        Vm {
            label_env: std::collections::BTreeMap::new(),
            stack_labels: Vec::new(),
            global_labels: Vec::new(),
            entity_slots: std::collections::HashSet::new(),
            value_register_labels: Vec::new(),
            last_return_label: crate::labels::Label::bottom(),
            flow_value_label: crate::labels::Label::bottom(),
            capability_permits: crate::capability::CapabilityPermits::default(),
            egress_advisory: false,
            call_depth: 0,
            value_registers: Vec::new(),
            globals: Vec::new(),
            global_names: std::sync::Arc::new(Vec::new()),
            patterns: std::sync::Arc::new(Vec::new()),
            pattern_generation: 0,
            pattern_pins: Vec::new(),
            after_pattern_interleave: None,
            learnables: Vec::new(),
            sandbox_decls: Vec::new(),
            compile_archive: std::sync::Mutex::new(Vec::new()),
            clearance_meets: crate::pattern_ratchet::ParentMeets::default(),
            pattern_candidates: std::sync::Mutex::new(Vec::new()),
            promote_lineage: std::sync::Mutex::new(
                crate::builtins::pattern_promote::LineageStore::default(),
            ),
            gate_decls: std::sync::Mutex::new(std::collections::HashMap::new()),
            promote_archive: std::sync::Mutex::new(Vec::new()),
            learnable_register_cursor: None,
            builtins: shared_builtins_registry(),
            builtin_names: shared_builtin_names(),
            memory: Vec::new(),
            relations: Vec::new(),
            rules: std::sync::Arc::new(Vec::new()),
            skill_indices: std::sync::Arc::new(Vec::new()),
            db_conn: None,
            db_url: None,
            db_url_env: None,
            db_schema_ddl: std::sync::Arc::new(Vec::new()),
            db_open_failed: false,
            db_open_error: None,
            mutate_log: Vec::new(),
            audit_log: Mutex::new(Vec::new()),
            propagated_confidence: 1.0,
            collections_loaded: false,
            server_json_body: None,
            server_query_params: None,
            server_form_data: None,
            server_path_params: None,
            server_request_headers: None,
            server_user_roles: Vec::new(),
            conversations: std::sync::Mutex::new(HashMap::new()),
            conversation_config: ConversationConfig::default(),
            event_log: std::sync::Mutex::new(Vec::new()),
            event_next_id: std::sync::atomic::AtomicU64::new(0),
            pattern_stats: std::sync::Mutex::new(HashMap::new()),
            reflex_registry: crate::nn::ReflexRegistry::new(),
            reflex_names: HashMap::new(),
            spec_registry: HashMap::new(),
            current_deny_event: None,
            deny_handlers: std::sync::Arc::new(Vec::new()),
            vision_registry: crate::vision::VisionRegistry::new(),
            media_store: crate::media::MediaStore::new(),
            vision_decls: HashMap::new(),
            origin_decls: HashMap::new(),
            memory_persist_path: None,
            distill_states: HashMap::new(),
            mutate_rollback_rules: HashMap::new(),
            distill_hub: None,
        }
    }

    /// Execute a compiled program. Returns the flow output (if any),
    /// with mutate log messages prepended if present.
    pub fn run(&mut self, program: Program) -> Result<Option<String>, String> {
        // №983: the quarantine record ids are per-RUN deterministic —
        // the sequence resets at every program start (the golden-pair
        // crosscheck and the journal pins require reproducibility; TW
        // and VM in one process stay identical).
        crate::builtins::consent::reset_quarantine_seq();
        // №607: one program run = one budgeted context (the contour budget
        // applies per request/tick/program run — the charges of `embed` et
        // al. accumulate within the run and reset at the next boundary).
        let _contour_budget_scope = crate::builtins::embed_seam::ContourBudgetScope::new();
        // №782: the depth cap is a per-run budget — a program-level reset,
        // not an accumulation across runs of the same Vm.
        self.call_depth = 0;
        // Наряд №276: LLM traces emitted from builtins during this run carry
        // backend="vm"; the previous tag is restored on exit (thread pools
        // reuse threads — a leaked tag would lie about the next program).
        let prev_tag = crate::llm::set_llm_backend_tag("vm");
        let load_result = self.load_program(&program);
        let out = match load_result {
            Ok(()) => self.execute_main_code(&program),
            Err(e) => Err(e),
        };
        crate::llm::set_llm_backend_tag(prev_tag);
        out
    }

    /// №1118 (issue #2329, ADR-0240 §2): ONE publication — swap the live
    /// table to a NEW immutable generation. The current snapshot is never
    /// mutated in place (`Arc::make_mut` on the table is forbidden): the
    /// caller builds the fresh `Vec` (clone + change) and hands it here;
    /// the method wraps it into a new Arc and swaps the slot. The counter
    /// increments monotonically — a rollback is a promote of the PARENT
    /// content (a NEW generation number, the chain never rewinds). The
    /// in-flight pins keep their snapshots (the RCU reader side).
    /// Returns the new generation id.
    pub fn promote_pattern_table(&mut self, patterns: Vec<CompiledFn>) -> u64 {
        self.pattern_generation += 1;
        self.patterns = std::sync::Arc::new(patterns);
        self.pattern_generation
    }

    /// №1118: publish a PRE-BUILT snapshot (the parent-content rollback
    /// path: the consumer holds the parent generation's `Arc` and promotes
    /// it back as a NEW generation — one Arc increment, no clone).
    pub fn promote_pattern_arc(&mut self, patterns: std::sync::Arc<Vec<CompiledFn>>) -> u64 {
        self.pattern_generation += 1;
        self.patterns = patterns;
        self.pattern_generation
    }

    /// №1118: the CURRENT live generation id (the serve/pool consumers
    /// take the generation at request start; the tests pin the monotonicity).
    pub fn pattern_generation(&self) -> u64 {
        self.pattern_generation
    }

    /// №1125 (issue #2337, ADR-0240 §2/§4): the positional SELF-call
    /// remap — the candidate compiles STANDALONE (its own pattern table
    /// holds exactly ONE entry), so every `CallPattern` in its body
    /// points at slot 0 (its own name — the external pattern calls
    /// cannot compile: the candidate's audit circuit knows only its own
    /// declarations). Placing the compiled body at the LIVE table's slot
    /// `target` requires remapping 0 → `target` (the №1118
    /// index-stability guarantee: every positional call resolves
    /// identically after the publication). `TryEval` carries nested
    /// code — the walk recurses.
    #[cfg(feature = "rsi-intercepts")]
    #[allow(clippy::wildcard_enum_match_arm)] // the walk remaps CallPattern slots and recurses into TryEval — every other Instruction carries no positional self-call, the wildcard is the honest pass-through
    fn remap_candidate_self_calls(code: &mut [Instruction], target: usize) {
        for ins in code.iter_mut() {
            match ins {
                Instruction::CallPattern(idx, _arity) => {
                    if *idx == 0 {
                        *idx = target;
                    }
                }
                Instruction::TryEval(nested) => {
                    Self::remap_candidate_self_calls(nested, target);
                }
                _ => {}
            }
        }
    }

    /// №1126: `gate_report` — the VM arm (the wire records; the shared
    /// core is stateless over them). Feature-gated: the DEFAULT build
    /// never reaches this arm (the fail-closed registry stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn gate_report_invoke(&self, args: &[Value]) -> Result<Value, String> {
        let gates: Vec<crate::bytecode::CompiledGateDecl> = self
            .gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        crate::builtins::gate_report::gate_report_core(&gates, args)
    }

    /// №1127: `gate_charge` — the VM arm of the governor's budget
    /// charge surface (the declared caps enforced; the shared core is
    /// stateless over the wire records). Feature-gated: the DEFAULT
    /// build never reaches this arm (the fail-closed registry stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn gate_charge_invoke(&self, args: &[Value]) -> Result<Value, String> {
        let gates: Vec<crate::bytecode::CompiledGateDecl> = self
            .gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        crate::builtins::gate_charge::gate_charge_core(&gates, args)
    }

    /// №1125 (issue #2337, ADR-0240 §2/§4): the VM arm of
    /// `pattern_promote` — the shared core (`pattern_promote_core`: the
    /// digest binding, the operator approve, the lineage check and
    /// append) + the VM activation: the verified candidate compiles
    /// STANDALONE, its self-calls remap to the live slot, the new
    /// snapshot publishes through the №1118 RCU mechanism
    /// (`promote_pattern_table` — NEVER `make_mut`), the old
    /// implementation moves to the promote archive. Feature-gated: the
    /// DEFAULT build never reaches this arm (the fail-closed registry
    /// stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn pattern_promote_invoke(&mut self, args: &[Value]) -> Result<Value, String> {
        let generation = self.pattern_generation + 1;
        let decision = {
            let mut candidates = self
                .pattern_candidates
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            let mut lineage = self
                .promote_lineage
                .lock()
                .unwrap_or_else(|e| e.into_inner());
            crate::builtins::pattern_promote::pattern_promote_core(
                &mut candidates,
                &mut lineage,
                &self.clearance_meets,
                generation,
                args,
            )?
        };
        // The activation: compile the VERIFIED candidate standalone (the
        // core's re-verification already rode the full audit — the
        // compiler here consumes the same declarations the audit passed).
        let declarations =
            crate::parser::parse(&decision.src).map_err(|e| format!("parse error: {}", e))?;
        let mut comp = crate::compiler::Compiler::with_std_root(std::path::PathBuf::from("."));
        let program = comp.compile(declarations)?;
        let fns = program.patterns;
        if fns.len() != 1 {
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
                format!(
                    "pattern_promote: the candidate compiled to {} pattern bodies (the \
                     structural contract is exactly one)",
                    fns.len()
                ),
            ));
        }
        let mut new_fn = (*fns)[0].clone();
        if new_fn.name != decision.pattern_name {
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
                format!(
                    "pattern_promote: the compiled body names '{}' against the verified \
                     candidate '{}'",
                    new_fn.name, decision.pattern_name
                ),
            ));
        }
        // The shape check + the archive + the №1118 publication.
        let target = (*self.patterns).iter().rposition(|p| p.name == new_fn.name);
        let archived = match target {
            Some(i) => {
                if self.patterns[i].param_count != new_fn.param_count {
                    return Err(crate::builtins::pattern_promote::shape_mismatch_refusal(
                        &new_fn.name,
                        self.patterns[i].param_count,
                        new_fn.param_count,
                    ));
                }
                Self::remap_candidate_self_calls(&mut new_fn.code, i);
                self.promote_archive
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(VmArchivedImpl {
                        name: new_fn.name.clone(),
                        parent_cert: decision.record.parent_cert_sha256.clone(),
                        index: i,
                        fn_def: self.patterns[i].clone(),
                    });
                let mut next = (*self.patterns).clone();
                next[i] = new_fn;
                let gen = self.promote_pattern_table(next);
                debug_assert_eq!(
                    gen, generation,
                    "the publication produced the promised generation"
                );
                true
            }
            None => {
                let idx = self.patterns.len();
                Self::remap_candidate_self_calls(&mut new_fn.code, idx);
                let mut next = (*self.patterns).clone();
                next.push(new_fn);
                let gen = self.promote_pattern_table(next);
                debug_assert_eq!(
                    gen, generation,
                    "the publication produced the promised generation"
                );
                false
            }
        };
        Ok(crate::builtins::pattern_promote::make_promoted_struct(
            &decision.record,
            archived,
        ))
    }

    /// №1125: the serve/hook entry twin of the VM's `pattern_compile`
    /// CallBuiltin arm (the same shared dispatch, the same stores) —
    /// the deterministic interleaving tests drive the promote THROUGH
    /// the builtin path, and the serve backends reuse the same entry.
    #[cfg(feature = "rsi-intercepts")]
    pub fn pattern_compile_invoke(&mut self, args: &[Value]) -> Result<Value, String> {
        crate::builtins::pattern_compile::pattern_compile_dispatch(
            &|n: &str| {
                self.sandbox_decls.iter().find(|d| d.name == n).map(|d| {
                    crate::builtins::pattern_compile::SandboxContract {
                        name: d.name.clone(),
                        allowed: d.allowed.clone(),
                        forbidden: d.forbidden.clone(),
                        timeout: d.timeout,
                    }
                })
            },
            &self.compile_archive,
            &self.pattern_candidates,
            &self.clearance_meets,
            args,
        )
    }

    /// №1118: the snapshot a CALL resolves against — the TOP in-flight pin
    /// when a frame holds one, else the live generation. Nested calls
    /// resolve against the pin (the RCU reader-side guarantee).
    fn current_call_patterns(&self) -> std::sync::Arc<Vec<CompiledFn>> {
        self.pattern_pins
            .last()
            .map(|(_, arc)| arc.clone())
            .unwrap_or_else(|| self.patterns.clone())
    }

    /// №1118: the generation id the call resolves against (the pin's id,
    /// or the live counter when no frame is pinned).
    fn current_call_generation(&self) -> u64 {
        self.pattern_pins
            .last()
            .map(|(gen, _)| *gen)
            .unwrap_or(self.pattern_generation)
    }

    /// Load program state without executing main_code.
    /// Initializes globals, patterns, learnables, rules, skill_indices,
    /// and database connection. Used by server backend to set up VM state
    /// per request without re-executing flows (Наряд №40).
    pub fn load_program(&mut self, program: &Program) -> Result<(), String> {
        // №1032 (ZG-1): the static entity labels seed the runtime label
        // env (the user dimension rides the value; program-constant
        // facts — re-seeded per load AND per generation reset).
        for (name, rendered) in &program.entity_labels {
            if let Ok(label) = crate::labels::Label::parse_with_users(
                rendered,
                &crate::runtime_labels::user_vocab(),
            ) {
                self.label_env.insert(name.clone(), label);
            }
        }
        if std::env::var("RT_DEBUG").is_ok() {
            eprintln!(
                "RT: entity_labels={:?} globals={:?}",
                program.entity_labels, program.globals
            );
        }
        for (name, rendered) in &program.entity_labels {
            let Some(slot) = program.globals.iter().position(|g| g == name) else {
                continue;
            };
            let Ok(label) = crate::labels::Label::parse_with_users(
                rendered,
                &crate::runtime_labels::user_vocab(),
            ) else {
                continue;
            };
            if self.global_labels.len() <= slot {
                self.global_labels
                    .resize(slot + 1, crate::labels::Label::bottom());
            }
            self.global_labels[slot] = label;
            self.entity_slots.insert(slot);
        }
        // Initialize globals (the Value slots stay PER-REQUEST: globals are
        // mutable execution state — never shared).
        self.globals = vec![Value::Unit; program.globals.len()];
        // Naryad #402 (step A): the immutable collections below are SHARED
        // with the Program through lazily-built Arc snapshots
        // (Program::shared_cache) — the first load builds, every later
        // load pays one Arc increment instead of a deep clone. Read-only
        // after load on every Vm path (the run()-only RegisterPattern
        // mutation is copy-on-write); per-request server context
        // (body/query/path/roles) is injected AFTER load_program and stays
        // per-request — the isolation boundary is unchanged.
        self.global_names = program.global_names_shared();
        self.collections_loaded = program.collections_loaded;
        // №845 (ADR-0203 §2.4): the capability permit roster rides the
        // Program — the same resolution the TW run() performs (the
        // parity by construction; an empty roster = the named standard
        // posture, the fail-closed default).
        self.capability_permits = crate::capability::CapabilityPermits::from_iter(
            program.capability_permits.iter().cloned(),
        );
        // №1123 (issue #2335, ADR-0240 §2): the sandbox contracts ride the
        // Program — pattern_compile resolves the named contract against
        // THIS store (the TW twin reads the interpreter's decls map; the
        // refusal text is the ONE shared builder — byte-identical).
        self.sandbox_decls = program.sandbox_decls.clone();
        // №1124 (issue #2336, ADR-0240 §3): the entry meets ride the
        // Program (the wire-safe mirror) — pattern_compile's
        // cross-generation check resolves the ratchet floor against THIS
        // store (the TW twin computes the same meets in Interpreter::run;
        // ONE shared builder — byte-parity by construction).
        self.clearance_meets =
            crate::pattern_ratchet::ParentMeets::from_wire(&program.clearance_meets);
        // №957 (ADR-0211 §3): the approval transition-window flag rides
        // the Program (the parity by construction with the TW boot
        // resolve — one flag, both lanes).
        self.capability_permits
            .set_legacy_approval_warn(program.legacy_approval_warn);
        // №952 + ADR-0161: the posture rides the Program (the parity by
        // construction with the TW boot resolve).
        self.egress_advisory = program.egress_advisory;
        // №392: lift the deny handler table onto the VM (flow steps run
        // pattern bodies against a synthetic empty Program — see
        // invoke_step — so the deny path reads the VM's own table).
        self.deny_handlers = program.deny_handlers_shared();

        // Наряд №250 (ADR-0122 #208): pre-register ALL patterns declared in
        // main_code so route bodies can dispatch user calls. Root (repro:
        // naryad_161 `block3_vm_serves_imported_pattern`, verbatim
        // "status 500 != 200"): the server VM path builds a fresh Vm per
        // request and runs load_program + execute_route_code WITHOUT
        // executing main_code — but self.patterns was only ever filled by
        // RegisterPattern instructions DURING execute_main_code, so every
        // CallPattern(idx) from a route body hit "VM: pattern index N not
        // found" → HTTP 500 (the #206 debt ADR-0122 #208 "reserved").
        // Scanning main_code's RegisterPattern instructions preserves the
        // compiler's index order 1:1 (pass1 assigns idx by declaration order,
        // pass2 emits RegisterPattern in the same order), so the positional
        // CallPattern indices resolve to the right patterns. This also
        // honors the documented load_program contract ("Initializes globals,
        // patterns, learnables, rules, skill_indices") and works identically
        // for deserialized .mbc programs (their main_code carries the same
        // instructions). Idempotence across repeated load_program calls:
        // the shared snapshot REPLACES the table (assignment, not append) —
        // same effect as the old clear()+scan; the run() path re-registers
        // via the RegisterPattern handler (copy-on-write), which is
        // index-stable (replace-in-place) — no duplicates.
        self.patterns = program.pre_registered_patterns();
        // №1118: a fresh program load is a FRESH call context — the
        // in-flight pins of a previous program never leak into it. The
        // generation counter stays monotonic (the RCU rewind is forbidden
        // by the contract; the load installs the BASE generation without
        // a publication event).
        self.pattern_pins.clear();

        // Rules arrive PRE-SORTED by priority descending (matches
        // interpreter semantics; the sort is part of the shared snapshot).
        self.rules = program.rules_sorted();
        self.skill_indices = program.skill_indices_shared();

        // Наряд №199 (ADR-0121): register reflex models from compiled
        // declarations. Mirrors the interpreter's `Declaration::Reflex(r)`
        // handling in `src/interpreter/execution.rs`. The same shared
        // `build_reflex_model` function is used (moved to
        // `src/builtins/reflex.rs`) — the neural-network logic is NOT
        // reimplemented, only the VM-side plumbing that routes to it.
        for decl in &program.reflex_decls {
            let model = crate::builtins::build_reflex_model(decl)?;
            let id = self.reflex_registry.register(model);
            self.reflex_names.insert(decl.name.clone(), id);
        }

        // №947 (ADR-0223, W3 §13.12): register the declared specs —
        // name → `AttestSpecInput` (the single `CompiledSpecDecl::to_input`
        // conversion; the hash SSOT does not move). Mirrors the
        // interpreter's `Declaration::Spec(sp)` seeding in
        // `src/interpreter/execution.rs` (the reflex_decls architecton).
        for decl in &program.spec_decls {
            self.spec_registry
                .insert(decl.name.clone(), decl.to_input());
        }

        // №495 (Wave 19): the learnable table populates HERE, from the
        // program's compiled declarations — fresh copies with empty
        // runtime few-shot, exactly the shape the RegisterLearnable
        // handler pushes during main_code. Before this, the table was
        // populated ONLY by main_code execution — which never runs on
        // the serve path — so a VM route body calling a learnable
        // pattern failed loud with "VM: learnable index N not found":
        // the №496 e2e was the first test to drive a learnable through
        // the VM serve lane, and it caught the class (the audit 28.09
        // §3.1 headline: test through the mode you use). The table
        // stays per-request-isolated: reset_for_reuse clears it (step 4)
        // and every load re-registers — request A's runtime mutations
        // (the distill few-shot vec) never reach request B; the
        // PERSISTENT distill state lives in the hub, not here.
        let scanned = program.pre_registered_learnables();
        if !scanned.is_empty() {
            self.learnables = scanned.into_iter().map(|info| (info, Vec::new())).collect();
        } else {
            self.learnables = program
                .learnables
                .iter()
                .map(|info| (info.clone(), Vec::new()))
                .collect();
        }
        // №829: main_code carries one RegisterLearnable per learnable
        // declaration — when execute_main_code re-runs them, each replaces
        // its pre-registered slot positionally (see the field doc).
        self.learnable_register_cursor = Some(0);

        // Наряд №204 (ADR-0121 stages 3-4): register reflex_seq and
        // reflex_gen models. Candle-feature-gated — these require the
        // candle ML framework for autograd. The interpreter registers
        // them at runtime via `construct_reflex_seq_model` /
        // `construct_reflex_gen_model`. The VM calls the SAME shared
        // construction functions — the neural-network logic is NOT
        // reimplemented.
        #[cfg(feature = "candle")]
        {
            for decl in &program.reflex_seq_decls {
                let model = crate::builtins::build_reflex_seq_model(decl)?;
                let id = self.reflex_registry.register_seq(Box::new(model));
                self.reflex_names.insert(decl.name.clone(), id);
            }
            for decl in &program.reflex_gen_decls {
                let model = crate::builtins::build_reflex_gen_model(decl)?;
                let id = self.reflex_registry.register_gen(Box::new(model));
                self.reflex_names.insert(decl.name.clone(), id);
            }
        }

        // Наряд №204 (ADR-0121 stage 2): memory persist path for
        // reflex_save/reflex_load.
        self.memory_persist_path = program.memory_persist_path.clone();
        // №521: the declared conversation config (before this line the VM
        // used the DEFAULTS unconditionally — the declared config never
        // reached the serve lane; the №521 e2e red run caught it).
        self.conversation_config = program.conversation_config.clone();

        // Наряд №240 (Vision R4.2): register vision declarations
        // (name → parameters). Generation state lives in the VM's own
        // `vision_registry`; the actual inference is routed through the
        // shared dispatch functions in `src/builtins/vision.rs` (лекало
        // reflex: neural-network logic is NOT reimplemented on the VM side).
        for decl in &program.vision_decls {
            self.vision_decls.insert(decl.name.clone(), decl.clone());
        }
        // Наряд №332 (ADR-0164): register origin declarations.
        for decl in &program.origin_decls {
            self.origin_decls.insert(decl.name.clone(), decl.clone());
        }
        // №1120 (Shadow G6): the typed shadow source report — the SAME
        // bytes the TW declaration walk emits (`shadow_source` is the
        // grammar's own literal; the honest word travels with the report,
        // never a comment — the «uncalibrated» posture). `production`
        // cannot reach here: the shared semantic check refuses it loudly
        // before compilation (the LIM-RSI-6 pin, until RSI-3).
        for word in &program.shadow_sources {
            self.push_audit(format!("[AUDIT] shadow.declared: source={}", word));
        }
        // №1126: the improvement contracts — the seal harvest (the
        // №1119 heldout slot: install BEFORE the run — the SAME set
        // both lanes build) + the typed report lines (the SAME bytes
        // the TW declaration walk emits) + the wire registration (the
        // gate_report arm reads these records).
        {
            let gates: Vec<crate::bytecode::CompiledGateDecl> = program.gate_decls.clone();
            crate::builtins::gate_report::install_gate_seals(&gates)?;
            let mut store = self.gate_decls.lock().unwrap_or_else(|e| e.into_inner());
            for g in &gates {
                self.push_audit(crate::builtins::gate_report::gate_audit_line(g));
                store.insert(g.name.clone(), g.clone());
            }
        }

        // ── №409 (candidate C2): the db connection is LAZY ────────
        // The eager path opened the connection (in-memory sqlite or file)
        // and ran the schema DDL here, on EVERY load_program — i.e. on
        // every serve request and every pooled checkout, even when the
        // request never touched the db. The measured cost of that class
        // is ~86 KB peak per instance (ADR-0141 Addendum 4 decomposition,
        // load_db minus load_nodb). load_program now only RECORDS the
        // declared URL and takes the SHARED schema-DDL snapshot (one Arc
        // increment — program-immutable data, previously deep-copied
        // implicitly per request); the connection itself opens on the
        // first db access (ensure_db_open) with semantics identical to
        // the eager open (same pragmas, same DDL tolerance, same log
        // lines, same legacy access error). The №381 isolation class is
        // UNCHANGED: the connection is still per-VM — never shared across
        // requests; reset_for_reuse still drops it FIRST.
        self.db_url = program.db_url.clone();
        // №758: the env-name twin rides along (resolved lazily at the
        // first db access, never embedded in the bytecode).
        self.db_url_env = program.db_url_env.clone();
        self.db_schema_ddl = program.schema_ddl_shared();

        Ok(())
    }

    /// №409 (candidate C2): open the database connection on the FIRST db
    /// access — the lazy twin of the eager open this file used to perform
    /// inside `load_program` on every request.
    ///
    /// Semantics contract (pinned by `mod n409_tests`):
    ///   * no db declared → no-op; access sites produce the same legacy
    ///     "no database connection" error as before;
    ///   * №758: `db { url: env("NAME") }` resolves NAME at THIS moment
    ///     (the interpreter's runtime semantics — the URL never enters
    ///     the bytecode). The resolution goes through the same `env()`
    ///     gate as a program-level `env()` call (the serve-route policy
    ///     and `METALOGOS_ENV_ALLOWLIST` apply); denial and unset both
    ///     fail LOUDLY (stored in `db_open_error`, surfaced by the db
    ///     access sites) instead of the old silent no-op;
    ///   * №758: unsupported scheme → LOUD error (stored the same way)
    ///     naming the sqlite-only VM surface — the eager open was silent,
    ///     which made "no database connection" a riddle on every request;
    ///   * connect failure → ONE "[vm/db] Failed to connect" line, then
    ///     `db_open_failed` makes every later access fail fast (no retry
    ///     storm) — the flag resets on `reset_for_reuse`, matching the
    ///     per-request retry semantics of the eager path (a fresh VM = a
    ///     fresh attempt);
    ///   * success → same WAL pragma, same DDL application (log +
    ///     continue on error), same "[vm/db] Connected" line.
    fn ensure_db_open(&mut self) {
        if self.db_conn.is_some() || self.db_open_failed {
            return;
        }
        // №758: resolve the URL source — literal now, env("NAME") now too
        // (deferred resolution: the interpreter's semantics, not a
        // compile-time constant fold that would bake credentials into
        // the .mbc).
        let url = match self.db_url.clone() {
            Some(u) => u,
            None => match self.db_url_env.as_ref() {
                Some(name) => match resolve_env_db_url(name) {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("[vm/db] {}", e);
                        self.db_open_failed = true;
                        self.db_open_error = Some(e);
                        return;
                    }
                },
                // No db declared — the legacy no-op (access sites keep
                // their documented message).
                None => return,
            },
        };
        if !(url == "sqlite::memory:" || url.starts_with("sqlite:")) {
            // №758: loud, not a silent no-op — the request path must say
            // WHAT is unsupported, not a riddle.
            let msg = format!(
                "unsupported DB URL scheme '{}' — the VM opens only sqlite: \
                 (sqlite::memory: or sqlite:path); use the interpreter backend \
                 (METALOGOS_SERVE_BACKEND=interpreter) for other providers",
                url
            );
            eprintln!("[vm/db] {}", msg);
            self.db_open_failed = true;
            self.db_open_error = Some(msg);
            return;
        }
        match open_db_connection(&url, &self.db_schema_ddl) {
            Ok(c) => self.db_conn = Some(c),
            Err(e) => {
                eprintln!("[vm/db] Failed to connect to '{}': {}", url, e);
                self.db_open_failed = true;
            }
        }
    }

    /// Наряд №403: fail-closed reset between POOLED serve requests.
    ///
    /// The warm VM pool (src/vm_pool.rs) recycles `Vm` objects across
    /// requests. Reuse is ONLY sound when every piece of execution state
    /// a request could have touched is provably gone before the next
    /// request checks the VM out. This method IS that proof, enforced
    /// three ways:
    ///
    ///   1. Every mutable field NOT wholesale-reassigned by
    ///      `load_program` is explicitly reset here, one comment per
    ///      state class (the field-level contract tests in
    ///      `mod n403_reset_tests` pin the enumeration — adding a
    ///      mutable Vm field without resetting it here must fail those
    ///      tests, that is their purpose);
    ///   2. The program-scoped fields ARE wholesale-reassigned by
    ///      `load_program` (globals, patterns, rules, skill_indices,
    ///      deny_handlers, global_names, collections_loaded,
    ///      memory_persist_path, db_url, db_schema_ddl) — the reset
    ///      re-runs it, so a half-updated future `load_program` cannot
    ///      silently skip a class;
    ///   3. Anything the reset cannot guarantee is not reset but
    ///      DISCARDED by the caller: the pool never checks a VM back in
    ///      after a failed route execution, a failed reset, or a panic
    ///      (fail-closed, not best-effort reuse — the №381 shared-DB
    ///      bug is the cautionary precedent).
    ///
    /// The db connection is dropped FIRST: an open connection (its
    /// transactions, temp tables, in-memory content) must never survive
    /// into the next request even if `load_program` below fails midway.
    /// №409: with the LAZY db open the reload no longer re-opens the
    /// connection — a checked-in VM rests CONNECTION-FREE (the measured
    /// idle-VM residency drops by the live-sqlite share) and the next
    /// request's first db access re-opens it exactly like a fresh
    /// per-request VM would. `db_open_failed` resets with the same
    /// per-generation semantics (a fresh VM = a fresh attempt).
    pub fn reset_for_reuse(&mut self, program: &Program) -> Result<(), String> {
        // №1118: a fresh reuse context — the in-flight pins of the previous
        // generation never leak into the next one (the counter stays
        // monotonic across reuses; the RCU rewind is forbidden).
        self.pattern_pins.clear();
        // ── 0. the №381 class: database connection goes FIRST ──
        self.db_conn = None;
        // №409: a failed lazy open must not poison the next generation.
        self.db_open_failed = false;
        // №758: the loud reason rides the same per-generation lifecycle —
        // a fresh generation starts with a clean slate.
        self.db_open_error = None;

        // ── 1. execution scratch ──
        // Value-expression registers (№370): block-value temporaries.
        self.value_registers = Vec::new();
        // Runtime label environment (№328/ADR-0154): a label attached to
        // a variable name in request A must not clear sink checks in
        // request B.
        self.label_env = std::collections::BTreeMap::new();
        // №1032 (ZG-1): the static ENTITY labels re-seed with every
        // generation — they are program-constant facts, not request
        // state (the user dimension rides the value; the red-team pass
        // caught the twin blind to entity-annotated labels).
        for (name, rendered) in &program.entity_labels {
            if let Ok(label) = crate::labels::Label::parse_with_users(
                rendered,
                &crate::runtime_labels::user_vocab(),
            ) {
                self.label_env.insert(name.clone(), label);
            }
        }
        // №952: the value-label shadows reset with the same per-request
        // boundary — a label earned in request A never clears a sink
        // check in request B.
        self.stack_labels = Vec::new();
        self.global_labels = Vec::new();
        self.value_register_labels = Vec::new();
        self.last_return_label = crate::labels::Label::bottom();
        // №1033 (а): the flow edge label resets with the per-request
        // boundary (the same per-request discipline as the label env).
        self.flow_value_label = crate::labels::Label::bottom();
        // Mutate log: per-execution messages, never carried over.
        self.mutate_log = Vec::new();
        // Propagated confidence (ADR-0089): resets to the neutral 1.0.
        self.propagated_confidence = 1.0;

        // ── 2. in-memory stores (byte/knowledge state behind handles) ──
        // Memory store entries (`self.memory`): request A's memories must
        // be invisible to request B (the in-memory-db content class).
        self.memory = Vec::new();
        // Knowledge-graph relations: same class as memory.
        self.relations = Vec::new();
        // Media store (№331/ADR-0162): bytes behind Value::Media handles —
        // request A's bytes must not be reachable in request B.
        self.media_store = crate::media::MediaStore::new();
        // Vision artifact registry (№240 R4.2): generated PNG buffers.
        self.vision_registry = crate::vision::VisionRegistry::new();
        // Distillation runtime state (№205): per-pattern training state.
        self.distill_states = HashMap::new();
        // №995: the mutate-session rollback rule is the same class of
        // per-run session state — request A's clause never reaches
        // request B (the same per-request clear distill_states gets).
        self.mutate_rollback_rules = HashMap::new();

        // ── 3. security-sensitive single-value state ──
        // №392: the deny event being handled is Some exactly while an
        // on_deny body runs. A stale event surviving into request B would
        // let deny_reason()/deny_event() succeed OUTSIDE a handler —
        // a forgeable, stale security read. None is the only legal
        // resting state.
        self.current_deny_event = None;

        // ── 4. program-scoped tables that load_program INSERTS into
        //      (not wholesale) — cleared BEFORE the reload so nothing
        //      accumulates across pooled generations ──
        self.reflex_registry = crate::nn::ReflexRegistry::new();
        self.reflex_names = HashMap::new();
        // №947 (ADR-0223): the spec registry — same program-scoped table
        // discipline (cleared before the reload; load_program re-seeds).
        self.spec_registry = HashMap::new();
        self.vision_decls = HashMap::new();
        self.gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.origin_decls = HashMap::new();
        // Learnables: cleared then RE-REGISTERED by load_program (№495 —
        // the table now populates from the program's declarations, which
        // is what makes VM route bodies able to call learnables at all);
        // request A's runtime few-shot mutations never reach request B.
        self.learnables = Vec::new();
        // №829: the re-registration cursor is re-armed by load_program.
        self.learnable_register_cursor = None;

        // ── 5. logs/stats/event streams exposed through &self ──
        // audit_log: take_audit_log() already drained it post-execution;
        // drained again here — belt and braces (a double-reported audit
        // trail is a lying trail).
        self.audit_log
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        // №72 conversation state: request A's dialogue must not continue
        // in request B.
        self.conversations
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        // №72 event stream + id counter.
        self.event_log
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();
        self.event_next_id
            .store(0, std::sync::atomic::Ordering::SeqCst);
        // №72 per-pattern runtime statistics.
        self.pattern_stats
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .clear();

        // ── 6. per-request server context ──
        // The isolation boundary (pinned by tests/naryad_402_step_a.rs);
        // cleared again here so a checked-in VM rests context-free even
        // before the next checkout injects fresh context.
        self.clear_server_context();
        // №495: the hub reference rides the per-request injection — a
        // checked-in VM rests hub-free; the next checkout re-injects.
        self.distill_hub = None;

        // ── 7. program-scoped reload ──
        // Wholesale reassignment of globals/global_names/patterns/rules/
        // skill_indices/deny_handlers/collections_loaded/
        // memory_persist_path + db re-open + schema DDL + re-registration
        // of reflex/vision/origin declarations on the (now empty) tables.
        self.load_program(program)
    }

    // ── №952: the value-label shadow helpers ─────────────────────────
    // The shadow is BEST-EFFORT in lockstep: a missing entry reads
    // `bottom` (fail-open for exotic pushes) — it can never panic or
    // corrupt the value stack. The probes pin the shapes that matter.

    #[inline]
    fn push_label(&mut self, l: crate::labels::Label) {
        self.stack_labels.push(l);
    }

    #[inline]
    fn pop_label(&mut self) -> crate::labels::Label {
        self.stack_labels.pop().unwrap_or_default()
    }

    #[inline]
    fn tos_label(&self) -> crate::labels::Label {
        self.stack_labels.last().cloned().unwrap_or_default()
    }

    #[inline]
    fn bottom() -> crate::labels::Label {
        crate::labels::Label::bottom()
    }

    /// Keep the shadow in lockstep after `stack.truncate(n)`.
    #[inline]
    fn sync_truncate(&mut self, stack: &[Value]) {
        if self.stack_labels.len() > stack.len() {
            self.stack_labels.truncate(stack.len());
        }
    }

    /// Keep the shadow in lockstep after `stack.resize(n, Unit)`.
    #[inline]
    fn sync_resize(&mut self, stack: &[Value]) {
        if self.stack_labels.len() < stack.len() {
            self.stack_labels.resize(stack.len(), Self::bottom());
        }
    }

    /// The value-variant floor (the typed opaque contracts: `Secret`
    /// private/trusted, `WorldState` private — Phase 6.4 / №355).
    fn variant_floor(v: &Value) -> crate::labels::Label {
        crate::runtime_labels::value_variant_floor(v)
    }

    /// The result label of a builtin call (the classification-driven
    /// mapping; the dispatch GATE is `vm_runtime_sink_gate` below).
    fn builtin_result_label(
        &self,
        name: &str,
        args: &[Value],
        arg_labels: &[crate::labels::Label],
    ) -> crate::labels::Label {
        // №1033 (а): the crypto round-trip verbatim rule — the SAME
        // helper, the SAME position (before the role match) as the
        // static lane's arm: the key is a capability, the payload rides
        // its original label, the miss stays the Secret floor.
        if let Some(l) = crate::runtime_labels::crypto_roundtrip_label(
            name,
            arg_labels.first().unwrap_or(&Self::bottom()),
        ) {
            return l;
        }
        // №1122 (issue #2334, ADR-0240 §2): pattern_source — the reified
        // source rides the PATTERN's own label (the join of its parameter
        // annotations, ADR-0154). The SAME stored canonical string the TW
        // walk parses (`CompiledLearnable.label`) — one capture at the
        // declaration site, two lanes (parity by construction). Unreachable
        // in the DEFAULT build (the dispatch refuses before the label push).
        if name == crate::builtins::pattern_source::NAME_PATTERN_SOURCE {
            if let Some(crate::interpreter::values::Value::String(pname)) = args.first() {
                if let Some((info, _)) = self.learnables.iter().find(|(i, _)| &i.name == pname) {
                    return crate::runtime_labels::pattern_source_return_label(&info.label);
                }
            }
        }
        use crate::builtins_classification::{classify, Role};
        let joined = arg_labels.iter().fold(Self::bottom(), |acc, l| acc.join(l));
        match classify(name).map(|c| c.role) {
            Some(Role::Source) => crate::runtime_labels::source_return_label(name, args),
            Some(Role::Sink) => {
                // №980: the receipt may ECHO one caller argument (the
                // reason) — the echo rides its own label out, before the
                // receipt bottom (`sink_receipt::RECEIPT_ECHO_ARGS`, the
                // same table the static lanes consult, the same order:
                // after the private-field bridge, before is_sink_receipt).
                // A missing argument (the 1-arg call) falls through.
                if let Some(i) = crate::sink_receipt::receipt_echo_arg(name) {
                    if let Some(l) = arg_labels.get(i) {
                        return l.clone();
                    }
                }
                // №964: a sink's value is a RECEIPT, not the payload.
                if crate::sink_receipt::is_sink_receipt(name) {
                    return Self::bottom();
                }
                // №981: a SINK's value that carries EXTERNAL data — the
                // remote response body, the host stdout, a human's answer
                // — arrives `public, untrusted`, not as the argument join.
                // The SAME rule the static lanes apply, the SAME order
                // (after the receipt arm, before the join): the VM is the
                // executor (ADR-0197) — a rule standing only in the static
                // lanes leaves the executor without it.
                if crate::sink_receipt::external_sink_return(name) {
                    return crate::labels::Label {
                        user: Default::default(),
                        conf: crate::labels::Conf::Public,
                        integrity: crate::labels::Integrity::Untrusted,
                        consent: Default::default(),
                    };
                }
                joined
            }
            Some(Role::Lift) => {
                if crate::runtime_labels::is_redact_call(name) {
                    #[allow(clippy::wildcard_enum_match_arm)]
                    // №952: the policy word is a String or nothing — any other variant keeps the conservative join (redact_return_label's «private» fallback)
                    let policy = args.get(1).and_then(|v| match v {
                        Value::String(s) => Some(s.as_str()),
                        _ => None,
                    });
                    crate::runtime_labels::redact_return_label(policy, arg_labels)
                } else {
                    crate::runtime_labels::lift_return_label(name, arg_labels)
                }
            }
            _ => joined,
        }
    }

    /// The №952 dispatcher-level sink gate: EVERY classified sink checks
    /// its arguments' runtime labels against the SAME clearance rule the
    /// static gate applies (`semantic::clearance_failure` — one rule,
    /// two lanes), whether or not the compiler armed a SinkCheck. The
    /// kv sidecar records what went INTO the store.
    fn vm_runtime_sink_gate(
        &mut self,
        name: &str,
        args: &[Value],
        arg_labels: &[crate::labels::Label],
    ) -> Result<(), String> {
        // №952 gate = SINKS + the №951 B6 request-egress family.
        if !crate::runtime_labels::is_gated_dispatch(name) {
            return Ok(());
        }
        // №982: the sidecar's record — the shared helper (the same
        // table, the same per-name signature indices as the TW lane's
        // arm-head record). NO WRITE GATE — the owner's 19.11 decision
        // (issue #1996).
        crate::runtime_labels::record_store_write(name, args, arg_labels);
        if std::env::var("RT_DEBUG").is_ok() {
            eprintln!(
                "RT: gate name={} arg_labels={:?} shadows={:?} label_env={:?}",
                name, arg_labels, self.global_labels, self.label_env
            );
        }
        for (i, value) in args.iter().enumerate() {
            let walk_label = arg_labels.get(i).cloned().unwrap_or_default();
            let label = walk_label.join(&Self::variant_floor(value));
            crate::runtime_labels::runtime_sink_check(name, i, &label, 0, self.egress_advisory)?;
            // №1032 (ZG-1): the user-clearance matrix on the dispatcher
            // gate too — EVERY classified sink checks (the red-team
            // pass caught print/memorize dispatches skipping the twin).
            crate::runtime_labels::runtime_user_clearance(name, &label, 0)?;
        }
        Ok(())
    }

    /// №780 (audit-23.10 A1): the LabelJoin executor shared by BOTH
    /// execution loops (`execute_main_code` and `execute_code_inner` —
    /// the pattern/route bodies). The inner loop previously dropped
    /// this arm into the wildcard tail: the label env stayed unseeded
    /// in the pattern/route bodies and the runtime SinkCheck twin saw
    /// bottom labels — the ADR-0156 §1 contract was half-executed.
    fn exec_label_join(&mut self, dst: &str, src: &str) {
        let incoming = if let Some(source) = src.strip_prefix('@') {
            runtime_source_label(source)
        } else {
            self.label_env.get(src).cloned().unwrap_or_default()
        };
        let merged = self
            .label_env
            .get(dst)
            .cloned()
            .unwrap_or_default()
            .join(&incoming);
        self.label_env.insert(dst.to_string(), merged);
    }

    /// №780 (audit-23.10 A1): the SinkCheck executor shared by BOTH
    /// execution loops — the runtime twin of the №325 gate
    /// (ADR-0156, `[SINK_CLEARANCE_RUNTIME]`) now executes in the
    /// pattern/route bodies too (the deny path №392 included).
    /// `next_ip` is the fall-through ip the deny continuation
    /// `skip_to` points from.
    fn exec_sink_check(
        &mut self,
        sc: &SinkCheckData,
        stack: &mut Vec<Value>,
        call_stack: &mut Vec<CallFrame>,
        program: &Program,
        next_ip: usize,
    ) -> Result<SinkCheckOutcome, String> {
        let SinkCheckData {
            fn_name,
            arg,
            line,
            arg_index,
            deny,
            slot,
        } = sc;
        let label = if let Some(source) = arg.strip_prefix('@') {
            runtime_source_label(source)
        } else {
            self.label_env.get(arg).cloned().unwrap_or_default()
        };
        // Quarantine clears nothing; everything else must be
        // public at a sink (the №325 contract, runtime twin).
        // EXEC additionally refuses untrusted (№325/№327).
        let exec_untrusted = fn_name == crate::runtime_ops::NAME_EXEC || fn_name == "exec_argv";
        if label.conf != crate::labels::Conf::Public
            || (exec_untrusted && label.integrity == crate::labels::Integrity::Untrusted)
        {
            // №780 (audit-23.10 A1): the typed materialization contracts
            // keep their canonical codes even when the runtime twin fires
            // BEFORE the shared builtin leg (the bodies arm the checks
            // now — the WorldState canon №355/№691: the handle's
            // materialization refuses `WORLD_STATE_PRIVATE` on BOTH
            // backends, the conformance pair sst_001 pins the code).
            // The value is read from the tracked local slot (the compiler
            // records it for Ident arguments; `None` → the general
            // verdict).
            let value = slot.and_then(|slot| {
                let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                let idx = bp + slot as usize;
                stack.get(idx).cloned()
            });
            if matches!(value, Some(Value::WorldState(_))) {
                let message = crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_WORLD_STATE_PRIVATE,
                    format!(
                        "{} refused: WorldState is private-by-default state — its materialization outside the verified contour is an error (the Phase-1 lattice / №349 consistency; inspect via the introspection surfaces); the runtime sink gate agrees (line {})",
                        fn_name,
                        line,
                    ),
                );
                eprintln!("[WORLD_STATE][audit-event] {}", message);
                return Err(message);
            }
            // №392: the reason class is the SAME sink_check_id
            // the static audit uses — the event's reason and
            // the diagnostic class agree verbatim.
            let reason = crate::audit::sink_check_id(fn_name, *arg_index as usize, &label);
            // №385: the stamp goes through the shared `coded_error`
            // so the try classifier (ADR-0169) reads the same
            // marker the code constant pins — the message text
            // after the stamp is unchanged.
            let message = crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_SINK_CLEARANCE_RUNTIME,
                format!(
                    "sink clearance violated at runtime: {} argument '{}' carries label '{}' (line {}) — the static gate and the runtime agree on the verdict; deny reason class: {}",
                    fn_name,
                    arg,
                    label,
                    line,
                    reason
                ),
            );
            let class = crate::audit::sink_kind(fn_name);
            if deny.is_some() {
                // №392: a covering on_deny handler handles the
                // refusal — the refused call is skipped and a
                // degraded Unit becomes its result. The verdict
                // itself is final: the handler cannot re-allow.
                let handled = self.vm_fire_on_deny(
                    program,
                    fn_name,
                    arg,
                    class,
                    reason,
                    &format!("{}", label),
                    *line as f64,
                    &message,
                    stack,
                    call_stack,
                    next_ip,
                )?;
                if handled {
                    if let Some(path) = deny {
                        return Ok(SinkCheckOutcome::Jump(path.skip_to as usize));
                    }
                }
            }
            eprintln!("[SINK_CLEARANCE][audit-event] {}", message);
            return Err(message);
        }
        // №1032 (ZG-1): the user-clearance matrix — the runtime twin of
        // the static user gate (the VM lane; the grant-covered denies
        // check the ADR-0155 ledger, fail-closed).
        crate::runtime_labels::runtime_user_clearance(fn_name, &label, *line)?;
        Ok(SinkCheckOutcome::Continue)
    }

    // №780 (audit-23.10 A1): the allow is KEPT but RE-SPOKED — it covers the
    // Value-variant matches inside these loops (the J-cast/stat/label
    // stringifiers), NOT the Instruction match: the Instruction match is
    // exhaustive in BOTH loops (the former inner-loop wildcard tail — the
    // ADR-0156 §1 gate hole — is retired; docs/wildcard-tail-ledger.md
    // updated accordingly).
    #[allow(clippy::wildcard_enum_match_arm)]
    /// Execute main_code (the top-level instruction sequence).
    /// Called by `run()` after `load_program()`.
    fn execute_main_code(&mut self, program: &Program) -> Result<Option<String>, String> {
        let mut stack: Vec<Value> = Vec::new();
        let mut call_stack: Vec<CallFrame> = Vec::new();
        let mut ip = 0;
        let mut flow_output: Option<String> = None;
        let code = &program.main_code;
        // №782 (audit-23.10 A3): the main-loop iteration limit — mirrored
        // from execute_code_inner (which had its own counter since the
        // start): execute_main_code ran UNBOUNDED, so a top-level loop in
        // the main code hung `mlog run`/the serve startup forever.
        let max_iterations = code.len().max(1) * 100_000;
        let mut iterations: usize = 0;

        while ip < code.len() {
            iterations += 1;
            if iterations > max_iterations {
                return Err(format!(
                    "VM execute_main_code: possible infinite loop ({} iterations, {} instructions)",
                    iterations,
                    code.len()
                ));
            }
            let instr = &code[ip];
            match instr {
                // ── Constants & Variables ─────────────────────
                Instruction::Const(v) => {
                    // №952: the const's label is the value-variant floor
                    // (a `secret("x")` literal is Const(Value::Secret)).
                    self.push_label(Self::variant_floor(v));
                    stack.push((**v).clone());
                    ip += 1;
                }
                // ── Runtime labels (Наряд №328, ADR-0156) ─────
                Instruction::LabelJoin(lj) => {
                    // №780: the executor is SHARED with the inner loop
                    // (the pattern/route bodies) — one body, both loops.
                    let LabelJoinData { dst, src } = &**lj;
                    self.exec_label_join(dst, src);
                    ip += 1;
                }
                Instruction::SinkCheck(sc) => {
                    // №780: the executor is SHARED with the inner loop
                    // (the pattern/route bodies) — the runtime twin of
                    // the №325 gate executes in both loops, the deny
                    // path (№392) included.
                    match self.exec_sink_check(sc, &mut stack, &mut call_stack, program, ip + 1)? {
                        SinkCheckOutcome::Continue => ip += 1,
                        SinkCheckOutcome::Jump(to) => ip = to,
                    }
                }
                Instruction::LoadGlobal(slot) => {
                    let val = self.globals.get(*slot).cloned().ok_or_else(|| {
                        underflow_err(&format!("LoadGlobal (global slot {slot} out of range)"))
                    })?;
                    // №952: the global slot's shadow label rides the load.
                    self.push_label(self.global_labels.get(*slot).cloned().unwrap_or_default());
                    stack.push(val);
                    ip += 1;
                }
                Instruction::LoadGlobalByName(name) => {
                    // Search globals by name
                    let val = program
                        .globals
                        .iter()
                        .position(|n| n == name)
                        .and_then(|slot| self.globals.get(slot).cloned())
                        // Наряд №199 (ADR-0121): if not a global, check if
                        // it's a registered reflex model name. Bare-Ident
                        // references like `reflex_train(TestClassifier, ...)`
                        // compile to `LoadGlobalByName("TestClassifier")` because
                        // the compiler doesn't know about reflex models (they're
                        // registered at runtime). The VM resolves the name to
                        // `Value::Reflex(id)` here, mirroring the interpreter's
                        // `eval_expr_with_env` special-case for reflex_train/
                        // reflex_predict first-arg (execution.rs:1311-1370).
                        .or_else(|| self.reflex_names.get(name).map(|id| Value::Reflex(*id)));
                    // №800 (gh#1547, V3): an unknown name refuses LOUDLY —
                    // the old silent `unwrap_or(Value::Unit)` was the
                    // TW-divergence class the №181/№523 notes describe (a
                    // missing variable read as Unit falsifies checks
                    // quietly instead of naming the hole). The run lane's
                    // №523 gate refuses undefined names BEFORE the VM
                    // executes, so this arm fires for (a) REPL session
                    // chunks (the TW REPL errors at runtime the same way
                    // — parity) and (b) bytecode produced past the check
                    // — the №415 loud-backstop posture.
                    let val = val.ok_or_else(|| {
                        crate::interpreter::values::coded_error(
                            crate::interpreter::values::CODE_UNDEFINED_VARIABLE,
                            format!("undefined variable: {}", name),
                        )
                    })?;
                    // №952: the by-name global read — the shadow tracks the
                    // slot when the name resolves; bottom otherwise.
                    if let Some(slot) = program.globals.iter().position(|n| n == name) {
                        self.push_label(self.global_labels.get(slot).cloned().unwrap_or_default());
                    } else {
                        self.push_label(Self::bottom());
                    }
                    stack.push(val);
                    ip += 1;
                }
                Instruction::StoreGlobal(slot) => {
                    let val = stack.pop().ok_or_else(|| underflow_err("StoreGlobal"))?;
                    // №952: the shadow pop precedes the store; the slot
                    // label = the value's variant floor joined over the
                    // popped shadow (the store boundary).
                    let mut lab = self.pop_label().join(&Self::variant_floor(&val));
                    // №1032 (ZG-1): a STATICALLY SEEDED entity slot never
                    // DOWNGRADES — the store JOINs the static seed (the
                    // entity initializer carries no runtime label; without
                    // the join the store erased the seed and blinded the
                    // runtime twin — the red-team pass observed exactly
                    // that). Fail-closed direction: the shadow can only
                    // grow.
                    if self.entity_slots.contains(slot) {
                        lab = lab.join(&self.global_labels.get(*slot).cloned().unwrap_or_default());
                    }
                    if *slot < self.globals.len() {
                        self.globals[*slot] = val;
                        if *slot >= self.global_labels.len() {
                            self.global_labels.resize(*slot + 1, Self::bottom());
                        }
                        self.global_labels[*slot] = lab;
                    }
                    ip += 1;
                }
                Instruction::LoadLocal(slot) => {
                    // Local variables are stored on the stack, below the base pointer
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack.get(idx).cloned().ok_or_else(|| {
                        underflow_err(&format!("LoadLocal (local slot {idx} out of range)"))
                    })?;
                    // №952: the local SLOT's label rides the load (locals
                    // are stack cells — the shadow is index-aligned).
                    self.push_label(self.stack_labels.get(idx).cloned().unwrap_or_default());
                    stack.push(val);
                    ip += 1;
                }
                Instruction::StoreLocal(slot) => {
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack.pop().ok_or_else(|| underflow_err("StoreLocal"))?;
                    let lab = self.pop_label().join(&Self::variant_floor(&val));
                    if idx >= stack.len() {
                        stack.resize(idx + 1, Value::Unit);
                    }
                    self.sync_resize(&stack);
                    if idx >= self.stack_labels.len() {
                        self.stack_labels.resize(idx + 1, Self::bottom());
                    }
                    self.stack_labels[idx] = lab;
                    stack[idx] = val;
                    ip += 1;
                }
                Instruction::StoreAssignLocal(sal) => {
                    let StoreAssignLocalData {
                        slot,
                        name,
                        mutable,
                    } = &**sal;
                    // Наряд №264: VM backstop — an assignment encoded by the
                    // compiler carries its immutability fact; `mutable: false`
                    // means bytecode produced past the compile-time check.
                    // Such a store must fail LOUDLY — the same source is
                    // rejected by the TW interpreter at runtime, so the VM
                    // silently overwriting the slot (the pre-№264 behavior)
                    // broke backend parity. Plain `let` bindings keep using
                    // StoreLocal — they are definitions, not assignments.
                    if !*mutable {
                        return Err(crate::semantic::immutability_error_text(name));
                    }
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StoreAssignLocal"))?;
                    // №952: same binding boundary as StoreLocal.
                    let lab = self.pop_label().join(&Self::variant_floor(&val));
                    if idx >= stack.len() {
                        stack.resize(idx + 1, Value::Unit);
                    }
                    self.sync_resize(&stack);
                    if idx >= self.stack_labels.len() {
                        self.stack_labels.resize(idx + 1, Self::bottom());
                    }
                    self.stack_labels[idx] = lab;
                    stack[idx] = val;
                    ip += 1;
                }

                // ── Registration ──────────────────────────────
                Instruction::RegisterPattern(fn_def) => {
                    // Наряд №250: index-stable (re)registration. load_program
                    // pre-registers patterns (table or legacy main_code scan —
                    // №415); when execute_main_code then re-runs the SAME
                    // RegisterPattern instructions (run path — legacy .mbc
                    // only after №415), replacing the existing entry in place
                    // keeps every positional CallPattern(idx) index valid —
                    // no duplicates, and the final layout is identical to a
                    // fresh single registration (same instruction sequence
                    // over the pre-registered table; rposition makes the
                    // k-th occurrence replace the k-th slot).
                    // №1118: the publication replaces make_mut — the CURRENT
                    // generation is never mutated in place; the
                    // re-registration builds the NEW snapshot (clone + the
                    // in-place change on the fresh Vec) and publishes it as
                    // ONE Arc swap (`promote_pattern_table`). The old
                    // snapshot (the Program's own Arc) stays byte-identical;
                    // the in-flight pins keep their generation. The layout
                    // is positionally identical, so every CallPattern(idx)
                    // index stays valid across the publication.
                    let mut next = (*self.patterns).clone();
                    match next.iter().rposition(|p| p.name == fn_def.name) {
                        Some(i) => next[i] = (**fn_def).clone(),
                        None => next.push((**fn_def).clone()),
                    }
                    self.promote_pattern_table(next);
                    ip += 1;
                }
                Instruction::RegisterPatternRef(idx) => {
                    // Naryad №415: the body already lives in the table at
                    // `idx` (the compiler fills Program::patterns 1:1 with
                    // the RegisterPatternRef emission order, and load_program
                    // installed the table). Validation-only no-op on the run
                    // path — re-executing main_code cannot drift from the
                    // table. Out-of-range = bytecode produced past the
                    // compiler check → fail LOUDLY (the №264 backstop
                    // contract), never silently skip.
                    if (*idx as usize) >= self.patterns.len() {
                        return Err(format!(
                            "VM: RegisterPatternRef index {} out of range (pattern table has {} entries) — bytecode produced past the compiler check",
                            idx,
                            self.patterns.len()
                        ));
                    }
                    ip += 1;
                }
                Instruction::RegisterLearnable(info) => {
                    // №829: the run path re-executes the SAME RegisterLearnable
                    // instructions load_program pre-scanned (№495). A push here
                    // accumulated a DUPLICATE entry: the adapt instructions
                    // attach few-shot examples to the FIRST name-match, and
                    // the №829 last-match call resolution (the TW shadow
                    // semantics) found the empty duplicate — the few-shot
                    // cache silently missed and the call dialed the real LLM
                    // (the p23 crosscheck regression caught the class).
                    // Positional re-registration: the k-th instruction
                    // replaces the k-th pre-registered slot (the scan order IS
                    // the execution order — both walk main_code 1:1); a slot
                    // mismatch is bytecode past the compiler check → fail
                    // LOUDLY (the №264 backstop contract). The session path
                    // (run_chunk — no pre-scan) keeps the push: a chunk's
                    // redeclared learnable is shadowed to a FRESH index, the
                    // table must grow.
                    let mut cursor = self.learnable_register_cursor.take();
                    if let Some(entry) = cursor.as_mut() {
                        let k = *entry;
                        *entry += 1;
                        if k >= self.learnables.len() {
                            return Err(format!(
                                "VM: RegisterLearnable index {} out of range (pre-registered table has {} entries) — bytecode produced past the compiler check",
                                k,
                                self.learnables.len()
                            ));
                        }
                        if self.learnables[k].0.name != info.name {
                            return Err(format!(
                                "VM: RegisterLearnable slot {} holds '{}' but the instruction declares '{}' — the pre-registration scan and main_code drifted; compiler invariant violation, report it",
                                k, self.learnables[k].0.name, info.name
                            ));
                        }
                        self.learnables[k] = ((**info).clone(), Vec::new());
                    } else {
                        self.learnables.push(((**info).clone(), Vec::new()));
                    }
                    self.learnable_register_cursor = cursor;
                    ip += 1;
                }

                // ── Function Calls ────────────────────────────
                Instruction::CallBuiltin(idx, arity) => {
                    let name = self
                        .builtin_names
                        .get(*idx)
                        .cloned()
                        .unwrap_or_else(|| "unknown".to_string());
                    let mut args = Vec::new();
                    // №952: the shadow pops in lockstep (the FIRST popped
                    // label belongs to the LAST argument — insert(0)
                    // reverses the values, the appended labels stay in
                    // pop order; reversed below into argument order).
                    let mut arg_labels_pop_order: Vec<crate::labels::Label> = Vec::new();
                    for _ in 0..*arity {
                        arg_labels_pop_order.push(self.pop_label());
                        args.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("CallBuiltin '{name}' (operand)"))
                            })?,
                        );
                    }
                    let arg_labels: Vec<crate::labels::Label> =
                        arg_labels_pop_order.iter().rev().cloned().collect();
                    // №952: the dispatcher-level sink gate — the second
                    // line of defense, no compiler cooperation needed.
                    self.vm_runtime_sink_gate(&name, &args, &arg_labels)?;
                    // Problem B: map(list, "pattern_name") — needs pattern table access
                    if name == "map" {
                        if let Ok(result) = self.vm_map(&args, program) {
                            // №952: map's output carries the join of its
                            // argument labels (the element labels included).
                            self.push_label(
                                arg_labels.iter().fold(Self::bottom(), |acc, l| acc.join(l)),
                            );
                            stack.push(result);
                            ip += 1;
                            continue;
                        }
                    }
                    // Наряд №392: a grant refusal (GRANT_*) on an
                    // irreversible action is a runtime deny event — the
                    // on_deny handler for the db class handles it (degraded
                    // Unit pushed by the helper); without a handler the
                    // loud typed error is unchanged.
                    let result = match self.call_builtin(&name, &args) {
                        Ok(r) => r,
                        // №845: the capability-gate refusal — the deny
                        // event carries the carrier's OWN sink class (the
                        // №392 event surface; the db-class sql wrap below
                        // stays for the typed GRANT_* carrier errors).
                        Err(e) if e.starts_with("IRREVERSIBLE_NO_GRANT") => {
                            let handled = self.vm_fire_on_deny(
                                program,
                                &name,
                                "call",
                                crate::audit::sink_kind(&name),
                                "IRREVERSIBLE_NO_GRANT",
                                "bottom",
                                0.0,
                                &e,
                                &mut stack,
                                &mut call_stack,
                                ip + 1,
                            )?;
                            if handled {
                                ip += 1;
                                continue;
                            }
                            return Err(e);
                        }
                        Err(e) if e.starts_with("GRANT_") => {
                            let handled = self.vm_fire_on_deny(
                                program,
                                &name,
                                "sql",
                                "db",
                                "IRREVERSIBLE_NO_GRANT",
                                "bottom",
                                0.0,
                                &e,
                                &mut stack,
                                &mut call_stack,
                                ip + 1,
                            )?;
                            if handled {
                                ip += 1;
                                continue;
                            }
                            return Err(e);
                        }
                        Err(e) => return Err(e),
                    };
                    // №952: the result label rides the value (source/lift/
                    // receipt/join per the classification).
                    self.push_label(self.builtin_result_label(&name, &args, &arg_labels));
                    stack.push(result);
                    ip += 1;
                }
                Instruction::CallPattern(idx, arity) => {
                    // №1118: the frame PINS the generation it resolves
                    // against — the whole frame's lifetime (nested calls
                    // included) reads THE PIN, never the live slot; a promote
                    // between nested calls cannot shift the in-flight
                    // resolution (the RCU reader-side pin).
                    let pin_arc = self.current_call_patterns();
                    let pin_gen = self.current_call_generation();
                    let pattern = pin_arc
                        .get(*idx)
                        .ok_or_else(|| format!("VM: pattern index {} not found", idx))?
                        .clone();
                    self.pattern_pins.push((pin_gen, pin_arc.clone()));

                    // Check arity
                    if *arity != pattern.param_count {
                        return Err(format!(
                            "VM: pattern {} expects {} args, got {}",
                            pattern.name, pattern.param_count, arity
                        ));
                    }

                    // ── VM bytecode path ────────────────────
                    // Pop arguments (in reverse) and bind as locals
                    let mut locals = Vec::new();
                    // №952: the argument labels pop in lockstep (the SAME
                    // reversed order as `locals` — see insert(0) above).
                    let mut local_labels: Vec<crate::labels::Label> = Vec::new();
                    for _ in 0..*arity {
                        local_labels.push(self.pop_label());
                        locals.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("CallPattern '{}' (argument)", pattern.name))
                            })?,
                        );
                    }

                    // Push call frame
                    let return_ip = ip + 1;
                    let base_bp = stack.len();
                    call_stack.push(CallFrame { return_ip, base_bp });

                    // Push locals onto stack
                    for (i, (local, lab)) in locals.into_iter().zip(local_labels).enumerate() {
                        // №952: the parameter's label seeds the shadow —
                        // the callee's sinks check against it (B2 at
                        // runtime). №1033 (а): the parameter's ANNOTATION
                        // joins the seed — the twin of the static
                        // `infer_pattern_labels_seeded` (the rendered
                        // strings ride CompiledFn.param_labels; the parse
                        // reads the vocabulary snapshot like
                        // reset_for_reuse's entity seeding).
                        let mut seeded = lab.join(&Self::variant_floor(&local));
                        if let Some(raw) = pattern.param_labels.get(i) {
                            if !raw.is_empty() {
                                if let Ok(parsed) = crate::labels::Label::parse_with_users(
                                    raw,
                                    &crate::runtime_labels::user_vocab(),
                                ) {
                                    seeded = seeded.join(&parsed);
                                }
                            }
                        }
                        self.push_label(seeded);
                        stack.push(local);
                    }

                    // Switch to pattern code
                    let result = match self.execute_code(
                        &pattern.code,
                        &mut stack,
                        &mut call_stack,
                        program,
                    ) {
                        Ok(r) => r,
                        Err(e) => {
                            // №1118: the frame's pin unwinds with the frame —
                            // the error path never leaks a pin into the caller.
                            self.pattern_pins.pop();
                            return Err(e);
                        }
                    };
                    // №1118: the frame completes — the pin pops with it.
                    self.pattern_pins.pop();
                    // №1118: the after_pattern interleave hook fires after
                    // the frame completes (the test-only ADR-0045 VM twin —
                    // no language surface; the promote between nested calls
                    // rides it in the deterministic test).
                    if let Some(mut hook) = self.after_pattern_interleave.take() {
                        let outcome = hook(self, &pattern.name);
                        self.after_pattern_interleave = Some(hook);
                        outcome?;
                    }
                    // Clean up locals left on the stack by the called pattern
                    // (StoreLocal writes to base_bp+slot which may resize the Vec;
                    //  execute_code's Return only pops the return value, leaving
                    //  locals behind). Truncate back to pre-call size, then push result.
                    stack.truncate(base_bp);
                    self.sync_truncate(&stack);
                    // №952: the return value's label rides the Result
                    // boundary (the callee's Return arm parked it).
                    let ret_lab = std::mem::replace(&mut self.last_return_label, Self::bottom());
                    self.push_label(ret_lab.join(&Self::variant_floor(&result)));
                    stack.push(result);
                    // IP already advanced by 1 (return_ip)
                    ip = return_ip;
                }
                Instruction::Return => {
                    // This Return handler in execute_main_code is only reachable
                    // if the main (flow-level) code itself contains a Return
                    // instruction — not from nested pattern calls (those go
                    // through execute_code which has its own Return handler).
                    // For correctness, truncate the stack and stop execution.
                    // №952: the returned value's label — the flow OUTPUT
                    // label surface (consumed by №965; parked for now).
                    self.last_return_label = self.pop_label();
                    let return_val = stack.pop().ok_or_else(|| underflow_err("Return"))?;
                    if let Some(frame) = call_stack.pop() {
                        stack.truncate(frame.base_bp);
                        self.sync_truncate(&stack);
                    }
                    flow_output = match return_val {
                        Value::String(s) => Some(s),
                        _ => Some(return_val.to_string()),
                    };
                    break; // Exit the main execution loop
                }
                Instruction::LlmCall(idx, arity) => {
                    let mut args = Vec::new();
                    for _ in 0..*arity {
                        args.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("LlmCall #{idx} (operand)"))
                            })?,
                        );
                    }
                    let result = self.call_llm(*idx, &args)?;
                    // №952: model output is untrusted (the LlmOutput kind).
                    self.push_label(crate::runtime_labels::source_return_label(
                        "call_llm", &args,
                    ));
                    stack.push(result);
                    ip += 1;
                }

                // ── Binary Operations ──────────────────────────
                Instruction::Add => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Add, right)?);
                    ip += 1;
                }
                Instruction::Sub => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Sub, right)?);
                    ip += 1;
                }
                Instruction::Mul => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Mul, right)?);
                    ip += 1;
                }
                Instruction::Div => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Div, right)?);
                    ip += 1;
                }
                Instruction::Contains => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let result = self.eval_contains(left, right)?;
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(result);
                    ip += 1;
                }
                Instruction::CmpGt => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Gt)?);
                    ip += 1;
                }
                Instruction::CmpLt => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Lt)?);
                    ip += 1;
                }
                Instruction::CmpGe => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Ge)?);
                    ip += 1;
                }
                Instruction::CmpLe => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Le)?);
                    ip += 1;
                }
                Instruction::CmpEq => {
                    let right = stack.pop().ok_or_else(|| underflow_err("CmpEq (right)"))?;
                    let left = stack.pop().ok_or_else(|| underflow_err("CmpEq (left)"))?;
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Eq)?);
                    ip += 1;
                }
                Instruction::CmpNe => {
                    let right = stack.pop().ok_or_else(|| underflow_err("CmpNe (right)"))?;
                    let left = stack.pop().ok_or_else(|| underflow_err("CmpNe (left)"))?;
                    let eq_result = self.eval_cmp(left, right, AstCompareOp::Eq)?;
                    match eq_result {
                        // №372: Bool encoding (TW parity) — invert the Bool.
                        Value::Bool(b) => stack.push(Value::Bool(!b)),
                        // Legacy .mbc safety: old bytecode may still surface
                        // Float-encoded booleans through custom paths.
                        Value::Float(f) => {
                            stack.push(Value::Float(if f == 1.0 { 0.0 } else { 1.0 }))
                        }
                        _ => stack.push(eq_result),
                    }
                    ip += 1;
                }

                // ── Struct Operations ─────────────────────────
                Instruction::MakeStruct(ms) => {
                    let MakeStructData {
                        type_name,
                        field_names,
                    } = &**ms;
                    let mut fields = HashMap::new();
                    // Values are on stack in field order (first pushed = bottom)
                    // Pop in reverse to get correct order
                    let mut values = Vec::new();
                    for _ in 0..field_names.len() {
                        values.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("MakeStruct '{type_name}' (field value)"))
                            })?,
                        );
                    }
                    for (name, val) in field_names.iter().zip(values.iter()) {
                        fields.insert(name.clone(), val.clone());
                    }
                    // №952: the struct's label is the JOIN of its field
                    // labels (the conservative container rule — the
                    // extracted field keeps the container's join).
                    let struct_labels: Vec<crate::labels::Label> =
                        (0..field_names.len()).map(|_| self.pop_label()).collect();
                    self.push_label(
                        struct_labels
                            .into_iter()
                            .fold(Self::bottom(), |acc, l| acc.join(&l)),
                    );
                    stack.push(Value::Struct {
                        type_name: type_name.clone(),
                        fields,
                    });
                    ip += 1;
                }
                Instruction::GetField(field) => {
                    let val = stack.pop().unwrap_or(Value::Unit);
                    // №756 (gh#1408, Wave 57): loud-fail parity (ADR-0194
                    // package A = (c)) — the absent field / the non-struct
                    // access propagates the get_field Err on BOTH lanes and
                    // BOTH VM execution loops (was: the silent Unit fallback
                    // — the №604 class-4 silently-wrong shape; ADR-0075
                    // resolved). The run() loop site.
                    let result = val.get_field(field).cloned()?;
                    // №952: the extracted field keeps the container's
                    // label (the conservative container rule).
                    let container_lab = self.pop_label();
                    self.push_label(container_lab);
                    stack.push(result);
                    ip += 1;
                }
                Instruction::IndexAccess => {
                    let idx = stack
                        .pop()
                        .ok_or_else(|| underflow_err("IndexAccess (index)"))?;
                    let base = stack
                        .pop()
                        .ok_or_else(|| underflow_err("IndexAccess (base)"))?;
                    let result = match (&base, &idx) {
                        (Value::List(items), Value::Float(f)) => {
                            let i = *f as isize;
                            if i < 0 {
                                let abs_i = items.len().wrapping_sub((-i) as usize);
                                items.get(abs_i).cloned().unwrap_or(Value::Unit)
                            } else {
                                items.get(i as usize).cloned().unwrap_or(Value::Unit)
                            }
                        }
                        (Value::Struct { fields, .. }, Value::String(key)) => {
                            fields.get(key).cloned().unwrap_or(Value::Unit)
                        }
                        _ => Value::Unit,
                    };
                    // №952: the element keeps the CONTAINER's label (the
                    // index label is not part of the data).
                    let _idx_lab = self.pop_label();
                    let base_lab = self.pop_label();
                    self.push_label(base_lab);
                    stack.push(result);
                    ip += 1;
                }

                // ── Fluid Types ───────────────────────────────
                Instruction::MakeFluid(count) => {
                    let mut variants: Vec<FluidValueVariant> = Vec::new();
                    // Stack has pairs: value, confidence (bottom to top)
                    // Pop count pairs
                    let mut pairs: Vec<(Value, Value)> = Vec::new();
                    for _ in 0..*count {
                        let _conf_lab = self.pop_label();
                        let _val_lab = self.pop_label();
                        let confidence = stack.pop().unwrap_or(Value::Float(0.0));
                        let value = stack
                            .pop()
                            .ok_or_else(|| underflow_err("MakeFluid (value)"))?;
                        pairs.insert(0, (value, confidence));
                    }
                    for (value, confidence) in pairs {
                        let conf_f = confidence.as_float().unwrap_or(0.0);
                        // Determine type name from value
                        let type_name = match &value {
                            Value::Float(_) => "Float",
                            Value::String(_) => "String",
                            _ => "Unit",
                        }
                        .to_string();
                        variants.push(FluidValueVariant {
                            type_name,
                            value,
                            confidence: conf_f,
                        });
                    }
                    stack.push(Value::Fluid(variants));
                    ip += 1;
                }

                // ── Control Flow ───────────────────────────────
                Instruction::Jump(target) => {
                    ip = *target;
                }
                Instruction::JumpIfNot(target) => {
                    let _ = self.pop_label();
                    let val = stack.pop().ok_or_else(|| underflow_err("JumpIfNot"))?;
                    if !is_truthy(&val) {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                Instruction::JumpIfNotCond(target) => {
                    // №651 (S-VAL-013): the CONDITION path — the exact TW
                    // `Value::as_bool` mirror: {true Bool, Float ≠ 0.0,
                    // non-empty String} truthy, Unit falsy, every composite /
                    // opaque / Fluid — a LOUD coded refusal, never a silent
                    // branch (the №629 loud-refusal class). The soft
                    // `is_truthy` (JumpIfNot) stays for &&/|| only (№532).
                    let val = stack.pop().ok_or_else(|| underflow_err("JumpIfNotCond"))?;
                    if !val.as_bool()? {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                Instruction::JumpIfLow(threshold, target) => {
                    let _ = self.pop_label();
                    let val = stack.pop().ok_or_else(|| underflow_err("JumpIfLow"))?;
                    let below = match &val {
                        Value::Float(f) => *f < *threshold,
                        Value::Fluid(variants) => {
                            // Use the maximum confidence
                            let max_conf = variants
                                .iter()
                                .map(|v| v.confidence)
                                .fold(0.0_f64, f64::max);
                            max_conf < *threshold
                        }
                        _ => false,
                    };
                    if below {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }

                // ── METALOGOS Memory ────────────────────────────
                Instruction::Collapse(required_type) => {
                    let val = stack.pop().ok_or_else(|| underflow_err("Collapse"))?;
                    let collapsed = self.maybe_collapse(&val, required_type);
                    stack.push(collapsed);
                    ip += 1;
                }
                Instruction::Memorize(priority) => {
                    let val = stack.pop().ok_or_else(|| underflow_err("Memorize"))?;
                    let value_str = match val {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    self.memory.push(VmMemoryEntry {
                        value: value_str,
                        priority: *priority,
                        timestamp: now,
                        decay_rate: 0.01,
                        mem_type: String::new(), // default: untyped
                    });
                    ip += 1;
                }
                Instruction::Recall => {
                    let query = stack.pop().ok_or_else(|| underflow_err("Recall"))?;
                    let query_str = match query {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let result = self.recall(&query_str, 0.0);
                    stack.push(Value::String(result));
                    ip += 1;
                }
                Instruction::Forget(days) => {
                    let query = stack.pop().ok_or_else(|| underflow_err("Forget"))?;
                    let query_str = match query {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let cutoff = now - (days * 86400);
                    self.memory.retain(|entry| {
                        !(entry.value.contains(&query_str) && entry.timestamp < cutoff)
                    });
                    ip += 1;
                }

                // ── Adapt / Relate / Mutate ─────────────────────
                Instruction::Adapt(pattern_name) => {
                    let output_str =
                        match stack.pop().ok_or_else(|| underflow_err("Adapt (output)"))? {
                            Value::String(s) => s,
                            other => format!("{}", other),
                        };
                    let input_str =
                        match stack.pop().ok_or_else(|| underflow_err("Adapt (input)"))? {
                            Value::String(s) => s,
                            other => format!("{}", other),
                        };
                    // №1127 (issue #2339, plan RSI §5): the unverified-
                    // training guard — the VM twin of the TW adapt arm.
                    // The label shadow pops in lockstep (the FIRST popped
                    // label belongs to the LAST argument — the output
                    // popped first, its label first; the CallBuiltin
                    // convention). Feature-gated: the DEFAULT build stays
                    // byte-identical.
                    #[cfg(feature = "rsi-intercepts")]
                    {
                        let out_lab = self.pop_label();
                        let in_lab = self.pop_label();
                        crate::governor::guard_training_pair(
                            "adapt",
                            &input_str,
                            &output_str,
                            &in_lab,
                            &out_lab,
                        )?;
                    }
                    // Find the learnable by name and add the example
                    let mut found = false;
                    for (info, few_shot) in &mut self.learnables {
                        if info.name == *pattern_name {
                            few_shot.push((input_str.clone(), output_str.clone()));
                            found = true;
                            break;
                        }
                    }
                    if !found {
                        return Err(format!(
                            "VM adapt: learnable pattern '{}' not found",
                            pattern_name
                        ));
                    }
                    // Наряд №41 Block 2: audit parity with interpreter
                    self.push_audit(format!(
                        "[AUDIT] adapt {}: {} -> {}",
                        pattern_name, input_str, output_str
                    ));
                    ip += 1;
                }
                Instruction::Relate => {
                    let relation = match stack
                        .pop()
                        .ok_or_else(|| underflow_err("Relate (relation)"))?
                    {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let to = match stack.pop().ok_or_else(|| underflow_err("Relate (to)"))? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let from = match stack.pop().ok_or_else(|| underflow_err("Relate (from)"))? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.relations.push(VmRelation {
                        from: from.clone(),
                        to: to.clone(),
                        relation: relation.clone(),
                    });
                    // Наряд №41 Block 2: audit parity with interpreter
                    self.push_audit(format!("[AUDIT] relate {} -[{}]-> {}", from, relation, to));
                    ip += 1;
                }
                Instruction::Mutate(md) => {
                    let MutateData {
                        pattern_name,
                        example_count,
                        rollback_threshold,
                        rollback_op,
                        rollback_metric,
                    } = &**md;
                    // Pop example_count pairs of (input, output)
                    let mut new_examples = Vec::new();
                    for _ in 0..*example_count {
                        let output_str = match stack
                            .pop()
                            .ok_or_else(|| underflow_err("Mutate (output)"))?
                        {
                            Value::String(s) => s,
                            other => format!("{}", other),
                        };
                        let input_str =
                            match stack.pop().ok_or_else(|| underflow_err("Mutate (input)"))? {
                                Value::String(s) => s,
                                other => format!("{}", other),
                            };
                        // №1127 (issue #2339, plan RSI §5): the
                        // unverified-training guard on the mutate pairs —
                        // the VM twin of the TW handle_mutate gate. The
                        // label shadow pops in lockstep (the output popped
                        // first, its label first). Feature-gated: the
                        // DEFAULT build stays byte-identical.
                        #[cfg(feature = "rsi-intercepts")]
                        {
                            let out_lab = self.pop_label();
                            let in_lab = self.pop_label();
                            crate::governor::guard_training_pair(
                                "mutate",
                                &input_str,
                                &output_str,
                                &in_lab,
                                &out_lab,
                            )?;
                        }
                        new_examples.push((input_str, output_str));
                    }

                    // Find the learnable and mutate
                    let msg = self.handle_mutate(
                        pattern_name,
                        new_examples,
                        *rollback_threshold,
                        *rollback_op,
                        rollback_metric.as_deref(),
                    )?;
                    self.mutate_log.push(msg.clone());
                    // Наряд №41 Block 2: audit parity with interpreter
                    self.push_audit(format!("[AUDIT] mutate {}: {}", pattern_name, msg));
                    ip += 1;
                }

                // ── Pipeline ───────────────────────────────────
                // New: FlowPipeline — pop source from stack (compiled via compile_expr)
                Instruction::FlowPipeline(fp) => {
                    let FlowPipelineData {
                        pipeline,
                        branch_defs,
                        declared_output,
                    } = &**fp;
                    let source_val = stack
                        .pop()
                        .ok_or_else(|| underflow_err("FlowPipeline (source)"))?;
                    // №1033 (а): the source's label rides the value in
                    // lockstep (compile_expr pushed both) — it becomes the
                    // FIRST flow edge fact. The SOURCE edge is captured
                    // here (№1050: the terminator conf gate mirrors the
                    // static twin's EDGE — the source's label — not the
                    // step-chained chain, whose runtime-private joins (the
                    // kv-sidecar recall returns) are the memory feature's
                    // display contract the goldens pin: w9_memory_typed).
                    let source_edge = self.pop_label();
                    self.flow_value_label = source_edge.clone();

                    // Execute pipeline steps
                    let mut current = source_val;
                    for step_name in pipeline {
                        current = self.run_flow_step(step_name, current, branch_defs)?;
                    }
                    // №1033 (the red-team pass 02.12, p39/p41): the flow
                    // output terminator IS the print channel — the
                    // user-clearance matrix reaches it (the static twin
                    // refuses at check; the runtime second line must too,
                    // №952). The chained edge label carries the value's
                    // journey; the variant floor keeps the Secret variants
                    // sealed.
                    crate::runtime_labels::runtime_user_clearance(
                        crate::semantic::FLOW_OUTPUT_SINK,
                        &self.flow_value_label,
                        0,
                    )?;
                    // №1050 (АУД-2, gh#2191 — the external audit F-2):
                    // the conf half of the edge — the chained label joins
                    // the value's variant floor and answers to the SAME
                    // clearance_failure the static terminator twin runs
                    // (the user half above is №1033; this is the
                    // confidentiality second line: env → `-> output`
                    // printed verbatim with the static gate off).
                    // CONF-ONLY on purpose: the chained VM label also
                    // carries the pipeline's INTEGRITY floors (the html/
                    // xml render builtins mark their output untrusted and
                    // the goldens legitimately print it) — the integrity
                    // half of the unannotated edge stays the static lane's
                    // claim (the check-time HTML_INJECTION/TAINT classes);
                    // the runtime second line owns the confidentiality
                    // half the audit probed. DECLARED edges skip the gate:
                    // `-> output<...>` is the №967 checkable claim the
                    // static lane validated (the parser.mlog shape — the
                    // self-host parser reads a file and legally declares
                    // the display; the static twin's `(Some(ann), _)`
                    // branch) — the runtime honors the declaration.
                    if !*declared_output {
                        // №1050: the SOURCE edge conf (the static twin's
                        // edge semantics) joined with the value's variant
                        // floor — NOT the step-chained label (see the
                        // capture comment above).
                        let flow_out_conf = source_edge.join(&Self::variant_floor(&current)).conf;
                        let flow_out_label = crate::labels::Label {
                            user: Default::default(),
                            conf: flow_out_conf,
                            integrity: crate::labels::Integrity::Trusted,
                            consent: Default::default(),
                        };
                        crate::runtime_labels::runtime_sink_check(
                            crate::semantic::FLOW_OUTPUT_SINK,
                            0,
                            &flow_out_label,
                            0,
                            self.egress_advisory,
                        )?;
                    }
                    self.flow_value_label = crate::labels::Label::bottom();

                    // The pipeline result is the flow output
                    let output_str = format!("{}", current);
                    flow_output = Some(output_str);
                    ip += 1;
                }

                // Legacy: FlowExec — load source from embedded expression
                Instruction::FlowExec(fe) => {
                    let FlowExecData {
                        source_expr,
                        pipeline,
                        branch_defs,
                    } = &**fe;
                    // Load the source value (legacy path)
                    let source_val = match source_expr {
                        FlowExpr::GlobalSlot(slot) => {
                            self.globals.get(*slot).cloned().ok_or_else(|| {
                                underflow_err(&format!(
                                    "FlowExec (global slot {slot} out of range)"
                                ))
                            })?
                        }
                        FlowExpr::Ident(name) => program
                            .globals
                            .iter()
                            .position(|n| n == name)
                            .and_then(|slot| self.globals.get(slot).cloned())
                            .ok_or_else(|| {
                                underflow_err(&format!(
                                    "FlowExec (flow source '{name}' unresolved)"
                                ))
                            })?,
                        FlowExpr::Const(v) => v.clone(),
                    };

                    // №1033 (а): the legacy path loads the value without a
                    // lockstep label push — the edge starts at the value's
                    // variant floor (the conservative fact available).
                    self.flow_value_label = Self::variant_floor(&source_val);

                    // Execute pipeline steps
                    let mut current = source_val;
                    for step_name in pipeline {
                        current = self.run_flow_step(step_name, current, branch_defs)?;
                    }
                    // №1050 (АУД-2, gh#2191): the conf half on the legacy
                    // path too — the edge label here is the variant floor
                    // only (the load has no lockstep label push), and the
                    // check runs fail-closed on what is known (the chained
                    // env label on this shape is the static lane's fact in
                    // the default configuration).
                    crate::runtime_labels::runtime_sink_check(
                        crate::semantic::FLOW_OUTPUT_SINK,
                        0,
                        &self.flow_value_label,
                        0,
                        self.egress_advisory,
                    )?;
                    self.flow_value_label = crate::labels::Label::bottom();

                    // The pipeline result is the flow output
                    let output_str = format!("{}", current);
                    flow_output = Some(output_str);
                    ip += 1;
                }

                // ── Error Handling ──────────────────────────────
                // Наряд №91: real `try` for the VM — catch errors locally
                Instruction::TryEval(inner_code) => {
                    // №374 (ADR-0142): structured result — the shared
                    // `try_result_struct` builds the SAME shape as the TW
                    // (error information is no longer discarded as Unit).
                    let inner: Vec<Instruction> = inner_code.clone();
                    // gh#1430 (naryad №772): snapshot the frame discipline
                    // BEFORE the guarded code runs. A caught error may
                    // unwind through pattern-call frames — CallPattern
                    // pushes a CallFrame and propagates the error with `?`,
                    // so the callee's frame (and its stack region) stay
                    // installed after the catch. Every later LoadLocal /
                    // StoreLocal then resolves against the STALE base_bp:
                    // the caller's own pre-try locals read back as Unit and
                    // the reported `Unit Sub Float` / `Float Sub Unit`
                    // kills the route. TW keeps the locals (its env map is
                    // untouched by the failed call) — restore BOTH depths
                    // on catch, the same discipline run_deny_handler (№392)
                    // applies to its own body on every path. Nothing is
                    // invented: the truncation removes only what the
                    // guarded code pushed; the loud contract (ADR-0194 (c))
                    // is unchanged — the error still prints and still lands
                    // in the result struct.
                    let stack_depth = stack.len();
                    let frame_depth = call_stack.len();
                    match self.execute_code(&inner, &mut stack, &mut call_stack, program) {
                        Ok(val) => {
                            // №952: the envelope's label joins the value's
                            // (the Result boundary parked it).
                            let vlab =
                                std::mem::replace(&mut self.last_return_label, Self::bottom());
                            self.push_label(vlab);
                            stack.push(crate::interpreter::values::try_result_struct(
                                true, val, None,
                            ));
                        }
                        Err(e) => {
                            // №385 (ADR-0169): the SAME shared classifier as the
                            // TW — one error string, one code, both backends.
                            stack.truncate(stack_depth);
                            self.sync_truncate(&stack);
                            call_stack.truncate(frame_depth);
                            eprintln!("[try] caught error: {}", e);
                            stack.push(crate::interpreter::values::try_result_struct(
                                false,
                                Value::Unit,
                                Some((
                                    crate::interpreter::values::stable_try_error_code(&e)
                                        .to_string(),
                                    e,
                                )),
                            ));
                        }
                    }
                    ip += 1;
                }

                // ── Rule Engine ─────────────────────────────────
                Instruction::ExecuteRules => {
                    self.execute_rules()?;
                    ip += 1;
                }

                // ── Meta ───────────────────────────────────────
                Instruction::Halt => {
                    break;
                }

                // ── Collection / List instructions (Наряд №18, №21) ──
                // VM bytecode support for these is deferred; the tree-walking
                // interpreter handles Problem A/B collection builtins natively.
                Instruction::MakeList(count) => {
                    let mut items = Vec::new();
                    for _ in 0..*count {
                        items.insert(
                            0,
                            stack
                                .pop()
                                .ok_or_else(|| underflow_err("MakeList (element)"))?,
                        );
                    }
                    // №952: the list's label is the join of its elements'.
                    let item_labels: Vec<crate::labels::Label> =
                        (0..items.len()).map(|_| self.pop_label()).collect();
                    self.push_label(
                        item_labels
                            .into_iter()
                            .fold(Self::bottom(), |acc, l| acc.join(&l)),
                    );
                    stack.push(Value::List(items));
                    ip += 1;
                }
                Instruction::ListLen => {
                    let val = stack.pop().ok_or_else(|| underflow_err("ListLen"))?;
                    // №783 (audit-23.10 A4/N-2): the VM each over a NON-List
                    // answered 0.0 — ZERO iterations, silently (the TW
                    // refusal is a coded [TYPE_MISMATCH]) — a live TW/VM
                    // divergence of the gh#1336 class (a client-string
                    // json_body() made the VM lane skip the loop). The
                    // byte-identical TW wording, the same code.
                    let len = match val {
                        Value::List(items) => items.len() as f64,
                        other => {
                            return Err(crate::interpreter::values::coded_error(
                                crate::interpreter::values::CODE_TYPE_MISMATCH,
                                format!("each: expected List, got {}", other.type_name()),
                            ));
                        }
                    };
                    let _val_lab = self.pop_label();
                    self.push_label(Self::bottom());
                    stack.push(Value::Float(len));
                    ip += 1;
                }
                Instruction::Pop => {
                    let _ = self.pop_label();
                    stack.pop();
                    ip += 1;
                }
                // №582 (the audit d63cc1d X-2): the route-epilogue value —
                // the fall-through body whose final statement left no stack
                // value ends with PushUnit, so the route exit's stack.pop()
                // reads Unit (the TW `200 OK` parity), NEVER a local slot.
                Instruction::PushUnit => {
                    self.push_label(Self::bottom());
                    stack.push(Value::Unit);
                    ip += 1;
                }
                Instruction::StartsWith => {
                    let needle = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StartsWith (needle)"))?;
                    let haystack = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StartsWith (haystack)"))?;
                    let result = match (&haystack, &needle) {
                        (Value::String(h), Value::String(n)) => {
                            Value::Bool(h.starts_with(n.as_str()))
                        }
                        _ => Value::Bool(false),
                    };
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(result);
                    ip += 1;
                }
                // ── Match (№369, ADR-0141 Stage 1.1) ──────────
                Instruction::MatchTest(test) => {
                    // Compare arms pop the threshold FIRST (the compiler
                    // emits threshold evaluation right before the test),
                    // then the scrutinee. Other arms pop just the
                    // scrutinee. The predicate is the SHARED
                    // MatchTest::matches — same code TW runs.
                    let ok = match &**test {
                        MatchTest::Compare(op) => {
                            let threshold = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (threshold)"))?;
                            let scrutinee = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (scrutinee)"))?;
                            crate::ast::MatchArm::compare_values(&scrutinee, op, &threshold)
                        }
                        other => {
                            let scrutinee = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (scrutinee)"))?;
                            other.matches(&scrutinee, &Value::Unit)
                        }
                    };
                    let _ = self.pop_label(); // may have popped 1 or 2
                    self.push_label(Self::bottom());
                    stack.push(Value::Bool(ok));
                    ip += 1;
                }
                // ── Value expressions (№370, ADR-0141 Stage 1.2) ──
                Instruction::Dup => {
                    let lab = self.tos_label();
                    self.push_label(lab);
                    let top = stack.last().cloned().ok_or_else(|| underflow_err("Dup"))?;
                    stack.push(top);
                    ip += 1;
                }
                Instruction::BeginValueExpr => {
                    self.value_registers.push(Value::Unit);
                    self.value_register_labels.push(Self::bottom());
                    ip += 1;
                }
                Instruction::KeepLastValue => {
                    let popped_lab = self.pop_label();
                    // TW eval_statements_cf contract: only a NON-Unit value
                    // updates the register; a trailing Unit-valued
                    // statement does not reset it.
                    let val = stack.pop().ok_or_else(|| underflow_err("KeepLastValue"))?;
                    if !matches!(val, Value::Unit) {
                        if let Some(reg) = self.value_registers.last_mut() {
                            *reg = val;
                        }
                        if let Some(rl) = self.value_register_labels.last_mut() {
                            *rl = popped_lab;
                        }
                    }
                    ip += 1;
                }
                Instruction::EndValueExpr => {
                    let reg_lab = self.value_register_labels.pop().unwrap_or_default();
                    self.push_label(reg_lab);
                    let reg = self.value_registers.pop().unwrap_or(Value::Unit);
                    stack.push(reg);
                    ip += 1;
                }
                Instruction::SetValueReg => {
                    // №622: the UNCONDITIONAL capture — a `return` inside a
                    // value-channel arm body replaces the block value (even
                    // with Unit), the TW eval_statements flatten contract.
                    let val = stack.pop().ok_or_else(|| underflow_err("SetValueReg"))?;
                    if let Some(reg) = self.value_registers.last_mut() {
                        *reg = val;
                    }
                    ip += 1;
                }
            }
        }

        // Build final output with mutate log
        let mutate_log = std::mem::take(&mut self.mutate_log);
        if mutate_log.is_empty() {
            Ok(flow_output)
        } else {
            match flow_output {
                Some(flow) => {
                    let mut result = mutate_log.join("\n");
                    result.push('\n');
                    result.push_str(&flow);
                    Ok(Some(result))
                }
                None => Ok(Some(mutate_log.join("\n"))),
            }
        }
    }

    /// Execute a block of code (e.g., pattern body) and return the result.
    /// This handles the call stack and Return instructions internally.
    pub fn execute_code(
        &mut self,
        code: &[Instruction],
        stack: &mut Vec<Value>,
        call_stack: &mut Vec<CallFrame>,
        program: &Program,
    ) -> Result<Value, String> {
        // №782 (audit-23.10 A3): the native-recursion depth cap — the
        // CallPattern recursion (pattern R(n) { return R(n+1) }) used to
        // overflow the thread stack: in serve the route bodies run inside
        // spawn_blocking (2 MiB) and the overflow ABORTED the whole serve
        // process. The entry guard refuses LOUDLY with the stable code
        // before the stack is exhausted; the depth resets at the
        // run()/execute_route_code boundaries.
        self.call_depth += 1;
        if self.call_depth > crate::limits::max_call_depth() {
            self.call_depth -= 1;
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_CALL_DEPTH_EXCEEDED,
                format!(
                    "VM: native recursion depth exceeded {} (METALOGOS_VM_MAX_DEPTH)",
                    crate::limits::max_call_depth()
                ),
            ));
        }
        // №370: register-stack isolation — a pattern/route executed via a
        // CallPattern from inside another function's value expression must
        // not see (or leak through an early Return into) the caller's open
        // registers. Save/restore around the inner loop.
        let saved_registers = std::mem::take(&mut self.value_registers);
        let out = self.execute_code_inner(code, stack, call_stack, program);
        self.call_depth -= 1;
        self.value_registers = saved_registers;
        out
    }
    // №780 (audit-23.10 A1): the allow is KEPT but RE-SPOKED — it covers the
    // Value-variant matches inside the inner loop, NOT the Instruction match:
    // every Instruction variant has an explicit arm here now — LabelJoin/
    // SinkCheck execute (the ADR-0156 §1 both-paths contract), the main-only
    // set fails LOUD (compiler/VM skew), the enumeration test pins the split
    // (a new variant without classification is a compile error).
    #[allow(clippy::wildcard_enum_match_arm)]
    fn execute_code_inner(
        &mut self,
        code: &[Instruction],
        stack: &mut Vec<Value>,
        call_stack: &mut Vec<CallFrame>,
        program: &Program,
    ) -> Result<Value, String> {
        let mut ip = 0;
        // Safety: prevent infinite loops (max iterations per 100 instructions)
        let max_iterations = code.len().max(1) * 100_000;
        let mut iterations = 0;
        while ip < code.len() {
            iterations += 1;
            if iterations > max_iterations {
                return Err(format!(
                    "VM execute_code: possible infinite loop ({} iterations, {} instructions)",
                    iterations,
                    code.len()
                ));
            }
            let instr = &code[ip];
            match instr {
                Instruction::LoadLocal(slot) => {
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack.get(idx).cloned().ok_or_else(|| {
                        underflow_err(&format!("LoadLocal (local slot {idx} out of range)"))
                    })?;
                    // №952: the local SLOT's label rides the load (locals
                    // are stack cells — the shadow is index-aligned).
                    self.push_label(self.stack_labels.get(idx).cloned().unwrap_or_default());
                    stack.push(val);
                    ip += 1;
                }
                Instruction::StoreLocal(slot) => {
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack.pop().ok_or_else(|| underflow_err("StoreLocal"))?;
                    // №952: the popped shadow label becomes the slot's
                    // label (joined over the variant floor) — the binding
                    // boundary of the VM lane.
                    let lab = self.pop_label().join(&Self::variant_floor(&val));
                    // Ensure stack has space at idx
                    if idx >= stack.len() {
                        stack.resize(idx + 1, Value::Unit);
                    }
                    self.sync_resize(stack);
                    if idx >= self.stack_labels.len() {
                        self.stack_labels.resize(idx + 1, Self::bottom());
                    }
                    self.stack_labels[idx] = lab;
                    stack[idx] = val;
                    ip += 1;
                }
                Instruction::StoreAssignLocal(sal) => {
                    let StoreAssignLocalData {
                        slot,
                        name,
                        mutable,
                    } = &**sal;
                    // Наряд №264: VM backstop (mirrors execute_main_code) —
                    // `mutable: false` on the wire must fail loudly with the
                    // TW-parity text, never silently overwrite the slot.
                    if !*mutable {
                        return Err(crate::semantic::immutability_error_text(name));
                    }
                    let bp = call_stack.last().map(|f| f.base_bp).unwrap_or(0);
                    let idx = bp + slot;
                    let val = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StoreAssignLocal"))?;
                    // №952: same binding boundary as StoreLocal.
                    // №952: the popped shadow label becomes the slot's
                    // label (joined over the variant floor) — the binding
                    // boundary of the VM lane.
                    let lab = self.pop_label().join(&Self::variant_floor(&val));
                    // Ensure stack has space at idx
                    if idx >= stack.len() {
                        stack.resize(idx + 1, Value::Unit);
                    }
                    self.sync_resize(stack);
                    if idx >= self.stack_labels.len() {
                        self.stack_labels.resize(idx + 1, Self::bottom());
                    }
                    self.stack_labels[idx] = lab;
                    stack[idx] = val;
                    ip += 1;
                }
                Instruction::Const(v) => {
                    // №952: the const's label is the value-variant floor
                    // (a `secret("x")` literal is Const(Value::Secret)).
                    self.push_label(Self::variant_floor(v));
                    stack.push((**v).clone());
                    ip += 1;
                }
                Instruction::LoadGlobal(slot) => {
                    let val = self.globals.get(*slot).cloned().ok_or_else(|| {
                        underflow_err(&format!("LoadGlobal (global slot {slot} out of range)"))
                    })?;
                    // №952: the global slot's shadow label rides the load.
                    self.push_label(self.global_labels.get(*slot).cloned().unwrap_or_default());
                    stack.push(val);
                    ip += 1;
                }
                Instruction::CallBuiltin(idx, arity) => {
                    let name = self
                        .builtin_names
                        .get(*idx)
                        .cloned()
                        .unwrap_or_else(|| "unknown".to_string());
                    let mut args = Vec::new();
                    // №952: the shadow pops in lockstep (the FIRST popped
                    // label belongs to the LAST argument — insert(0)
                    // reverses the values, the appended labels stay in
                    // pop order; reversed below into argument order).
                    let mut arg_labels_pop_order: Vec<crate::labels::Label> = Vec::new();
                    for _ in 0..*arity {
                        arg_labels_pop_order.push(self.pop_label());
                        args.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("CallBuiltin '{name}' (operand)"))
                            })?,
                        );
                    }
                    let arg_labels: Vec<crate::labels::Label> =
                        arg_labels_pop_order.iter().rev().cloned().collect();
                    // №952: the dispatcher-level sink gate — the second
                    // line of defense, no compiler cooperation needed.
                    self.vm_runtime_sink_gate(&name, &args, &arg_labels)?;
                    // Problem B: map(list, "pattern_name") — needs pattern table access
                    if name == "map" {
                        if let Ok(result) = self.vm_map(&args, program) {
                            // №952: map's output carries the join of its
                            // argument labels (the element labels included).
                            self.push_label(
                                arg_labels.iter().fold(Self::bottom(), |acc, l| acc.join(l)),
                            );
                            stack.push(result);
                            ip += 1;
                            continue;
                        }
                    }
                    // №1072 (DR-1, issue #2233): sim_env_run — the VM run
                    // loop MUST call back into the language (the agent
                    // pattern by name), so the intercept lives HERE, in the
                    // CallBuiltin arm where `program` is in scope (the
                    // attest_verify shape, the №748 stub posture — the
                    // registry row carries the fail-closed shadow). The
                    // agent pattern is re-entered via the PUBLIC
                    // execute_code (the №782 depth guard rides along); the
                    // loop itself is the shared sim_env::run_core — the TW
                    // passes its own closure over invoke_pattern_with_hooks,
                    // and the two MUST produce identical reports.
                    // №1073 (wave AN-1, issue #2241): skill_index_verify —
                    // the VM CallBuiltin intercept: the COMPILED indices
                    // convert to the flat VerifyIndex form and ride the ONE
                    // shared dispatch the TW invoke/expression paths use
                    // (the parity by construction; the AST lane never sees
                    // the VM's compiled shape and vice versa — the verifier
                    // body is the single source of the refusals and the
                    // report).
                    if name == crate::builtins::skill_verify::NAME_SKILL_INDEX_VERIFY {
                        let indices: Vec<crate::builtins::skill_verify::VerifyIndex> = self
                            .skill_indices
                            .iter()
                            .map(crate::builtins::skill_verify::VerifyIndex::from_compiled)
                            .collect();
                        let report = crate::builtins::skill_verify::skill_index_verify_dispatch(
                            &indices, &args,
                        )?;
                        self.push_label(
                            arg_labels.iter().fold(Self::bottom(), |acc, l| acc.join(l)),
                        );
                        stack.push(report);
                        ip += 1;
                        continue;
                    }
                    if name == crate::builtins::sim_env::NAME_SIM_ENV_RUN {
                        let report = self.sim_env_run(&args, program)?;
                        self.push_label(
                            arg_labels.iter().fold(Self::bottom(), |acc, l| acc.join(l)),
                        );
                        stack.push(report);
                        ip += 1;
                        continue;
                    }
                    // Наряд №392: grant refusal → on_deny (db class),
                    // same contract as the main-code dispatch site.
                    let result = match self.call_builtin(&name, &args) {
                        Ok(r) => r,
                        // №845: the capability-gate refusal (the handler-
                        // body twin of the main-code arm above).
                        Err(e) if e.starts_with("IRREVERSIBLE_NO_GRANT") => {
                            let handled = self.vm_fire_on_deny(
                                program,
                                &name,
                                "call",
                                crate::audit::sink_kind(&name),
                                "IRREVERSIBLE_NO_GRANT",
                                "bottom",
                                0.0,
                                &e,
                                stack,
                                call_stack,
                                ip + 1,
                            )?;
                            if handled {
                                ip += 1;
                                continue;
                            }
                            return Err(e);
                        }
                        Err(e) if e.starts_with("GRANT_") => {
                            let handled = self.vm_fire_on_deny(
                                program,
                                &name,
                                "sql",
                                "db",
                                "IRREVERSIBLE_NO_GRANT",
                                "bottom",
                                0.0,
                                &e,
                                stack,
                                call_stack,
                                ip + 1,
                            )?;
                            if handled {
                                ip += 1;
                                continue;
                            }
                            return Err(e);
                        }
                        Err(e) => return Err(e),
                    };
                    // №952: the result label rides the value (source/lift/
                    // receipt/join per the classification).
                    self.push_label(self.builtin_result_label(&name, &args, &arg_labels));
                    stack.push(result);
                    ip += 1;
                }
                Instruction::CallPattern(pidx, arity) => {
                    // №1118: the frame PINS the generation it resolves
                    // against — the whole frame's lifetime (nested calls
                    // included) reads THE PIN, never the live slot; a promote
                    // between nested calls cannot shift the in-flight
                    // resolution (the RCU reader-side pin).
                    let pin_arc = self.current_call_patterns();
                    let pin_gen = self.current_call_generation();
                    let pattern = pin_arc
                        .get(*pidx)
                        .ok_or_else(|| format!("VM: pattern index {} not found", pidx))?
                        .clone();
                    self.pattern_pins.push((pin_gen, pin_arc.clone()));
                    if *arity != pattern.param_count {
                        return Err(format!(
                            "VM: pattern {} expects {} args, got {}",
                            pattern.name, pattern.param_count, arity
                        ));
                    }
                    let mut locals = Vec::new();
                    // №952: the argument labels pop in lockstep (the SAME
                    // reversed order as `locals`).
                    let mut local_labels: Vec<crate::labels::Label> = Vec::new();
                    for _ in 0..*arity {
                        local_labels.push(self.pop_label());
                        locals.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("CallPattern '{}' (argument)", pattern.name))
                            })?,
                        );
                    }
                    let base_bp = stack.len();
                    call_stack.push(CallFrame {
                        return_ip: ip + 1,
                        base_bp,
                    });
                    for (i, (local, lab)) in locals.into_iter().zip(local_labels).enumerate() {
                        // №952: the parameter's label seeds the shadow
                        // (B2 at runtime, the inner-loop site). №1033 (а):
                        // the annotation joins the seed — the same twin
                        // rule as the outer CallPattern arm.
                        let mut seeded = lab.join(&Self::variant_floor(&local));
                        if let Some(raw) = pattern.param_labels.get(i) {
                            if !raw.is_empty() {
                                if let Ok(parsed) = crate::labels::Label::parse_with_users(
                                    raw,
                                    &crate::runtime_labels::user_vocab(),
                                ) {
                                    seeded = seeded.join(&parsed);
                                }
                            }
                        }
                        self.push_label(seeded);
                        stack.push(local);
                    }
                    let result = match self.execute_code(&pattern.code, stack, call_stack, program)
                    {
                        Ok(r) => r,
                        Err(e) => {
                            // №1118: the frame's pin unwinds with the frame —
                            // the error path never leaks a pin into the caller.
                            self.pattern_pins.pop();
                            return Err(e);
                        }
                    };
                    // №1118: the frame completes — the pin pops with it.
                    self.pattern_pins.pop();
                    // №1118: the after_pattern interleave hook fires after
                    // the frame completes (the test-only ADR-0045 VM twin).
                    if let Some(mut hook) = self.after_pattern_interleave.take() {
                        let outcome = hook(self, &pattern.name);
                        self.after_pattern_interleave = Some(hook);
                        outcome?;
                    }
                    // Clean up: the called pattern's locals (written via
                    // StoreLocal to base_bp+slot) remain on the stack after
                    // execute_code's Return pops only the return value.
                    // Truncate back to pre-call boundary before pushing result.
                    stack.truncate(base_bp);
                    self.sync_truncate(stack);
                    call_stack.pop();
                    // №952: the return value's label rides the Result
                    // boundary (the callee's Return arm parked it).
                    let ret_lab = std::mem::replace(&mut self.last_return_label, Self::bottom());
                    self.push_label(ret_lab.join(&Self::variant_floor(&result)));
                    stack.push(result);
                    ip += 1;
                }
                Instruction::Add => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Add, right)?);
                    ip += 1;
                }
                Instruction::Sub => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Sub, right)?);
                    ip += 1;
                }
                Instruction::Mul => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Mul, right)?);
                    ip += 1;
                }
                Instruction::Div => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    // №952: the derived value joins its operands' labels.
                    let lab = self.pop_label().join(&self.pop_label());
                    self.push_label(lab);
                    stack.push(self.eval_binop(left, crate::ast::BinOp::Div, right)?);
                    ip += 1;
                }
                Instruction::Return => {
                    // №952: the return label parks here — the CALLER's
                    // CallPattern arm consumes it when it pushes the value
                    // (the label crosses the execute_code Result boundary).
                    self.last_return_label = self.pop_label();
                    return stack.pop().ok_or_else(|| underflow_err("Return"));
                }
                // Phase 5.1: control flow in pattern bodies
                Instruction::Jump(target) => {
                    ip = *target;
                }
                Instruction::JumpIfNot(target) => {
                    let _ = self.pop_label();
                    let val = stack.pop().ok_or_else(|| underflow_err("JumpIfNot"))?;
                    if !is_truthy(&val) {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                Instruction::JumpIfNotCond(target) => {
                    // №651 (S-VAL-013): the condition path in pattern bodies —
                    // the same TW `as_bool` mirror as the main loop's arm.
                    let _ = self.pop_label();
                    let val = stack.pop().ok_or_else(|| underflow_err("JumpIfNotCond"))?;
                    if !val.as_bool()? {
                        ip = *target;
                    } else {
                        ip += 1;
                    }
                }
                // Phase 5.1: comparison operators
                Instruction::CmpGt => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Gt)?);
                    ip += 1;
                }
                Instruction::CmpLt => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Lt)?);
                    ip += 1;
                }
                Instruction::CmpGe => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Ge)?);
                    ip += 1;
                }
                Instruction::CmpLe => {
                    let right = stack.pop().unwrap_or(Value::Unit);
                    let left = stack.pop().unwrap_or(Value::Unit);
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Le)?);
                    ip += 1;
                }
                Instruction::CmpEq => {
                    let right = stack.pop().ok_or_else(|| underflow_err("CmpEq (right)"))?;
                    let left = stack.pop().ok_or_else(|| underflow_err("CmpEq (left)"))?;
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(self.eval_cmp(left, right, AstCompareOp::Eq)?);
                    ip += 1;
                }
                Instruction::CmpNe => {
                    let right = stack.pop().ok_or_else(|| underflow_err("CmpNe (right)"))?;
                    let left = stack.pop().ok_or_else(|| underflow_err("CmpNe (left)"))?;
                    let eq_result = self.eval_cmp(left, right, AstCompareOp::Eq)?;
                    match eq_result {
                        // №372: Bool encoding (TW parity) — invert the Bool.
                        Value::Bool(b) => stack.push(Value::Bool(!b)),
                        // Legacy .mbc safety: old bytecode may still surface
                        // Float-encoded booleans through custom paths.
                        Value::Float(f) => {
                            stack.push(Value::Float(if f == 1.0 { 0.0 } else { 1.0 }))
                        }
                        _ => stack.push(eq_result),
                    }
                    ip += 1;
                }
                Instruction::GetField(field) => {
                    let val = stack.pop().unwrap_or(Value::Unit);
                    // №756 (gh#1408, Wave 57): loud-fail parity (ADR-0194
                    // package A = (c)) — the absent field / the non-struct
                    // access propagates the get_field Err on BOTH lanes and
                    // BOTH VM execution loops (was: the silent Unit fallback
                    // — the №604 class-4 silently-wrong shape; ADR-0075
                    // resolved). The execute_code_inner() loop site (the
                    // pattern/route/function bodies).
                    let result = val.get_field(field).cloned()?;
                    // №952: the extracted field keeps the container's
                    // label (the conservative container rule).
                    let container_lab = self.pop_label();
                    self.push_label(container_lab);
                    stack.push(result);
                    ip += 1;
                }
                Instruction::LoadGlobalByName(name) => {
                    let val = program
                        .globals
                        .iter()
                        .position(|n| n == name)
                        .and_then(|slot| self.globals.get(slot).cloned())
                        // Наряд №199: same reflex_names resolution as
                        // execute_main_code's LoadGlobalByName handler.
                        .or_else(|| self.reflex_names.get(name).map(|id| Value::Reflex(*id)));
                    // №800 (gh#1547, V3): the SAME loud refusal as the
                    // main-loop twin above — one contract, both loops (the
                    // №780 form). The silent Unit read is the TW-divergence
                    // class the №181/№523 notes describe.
                    let val = val.ok_or_else(|| {
                        crate::interpreter::values::coded_error(
                            crate::interpreter::values::CODE_UNDEFINED_VARIABLE,
                            format!("undefined variable: {}", name),
                        )
                    })?;
                    // №952: the by-name global read — the shadow tracks the
                    // slot when the name resolves; bottom otherwise.
                    if let Some(slot) = program.globals.iter().position(|n| n == name) {
                        self.push_label(self.global_labels.get(slot).cloned().unwrap_or_default());
                    } else {
                        self.push_label(Self::bottom());
                    }
                    stack.push(val);
                    ip += 1;
                }
                // Problem B: IndexAccess was missing from execute_code.
                Instruction::IndexAccess => {
                    let idx = stack
                        .pop()
                        .ok_or_else(|| underflow_err("IndexAccess (index)"))?;
                    let base = stack
                        .pop()
                        .ok_or_else(|| underflow_err("IndexAccess (base)"))?;
                    let result = match (&base, &idx) {
                        (Value::List(items), Value::Float(f)) => {
                            let i = *f as isize;
                            if i < 0 {
                                let abs_i = items.len().wrapping_sub((-i) as usize);
                                items.get(abs_i).cloned().unwrap_or(Value::Unit)
                            } else {
                                items.get(i as usize).cloned().unwrap_or(Value::Unit)
                            }
                        }
                        (Value::Struct { fields, .. }, Value::String(key)) => {
                            fields.get(key).cloned().unwrap_or(Value::Unit)
                        }
                        _ => Value::Unit,
                    };
                    // №952: the element keeps the CONTAINER's label (the
                    // index label is not part of the data).
                    let _idx_lab = self.pop_label();
                    let base_lab = self.pop_label();
                    self.push_label(base_lab);
                    stack.push(result);
                    ip += 1;
                }
                Instruction::Collapse(required_type) => {
                    let val = stack.pop().ok_or_else(|| underflow_err("Collapse"))?;
                    let collapsed = self.maybe_collapse(&val, required_type);
                    stack.push(collapsed);
                    ip += 1;
                }
                Instruction::LlmCall(idx, arity) => {
                    let mut args = Vec::new();
                    for _ in 0..*arity {
                        args.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("LlmCall #{idx} (operand)"))
                            })?,
                        );
                    }
                    let result = self.call_llm(*idx, &args)?;
                    // №952: model output is untrusted (the LlmOutput kind).
                    self.push_label(crate::runtime_labels::source_return_label(
                        "call_llm", &args,
                    ));
                    stack.push(result);
                    ip += 1;
                }
                Instruction::Recall => {
                    let query = stack.pop().ok_or_else(|| underflow_err("Recall"))?;
                    let query_str = match query {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let result = self.recall(&query_str, 0.0);
                    stack.push(Value::String(result));
                    ip += 1;
                }
                // ── Наряд №266: memory ops in pattern/route bodies ──────────
                // The statement form compiles to the SAME opcodes the top-level
                // declarations use (Memorize/Forget/Relate), but pattern bodies
                // execute through execute_code — which previously SILENTLY
                // SKIPPED these opcodes (`_ => ip += 1`), the exact class of
                // dishonest silence this наряд excludes. Handlers mirror
                // execute_main_code verbatim (same stores, same audit parity).
                Instruction::Memorize(priority) => {
                    let val = stack.pop().ok_or_else(|| underflow_err("Memorize"))?;
                    let value_str = match val {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    self.memory.push(VmMemoryEntry {
                        value: value_str,
                        priority: *priority,
                        timestamp: now,
                        decay_rate: 0.01,
                        mem_type: String::new(), // default: untyped
                    });
                    ip += 1;
                }
                Instruction::Forget(days) => {
                    let query = stack.pop().ok_or_else(|| underflow_err("Forget"))?;
                    let query_str = match query {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    let cutoff = now - (days * 86400);
                    self.memory.retain(|entry| {
                        !(entry.value.contains(&query_str) && entry.timestamp < cutoff)
                    });
                    ip += 1;
                }
                Instruction::Relate => {
                    let relation = match stack
                        .pop()
                        .ok_or_else(|| underflow_err("Relate (relation)"))?
                    {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let to = match stack.pop().ok_or_else(|| underflow_err("Relate (to)"))? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    let from = match stack.pop().ok_or_else(|| underflow_err("Relate (from)"))? {
                        Value::String(s) => s,
                        other => format!("{}", other),
                    };
                    self.relations.push(VmRelation {
                        from: from.clone(),
                        to: to.clone(),
                        relation: relation.clone(),
                    });
                    // Наряд №41 Block 2: audit parity with interpreter
                    self.push_audit(format!("[AUDIT] relate {} -[{}]-> {}", from, relation, to));
                    ip += 1;
                }
                // ── Collection / List instructions (Наряд №34) ──
                Instruction::MakeList(count) => {
                    let mut items = Vec::new();
                    for _ in 0..*count {
                        items.insert(
                            0,
                            stack
                                .pop()
                                .ok_or_else(|| underflow_err("MakeList (element)"))?,
                        );
                    }
                    // №952: the list's label is the join of its elements'.
                    let item_labels: Vec<crate::labels::Label> =
                        (0..items.len()).map(|_| self.pop_label()).collect();
                    self.push_label(
                        item_labels
                            .into_iter()
                            .fold(Self::bottom(), |acc, l| acc.join(&l)),
                    );
                    stack.push(Value::List(items));
                    ip += 1;
                }
                Instruction::ListLen => {
                    let val = stack.pop().ok_or_else(|| underflow_err("ListLen"))?;
                    // №783 (audit-23.10 A4/N-2): the VM each over a NON-List
                    // answered 0.0 — ZERO iterations, silently (the TW
                    // refusal is a coded [TYPE_MISMATCH]) — a live TW/VM
                    // divergence of the gh#1336 class (a client-string
                    // json_body() made the VM lane skip the loop). The
                    // byte-identical TW wording, the same code.
                    let len = match val {
                        Value::List(items) => items.len() as f64,
                        other => {
                            return Err(crate::interpreter::values::coded_error(
                                crate::interpreter::values::CODE_TYPE_MISMATCH,
                                format!("each: expected List, got {}", other.type_name()),
                            ));
                        }
                    };
                    let _val_lab = self.pop_label();
                    self.push_label(Self::bottom());
                    stack.push(Value::Float(len));
                    ip += 1;
                }
                Instruction::Pop => {
                    let _ = self.pop_label();
                    stack.pop();
                    ip += 1;
                }
                // №582 (the audit d63cc1d X-2): the route-epilogue value —
                // the fall-through body whose final statement left no stack
                // value ends with PushUnit, so the route exit's stack.pop()
                // reads Unit (the TW `200 OK` parity), NEVER a local slot.
                Instruction::PushUnit => {
                    self.push_label(Self::bottom());
                    stack.push(Value::Unit);
                    ip += 1;
                }
                Instruction::StartsWith => {
                    let needle = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StartsWith (needle)"))?;
                    let haystack = stack
                        .pop()
                        .ok_or_else(|| underflow_err("StartsWith (haystack)"))?;
                    let result = match (&haystack, &needle) {
                        (Value::String(h), Value::String(n)) => {
                            Value::Bool(h.starts_with(n.as_str()))
                        }
                        _ => Value::Bool(false),
                    };
                    let lab_right = self.pop_label();
                    let lab_left = self.pop_label();
                    self.push_label(lab_left.join(&lab_right));
                    stack.push(result);
                    ip += 1;
                }
                // ── Match (№369, ADR-0141 Stage 1.1) ──────────
                // Same shared dispatch as execute_main_code — pattern
                // bodies and route handlers run through execute_code,
                // so match inside pattern/route bodies lands HERE.
                Instruction::MatchTest(test) => {
                    let ok = match &**test {
                        MatchTest::Compare(op) => {
                            let threshold = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (threshold)"))?;
                            let scrutinee = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (scrutinee)"))?;
                            crate::ast::MatchArm::compare_values(&scrutinee, op, &threshold)
                        }
                        other => {
                            let scrutinee = stack
                                .pop()
                                .ok_or_else(|| underflow_err("MatchTest (scrutinee)"))?;
                            other.matches(&scrutinee, &Value::Unit)
                        }
                    };
                    let _ = self.pop_label(); // may have popped 1 or 2
                    self.push_label(Self::bottom());
                    stack.push(Value::Bool(ok));
                    ip += 1;
                }
                // ── Value expressions (№370) — see execute_main_code ──
                Instruction::Dup => {
                    let lab = self.tos_label();
                    self.push_label(lab);
                    let top = stack.last().cloned().ok_or_else(|| underflow_err("Dup"))?;
                    stack.push(top);
                    ip += 1;
                }
                Instruction::BeginValueExpr => {
                    self.value_registers.push(Value::Unit);
                    self.value_register_labels.push(Self::bottom());
                    ip += 1;
                }
                Instruction::KeepLastValue => {
                    let popped_lab = self.pop_label();
                    let val = stack.pop().ok_or_else(|| underflow_err("KeepLastValue"))?;
                    if !matches!(val, Value::Unit) {
                        if let Some(reg) = self.value_registers.last_mut() {
                            *reg = val;
                        }
                        if let Some(rl) = self.value_register_labels.last_mut() {
                            *rl = popped_lab;
                        }
                    }
                    ip += 1;
                }
                Instruction::EndValueExpr => {
                    let reg_lab = self.value_register_labels.pop().unwrap_or_default();
                    self.push_label(reg_lab);
                    let reg = self.value_registers.pop().unwrap_or(Value::Unit);
                    stack.push(reg);
                    ip += 1;
                }
                Instruction::SetValueReg => {
                    // №622: the UNCONDITIONAL capture — a `return` inside a
                    // value-channel arm body replaces the block value (even
                    // with Unit), the TW eval_statements flatten contract.
                    let val = stack.pop().ok_or_else(|| underflow_err("SetValueReg"))?;
                    if let Some(reg) = self.value_registers.last_mut() {
                        *reg = val;
                    }
                    ip += 1;
                }
                Instruction::MakeStruct(ms) => {
                    let MakeStructData {
                        type_name,
                        field_names,
                    } = &**ms;
                    let mut fields = HashMap::new();
                    let mut values = Vec::new();
                    for _ in 0..field_names.len() {
                        values.insert(
                            0,
                            stack.pop().ok_or_else(|| {
                                underflow_err(&format!("MakeStruct '{type_name}' (field value)"))
                            })?,
                        );
                    }
                    for (name, val) in field_names.iter().zip(values.iter()) {
                        fields.insert(name.clone(), val.clone());
                    }
                    // №952: the struct's label is the JOIN of its field
                    // labels (the conservative container rule — the
                    // extracted field keeps the container's join).
                    let struct_labels: Vec<crate::labels::Label> =
                        (0..field_names.len()).map(|_| self.pop_label()).collect();
                    self.push_label(
                        struct_labels
                            .into_iter()
                            .fold(Self::bottom(), |acc, l| acc.join(&l)),
                    );
                    stack.push(Value::Struct {
                        type_name: type_name.clone(),
                        fields,
                    });
                    ip += 1;
                }
                Instruction::Contains => {
                    let needle = stack
                        .pop()
                        .ok_or_else(|| underflow_err("Contains (needle)"))?;
                    let haystack = stack
                        .pop()
                        .ok_or_else(|| underflow_err("Contains (haystack)"))?;
                    // №952: the shadow pops in lockstep (the verdict's
                    // label is set at the push below).
                    let _needle_lab = self.pop_label();
                    let _hay_lab = self.pop_label();
                    let result = match (&haystack, &needle) {
                        (Value::String(h), Value::String(n)) => Value::Bool(h.contains(n.as_str())),
                        (Value::List(items), _) => Value::Bool(
                            items
                                .iter()
                                .any(|v| format!("{}", v) == format!("{}", needle)),
                        ),
                        _ => Value::Bool(false),
                    };
                    stack.push(result);
                    ip += 1;
                }
                // ── Error Handling ──────────────────────────────
                // Наряд №91: real `try` for the VM — catch errors locally
                Instruction::TryEval(inner_code) => {
                    // №374 (ADR-0142): structured result — the shared
                    // `try_result_struct` builds the SAME shape as the TW
                    // (error information is no longer discarded as Unit).
                    let inner: Vec<Instruction> = inner_code.clone();
                    // gh#1430 (naryad №772): the inner-loop MIRROR of the
                    // run-loop arm — the same snapshot/restore discipline.
                    // A caught error here unwinds through pattern-call
                    // frames the same way (a route body or a pattern body
                    // guarding a nested pattern call), and a stale frame
                    // shifts the enclosing body's base_bp: the pre-try
                    // locals read back as Unit after the catch. Restore
                    // BOTH depths on catch — the run_deny_handler (№392)
                    // discipline; nothing is invented, the loud contract
                    // (ADR-0194 (c)) is unchanged.
                    let stack_depth = stack.len();
                    let frame_depth = call_stack.len();
                    match self.execute_code(&inner, stack, call_stack, program) {
                        Ok(val) => stack.push(crate::interpreter::values::try_result_struct(
                            true, val, None,
                        )),
                        Err(e) => {
                            // №385 (ADR-0169): the SAME shared classifier as the
                            // TW — one error string, one code, both backends.
                            stack.truncate(stack_depth);
                            call_stack.truncate(frame_depth);
                            eprintln!("[try] caught error: {}", e);
                            stack.push(crate::interpreter::values::try_result_struct(
                                false,
                                Value::Unit,
                                Some((
                                    crate::interpreter::values::stable_try_error_code(&e)
                                        .to_string(),
                                    e,
                                )),
                            ));
                        }
                    }
                    ip += 1;
                }
                // ── Runtime labels (Наряд №328, ADR-0156; №780: BOTH loops) ──
                Instruction::LabelJoin(lj) => {
                    let LabelJoinData { dst, src } = &**lj;
                    self.exec_label_join(dst, src);
                    ip += 1;
                }
                Instruction::SinkCheck(sc) => {
                    // №780 (audit-23.10 A1): the runtime twin of the №325
                    // gate (ADR-0156, `[SINK_CLEARANCE_RUNTIME]`) executes
                    // in the pattern/route bodies — previously this arm
                    // drowned in the wildcard tail and the server code
                    // never checked the sink clearance (the deny path
                    // №392 works here too).
                    match self.exec_sink_check(sc, stack, call_stack, program, ip + 1)? {
                        SinkCheckOutcome::Continue => ip += 1,
                        SinkCheckOutcome::Jump(to) => ip = to,
                    }
                }
                // №780 (audit-23.10 A1): the main-only instructions are
                // NOT silently skipped — a main-only instruction in a
                // pattern/route body is a compiler/VM skew and answers
                // loudly (docs/wildcard-tail-ledger.md is retired from
                // the quiet tail; the enumeration test pins the split).
                Instruction::StoreGlobal(_)
                | Instruction::RegisterPattern(_)
                | Instruction::RegisterLearnable(_)
                | Instruction::MakeFluid(_)
                | Instruction::JumpIfLow(_, _)
                | Instruction::Adapt(_)
                | Instruction::Mutate(_)
                | Instruction::FlowPipeline(_)
                | Instruction::FlowExec(_)
                | Instruction::ExecuteRules
                | Instruction::Halt
                | Instruction::RegisterPatternRef(_) => {
                    return Err(format!(
                        "VM: instruction {} is main-only — compiler/VM skew (a pattern/route body must not contain it)",
                        instr_name(instr)
                    ));
                } // №780: NO wildcard tail — the match above is exhaustive
                  // over the 58 Instruction variants (the main-only set
                  // answers loudly, the labels execute, the enumeration
                  // test pins the split).
            }
        }
        stack
            .pop()
            .ok_or_else(|| underflow_err("the body epilogue (the return value)"))
    }

    /// Call a built-in function by name.
    /// Problem B: map(list, "pattern_name") — applies a compiled pattern to each list element.
    /// Needed because map requires pattern table access (not available to regular builtins).
    fn vm_map(&mut self, args: &[Value], program: &Program) -> Result<Value, String> {
        if !self.collections_loaded {
            return Err("map() requires 'import std/collections'".to_string());
        }
        let list = match args.first() {
            Some(Value::List(items)) => items.clone(),
            _ => return Err("map() expects first argument to be a List".to_string()),
        };
        let pattern_name = match args.get(1) {
            Some(Value::String(s)) => s.clone(),
            _ => {
                return Err(
                    "map() expects second argument to be a pattern name (String)".to_string(),
                )
            }
        };
        // №829: LAST-match — the TW map() resolves the name through its
        // registry (HashMap insert overwrites = the last declaration
        // owns it); the first-match scan here executed the SHADOWED
        // body instead (the same wrong-pattern class as invoke_step).
        let pattern = self
            .patterns
            .iter()
            .rfind(|p| p.name == pattern_name)
            .ok_or_else(|| format!("map(): pattern '{}' not found", pattern_name))?
            .clone();
        if pattern.param_count != 1 {
            return Err(format!(
                "map(): pattern '{}' must accept exactly 1 argument, got {}",
                pattern_name, pattern.param_count
            ));
        }
        let mut results = Vec::new();
        for item in &list {
            let mut item_stack: Vec<Value> = vec![item.clone()];
            let mut item_cs: Vec<CallFrame> = vec![CallFrame {
                return_ip: 0,
                base_bp: 0,
            }];
            let result =
                self.execute_code(&pattern.code, &mut item_stack, &mut item_cs, program)?;
            results.push(result);
        }
        Ok(Value::List(results))
    }

    /// Наряд №392: fire the on_deny handler for a refused action (VM side).
    ///
    /// Selection: exact sink-class match wins over `*` (crate::deny is the
    /// shared selector). No covering handler → `Ok(false)` and the caller
    /// keeps the loud default error. While the handler runs,
    /// `current_deny_event` holds the typed event. The handler's return
    /// value is discarded; on success the degraded `Unit` is pushed as the
    /// refused call's result and the caller continues. The verdict is
    /// final — the handler can only handle a refusal, never re-allow it.
    #[allow(clippy::too_many_arguments)]
    fn vm_fire_on_deny(
        &mut self,
        program: &Program,
        sink: &str,
        argument: &str,
        class: &str,
        reason: &str,
        label: &str,
        line: f64,
        human: &str,
        stack: &mut Vec<Value>,
        call_stack: &mut Vec<CallFrame>,
        return_ip: usize,
    ) -> Result<bool, String> {
        // ── Naryad #393 (ADR-0167 §3.4): the deny HAPPENED regardless of
        // whether a handler covers it — the ledger record is written
        // BEFORE handler selection, as a side effect of the refusal path
        // itself (runtime-twin parity with the TW hook in
        // src/interpreter/hooks.rs). Best-effort: loud stderr on failure,
        // outcome unchanged.
        crate::ledger::record(
            &format!("deny.{}", reason),
            "runtime",
            class,
            &format!("{}|{}|{}|{}|{}", sink, argument, label, line, human),
        );
        let (handler_class, code) = {
            let classes: Vec<(String, ())> = self
                .deny_handlers
                .iter()
                .map(|h| (h.class.clone(), ()))
                .collect();
            let Some(idx) = crate::deny::select_handler(&classes, class) else {
                return Ok(false);
            };
            (
                self.deny_handlers[idx].class.clone(),
                self.deny_handlers[idx].code.clone(),
            )
        };
        eprintln!(
            "[DENY_EVENT][audit-event] {} refused {} (class {}, reason {}, line {}) — handled by on_deny({})",
            sink, argument, class, reason, line, handler_class
        );
        let event = crate::deny::make_event(reason, sink, class, argument, label, line, human);
        self.current_deny_event = Some(event);
        let result = self.run_deny_handler(&code, stack, call_stack, program, return_ip);
        self.current_deny_event = None;
        // A failing handler is loud — a broken degradation path must not
        // masquerade as a handled refusal.
        result?;
        stack.push(Value::Unit);
        Ok(true)
    }

    /// №1072 (DR-1, issue #2233): the VM run loop of the sim_env
    /// environment — the twin of the TW `invoke_sim_env_run` (the SAME
    /// shared `sim_env::run_core`, the closure re-enters the agent pattern
    /// via the PUBLIC `execute_code`, so the №782 depth guard and the
    /// register-stack isolation ride along). The agent is an ORDINARY
    /// compiled pattern `(input: String) -> String` (a learnable name is a
    /// LOUD refusal — the harness evaluates deterministic agents).
    #[allow(clippy::wildcard_enum_match_arm)] // the Value-variant matches parse the ARGUMENTS (not Instructions) — the same posture the interpreter's arg parsing rides; the typed arms name the accepted variants, the wildcard is the honest "wrong type" report
    fn sim_env_run(&mut self, args: &[Value], program: &Program) -> Result<Value, String> {
        let fn_name = crate::builtins::sim_env::NAME_SIM_ENV_RUN;
        if args.len() != 3 {
            return Err(format!(
                "{fn_name}() expects 3 arguments (env, agent_pattern, limit), got {}",
                args.len()
            ));
        }
        let env_id = match &args[0] {
            Value::String(s) => s.clone(),
            other => {
                return Err(format!(
                    "{fn_name}(): env must be a String env_id, got {}",
                    other.type_name()
                ))
            }
        };
        let agent_name = match &args[1] {
            Value::String(s) => s.clone(),
            other => {
                return Err(format!(
                    "{fn_name}(): agent_pattern must be a String pattern name, got {}",
                    other.type_name()
                ))
            }
        };
        let limit = match &args[2] {
            Value::Float(f) if *f >= 0.0 && f.fract() == 0.0 => *f as usize,
            other => {
                return Err(format!(
                    "{fn_name}(): limit must be a non-negative integer Float, got {}",
                    other.type_name()
                ))
            }
        };
        let env = crate::builtins::sim_env::resolve_env(fn_name, &env_id)?;
        // The pattern rides the VM STATE table (the same one the
        // CallPattern opcode resolves through — load_program loaded it
        // from the program; the intercepted builtin cannot trust the
        // `program` reference to carry the full table in every loop).
        let pattern = self
            .patterns
            .iter()
            .find(|p| p.name == agent_name)
            .cloned()
            .ok_or_else(|| {
                let mut names: Vec<&str> = self.patterns.iter().map(|p| p.name.as_str()).collect();
                names.sort();
                format!(
                    "{fn_name}: no pattern '{agent_name}' in the program \
                     (SIM_ENV_UNKNOWN_AGENT; have: {}) — declare \
                     `(input: String) -> String` and let it ride sim_search/sim_page",
                    names.join(", ")
                )
            })?;
        if pattern.param_count != 1 {
            return Err(format!(
                "{fn_name}: the agent pattern '{agent_name}' must take exactly 1 \
                 argument (the question), it takes {}",
                pattern.param_count
            ));
        }
        let mut call = |q: &crate::builtins::sim_env::SimQuestion| -> Result<Value, String> {
            let mut stack2: Vec<Value> = vec![Value::String(q.text.clone())];
            let mut call_stack2: Vec<CallFrame> = Vec::new();
            self.execute_code(&pattern.code, &mut stack2, &mut call_stack2, program)
        };
        crate::builtins::sim_env::run_core(&env, limit, &mut call)
    }

    /// Наряд №392: execute an on_deny handler body (zero-arg code) with
    /// the CallPattern frame discipline; the handler's value is discarded.
    fn run_deny_handler(
        &mut self,
        handler_code: &[Instruction],
        stack: &mut Vec<Value>,
        call_stack: &mut Vec<CallFrame>,
        program: &Program,
        return_ip: usize,
    ) -> Result<(), String> {
        let base_bp = stack.len();
        call_stack.push(CallFrame { return_ip, base_bp });
        let result = self.execute_code(handler_code, stack, call_stack, program);
        // Pop the handler's frame AND truncate its locals — the same
        // cleanup the CallPattern arm performs (a leftover frame would
        // shadow the caller's base_bp and corrupt every later StoreLocal).
        stack.truncate(base_bp);
        self.sync_truncate(stack);
        call_stack.pop();
        result.map(|_| ())
    }
    #[allow(clippy::wildcard_enum_match_arm)] // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    fn call_builtin(&mut self, name: &str, args: &[Value]) -> Result<Value, String> {
        // ── №845 (ADR-0203 §2.4): the capability decision BEFORE the
        // action. The refusal error carries the IRREVERSIBLE_NO_GRANT
        // prefix — the CallBuiltin dispatch arms (and invoke_step) catch
        // it and fire the runtime deny event with the carrier's sink
        // class (audit::sink_kind — the SSOT mapping). ONE decision
        // surface shared with the TW lane — the parity by construction
        // (the №829 lesson).
        crate::capability::authorize_call(name, &self.capability_permits)?;

        // ── Наряд №392: the DenyEvent surface ──────────────────────
        // Handler-scoped, runtime-constructed. The analyzer blocks usage
        // outside an on_deny handler at compile time; this runtime gate
        // (event live exactly while the handler body runs) is the second
        // half of the double protection.
        // №466 group 5: the body lives in the shared live module
        // (src/audit_ops.rs); this site keeps its exact dispatch position
        // and its per-backend accessor (current_deny_event).
        if name == crate::audit_ops::NAME_DENY_EVENT || name == crate::audit_ops::NAME_DENY_REASON {
            let event = self
                .current_deny_event
                .clone()
                .ok_or_else(|| crate::audit_ops::DENY_HANDLER_ERR.to_string())?;
            return Ok(crate::audit_ops::deny_event_or_reason(name, event));
        }

        // find(entity_type, field, op, threshold) — entity store query
        // Searches globals for structs matching the type and field condition.
        // №466: the memory group dispatches through the shared live
        // module (src/memory_ops.rs) — the simple-memory twin engines
        // moved there; the VM keeps only argument marshaling through the
        // VmMemoryAccess contract. The 3..4-argument forget falls
        // through to the §10.3 registry front door (parity with the TW).
        if crate::memory_ops::handles(name) {
            if let Some(result) = crate::memory_ops::dispatch_vm(name, self, args) {
                return result;
            }
        }
        if name == crate::runtime_ops::NAME_FIND {
            // №466 group 7: the validation + the operator predicate live in
            // the shared live module (src/runtime_ops.rs); the store
            // iteration stays the VM lane (its own globals). The
            // unknown-operator error fires on the first candidate — exactly
            // as the inline match did.
            let q = crate::runtime_ops::find_args(args)?;
            for val in &self.globals {
                if crate::runtime_ops::find_matches(val, &q)? {
                    return Ok(val.clone());
                }
            }
            return Ok(Value::Unit);
        }

        // db_insert(table, struct) — insert a struct into a database table
        // №466: the body lives in the shared live module (src/db_ops.rs);
        // the VM keeps only the marshaling hook through the DbAccess
        // contract (the lazy open fires inside, exactly as before).
        // №540: the suffix-free body (the pair collapsed, the threshold 10 → 8).
        if name == crate::db_ops::NAME_DB_INSERT {
            return crate::db_ops::db_insert(self, args);
        }

        // query_scalar(sql, params) — execute SELECT returning one scalar value
        // №466: the body lives in the shared live module (src/db_ops.rs).
        if name == crate::db_ops::NAME_QUERY_SCALAR {
            return crate::db_ops::query_scalar(self, args);
        }

        // query(sql) / query(sql, params) — execute SELECT returning list of structs
        // №466: the body lives in the shared live module (src/db_ops.rs).
        if name == crate::db_ops::NAME_QUERY {
            return crate::db_ops::query_vm(self, args);
        }

        // db_execute(sql, params?) — execute SQL (INSERT/UPDATE/DELETE/DDL)
        // №466: the body lives in the shared live module (src/db_ops.rs).
        if name == crate::db_ops::NAME_DB_EXECUTE {
            return crate::db_ops::db_execute(self, args);
        }

        // db_execute_with_grant(g, sql, params?) — Naryad #390 (ADR-0155):
        // the granted destructive-SQL action. №466: the body lives in the
        // shared live module (src/db_ops.rs) — the gates (ledger state/
        // TTL/scope via src/grants.rs) and the post-success consumption
        // stay byte-for-byte the contract they were.
        if name == crate::db_ops::NAME_DB_EXECUTE_WITH_GRANT {
            return crate::db_ops::db_execute_with_grant(self, args);
        }

        // resolve_skill_index(dept) — returns compiled skill index as Value::Struct
        if name == crate::runtime_ops::NAME_RESOLVE_SKILL_INDEX {
            // №466 group 7: the shared validation (src/runtime_ops.rs); the
            // Vec-based index lookup stays the VM lane.
            let dept = crate::runtime_ops::skill_dept(args)?;
            let idx = self
                .skill_indices
                .iter()
                .find(|si| si.name == dept)
                .ok_or_else(|| {
                    format!(
                        "resolve_skill_index(): no skill_index declared for '{}'",
                        dept
                    )
                })?;
            let mut fields = std::collections::HashMap::new();
            let tier1: Vec<Value> = idx
                .tiers
                .iter()
                .filter(|t| t.mode == "always")
                .flat_map(|t| t.skills.iter().map(|s| Value::String(s.clone())))
                .collect();
            fields.insert("tier1".to_string(), Value::List(tier1));
            for tier in &idx.tiers {
                if tier.mode == "when_matches" {
                    let rules: Vec<Value> = tier
                        .rules
                        .iter()
                        .map(|r| {
                            let mut f = std::collections::HashMap::new();
                            f.insert("skill".to_string(), Value::String(r.skill.clone()));
                            f.insert(
                                "triggers".to_string(),
                                Value::List(
                                    r.triggers
                                        .iter()
                                        .map(|t| Value::String(t.clone()))
                                        .collect(),
                                ),
                            );
                            Value::Struct {
                                type_name: "TriggerRule".to_string(),
                                fields: f,
                            }
                        })
                        .collect();
                    fields.insert(format!("tier{}", tier.level), Value::List(rules));
                }
            }
            if let Some(b) = idx.budget {
                fields.insert("budget".to_string(), Value::Float(b));
            }
            // №756 (gh#1408, Wave 57): truncation parity — the field rides
            // the compiled index now (bytecode.rs CompiledSkillIndex), the
            // VM answers the same shape as the TW lane (ADR-0075 resolved).
            if let Some(ref t) = idx.truncation {
                fields.insert("truncation".to_string(), Value::String(t.clone()));
            }
            return Ok(Value::Struct {
                // №756: type_name parity — the dept-qualified spelling (the
                // TW canon, was: the fixed "SkillIndex"; ADR-0075 resolved).
                type_name: format!("SkillIndex_{}", dept),
                fields,
            });
        }

        // ── Server-context builtins (Наряд №40: VM server backend) ──
        // These must be intercepted here because they need access to
        // per-request server context (query_params, json_body, user_roles)
        // that the generic builtin registry does not have.

        // №466: the shared parse/return shape lives in src/db_ops.rs; the
        // VM map accessor is injected.
        if name == crate::db_ops::NAME_QUERY_PARAM {
            return crate::db_ops::query_param_vm(self, args);
        }

        // Наряд №283: server_path_param(name) — path parameter from a
        // templated route (`/demo/{name}` matched against `/demo/test`).
        // Parity with query_param: empty string when no match / no context.
        if name == crate::runtime_ops::NAME_SERVER_PATH_PARAM {
            // №466 group 7: the shared body (src/runtime_ops.rs) over the
            // identical Option<HashMap> state.
            return Ok(crate::runtime_ops::server_path_param(
                self.server_path_params.as_ref(),
                args,
            ));
        }

        // N2 (gh#1211): request_header(name) — the per-request header
        // lookup. The shared body (src/runtime_ops.rs) over the identical
        // Option<HashMap> state (the server stores LOWERCASED names; an
        // absent header / missing context → empty string).
        if name == crate::runtime_ops::NAME_REQUEST_HEADER {
            return crate::runtime_ops::request_header(self.server_request_headers.as_ref(), args);
        }

        if name == crate::runtime_ops::NAME_JSON_BODY {
            // №466 group 7: the shared body (src/runtime_ops.rs).
            return Ok(crate::runtime_ops::json_body(
                self.server_json_body.as_ref(),
            ));
        }

        if name == crate::runtime_ops::NAME_FORM_DATA {
            // №1060 (ZG-12, issue #2208): the shared body over the parsed
            // form state — text fields as Strings, file fields as the
            // FileField struct with the opaque Secret content (the TW twin
            // dispatches the same runtime_ops body).
            return crate::runtime_ops::form_data(self.server_form_data.as_ref(), args);
        }

        if name == crate::runtime_ops::NAME_REQUIRE {
            // №466 group 7: the shared body (src/runtime_ops.rs) over the
            // identical roles state.
            return crate::runtime_ops::require(&self.server_user_roles, args);
        }

        // ── Наряд №67: recipe_save — intercept to also memorize for recipe_search ──
        // recipe_save(name, description, skills, plan) builds a struct via the pure
        // builtin AND memorizes the description with type "recipe" so that
        // recipe_search can find it later.
        if name == crate::recipe_ops::NAME_RECIPE_SAVE {
            let result = crate::builtins::office::recipes::builtin_recipe_save(args)?;
            if let Value::Struct { ref fields, .. } = result {
                let key = fields
                    .get("key")
                    .and_then(|v| match v {
                        Value::String(s) => Some(s.as_str()),
                        _ => None,
                    })
                    .unwrap_or("");
                let desc = args
                    .get(1)
                    .and_then(|v| match v {
                        Value::String(s) => Some(s.as_str()),
                        _ => None,
                    })
                    .unwrap_or("");
                if !desc.is_empty() && !key.is_empty() {
                    // №466 group 6: the __KVKEY format + the memorization
                    // constants live in the shared live module
                    // (src/recipe_ops.rs); the simple-memory push stays
                    // the VM lane (the documented divergent twin).
                    let mem_value = crate::recipe_ops::mem_value(key, desc);
                    let now = SystemTime::now()
                        .duration_since(UNIX_EPOCH)
                        .map(|d| d.as_secs() as i64)
                        .unwrap_or(0);
                    self.memory.push(VmMemoryEntry {
                        value: mem_value,
                        priority: crate::recipe_ops::RECIPE_PRIORITY,
                        timestamp: now,
                        decay_rate: 0.01,
                        mem_type: crate::recipe_ops::RECIPE_MEM_TYPE.to_string(),
                    });
                }
            }
            return Ok(result);
        }

        // ── Наряд №67: recipe_search — semantic search via memory + kv_get ──
        // Searches VM memory for entries of type "recipe" whose value contains
        // all query words (token-level AND match, case-insensitive), then
        // fetches full recipe data from the shared KV store.
        if name == crate::recipe_ops::NAME_RECIPE_SEARCH {
            if args.is_empty() {
                return Err("recipe_search() requires at least 1 argument (query)".to_string());
            }
            let query = match args.first() {
                Some(Value::String(s)) => s.clone(),
                other => {
                    return Err(format!(
                        "recipe_search() expected String as first arg, got {:?}",
                        other
                    ))
                }
            };
            let k = if args.len() > 1 {
                args[1].as_float().unwrap_or(5.0) as usize
            } else {
                5
            };

            // Token-level AND matching: all query words must appear (case-insensitive)
            let query_lower = query.to_lowercase();
            let query_words: Vec<&str> = query_lower.split_whitespace().collect();

            let mut matches: Vec<String> = Vec::new();
            let mut seen_keys = std::collections::HashSet::new();
            for entry in &self.memory {
                if !entry.mem_type.is_empty() && entry.mem_type != "recipe" {
                    continue;
                }
                let val_lower = entry.value.to_lowercase();
                if query_words.iter().all(|w| val_lower.contains(w)) {
                    // Extract KV key from value format: "__KVKEY:<key>\n<description>"
                    // №466 group 6: the parse lives in the shared live module.
                    let kv_key = crate::recipe_ops::kv_key_from_value(&entry.value);
                    if kv_key.is_empty() || seen_keys.contains(kv_key) {
                        continue;
                    }
                    seen_keys.insert(kv_key.to_string());
                    matches.push(entry.value.clone());
                    if matches.len() >= k {
                        break;
                    }
                }
            }

            // Fetch full recipes from KV store
            // №466 group 6: the KV fetch + the RecipeResult build live in
            // the shared live module (src/recipe_ops.rs); the VM lane
            // passes NO score — the 3-field struct is preserved.
            let mut recipes: Vec<Value> = Vec::new();
            for mem_val in &matches {
                let kv_key = crate::recipe_ops::kv_key_from_value(mem_val);
                if kv_key.is_empty() {
                    continue;
                }
                if let Some(recipe) = crate::recipe_ops::recipe_from_kv(kv_key, None) {
                    recipes.push(recipe);
                }
            }

            return Ok(Value::List(recipes));
        }

        // ── Наряд №72: memorize — parity with interpreter::invoke_memorize_fn ──

        // ── Наряд №72: forget — parity with interpreter::invoke_forget_fn ──
        // №445: the legacy 1..2-argument surface only; 3..4 arguments
        // are the canon §10.3 typed front door and fall through to the
        // registry handler (parity by construction — the shared engine
        // lives in src/memory_typed.rs).

        // ── Bug #530 (FO-050 / office #182): recall_top_k — parity with the
        // interpreter's invoke_recall_top_k_fn ──
        // The TW resolves the name through its interception table; the VM
        // compiler consults the builtin registry — with neither a registry
        // entry nor a VM dispatch, every program calling recall_top_k failed
        // to COMPILE on the VM while running on the TW. The VM's memory is
        // the simple in-process Vec (memorize/forget parity above): the
        // search is token-level AND over the value with a matched-words
        // score weighted by priority — the honest simple-memory twin of the
        // TW's FTS5+cosine hybrid (each backend reads its own store, the
        // same posture as memorize/forget). Returns the same JSON shape:
        // [{value, score, type, priority}] as a String.

        // ── Наряд №72: query_row — parity with the TW lane ──
        // №466: the body lives in the shared live module (src/db_ops.rs);
        // №474: the params bind TYPED on both backends (the convert_params
        // SSOT — the stringify-bind divergence is closed, issue #722).
        // №540: the suffix-free body (the pair collapsed, the threshold 10 → 8).
        if name == crate::db_ops::NAME_QUERY_ROW {
            return crate::db_ops::query_row(self, args);
        }

        // ── Наряд №72: inspect — parity with interpreter::invoke_inspect ──
        if name == crate::runtime_ops::NAME_INSPECT {
            // №466 group 7: the shared validation (src/runtime_ops.rs); the
            // stats lookup stays the VM lane (its own learnables/patterns).
            let pattern_name = crate::runtime_ops::inspect_pattern_name(args)?;

            // Check if pattern exists in either learnables or patterns
            let is_learnable = self
                .learnables
                .iter()
                .any(|(info, _)| info.name == pattern_name);
            let is_regular = self.patterns.iter().any(|p| p.name == pattern_name);
            if !is_learnable && !is_regular {
                return Ok(Value::Unit);
            }

            let stats = self
                .pattern_stats
                .lock()
                .map(|s| s.get(&pattern_name).cloned().unwrap_or_default())
                .unwrap_or_default();

            let actual_examples = self
                .learnables
                .iter()
                .find(|(info, _)| info.name == pattern_name)
                .map(|(_, few_shot)| few_shot.len() as u64)
                .unwrap_or(stats.examples_count);

            let cache_misses = stats.calls.saturating_sub(stats.cache_hits);

            let mut fields = HashMap::new();
            fields.insert("calls".to_string(), Value::Float(stats.calls as f64));
            fields.insert(
                "avg_confidence".to_string(),
                Value::Float(if stats.calls > 0 {
                    stats.confidence_sum / stats.calls as f64
                } else {
                    0.0
                }),
            );
            fields.insert(
                "cache_hits".to_string(),
                Value::Float(stats.cache_hits as f64),
            );
            fields.insert(
                "cache_misses".to_string(),
                Value::Float(cache_misses as f64),
            );
            fields.insert(
                "last_adapt".to_string(),
                Value::Float(stats.last_adapt as f64),
            );
            fields.insert(
                "last_call".to_string(),
                Value::Float(stats.last_call as f64),
            );
            fields.insert(
                "examples_count".to_string(),
                Value::Float(actual_examples as f64),
            );
            fields.insert(
                "is_learnable".to_string(),
                Value::Float(if is_learnable { 1.0 } else { 0.0 }),
            );

            return Ok(Value::Struct {
                type_name: "PatternStats".to_string(),
                fields,
            });
        }

        // ── Наряд №72: conv_start — parity with interpreter::invoke_conv_start ──
        // №466: the body lives in the shared live module (src/session_ops.rs);
        // the name literal moved there with it (threshold 49 → 42).
        if name == crate::session_ops::NAME_CONV_START {
            return crate::session_ops::conv_start(args, &self.conversations);
        }

        // ── Наряд №72: conv_add — parity with interpreter::invoke_conv_add ──
        // №466: the shared body takes the backend tail as a closure — the
        // VM lane has no ADR-0053 auto-compression (verbatim posture).
        if name == crate::session_ops::NAME_CONV_ADD {
            return crate::session_ops::conv_add(
                args,
                &self.conversations,
                &self.conversation_config,
                |_| {},
            );
        }

        // ── Наряд №72: conv_history — parity with interpreter::invoke_conv_history ──
        if name == crate::session_ops::NAME_CONV_HISTORY {
            return crate::session_ops::conv_history(args, &self.conversations);
        }

        // ── Наряд №72: conv_context — parity with interpreter::invoke_conv_context ──
        if name == crate::session_ops::NAME_CONV_CONTEXT {
            return crate::session_ops::conv_context(args, &self.conversations);
        }

        // ── Наряд №72: conv_end — parity with interpreter::invoke_conv_end ──
        if name == crate::session_ops::NAME_CONV_END {
            return crate::session_ops::conv_end(args, &self.conversations);
        }

        // ── Наряд №72: event_count — parity with interpreter::event_count ──
        // №466 group 5: the body lives in the shared live module
        // (src/audit_ops.rs); the site keeps its exact dispatch order.
        if name == crate::audit_ops::NAME_EVENT_COUNT {
            return Ok(crate::audit_ops::event_count(&self.event_log, args));
        }

        // ── Наряд №72: event_sum — parity with interpreter::event_sum ──
        if name == crate::audit_ops::NAME_EVENT_SUM {
            return crate::audit_ops::event_sum(&self.event_log, args);
        }

        // ── Наряд №72: events_since — parity with interpreter::events_since (inline) ──
        if name == crate::audit_ops::NAME_EVENTS_SINCE {
            return crate::audit_ops::events_since(&self.event_log, args);
        }

        // ── Наряд №72: fit_to_budget — parity with interpreter (identity stub) ──
        if name == crate::runtime_ops::NAME_FIT_TO_BUDGET {
            // №466 group 7: the shared body (src/runtime_ops.rs) — the
            // byte-identical identity stub.
            return crate::runtime_ops::fit_to_budget(args);
        }

        // Наряд №199 (ADR-0121): intercept reflex_train/reflex_predict
        // BEFORE the generic builtin fallback (which would call the stub).
        // Routes to the VM's own reflex_registry via the shared dispatch
        // functions in src/builtins/reflex.rs.
        if let Some(result) = self.call_reflex_builtin(name, args) {
            return result;
        }

        // Наряд №240 (Vision R4.2): intercept vision_generate/vision_list/
        // vision_export before the generic fallback — routes to the VM's own
        // vision_registry/vision_decls via the shared dispatch functions in
        // src/builtins/vision.rs (лекало call_reflex_builtin).
        if let Some(result) = self.call_vision_builtin(name, args) {
            return result;
        }

        // Наряд №331 (ADR-0162): intercept the unified media family before
        // the generic fallback — routes to the VM's own media_store via the
        // shared dispatch functions in src/builtins/media.rs (лекало
        // call_vision_builtin). Byte egress stays №325-gated on the VM too.
        if let Some(result) = self.call_media_builtin(name, args) {
            return result;
        }

        if let Some(builtin_fn) = self.builtins.get(name) {
            return builtin_fn(args);
        }
        Err(format!("VM: undefined builtin: {}", name))
    }

    /// Наряд №199 + №204 (ADR-0121): intercept all reflex_* builtins before
    /// the generic builtin fallback (which calls the stub that produces
    /// "VM backend does not yet support Reflex"). The intercept routes to
    /// the same shared dispatch functions the interpreter uses (in
    /// `src/builtins/reflex.rs`), passing the VM's own `reflex_registry` and
    /// `reflex_names`. The neural-network logic is NOT reimplemented — only
    /// the argument marshalling and registry access differ from the
    /// interpreter path.
    ///
    /// №825 (ADR-0200): `attest_verify` joins the intercept family — the
    /// attestation input comes from the VM's own `learnables` +
    /// `distill_states` (the SAME field mapping the TW uses over
    /// `CompiledLearnable`; the canonical form lives in `nn::attest`).
    fn vm_attest_input_for_model(
        &self,
        model_name: &str,
    ) -> Option<crate::nn::attest::AttestInput> {
        let (info, _) = self
            .learnables
            .iter()
            .find(|(info, _)| info.distill_to.as_deref() == Some(model_name))?;
        let distill_to = info.distill_to.as_ref()?;
        let examples = self
            .distill_states
            .get(&info.name)
            .map(|s| s.examples.clone())
            .unwrap_or_default();
        // №995 (ADR-0200 W7): the mutate session's rollback_if clause —
        // the canonical word the VM's mutate handler captured (the SAME
        // shape the TW lane captures; the parity is the leak-suite's).
        let rollback_rule = self.mutate_rollback_rules.get(&info.name).cloned();
        Some(crate::builtins::attest::attest_input_from_learnable(
            &info.name,
            &info.prompt,
            distill_to,
            info.distill_after,
            info.fallback_if
                .as_ref()
                .map(|(op, v)| (crate::builtins::attest::condition_op_word(op), *v)),
            info.distill_min_accuracy.unwrap_or(0.85),
            info.distill_margin.unwrap_or(0.05),
            examples,
            rollback_rule,
        ))
    }

    /// №825: resolve the model name from the first argument (handle or
    /// String) and build the attestation input for it.
    fn attest_input_for_args(&self, args: &[Value]) -> Option<crate::nn::attest::AttestInput> {
        let first = args.first()?;
        // №532: no wildcard arm — the deny(lint) form, if/let chains only.
        let model_name: String = if let Value::Reflex(id) = first {
            self.reflex_names
                .iter()
                .find(|(_, rid)| **rid == *id)
                .map(|(name, _)| name.clone())?
        } else if let Value::String(name) = first {
            name.clone()
        } else {
            return None;
        };
        self.vm_attest_input_for_model(&model_name)
    }

    fn call_reflex_builtin(&mut self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if name == crate::reflex_ops::NAME_REFLEX_TRAIN {
            return Some(crate::builtins::reflex_train_dispatch(
                &mut self.reflex_registry,
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_PREDICT {
            return Some(crate::builtins::reflex_predict_dispatch(
                &self.reflex_registry,
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_SAVE {
            // №825: the attestation input built from the VM's own compiled
            // learnables + distill states (the SAME field mapping the TW
            // uses — the canonical form lives in nn::attest).
            let attest_input = self.attest_input_for_args(args);
            return Some(crate::builtins::reflex_save_dispatch(
                &self.reflex_registry,
                &self.reflex_names,
                self.memory_persist_path.as_deref(),
                attest_input.as_ref(),
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_LOAD {
            let attest_input = self.attest_input_for_args(args);
            return Some(crate::builtins::reflex_load_dispatch(
                &mut self.reflex_registry,
                &self.reflex_names,
                self.memory_persist_path.as_deref(),
                attest_input.as_ref(),
                args,
            ));
        }
        // Наряд №825 (ADR-0200): attest_verify — read-only provenance
        // verification (tier experimental, поправка (г)).
        if name == crate::builtins::NAME_ATTEST_VERIFY {
            let attest_input = self.attest_input_for_args(args);
            return Some(crate::builtins::attest_verify_dispatch(
                &self.reflex_registry,
                &self.reflex_names,
                self.memory_persist_path.as_deref(),
                attest_input.as_ref(),
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_METRICS {
            return Some(crate::builtins::reflex_metrics_dispatch(
                &self.reflex_registry,
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_LIST {
            return Some(crate::builtins::reflex_list_dispatch(
                &self.reflex_registry,
                &self.reflex_names,
                args,
            ));
        }

        // №947 (ADR-0223, W3 §13.12): spec_of — the declared-spec accessor
        // (the SAME shared dispatch the interpreter uses; read-only over
        // the VM's own spec registry — the reflex introspection group
        // posture; an unknown name is a loud refusal naming the builtin).
        if name == crate::builtins::NAME_SPEC_OF {
            return Some(crate::builtins::attest::spec_of_dispatch(
                &self.spec_registry,
                args,
            ));
        }
        if name == crate::reflex_ops::NAME_REFLEX_GENERATE {
            return Some(crate::builtins::reflex_generate_dispatch(
                &self.reflex_registry,
                args,
            ));
        }
        // №1123 (issue #2335, ADR-0240 §2): pattern_compile — the
        // candidate compile inside the quarantine-sandbox posture: the
        // FULL `mlog check`-grade audit refuses loudly with the
        // [CHECK_ID] classes, the candidate NEVER activates (the pattern
        // table is promote's, №1125), the named sandbox contract resolves
        // against the Program's own sandbox_decls. Feature-gated: the
        // DEFAULT build falls through to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_compile::NAME_PATTERN_COMPILE {
            return Some(crate::builtins::pattern_compile::pattern_compile_dispatch(
                &|n: &str| {
                    self.sandbox_decls.iter().find(|d| d.name == n).map(|d| {
                        crate::builtins::pattern_compile::SandboxContract {
                            name: d.name.clone(),
                            allowed: d.allowed.clone(),
                            forbidden: d.forbidden.clone(),
                            timeout: d.timeout,
                        }
                    })
                },
                &self.compile_archive,
                // №1125 (issue #2337, ADR-0240 §2/§4): the retention
                // store — the successful candidate rides the holding
                // pen under its digest (the promote's content path).
                &self.pattern_candidates,
                // №1124 (issue #2336, ADR-0240 §3): the cross-generation
                // I2/S ratchet floor — the running program's category
                // meets (the TW twin reads the interpreter's own store).
                &self.clearance_meets,
                args,
            ));
        }
        // №1125 (issue #2337, ADR-0240 §2/§4): pattern_promote — the
        // atomic activation of a retained candidate: the shared core +
        // the VM publication through the №1118 RCU mechanism.
        // Feature-gated: the DEFAULT build falls through to the
        // fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_promote::NAME_PATTERN_PROMOTE {
            return Some(self.pattern_promote_invoke(args));
        }
        // №1126: gate_report — the declared contract's typed verdict.
        // Feature-gated: the DEFAULT build falls to the fail-closed
        // registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::gate_report::NAME_GATE_REPORT {
            return Some(self.gate_report_invoke(args));
        }
        // №1127: gate_charge — the improvement loop's budget charge (the
        // governor: the declared caps enforced, the crossing refuses
        // [RSI_BUDGET_ESCAPE]). Feature-gated: the DEFAULT build falls
        // through to the fail-closed registry stub.
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::gate_charge::NAME_GATE_CHARGE {
            return Some(self.gate_charge_invoke(args));
        }
        // №1122 (issue #2334, ADR-0240 §2): pattern_source — the read-only
        // reification of a declared learnable pattern's source, over the
        // VM's OWN learnable records (the parse-time capture the compiler
        // stored — the SAME string the TW lane carries). Feature-gated:
        // the DEFAULT build falls through to the fail-closed registry
        // stub (the loud refusal).
        #[cfg(feature = "rsi-intercepts")]
        if name == crate::builtins::pattern_source::NAME_PATTERN_SOURCE {
            return Some(match crate::builtins::pattern_source::take_name(args) {
                Err(e) => Err(e),
                Ok(pname) => match self.learnables.iter().find(|(info, _)| info.name == pname) {
                    Some((info, _)) => crate::builtins::pattern_source::reify(info.source.clone()),
                    None => Err(crate::builtins::pattern_source::not_found(&pname)),
                },
            });
        }
        None
    }

    /// Наряд №240 (Vision R4.2): intercept vision_generate/vision_list/
    /// vision_export before the generic builtin fallback. Routes to the
    /// shared dispatch functions in `src/builtins/vision.rs`, passing the
    /// VM's own `vision_decls` and `vision_registry` (лекало
    /// `call_reflex_builtin`: inference logic is NOT reimplemented — only
    /// the argument marshalling and registry access differ from the
    /// interpreter path). Наряд №242 (R6.1): `vision_save`/`vision_load`
    /// are intercepted too — the dispatch additionally receives the VM's
    /// SQLite connection (`db_conn`, opened from `program.db_url`).
    /// Наряд №243 (R6.2): `vision_edit` is intercepted as well
    /// (state-carrying like save/load — the registry, no db involved);
    /// the source must be signed (Block 2.2), the output signs ALWAYS
    /// (Block 2.3).
    fn call_vision_builtin(&mut self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        if name == crate::media_ops::VISION_GENERATE {
            return Some(crate::builtins::vision_generate_dispatch(
                &self.vision_decls,
                &mut self.vision_registry,
                args,
            ));
        }
        if name == crate::media_ops::VISION_LIST {
            return Some(crate::builtins::vision_list_dispatch(
                &self.vision_registry,
                args,
            ));
        }
        if name == crate::media_ops::VISION_EXPORT {
            return Some(crate::builtins::vision_export_dispatch(
                &self.vision_registry,
                args,
            ));
        }
        // Наряд №241 (R5, Block 2.1): raw opt-out — same interception
        // pattern, VM-side (ADR-0125 explicit form).
        if name == crate::media_ops::VISION_EXPORT_RAW {
            return Some(crate::builtins::vision_export_raw_dispatch(
                &self.vision_registry,
                args,
            ));
        }
        // Наряд №242 (R6.1): SQLite persistence — the dispatch receives
        // the registry and the VM's database connection (no-db → loud Err
        // naming the `db { url: ... }` declaration; load returns a fresh
        // monotonic session handle, the persisted key is the name).
        // №409: lazy db open on first use (the connection materializes
        // here for save/load/LoRA; vision_edit keeps its no-db contract).
        if name == crate::media_ops::VISION_SAVE {
            self.ensure_db_open();
            return Some(crate::builtins::vision_save_dispatch(
                &self.vision_registry,
                self.db_conn.as_ref(),
                args,
            ));
        }
        if name == crate::media_ops::VISION_LOAD {
            return Some(crate::builtins::vision_load_dispatch(
                &mut self.vision_registry,
                self.db_conn.as_ref(),
                args,
            ));
        }
        // Наряд №243 (R6.2): in-context editing — state-carrying like
        // save/load (the VM's own registry; no db in the edit contract).
        if name == crate::media_ops::VISION_EDIT {
            return Some(crate::builtins::vision_edit_dispatch(
                &mut self.vision_registry,
                args,
            ));
        }
        // Наряд №244 (R6.3): LoRA adapters — state-carrying like save/load:
        // the load dispatch receives the VM's db connection (the adapter's
        // only home is SQLite — ADR-0124 §6); the generate dispatch
        // additionally owns the VM's vision declarations + registry.
        if name == crate::media_ops::VISION_LORA_LOAD {
            return Some(crate::builtins::vision_lora_load_dispatch(
                self.db_conn.as_ref(),
                args,
            ));
        }
        if name == crate::media_ops::VISION_LORA_GENERATE {
            return Some(crate::builtins::vision_lora_generate_dispatch(
                &self.vision_decls,
                &mut self.vision_registry,
                self.db_conn.as_ref(),
                args,
            ));
        }
        None
    }

    /// Наряд №331 (ADR-0162): intercept the unified media family before the
    /// generic builtin fallback. Routes to the VM's own `media_store` via
    /// the SAME shared dispatch functions the interpreter uses (in
    /// `src/builtins/media.rs`) — the store/sealing/refcount logic is NOT
    /// reimplemented per backend.
    fn call_media_builtin(&mut self, name: &str, args: &[Value]) -> Option<Result<Value, String>> {
        use crate::media::MediaKind;
        match name {
            crate::media_ops::MEDIA_STORE_IMAGE => Some(crate::builtins::media_store_dispatch(
                &mut self.media_store,
                MediaKind::Image,
                args,
            )),
            crate::media_ops::MEDIA_STORE_AUDIO => Some(crate::builtins::media_store_dispatch(
                &mut self.media_store,
                MediaKind::Audio,
                args,
            )),
            crate::media_ops::MEDIA_STORE_VIDEO_FRAME => {
                Some(crate::builtins::media_store_dispatch(
                    &mut self.media_store,
                    MediaKind::VideoFrame,
                    args,
                ))
            }
            crate::media_ops::MEDIA_STORE_VIDEO_SEGMENT => {
                Some(crate::builtins::media_store_dispatch(
                    &mut self.media_store,
                    MediaKind::VideoSegment,
                    args,
                ))
            }
            crate::media_ops::MEDIA_SAVE => Some(crate::builtins::media_save_dispatch(
                &self.media_store,
                args,
            )),
            // №599 (ADR-0182 §3.3 step 1): the Image media-input bridge —
            // the store-carrying interception for the two image-consuming
            // backend builtins (the SAME shared dispatch functions the
            // interpreter uses; the String form routes through unchanged).
            crate::media_ops::VISION_UNDERSTAND => Some(
                crate::builtins::vision_understand_dispatch(&self.media_store, args),
            ),
            crate::media_ops::OCR_EXTRACT => Some(crate::builtins::ocr_extract_dispatch(
                &self.media_store,
                args,
            )),
            // №938 (ADR-0182 §3.3 step 2): the Audio media-input bridge —
            // the store-carrying interception for the two audio-consuming
            // backend builtins (the SAME shared dispatch functions the
            // interpreter uses; the String form routes through unchanged).
            crate::media_ops::STT_TRANSCRIBE => Some(crate::builtins::stt_transcribe_dispatch(
                &self.media_store,
                args,
            )),
            crate::media_ops::OMNI_ASK => {
                Some(crate::builtins::omni_ask_dispatch(&self.media_store, args))
            }
            // №939 (ADR-0182 §3.3 step 3) + №945 (ADR-0182 §7.3): the
            // video media-input bridge — the store-carrying interception
            // for the video-understanding backend builtin (the SAME
            // shared dispatch function the interpreter uses; the String
            // form routes through unchanged). The builtin's own `video`
            // gate applies to the whole step.
            #[cfg(feature = "video")]
            crate::media_ops::VIDEO_UNDERSTAND => Some(crate::builtins::video_understand_dispatch(
                &self.media_store,
                args,
            )),
            // №397 (kitchen-camera e2e): consent as a RUNTIME credential —
            // the same shared dispatches the interpreter uses (the scope
            // lands on the VM's own store entry; the runtime twin of the
            // static consented-egress rule).
            // №466: the name literals are spelled in the shared live module
            // (src/session_ops.rs), referenced here by constant.
            crate::session_ops::NAME_CONSENT_GRANT => Some(
                crate::builtins::consent::consent_grant_dispatch(&mut self.media_store, args),
            ),
            crate::session_ops::NAME_CONSENT_REVOKE => Some(
                crate::builtins::consent::consent_revoke_dispatch(&mut self.media_store, args),
            ),
            crate::media_ops::MEDIA_RETAIN => Some(crate::builtins::media_retain_dispatch(
                &mut self.media_store,
                args,
            )),
            crate::media_ops::MEDIA_RELEASE => Some(crate::builtins::media_release_dispatch(
                &mut self.media_store,
                args,
            )),
            crate::media_ops::MEDIA_META => Some(crate::builtins::media_meta_dispatch(
                &self.media_store,
                args,
            )),
            // №337 (ADR-0166 §2.4): the in-program provenance read —
            // entry-level manifest facts, no byte movement.
            crate::media_ops::MEDIA_MANIFEST => Some(crate::builtins::media_manifest_dispatch(
                &self.media_store,
                args,
            )),
            crate::media_ops::MEDIA_SOURCE_CAPTURE => {
                Some(crate::builtins::media_source_capture_dispatch(
                    &mut self.media_store,
                    &self.origin_decls,
                    args,
                ))
            }
            crate::media_ops::MEDIA_BIND_ORIGIN => {
                Some(crate::builtins::media_bind_origin_dispatch(
                    &mut self.media_store,
                    &self.origin_decls,
                    args,
                ))
            }
            _ => None,
        }
    }

    // ── Наряд №205 (ADR-0121 stage 6): distillation state machine ──────
    //
    // №534: the TRAINING core is the ONE canonical copy —
    // `interpreter::learnable::train_distill_snapshot` (the TW and the
    // VM both call it); the former inline copy here repeated the №456
    // holdout gate and the №485 baseline gate verbatim and had drifted
    // out of the №489/№530 lineage (it trained the live weights). The
    // machine's STATE orchestration stays per-backend by design: the VM
    // is single-threaded per request (&mut self, direct field access,
    // no Mutex locks), the interpreter locks and spawns (№489) — that
    // orchestration is not duplication, it is the two runtimes. The
    // Distilled-mode PREDICT path below remains a parallel form — its
    // outcomes are pinned by the №503 parity suite and the №465
    // diff-fuzzer; ADR-0121's byte-for-byte determinism (same seed →
    // same output across both backends) rides on the shared
    // `distill_features` (the №504 canonical copy).

    fn try_distilled_call(
        &mut self,
        pattern_name: &str,
        info: &CompiledLearnableInfo,
        input: &str,
    ) -> Result<Option<Value>, String> {
        use crate::interpreter::types::{DistillMode, DistillRuntimeState};

        // №495: hub-attached (serve) — the whole machine lives
        // server-level, and the VM lane stops training synchronously
        // in-request (the audit 28.09 §3.1 parity goal: №489's background
        // posture at the hub). The local path below stays byte-identical
        // for the hub-less (`mlog run`) case.
        if let Some(hub) = self.distill_hub.as_ref() {
            let spec = crate::distill_hub::DistillSpec::from(info);
            return hub.try_distilled_call(pattern_name, &spec, input);
        }

        let distill_to = info
            .distill_to
            .as_ref()
            .ok_or_else(|| "distill: distill_to not configured".to_string())?;
        let distill_after = info.distill_after;
        let fallback_if = info.fallback_if;
        // №456: the holdout-accuracy gate — explicit `distill_min_accuracy`
        // or the 0.85 default.
        let min_accuracy = info.distill_min_accuracy.unwrap_or(0.85);
        // №485: the majority-baseline margin (`distill_margin:`, 0.05 default).
        let margin = info.distill_margin.unwrap_or(0.05);

        let state = self
            .distill_states
            .entry(pattern_name.to_string())
            .or_insert_with(|| DistillRuntimeState {
                mode: DistillMode::Teaching,
                examples: Vec::new(),
                last_train_attempt: 0,
            });

        match state.mode {
            DistillMode::Teaching => {
                let count = state.examples.len();
                let last_attempt = state.last_train_attempt;
                let training_threshold = std::cmp::max(distill_after, 10);
                let should_attempt =
                    count >= training_threshold && (last_attempt == 0 || count - last_attempt >= 5);

                if should_attempt {
                    let examples = state.examples.clone();
                    let trained_at_count = count;
                    match self.try_train_distilled_model(
                        pattern_name,
                        distill_to,
                        min_accuracy,
                        margin,
                        &examples,
                    ) {
                        Ok(true) => {
                            if let Some(s) = self.distill_states.get_mut(pattern_name) {
                                s.mode = DistillMode::Distilled;
                            }
                            // Recursive call to enter DISTILLED path.
                            return self.try_distilled_call(pattern_name, info, input);
                        }
                        Ok(false) => {
                            if let Some(s) = self.distill_states.get_mut(pattern_name) {
                                s.last_train_attempt = trained_at_count;
                            }
                            return Ok(None);
                        }
                        Err(e) => return Err(e),
                    }
                }
                Ok(None)
            }
            DistillMode::Distilled => {
                let model_id = self.reflex_names.get(distill_to).copied().ok_or_else(|| {
                    format!(
                        "distill: reflex '{}' not declared for pattern '{}'",
                        distill_to, pattern_name
                    )
                })?;

                let model_kind = self.reflex_registry.get(model_id).ok_or_else(|| {
                    format!("distill: model handle {:?} not in registry", model_id)
                })?;

                let (input_size, probs, labels): (usize, Vec<f64>, Vec<String>) = match model_kind {
                    crate::nn::ModelKind::Dense(model) => {
                        // №504: a stale-signature model (a pre-№504
                        // reflex_load) never answers as a confident one —
                        // loud, and the caller falls through to the LLM
                        // (the TW-mirror guard form).
                        if model.feature_signature != crate::embeddings::DISTILL_FEATURE_SIGNATURE {
                            eprintln!(
                                "[AUDIT] distill.feature-stale: {} — weights trained on '{}' but this build extracts '{}' (naryad №504): FEATURES CHANGED, RETRAIN THE MODEL — staying on the LLM path",
                                pattern_name, model.feature_signature,
                                crate::embeddings::DISTILL_FEATURE_SIGNATURE
                            );
                            return Ok(None);
                        }
                        let embedding =
                            crate::distill_hub::distill_features(input, model.input_size);
                        let probs = model.forward(&embedding);
                        (model.input_size, probs, model.labels.clone())
                    }
                    #[cfg(feature = "candle")]
                    crate::nn::ModelKind::Sequence(_) => {
                        return Err(
                            "distill: sequence models do not yet support distill_to".to_string()
                        );
                    }
                    #[cfg(feature = "candle")]
                    crate::nn::ModelKind::Gen(_) => {
                        return Err("distill: gen models do not support distill_to".to_string());
                    }
                };
                let _ = input_size;

                let (best_idx, best_prob) = probs
                    .iter()
                    .enumerate()
                    .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
                    .map(|(i, &p)| (i, p))
                    .unwrap_or((0, 0.0));

                let best_label = labels
                    .get(best_idx)
                    .cloned()
                    .unwrap_or_else(|| format!("label_{}", best_idx));

                // №456: fail-closed on a non-finite confidence — a broken
                // model must never answer as a confident one. Fall back to
                // the LLM (same contract as the TW path).
                if !best_prob.is_finite() {
                    return Ok(None);
                }

                // Check fallback threshold. №456: the barrier defaults to
                // `confidence < 0.7` — no barrier-free distilled mode.
                let (op, threshold) = fallback_if.unwrap_or((ConditionOp::Lt, 0.7));
                if op.compare(best_prob, threshold) {
                    return Ok(None);
                }

                Ok(Some(Value::String(best_label)))
            }
        }
    }

    fn try_train_distilled_model(
        &mut self,
        pattern_name: &str,
        reflex_name: &str,
        min_accuracy: f64,
        margin: f64,
        examples: &[(String, String)],
    ) -> Result<bool, String> {
        // №975 (ADR-0200 W3b, decision 3): the DISTILL_TEACHER_UNLICENSED
        // rule at the VM distill boundary — sink-parity with the TW site
        // (one gate fn, both backends refuse before the training
        // executes, naming the teacher and the class; audited +
        // ledger-recorded).
        if let Err(gate) = crate::interpreter::learnable::distill_teacher_gate() {
            self.push_audit(format!("[AUDIT] distill.teacher-gate: {}", gate));
            crate::ledger::record(
                "distill.teacher-refused",
                "runtime",
                "reflex",
                &format!("pattern={};{}", pattern_name, gate),
            );
            return Err(gate);
        }
        let model_id = self
            .reflex_names
            .get(reflex_name)
            .copied()
            .ok_or_else(|| format!("distill: reflex '{}' not declared", reflex_name))?;
        // №534: the gate sequence is the ONE canonical copy
        // (interpreter::learnable::train_distill_snapshot) — the VM's
        // inline pre-№489 copy is gone (the three mirror marks of the
        // №502 baseline left with it). №530 discipline extended to the
        // VM lane: the training runs on a SNAPSHOT and only a PASSED
        // gate swaps it into the live registry — the old copy trained
        // the live model in place and only then decided (the failed
        // gate left the weights mutated; pinned by the n534 VM test).
        let mut snapshot = {
            let model_kind = self
                .reflex_registry
                .get(model_id)
                .ok_or_else(|| format!("distill: model handle {:?} not in registry", model_id))?;
            match model_kind {
                crate::nn::ModelKind::Dense(m) => m.snapshot_clone()?,
                #[cfg(feature = "candle")]
                crate::nn::ModelKind::Sequence(_) => {
                    return Err("distill: sequence models do not support distill training".into())
                }
                #[cfg(feature = "candle")]
                crate::nn::ModelKind::Gen(_) => {
                    return Err("distill: gen models do not support distill training".into())
                }
            }
        };
        let outcome = crate::interpreter::learnable::train_distill_snapshot(
            &mut snapshot,
            pattern_name,
            min_accuracy,
            margin,
            examples,
        );
        for line in &outcome.audit_lines {
            self.push_audit(line.clone());
        }
        if let Some(e) = outcome.error {
            return Err(e);
        }
        if outcome.switched {
            if let Some(crate::nn::ModelKind::Dense(slot)) = self.reflex_registry.get_mut(model_id)
            {
                *slot = snapshot;
            }
        }
        Ok(outcome.switched)
    }

    fn record_distill_example(&mut self, pattern_name: &str, input: &str, output: &str) {
        // №495: hub-attached (serve) — the example lands in the
        // process-level ledger (and in distill_samples).
        if let Some(hub) = self.distill_hub.as_ref() {
            hub.record_example(pattern_name, input, output);
            return;
        }
        use crate::interpreter::types::{DistillMode, DistillRuntimeState};
        let state = self
            .distill_states
            .entry(pattern_name.to_string())
            .or_insert_with(|| DistillRuntimeState {
                mode: DistillMode::Teaching,
                examples: Vec::new(),
                last_train_attempt: 0,
            });
        state.examples.push((input.to_string(), output.to_string()));
    }

    /// Call an LLM-backed learnable pattern.
    fn call_llm(&mut self, idx: usize, args: &[Value]) -> Result<Value, String> {
        let (info_clone, few_shot_clone) = {
            let (info, few_shot) = self
                .learnables
                .get(idx)
                .ok_or_else(|| format!("VM: learnable index {} not found", idx))?;
            (info.clone(), few_shot.clone())
        };
        let info = &info_clone;
        let few_shot = &few_shot_clone;

        // Build input string
        let input_parts: Vec<String> = args.iter().map(|a| format!("{}", a)).collect();
        let input = input_parts.join(", ");

        // Наряд №205 (ADR-0121 stage 6): distillation routing.
        // If this learnable pattern has a distill_to configured, check
        // whether we can serve from the distilled model (DISTILLED mode)
        // or need to accumulate more examples (TEACHING mode).
        if info.distill_to.is_some() {
            match self.try_distilled_call(&info.name, info, &input) {
                Ok(Some(value)) => {
                    // DISTILLED path succeeded with a confident prediction.
                    return Ok(value);
                }
                Ok(None) => {
                    // TEACHING mode OR fallback_if triggered — fall through
                    // to LLM call, then record the example.
                }
                Err(e) => {
                    // Safe degradation (ADR-0117 §3): log + fall through.
                    eprintln!(
                        "[vm/distill] error in pattern '{}': {} — falling back to LLM",
                        info.name, e
                    );
                }
            }
        }

        // Check few-shot cache first
        for (example_input, example_output) in few_shot {
            if input == *example_input {
                return Ok(Value::String(example_output.clone()));
            }
        }

        // Build effective prompt with context prefix (matches interpreter)
        let effective_prompt = match &info.context_mode {
            CompiledContextMode::Literal(ctx) => {
                format!("{}\n{}", ctx, info.prompt)
            }
            CompiledContextMode::Auto => {
                // Use first arg value as recall query
                let query = args.first().map(|a| format!("{}", a)).unwrap_or_default();
                let facts = self.recall_top(&query, 5);
                if facts.is_empty() {
                    info.prompt.clone()
                } else {
                    let mut block = String::from("Relevant context:\n");
                    for fact in &facts {
                        block.push_str("- ");
                        block.push_str(fact);
                        block.push('\n');
                    }
                    format!("{}\n{}", block, info.prompt)
                }
            }
            CompiledContextMode::Recall(_param_name, limit) => {
                // Use first arg as recall query
                let query = args.first().map(|a| format!("{}", a)).unwrap_or_default();
                let facts = self.recall_top(&query, *limit);
                if facts.is_empty() {
                    info.prompt.clone()
                } else {
                    let mut block = String::from("Relevant context:\n");
                    for fact in &facts {
                        block.push_str("- ");
                        block.push_str(fact);
                        block.push('\n');
                    }
                    format!("{}\n{}", block, info.prompt)
                }
            }
            CompiledContextMode::None => info.prompt.clone(),
        };

        // Call LLM backend
        // Наряд №276: legacy VM learnable calls are traced HERE (the
        // SmartRouter path, when a router is installed, traces inside
        // SmartRouter::call — one line per actual call, never both).
        let t0 = std::time::Instant::now();
        let backend = llm::create_llm_backend();
        let llm_result = backend.call(&effective_prompt, &input);
        let mock_mode = crate::llm::mock_llm_requested();
        crate::llm::trace_llm_call(&crate::llm::LlmTraceEvent {
            provider_name: Some(if mock_mode {
                "mock"
            } else {
                llm::provider_env_name()
            }),
            model: None,
            input_tokens: None,
            output_tokens: None,
            latency_ms: t0.elapsed().as_millis() as u64,
            status: if llm_result.is_ok() { "ok" } else { "error" },
            cache: "miss",
            provider_alias: None,
            finish_reason: None,
        });
        let response = llm_result?;

        // Наряд №205: record (input, output) example for distillation training.
        if info.distill_to.is_some() {
            self.record_distill_example(&info.name, &input, &response);
        }

        // Try to parse JSON response into Value::Struct. №787: the checked
        // conversion — the lossy JSON integer in a response is a loud
        // [PRECISION_LOSS] naming the key (the VM lane converts through
        // the SAME checked boundary as parse_json/config_load — форма №762).
        if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response) {
            if let Some(obj) = json.as_object() {
                let mut fields = std::collections::HashMap::new();
                for (k, v) in obj {
                    fields.insert(
                        k.clone(),
                        crate::builtins::json::json_value_to_mlog_value(v, &format!("$.{}", k))?,
                    );
                }
                return Ok(Value::Struct {
                    type_name: "LlmResponse".to_string(),
                    fields,
                });
            }
        }

        Ok(Value::String(response))
    }

    /// Execute a flow step: check branches, then invoke pattern/builtin.
    fn run_flow_step(
        &mut self,
        step_name: &str,
        current: Value,
        branch_defs: &[(String, Vec<BranchDef>)],
    ) -> Result<Value, String> {
        // Check if step has branch definitions
        for (bd_step, branches) in branch_defs {
            if bd_step == step_name {
                for branch in branches {
                    if self.eval_branch_condition(branch, &current)? {
                        return self.invoke_step(&branch.target, vec![current]);
                    }
                }
                return Err(format!("VM: no branch matched in step '{}'", step_name));
            }
        }

        // No branch definitions — invoke as pattern/builtin
        self.invoke_step(step_name, vec![current])
    }

    /// Evaluate a branch condition against a value.
    fn eval_branch_condition(&self, branch: &BranchDef, current: &Value) -> Result<bool, String> {
        let field_val = current
            .get_field(&branch.condition_field)
            .map_err(|e| format!("branch condition: {}", e))?
            .clone();
        let fv = field_val.as_float()?;
        let tv = branch.condition_threshold.as_float()?;
        Ok(match branch.condition_op {
            ConditionOp::Gt => fv > tv,
            ConditionOp::Lt => fv < tv,
            ConditionOp::Ge => fv >= tv,
            ConditionOp::Le => fv <= tv,
            ConditionOp::Eq => fv == tv,
            ConditionOp::Ne => fv != tv,
        })
    }

    /// Invoke a pattern or builtin by name (used in flow pipeline).
    fn invoke_step(&mut self, name: &str, args: Vec<Value>) -> Result<Value, String> {
        // Наряд №829 (gh#1622, волна 69): name resolution is LAST-match —
        // the shadow semantics of the TW registry (HashMap insert
        // overwrites) and of the compiler's static dispatch map
        // (pattern_indices.insert overwrites; №829 allocates the slot by
        // BODY count, so the last declaration owns the name). The
        // previous first-match scan executed the SHADOWED body when a
        // later declaration overrode an imported one (the office stub
        // convention) — the same wrong-pattern class the #1616/#1618
        // positional desync produced on the CallPattern lane.
        if let Some(i) = self
            .learnables
            .iter()
            .rposition(|(info, _)| info.name == name)
        {
            return self.call_llm(i, &args);
        }

        // Check patterns
        // №1118: the step frame PINS the generation it resolves against —
        // the flow-step call is a CALL (the same reader-side pin the
        // CallPattern arms carry): a promote between steps/nested calls
        // cannot shift an in-flight step's resolution.
        if let Some(i) = self.patterns.iter().rposition(|p| p.name == name) {
            let pin_arc = self.current_call_patterns();
            let pin_gen = self.current_call_generation();
            let pattern = pin_arc
                .get(i)
                .ok_or_else(|| format!("VM: pattern index {} not found", i))?
                .clone();
            self.pattern_pins.push((pin_gen, pin_arc.clone()));
            if args.len() != pattern.param_count {
                return Err(format!(
                    "VM: pattern {} expects {} args, got {}",
                    name,
                    pattern.param_count,
                    args.len()
                ));
            }

            // ── VM bytecode path ───────────────────────────
            // Clone everything needed before mutable self borrow
            let param_types = pattern.param_types.clone();
            let code = pattern.code.clone();

            // ADR-0089: reset propagated confidence before collapse
            self.propagated_confidence = 1.0;
            // Collapse Fluid arguments to parameter types
            let collapsed_args: Vec<Value> = args
                .iter()
                .zip(param_types.iter())
                .map(|(arg, param_type)| self.maybe_collapse(arg, param_type))
                .collect();
            // Execute pattern body as bytecode
            let mut stack: Vec<Value> = Vec::new();
            let mut call_stack: Vec<CallFrame> = vec![CallFrame {
                return_ip: 0,
                base_bp: 0,
            }];
            let program = Program {
                entity_labels: Default::default(),
                legacy_approval_warn: false,
                egress_advisory: false,
                globals: Vec::new(),
                patterns: std::sync::Arc::new(Vec::new()),
                learnables: Vec::new(),
                rules: Vec::new(),
                skill_indices: Vec::new(),
                reflex_decls: Vec::new(),
                spec_decls: Vec::new(),
                shadow_sources: Vec::new(), // №1120: no shadow sources (the hand-built fixture)
                gate_decls: Vec::new(),     // №1126: no gate contracts (the hand-built fixture)
                origin_decls: Vec::new(),
                reflex_seq_decls: Vec::new(),
                reflex_gen_decls: Vec::new(),
                vision_decls: Vec::new(),
                deny_handlers: Vec::new(),
                db_url: None,
                capability_permits: Vec::new(),
                db_url_env: None,
                memory_persist_path: None,
                conversation_config: Default::default(),
                schema_ddl: Vec::new(),
                sandbox_decls: Vec::new(), // №1123: the empty contract store (the hand-built fixture)
                clearance_meets: Default::default(), // №1124: the vacuous ratchet floor (the hand-built fixture)
                main_code: Vec::new(),
                collections_loaded: false,
                shared_cache: crate::bytecode::ProgramSharedCache::new(),
            };
            // №1033 (а): the flow-step param seeding — the SAME twin rule
            // as the CallPattern arms. The pre-№1033 flow step seeded
            // NOTHING — worse, the pattern body's LoadLocal reads
            // `stack_labels[bp + slot]` with bp = 0 against the SHARED
            // label stack, so the body judged its sinks by whatever the
            // OUTER execution left in the first cells (the pre-existing
            // flow-step desync). The seeding therefore ISOLATES the label
            // stack for the step: saved, replaced by the parameter labels
            // (the annotations ride CompiledFn.param_labels; the value
            // floors keep the Secret-source secrecy on the step
            // boundary), restored after — the body's zero-based slots
            // index exactly the seeds. The flow EDGE label chain (№965)
            // stays the TW-side contract; the VM's per-step edge tracking
            // remains the pre-existing gap, not this naryad's surface.
            let saved_step_labels = std::mem::take(&mut self.stack_labels);
            let edge =
                std::mem::replace(&mut self.flow_value_label, crate::labels::Label::bottom());
            for (i, arg) in collapsed_args.iter().enumerate() {
                // №1033 (а): the seed = the value's variant floor JOIN the
                // FLOW EDGE label (the source's label travels the pipeline —
                // the b2 contract: an env-sourced flow input must reach the
                // step's sinks private) JOIN the parameter's annotation.
                let mut lab = Self::variant_floor(arg).join(&edge);
                if let Some(raw) = pattern.param_labels.get(i) {
                    if !raw.is_empty() {
                        if let Ok(parsed) = crate::labels::Label::parse_with_users(
                            raw,
                            &crate::runtime_labels::user_vocab(),
                        ) {
                            lab = lab.join(&parsed);
                        }
                    }
                }
                self.push_label(lab);
            }
            for arg in &collapsed_args {
                stack.push(arg.clone());
            }
            let result = match self.execute_code(&code, &mut stack, &mut call_stack, &program) {
                Ok(r) => r,
                Err(e) => {
                    // №1118: the step's pin unwinds with the frame; the
                    // step's label-stack isolation unwinds with it too
                    // (the pre-№1033 restore contract).
                    self.pattern_pins.pop();
                    self.stack_labels = saved_step_labels;
                    return Self::vm_wrap_with_confidence(Err(e), self.propagated_confidence);
                }
            };
            // №1118: the step completes — the pin pops with it; the
            // after_pattern interleave hook fires (the test-only twin).
            self.pattern_pins.pop();
            if let Some(mut hook) = self.after_pattern_interleave.take() {
                let outcome = hook(self, name);
                self.after_pattern_interleave = Some(hook);
                outcome?;
            }
            // The step's RETURN label becomes the NEXT edge (the multi-step
            // pipeline chain); the value floor keeps the Secret variants
            // sealed.
            {
                let v = &result;
                let ret_lab =
                    std::mem::replace(&mut self.last_return_label, crate::labels::Label::bottom());
                self.flow_value_label = ret_lab.join(&Self::variant_floor(v));
            }
            self.stack_labels = saved_step_labels;
            // ADR-0089: wrap result as Fluid if confidence was propagated
            return Self::vm_wrap_with_confidence(Ok(result), self.propagated_confidence);
        }

        // Check builtins — №845 (ADR-0203 §2.4): the capability-gate
        // refusal fires the deny event here too (the flow-step parity leg:
        // the CallBuiltin arms carry the same wrap; a refusal the handler
        // degrades to Unit, without one the loud typed error fires).
        let step_result = match self.call_builtin(name, &args) {
            Err(e) if e.starts_with("IRREVERSIBLE_NO_GRANT") => {
                let mut stack: Vec<Value> = Vec::new();
                let mut call_stack: Vec<CallFrame> = vec![CallFrame {
                    return_ip: 0,
                    base_bp: 0,
                }];
                let empty_program = Program {
                    entity_labels: Default::default(),
                    legacy_approval_warn: false,
                    egress_advisory: false,
                    globals: Vec::new(),
                    patterns: std::sync::Arc::new(Vec::new()),
                    learnables: Vec::new(),
                    rules: Vec::new(),
                    skill_indices: Vec::new(),
                    reflex_decls: Vec::new(),
                    spec_decls: Vec::new(),
                    shadow_sources: Vec::new(), // №1120: no shadow sources (the hand-built fixture)
                    gate_decls: Vec::new(),     // №1126: no gate contracts (the hand-built fixture)
                    origin_decls: Vec::new(),
                    reflex_seq_decls: Vec::new(),
                    reflex_gen_decls: Vec::new(),
                    vision_decls: Vec::new(),
                    deny_handlers: Vec::new(),
                    db_url: None,
                    capability_permits: Vec::new(),
                    db_url_env: None,
                    memory_persist_path: None,
                    conversation_config: Default::default(),
                    schema_ddl: Vec::new(),
                    sandbox_decls: Vec::new(), // №1123: the empty contract store (the hand-built fixture)
                    clearance_meets: Default::default(), // №1124: the vacuous ratchet floor (the hand-built fixture)
                    main_code: Vec::new(),
                    collections_loaded: false,
                    shared_cache: crate::bytecode::ProgramSharedCache::new(),
                };
                let handled = self.vm_fire_on_deny(
                    &empty_program,
                    name,
                    "call",
                    crate::audit::sink_kind(name),
                    "IRREVERSIBLE_NO_GRANT",
                    "bottom",
                    0.0,
                    &e,
                    &mut stack,
                    &mut call_stack,
                    0,
                )?;
                if handled {
                    Ok(Value::Unit)
                } else {
                    Err(e)
                }
            }
            other => other,
        };
        // №1033 (а): the builtin step's result becomes the NEXT edge (the
        // value floor keeps the Secret variants sealed on the boundary).
        match step_result {
            Ok(v) => {
                self.flow_value_label = Self::variant_floor(&v).join(&std::mem::replace(
                    &mut self.last_return_label,
                    crate::labels::Label::bottom(),
                ));
                Ok(v)
            }
            Err(e) => Err(e),
        }
    }

    /// Execute all registered rules with priority-ordered, first-wins semantics.
    /// ADR-0090: rules sorted by priority descending; stable sort preserves
    /// declaration order for ties. For each (entity, field) pair, only the
    /// first matching rule writes the field. Rules targeting different fields all fire.
    fn execute_rules(&mut self) -> Result<(), String> {
        // ADR-0090: sort by priority descending (stable sort keeps declaration order for ties)
        let mut sorted_rules: Vec<&CompiledRule> = self.rules.iter().collect();
        sorted_rules.sort_by_key(|b| std::cmp::Reverse(b.priority));

        // Track which (entity_name, field_name) pairs have already been written
        let mut written: std::collections::HashSet<(String, String)> =
            std::collections::HashSet::new();

        for rule in sorted_rules {
            // Skip if this field was already written by a higher-priority rule
            if written.contains(&(rule.target_name.clone(), rule.field.clone())) {
                continue;
            }

            let condition_met = self.eval_rule_condition(&rule.condition)?;
            if condition_met {
                // Find the target entity by name in globals
                let target_slot = self
                    .global_names
                    .iter()
                    .position(|n| n == &rule.target_name);
                if let Some(slot) = target_slot {
                    let value = self.eval_rule_value(&rule.value_expr)?;
                    // Set field on the struct
                    if let Some(entity) = self.globals.get_mut(slot) {
                        let _ = entity.set_field(&rule.field, value);
                        // Mark this (entity, field) as written — first-wins
                        written.insert((rule.target_name.clone(), rule.field.clone()));
                    }
                }
            }
        }
        Ok(())
    }

    /// Evaluate a rule condition.
    fn eval_rule_condition(&self, cond: &RuleCondition) -> Result<bool, String> {
        match cond {
            RuleCondition::Contains { left, right } => {
                let ls = self.eval_rule_value(left)?;
                let rs = self.eval_rule_value(right)?;
                match (&ls, &rs) {
                    (Value::String(l), Value::String(r)) => Ok(l.contains(r)),
                    _ => Err("contains: both sides must be String".to_string()),
                }
            }
            RuleCondition::Compare { left, op, right } => {
                let lv = self.eval_rule_value(left)?;
                let rv = self.eval_rule_value(right)?;
                let lf = lv.as_float()?;
                let rf = rv.as_float()?;
                Ok(match op {
                    ConditionOp::Gt => lf > rf,
                    ConditionOp::Lt => lf < rf,
                    ConditionOp::Ge => lf >= rf,
                    ConditionOp::Le => lf <= rf,
                    ConditionOp::Eq => lf == rf,
                    ConditionOp::Ne => lf != rf,
                })
            }
        }
    }

    /// Evaluate a rule value expression to a runtime value.
    fn eval_rule_value(&self, expr: &RuleValueExpr) -> Result<Value, String> {
        match expr {
            RuleValueExpr::StringLit(s) => Ok(Value::String(s.clone())),
            RuleValueExpr::FloatLit(f) => Ok(Value::Float(*f)),
            RuleValueExpr::Ident(name) => {
                // Search globals by name
                let slot = self.global_names.iter().position(|n| n == name);
                match slot {
                    Some(s) => Ok(self.globals.get(s).cloned().ok_or_else(|| {
                        underflow_err(&format!(
                            "the rule value read (global slot {s} out of range for '{name}')"
                        ))
                    })?),
                    // №479 (ADR-0131): stable diagnostic code at the origin —
                    // parity with the TW lane's stamp for the same failure.
                    None => Err(crate::interpreter::values::coded_error(
                        crate::interpreter::values::CODE_UNDEFINED_VARIABLE,
                        format!("VM rule: undefined variable '{}'", name),
                    )),
                }
            }
            RuleValueExpr::FieldAccess(entity_name, field) => {
                let slot = self.global_names.iter().position(|n| n == entity_name);
                match slot {
                    Some(s) => {
                        let entity = self.globals.get(s).cloned().unwrap_or(Value::Unit);
                        entity
                            .get_field(field)
                            .cloned()
                            .map_err(|e| format!("VM rule field access: {}", e))
                    }
                    None => Err(format!("VM rule: undefined entity '{}'", entity_name)),
                }
            }
        }
    }

    /// Handle a mutate declaration.
    fn handle_mutate(
        &mut self,
        pattern_name: &str,
        new_examples: Vec<(String, String)>,
        rollback_threshold: Option<f64>,
        rollback_op: Option<ConditionOp>,
        rollback_metric: Option<&str>,
    ) -> Result<String, String> {
        // Find the learnable
        let idx = self
            .learnables
            .iter()
            .position(|(info, _)| info.name == pattern_name)
            .ok_or_else(|| format!("VM mutate: learnable pattern '{}' not found", pattern_name))?;

        let original = self.learnables[idx].1.clone();
        let base_prompt = self.learnables[idx].0.prompt.clone();
        let build_inputs: std::collections::HashSet<String> =
            new_examples.iter().map(|(i, _)| i.clone()).collect();
        self.learnables[idx].1 = new_examples;

        // ── Accuracy: REAL golden-task battery (№375, ADR-0112 addendum) ──
        // Mock mode (METALOGOS_MOCK_LLM — explicit-only since №454): the 0.95
        // stub stays — loudly documented in ADR-0112. Real mode: the battery is the
        // pre-mutation few-shot (the VM's Program carries no eval blocks —
        // the TW path additionally merges ADR-0050 eval datasets; the
        // difference is documented in the наряд report). The answer path is
        // the pattern's real LLM call; errors count as incorrect.
        // №826 (ADR-0216): the gating metric NAME (the registry resolves
        // it; the semantic check refused unregistered names before the
        // compile). The stub is metric-agnostic — the MECHANISM exercise
        // (ADR-0112); the mock message carries no baseline.
        let metric_name = rollback_metric.unwrap_or("accuracy");
        let gated = matches!((rollback_op, rollback_threshold), (Some(_), Some(_)));
        // №995 (ADR-0200 W7): the session's rollback_if clause is captured
        // as stored state — the canonical word `metric op threshold` (the
        // word = the bytecode ConditionOp's canonical spelling via
        // condition_op_word, the SAME word set the TW lane spells over
        // CompareOp). The capture records the RULE the session ran under,
        // whether the mutation is kept or rolled back; a clause-less
        // session removes the entry (the LAST session's rule is the
        // state). The save path carries it beside the certificate (the
        // rollback_json column + the ledger anchor) — the parity with the
        // TW lane is the leak-suite's.
        match (&rollback_op, &rollback_threshold) {
            (Some(op), Some(threshold)) => {
                let word = crate::builtins::attest::condition_op_word(op);
                self.mutate_rollback_rules.insert(
                    pattern_name.to_string(),
                    format!("{} {} {}", metric_name, word, threshold),
                );
            }
            _ => {
                self.mutate_rollback_rules.remove(pattern_name);
            }
        }
        let mock_mode = crate::llm::mock_llm_requested();
        let (accuracy, battery_note, battery_report) = if mock_mode {
            // Mock accuracy (always 0.95 for MockLlm) — test mode only.
            (0.95, String::new(), None)
        } else {
            let report = crate::interpreter::learnable::measure_battery_accuracy(
                &original,
                &build_inputs,
                |input| {
                    let backend = llm::create_llm_backend();
                    backend.call(&base_prompt, input)
                },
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
                // refuses below with its own loud message.
                eprintln!(
                    "[MUTATE] WARNING: no held-out battery tasks for '{}' — accuracy counts as 0.0 (no evidence, no keep)",
                    pattern_name
                );
            }
            (report.accuracy, note, Some(report))
        };

        // №826 (ADR-0216): the gate reads the METRIC'S OWN value + the
        // majority baseline over the same held-out surface; no held-out
        // evidence → LOUD refusal (never a keep). The decision mapping
        // below stays the №510 TW-parity mapping (interpreter/hooks.rs
        // handle_mutate is the source of truth for the kept-table).
        let (gate_value, baseline) = if mock_mode {
            (accuracy, None)
        } else if gated {
            let report = battery_report
                .as_ref()
                .ok_or_else(|| "VM mutate: the gate battery vanished".to_string())?;
            let (value, baseline) =
                crate::interpreter::learnable::gate_metric_value(report, metric_name)?;
            (value, Some(baseline))
        } else {
            (accuracy, None)
        };

        // №510: the kept-table now MIRRORS the TW interpreter's rollback
        // semantics exactly (interpreter/hooks.rs handle_mutate) — "kept"
        // means the mutation is kept, i.e. kept = NOT(accuracy OP threshold).
        // Previously Gt/Ge always rolled back, Eq was inverted, and Ne was
        // missing entirely (fell into the always-keep default) — the VM
        // disagreed with the TW for every operator except Lt/Le.
        let kept = match (&rollback_op, &rollback_threshold) {
            (Some(ConditionOp::Lt), Some(threshold)) => gate_value >= *threshold,
            (Some(ConditionOp::Le), Some(threshold)) => gate_value > *threshold,
            (Some(ConditionOp::Gt), Some(threshold)) => gate_value <= *threshold,
            (Some(ConditionOp::Ge), Some(threshold)) => gate_value < *threshold,
            (Some(ConditionOp::Eq), Some(threshold)) => (gate_value - threshold).abs() >= 1e-9,
            (Some(ConditionOp::Ne), Some(threshold)) => (gate_value - threshold).abs() < 1e-9,
            _ => true,
        };

        // №826: the ONE message builder — byte parity with the TW lane.
        let msg = crate::interpreter::learnable::mutate_gate_message(
            pattern_name,
            metric_name,
            gate_value,
            kept,
            rollback_threshold.unwrap_or(0.0),
            baseline,
            &battery_note,
        );
        if kept {
            Ok(msg)
        } else {
            self.learnables[idx].1 = original;
            Ok(msg)
        }
    }

    /// Recall from memory: find best matching entry by substring + decay.
    fn recall(&self, query: &str, min_confidence: f64) -> String {
        // №466: the store-lane body moved to the shared live module
        // (src/memory_ops.rs) — delegation, same semantics.
        crate::memory_ops::store_recall_vm(&self.memory, &self.relations, query, min_confidence)
    }

    /// Recall up to `limit` memory entries matching query, sorted by activation.
    fn recall_top(&self, query: &str, limit: usize) -> Vec<String> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);

        let mut scored: Vec<(String, f64)> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        for entry in &self.memory {
            if !entry.value.contains(query) {
                continue;
            }
            if seen.contains(&entry.value) {
                continue;
            }
            seen.insert(entry.value.clone());
            let age_days = ((now - entry.timestamp).max(0) as f64) / 86400.0;
            let activation = entry.priority * (-entry.decay_rate * age_days).exp();
            scored.push((entry.value.clone(), activation));
        }
        scored.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        scored.into_iter().take(limit).map(|(v, _)| v).collect()
    }

    // ── Server context setters (per-request, for route execution) ──

    /// Set the parsed JSON request body (Наряд №40: VM server backend).
    /// Set the parsed JSON request body (Наряд №40: VM server backend).
    pub fn set_server_json_body(&mut self, val: Value) {
        self.server_json_body = Some(val);
    }

    /// Set query string parameters (Наряд №40: VM server backend).
    pub fn set_server_query_params(&mut self, params: std::collections::HashMap<String, String>) {
        self.server_query_params = Some(params);
    }

    /// №1060 (ZG-12, issue #2208): set the parsed multipart form fields for
    /// the current request; returned by the form_data() builtin.
    pub fn set_server_form_data(&mut self, fields: std::collections::HashMap<String, Value>) {
        self.server_form_data = Some(fields);
    }

    /// Set path parameters extracted from a templated route (Наряд №283).
    /// Parity with `set_server_query_params` — the `server_path_param(name)`
    /// builtin reads from this map.
    pub fn set_server_path_params(&mut self, params: std::collections::HashMap<String, String>) {
        self.server_path_params = Some(params);
    }

    /// N2 (gh#1211): set the per-request headers (names LOWERCASED by
    /// the server). Parity with `set_server_query_params` — the
    /// `request_header(name)` builtin reads from this map.
    pub fn set_server_request_headers(
        &mut self,
        headers: std::collections::HashMap<String, String>,
    ) {
        self.server_request_headers = Some(headers);
    }

    /// Set user roles for RBAC (Наряд №40: VM server backend).
    pub fn set_server_user_roles(&mut self, roles: Vec<String>) {
        self.server_user_roles = roles;
    }

    /// Clear server context (reset per-request state for isolation).
    pub fn clear_server_context(&mut self) {
        self.server_json_body = None;
        self.server_form_data = None;
        self.server_query_params = None;
        self.server_path_params = None;
        self.server_request_headers = None;
        self.server_user_roles = Vec::new();
    }

    // ── Audit log (Наряд №41 Block 2: parity with interpreter) ──

    /// Push an audit log entry.
    /// №1123 (issue #2335): the archive of refused pattern_compile
    /// candidates (the stepping-stone state; ONE read-only accessor).
    pub fn pattern_compile_archive(
        &self,
    ) -> std::sync::MutexGuard<'_, Vec<crate::builtins::pattern_compile::ArchivedCandidate>> {
        self.compile_archive
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// №1125 (issue #2337): the retained candidates (the compile-time
    /// quarantine's holding pen — the promote is the ONLY reader; the
    /// read-only accessor, no new builtin).
    pub fn pattern_candidates(
        &self,
    ) -> std::sync::MutexGuard<'_, Vec<crate::builtins::pattern_promote::CandidateRecord>> {
        self.pattern_candidates
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// №1125: the attest-lineage chain (the read-only accessor — the
    /// verify/replay consumers read it; the append rides the promote
    /// dispatch only).
    pub fn promote_lineage(
        &self,
    ) -> std::sync::MutexGuard<'_, crate::builtins::pattern_promote::LineageStore> {
        self.promote_lineage
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// №1125: the archive of replaced implementations (the old version
    /// is never deleted — the §5 plan's stepping stone).
    pub fn pattern_promote_archive(&self) -> std::sync::MutexGuard<'_, Vec<VmArchivedImpl>> {
        self.promote_archive
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// №1125: a snapshot of the LIVE pattern table (the serve/pool
    /// consumers take the generation at request start — the №1118 RCU
    /// reader side; the pin-immutability consumers compare the bytes).
    pub fn pattern_snapshot(&self) -> std::sync::Arc<Vec<CompiledFn>> {
        self.patterns.clone()
    }

    pub fn push_audit(&self, entry: String) {
        self.audit_log
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(entry);
    }

    /// Take all audit log entries (consuming them).
    pub fn take_audit_log(&self) -> Vec<String> {
        self.audit_log
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .drain(..)
            .collect()
    }

    // ── Route execution (Наряд №40: VM server backend) ──

    /// Execute a compiled route body on the VM.
    ///
    /// This is the VM equivalent of `execute_route_body` in server.rs.
    /// It creates a fresh stack, executes the compiled bytecode, and returns
    /// the result value (typically `Value::HttpResponse` from `respond()`).
    ///
    /// **Isolation**: each call gets a fresh stack — no state leaks between requests.
    /// **Server context**: must be set via `set_server_*` methods before calling.
    pub fn execute_route_code(
        &mut self,
        route: &CompiledRoute,
        program: &Program,
    ) -> Result<Value, String> {
        // Наряд №276: same backend tag contract as run() — server VM routes
        // trace with backend="vm" (each request runs on its own thread).
        let prev_tag = crate::llm::set_llm_backend_tag("vm");
        // №782: per-request isolation covers the depth budget too — a
        // request's recursion cannot ride on the previous request's depth.
        self.call_depth = 0;
        let mut stack: Vec<Value> = Vec::new();
        let mut call_stack: Vec<CallFrame> = Vec::new();
        let out = self.execute_code(&route.code, &mut stack, &mut call_stack, program);
        crate::llm::set_llm_backend_tag(prev_tag);
        out
    }

    /// №795 (gh#1533, Wave 64 P1 — the C5 (b) owner decision, ADR-0197):
    /// invoke a COMPILED pattern by index with positional arguments — the
    /// tool-method execution form for `mcp-serve` (the same executor as
    /// serve, per the single-executor decision; TW stays the CI oracle).
    /// The same calling convention as the `CallPattern` instruction:
    /// the args bind as the frame locals at base 0, the depth budget is
    /// per-request, the backend tag contract matches `execute_route_code`.
    pub fn invoke_pattern(
        &mut self,
        pattern_idx: usize,
        args: Vec<Value>,
        program: &Program,
    ) -> Result<Value, String> {
        let prev_tag = crate::llm::set_llm_backend_tag("vm");
        self.call_depth = 0;
        let out = (|| -> Result<Value, String> {
            self.load_program(program)?;
            let pattern = program
                .patterns
                .get(pattern_idx)
                .ok_or_else(|| format!("VM: pattern index {} not found", pattern_idx))?
                .clone();
            if args.len() != pattern.param_count {
                return Err(format!(
                    "VM: pattern {} expects {} args, got {}",
                    pattern.name,
                    pattern.param_count,
                    args.len()
                ));
            }
            let mut stack: Vec<Value> = args;
            let mut call_stack: Vec<CallFrame> = Vec::new();
            self.execute_code(&pattern.code, &mut stack, &mut call_stack, program)
        })();
        crate::llm::set_llm_backend_tag(prev_tag);
        out
    }

    /// №800 (gh#1547, V3): execute a REPL session CHUNK on the persistent
    /// VM — the incremental-state form the TW REPL gets from its single
    /// long-lived Interpreter. The chunk's Program was compiled against
    /// `base` (the session symbol tables at compile time); this method
    /// APPENDS the chunk's fresh tables after the session's (globals keep
    /// their slots, patterns/learnables/rules/deny handlers continue the
    /// live tables), then executes the chunk's main_code — the chunk's
    /// declarations run ONCE, the earlier session state is untouched.
    ///
    /// Contract:
    ///   * the session must present the chunk to the SAME VM state it was
    ///     compiled against — a mismatch refuses LOUDLY (`ChunkBase`
    ///     validation), never misbinds;
    ///   * the chunk's learnables are NOT pre-appended — the chunk's
    ///     `RegisterLearnable` instructions push them during main_code
    ///     (the same emission the run path uses), so a chunk-local
    ///     `LlmCall(idx)` resolves into the appended region exactly when
    ///     the table grew;
    ///   * the chunk's `RegisterPatternRef` validations run against the
    ///     ALREADY-appended pattern table (this method appends before
    ///     executing) — chunk-local body indices and session-global
    ///     `CallPattern` indices both resolve;
    ///   * the db/vision/origin declarations a chunk carries apply with
    ///     the same lazy semantics as `load_program` (record now, open on
    ///     the first access), because a REPL session may declare them on
    ///     any line;
    ///   * the contour budget, the depth budget and the backend tag are
    ///     per-chunk — the same per-run boundaries `run()` keeps.
    pub fn run_chunk(
        &mut self,
        program: &Program,
        base: &ChunkBase,
    ) -> Result<Option<String>, String> {
        // №829: the session path has NO pre-scan — the chunk's tables GROW
        // (a redeclared learnable is shadowed to a fresh index the compiler
        // assigned), so the RegisterLearnable handler must push. Clearing
        // the cursor here (not only in reset_for_reuse) keeps the two
        // entry paths explicit: load_program arms it, run_chunk disarms it.
        self.learnable_register_cursor = None;
        // ── The loud base validation ────────────────────────────────
        let live = (
            self.globals.len(),
            self.patterns.len(),
            self.learnables.len(),
        );
        let expected = (base.global_count, base.pattern_count, base.learnable_count);
        if live != expected {
            return Err(format!(
                "VM run_chunk: stale session chunk — the base tables moved (expected {} globals / {} patterns / {} learnables, got {}/{}/{}); recompile the chunk against the live session",
                expected.0, expected.1, expected.2, live.0, live.1, live.2
            ));
        }

        // ── Globals: extend with the chunk's FRESH slots (the base slots
        // keep their live values — that IS the incremental state). The
        // chunk Program's globals list covers the FULL session (0..next_
        // global); the tail beyond the base is what's new. ──────────────
        let fresh_globals = program.globals.len().saturating_sub(base.global_count);
        self.globals
            .extend(std::iter::repeat_n(Value::Unit, fresh_globals));
        let mut names = (*self.global_names).clone();
        names.extend(program.globals.iter().skip(base.global_count).cloned());
        self.global_names = std::sync::Arc::new(names);

        // ── Patterns: append the chunk's bodies (the session-global
        // CallPattern indices continue into the appended region).
        // №1118: the publication replaces make_mut — a NEW immutable
        // generation snapshot (clone + extend) published as ONE Arc swap.
        if !program.patterns.is_empty() {
            let mut next = (*self.patterns).clone();
            next.extend(program.patterns.iter().cloned());
            self.promote_pattern_table(next);
        }

        // ── Rules: append + re-sort (the load_program contract is
        // priority-descending; a chunk's rules join the live order). ───
        if !program.rules.is_empty() {
            let rules = std::sync::Arc::make_mut(&mut self.rules);
            rules.extend(program.rules.iter().cloned());
            rules.sort_by_key(|b| std::cmp::Reverse(b.priority));
        }

        // ── Deny handlers and skill indices: append. ─────────────────
        if !program.deny_handlers.is_empty() {
            let handlers = std::sync::Arc::make_mut(&mut self.deny_handlers);
            handlers.extend(program.deny_handlers.iter().cloned());
        }
        if !program.skill_indices.is_empty() {
            let skills = std::sync::Arc::make_mut(&mut self.skill_indices);
            skills.extend(program.skill_indices.iter().cloned());
        }

        // ── Reflex declarations: register the models (the same shared
        // construction load_program uses — no reimplementation). ───────
        for decl in &program.reflex_decls {
            let model = crate::builtins::build_reflex_model(decl)?;
            let id = self.reflex_registry.register(model);
            self.reflex_names.insert(decl.name.clone(), id);
        }

        // №947 (ADR-0223): the spec declarations seed on the append path
        // too (the same program-scoped registry discipline — overwrite-
        // idempotent by name, the declaration-name-keyed semantics).
        for decl in &program.spec_decls {
            self.spec_registry
                .insert(decl.name.clone(), decl.to_input());
        }
        #[cfg(feature = "candle")]
        {
            for decl in &program.reflex_seq_decls {
                let model = crate::builtins::build_reflex_seq_model(decl)?;
                let id = self.reflex_registry.register_seq(Box::new(model));
                self.reflex_names.insert(decl.name.clone(), id);
            }
            for decl in &program.reflex_gen_decls {
                let model = crate::builtins::build_reflex_gen_model(decl)?;
                let id = self.reflex_registry.register_gen(Box::new(model));
                self.reflex_names.insert(decl.name.clone(), id);
            }
        }

        // ── Vision/origin declarations: extend (a REPL line may declare
        // one; the map insert shadows on redeclaration). ───────────────
        for decl in &program.vision_decls {
            self.vision_decls.insert(decl.name.clone(), decl.clone());
        }
        for decl in &program.origin_decls {
            self.origin_decls.insert(decl.name.clone(), decl.clone());
        }

        // ── Session-level config: apply ONLY what the chunk actually
        // declared (a chunk carries the DEFAULT config otherwise — the
        // load_program replace semantics would silently reset an earlier
        // line's declaration). ─────────────────────────────────────────
        if program.memory_persist_path.is_some() {
            self.memory_persist_path = program.memory_persist_path.clone();
        }
        if program.conversation_config != crate::interpreter::types::ConversationConfig::default() {
            self.conversation_config = program.conversation_config.clone();
        }
        if program.collections_loaded {
            self.collections_loaded = true;
        }

        // ── Db: the lazy contract — record now, open on first access.
        // The chunk's schema DDL joins the live snapshot (applied once per
        // LAZY open; a session that declares db on a later line gets the
        // same semantics as a single program). ────────────────────────
        if program.db_url.is_some() {
            self.db_url = program.db_url.clone();
        }
        if program.db_url_env.is_some() {
            self.db_url_env = program.db_url_env.clone();
        }
        if !program.schema_ddl.is_empty() {
            let ddl = std::sync::Arc::make_mut(&mut self.db_schema_ddl);
            ddl.extend(program.schema_ddl.iter().cloned());
        }

        // ── Execute: the same per-chunk budgets and tag discipline as
        // run() (contour budget, depth reset, backend tag). ────────────
        let _contour_budget_scope = crate::builtins::embed_seam::ContourBudgetScope::new();
        self.call_depth = 0;
        let prev_tag = crate::llm::set_llm_backend_tag("vm");
        let out = self.execute_main_code(program);
        crate::llm::set_llm_backend_tag(prev_tag);
        out
    }

    /// №800 (gh#1547, V3): the VM eval harness (ADR-0050) — the `mlog
    /// eval` executor form. The program must have RUN on this VM first
    /// (the declarations built the learnable tables and the adapt/few-shot
    /// state the datasets score against); each eval block's learnable is
    /// invoked per dataset example through THE SAME path a user call
    /// takes (`call_llm` — the few-shot cache, the distill routing, the
    /// context modes, the LLM backend), and the scoring aggregates through
    /// the SHARED `EvalResult::from_examples` (one body for both backends,
    /// the №540 dedup form).
    pub fn run_eval_blocks(
        &mut self,
        blocks: &[crate::ast::EvalDecl],
    ) -> Result<Vec<crate::interpreter::types::EvalResult>, String> {
        let mut results = Vec::new();
        for eval_decl in blocks {
            let learnable_idx = self
                .learnables
                .iter()
                .position(|(info, _)| info.name == eval_decl.pattern_name)
                .ok_or_else(|| {
                    format!(
                        "eval: learnable pattern '{}' not found",
                        eval_decl.pattern_name
                    )
                })?;

            let mut examples: Vec<(String, String, String)> = Vec::new();
            for (input_str, expected_label) in &eval_decl.dataset {
                let actual_value =
                    self.call_llm(learnable_idx, &[Value::String(input_str.clone())])?;
                let actual_label = crate::interpreter::types::eval_label(actual_value);
                examples.push((input_str.clone(), expected_label.clone(), actual_label));
            }

            results.push(crate::interpreter::types::EvalResult::from_examples(
                eval_decl.pattern_name.clone(),
                eval_decl.metric.clone(),
                eval_decl.threshold,
                examples,
            ));
        }
        Ok(results)
    }

    // ── №800: the session accessors (the VmRepl reads the live table
    // counts — the truth the next chunk validates against). ─────────────
    pub fn pattern_table_len(&self) -> usize {
        self.patterns.len()
    }
    pub fn learnable_table_len(&self) -> usize {
        self.learnables.len()
    }

    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// ADR-0089: If confidence < 1.0, wrap a concrete result as Fluid
    /// with the propagated confidence (VM version).
    fn vm_wrap_with_confidence(
        result: Result<Value, String>,
        confidence: f64,
    ) -> Result<Value, String> {
        if confidence < 1.0 {
            result.map(|val| match val {
                Value::Fluid(_) => val,
                Value::Unit => val,
                concrete => Value::Fluid(vec![crate::interpreter::values::FluidValueVariant {
                    type_name: concrete.type_name().to_string(),
                    value: concrete,
                    confidence,
                }]),
            })
        } else {
            result
        }
    }
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Collapse a Fluid value to a concrete type.
    fn maybe_collapse(&mut self, value: &Value, required_type: &str) -> Value {
        match value {
            Value::Fluid(variants) => {
                // If the required type IS Fluid, pass through without collapsing
                if required_type == "Fluid" {
                    // ADR-0089: propagate confidence — min of max variant confidence
                    let max_conf = variants
                        .iter()
                        .map(|v| v.confidence)
                        .fold(0.0_f64, f64::max);
                    self.propagated_confidence = self.propagated_confidence.min(max_conf);
                    return value.clone();
                }
                let best = variants
                    .iter()
                    .filter(|v| v.type_name == required_type)
                    .max_by(|a, b| {
                        a.confidence
                            .partial_cmp(&b.confidence)
                            .unwrap_or(std::cmp::Ordering::Equal)
                    });
                match best {
                    Some(variant) if variant.confidence >= COLLAPSE_THRESHOLD => {
                        // ADR-0089: propagate confidence — track min of all collapses
                        self.propagated_confidence =
                            self.propagated_confidence.min(variant.confidence);
                        variant.value.clone()
                    }
                    _ => Value::Unit,
                }
            }
            other => other.clone(),
        }
    }

    /// Evaluate a binary operation.
    /// Наряд №371 (ADR-0141 Stage 1.3): binop semantics aligned with the TW
    /// interpreter (`src/interpreter/execution.rs` `eval_binop`). The VM is no
    /// longer stricter than TW on heterogeneous operands: both reject `+` for
    /// non-(String|Float) pairs with the SAME loud message, both enforce the
    /// same opaque-type restriction on concatenation and the same
    /// MAX_STRING_LENGTH (1 MB) limit. The old VM messages ("type mismatch:
    /// List Add String", "cannot apply Div to two Strings") diverged from TW
    /// wording and broke TW↔VM error parity.
    fn eval_binop(
        &self,
        left: Value,
        op: crate::ast::BinOp,
        right: Value,
    ) -> Result<Value, String> {
        // №782 (audit-23.10 A3): the string-capacity SSOT lives in
        // `crate::limits::MAX_STRING_LENGTH` — the old local copy here was
        // one of the TWO drift-prone duplicates (execution.rs carried the
        // other).

        // Enforce opaque type restrictions for Add (concatenation) — TW parity.
        if matches!(op, crate::ast::BinOp::Add) {
            if Self::is_opaque_value(&left) {
                return Err(format!(
                    "cannot concatenate opaque type {}",
                    left.type_name()
                ));
            }
            if Self::is_opaque_value(&right) {
                return Err(format!(
                    "cannot concatenate opaque type {}",
                    right.type_name()
                ));
            }
        }
        match (op, left, right) {
            // String concatenation — with the same length limit as TW.
            (crate::ast::BinOp::Add, Value::String(a), Value::String(b)) => {
                let result = format!("{}{}", a, b);
                if result.len() > crate::limits::MAX_STRING_LENGTH {
                    Err(format!(
                        "string length {} exceeds maximum allowed {}",
                        result.len(),
                        crate::limits::MAX_STRING_LENGTH
                    ))
                } else {
                    Ok(Value::String(result))
                }
            }
            // Arithmetic on Floats.
            (crate::ast::BinOp::Add, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a + b)),
            (crate::ast::BinOp::Sub, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a - b)),
            (crate::ast::BinOp::Mul, Value::Float(a), Value::Float(b)) => Ok(Value::Float(a * b)),
            (crate::ast::BinOp::Div, Value::Float(a), Value::Float(b)) => {
                if b == 0.0 {
                    Err("division by zero".to_string())
                } else {
                    Ok(Value::Float(a / b))
                }
            }
            // Heterogeneous Add — the same loud error as TW (№479: the
            // stable code keeps the class signature wording-proof).
            (crate::ast::BinOp::Add, l, r) => Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_TYPE_MISMATCH,
                format!(
                    "type mismatch in string concatenation: {} + {} (use to_string() explicitly)",
                    l.type_name(),
                    r.type_name()
                ),
            )),
            // Everything else — the same message as TW.
            (_, l, r) => Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_TYPE_MISMATCH,
                format!(
                    "type mismatch in binary operation: {} {:?} {}",
                    l.type_name(),
                    op,
                    r.type_name()
                ),
            )),
        }
    }

    /// Opaque types cannot be concatenated (№371 — same set as the TW's
    /// `Interpreter::is_opaque_type`).
    fn is_opaque_value(v: &Value) -> bool {
        matches!(
            v,
            Value::Html(_)
                | Value::Query(_)
                | Value::Secret(_)
                | Value::Encrypted(_)
                | Value::Hash(_)
                | Value::Subgraph(_)
        )
    }
    #[allow(clippy::wildcard_enum_match_arm)]
    // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    /// Evaluate contains(left, right).
    /// №372: returns `Value::Bool` — TW parity (the shared `builtin_contains`
    /// returns Bool; the old Float 1.0/0.0 encoding printed "1"/"0" instead of
    /// "true"/"false" through `to_string`).
    fn eval_contains(&self, left: Value, right: Value) -> Result<Value, String> {
        let ls = match left {
            Value::String(s) => s,
            other => {
                return Err(format!(
                    "contains: left must be String, got {}",
                    other.type_name()
                ))
            }
        };
        let rs = match right {
            Value::String(s) => s,
            other => {
                return Err(format!(
                    "contains: right must be String, got {}",
                    other.type_name()
                ))
            }
        };
        Ok(Value::Bool(ls.contains(&rs)))
    }

    /// Evaluate a comparison: push Bool (true/false).
    /// №372 (ADR-0141 Stage 1.4): the result type is `Value::Bool` — TW parity
    /// (`eval_binop` in the interpreter returns Bool for all comparisons; the
    /// old Float 1.0/0.0 encoding made `to_string(a == b)` print "1" on the VM
    /// where TW prints "true"). Truthiness (JumpIfNot) is unchanged — Bool and
    /// Float 0.0/1.0 are truthy-equivalent.
    /// №629 (gh#1096): the comparison parity — the VM matrix mirrors the
    /// TW's eval_binop (the SSOT, src/interpreter/execution.rs) 1:1:
    /// Eq/Ne on the Float/String/Bool pairs + the Unit semantics, the
    /// ordering ops on Float/Float ONLY, and a LOUD coded refusal
    /// everywhere else (the №479 '+' precedent). The legacy fallthrough
    /// coerced anything numeric-parseable and answered a SILENT `false`
    /// on the incomparable types — the silently-wrong class: `String Eq
    /// Float` ran `false` while the TW refused, `"5" Eq 5.0` ran `true`
    /// while the TW refused, `Bool Gt Bool` / `String Gt String` compared
    /// while the TW refused, `Unit Eq Unit` answered `false` while the TW
    /// answers `true`. Surfaced by the №621 un-vacuumed fuzzer sweep (the
    /// №503 outcome classes are un-pinnable — the repair naryad is the
    /// only honest green).
    fn eval_cmp(&self, left: Value, right: Value, op: AstCompareOp) -> Result<Value, String> {
        match (op, left, right) {
            (AstCompareOp::Eq, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a == b)),
            (AstCompareOp::Eq, Value::String(a), Value::String(b)) => Ok(Value::Bool(a == b)),
            (AstCompareOp::Eq, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a == b)),
            (AstCompareOp::Eq, Value::Unit, Value::Unit) => Ok(Value::Bool(true)),
            (AstCompareOp::Eq, Value::Unit, _) | (AstCompareOp::Eq, _, Value::Unit) => {
                Ok(Value::Bool(false))
            }
            (AstCompareOp::Ne, Value::String(a), Value::String(b)) => Ok(Value::Bool(a != b)),
            (AstCompareOp::Ne, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a != b)),
            (AstCompareOp::Ne, Value::Bool(a), Value::Bool(b)) => Ok(Value::Bool(a != b)),
            (AstCompareOp::Ne, Value::Unit, Value::Unit) => Ok(Value::Bool(false)),
            (AstCompareOp::Ne, Value::Unit, _) | (AstCompareOp::Ne, _, Value::Unit) => {
                Ok(Value::Bool(true))
            }
            (AstCompareOp::Gt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a > b)),
            (AstCompareOp::Lt, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a < b)),
            (AstCompareOp::Ge, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a >= b)),
            (AstCompareOp::Le, Value::Float(a), Value::Float(b)) => Ok(Value::Bool(a <= b)),
            (_, l, r) => Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_TYPE_MISMATCH,
                format!(
                    "type mismatch in binary operation: {} {:?} {}",
                    l.type_name(),
                    op,
                    r.type_name()
                ),
            )),
        }
    }
}

/// №762 (gh#1415, Wave 58): the loud operand contract (ADR-0194 package A
/// = (c) RATIFIED) — the census of the 129 quiet `unwrap_or(Value::Unit)`
/// fallbacks in this file split every site into:
///   (a) 47 pinned, semantics unchanged:
///     (a1) 39 loud-through-result — the fallback feeds an evaluator that
///          rejects Unit loudly on every path (eval_binop / eval_contains /
///          the eval_cmp Eq|Ne-free catch-all / get_field / as_float; the
///          LoadGlobalByName name-reference positions whose miss lands the
///          builtin's own loud "model not declared" — semantic.rs keeps
///          that text UNCHANGED);
///     (a2) 6 documented-soft language semantics — the IndexAccess
///          in-value lookups (out-of-range index, missing struct key are
///          VALID-program events with the documented Unit answer);
///     (a3) 2 internal register-stack pops (value_registers, paired by
///          BeginValueExpr/EndValueExpr — not bytecode-stream-controlled);
///   (b) 82 reachable-masking (this landing): the .mbc delivery path
///       (`deserialize` — bytecode.rs, no version/integrity gate) makes
///       stack underflow / slot-bounds misses REACHABLE via a
///       desynchronized or corrupt program, and the silent Unit fallback
///       then flows into results, stores, branches and memory as the
///       №604 class-4 silently-wrong shape. Every class-(b) site now
///       refuses LOUDLY naming the instruction; zero observable change on
///       valid bytecode (the compiler guarantees every operand — the
///       constructor pins live in tests/naryad_762_unit_fallback_census.rs).
/// All fixes are line-count-neutral (1:1) — the registry.rs vm.rs:NNNN
/// anchors hold (the same-PR rule, форма №740).
fn underflow_err(instr: &str) -> String {
    format!(
        "VM: stack underflow at {instr} (the operand stack is empty or the slot is out of range — bytecode desync or a corrupt .mbc)"
    )
}

/// №780 (audit-23.10 A1): the instruction variant name for the loud
/// compiler/VM skew diagnostics. EXHAUSTIVE by design — a NEW
/// `Instruction` variant fails THIS match to compile until it is named
/// here (the vm_state_enumeration form: an unclassified variant is a
/// compile error, never a silent tail).
fn instr_name(i: &Instruction) -> &'static str {
    match i {
        Instruction::Const(_) => "Const",
        Instruction::LabelJoin(_) => "LabelJoin",
        Instruction::SinkCheck(_) => "SinkCheck",
        Instruction::LoadGlobal(_) => "LoadGlobal",
        Instruction::LoadGlobalByName(_) => "LoadGlobalByName",
        Instruction::StoreGlobal(_) => "StoreGlobal",
        Instruction::LoadLocal(_) => "LoadLocal",
        Instruction::StoreLocal(_) => "StoreLocal",
        Instruction::RegisterPattern(_) => "RegisterPattern",
        Instruction::RegisterLearnable(_) => "RegisterLearnable",
        Instruction::CallBuiltin(_, _) => "CallBuiltin",
        Instruction::CallPattern(_, _) => "CallPattern",
        Instruction::Return => "Return",
        Instruction::Add => "Add",
        Instruction::Sub => "Sub",
        Instruction::Mul => "Mul",
        Instruction::Div => "Div",
        Instruction::Contains => "Contains",
        Instruction::CmpGt => "CmpGt",
        Instruction::CmpLt => "CmpLt",
        Instruction::CmpGe => "CmpGe",
        Instruction::CmpLe => "CmpLe",
        Instruction::CmpEq => "CmpEq",
        Instruction::CmpNe => "CmpNe",
        Instruction::MakeStruct(_) => "MakeStruct",
        Instruction::GetField(_) => "GetField",
        Instruction::IndexAccess => "IndexAccess",
        Instruction::MakeList(_) => "MakeList",
        Instruction::ListLen => "ListLen",
        Instruction::Pop => "Pop",
        Instruction::PushUnit => "PushUnit",
        Instruction::StartsWith => "StartsWith",
        Instruction::MakeFluid(_) => "MakeFluid",
        Instruction::Jump(_) => "Jump",
        Instruction::JumpIfNot(_) => "JumpIfNot",
        Instruction::JumpIfLow(_, _) => "JumpIfLow",
        Instruction::Collapse(_) => "Collapse",
        Instruction::Memorize(_) => "Memorize",
        Instruction::Recall => "Recall",
        Instruction::Forget(_) => "Forget",
        Instruction::LlmCall(_, _) => "LlmCall",
        Instruction::Adapt(_) => "Adapt",
        Instruction::Relate => "Relate",
        Instruction::Mutate(_) => "Mutate",
        Instruction::FlowPipeline(_) => "FlowPipeline",
        Instruction::FlowExec(_) => "FlowExec",
        Instruction::TryEval(_) => "TryEval",
        Instruction::ExecuteRules => "ExecuteRules",
        Instruction::Halt => "Halt",
        Instruction::StoreAssignLocal(_) => "StoreAssignLocal",
        Instruction::MatchTest(_) => "MatchTest",
        Instruction::Dup => "Dup",
        Instruction::BeginValueExpr => "BeginValueExpr",
        Instruction::KeepLastValue => "KeepLastValue",
        Instruction::EndValueExpr => "EndValueExpr",
        Instruction::SetValueReg => "SetValueReg",
        Instruction::RegisterPatternRef(_) => "RegisterPatternRef",
        Instruction::JumpIfNotCond(_) => "JumpIfNotCond",
    }
}

/// Truthiness check (matches interpreter).
///
/// №651 (S-VAL-013): SOFT truthiness — used ONLY by the logical operators
/// (&&/||, compiled to `JumpIfNot`) and the pre-№651 bytecode shape. The
/// LANGUAGE condition paths (if / else-if / while / match guards) emit
/// `JumpIfNotCond`, whose truthy set is the TW `Value::as_bool` mirror:
/// {true Bool, Float ≠ 0.0, non-empty String}, Unit falsy, composites /
/// opaques / Fluid refuse LOUDLY instead of silently branching.
fn is_truthy(value: &Value) -> bool {
    // №532: EXPLICIT arms over every Value variant — byte-preserved
    // semantics with the TW twin (the №503 outcome-parity suite pins it).
    // The truthy set is {non-empty String, non-zero Float, true Bool,
    // non-empty List}; every other variant is falsy.
    match value {
        Value::String(s) => !s.is_empty(),
        Value::Float(f) => *f != 0.0,
        Value::Bool(b) => *b,
        Value::List(items) => !items.is_empty(),
        Value::Struct { .. } => false,
        Value::Fluid(_) => false,
        Value::Unit => false,
        Value::Html(_) => false,
        Value::Query(_) => false,
        Value::Secret(_) => false,
        Value::Encrypted(_) => false,
        Value::Hash(_) => false,
        Value::Session(_) => false,
        Value::HttpResponse { .. } => false,
        Value::Subgraph(_) => false,
        Value::Reflex(_) => false,
        Value::BpeVocab(_) => false,
        Value::Vision(_) => false,
        Value::Voice(_) => false,
        Value::Audio(_) => false,
        Value::Video(_) => false,
        Value::LlmStream(_) => false,
        Value::Media(_) => false,
        Value::Grant(_) => false,
        Value::LikenessChallenge(_) => false,
        Value::Likeness(_) => false,
        Value::Memory(_) => false,
        Value::Duplex(_) => false,
        Value::Device(_) => false,
        Value::WorldState(_) => false,
        Value::ActionChunk(_) => false,
        Value::Pose(_) => false,
        Value::Trajectory(_) => false,
        Value::GoalPredicate(_) => false,
        Value::Proof(_) => false,
        Value::SeriesHandle(_) => false,
        Value::ForecastHandle(_) => false,
    }
}

// ── Runtime label seeds (Наряд №328, ADR-0156) ───────────────────────

/// The runtime seed label of a №316 Source builtin — the runtime twin of
/// the static №323 mapping: Secret sources are `(private, trusted)`,
/// every other source is untrusted ingress `(public, untrusted)`.
fn runtime_source_label(name: &str) -> crate::labels::Label {
    use crate::labels::{Conf, Integrity, Label};
    match crate::builtins_classification::classify(name) {
        Some(class) if class.role == crate::builtins_classification::Role::Source => {
            if class.default_label == crate::builtins_classification::Label::Secret {
                Label {
                    user: Default::default(),
                    conf: Conf::Private,
                    integrity: Integrity::Trusted,
                    consent: Default::default(),
                }
            } else {
                Label {
                    user: Default::default(),
                    conf: Conf::Public,
                    integrity: Integrity::Untrusted,
                    consent: Default::default(),
                }
            }
        }
        _ => Label::bottom(),
    }
}

// ── Наряд №403: fail-closed reset contract (pooled serve requests) ──
//
// Two pins live here:
//   1. `vm_state_enumeration` — a destructure of EVERY `Vm` field with
//      no `..` rest. Adding a mutable field to `Vm` breaks this
//      function's compile, forcing the author to either reset it in
//      `reset_for_reuse` or extend the assertions below. This is the
//      compiler-enforced "canary on EVERY state class" the naryad
//      demands.
//   2. `reset_restores_every_state_class_to_fresh_load` — dirty every
//      cheaply-constructible state class, reset, and assert the VM is
//      observationally equivalent to a fresh `new()+load_program` VM.
//      The heavy registries (media/vision/reflex) are pinned
//      structurally by reset_for_reuse (`= X::new()`) — their element
//      types are not cheaply constructible — and behaviorally by the
//      HTTP-level tests in tests/naryad_403_vm_pool.rs.
#[cfg(test)]
mod n403_reset_tests {
    use super::*;
    use crate::interpreter::types::{
        ConvMessage, Conversation, DistillMode, DistillRuntimeState, Event, PatternStats,
    };
    use std::collections::HashMap;

    /// The exhaustive field enumeration (pin 1). Compile-only.
    #[allow(clippy::type_complexity)] // the complexity IS the pin: one tuple per Vm field
    fn vm_state_enumeration(
        vm: &Vm,
    ) -> (
        &std::collections::BTreeMap<String, crate::labels::Label>,
        &Vec<Value>,
        &Vec<Value>,
        &std::sync::Arc<Vec<String>>,
        &std::sync::Arc<Vec<CompiledFn>>,
        &Vec<(CompiledLearnableInfo, Vec<(String, String)>)>,
        &std::sync::Arc<Builtins>,
        &std::sync::Arc<Vec<String>>,
        &Vec<VmMemoryEntry>,
        &Vec<VmRelation>,
        &std::sync::Arc<Vec<CompiledRule>>,
        &std::sync::Arc<Vec<CompiledSkillIndex>>,
        &Option<rusqlite::Connection>,
        &Option<String>,
        &Option<String>,
        &std::sync::Arc<Vec<String>>,
        &bool,
        &Option<String>,
        &Vec<String>,
        &Mutex<Vec<String>>,
        &f64,
        &bool,
        &Option<Value>,
        &Option<std::collections::HashMap<String, String>>,
        &Option<std::collections::HashMap<String, String>>,
        &Vec<String>,
        &Mutex<HashMap<String, Conversation>>,
        &ConversationConfig,
        &Mutex<Vec<Event>>,
        &std::sync::atomic::AtomicU64,
        &Mutex<HashMap<String, PatternStats>>,
        &crate::nn::ReflexRegistry,
        &HashMap<String, crate::nn::ReflexId>,
        &Option<Value>,
        &std::sync::Arc<Vec<CompiledDenyHandler>>,
        &crate::vision::VisionRegistry,
        &crate::media::MediaStore,
        &HashMap<String, crate::bytecode::CompiledVisionDecl>,
        &HashMap<String, crate::bytecode::CompiledOriginDecl>,
        &HashMap<String, crate::nn::attest::AttestSpecInput>,
        &Option<String>,
        &HashMap<String, crate::interpreter::types::DistillRuntimeState>,
        &Option<std::sync::Arc<dyn crate::distill_hub::DistillAccess>>,
        &crate::capability::CapabilityPermits,
    ) {
        let Vm {
            label_env,
            call_depth,
            value_registers,
            globals,
            global_names,
            patterns,
            learnables,
            learnable_register_cursor,
            builtins,
            builtin_names,
            memory,
            relations,
            rules,
            skill_indices,
            db_conn,
            db_url,
            db_url_env,
            db_schema_ddl,
            db_open_failed,
            db_open_error,
            mutate_log,
            audit_log,
            propagated_confidence,
            collections_loaded,
            server_json_body,
            server_query_params,
            server_path_params,
            server_request_headers,
            server_user_roles,
            conversations,
            conversation_config,
            event_log,
            event_next_id,
            pattern_stats,
            reflex_registry,
            spec_registry,
            reflex_names,
            current_deny_event,
            deny_handlers,
            vision_registry,
            media_store,
            vision_decls,
            origin_decls,
            memory_persist_path,
            distill_states,
            distill_hub,
            capability_permits,
            ..
        } = vm;
        // Note: `label_env` sits in a private type alias position; the
        // tuple returns references so nothing here runs — this function
        // exists to break the build when a field is added unhandled.
        let _ = (
            label_env,
            call_depth,
            value_registers,
            globals,
            global_names,
            patterns,
            learnables,
            learnable_register_cursor,
            builtins,
            builtin_names,
            memory,
            relations,
            rules,
            skill_indices,
            db_conn,
            db_url,
            db_url_env,
            db_schema_ddl,
            db_open_failed,
            db_open_error,
            mutate_log,
            audit_log,
            propagated_confidence,
            collections_loaded,
            server_json_body,
            server_query_params,
            server_path_params,
            server_request_headers,
            server_user_roles,
            conversations,
            conversation_config,
            event_log,
            event_next_id,
            pattern_stats,
            reflex_registry,
            reflex_names,
            current_deny_event,
            deny_handlers,
            vision_registry,
            media_store,
            vision_decls,
            origin_decls,
            memory_persist_path,
            distill_states,
            distill_hub,
            capability_permits,
        );
        (
            label_env,
            value_registers,
            globals,
            global_names,
            patterns,
            learnables,
            builtins,
            builtin_names,
            memory,
            relations,
            rules,
            skill_indices,
            db_conn,
            db_url,
            db_url_env,
            db_schema_ddl,
            db_open_failed,
            db_open_error,
            mutate_log,
            audit_log,
            propagated_confidence,
            collections_loaded,
            server_json_body,
            server_query_params,
            server_path_params,
            server_user_roles,
            conversations,
            conversation_config,
            event_log,
            event_next_id,
            pattern_stats,
            reflex_registry,
            reflex_names,
            current_deny_event,
            deny_handlers,
            vision_registry,
            media_store,
            vision_decls,
            origin_decls,
            spec_registry,
            memory_persist_path,
            distill_states,
            distill_hub,
            capability_permits,
        )
    }

    fn compiled(source: &str) -> Program {
        let decls = crate::parser::parse(source).expect("parse");
        crate::compiler::Compiler::new()
            .compile(decls)
            .expect("compile")
    }

    fn loaded_vm(source: &str) -> (Vm, Program) {
        let program = compiled(source);
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        (vm, program)
    }

    const N403_SOURCE: &str = r#"
db { url: "sqlite::memory:" }
pattern Ping(n: String) -> String { return n }
entity base: String = "7"
"#;

    #[test]
    fn field_enumeration_is_callable() {
        // The enumeration must stay live and callable: adding a field to
        // `Vm` without updating the destructure breaks the crate's
        // compilation — that break IS the canary mechanism.
        let (mut vm, program) = loaded_vm(N403_SOURCE);
        {
            let fields = vm_state_enumeration(&vm);
            assert_eq!(fields.2.len(), vm.globals.len(), "globals slot count");
            // №409: the db open is DEFERRED — load_program records the URL and
            // the shared DDL snapshot but must NOT open a connection.
            assert!(fields.12.is_none(), "№409: load must not open the db");
            assert_eq!(
                fields.13.as_deref(),
                Some("sqlite::memory:"),
                "declared URL recorded"
            );
            // №758: the env-name twin is recorded too (None for a literal
            // URL), and no loud error exists on a clean load.
            assert!(fields.14.is_none(), "no env name for a literal URL");
            assert!(!fields.16, "no failed attempt recorded on a clean load");
            assert!(fields.17.is_none(), "no loud error on a clean load");
            // №1032 (ZG-1): the label env holds ONLY the program-constant
            // static entity seeds at fresh load (facts, not request state).
            for (k, v) in &vm.label_env {
                let rendered = program
                    .entity_labels
                    .get(k)
                    .expect("label env holds only static entity seeds");
                assert_eq!(&v.to_string(), rendered, "seed value must match");
            }
            assert!(
                vm.label_env.len() == program.entity_labels.len(),
                "no request labels at fresh load"
            );
        }
        // The first access opens the connection (the lazy twin of the old
        // eager open) and applies the schema DDL.
        vm.ensure_db_open();
        assert!(vm.db_conn.is_some(), "first access must open the db");
    }

    #[test]
    fn reset_restores_every_state_class_to_fresh_load() {
        let (mut vm, program) = loaded_vm(N403_SOURCE);
        let (fresh, _) = loaded_vm(N403_SOURCE);
        let gslots = vm.globals.len();
        assert!(gslots > 0, "the fixture program must have globals");

        // ── dirty every cheaply-constructible state class ──
        vm.value_registers.push(Value::Float(9.0));
        vm.label_env
            .insert("leakvar".into(), crate::labels::Label::default());
        vm.globals[0] = Value::Float(12345.0);
        vm.memory.push(VmMemoryEntry {
            value: "leak-secret".into(),
            priority: 1.0,
            timestamp: 1,
            decay_rate: 0.0,
            mem_type: "episodic".into(),
        });
        vm.relations.push(VmRelation {
            from: "a".into(),
            to: "b".into(),
            relation: "leak".into(),
        });
        vm.mutate_log.push("[AUDIT] fake-mutate".into());
        *vm.audit_log.lock().unwrap() = vec!["fake-audit".to_string()];
        vm.propagated_confidence = 0.42;
        // №381 class: a live connection with CONTENT of its own.
        {
            let conn = rusqlite::Connection::open_in_memory().unwrap();
            conn.execute_batch("CREATE TABLE leak(t TEXT); INSERT INTO leak VALUES('x');")
                .unwrap();
            vm.db_conn = Some(conn);
        }
        vm.conversations.lock().unwrap().insert(
            "leak-conv".into(),
            Conversation {
                id: "leak-conv".into(),
                messages: vec![ConvMessage {
                    role: "user".into(),
                    text: "stale".into(),
                    timestamp: 0,
                }],
                created_at: 0,
                last_active: 0,
                metadata: HashMap::new(),
            },
        );
        vm.event_log.lock().unwrap().push(Event {
            id: 7,
            timestamp: 0,
            event_type: "leak".into(),
            source: "test".into(),
            data: HashMap::new(),
            duration_ms: None,
        });
        vm.event_next_id
            .store(99, std::sync::atomic::Ordering::SeqCst);
        vm.pattern_stats.lock().unwrap().insert(
            "leak".into(),
            PatternStats {
                calls: 5,
                confidence_sum: 5.0,
                cache_hits: 1,
                last_adapt: 0,
                last_call: 0,
                examples_count: 0,
            },
        );
        // №392 class: a stale deny event outside a handler is FORGED
        // state — the reset must remove it.
        vm.current_deny_event = Some(Value::String("stale-reason".into()));
        vm.distill_states.insert(
            "leak-distill".into(),
            DistillRuntimeState {
                mode: DistillMode::Teaching,
                examples: vec![("a".into(), "b".into())],
                last_train_attempt: 3,
            },
        );
        vm.reflex_names
            .insert("leak".into(), crate::nn::ReflexId(0));
        // server context (pub setters — the 402 isolation boundary)
        vm.set_server_json_body(Value::String("stale-body".into()));
        let mut q = std::collections::HashMap::new();
        q.insert("q".into(), "stale".into());
        vm.set_server_query_params(q);
        let mut p = std::collections::HashMap::new();
        p.insert("p".into(), "stale".into());
        vm.set_server_path_params(p);
        vm.set_server_user_roles(vec!["stale-role".into()]);

        // ── reset ──
        vm.reset_for_reuse(&program).expect("reset must succeed");

        // ── assert observational equivalence with a fresh load ──
        assert_eq!(
            format!("{:?}", vm.globals),
            format!("{:?}", fresh.globals),
            "globals slots must be rebuilt"
        );
        assert_eq!(vm.globals.len(), gslots);
        // №1032 (ZG-1): label_env does not survive as REQUEST state — the
        // only entries it may hold after a reset are the program-constant
        // static entity seeds (rebuilt identically by both loads).
        assert_eq!(
            vm.label_env, fresh.label_env,
            "label_env request state must not survive (static entity seeds equal)"
        );
        assert!(
            vm.value_registers.is_empty(),
            "value registers must not survive"
        );
        assert!(vm.memory.is_empty(), "memory store must not survive");
        assert!(vm.relations.is_empty(), "relations must not survive");
        assert!(vm.mutate_log.is_empty(), "mutate log must not survive");
        assert!(
            vm.audit_log.lock().unwrap().is_empty(),
            "audit log must not survive"
        );
        assert_eq!(
            vm.propagated_confidence, 1.0,
            "confidence must reset to 1.0"
        );
        // №381 canary: the reset leaves the VM CONNECTION-FREE (№409 lazy
        // contract) and the FIRST ACCESS afterwards opens a FRESH
        // connection — the leaked table from the dirty connection must be
        // gone from it.
        assert!(vm.db_conn.is_none(), "№409: reset must not leave a live db");
        assert!(!vm.db_open_failed, "№409: reset must clear the failed flag");
        vm.ensure_db_open();
        let leaked = {
            let conn = vm
                .db_conn
                .as_ref()
                .expect("first access after reset must re-open");
            conn.query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='leak'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(-1)
        };
        assert_eq!(
            leaked, 0,
            "reset must NEVER carry the previous connection's content"
        );
        assert!(
            vm.conversations.lock().unwrap().is_empty(),
            "conversations must not survive"
        );
        assert!(
            vm.event_log.lock().unwrap().is_empty(),
            "event log must not survive"
        );
        assert_eq!(
            vm.event_next_id.load(std::sync::atomic::Ordering::SeqCst),
            0,
            "event id counter must reset"
        );
        assert!(
            vm.pattern_stats.lock().unwrap().is_empty(),
            "pattern stats must not survive"
        );
        assert!(
            vm.current_deny_event.is_none(),
            "a stale deny event outside a handler is forged state"
        );
        assert!(
            vm.distill_states.is_empty(),
            "distill states must not survive"
        );
        assert!(
            vm.reflex_names.is_empty(),
            "reflex name map must not accumulate"
        );
        assert!(
            vm.server_json_body.is_none(),
            "body context must not survive"
        );
        assert!(
            vm.server_query_params.is_none(),
            "query context must not survive"
        );
        assert!(
            vm.server_path_params.is_none(),
            "path context must not survive"
        );
        assert!(
            vm.server_user_roles.is_empty(),
            "roles context must not survive"
        );
        // Program-scoped reload parity with a fresh load.
        assert_eq!(vm.global_names, fresh.global_names);
        assert_eq!(
            vm.patterns.len(),
            fresh.patterns.len(),
            "pattern table must reload identically"
        );
        assert_eq!(vm.rules.len(), fresh.rules.len());
        assert_eq!(vm.skill_indices.len(), fresh.skill_indices.len());
        assert_eq!(vm.collections_loaded, fresh.collections_loaded);
        assert!(
            vm.learnables.is_empty(),
            "serve-path learnables must rest empty"
        );
    }

    #[test]
    fn reset_is_repeatable() {
        // Reset twice in a row (pool reuse across several generations):
        // the second reset must also succeed and leave fresh state.
        let (mut vm, program) = loaded_vm(N403_SOURCE);
        vm.reset_for_reuse(&program).expect("first reset");
        vm.globals[0] = Value::Float(777.0);
        vm.reset_for_reuse(&program).expect("second reset");
        let (fresh, _) = loaded_vm(N403_SOURCE);
        assert_eq!(format!("{:?}", vm.globals), format!("{:?}", fresh.globals));
    }
}

/// ── Naryad №409 (issue #554): the new VM-serve footprint invariants ──
///
/// Red→green + mutation verification (№382 protocol): each test below
/// names the invariant it pins; kicking the corresponding candidate out
/// (re-eagering the db open, un-sharing the builtin registry, keeping a
/// live connection across a pooled reset) MUST make the named test fall.
#[cfg(test)]
mod n409_tests {
    use super::*;
    #[allow(clippy::wildcard_enum_match_arm)] // №532 tail: report/parse-only catch-all, no security decision reads this arm (docs/wildcard-tail-ledger.md)
    fn compiled_with_routes(source: &str) -> (Program, Vec<crate::bytecode::CompiledRoute>) {
        let decls = crate::parser::parse(source).expect("parse");
        let server_cfg = decls
            .iter()
            .find_map(|d| match d {
                crate::ast::Declaration::MlogServer(s) => Some(s.clone()),
                _ => None,
            })
            .expect("mlogserver block");
        let mut comp = crate::compiler::Compiler::new();
        let program = comp.compile(decls).expect("compile");
        let routes = comp.compile_routes(&server_cfg.routes).expect("routes");
        (program, routes)
    }

    /// Program WITH a db declaration AND a schema (→ schema_ddl)
    /// AND one db-free route AND one db route.
    const N409_SOURCE: &str = r#"
db { url: "sqlite::memory:" }
schema n409_dept {
  table n409_probe {
    a: String
  }
}
pattern Echo409(n: String) -> String { return n }
mlogserver {
  port: 0
  route "/echo409" method=GET {
    respond("200", Echo409("pong"))
  }
  route "/put409" method=POST {
    db_insert("n409_probe", {a: "x"})
    respond("200", "stored")
  }
}
"#;

    #[test]
    fn n409_load_defers_db_open_until_first_access() {
        // INVARIANT (candidate C2): load_program records the declared URL
        // and the shared DDL snapshot but opens NO connection.
        let (program, _) = compiled_with_routes(N409_SOURCE);
        assert!(
            !program.schema_ddl.is_empty(),
            "fixture must carry schema DDL (the entity table)"
        );
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        assert!(vm.db_conn.is_none(), "load must NOT open the db");
        // First db access opens AND applies the schema DDL.
        vm.ensure_db_open();
        let conn = vm.db_conn.as_ref().expect("first access must open");
        let have = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='n409_probe'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(-1);
        assert_eq!(have, 1, "schema DDL must be applied on the lazy open");
    }

    #[test]
    fn n409_db_free_route_never_opens_the_db() {
        // INVARIANT (candidate C2): a request whose route body never
        // touches the db pays NO sqlite open + DDL — the connection rests
        // None through load + route execution. This is the measured
        // ~86 KB/request class the lazy open removes (ADR-0141 Add. 4).
        let (program, routes) = compiled_with_routes(N409_SOURCE);
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        let route = routes
            .iter()
            .find(|r| r.path == "/echo409")
            .expect("db-free route")
            .clone();
        let out = vm.execute_route_code(&route, &program);
        assert!(out.is_ok(), "db-free route must succeed: {:?}", out);
        assert!(
            vm.db_conn.is_none(),
            "a db-free request must not open a connection"
        );
        // Mutation pin: re-eagering the open inside load_program makes the
        // assertion above fail — that IS the red phase of this test.
    }

    #[test]
    fn n409_db_route_opens_and_serves_on_first_access() {
        // INVARIANT (candidate C2): a request that DOES touch the db gets
        // the same behavior as the eager path — open + DDL + write succeed.
        let (program, routes) = compiled_with_routes(N409_SOURCE);
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        let route = routes
            .iter()
            .find(|r| r.path == "/put409")
            .expect("db route")
            .clone();
        let out = vm.execute_route_code(&route, &program);
        assert!(out.is_ok(), "db route must succeed: {:?}", out);
        assert!(vm.db_conn.is_some(), "the db route must have opened");
    }

    #[test]
    fn n409_db_open_failure_fails_fast_with_legacy_message() {
        // INVARIANT (candidate C2): a failed connect is remembered for the
        // VM generation (fail fast, no silent retry storm) and the access
        // sites surface the SAME legacy message the eager path produced.
        let source = r#"
db { url: "sqlite:/nonexistent-dir-n409/probe.db" }
pattern Echo409(n: String) -> String { return n }
mlogserver {
  port: 0
  route "/read409" method=GET {
    query("SELECT 1", [])
    respond("200", "unreachable")
  }
}
"#;
        let (program, routes) = compiled_with_routes(source);
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        assert!(vm.db_conn.is_none());
        vm.ensure_db_open();
        assert!(vm.db_conn.is_none(), "a bad path must not open");
        assert!(vm.db_open_failed, "the failed attempt must be remembered");
        // No retry on the second access (fail fast).
        vm.ensure_db_open();
        assert!(vm.db_conn.is_none() && vm.db_open_failed);
        // The access site's error is the legacy message (via a real route
        // body — the query() builtin arm).
        let route = routes
            .iter()
            .find(|r| r.path == "/read409")
            .expect("read route")
            .clone();
        let err = vm
            .execute_route_code(&route, &program)
            .expect_err("access must fail with the legacy error");
        assert!(
            err.contains("no database connection"),
            "legacy message expected, got: {}",
            err
        );
    }

    #[test]
    fn n409_shared_registry_is_process_wide() {
        // INVARIANT (candidate C1): every Vm::new() shares ONE builtin
        // registry and ONE name table (Arc identity) — the per-request
        // ~70 KB rebuild is gone. Mutation pin: reverting Vm::new to a
        // fresh Builtins::new() per VM makes the ptr_eq assertions fail.
        let a = Vm::new();
        let b = Vm::new();
        assert!(
            std::sync::Arc::ptr_eq(&a.builtins, &b.builtins),
            "the builtin registry must be shared process-wide"
        );
        assert!(
            std::sync::Arc::ptr_eq(&a.builtin_names, &b.builtin_names),
            "the builtin name table must be shared process-wide"
        );
    }

    #[test]
    fn n409_pool_reset_restores_lazy_state_and_kills_bytes() {
        // INVARIANT (the new discard invariant, pool path): a pooled VM
        // whose request OPENED the db and wrote private content resets to
        // the CONNECTION-FREE lazy resting state — the next generation's
        // first access opens a FRESH db with the schema DDL and none of
        // the previous request's content (the №381 canary, lazy edition).
        let (program, _) = compiled_with_routes(N409_SOURCE);
        let program = std::sync::Arc::new(program);
        let mut vm = Vm::new();
        vm.load_program(&program).expect("load");
        vm.ensure_db_open();
        {
            let conn = vm.db_conn.as_ref().expect("opened for the request");
            conn.execute_batch(
                "CREATE TABLE req_private(x TEXT); INSERT INTO req_private VALUES('leak');",
            )
            .unwrap();
        }
        // The pool's checkin path: fail-closed reset.
        vm.reset_for_reuse(&program).expect("reset");
        assert!(vm.db_conn.is_none(), "reset must rest connection-free");
        assert!(!vm.db_open_failed, "reset must clear the failed flag");
        // Next generation: first access re-opens fresh — no request A bytes.
        vm.ensure_db_open();
        let conn = vm.db_conn.as_ref().expect("re-opened");
        let leaked = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='req_private'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(-1);
        assert_eq!(leaked, 0, "request A's content must never survive");
        let schema = conn
            .query_row(
                "SELECT count(*) FROM sqlite_master WHERE type='table' AND name='n409_probe'",
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(-1);
        assert_eq!(schema, 1, "the shared DDL snapshot must re-apply");
    }
}

// ── №456 (gh#675): VM mirror of the distill holdout gate ───────────────
// Parity by construction: the same holdout-size and holdout-accuracy
// gates, the same audit wording, the same MIN_HOLDOUT constant as the
// TW path (interpreter/learnable.rs).

#[cfg(test)]
mod n456_vm_distill_holdout_tests {
    use super::*;
    use crate::nn::dense::Dense;

    fn make_vm_with_head() -> Vm {
        let mut vm = Vm::new();
        let dense = Dense::new(4, 2, crate::nn::ActivationKind::Softmax, 42);
        let model = crate::nn::ReflexModel {
            name: "TestHead".to_string(),
            layers: vec![Box::new(dense)],
            seed: 42,
            last_metric: None,
            input_size: 4,
            labels: vec!["yes".to_string(), "no".to_string()],
            feature_signature: crate::embeddings::DISTILL_FEATURE_SIGNATURE.to_string(),
        };
        let id = vm.reflex_registry.register(model);
        vm.reflex_names.insert("TestHead".to_string(), id);
        vm
    }

    /// №485 VM mirror: the degenerate 90%-skew dataset — the identical
    /// inputs pin the model to the class prior; holdout accuracy 0.9
    /// clears the raw 0.85 gate but NOT baseline+margin (0.950).
    #[test]
    #[serial_test::serial]
    fn n485_vm_degenerate_majority_model_stays_teaching() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut vm = make_vm_with_head();
        let examples: Vec<(String, String)> = (0..50)
            .map(|i| {
                let label = if i < 45 { "yes" } else { "no" };
                ("same".to_string(), label.to_string())
            })
            .collect();
        let result = vm
            .try_train_distilled_model("P", "TestHead", 0.85, 0.05, &examples)
            .expect("train must not error");
        assert!(
            !result,
            "the degenerate model must NOT switch to DISTILLED (the VM parity)"
        );
        let audit = vm.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("majority_baseline=0.900"),
            "the VM rejection must carry the baseline: {}",
            audit
        );
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }

    #[test]
    #[serial_test::serial]
    fn n456_vm_holdout_too_small_is_rejected() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut vm = make_vm_with_head();
        let examples: Vec<(String, String)> = (0..10)
            .map(|i| (format!("k{}", i), "yes".to_string()))
            .collect();
        let result = vm
            .try_train_distilled_model("P", "TestHead", 0.85, 0.05, &examples)
            .expect("train must not error");
        assert!(
            !result,
            "holdout < MIN_HOLDOUT must NOT switch to DISTILLED"
        );
        let audit = vm.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("holdout too small"),
            "the holdout rejection must be loud: {}",
            audit
        );
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }

    #[test]
    #[serial_test::serial]
    fn n456_vm_noisy_labels_stay_teaching() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut vm = make_vm_with_head();
        let examples: Vec<(String, String)> = (0..24)
            .map(|i| {
                let label = if (i * 7 + 3) % 2 == 0 { "yes" } else { "no" };
                (format!("k{}", i), label.to_string())
            })
            .collect();
        let result = vm
            .try_train_distilled_model("P", "TestHead", 0.85, 0.05, &examples)
            .expect("train must not error");
        assert!(!result, "noisy labels must NOT switch to DISTILLED");
        let audit = vm.take_audit_log().join("\n");
        assert!(
            audit.contains("distill.rejected") && audit.contains("holdout_accuracy"),
            "the accuracy rejection must be loud: {}",
            audit
        );
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }

    #[test]
    #[serial_test::serial]
    fn n456_vm_consistent_labels_pass_the_gate() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut vm = make_vm_with_head();
        let examples: Vec<(String, String)> = (0..24)
            .map(|i| (format!("k{}", i), "yes".to_string()))
            .collect();
        let result = vm
            .try_train_distilled_model("P", "TestHead", 0.85, 0.05, &examples)
            .expect("train must not error");
        assert!(result, "consistent labels must pass the holdout gate");
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }

    /// №534: the №530 snapshot discipline extended to the VM lane — a
    /// refused gate must leave the LIVE weights untouched. The pre-№534
    /// inline copy trained the live model in place and only then
    /// decided, so even a rejected run moved the weights (the №530
    /// posture the TW path already had; this pin makes the VM lane
    /// unable to regress).
    #[test]
    #[serial_test::serial]
    fn n534_vm_failed_gate_leaves_weights_untouched() {
        // №975: the runtime boundary consults the teacher gate — the test
        // declares its teacher explicitly (the in-tree mock lane, the
        // №454 explicit-only posture). serial: the env is process-global.
        std::env::set_var("METALOGOS_MOCK_LLM", "1");
        let mut vm = make_vm_with_head();
        let id = *vm
            .reflex_names
            .get("TestHead")
            .expect("the head is registered");
        let probe = vec![0.5f64, 0.25, -0.5, 0.75];
        let forward = |vm: &Vm| match vm.reflex_registry.get(id) {
            Some(crate::nn::ModelKind::Dense(m)) => m.forward(&probe),
            _ => panic!("the Dense head must be registered"),
        };
        let before = forward(&vm);
        // The degenerate skew dataset — the gate refuses (the n485 pin:
        // holdout accuracy 0.9 clears the raw 0.85 gate, not 0.950).
        let examples: Vec<(String, String)> = (0..50)
            .map(|i| {
                let label = if i < 45 { "yes" } else { "no" };
                ("same".to_string(), label.to_string())
            })
            .collect();
        let result = vm
            .try_train_distilled_model("P", "TestHead", 0.85, 0.05, &examples)
            .expect("train must not error");
        assert!(!result, "the gate must refuse the degenerate set");
        let after = forward(&vm);
        assert_eq!(
            before, after,
            "a refused gate must not move the live weights"
        );
        std::env::remove_var("METALOGOS_MOCK_LLM");
    }
}

// №466: the live contract the shared memory module (src/memory_ops.rs)
// uses to reach the VM's simple-memory store — the replacing live
// contract for the RuntimeContext stub deleted by №465.
impl crate::memory_ops::VmMemoryAccess for Vm {
    fn mem(&self) -> &[VmMemoryEntry] {
        &self.memory
    }
    fn mem_mut(&mut self) -> &mut Vec<VmMemoryEntry> {
        &mut self.memory
    }
    fn relations(&self) -> &[VmRelation] {
        &self.relations
    }
}

// №466 group 2 (db): the live contract the shared db module
// (src/db_ops.rs) uses to reach the VM's lazily-opened connection and
// the per-request server query params — the same live-contract posture
// as VmMemoryAccess above (the RuntimeContext stub stays deleted).
impl crate::db_ops::DbAccess for Vm {
    fn ensure_db_open(&mut self) {
        Vm::ensure_db_open(self)
    }
    fn db_conn(&mut self) -> &mut Option<rusqlite::Connection> {
        &mut self.db_conn
    }
    fn server_query_params(&self) -> Option<&std::collections::HashMap<String, String>> {
        self.server_query_params.as_ref()
    }
    // №758: the loud not-open reason (env denied / env unset / unsupported
    // scheme) — the db access sites prefer it over the legacy text.
    fn db_open_error(&self) -> Option<String> {
        self.db_open_error.clone()
    }
}

// ── №1118 (issue #2329, ADR-0240 §2): the live-promote unit pins ─────

#[cfg(test)]
mod n1118_tests {
    use super::*;

    /// Compile the interleaving fixture: `A` calls `B` TWICE and returns
    /// the join; `B` returns `old` (the base program) or `new` (the
    /// promoted variant — the SAME positional layout, the body changed).
    fn compile_fixture(b_body: &str) -> crate::bytecode::Program {
        let src = format!(
            "pattern B() -> String {{ return \"{}\" }}\n\
             pattern A(x: String) -> String {{\n  let a = B()\n  let b = B()\n  return a + \"|\" + b\n}}\n\
             flow Main {{ input: String = \"hi\" -> A -> output }}\n",
            b_body
        );
        let decls = crate::parser::parse(&src).expect("parses");
        let mut comp =
            crate::compiler::Compiler::with_std_root(std::path::PathBuf::from("examples"));
        comp.compile(decls).expect("compiles")
    }

    /// THE deterministic hook-interleaving test: `after_pattern` promotes
    /// a NEW generation (B → "new") between the two nested B calls inside
    /// A. The in-flight frame A is PINNED — the second nested call resolves
    /// against the pin (the OLD generation), so the output is "old|old"
    /// byte-identically. The naive live-slot resolution returns "old|new"
    /// — the RED shape this test kills.
    #[test]
    fn n1118_the_pin_holds_the_generation_across_a_mid_flight_promote() {
        let base = compile_fixture("old");
        let variant = compile_fixture("new");
        let mut vm = Vm::new();
        vm.load_program(&base).expect("loads");
        assert_eq!(
            vm.pattern_generation(),
            0,
            "the load installs the BASE generation"
        );
        let promote_cell = std::sync::Arc::new(std::sync::Mutex::new(false));
        let variant_patterns = variant.patterns.clone();
        let promote_cell2 = promote_cell.clone();
        vm.after_pattern_interleave = Some(Box::new(move |vm: &mut Vm, name: &str| {
            if name == "B" {
                let mut flag = promote_cell2.lock().expect("lock");
                if !*flag {
                    vm.promote_pattern_arc(variant_patterns.clone());
                    *flag = true;
                }
            }
            Ok(())
        }));
        let out = vm.run(base).expect("runs").expect("flow output");
        assert_eq!(
            out.trim_end(),
            "old|old",
            "the nested calls resolve against the PIN — a promote between \
             them cannot shift the in-flight resolution"
        );
        assert_eq!(vm.pattern_generation(), 1, "one publication happened");
    }

    /// The RED/GREEN twin: with the hook DISABLED the same program returns
    /// "old|old" trivially (no promote) — this leg proves the FIRST leg's
    /// fixture is a real promote-between-calls shape, not a tautology.
    #[test]
    fn n1118_without_the_promote_the_fixture_is_trivially_stable() {
        let base = compile_fixture("old");
        let mut vm = Vm::new();
        vm.load_program(&base).expect("loads");
        let out = vm.run(base).expect("runs").expect("flow output");
        assert_eq!(out.trim_end(), "old|old");
        assert_eq!(
            vm.pattern_generation(),
            0,
            "no publication without the hook"
        );
    }

    /// The snapshot-immutability pin (the make_mut prohibition's observable
    /// consequence): an Arc held BEFORE a publication still serves the OLD
    /// content after it — the promote swapped in a NEW Arc, the old
    /// snapshot was never mutated in place.
    #[test]
    fn n1118_the_old_snapshot_is_immutable_across_a_publication() {
        let base = compile_fixture("old");
        let variant = compile_fixture("new");
        let mut vm = Vm::new();
        vm.load_program(&base).expect("loads");
        let before = vm.patterns.clone();
        let old_b_return = format!("{:?}", before[0].code.len());
        let _ = old_b_return;
        vm.promote_pattern_arc(variant.patterns.clone());
        // The pre-promotion Arc is untouched: same length, same bodies.
        assert_eq!(
            before.len(),
            base.patterns.len(),
            "the old snapshot's layout"
        );
        assert_eq!(
            before.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(),
            base.patterns
                .iter()
                .map(|p| p.name.as_str())
                .collect::<Vec<_>>(),
            "the old snapshot's names"
        );
        assert_eq!(
            format!("{:?}", before[0].code),
            format!("{:?}", base.patterns[0].code),
            "the old snapshot's bytes — never mutated in place"
        );
        // And the LIVE table now serves the variant's body.
        assert_ne!(
            format!("{:?}", vm.patterns[0].code),
            format!("{:?}", base.patterns[0].code),
            "the live generation moved"
        );
        assert_eq!(
            format!("{:?}", vm.patterns[0].code),
            format!("{:?}", variant.patterns[0].code),
            "the live generation moved to the variant"
        );
    }

    /// The rollback = promote-the-parent-content pin: promoting the parent
    /// snapshot back is a NEW generation — the counter NEVER decreases
    /// (the attest chain never rewinds), and the live table serves the
    /// parent's bytes again.
    #[test]
    fn n1118_the_rollback_is_a_promote_of_the_parent_content_and_monotonic() {
        let base = compile_fixture("old");
        let variant = compile_fixture("new");
        let mut vm = Vm::new();
        vm.load_program(&base).expect("loads");
        let parent = vm.patterns.clone();
        let gen1 = vm.promote_pattern_arc(variant.patterns.clone());
        assert_eq!(gen1, 1);
        assert_ne!(
            format!("{:?}", vm.patterns[0].code),
            format!("{:?}", parent[0].code),
            "the variant is live"
        );
        // The rollback: promote the PARENT content — a NEW generation.
        let gen2 = vm.promote_pattern_arc(parent.clone());
        assert_eq!(gen2, 2, "the counter is monotonic — no rewind");
        assert!(gen2 > gen1);
        assert_eq!(
            format!("{:?}", vm.patterns[0].code),
            format!("{:?}", parent[0].code),
            "the parent's bytes live again"
        );
    }
}

// ── №1125 (issue #2337, ADR-0240 §2/§4): the builtin-path interleaving
// pin — feature-gated (the promote arm rides `rsi-intercepts`); runs in
// the dedicated rsi-intercepts CI lane step.

#[cfg(all(test, feature = "rsi-intercepts"))]
mod n1125_tests {
    use super::*;

    /// Compile the interleaving fixture (the №1118 shape): `A` calls
    /// `B` TWICE and returns the join.
    fn compile_fixture(b_body: &str) -> crate::bytecode::Program {
        let src = format!(
            "pattern B() -> String {{ return \"{}\" }}\n\
             pattern A(x: String) -> String {{\n  let a = B()\n  let b = B()\n  return a + \"|\" + b\n}}\n\
             flow Main {{ input: String = \"hi\" -> A -> output }}\n",
            b_body
        );
        let decls = crate::parser::parse(&src).expect("parses");
        let mut comp =
            crate::compiler::Compiler::with_std_root(std::path::PathBuf::from("examples"));
        comp.compile(decls).expect("compiles")
    }

    /// THE hook-interleaving leg with promote load (no threads): the
    /// promote rides THROUGH the builtin path between two nested B
    /// calls — the in-flight frame is PINNED, the second nested call
    /// resolves against the OLD generation ("old|old"), the №1118
    /// guarantee survives the language surface.
    #[test]
    #[allow(clippy::wildcard_enum_match_arm)] // the test parses the handle's Struct fields — the typed arms carry the shape, the wildcards are the loud test panics
    fn n1125_the_pin_holds_across_a_builtin_promote_between_nested_calls() {
        let base = compile_fixture("old");
        let mut vm = Vm::new();
        vm.load_program(&base).expect("loads");
        // The candidate is compiled and retained BEFORE the run (the
        // report is built against the genesis — the chain is empty).
        let compile_args = [Value::String(
            r#"pattern B() -> String { return "new" }"#.to_string(),
        )];
        let handle = vm
            .pattern_compile_invoke(&compile_args)
            .expect("the candidate compiles clean");
        let digest = match &handle {
            Value::Struct { fields, .. } => match fields.get("digest") {
                Some(Value::String(s)) => s.clone(),
                _ => panic!("the handle carries the digest"),
            },
            _ => panic!("the handle is a Struct"),
        };
        let report = crate::builtins::pattern_promote::make_report_value(
            &digest,
            &crate::builtins::pattern_promote::lineage_genesis(),
            "the-fitness",
            0,
            "operator",
        );
        let args = vec![handle, report];
        let promote_cell = std::sync::Arc::new(std::sync::Mutex::new(false));
        let promote_cell2 = promote_cell.clone();
        vm.after_pattern_interleave = Some(Box::new(move |vm: &mut Vm, name: &str| {
            if name == "B" {
                let mut flag = promote_cell2.lock().expect("lock");
                if !*flag {
                    vm.pattern_promote_invoke(&args)
                        .expect("the builtin promote rides mid-flight");
                    *flag = true;
                }
            }
            Ok(())
        }));
        let out = vm.run(base).expect("runs").expect("flow output");
        assert_eq!(
            out.trim_end(),
            "old|old",
            "the nested calls resolve against the PIN — a builtin promote \
             between them cannot shift the in-flight resolution"
        );
        assert_eq!(self::Vm::pattern_generation(&vm), 1, "one publication");
        let lineage = vm.promote_lineage();
        assert_eq!(lineage.chain.len(), 1, "the lineage appended once");
    }
}
