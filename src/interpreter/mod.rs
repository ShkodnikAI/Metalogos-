// ── Tree-walking interpreter for METALOGOS M1+M2 ─────────────────────
// M1: entities, patterns, linear flow
// M2: struct entities, rules, branching flow, comparisons

pub(crate) mod conversations;
pub(crate) mod db;

// №466: the convert_params re-export moved to the shared live module —
// src/db_ops.rs consumes the function straight from src/interpreter/db.rs.
pub(crate) mod events;
pub(crate) mod execution;
pub(crate) mod flow;
pub(crate) mod hooks;
pub(crate) mod learnable;
pub use learnable::distill_teacher_gate;
pub(crate) mod memory;
pub(crate) mod modules;
// Наряд №179b: &self wrappers for reflex_train / reflex_predict (Mutex<ReflexRegistry>)
pub mod labels; // №952 (the audit 12.11 — P0): the TW value-label line (the walk + the sink gate)
pub(crate) mod reflex_builtin;
pub mod types;
pub mod values;
pub(crate) use types::ControlFlow;
pub use types::{
    CompiledLearnable, ConvMessage, Conversation, ConversationConfig, DistillConfig, DistillMode,
    DistillRuntimeState, EvalResult, Event, PatternStats, TestResult,
};
pub use values::{FluidValueVariant, SecretString, Value};

use std::collections::{BTreeMap, HashMap};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use crate::ast::*;
use crate::builtins::Builtins;
#[allow(unused_imports)]
use crate::embeddings::cosine_similarity;
use crate::embeddings::EmbeddingManager;
use crate::llm;
use crate::memory_store::{
    InMemoryKg, InMemoryStore, KgStore, MemoryEntry, MemoryStore, SqliteKg, SqliteStore,
};

/// Acquire a mutex lock, converting poison errors to a user-friendly message.
/// Used in functions that return `Result<_, String>`.
pub(crate) fn lock_or_err<'a, T>(
    guard: Result<
        std::sync::MutexGuard<'a, T>,
        std::sync::PoisonError<std::sync::MutexGuard<'a, T>>,
    >,
) -> Result<std::sync::MutexGuard<'a, T>, String> {
    guard.map_err(|e| format!("lock poisoned: {}", e))
}

/// A compiled pattern ready for invocation.
/// №1125: `pub(crate)` — the promote overlay's lookup helper
/// (`Interpreter::pattern_lookup`) rides the type across the
/// interpreter's submodules.
#[derive(Clone)]
pub(crate) struct CompiledPattern {
    params: Vec<Param>,
    body: Vec<Statement>,
}

/// №1125 (issue #2337, ADR-0240 §4): the TW's archived implementation —
/// the replaced pattern content (the AST form the TW executes), kept in
/// the promote archive (the §5 plan's stepping stone — the old version
/// is never deleted).
#[derive(Clone, Debug)]
pub struct TwArchivedImpl {
    /// The pattern name the replacement covered.
    pub name: String,
    /// The parent certificate the replacement rode (the lineage link).
    pub parent_cert: String,
    /// The replaced implementation's parameters (the live signature).
    pub params: Vec<Param>,
    /// The replaced implementation's body (the AST).
    pub body: Vec<Statement>,
}

/// A cached LLM response (ADR-0047).
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct LlmCacheEntry {
    /// The response string from the LLM.
    response: String,
    /// Unix timestamp when the entry was created.
    created_at: i64,
    /// Time-to-live in seconds.
    ttl: u64,
    /// Наряд №273: monotonic recency stamp for LRU eviction (in-memory only;
    /// the SQLite llm_cache table is unchanged — ADR-0047 surface untouched).
    #[serde(default)]
    last_used: u64,
}

/// ADR-0056: Serialized checkpoint data for flow lifecycle control.
/// Stores the complete state needed to resume a flow from a checkpoint.
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct CheckpointData {
    /// Name of the flow being checkpointed.
    flow_name: String,
    /// Checkpoint name (e.g., "mid", "sources").
    checkpoint_name: String,
    /// Pipeline step index at which the checkpoint was taken (0-based).
    step_index: usize,
    /// Serialized current value at this point in the pipeline.
    current_value: Value,
    /// Serialized variable scope at checkpoint time.
    variables: HashMap<String, Value>,
    /// Unix timestamp (milliseconds) when checkpoint was created.
    created_at: i64,
}

/// A registered struct type.
///
/// №633: the `name` field is deleted — it was written at both
/// construction sites and never read (the map key carries the name;
/// the write-only field was the dead_code floor's finding).
#[derive(Clone)]
struct StructType {
    fields: Vec<FieldDecl>,
}

// MemoryEntry and KgStore types are now in memory_store module (Phase 7.6).

/// The interpreter holds all runtime state.
pub struct Interpreter {
    /// №845 (ADR-0203 §2.4): the program's capability permit roster — the
    /// `profile capability { allow_carrier: … }` declarations, resolved in
    /// `run()` (the TW lane). The VM lane carries the same roster through
    /// `Program::capability_permits` (the wire field). consulted by
    /// `capability::authorize_call` at every builtin dispatch site.
    pub capability_permits: crate::capability::CapabilityPermits,
    /// №952 + ADR-0161: the entry program's egress posture (the runtime
    /// twin of the static audit's `advisory` — see Program::egress_advisory
    /// for the wire form; resolved in the TW boot from the same
    /// declarations).
    pub(super) egress_advisory: bool,
    /// №953 × №952: the `mlog test --allow-unchecked` opt-out silences the
    /// RUNTIME value-label second line too — the contract of
    /// `test_program_with_dir_unchecked` is "NO gates for this test run"
    /// and the runtime lane is a gate; the loud banner is the witness.
    /// Default false: every other path keeps the second line.
    pub(super) runtime_label_gate_off: bool,
    /// №952 (the audit 12.11, ADR-0156 §5): the runtime value-label env —
    /// name-keyed, VM parity (`Vm::label_env`, №328). Fed at the binding
    /// sites (LetBinding/Assign/entity writes/parameter seeding), read by
    /// the pure walk (`labels::label_of_expr`) and the sink gate.
    /// `Mutex` not `RefCell`: the Interpreter crosses thread boundaries
    /// on the serve paths (the route_handler constraint — the transport
    /// shares the interpreter), so every interior field must stay Sync.
    pub(super) label_env: std::sync::Mutex<BTreeMap<String, crate::labels::Label>>,
    /// №952: the CURRENT flow value's runtime label (the edge contract —
    /// consumed by the first step's parameter seeding; the value path has
    /// no expression to walk, so the label rides this field).
    pub(super) flow_current_label: crate::labels::Label,
    /// Global variable store.
    // №567: pub for the metalogos-server transport (the route-state merge).
    pub variables: HashMap<String, Value>,
    /// №782 (audit-23.10 A3): the TW native-recursion depth of pattern
    /// invocations (the invoke_pattern_with_hooks guard) — symmetric to
    /// the VM `execute_code` cap; `METALOGOS_VM_MAX_DEPTH` is the knob.
    /// Atomic (not Cell): the Interpreter crosses thread boundaries on
    /// the serve paths (the route_handler constraint).
    call_depth: std::sync::atomic::AtomicUsize,
    /// Struct type registry.
    struct_types: HashMap<String, StructType>,
    /// Compiled patterns (pure).
    patterns: HashMap<String, CompiledPattern>,
    /// Compiled learnable patterns (LLM-backed).
    learnable_patterns: HashMap<String, CompiledLearnable>,
    /// Rule declarations (stored for later execution).
    rules: Vec<RuleDecl>,
    /// Built-in function registry.
    builtins: Builtins,
    /// Flow branch definitions: step_name -> [Branch]
    branch_defs: HashMap<String, Vec<Branch>>,
    /// Memory store backend (Phase 7.6): InMemoryStore or SqliteStore.
    memory: std::sync::Mutex<Box<dyn MemoryStore>>,
    /// Knowledge graph store backend (Phase 7.6): InMemoryKg or SqliteKg.
    kg: std::sync::Mutex<Box<dyn KgStore>>,
    /// Sandbox declarations (recorded but not enforced).
    sandboxes: HashMap<String, SandboxDecl>,
    /// №1123 (issue #2335, ADR-0240 §2): the ARCHIVE of refused
    /// pattern_compile candidates (the §5 plan's stepping stone — never
    /// deleted; the promote/gate consumers, №1124/№1125, read it later).
    compile_archive: std::sync::Mutex<Vec<crate::builtins::pattern_compile::ArchivedCandidate>>,
    /// №1124 (issue #2336, ADR-0240 §3): the RUNNING program's three
    /// category meets — the I2/S ratchet floor the TW's pattern_compile
    /// reads for the cross-generation check (the VM twin rides
    /// `Program::clearance_meets` → `Vm::load_program`; ONE shared
    /// builder `pattern_ratchet::ParentMeets::of_program` over the SAME
    /// entry declarations — byte-parity by construction).
    clearance_meets: crate::pattern_ratchet::ParentMeets,
    /// №1125 (issue #2337, ADR-0240 §2/§4): the compile-time quarantine's
    /// holding pen — the RETAINED successful candidates (the record never
    /// resolves by name, never reaches the pattern table; the ONLY reader
    /// is the promote, which re-verifies the digest before activation).
    pattern_candidates: std::sync::Mutex<Vec<crate::builtins::pattern_promote::CandidateRecord>>,
    /// №1125: the attest-lineage chain (the §4.3 form; the hash-SSOT
    /// certs; the drift→freeze flag).
    promote_lineage: std::sync::Mutex<crate::builtins::pattern_promote::LineageStore>,
    /// №1126: the declared gate contracts (the TW store — the same
    /// compiled records the VM keeps from the wire).
    gate_decls:
        std::sync::Mutex<std::collections::HashMap<String, crate::bytecode::CompiledGateDecl>>,
    /// №1125: the archive of REPLACED pattern implementations (the old
    /// version is a stepping stone — never deleted; the read-only
    /// accessor, no new builtin).
    promote_archive: std::sync::Mutex<Vec<TwArchivedImpl>>,
    /// №1125: the TW's pattern-table generation counter — bumped ONLY by
    /// the promote publication (under the lineage lock — the promote is
    /// the only writer); atomic because the promote arm is `&self` (the
    /// expression path) and the interpreter crosses thread boundaries on
    /// the serve paths. The VM twin is №1118's monotonic counter.
    pattern_generation: std::sync::atomic::AtomicU64,
    /// №1125 (issue #2337, ADR-0240 §4): the promote OVERLAY — the
    /// published generations of the pattern table. The TW's expression
    /// path is `&self` (the pure-walk constraint), so the promote cannot
    /// mutate the load-time table in place: the publication writes the
    /// promoted implementation HERE and EVERY resolution site rides the
    /// ONE lookup helper (`pattern_lookup` — overlay first, load-time
    /// table second). This is the TW's RCU analogue of the VM's Arc
    /// swap: the load-time table stays immutable, the overlay is the
    /// live generation, the critical sections are single-map ops (no
    /// lock is held across a call — the №1118 no-deadlock posture).
    pattern_generation_overlay: std::sync::Mutex<HashMap<String, CompiledPattern>>,
    /// Active sandbox enforcement (Phase 7.5): clone of the current sandbox config.
    /// When Some, iteration limits are reduced and network/timeout checks apply.
    active_sandbox: Option<SandboxDecl>,
    /// Memory persist path (Phase 7.6).
    memory_persist_path: Option<String>,
    /// Mutate status log messages.
    mutate_log: Vec<String>,
    /// Module namespaces: alias -> path (for qualified call resolution).
    module_namespaces: HashMap<String, String>,
    /// Set of currently-loading module paths (for circular import detection).
    loading_stack: Vec<String>,
    /// Base directory for resolving relative imports (set before run).
    base_dir: std::path::PathBuf,
    /// Template registry (Phase 6.2)
    // №567: pub for the metalogos-server transport.
    pub templates: HashMap<String, TemplateDecl>,
    /// DB config (Phase 6.3)
    db_config: Option<DbDecl>,
    /// SQLite connection for db {} block (Наряд №7).
    /// Opened when db { url: "sqlite::memory:" } or similar is declared.
    db_conn: std::sync::Arc<std::sync::Mutex<Option<rusqlite::Connection>>>,
    /// Resolved DB URL string for re-opening connections (Наряд №8).
    /// Set by init_db_connection() so per-request interpreters can open new connections.
    db_url: Option<String>,
    /// №426 (ADR-0175 §3.4): the program's schema-as-code declarations
    /// (ADR-0060) — stored DECLARATIVELY so any context that opens a
    /// connection REPLAYS the DDL additively (CREATE TABLE IF NOT
    /// EXISTS). The serve startup runs each declaration on a throwaway
    /// interpreter, so a `schema {}` decl lands on a conn-less context
    /// and its immediate apply fails silently — the stored copy makes
    /// the DDL order-independent and route/tick-visible (the seed №423
    /// workaround "DDL-хендлер внутри тика" closes here).
    schemas: Vec<crate::ast::SchemaDecl>,
    /// Audit log (Phase 7.5): uses Mutex for interior mutability + Send/Sync.
    audit_log: Mutex<Vec<String>>,
    /// Server config (Phase 6.1)
    server_config: Option<MlogServerDecl>,
    /// Embedding manager for semantic recall (Phase 7.2).
    embedding_manager: EmbeddingManager,
    /// Server context: parsed JSON request body (Наряд №3).
    /// Set by execute_route_body, returned by json_body() builtin.
    server_json_body: Option<Value>,
    /// Server context: parsed multipart form fields (№1060, ZG-12).
    /// Set by execute_route_body when the request is multipart/form-data:
    /// text fields ride as plain Strings, file fields ride as the typed
    /// FileField struct with the opaque Secret content. Returned by the
    /// form_data() builtin over the shared runtime_ops body.
    server_form_data: Option<std::collections::HashMap<String, Value>>,
    /// Server context: parsed query string parameters (Bug 2.1 fix).
    /// Set by execute_route_body, returned by query_param() builtin.
    server_query_params: Option<std::collections::HashMap<String, String>>,
    /// Server context: path parameters extracted from a templated route
    /// (Наряд №283: `/demo/{name}` matched against `/demo/test` →
    /// `server_path_params = {"name": "test"}`). Set by execute_route_body
    /// when the matched route is a template, returned by the
    /// `server_path_param(name)` builtin. Parity with server_query_params.
    server_path_params: Option<std::collections::HashMap<String, String>>,
    /// N2 (gh#1211): per-request request headers, names LOWERCASED.
    /// Set by execute_route_body, returned by the `request_header(name)`
    /// builtin (case-insensitive name lookup). Parity with
    /// server_query_params.
    server_request_headers: Option<std::collections::HashMap<String, String>>,
    /// Server context: user roles for RBAC (Наряд №14 P2-6).
    /// Set by execute_route_body, checked by require() builtin.
    server_user_roles: Vec<String>,
    /// LLM response cache (ADR-0047): HashMap<hash, (response, created_at)>
    /// Key = hash(effective_prompt + input), Value = cached response + timestamp.
    /// Checked before every LLM call for learnable patterns with cache: true.
    llm_cache: std::sync::Mutex<HashMap<u64, LlmCacheEntry>>,
    /// Registered hooks (ADR-0045 + O-2): 5 lifecycle points.
    /// Pattern hooks fire around every pattern invocation.
    /// Session hooks fire once at run() entry/exit.
    /// Write hooks fire before every mutating builtin.
    hooks_before: Vec<HookDecl>,
    hooks_after: Vec<HookDecl>,
    hooks_session_start: Vec<HookDecl>,
    hooks_on_write: Vec<HookDecl>,
    hooks_session_end: Vec<HookDecl>,
    /// Наряд №392: on_deny handlers — the deny-event handlers, collected
    /// during run() like the hooks. Matched by sink class (exact match
    /// wins over `*`) when a runtime gate refuses an action.
    deny_handlers: Vec<OnDenyDecl>,
    /// Наряд №392: the DenyEvent currently being handled (Some exactly
    /// while an on_deny body runs). deny_event()/deny_reason() read it;
    /// outside a handler both are loud runtime errors — the event cannot
    /// be forged or stale-read. Mutex: the eval paths run on `&self`
    /// (the interpreter's interior-mutability convention).
    current_deny_event: std::sync::Mutex<Option<Value>>,
    /// Eval blocks (ADR-0050): collected during run(), executed by run_eval_blocks().
    eval_blocks: Vec<EvalDecl>,
    /// Test blocks: collected during run(), executed by test runner.
    test_blocks: Vec<TestDecl>,
    /// Per-pattern runtime statistics (ADR-0051): calls, confidence, cache hits, adapt info.
    /// Key = pattern name. Used by the `inspect()` builtin.
    pattern_stats: std::sync::Mutex<std::collections::HashMap<String, PatternStats>>,
    /// Наряд №181 (ADR-0117): per-pattern distillation runtime state.
    /// Key = pattern name. Tracks accumulated examples + current mode
    /// (TEACHING vs DISTILLED). Stored separately from `learnable_patterns`
    /// (which is a static template cloned on each call) so mutations persist
    /// across calls within a single `mlog run`.
    distill_states: std::sync::Mutex<
        std::collections::HashMap<String, crate::interpreter::types::DistillRuntimeState>,
    >,
    /// №995 (ADR-0200 W7): the LAST mutate session's `rollback_if` clause
    /// per pattern, in the canonical word form `metric op threshold`
    /// (the word = `CompareOp::canonical_word`). The save path captures
    /// it beside the certificate (the `rollback_json` column + the
    /// ledger anchor); the session without the clause removes the entry.
    /// The VM keeps the SAME map with the SAME shape (the parity is the
    /// leak-suite's).
    mutate_rollback_rules: std::sync::Mutex<std::collections::HashMap<String, String>>,
    /// Event stream (ADR-0052): in-memory log of all operations.
    /// Each event has id, timestamp, type, source, data, duration.
    event_log: std::sync::Mutex<Vec<Event>>,
    /// Next event ID (ADR-0052): auto-incrementing counter for event IDs.
    event_next_id: std::sync::atomic::AtomicU64,
    /// Conversations storage (ADR-0053): HashMap<id, Conversation>.
    /// Thread-safe via Mutex for interior mutability.
    conversations: std::sync::Mutex<HashMap<String, Conversation>>,
    /// Conversation configuration (ADR-0053).
    /// Set by `conversation { ttl: N max_messages: N compress_after: N }`.
    conversation_config: ConversationConfig,
    /// №521: whether a `conversation {}` declaration was actually SEEN by
    /// this interpreter. The boot merge (`merge_interpreter` →
    /// `clone_definitions_into`) runs ONE declaration per throwaway
    /// interpreter — a later tmp (which never saw the declaration) used to
    /// CLOBBER the declared config with the defaults on every merge (the
    /// №381 db_conn clobber class). The marker makes the copy conditional:
    /// only an interpreter that SAW the declaration may overwrite the
    /// target's config.
    conversation_config_declared: bool,
    /// sqz-inspired P3: token budgets per learnable pattern.
    /// Set by `context_budget { pattern: "name", limit: 4096 }`.
    context_budgets: std::collections::HashMap<String, Option<f64>>,
    /// ADR-0056: Path to checkpoint SQLite database (for lifecycle control).
    /// Set by `memory { persist: "path" }` — checkpoints use same directory.
    /// None = in-memory only (checkpoints stored in HashMap, lost on restart).
    checkpoint_db: std::sync::Mutex<Option<rusqlite::Connection>>,
    /// In-memory checkpoint fallback when no persist path is configured.
    checkpoint_mem: std::sync::Mutex<HashMap<String, CheckpointData>>,
    /// Resume target: if Some((flow_name, checkpoint_name)), the flow should
    /// skip steps until reaching the step after this checkpoint.
    resume_target: Option<(String, String)>,
    /// Problem A: registered skill indices
    skill_indices: HashMap<String, crate::ast::SkillIndexDecl>,
    /// Наряд №178: Reflex model registry (opaque handles, ADR-0114).
    /// Наряд №179b: wrapped in Mutex so reflex_train/reflex_predict can mutate
    /// weights from `&self` contexts (pattern body expression evaluation
    /// goes through eval_expr_with_env which is `&self`, not `&mut self`).
    /// Matches the existing pattern used by `memory`, `audit_log`, etc.
    /// №489: wrapped in Arc — the background distill training thread takes
    /// its own handle so the request path never blocks on training.
    pub reflex_registry: std::sync::Arc<std::sync::Mutex<crate::nn::ReflexRegistry>>,
    /// №947 (ADR-0223, W3 §13.12): the declared spec registry — name →
    /// `AttestSpecInput` (the hash-SSOT record shape; the `reflex_registry`
    /// architecton). Seeded from `Declaration::Spec(_)` at the declaration
    /// pass; read by the `spec_of` accessor on BOTH lanes (the same
    /// Arc-shared shape as reflex_registry — the `&self` evaluation
    /// contexts note applies verbatim).
    pub spec_registry:
        std::sync::Arc<std::sync::Mutex<HashMap<String, crate::nn::attest::AttestSpecInput>>>,
    /// Наряд №178: name → ReflexId map for lookup.
    pub reflex_names: HashMap<String, crate::nn::ReflexId>,
    /// №489: the background distill-training mailbox. The training thread
    /// ships its outcome (switch verdict + audit lines) here; the distill
    /// path drains it on the next call — the head lands when it lands,
    /// the request never waits.
    pub distill_tx: std::sync::mpsc::Sender<crate::interpreter::learnable::DistillTrainOutcome>,
    pub distill_results: std::sync::Mutex<
        std::sync::mpsc::Receiver<crate::interpreter::learnable::DistillTrainOutcome>,
    >,
    /// №489: patterns with a training run in flight — the attempt path
    /// never spawns a second trainer for the same pattern.
    pub distill_in_flight: std::sync::Mutex<std::collections::HashSet<String>>,
    /// №495: the server-level distillation hub. `None` = the pre-№495
    /// local behavior (plain `mlog run` — per-interpreter distill state;
    /// the existing unit tests pin it). In serve, `fresh_program_context`
    /// attaches `ServerState.distill` so examples, TEACHING/DISTILLED
    /// modes and trained weights persist ACROSS requests.
    pub(crate) distill_hub: Option<std::sync::Arc<dyn crate::distill_hub::DistillAccess>>,
    /// Наряд №240 (Vision R4.2): vision artifact registry — stores generated
    /// PNG buffers. `Value::Vision(VisionId)` indexes into this. Wrapped in
    /// Mutex for the same `&self` evaluation contexts as `reflex_registry`.
    pub vision_registry: crate::vision::SharedVisionRegistry,
    /// Наряд №331 (ADR-0162): unified media store — Image/Audio/VideoFrame/
    /// VideoSegment bytes behind opaque `Value::Media(MediaHandle)` handles.
    /// Mutex for the same `&self` evaluation contexts as `vision_registry`.
    /// Byte egress goes only through sanctioned sinks (`media_save`, №325-gated).
    pub media_store: std::sync::Mutex<crate::media::MediaStore>,
    /// Наряд №240 (Vision R4.2): name → compiled parameters for
    /// `vision_generate` dispatch. Populated by the declaration pass
    /// (`Declaration::Vision` arm in execution.rs).
    pub vision_decls: HashMap<String, crate::bytecode::CompiledVisionDecl>,
    /// Наряд №332 (ADR-0164): registered `origin` declarations — the
    /// runtime truth for `media_source_capture` dispatch (static
    /// validation happened in semantic).
    pub origin_decls: HashMap<String, crate::bytecode::CompiledOriginDecl>,
    /// Наряд №4: LLM routing config (providers, circuit breaker, failover).
    /// If None → backward compatible (env vars, single provider).
    llm_config: Option<crate::ast::LlmConfigDecl>,
    /// Наряд №4: Smart LLM router instance. Created from llm_config when present.
    /// Shared via Arc<Mutex> for thread safety in server mode.
    smart_router: std::sync::Arc<std::sync::Mutex<Option<llm::SmartRouter>>>,
    /// ADR-0089: Propagated confidence from Fluid collapse through pattern calls.
    /// When a Fluid value is collapsed to concrete, its confidence is stored here.
    /// After pattern execution, if < 1.0, the result is wrapped as Fluid with this confidence.
    /// ADR-0089 recommends min() as the combining heuristic.
    propagated_confidence: std::sync::Mutex<f64>,
}

impl Default for Interpreter {
    fn default() -> Self {
        Self::new()
    }
}

impl Interpreter {
    /// №953 × №952: the mechanical implementation of the
    /// `--allow-unchecked` contract — silences the runtime sink gate for
    /// this interpreter instance (the caller prints the loud banner).
    pub fn set_runtime_label_gate_off(&mut self, off: bool) {
        self.runtime_label_gate_off = off;
    }

    pub fn new() -> Self {
        // №489: the background distill-training mailbox (sender stays with
        // the interpreter, cloned per spawn; the receiver is drained lazily
        // on the distill path).
        let (distill_tx, distill_rx) = std::sync::mpsc::channel();
        Interpreter {
            variables: HashMap::new(),
            label_env: std::sync::Mutex::new(BTreeMap::new()),
            flow_current_label: crate::labels::Label::bottom(),
            capability_permits: crate::capability::CapabilityPermits::default(),
            egress_advisory: false,
            runtime_label_gate_off: false,
            call_depth: std::sync::atomic::AtomicUsize::new(0),
            struct_types: HashMap::new(),
            patterns: HashMap::new(),
            learnable_patterns: HashMap::new(),
            rules: Vec::new(),
            builtins: Builtins::new(),
            branch_defs: HashMap::new(),
            memory: std::sync::Mutex::new(Box::new(InMemoryStore::new())),
            kg: std::sync::Mutex::new(Box::new(InMemoryKg::new())),
            sandboxes: HashMap::new(),
            compile_archive: std::sync::Mutex::new(Vec::new()),
            clearance_meets: crate::pattern_ratchet::ParentMeets::default(),
            pattern_candidates: std::sync::Mutex::new(Vec::new()),
            promote_lineage: std::sync::Mutex::new(
                crate::builtins::pattern_promote::LineageStore::default(),
            ),
            gate_decls: std::sync::Mutex::new(std::collections::HashMap::new()),
            promote_archive: std::sync::Mutex::new(Vec::new()),
            pattern_generation: std::sync::atomic::AtomicU64::new(0),
            pattern_generation_overlay: std::sync::Mutex::new(HashMap::new()),
            active_sandbox: None,
            memory_persist_path: None,
            mutate_log: Vec::new(),
            module_namespaces: HashMap::new(),
            loading_stack: Vec::new(),
            base_dir: std::path::PathBuf::from("."),
            templates: HashMap::new(),
            db_config: None,
            db_conn: std::sync::Arc::new(std::sync::Mutex::new(None)),
            db_url: None,
            schemas: Vec::new(),
            audit_log: Mutex::new(Vec::new()),
            server_config: None,
            embedding_manager: EmbeddingManager::new(),
            server_json_body: None,
            server_form_data: None,
            server_query_params: None,
            server_path_params: None,
            server_request_headers: None,
            server_user_roles: Vec::new(),
            llm_cache: std::sync::Mutex::new(HashMap::new()),
            hooks_before: Vec::new(),
            hooks_after: Vec::new(),
            hooks_session_start: Vec::new(),
            hooks_on_write: Vec::new(),
            hooks_session_end: Vec::new(),
            deny_handlers: Vec::new(),
            current_deny_event: std::sync::Mutex::new(None),
            eval_blocks: Vec::new(),
            test_blocks: Vec::new(),
            pattern_stats: std::sync::Mutex::new(std::collections::HashMap::new()),
            distill_states: std::sync::Mutex::new(std::collections::HashMap::new()),
            mutate_rollback_rules: std::sync::Mutex::new(std::collections::HashMap::new()),
            distill_hub: None,
            event_log: std::sync::Mutex::new(Vec::new()),
            event_next_id: std::sync::atomic::AtomicU64::new(1),
            conversations: std::sync::Mutex::new(HashMap::new()),
            conversation_config: ConversationConfig::default(),
            conversation_config_declared: false,
            context_budgets: std::collections::HashMap::new(),
            checkpoint_db: std::sync::Mutex::new(None),
            checkpoint_mem: std::sync::Mutex::new(HashMap::new()),
            resume_target: None,
            skill_indices: HashMap::new(),
            reflex_registry: std::sync::Arc::new(std::sync::Mutex::new(
                crate::nn::ReflexRegistry::new(),
            )),
            spec_registry: std::sync::Arc::new(std::sync::Mutex::new(HashMap::new())),
            reflex_names: HashMap::new(),
            distill_tx,
            distill_results: std::sync::Mutex::new(distill_rx),
            distill_in_flight: std::sync::Mutex::new(std::collections::HashSet::new()),
            vision_registry: std::sync::Mutex::new(crate::vision::VisionRegistry::new()),
            media_store: std::sync::Mutex::new(crate::media::MediaStore::new()),
            vision_decls: HashMap::new(),
            origin_decls: HashMap::new(),
            llm_config: None,
            smart_router: std::sync::Arc::new(std::sync::Mutex::new(None)),
            propagated_confidence: std::sync::Mutex::new(1.0),
        }
    }

    /// Set the base directory for resolving relative imports.
    pub fn set_base_dir(&mut self, dir: std::path::PathBuf) {
        self.base_dir = dir;
    }

    /// Set the parsed JSON body for server context (Наряд №3).
    /// Used by execute_route_body; returned by json_body() builtin.
    pub fn set_server_json_body(&mut self, val: Value) {
        self.server_json_body = Some(val);
    }

    /// №1060 (ZG-12, issue #2208): set the parsed multipart form fields for
    /// the current request; returned by the form_data() builtin.
    pub fn set_server_form_data(&mut self, fields: std::collections::HashMap<String, Value>) {
        self.server_form_data = Some(fields);
    }

    /// N2 (gh#1211): inject the per-request headers (names LOWERCASED by
    /// the server) — the `request_header(name)` state. Parity with
    /// `set_server_query_params`.
    pub fn set_server_request_headers(
        &mut self,
        headers: std::collections::HashMap<String, String>,
    ) {
        self.server_request_headers = Some(headers);
    }

    /// N2 (gh#1211): the case-insensitive header-name lookup (the
    /// server stores LOWERCASED names, the lookup lowercases the
    /// argument). `None` when no server context is set.
    pub fn get_server_request_header(&self, name: &str) -> Option<String> {
        self.server_request_headers
            .as_ref()?
            .get(&name.to_ascii_lowercase())
            .cloned()
    }

    /// Get the parsed JSON body in server context.
    pub fn get_server_json_body(&self) -> Option<&Value> {
        self.server_json_body.as_ref()
    }

    /// Set query string parameters (Bug 2.1 fix).
    /// Called by execute_route_body so query_param() can access them.
    pub fn set_server_query_params(&mut self, params: std::collections::HashMap<String, String>) {
        self.server_query_params = Some(params);
    }

    /// Get a query string parameter by name (Bug 2.1 fix).
    pub fn get_server_query_param(&self, name: &str) -> Option<String> {
        self.server_query_params.as_ref()?.get(name).cloned()
    }

    /// Set path parameters extracted from a templated route (Наряд №283).
    /// Called by execute_route_body when the matched route is a template
    /// (`/demo/{name}` matched against `/demo/test` → `params = {"name": "test"}`).
    /// Parity with `set_server_query_params`.
    pub fn set_server_path_params(&mut self, params: std::collections::HashMap<String, String>) {
        self.server_path_params = Some(params);
    }

    /// Get a path parameter by name (Наряд №283).
    /// Returns None when no templated route matched (static route, or no
    /// server context). The `server_path_param` builtin falls back to ""
    /// for caller parity with `query_param` semantics.
    pub fn get_server_path_param(&self, name: &str) -> Option<String> {
        self.server_path_params.as_ref()?.get(name).cloned()
    }

    /// Set user roles for RBAC (Наряд №14 P2-6).
    pub fn set_server_user_roles(&mut self, roles: Vec<String>) {
        self.server_user_roles = roles;
    }

    /// Activate a sandbox for enforcement (Phase 7.5).
    /// When a sandbox is active, iteration limits are reduced to 10,000,
    /// network access is blocked if "network" is in the forbidden list,
    /// and LLM calls are subject to the sandbox timeout.
    pub fn set_active_sandbox(&mut self, sandbox: SandboxDecl) {
        self.active_sandbox = Some(sandbox);
    }

    /// Deactivate the current sandbox, restoring normal limits.
    pub fn clear_active_sandbox(&mut self) {
        self.active_sandbox = None;
    }

    /// Get a reference to the active sandbox (if any).
    pub fn get_active_sandbox(&self) -> Option<&SandboxDecl> {
        self.active_sandbox.as_ref()
    }

    /// Push an audit log entry (Phase 7.5).
    /// Uses Mutex for interior mutability so it can be called from `&self` methods.
    /// №1123 (issue #2335): the archive of refused pattern_compile
    /// candidates (the stepping-stone state; the promote/gate consumers
    /// read it later — no new builtin, ONE read-only accessor).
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
    /// №1126: register a declared gate contract (the declaration walk;
    /// the redefinition replaces — the TW redefinition semantics).
    pub fn gate_decl_register(&self, decl: crate::bytecode::CompiledGateDecl) {
        self.gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(decl.name.clone(), decl);
    }

    /// №1126: `gate_report` — the TW arm of the gate-report surface
    /// (the declared contracts' typed verdict; the shared core is
    /// stateless over the records). Feature-gated: the DEFAULT build
    /// never reaches this arm (the fail-closed registry stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn gate_report_arm(&self, args: &[Value]) -> Result<Value, String> {
        let gates: Vec<crate::bytecode::CompiledGateDecl> = self
            .gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        crate::builtins::gate_report::gate_report_core(&gates, args)
    }

    /// №1127: `gate_charge` — the TW arm of the governor's budget
    /// charge surface (the declared caps enforced; the shared core is
    /// stateless over the records). Feature-gated: the DEFAULT build
    /// never reaches this arm (the fail-closed registry stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn gate_charge_arm(&self, args: &[Value]) -> Result<Value, String> {
        let gates: Vec<crate::bytecode::CompiledGateDecl> = self
            .gate_decls
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .values()
            .cloned()
            .collect();
        crate::builtins::gate_charge::gate_charge_core(&gates, args)
    }

    pub fn pattern_promote_archive(&self) -> std::sync::MutexGuard<'_, Vec<TwArchivedImpl>> {
        self.promote_archive
            .lock()
            .unwrap_or_else(|e| e.into_inner())
    }

    /// №1125: the TW's pattern-table generation counter (the VM twin is
    /// №1118's `Vm::pattern_generation`); bumped ONLY by the promote.
    pub fn pattern_generation(&self) -> u64 {
        self.pattern_generation
            .load(std::sync::atomic::Ordering::SeqCst)
    }

    /// №1125 (issue #2337, ADR-0240 §4): the ONE pattern-resolution
    /// shape — the promote overlay first (the published generations),
    /// then the load-time table. Every resolution site rides THIS
    /// helper (the overlay is invisible to a raw `self.patterns.get`).
    pub(super) fn pattern_lookup(&self, name: &str) -> Option<CompiledPattern> {
        if let Some(p) = self
            .pattern_generation_overlay
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .get(name)
        {
            return Some(p.clone());
        }
        self.patterns.get(name).cloned()
    }

    /// №1125: the existence twin of [`Self::pattern_lookup`] (the
    /// dispatch sites that only ask whether the name resolves).
    pub(super) fn pattern_exists(&self, name: &str) -> bool {
        if self
            .pattern_generation_overlay
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains_key(name)
        {
            return true;
        }
        self.patterns.contains_key(name)
    }

    /// №1125 (issue #2337, ADR-0240 §2/§4): the TW arm of
    /// `pattern_promote` — the shared core (`pattern_promote_core`:
    /// the digest binding, the operator approve, the lineage check and
    /// append) + the TW activation: the verified candidate's AST lands
    /// in the promote OVERLAY (the live generation — every resolution
    /// site reads it through `pattern_lookup`), the old body moves to
    /// the promote archive (never deleted; the shape change refuses
    /// `[PATTERN_PROMOTE_SHAPE_MISMATCH]`). `&self`: the expression
    /// path reaches the arm — the publication is a single-map write
    /// under the overlay mutex, no lock is held across a call. The
    /// lineage mutex SERIALIZES the promotes (the generation
    /// reservation rides the same critical section).
    /// Feature-gated: the DEFAULT build never reaches this arm (the
    /// fail-closed registry stub, №748).
    #[cfg(feature = "rsi-intercepts")]
    pub fn pattern_promote_arm(&self, args: &[Value]) -> Result<Value, String> {
        let mut lineage = self
            .promote_lineage
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let generation = self.pattern_generation() + 1;
        let decision = {
            let mut candidates = self
                .pattern_candidates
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
        // The activation: parse the VERIFIED source (the re-verification
        // already rode the full audit in the core — the parse here cannot
        // fail on a well-formed candidate, but the loud refusal stays).
        // The parse rides the builtins seam (pattern_promote's ONE shared
        // builder), not the parser directly — the C4 intra-cycle edge
        // ratchet stays frozen (№961 discipline).
        let p = crate::builtins::pattern_promote::extract_single_pattern(&decision.src)?;
        // The shape check against the LIVE implementation (overlay first,
        // load-time table second — the SAME lookup every caller rides)
        // + the archive + the publication (ONE overlay insert).
        let archived = match self.pattern_lookup(&p.name) {
            Some(old) => {
                if old.params.len() != p.params.len() {
                    return Err(crate::builtins::pattern_promote::shape_mismatch_refusal(
                        &p.name,
                        old.params.len(),
                        p.params.len(),
                    ));
                }
                self.promote_archive
                    .lock()
                    .unwrap_or_else(|e| e.into_inner())
                    .push(TwArchivedImpl {
                        name: p.name.clone(),
                        parent_cert: decision.record.parent_cert_sha256.clone(),
                        params: old.params.clone(),
                        body: old.body.clone(),
                    });
                true
            }
            None => false,
        };
        self.pattern_generation_overlay
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(
                p.name.clone(),
                CompiledPattern {
                    params: p.params.clone(),
                    body: p.body.clone(),
                },
            );
        self.pattern_generation
            .store(generation, std::sync::atomic::Ordering::SeqCst);
        Ok(crate::builtins::pattern_promote::make_promoted_struct(
            &decision.record,
            archived,
        ))
    }

    pub fn push_audit(&self, entry: String) {
        self.audit_log
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .push(entry);
    }

    /// Instantiate a struct from a type name and field initializers.
    pub(super) fn instantiate_struct(
        &self,
        type_name: &str,
        inits: &[FieldInit],
    ) -> Result<Value, String> {
        let struct_type = self
            .struct_types
            .get(type_name)
            .ok_or_else(|| format!("unknown struct type: {}", type_name))?
            .clone();

        let mut fields = HashMap::new();
        for fd in &struct_type.fields {
            // Look for an initializer
            let init_val = inits
                .iter()
                .find(|fi| fi.name == fd.name)
                .map(|fi| self.eval_expr(&fi.value));

            let value = match init_val {
                Some(Ok(v)) => v,
                Some(Err(e)) => return Err(e),
                None => {
                    // Use default value
                    match &fd.default {
                        Some(def_expr) => self.eval_expr(def_expr)?,
                        None => Value::Unit,
                    }
                }
            };
            fields.insert(fd.name.clone(), value);
        }

        Ok(Value::Struct {
            type_name: type_name.to_string(),
            fields,
        })
    }

    /// Take the audit log messages (consuming them).
    pub fn take_audit_log(&mut self) -> Vec<String> {
        self.audit_log
            .get_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    }

    /// Get a variable value by name (for testing).
    pub fn get_variable(&self, name: &str) -> Option<Value> {
        self.variables.get(name).cloned()
    }

    /// Get the server configuration (Phase 6.1).
    pub fn get_server_config(&self) -> Option<&MlogServerDecl> {
        self.server_config.as_ref()
    }

    /// Get the template registry (Phase 6.2).
    pub fn get_templates(&self) -> &HashMap<String, TemplateDecl> {
        &self.templates
    }

    /// Get the builtin function by name (used by server scheduler).
    pub fn get_builtin(&self, name: &str) -> Option<&crate::builtins::BuiltinFn> {
        self.builtins.get(name)
    }

    /// Наряд №287: заменить хендлер билтина в ЭТОМ интерпретаторе
    /// (doc-тесты: read-only профиль — сетевые/exec-билтины заменяются
    /// заглушками с громким отказом). Реестр (SSOT) не меняется;
    /// подмена локальна для экземпляра интерпретатора.
    pub fn override_builtin(&mut self, name: &str, f: crate::builtins::BuiltinFn) {
        self.builtins.override_handler(name, f);
    }

    /// Collect all known declarations from this interpreter into a Vec.
    /// Used by `check_program_with_root` to build a merged declaration list
    /// for semantic analysis.
    pub fn collect_declarations(&self) -> Vec<crate::ast::Declaration> {
        use crate::ast::*;
        let mut decls = Vec::new();
        for (name, st) in &self.struct_types {
            decls.push(Declaration::EntityType(EntityTypeDecl {
                span: Span::unknown(),
                name: name.clone(),
                fields: st.fields.clone(),
            }));
        }
        for (name, cp) in &self.patterns {
            decls.push(Declaration::Pattern(PatternDecl {
                span: Span::unknown(),
                name: name.clone(),
                params: cp.params.clone(),
                return_type: "String".to_string(),
                effects: None,
                body: cp.body.clone(),
            }));
        }
        // №1125: the promote overlay's published generations ride the
        // dump too (the live implementation is the overlay's — the
        // load-time entry is the archived parent).
        for (name, cp) in self
            .pattern_generation_overlay
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
        {
            decls.push(Declaration::Pattern(PatternDecl {
                span: Span::unknown(),
                name: name.clone(),
                params: cp.params.clone(),
                return_type: "String".to_string(),
                effects: None,
                body: cp.body.clone(),
            }));
        }
        for (name, lp) in &self.learnable_patterns {
            decls.push(Declaration::LearnablePattern(LearnablePatternDecl {
                span: Span::unknown(),
                name: name.clone(),
                params: lp.params.clone(),
                return_type: "String".to_string(),
                prompt: lp.prompt.clone(),
                context: None,
                context_strategy: crate::ast::ContextStrategy::None,
                max_context_tokens: 2000,
                max_tokens: None,
                cache: false,
                cache_ttl: 3600,
                cache_semantic: false,
                cache_threshold: 0.92,
                model: None,
                conversation: None,
                // Наряд №181: serialization back to source — only used by
                // `mlog check` / inspect. Distillation config doesn't
                // round-trip through this path (it's runtime state, not
                // source-level). Set to None to preserve backward compat.
                distill_to: None,
                distill_after: 0,
                fallback_if: None,
                distill_min_accuracy: None,
                distill_margin: None,
                effects: None,
                // №1122 (issue #2334): the snapshot round-trips the
                // reification capture verbatim (the record IS the SSOT
                // here — the parse-time origin text). The label is NOT an
                // AST field — it re-derives from the params on demand.
                source: lp.source.clone(),
            }));
        }
        for r in &self.rules {
            decls.push(Declaration::Rule(r.clone()));
        }
        for t in self.templates.values() {
            decls.push(Declaration::Template(t.clone()));
        }
        for h in &self.hooks_before {
            decls.push(Declaration::Hook(h.clone()));
        }
        for h in &self.hooks_after {
            decls.push(Declaration::Hook(h.clone()));
        }
        for h in &self.hooks_session_start {
            decls.push(Declaration::Hook(h.clone()));
        }
        for h in &self.hooks_on_write {
            decls.push(Declaration::Hook(h.clone()));
        }
        for h in &self.hooks_session_end {
            decls.push(Declaration::Hook(h.clone()));
        }
        decls
    }

    /// №495: attach the server-level distillation hub (the serve path).
    /// Both backends then route their distill touchpoints through the
    /// hub instead of the per-context state.
    // №567: pub for the metalogos-server transport (see eval_statements).
    pub fn attach_distill_hub(
        &mut self,
        hub: std::sync::Arc<dyn crate::distill_hub::DistillAccess>,
    ) {
        self.distill_hub = Some(hub);
    }

    /// Clone pattern definitions, struct types, learnable patterns, rules,
    /// sandboxes, module namespaces, templates, and variables from this interpreter
    /// into another interpreter. MERGES (does not replace) into target, so
    /// definitions accumulate correctly across multiple calls.
    /// Used to propagate program definitions into per-request interpreters in server mode.
    pub fn clone_definitions_into(&self, target: &mut Interpreter) {
        for (k, v) in &self.struct_types {
            target.struct_types.entry(k.clone()).or_insert(v.clone());
        }
        for (k, v) in &self.patterns {
            target.patterns.entry(k.clone()).or_insert(v.clone());
        }
        // №1125: the promote overlay merges too (the published
        // generations are part of the live state — the overlay entry
        // shadows the load-time one in the target).
        for (k, v) in self
            .pattern_generation_overlay
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
        {
            target
                .pattern_generation_overlay
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .insert(k.clone(), v.clone());
        }
        for (k, v) in &self.learnable_patterns {
            target
                .learnable_patterns
                .entry(k.clone())
                .or_insert(v.clone());
        }
        for r in &self.rules {
            target.rules.push(r.clone());
        }
        for (k, v) in &self.sandboxes {
            target.sandboxes.entry(k.clone()).or_insert(v.clone());
        }
        for (k, v) in &self.module_namespaces {
            target
                .module_namespaces
                .entry(k.clone())
                .or_insert(v.clone());
        }
        for (k, v) in &self.templates {
            target.templates.entry(k.clone()).or_insert(v.clone());
        }
        for (k, v) in &self.variables {
            target.variables.entry(k.clone()).or_insert(v.clone());
        }
        // Наряд №332/№387 (bug gh#544, found by the №402 pin test):
        // origin declarations propagate to per-request interpreters —
        // the route-body media contour (`from <origin> media_store_*`,
        // `media_source_capture`) dispatches through
        // `media_bind_origin_dispatch(&store, &self.origin_decls, …)`,
        // and a per-request interpreter without the decls failed loud
        // with "media_bind_origin: unknown origin" while the SAME
        // program worked on the VM backend (`Vm::load_program`
        // registers `program.origin_decls` per request) and at the TW
        // top level (the declaration pass populates `origin_decls`
        // directly). UNION, not overwrite, first-wins on the name —
        // the same merge discipline as every other definition class
        // above: the startup chain (run_server / run_test_server_*)
        // merges one declaration at a time through throwaway
        // interpreters, so re-meeting the same origin is a no-op
        // (the №399 idempotency lesson). Per-request store isolation
        // is NOT affected: `media_store` is a per-interpreter
        // `Mutex<MediaStore>` and a fresh per-request interpreter
        // still starts with its own empty store.
        for (k, v) in &self.origin_decls {
            target
                .origin_decls
                .entry(k.clone())
                .or_insert_with(|| v.clone());
        }
        // №426 (ADR-0175 §3.4): the schema DDL travels with the
        // definitions — every fresh context can replay it against its
        // own connection (UNION by name, first-wins — the merge
        // discipline of every other definition class).
        for schema in &self.schemas {
            if !target.schemas.iter().any(|sk| sk.name == schema.name) {
                target.schemas.push(schema.clone());
            }
        }
        if let Some(ref db) = self.db_config {
            target.db_config = Some(db.clone());
        }
        // Copy resolved DB URL so per-request interpreters can open their own connections
        if let Some(ref url) = self.db_url {
            target.db_url = Some(url.clone());
        }
        // Share db_conn via Arc so in-memory DB persists between requests.
        // Guard (naryad №381, found by the Stage 4 benchmark corpus): only
        // overwrite the target connection when the source actually holds one.
        // Server startup (run_server / run_test_server_with_backend) runs each
        // declaration on a throwaway interpreter and merges — every merge AFTER
        // the db {} declaration carried db_conn = None and clobbered the
        // established in-memory connection, so every query() in a route body
        // failed with "no database connection" (reconnect_db() treats
        // in-memory as "already shared via this Arc" and does not reopen).
        if self
            .db_conn
            .lock()
            .map(|guard| guard.is_some())
            .unwrap_or(false)
        {
            target.db_conn = self.db_conn.clone();
        }
        // Copy embedding manager (for recall() — semantic memory search)
        // EmbeddingManager is cheap to clone; it lazily initializes backends.
        // We don't clone the internal cache/embeddings — each interpreter builds its own.

        // Наряд №12 Bug 1 + O-2: Copy all hook types so they work in route handlers
        for h in &self.hooks_before {
            target.hooks_before.push(h.clone());
        }
        for h in &self.hooks_after {
            target.hooks_after.push(h.clone());
        }
        for h in &self.hooks_session_start {
            target.hooks_session_start.push(h.clone());
        }
        for h in &self.hooks_on_write {
            target.hooks_on_write.push(h.clone());
        }
        for h in &self.hooks_session_end {
            target.hooks_session_end.push(h.clone());
        }
        // Наряд №392: deny handlers propagate to per-request interpreters
        // (a route handler that hits a runtime gate must find the same
        // on_deny surface the top-level program declared).
        // Наряд №399 (bug gh#520): UNION, not overwrite — and idempotent.
        // Server startup (run_server / run_test_server_with_backend_in_dir)
        // merges one declaration at a time; every non-OnDeny declaration
        // carries an EMPTY handler list, so an overwrite silently dropped
        // the handlers accumulated from earlier merges (the №381 db_conn
        // clobber class) and routes failed loud instead of degrading
        // through on_deny. Identity is (class, span): the parser gives
        // every declaration a unique span, so re-merging the same program
        // re-meets the same span and is a no-op — no duplicate handlers.
        for d in &self.deny_handlers {
            if !target
                .deny_handlers
                .iter()
                .any(|t| t.class == d.class && t.span == d.span)
            {
                target.deny_handlers.push(d.clone());
            }
        }
        // №1735 (issue #1735, P0 — the serve merge + tick context,
        // 03.11): the capability permit roster propagates with the SAME
        // merge discipline as every definition class above (№332/№387 —
        // UNION, add-only, an empty roster contributes nothing; the
        // boot merge runs ONE declaration per throwaway interpreter, so
        // an overwrite would wipe the roster the `profile capability`
        // declaration contributed with the next merge). The consumer
        // evidence: BOTH serve context builders go through THIS method —
        // the boot merge (`merge_interpreter` →
        // `from.clone_definitions_into`) and the fresh program context
        // (`fresh_program_context`, used by the native cron ticks AND
        // the TW route bodies) — and before this fix neither leg
        // carried `capability_permits`, so a correctly declared office
        // refused every sharp carrier from a native cron tick with
        // IRREVERSIBLE_NO_GRANT under BOTH serve backends (the tick
        // executes on the tree-walking interpreter whatever the serve
        // backend is — №426). The roster's ORIGIN is unchanged: only
        // `permits_from_declarations` (the entry's `profile capability
        // { allow_carrier: … }`) and the VM wire field produce it — an
        // undeclared program propagates an empty roster and refuses
        // exactly as before (the gate stays fail-closed by default,
        // ADR-0203 §2.4; PROFILE_PERMIT_SHARP / GRANT_ALWAYS untouched).
        target
            .capability_permits
            .merge_union(&self.capability_permits);
        // №952 + ADR-0161: the egress posture rides the boot merge too —
        // the route bodies (the native cron ticks, the TW route bodies)
        // must see the SAME posture the boot resolved (the №426 lesson:
        // the tick executes on the TW interpreter whatever the backend).
        target.egress_advisory = self.egress_advisory;
        // ADR-0053: copy conversation config (conversations themselves are per-session).
        // №521: CONDITIONAL on the source actually having SEEN a
        // `conversation {}` declaration — the boot merge runs ONE
        // declaration per throwaway interpreter, and an unconditional copy
        // let a later declaration's defaults clobber the declared config
        // (the serve path never saw the program's own settings — the
        // №520-serve-e2e red run caught it; the №381 clobber class).
        if self.conversation_config_declared {
            target.conversation_config = self.conversation_config.clone();
            target.conversation_config_declared = true;
        }

        // Copy LLM cache so route handlers benefit from cached LLM responses
        if let Ok(mut target_cache) = target.llm_cache.lock() {
            if let Ok(src_cache) = self.llm_cache.lock() {
                for (k, v) in src_cache.iter() {
                    target_cache.entry(*k).or_insert(v.clone());
                }
            }
        }

        // Copy pattern stats so inspect() works in route handlers
        if let Ok(mut target_stats) = target.pattern_stats.lock() {
            if let Ok(src_stats) = self.pattern_stats.lock() {
                for (k, v) in src_stats.iter() {
                    target_stats.entry(k.clone()).or_insert(v.clone());
                }
            }
        }
    }
}

#[cfg(test)]
mod n399_deny_handler_merge_tests {
    use super::*;
    use crate::ast::{Declaration, OnDenyDecl};

    // Handlers are constructed directly (no parser mention — the C4
    // acyclicity ratchet counts cfg(test) file edges, and an
    // interpreter→parser edge would grow the frozen SCC). The bodies are
    // empty: these tests pin the MERGE mechanics, handlers never fire.
    fn on_deny(class: &str) -> Declaration {
        Declaration::OnDeny(OnDenyDecl {
            span: Span::unknown(),
            class: class.to_string(),
            body: Vec::new(),
        })
    }

    fn interp_with_handlers(classes: &[&str]) -> Interpreter {
        let mut interp = Interpreter::new();
        let decls = classes.iter().map(|c| on_deny(c)).collect();
        interp
            .run(decls)
            .expect("on_deny declarations register clean");
        interp
    }

    // Наряд №399 (bug gh#520): merging a non-OnDeny declaration must not
    // clobber the handlers accumulated from earlier merges (server startup
    // merges one declaration at a time — overwrite dropped the handler).
    #[test]
    fn n399_union_not_overwrite() {
        // handler merged FIRST, then a handler-less interpreter merges:
        // the handler must survive.
        let with_handler = interp_with_handlers(&["db"]);
        assert_eq!(with_handler.deny_handlers.len(), 1);
        let handlerless = Interpreter::new();
        let mut target = with_handler;
        handlerless.clone_definitions_into(&mut target);
        assert_eq!(
            target.deny_handlers.len(),
            1,
            "an empty source list must not clobber accumulated handlers"
        );
        // reverse order: handler merged into a target that already merged
        // other declarations must still land (and not be overwritten away).
        let mut acc = Interpreter::new();
        let handler = interp_with_handlers(&["db"]);
        handler.clone_definitions_into(&mut acc);
        assert_eq!(acc.deny_handlers.len(), 1, "union must append");
        assert_eq!(acc.deny_handlers[0].class, "db");
    }

    // Наряд №399 (item 2): merge idempotency — repeated merges of the same
    // program (same declaration, same span) must not duplicate handlers.
    #[test]
    fn n399_merge_idempotent_no_duplicates() {
        let source = interp_with_handlers(&["db"]);
        let mut target = Interpreter::new();
        source.clone_definitions_into(&mut target);
        source.clone_definitions_into(&mut target);
        source.clone_definitions_into(&mut target);
        assert_eq!(
            target.deny_handlers.len(),
            1,
            "the same on_deny declaration re-merged must dedupe by (class, span)"
        );
        // two DIFFERENT on_deny declarations (distinct classes) coexist.
        let both = interp_with_handlers(&["db", "*"]);
        assert_eq!(both.deny_handlers.len(), 2);
        let mut target2 = Interpreter::new();
        both.clone_definitions_into(&mut target2);
        both.clone_definitions_into(&mut target2);
        assert_eq!(target2.deny_handlers.len(), 2, "distinct handlers coexist");
    }
}
