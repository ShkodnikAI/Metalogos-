use std::collections::HashMap;
use zeroize::Zeroizing;

/// A single variant inside a Fluid value (runtime). Contains a concrete
/// value, its declared type name, and a confidence score (0.0..1.0).
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct FluidValueVariant {
    pub type_name: String,
    pub value: Value,
    pub confidence: f64,
}

/// Opaque secret string with automatic memory zeroing on drop (Phase 7.3).
/// Implements serde by serializing as "[SECRET]" marker — actual value is NEVER persisted.
#[derive(Clone)]
pub struct SecretString(Zeroizing<String>);

impl serde::Serialize for SecretString {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        // Never serialize the actual secret — emit a safe marker
        s.serialize_str("[SECRET]")
    }
}

impl<'de> serde::Deserialize<'de> for SecretString {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        let inner = String::deserialize(d)?;
        Ok(SecretString(Zeroizing::new(inner)))
    }
}

impl std::fmt::Debug for SecretString {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SecretString([REDACTED])")
    }
}

impl SecretString {
    pub fn new(s: String) -> Self {
        SecretString(Zeroizing::new(s))
    }
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

/// Runtime value.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub enum Value {
    String(String),
    Float(f64),
    Bool(bool),
    Struct {
        type_name: String,
        fields: HashMap<String, Value>,
    },
    /// List value: ordered collection of items.
    List(Vec<Value>),
    /// Fluid value: superposition of typed variants with confidence scores.
    /// Collapses lazily at point of use (see `maybe_collapse`).
    Fluid(Vec<FluidValueVariant>),
    Unit,
    /// Opaque HTML content (Phase 6.2) — cannot be concatenated, printed, or converted to String
    Html(String),
    /// Opaque SQL query (Phase 6.3) — only created via query() builtin
    Query(String),
    /// Opaque secret value (Phase 6.4) — cannot be printed or converted to String.
    /// Phase 7.3: Internally uses SecretString (Zeroizing<String>) — memory is zeroed on drop.
    Secret(SecretString),
    /// Opaque encrypted data (Phase 6.4)
    Encrypted(Vec<u8>),
    /// Opaque password hash (Phase 6.4)
    Hash(String),
    /// Opaque session data (Phase 6.5)
    Session(std::collections::HashMap<String, String>),
    /// HTTP response value (Phase 6.1)
    /// #892: optional explicit content type — `respond_html` carries
    /// `text/html; charset=utf-8` so the server no longer serves HTML
    /// bodies as text/plain (the axum default for a bare String body).
    /// `None` keeps the historical default (respond(): text/plain).
    HttpResponse {
        status: u16,
        body: String,
        content_type: Option<String>,
        /// N7 (gh#1217): the application-defined response headers — the
        /// allowlisted set only (set_header's contract), ordered, the
        /// CR/LF-free values already validated at the builtin. The
        /// protective headers (CSP/HSTS/XCTO) stay the middleware's
        /// duty (N8) — these are the APPLICATION headers.
        headers: Vec<(String, String)>,
    },
    /// Graph subgraph — opaque first-class graph value (V3).
    /// Contains a serializable GraphSnapshot that can be passed between functions.
    Subgraph(crate::memory_graph::GraphSnapshot),
    /// Opaque Reflex model handle (Наряд №178, ADR-0114).
    /// Contains an index into ReflexRegistry — weights never enter Value.
    /// Debug prints only name and last_metric, not weights.
    Reflex(crate::nn::ReflexId),
    /// Opaque BPE vocabulary handle (Наряд №195).
    /// Contains an index into BPE_REGISTRY — vocab data never enters Value.
    BpeVocab(crate::nn::bpe::BpeVocabId),
    /// Opaque Vision artifact handle (Наряд №210, ADR-0124).
    /// Contains an index into VisionRegistry — vision artifacts never enter Value.
    Vision(crate::vision::VisionId),
    /// Opaque Voice artifact handle (Наряд №302, ADR-0144).
    /// Contains an index into VoiceRegistry — voiceprints/audio never enter Value.
    Voice(crate::voice::VoiceId),
    /// Opaque Audio artifact handle (Наряд №302, ADR-0144).
    /// Contains an index into VoiceRegistry — audio bytes never enter Value.
    Audio(crate::voice::AudioId),
    /// Opaque Video artifact handle (Наряд №307, ADR-0148).
    /// Contains an index into VideoRegistry — video bytes never enter Value.
    Video(crate::video::VideoId),
    /// Opaque LLM stream handle (Наряд №275, ADR-0137).
    /// Contains an index into `crate::llm::LLM_STREAM_REGISTRY` —
    /// the active `reqwest::blocking::Response` + SSE line buffer +
    /// provenance/usage aggregation never enter `Value`.
    LlmStream(crate::llm::LlmStreamId),
    /// Unified media handles (Наряд №331, ADR-0162): Image/Audio/
    /// VideoFrame/VideoSegment. Bytes never enter `Value` — only the
    /// opaque index into the per-interpreter (or per-VM) `MediaStore`.
    /// Byte egress is reachable only through sanctioned sinks
    /// (`media_save`, gated by №325 + the runtime backstop).
    Media(crate::media::MediaHandle),
    /// Opaque Grant capability handle (Naryad #390, ADR-0155 §3.1).
    /// The handle is an untrusted cache of the grant-ledger record
    /// (`src/grants.rs` — the SSOT for class/quota/revocation state).
    /// Non-printable, non-serializable (serde emits a dead "[GRANT]"
    /// marker — rule 2 of the ADR linearity rules); a grant consumed by
    /// use, or reconstructed through deserialization, refuses every
    /// later use with a typed error (GRANT_REUSED / GRANT_EXPIRED).
    Grant(crate::grants::GrantHandle),
    /// Opaque one-time likeness challenge (Naryad #387, ADR-0149 D1).
    /// Consumed by `likeness_verify`; serde emits a dead marker.
    LikenessChallenge(crate::likeness::ChallengeHandle),
    /// Opaque likeness consent token (Naryad #387, ADR-0149 D1/D6) —
    /// the cross-pillar credential for private/camera-origin media
    /// egress. Constructed ONLY by `likeness_verify`; a String can
    /// never occupy a token position (serde dead marker, non-printable,
    /// typed challenge parameter — the P1-7 unforgeability contract).
    Likeness(crate::likeness::TokenHandle),
    /// Opaque typed-memory container handle (Naryad #350 — the
    /// Memory<K> layer; K is the Phase-1 confidentiality label carried
    /// in the projection map). The registry in `src/memory_typed.rs` is
    /// the state; the map (`id`/`subject`/`label`) is the printable
    /// projection only (the ADR-0114 opaque pattern, the Session
    /// precedent). Appended LAST — bincode variant indices of the
    /// existing variants stay stable (.mbc compat, the №250/№264 rule).
    Memory(std::collections::HashMap<String, String>),
    /// Opaque duplex-channel handle (Naryad #352, ADR-0174 §3.3) —
    /// the barge-in channel binding ONE live session (№348) to the two
    /// directed audio flows. The registry in `src/duplex.rs` is the
    /// state; the map (`id`/`session`) is the printable projection
    /// only. Appended LAST — bincode variant indices stable (.mbc).
    Duplex(std::collections::HashMap<String, String>),
    /// Opaque embodied device handle (Naryad #355, registry В5 — Phase
    /// 5 «Embodied, sim-only», ADR-0159). The registry in
    /// `src/embodied.rs` is the state; the map (`id`/`backend`) is the
    /// printable projection only. Appended LAST — bincode variant
    /// indices stable (.mbc).
    Device(std::collections::HashMap<String, String>),
    /// Opaque embodied world snapshot (Naryad #355, ADR-0159).
    /// PRIVATE-BY-DEFAULT: the map carries `label: "private"` (the
    /// Phase-1 lattice) and every materialization surface refuses it
    /// (the typed WORLD_STATE_PRIVATE stamp + the audit record).
    WorldState(std::collections::HashMap<String, String>),
    /// Opaque embodied action chunk (Naryad #355, ADR-0159 §2.4.2).
    /// Unmakable without a bounds formula on the device profile —
    /// no unmonitored action, fail-closed (EMBODIED_UNBOUNDED).
    ActionChunk(std::collections::HashMap<String, String>),
    /// Opaque embodied pose (Naryad #355) — the numeric payload lives
    /// in the registry (the ADR-0114 opaque rationale), the map is the
    /// projection only.
    Pose(std::collections::HashMap<String, String>),
    /// Opaque embodied trajectory (Naryad #355) — the pose sequence
    /// lives in the registry; the map is the projection only.
    Trajectory(std::collections::HashMap<String, String>),
    /// Opaque embodied goal predicate (Naryad #355) — the verbatim
    /// text lives in the registry (evaluated by the №356 monitor).
    GoalPredicate(std::collections::HashMap<String, String>),
    /// Opaque embodied Proof handle (Naryad #355, the №343 signed
    /// trace: {hash(world), chunk, bounds, telemetry, verdict,
    /// hash(sim)}). The signed record lives in the registry; runtime
    /// validation checks the CONTRACT FIELDS only — execution is №356.
    Proof(std::collections::HashMap<String, String>),
    /// Opaque forecast series handle (Naryad #440 — the forecasting
    /// domain). The numeric series lives in `src/forecast.rs` (the
    /// ADR-0114 opaque pattern); the map (id/frequency/label/length/
    /// source) is the printable projection only. Appended LAST —
    /// bincode variant indices stable (.mbc).
    SeriesHandle(std::collections::HashMap<String, String>),
    /// Opaque forecast result handle (Naryad #440) — read-only,
    /// copyable (a forecast is not an asset). The prov block
    /// {window hash, rung/pin, degraded, horizon} + the JOINED source
    /// label; the DATA export is the gated surface (the typed
    /// FORECAST_TAINTED refusal + the forecast.denied ledger record).
    /// Appended LAST — bincode variant indices stable (.mbc).
    ForecastHandle(std::collections::HashMap<String, String>),
}

impl std::fmt::Display for Value {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Value::String(s) => write!(f, "{}", s),
            Value::Float(n) => write!(f, "{}", n),
            Value::Bool(b) => write!(f, "{}", b),
            Value::Struct { type_name, fields } => {
                // Issue #602 — the string projection of a `try` result is the
                // `value` field, restoring the 0.19 contract end-to-end: on
                // success `to_string(try X)` renders the inner value (0.19
                // was transparent on success), on failure the `value` field is
                // Unit so it renders "()" — the exact contract of the office
                // migration workaround `TryVal(x) = x.value`. The structural
                // contract (№374/ADR-0142) is untouched: `.ok`, `.value`,
                // `.error.code` / `.error.message` keep working, and the
                // stable error codes (№385/ADR-0169) live in the `error`
                // field, which this projection does not remove. Display is
                // shared by BOTH backends through the shared
                // `try_result_struct` builder, so the projection cannot
                // diverge between TW and VM.
                if type_name == "TryResult" {
                    if let Some(v) = fields.get("value") {
                        return write!(f, "{}", v);
                    }
                }
                write!(f, "{} {{", type_name)?;
                let pairs: Vec<_> = fields.iter().collect();
                for (i, (k, v)) in pairs.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}: {}", k, v)?;
                }
                write!(f, "}}")
            }
            Value::List(items) => {
                write!(f, "[")?;
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        write!(f, ", ")?;
                    }
                    write!(f, "{}", item)?;
                }
                write!(f, "]")
            }
            Value::Fluid(variants) => {
                // Display as the highest-confidence variant
                let best = variants.iter().max_by(|a, b| {
                    a.confidence
                        .partial_cmp(&b.confidence)
                        .unwrap_or(std::cmp::Ordering::Equal)
                });
                match best {
                    Some(v) => write!(f, "{}", v.value),
                    None => write!(f, "()"),
                }
            }
            Value::Unit => write!(f, "()"),
            // Наряд №173b: Html renders its content through Display — the
            // content was already sanitized by render()/escape_html() before
            // being wrapped in Value::Html. The [Html] placeholder was
            // causing 3 golden test failures (p115_render_basic,
            // p115_xss_escape, p6_xss_safe) where the expected output is
            // the actual HTML string, not "[Html]".
            //
            // This is safe because Value::Html is only created by:
            //   1. render() — which escapes all interpolated values
            //   2. escape_html() — which escapes the entire string
            //   3. template rendering — which uses {{ }} (auto-escaped)
            // There is no way to create Value::Html with unsanitized content.
            Value::Html(s) => write!(f, "{}", s),
            Value::Query(_) => write!(f, "[Query]"),
            Value::Secret(_) => write!(f, "[Secret]"),
            Value::Encrypted(_) => write!(f, "[Encrypted]"),
            Value::Hash(_) => write!(f, "[Hash]"),
            Value::Session(_) => write!(f, "[Session]"),
            Value::Memory(_) => write!(f, "[Memory]"),
            Value::Duplex(_) => write!(f, "[Duplex]"),
            Value::HttpResponse { status, .. } => write!(f, "[HttpResponse {}]", status),
            Value::Subgraph(snap) => write!(
                f,
                "[Subgraph {} nodes, {} edges]",
                snap.nodes.len(),
                snap.edges.len()
            ),
            Value::Reflex(id) => write!(f, "[Reflex#{}]", id.0),
            Value::BpeVocab(id) => write!(f, "[BpeVocab#{}]", id.0),
            // Наряд №210: Vision handle display — лекала Reflex.
            Value::Vision(id) => write!(f, "[Vision#{}]", id.0),
            // Наряд №302: Voice/Audio handle display — лекала Vision.
            Value::Voice(id) => write!(f, "[Voice#{}]", id.0),
            Value::Audio(id) => write!(f, "[Audio#{}]", id.0),
            // Наряд №307: Video handle display — лекала Vision/Voice.
            Value::Video(id) => write!(f, "[Video#{}]", id.0),
            // Наряд №275 (ADR-0137): LLM stream handle display —
            // лекала Reflex/Vision.
            Value::LlmStream(id) => write!(f, "[LlmStream#{}]", id.0),
            // Наряд №331 (ADR-0162): media handle display — per-kind
            // format from the handle itself ([Image#N] etc.).
            Value::Media(h) => write!(f, "{}", h),
            // Naryad #390 (ADR-0155): grant handles display as an opaque
            // marker — no scope/class detail leaks through Display (the
            // print()/to_string() surface refuses Grants outright).
            Value::Grant(_) => write!(f, "[Grant]"),
            // Naryad #387 (ADR-0149 D1/D6): likeness handles display as
            // opaque markers — no subject/scope detail leaks.
            Value::LikenessChallenge(_) => write!(f, "[LikenessChallenge]"),
            Value::Likeness(_) => write!(f, "[LikenessToken]"),
            // Naryad #355 (ADR-0159): the embodied handles display as
            // opaque markers — no device/world/proof detail leaks
            // through Display (the Grant/Likeness convention).
            Value::Device(_) => write!(f, "[Device]"),
            Value::WorldState(_) => write!(f, "[WorldState]"),
            Value::ActionChunk(_) => write!(f, "[ActionChunk]"),
            Value::Pose(_) => write!(f, "[Pose]"),
            Value::Trajectory(_) => write!(f, "[Trajectory]"),
            Value::GoalPredicate(_) => write!(f, "[GoalPredicate]"),
            Value::Proof(_) => write!(f, "[Proof]"),
            // Naryad #440: the forecast handles. Series is opaque (the
            // payload is the INPUT, potentially private — no content
            // ever renders). Forecast is TAINT-AWARE: a clean forecast
            // renders its read-only content through the forecast
            // engine; a tainted one renders the opaque marker (Display
            // cannot error — the loud typed refusal lives on the gated
            // surfaces: print/to_string/json_encode/forecast_points).
            Value::SeriesHandle(_) => write!(f, "[Series]"),
            Value::ForecastHandle(m) => write!(f, "{}", crate::forecast::forecast_display(m)),
        }
    }
}

impl Value {
    pub fn type_name(&self) -> &'static str {
        match self {
            Value::String(_) => "String",
            Value::Float(_) => "Float",
            Value::Bool(_) => "Bool",
            Value::List(_) => "List",
            Value::Struct { .. } => "Struct",
            Value::Fluid(_) => "Fluid",
            Value::Unit => "Unit",
            Value::Html(_) => "Html",
            Value::Query(_) => "Query",
            Value::Secret(_) => "Secret",
            Value::Encrypted(_) => "Encrypted",
            Value::Hash(_) => "Hash",
            Value::Session(_) => "Session",
            Value::Memory(_) => "Memory",
            Value::Duplex(_) => "Duplex",
            Value::HttpResponse { .. } => "HttpResponse",
            Value::Subgraph(_) => "Subgraph",
            Value::Reflex(_) => "Reflex",
            Value::BpeVocab(_) => "BpeVocab",
            // Наряд №210: Vision handle type name.
            Value::Vision(_) => "vision",
            // Наряд №302: Voice/Audio handle type name.
            Value::Voice(_) => "Voice",
            Value::Audio(_) => "Audio",
            // Наряд №307: Video handle type name.
            Value::Video(_) => "Video",
            // Наряд №275 (ADR-0137): LLM stream handle type name.
            Value::LlmStream(_) => "LlmStream",
            // Наряд №331 (ADR-0162): media handle type names —
            // "Image" / "Audio" / "VideoFrame" / "VideoSegment".
            Value::Media(h) => h.kind().type_name(),
            Value::Grant(_) => "Grant",
            // Naryad #387 (ADR-0149): likeness handle type names —
            // "LikenessChallenge" / "LikenessToken".
            Value::LikenessChallenge(_) => "LikenessChallenge",
            Value::Likeness(_) => "LikenessToken",
            // Naryad #355 (ADR-0159): the embodied handle type names.
            Value::Device(_) => "Device",
            Value::WorldState(_) => "WorldState",
            Value::ActionChunk(_) => "ActionChunk",
            Value::Pose(_) => "Pose",
            Value::Trajectory(_) => "Trajectory",
            Value::GoalPredicate(_) => "GoalPredicate",
            Value::Proof(_) => "Proof",
            // Naryad #440 (the forecasting domain): the handle type names.
            Value::SeriesHandle(_) => "Series",
            Value::ForecastHandle(_) => "Forecast",
        }
    }

    /// Get a field value from a struct. Returns Err if not a struct or field missing.
    pub fn get_field(&self, field: &str) -> Result<&Value, String> {
        match self {
            Value::Struct { fields, .. } => fields
                .get(field)
                .ok_or_else(|| format!("field '{}' not found on struct", field)),
            _ => Err(format!(
                "cannot access field '{}' on non-struct value ({})",
                field,
                self.type_name()
            )),
        }
    }

    /// Set a field value on a mutable struct.
    pub fn set_field(&mut self, field: &str, value: Value) -> Result<(), String> {
        match self {
            Value::Struct { fields, .. } => {
                if fields.contains_key(field) {
                    fields.insert(field.to_string(), value);
                    Ok(())
                } else {
                    Err(format!("field '{}' not found on struct", field))
                }
            }
            _ => Err(format!("cannot set field '{}' on non-struct value", field)),
        }
    }

    /// Convert to f64 for numeric comparisons.
    pub fn as_float(&self) -> Result<f64, String> {
        match self {
            Value::Float(f) => Ok(*f),
            Value::Bool(b) => Ok(if *b { 1.0 } else { 0.0 }),
            Value::String(s) => s
                .parse::<f64>()
                .map_err(|_| format!("cannot convert '{}' to Float", s)),
            _ => Err(format!("cannot convert {} to Float", self.type_name())),
        }
    }

    /// Convert to bool for condition checking.
    ///
    /// S-VAL-013 (№651): the truthy set of a CONDITION is exactly
    /// {true Bool, Float ≠ 0.0, non-empty String}; Unit is falsy; every
    /// composite / opaque / Fluid value refuses LOUDLY with the stable
    /// [TYPE_MISMATCH] code (the №629 loud-refusal class). The stamp was
    /// added by №651 — the refusal itself is original TW behavior (the VM
    /// condition path mirrors THIS method 1:1 through JumpIfNotCond, so
    /// the backends cannot drift; the soft `is_truthy` twins stay the
    /// №532 pair for &&/|| only).
    pub fn as_bool(&self) -> Result<bool, String> {
        match self {
            Value::Bool(b) => Ok(*b),
            Value::Float(f) => Ok(*f != 0.0),
            Value::String(s) => Ok(!s.is_empty()),
            Value::Unit => Ok(false),
            _ => Err(coded_error(
                CODE_TYPE_MISMATCH,
                format!("cannot convert {} to Bool", self.type_name()),
            )),
        }
    }

    /// Check if this value is a Fluid superposition.
    pub fn is_fluid(&self) -> bool {
        matches!(self, Value::Fluid(_))
    }
}

/// ADR-0142 (№374): the structured result of `try expr` —
/// `Struct { ok: Bool, value: Value, error: Unit | Struct { code, message } }`.
///
/// - success: `ok = true`, `value` = the inner expression's value, `error` = Unit;
/// - error:   `ok = false`, `value` = Unit, `error` = `Struct { code, message }`
///   where `code` is a STABLE diagnostic code (naryad №385, ADR-0169 — the
///   names below are frozen contracts under the ADR-0131 convention: the code
///   is a contract, the message text may change) and `message` carries the
///   full runtime error text.
///
/// The code set (ADR-0169 §3.1): `RUNTIME_ERROR` (honest fallback — an error
/// whose origin carries no source stamp), `LLM_TIMEOUT`,
/// `LLM_PROVIDER_UNAVAILABLE`, `SQL_ERROR`, `SANDBOX_VIOLATION`,
/// `SINK_CLEARANCE_RUNTIME`, `MEDIA_SEALED_EGRESS`, `BACKEND_DEGRADED`.
/// Classification happens ONCE per caught error, by the shared
/// [`stable_try_error_code`] reading the origin stamp the failing subsystem
/// put on the error — never by re-deriving the subsystem from message text.
///
/// Shared by BOTH backends (TW `Expr::Try` and VM `Instruction::TryEval`) so
/// the shape — and now the `code` — cannot diverge.
pub fn try_result_struct(ok: bool, value: Value, error: Option<(String, String)>) -> Value {
    let mut fields = std::collections::HashMap::new();
    fields.insert("ok".to_string(), Value::Bool(ok));
    fields.insert("value".to_string(), value);
    fields.insert(
        "error".to_string(),
        match error {
            None => Value::Unit,
            Some((code, message)) => Value::Struct {
                type_name: "TryError".to_string(),
                fields: {
                    let mut f = std::collections::HashMap::new();
                    f.insert("code".to_string(), Value::String(code));
                    f.insert("message".to_string(), Value::String(message));
                    f
                },
            },
        },
    );
    Value::Struct {
        type_name: "TryResult".to_string(),
        fields,
    }
}

// ── Stable `try.error.code` contracts (naryad №385, ADR-0169) ──────────
//
// ADR-0131 convention: a code is a FROZEN contract, the message text may
// change. These names are consumed by agent scenarios that branch on the
// failure kind (retry on LLM_TIMEOUT, hard-fail on SANDBOX_VIOLATION) —
// renaming any of them is a breaking language change and needs an ADR.

/// Honest fallback: the error's origin carries no source stamp.
pub const CODE_RUNTIME_ERROR: &str = "RUNTIME_ERROR";
/// №479 (ADR-0131 diagnostic family): a name read that no binding covers.
/// Stamped at the origin by BOTH backends (TW `undefined variable`, VM
/// `VM rule: undefined variable`) so the diff-fuzzer's class signature
/// compares stable codes, not prose wording.
pub const CODE_UNDEFINED_VARIABLE: &str = "UNDEFINED_VARIABLE";
/// №479 (ADR-0131 diagnostic family): a call to a name with no definition
/// (VM compile-time refusal; the TW semantic posture resolves lazily —
/// when it refuses, the same code is stamped).
pub const CODE_UNDEFINED_FUNCTION: &str = "UNDEFINED_FUNCTION";
/// №479 (ADR-0131 diagnostic family): an operand type a construct cannot
/// use (concatenation mismatch, non-List iteration, arity shape).
pub const CODE_TYPE_MISMATCH: &str = "TYPE_MISMATCH";
/// №481 (ADR-0131 diagnostic family): `env()` read of a variable that is
/// NOT SET — a configuration error, refused loudly (the old soft empty
/// string masked it). The explicit-silence fallback lives in `env_or`.
pub const CODE_ENV_NOT_FOUND: &str = "ENV_NOT_FOUND";
/// №481 (ADR-0131 diagnostic family): a file that EXISTS (or passed the
/// sandbox) but cannot be opened/read — a configuration/environment
/// error, refused loudly (the old silent empty string masked it).
pub const CODE_IO_ERROR: &str = "IO_ERROR";
/// Deadline / provider timeout in the `call_llm` contour.
pub const CODE_LLM_TIMEOUT: &str = "LLM_TIMEOUT";
/// LLM provider unreachable: connect failure or SmartRouter circuit open.
pub const CODE_LLM_PROVIDER_UNAVAILABLE: &str = "LLM_PROVIDER_UNAVAILABLE";
/// A `rusqlite::Error` raised by a `db_*` builtin (the SQL layer itself).
pub const CODE_SQL_ERROR: &str = "SQL_ERROR";
/// IO/exec sandbox refusal (`[SANDBOX_VIOLATION]` loud format, №254).
pub const CODE_SANDBOX_VIOLATION: &str = "SANDBOX_VIOLATION";
/// №782 (audit-23.10 A3): a multiplicative string builtin (repeat,
/// pad_left, pad_right, ...) refused BEFORE the allocation — the
/// requested size exceeds `limits::MAX_STRING_LENGTH`.
pub const CODE_STRING_TOO_LARGE: &str = "STRING_TOO_LARGE";
/// №782 (audit-23.10 A3): the native-recursion depth cap — BOTH
/// executors (VM `execute_code` entries and TW pattern invocations);
/// `METALOGOS_VM_MAX_DEPTH` is the deployment knob.
pub const CODE_CALL_DEPTH_EXCEEDED: &str = "CALL_DEPTH_EXCEEDED";
/// Runtime twin of the №325 static sink gate (VM `SinkCheck` backstop).
pub const CODE_SINK_CLEARANCE_RUNTIME: &str = "SINK_CLEARANCE_RUNTIME";
/// №1032 (ZG-1, gh#2137): the user-clearance matrix runtime refusal —
/// the [CLEARANCE] verdict the runtime twin issues when the policy
/// matrix refuses a flow (the static twin issues the SAME class).
pub const CODE_USER_CLEARANCE_RUNTIME: &str = "USER_CLEARANCE_RUNTIME";
/// №1051 (АУД-3, gh#2192 — the external audit F-3): the destructive-SQL
/// runtime refusal on the bare db_execute path — the runtime twin of the
/// static [IRREVERSIBLE_NO_GRANT]; the grant route is db_execute_with_grant
/// (№390, ADR-0155).
pub const CODE_IRREVERSIBLE_NO_GRANT_RUNTIME: &str = "IRREVERSIBLE_NO_GRANT_RUNTIME";
/// Sealed-at-rest media refused materialization (№325/ADR-0162 §2.5 backstop).
pub const CODE_MEDIA_SEALED_EGRESS: &str = "MEDIA_SEALED_EGRESS";
/// №784 (audit-23.10 A5): the not-implemented seam — a registered
/// surface whose REFERENCE row promised behavior no backend implements
/// (the authenticate mock answered Ok(Unit)) refuses LOUDLY with this
/// code naming the real path (verify_password) instead of the quiet
/// mock answer.
pub const CODE_NOT_IMPLEMENTED: &str = "NOT_IMPLEMENTED";
/// №799 (T2, gh#1488): the parked-builtin seam — a name KNOWN to the
/// registry source whose row does not compile into THIS build (the
/// feature gate, the C3 (a) tiers). The refusal names the feature and
/// the parking basis; the caller can catch [BUILTIN_PARKED] and route to
/// the feature-on path (or the documented alternative) inside the same
/// try.
pub const CODE_BUILTIN_PARKED: &str = "BUILTIN_PARKED";
/// Backend ladder exhausted (№336/ADR-0165). The typed `Degraded(t)` result
/// reuses the SAME frozen name for its `error.code` field (single constant,
/// see `src/builtins/backends.rs`) — the typed path stays typed; if such a
/// failure ever travels the String error channel, it carries this stamp.
pub const CODE_BACKEND_DEGRADED: &str = "BACKEND_DEGRADED";
/// A cron/reminder mechanics failure (naryad №413): arg/type refusals,
/// the 5-field cron-expression contract, persistence lock errors — the
/// subsystem = the scheduler support surface (`src/builtins/cron.rs`).
pub const CODE_CRON_JOB_FAILED: &str = "CRON_JOB_FAILED";

/// №1122 (issue #2334, ADR-0240 §2): `pattern_source` — the unknown-name
/// refusal. ONE code, both lanes: the TW intercept and the VM intercept
/// build the string through the ONE shared builder
/// (`builtins::pattern_source::not_found`), so the refusal text is
/// byte-identical (the crosscheck contract).
pub const CODE_PATTERN_NOT_FOUND: &str = "PATTERN_NOT_FOUND";

/// №1123 (issue #2335, ADR-0240 §2): `pattern_compile` — the named
/// sandbox declaration does not exist in the running program (the
/// contract must exist — the rights narrowing is by construction).
pub const CODE_PATTERN_SANDBOX_NOT_FOUND: &str = "PATTERN_SANDBOX_NOT_FOUND";

/// №1123: `pattern_compile` — the candidate source is not a pattern
/// candidate form (no pattern, more than one pattern, or a foreign
/// declaration kind).
pub const CODE_PATTERN_CANDIDATE_INVALID: &str = "PATTERN_CANDIDATE_INVALID";

/// №1123: `pattern_compile` — the gate name cannot resolve (the
/// gate-decl surface is №1126; the fail-closed posture refuses an
/// unresolvable contract instead of accepting it silently).
pub const CODE_PATTERN_GATE_UNAVAILABLE: &str = "PATTERN_GATE_UNAVAILABLE";

/// №1125 (issue #2337, ADR-0240 §4): `pattern_promote` — the candidate
/// replacement changes the live signature's arity (the running callers
/// bind positionally; the fail-closed posture refuses the shape change
/// instead of breaking every existing call site).
pub const CODE_PATTERN_PROMOTE_SHAPE: &str = "PATTERN_PROMOTE_SHAPE_MISMATCH";

/// №1119 (issue #2330, ADR-0240 §3): the SEALED holdout contour — a
/// write INTO a sealed path refuses fail-closed (the seal is the
/// evaluator's capability: no program write into the holdout exists;
/// the reads label instead — the loaded string carries the reserved
/// `sealed` word and the policy matrix refuses the sinks). ONE code,
/// both lanes: the refusal is built at the ONE shared resolution
/// (`builtins::io::sandbox_path_ex`), so the text is byte-identical
/// (the crosscheck contract). Branchable in `try`.
pub const CODE_RSI_HOLDOUT_SEALED: &str = "RSI_HOLDOUT_SEALED";

/// Audio egress/ingress without consent (naryad №428, ADR-0174 §4):
/// `speak_start`/`listen_start` refused fail-closed because the duplex
/// channel has no active consent grant for the direction (`audio.speak`
/// / `audio.listen` — recorded through the №335 consent contour). The
/// subsystem = the duplex surface (`src/duplex.rs`, `src/builtins/duplex.rs`).
pub const CODE_AUDIO_CONSENT_REQUIRED: &str = "AUDIO_CONSENT_REQUIRED";
/// Unknown/ended session on a session-surface call (№348; origin-stamped
/// by naryad №430): `session_get`/`duty_enter`/... on an id that is not
/// live. The subsystem = the session registry (`src/session.rs`).
pub const CODE_SESSION_UNKNOWN: &str = "SESSION_UNKNOWN";
/// A session-contract refusal (naryad №430): the closed-vocabulary
/// violations — an unknown wake source or an unknown interrupt priority
/// (the ADR-0172 §4.1/§4.2 ladders). The subsystem = the session surface.
pub const CODE_SESSION_CONTRACT: &str = "SESSION_CONTRACT";
/// №1058 (ZG-10, issue #2206, ADR-0234): the at-least-once settle refusal —
/// `job_ack(job_id, ok, lease)` by a GONE lease (the claim was reaped or
/// re-claimed) refuses LOUD (the owner decision D-2(a): the double
/// execution is VISIBLE, never silent). Program-facing (the builtin route
/// on both backends), so it IS in `ORIGIN_STAMPED_CODES`: `try{}` classifies
/// the failure — the worker can branch «re-poll the queue» inside the same
/// try (the ratified owner decision names the `_or`/try ergonomics).
pub const CODE_JOB_ACK_STALE: &str = "JOB_ACK_STALE";
/// The MCP server process failed to spawn (existing origin marker
/// `src/builtins/mcp.rs`, now whitelisted for `try`; naryad №413).
pub const CODE_MCP_SPAWN_FAILED: &str = "MCP_SPAWN_FAILED";
/// An MCP contour timeout (existing origin marker, now whitelisted).
pub const CODE_MCP_TIMEOUT: &str = "MCP_TIMEOUT";
/// An MCP stdio IO failure (existing origin marker, now whitelisted).
pub const CODE_MCP_IO_ERROR: &str = "MCP_IO_ERROR";
/// The MCP server reported `isError=true` for the tool call (existing
/// origin marker `src/builtins/mcp.rs`, now whitelisted for `try`).
pub const CODE_MCP_TOOL_ERROR: &str = "MCP_TOOL_ERROR";
/// The MCP server does not know the tool (JSON-RPC -32602 on tools/call;
/// existing origin marker, now whitelisted for `try`).
pub const CODE_MCP_TOOL_NOT_FOUND: &str = "MCP_TOOL_NOT_FOUND";
/// An MCP JSON-RPC protocol violation or unsupported shape (existing
/// origin marker, now whitelisted for `try`).
pub const CODE_MCP_PROTOCOL_ERROR: &str = "MCP_PROTOCOL_ERROR";
/// The MCP allowlist refused the server (№268/ADR-0132 D3 policy refusal;
/// existing origin marker, now whitelisted for `try`).
pub const CODE_MCP_NOT_ALLOWLISTED: &str = "MCP_NOT_ALLOWLISTED";
/// №355 (ADR-0159): the embodied contour — the typed refusals of the
/// sim-only surface (the №413 origin-stamp convention, try-branchable).
pub const CODE_EMBODIED_BACKEND_UNKNOWN: &str = "EMBODIED_BACKEND_UNKNOWN";
pub const CODE_EMBODIED_CLASS_MISMATCH: &str = "EMBODIED_CLASS_MISMATCH";
pub const CODE_EMBODIED_UNBOUNDED: &str = "EMBODIED_UNBOUNDED";
pub const CODE_EMBODIED_HANDLE_UNKNOWN: &str = "EMBODIED_HANDLE_UNKNOWN";
pub const CODE_EMBODIED_PROOF_INVALID: &str = "EMBODIED_PROOF_INVALID";
/// №355: the WorldState private-by-default materialization refusal
/// (the Phase-1 lattice / №349 consistency — ошибка + аудит).
pub const CODE_WORLD_STATE_PRIVATE: &str = "WORLD_STATE_PRIVATE";
/// №440 (the forecasting domain): the taint export refusal — printing,
/// stringifying, JSON-encoding, or projecting the POINTS of a forecast
/// derived from a tainted series is refused fail-closed (the
/// №322/№325 lattice; the refusal itself is a forecast.denied ledger
/// record).
pub const CODE_FORECAST_TAINTED: &str = "FORECAST_TAINTED";
/// №440: an unknown/dropped forecast-contour handle reached a forecast
/// surface (the EMBODIED_HANDLE_UNKNOWN convention).
pub const CODE_FORECAST_HANDLE_UNKNOWN: &str = "FORECAST_HANDLE_UNKNOWN";
/// №442 (the recall surface): the consent refusal — recalling an
/// address that names gated private memory without an active consent
/// grant refuses fail-closed (the №413 convention; the refusal itself
/// is a memory.recall.denied ledger record).
pub const CODE_MEMORY_RECALL_CONSENT_REQUIRED: &str = "MEMORY_RECALL_CONSENT_REQUIRED";
/// №445 (the forget surface): the consent refusal on the forget front
/// door — forgetting from a private container without an active consent
/// grant refuses fail-closed (the same №413 convention; the refusal
/// itself is a memory.forget.denied ledger record).
pub const CODE_MEMORY_FORGET_CONSENT_REQUIRED: &str = "MEMORY_FORGET_CONSENT_REQUIRED";
/// №445 (the poison gate): a POISONED entry (a derived-from survivor of
/// the §10.3 forget cascade) cannot materialize into any legal sink —
/// read/export refuse with this typed stamp (the quarantine is loud;
/// the content never leaves the lane).
pub const CODE_MEMORY_POISONED: &str = "MEMORY_POISONED";
/// №455 (the file-ingest gate): a file path is refused by the sandbox
/// policy — it matches the sensitive-path deny-list (`.env*`, `*.db`,
/// `*.sqlite*`, `.git/**`, `*.mlog`, `metalogos.toml`, `.mlog/**`) or, in
/// the serve-route context, points outside the data directory root
/// (`METALOGOS_DATA_DIR`, default `./data`). The refusal is loud and
/// branchable for `try` (the №254 sandbox-refusal convention).
pub const CODE_SANDBOX_SENSITIVE_PATH: &str = "SANDBOX_SENSITIVE_PATH";
/// №512 (the voice honesty wave, audit 28.09 C-06): the voiceprint store
/// refusal — persisting a voiceprint in the REAL runtime is refused
/// fail-closed because the store is an INSECURE XOR placeholder (the key
/// derives from the public name — reversible by anyone who reads the
/// table), NOT encryption. Voiceprints are biometric data (GDPR Art. 9
/// special category); the mock runtime keeps the placeholder path for the
/// existing skeleton tests. The honest crypto that lifts this refusal is
/// naryad №517. Deliberately NOT in `ORIGIN_STAMPED_CODES` yet: the store
/// has no program-facing surface (no builtin routes here), so there is no
/// `try` sewing point that could observe the stamp — the whitelist is for
/// program-visible origins only.
pub const CODE_VOICE_INSECURE_STORE: &str = "VOICE_INSECURE_STORE";

/// №517 (issue #801; audit 28.09 C-06 step 2): a legacy pre-№517 voiceprint
/// row (the insecure XOR era, algo NULL) is NEVER silently read as
/// decrypted — the load refuses with this class and asks for a re-enroll
/// (the №504 loud-migration posture). Deliberately NOT in
/// `ORIGIN_STAMPED_CODES` yet: the store has no program-facing surface
/// (the same rationale as CODE_VOICE_INSECURE_STORE above).
pub const CODE_VOICEPRINT_STALE: &str = "VOICEPRINT_STALE";

/// №517: an AES-256-GCM voiceprint row failed to decrypt — a wrong key or
/// corrupted data; the GCM auth tag refuses, nothing is returned.
/// Deliberately NOT in `ORIGIN_STAMPED_CODES` (no program-facing surface
/// yet — the same rationale as CODE_VOICE_INSECURE_STORE).
pub const CODE_VOICEPRINT_DECRYPT: &str = "VOICEPRINT_DECRYPT";

/// №556 (issue #917; audit 02.10 M-6): an AES-256-GCM audio-artifact row
/// failed to decrypt — a wrong key, corrupted data, or a transplanted blob
/// (the №527 subject binding refuses the swap: the AAD registry is
/// `voice_artifacts`, a blob moved to another name fails authentication).
/// Deliberately NOT in `ORIGIN_STAMPED_CODES` (no program-facing surface —
/// the same rationale as CODE_VOICEPRINT_DECRYPT above; the at-rest store
/// has no builtin routes).
pub const CODE_VOICE_ARTIFACT_DECRYPT: &str = "VOICE_ARTIFACT_DECRYPT";

/// №591 (Волна 30, Камертон Н1-05/Н1-07): the spectral-contour domain
/// error — a length mismatch between `times` and `values`, a non-numeric
/// element, or a non-finite one is refused loudly instead of poisoning
/// the periodogram with NaNs. Program-facing (builtin route on both
/// backends), so it IS in `ORIGIN_STAMPED_CODES`: `try{}` classifies the
/// failure to this typed code on TW and VM alike (stable_try_error_code
/// reads the position-0 stamp). Degraded data (too few points, zero
/// variance, degenerate grid) is deliberately NOT an error — it returns
/// the typed `Degraded` struct instead.
pub const CODE_SPECTRAL_INPUT: &str = "SPECTRAL_INPUT";

/// №592 (Волна 30, Камертон Н1-06): the per-call HTTP deadline expired —
/// the request did not complete within the explicit per-call timeout.
/// Distinct from the transport failure: the caller (the long-polling
/// consumer) MUST be able to branch «timeout → poll again» against
/// «connection dropped → back off».
pub const CODE_HTTP_TIMEOUT: &str = "HTTP_TIMEOUT";

/// №787 (gh#1503, Wave 63 P1 — audit-23.10 C6 I-c): the integer
/// precision-loss boundary — a SQLite/JSON integer that f64 cannot
/// represent exactly (|n| > 2^53: 64-bit ids, snowflakes) is refused
/// LOUDLY at the conversion origin (the SQLite column name or the JSON
/// path + the value), instead of the silent `n as f64` round-trip
/// distortion (the JSON `unwrap_or(0.0)` arm was worse than lossy: a
/// plausible-looking 0.0). Program-facing (the query*/parse_json
/// builtin routes on BOTH backends), so it IS in
/// `ORIGIN_STAMPED_CODES`: `try{}` classifies the failure to this typed
/// code on TW and VM alike. The exact powers of two beyond 2^53
/// (e.g. i64::MIN) stay on the unchanged Value::Float path.
pub const CODE_PRECISION_LOSS: &str = "PRECISION_LOSS";
/// №592 (Волна 30, Камертон Н1-06): the transport-level failure — DNS,
/// refused, reset, or the connection DROPPED MID-RESPONSE (the
/// `resp.text()` read). The mid-response break was previously laundered
/// into a silent empty body (`unwrap_or_default`) — now a typed error.
pub const CODE_HTTP_CONNECT: &str = "HTTP_CONNECT";
/// №592 (Волна 30, Камертон Н1-06): the server ANSWERED with a non-2xx
/// status (>= 400). A completed exchange, not a transport failure — the
/// status number stays in the message.
pub const CODE_HTTP_STATUS: &str = "HTTP_STATUS";
/// №592 (Волна 30, Камертон Н1-06): the per-call timeout argument is
/// outside the documented 1..=300 s range (or not a finite number) — the
/// LOUD replacement of the previous silent clamp (№261's `clamp(1.0,
/// 300.0)` printed nothing and proceeded).
pub const CODE_HTTP_TIMEOUT_RANGE: &str = "HTTP_TIMEOUT_RANGE";
/// N4 (gh#1213, PE-1): the egress allowlist gate — the target host (or a
/// redirect hop's host: with №261's `Policy::none` every hop is a new
/// program-level builtin call, so the check runs per hop by construction)
/// is not covered by `METALOGOS_HTTP_ALLOW_HOSTS`. A typed, branchable
/// refusal — the request never leaves the process (no DNS, no connect).
pub const CODE_HTTP_HOST_NOT_ALLOWED: &str = "HTTP_HOST_NOT_ALLOWED";
/// N4 (gh#1213, PE-1): the `{robots: true}` crawl-politeness gate — the
/// request path is refused by the host's cached robots.txt rules
/// (longest-match, the RFC 9309 reading; a missing robots file fails
/// OPEN). Typed so a program can branch «denied by robots → skip» against
/// transport failures.
pub const CODE_HTTP_ROBOTS_DENIED: &str = "HTTP_ROBOTS_DENIED";
/// N7 (gh#1217): the response-header allowlist gate — `set_header` is
/// given a name outside the five allowed application headers
/// (Cache-Control, ETag, Content-Type, Location, Content-Disposition).
/// The protective headers (CSP, XCTO, HSTS) are the middleware's duty
/// (N8) and cannot be overridden from the route. Typed so a program can
/// branch «header not allowed → drop it» against transport failures.
pub const CODE_HTTP_HEADER_NOT_ALLOWED: &str = "HTTP_HEADER_NOT_ALLOWED";
/// N7 (gh#1217): the header-injection gate — `set_header` is given a
/// name or a value carrying CR, LF or NUL (the response-splitting
/// vector). Typed, branchable on both backends.
pub const CODE_HTTP_HEADER_INJECTION: &str = "HTTP_HEADER_INJECTION";

/// №595 (Волна 30, Камертон Н1-05/Н1-07): the UTC calendar surface's
/// domain error — an invalid ISO-8601/RFC 3339 string, a non-finite
/// timestamp, or an out-of-range value is refused loudly instead of
/// producing a zero date or a poisoned day-difference. Program-facing
/// (builtin route on both backends), so it IS in `ORIGIN_STAMPED_CODES`:
/// `try{}` classifies the failure to this typed code on TW and VM alike
/// (stable_try_error_code reads the position-0 stamp).
pub const CODE_DATE_INVALID: &str = "DATE_INVALID";
/// №590 (Волна 30, Камертон Н1-05): the `normal_sample` domain error —
/// `stddev <= 0` (NaN included) is refused loudly instead of returning a
/// NaN/undefined draw. Program-facing (builtin route on both backends),
/// so it IS in `ORIGIN_STAMPED_CODES`: `try {}` classifies the failure to
/// this typed code on TW and VM alike (stable_try_error_code reads the
/// position-0 stamp).
pub const CODE_NORMAL_SAMPLE_STDDEV: &str = "NORMAL_SAMPLE_STDDEV";

/// №1063 (MX-003, issue #2213, ADR-0235): the wave-runtime refusals — the
/// planner's loud verdicts over the caller's ticket document (src/waves.rs):
/// a `requires` cycle (the refusal names the path).
pub const CODE_WAVE_CYCLE: &str = "WAVE_CYCLE";
/// №1063: the malformed wave document or attempt — the closed ticket schema
/// (an unknown key, a repeating or missing id, an unknown `requires`
/// target, a priority outside `""`/`P0..P9`, `max_attempts` < 1).
pub const CODE_WAVE_CONTRACT: &str = "WAVE_CONTRACT";
/// №1063: the attempt the state machine refuses — a BLOCKED ticket (its
/// `requires` are not done), a PAUSED one (the anti-heroism lock: the
/// owner's decision first), a DONE one, or a resume that leaves the ticket
/// at its ceiling. Program-facing (the builtin route on both backends), so
/// the three ARE in `ORIGIN_STAMPED_CODES`: `try{}` classifies the failure
/// — the worker can branch «escalate / re-plan» inside the same try.
pub const CODE_WAVE_ATTEMPT: &str = "WAVE_ATTEMPT";

/// №1065 (MX-005, issue #2215): the machine-graph-v1 export refusals —
/// the loud verdicts of src/graph_compile.rs: a wrong `version`
/// ([GRAPH_VERSION]), an id that would be lost in the export — not an
/// identifier, duplicated, or a non-canonical terminal ([GRAPH_ID]), a
/// topology that is not one linear source → steps → output chain
/// ([GRAPH_SHAPE]), a pattern node without a body ([GRAPH_BODY]), a type
/// or value the v1 literal carrier cannot hold ([GRAPH_TYPE],
/// [GRAPH_VALUE]), and the parse-back direction's verdicts ([GRAPH_PARSE]).
pub const CODE_GRAPH_VERSION: &str = "GRAPH_VERSION";
pub const CODE_GRAPH_ID: &str = "GRAPH_ID";
pub const CODE_GRAPH_SHAPE: &str = "GRAPH_SHAPE";
pub const CODE_GRAPH_BODY: &str = "GRAPH_BODY";
pub const CODE_GRAPH_TYPE: &str = "GRAPH_TYPE";
pub const CODE_GRAPH_VALUE: &str = "GRAPH_VALUE";
pub const CODE_GRAPH_PARSE: &str = "GRAPH_PARSE";

/// №1073 (wave AN-1, issue #2241): the live skill-index verifier's typed
/// refusals — branchable inside the same `try` (the №1065 shape).
pub const CODE_SKILLV_NO_CORPUS: &str = "SKILLV_NO_CORPUS";
pub const CODE_SKILLV_NAME: &str = "SKILLV_NAME";
pub const CODE_SKILLV_MISSING: &str = "SKILLV_MISSING";
pub const CODE_SKILLV_TRIGGER: &str = "SKILLV_TRIGGER";
pub const CODE_SKILLV_BUDGET: &str = "SKILLV_BUDGET";

/// The whitelist of codes a subsystem may stamp onto the String error
/// channel. `RUNTIME_ERROR` is deliberately NOT in this list: it is the
/// fallback for unstamped errors, never an explicit stamp.
const ORIGIN_STAMPED_CODES: &[&str] = &[
    CODE_LLM_TIMEOUT,
    CODE_LLM_PROVIDER_UNAVAILABLE,
    CODE_SQL_ERROR,
    CODE_SANDBOX_VIOLATION,
    // №787: the loud integer precision-loss boundary (SQLite/JSON) —
    // branchable: the caller can catch [PRECISION_LOSS] and re-read the
    // value as TEXT/CAST inside the same try.
    CODE_PRECISION_LOSS,
    // №784: the not-implemented seam (authenticate) — branchable: the
    // caller can catch [NOT_IMPLEMENTED] and route to the real
    // credential path (verify_password) inside the same try.
    CODE_NOT_IMPLEMENTED,
    // №799: the parked seam — branchable: the caller can catch
    // [BUILTIN_PARKED] and route inside the same try.
    CODE_BUILTIN_PARKED,
    CODE_SINK_CLEARANCE_RUNTIME,
    // №1032 (ZG-1): the user-clearance matrix runtime refusal.
    CODE_USER_CLEARANCE_RUNTIME,
    // №1051 (АУД-3): the destructive-SQL runtime refusal (the bare
    // db_execute path) — branchable: the caller can catch it and route
    // through db_execute_with_grant (№390, ADR-0155).
    CODE_IRREVERSIBLE_NO_GRANT_RUNTIME,
    CODE_MEDIA_SEALED_EGRESS,
    CODE_BACKEND_DEGRADED,
    // №413: the cron mechanics + the MCP contour. The MCP taxonomy ALREADY
    // existed as position-0 markers at the origin (spawn/timeout/io/
    // protocol/tool-error/tool-not-found/allowlist) — the naryad whitelists
    // them for `try` instead of adding a coarser duplicate; see the
    // constant docs and the report in issue #558.
    CODE_CRON_JOB_FAILED,
    // №428: the audio consent gate — speak/listen without an active
    // consent grant are refused fail-closed and typed for `try`.
    CODE_AUDIO_CONSENT_REQUIRED,
    // №430: the session surface — unknown sessions and the closed-
    // vocabulary contract violations (wake sources, interrupt priorities).
    CODE_SESSION_UNKNOWN,
    CODE_SESSION_CONTRACT,
    // №1058 (ZG-10): the gone-lease settle refusal (the owner decision
    // D-2(a)) — branchable: the worker catches [JOB_ACK_STALE] and
    // re-polls the queue inside the same try.
    CODE_JOB_ACK_STALE,
    CODE_MCP_SPAWN_FAILED,
    CODE_MCP_TIMEOUT,
    CODE_MCP_IO_ERROR,
    CODE_MCP_TOOL_ERROR,
    CODE_MCP_TOOL_NOT_FOUND,
    // №355: the embodied contour — the sim-only refusals and the
    // WorldState private-materialization leg (branchable office
    // policies: normalize/ask-for-elevation on WORLD_STATE_PRIVATE).
    CODE_EMBODIED_BACKEND_UNKNOWN,
    CODE_EMBODIED_CLASS_MISMATCH,
    CODE_EMBODIED_UNBOUNDED,
    CODE_EMBODIED_HANDLE_UNKNOWN,
    CODE_EMBODIED_PROOF_INVALID,
    CODE_WORLD_STATE_PRIVATE,
    // №440: the forecasting domain — the taint export gate and the
    // unknown-handle refusal (the embodied contour convention).
    CODE_FORECAST_TAINTED,
    CODE_FORECAST_HANDLE_UNKNOWN,
    // №442: the recall surface — the fail-closed consent refusal (the
    // memory_open gate parity: addressing gated private memory without
    // a grant is a typed, branchable refusal).
    CODE_MEMORY_RECALL_CONSENT_REQUIRED,
    // №445: the forget surface — the consent refusal and the poison
    // gate of the §10.3 forgetting cascade, both typed for `try` (the
    // №442 recall-gate parity).
    CODE_MEMORY_FORGET_CONSENT_REQUIRED,
    CODE_MEMORY_POISONED,
    // №455: the file-ingest gate — the sensitive-path deny-list and the
    // serve-route data-dir containment (the №254 sandbox-refusal family).
    CODE_SANDBOX_SENSITIVE_PATH,
    CODE_MCP_PROTOCOL_ERROR,
    CODE_MCP_NOT_ALLOWLISTED,
    // №591 (Волна 30): the spectral-contour input gate — malformed series
    // (length mismatch / non-numeric / non-finite) are loud typed refusals,
    // branchable on both backends.
    CODE_SPECTRAL_INPUT,
    // №592 (Волна 30): the per-call HTTP outcome taxonomy — the deadline
    // expiry, the transport failure (incl. the mid-response break), the
    // non-2xx answer and the out-of-range deadline argument. Four
    // distinct, branchable outcomes instead of one unstamped string.
    CODE_HTTP_TIMEOUT,
    CODE_HTTP_CONNECT,
    CODE_HTTP_STATUS,
    CODE_HTTP_TIMEOUT_RANGE,
    // N4 (gh#1213, PE-1): the egress hardening — the host-allowlist
    // refusal (before any DNS/connect) and the robots.txt crawl-politeness
    // refusal, both branchable on both backends.
    CODE_HTTP_HOST_NOT_ALLOWED,
    CODE_HTTP_ROBOTS_DENIED,
    // N7 (gh#1217): the response-header gates — the allowlist refusal
    // and the CR/LF injection refusal, both branchable on both backends.
    CODE_HTTP_HEADER_NOT_ALLOWED,
    CODE_HTTP_HEADER_INJECTION,
    // №595 (Волна 30): the UTC calendar surface's input gate — an invalid
    // ISO datetime string or a non-finite timestamp is a loud typed
    // refusal, branchable on both backends (never a zero date).
    CODE_DATE_INVALID,
    // №590 (Волна 30): the normal_sample domain gate — stddev <= 0 is a
    // loud typed refusal, branchable on both backends.
    CODE_NORMAL_SAMPLE_STDDEV,
    // №1063 (MX-003, ADR-0235): the wave-runtime refusals — branchable:
    // the worker catches [WAVE_CYCLE]/[WAVE_CONTRACT] to re-plan and
    // [WAVE_ATTEMPT] to escalate instead of retrying (the anti-heroism
    // contract of src/waves.rs).
    CODE_WAVE_CYCLE,
    CODE_WAVE_CONTRACT,
    CODE_WAVE_ATTEMPT,
    // №1065 (MX-005, issue #2215): the machine-graph-v1 export — a Pure
    // text transform, so most codes are schema verdicts; the worker can
    // branch «fix the graph document / refuse the export» inside the try.
    CODE_GRAPH_VERSION,
    CODE_GRAPH_ID,
    CODE_GRAPH_SHAPE,
    CODE_GRAPH_BODY,
    CODE_GRAPH_TYPE,
    CODE_GRAPH_VALUE,
    CODE_GRAPH_PARSE,
    // №1073 (wave AN-1, issue #2241): the live skill-index verifier —
    // branchable: the caller catches [SKILLV_MISSING]/[SKILLV_BUDGET] to
    // fix the index or the corpus inside the same try (the №1065 shape).
    CODE_SKILLV_NO_CORPUS,
    CODE_SKILLV_NAME,
    CODE_SKILLV_MISSING,
    CODE_SKILLV_TRIGGER,
    CODE_SKILLV_BUDGET,
];

/// Stamp an error at its ORIGIN with a stable code (naryad №385, ADR-0169).
///
/// The stamp is the existing loud `[CODE] ` prefix convention (№254's
/// `[SANDBOX_VIOLATION] …` generalized): it is set at the place where the
/// subsystem KNOWS what failed, and read back by [`stable_try_error_code`]
/// at the `try` sewing points. The visible message text is the stamp plus
/// the plain text — nothing is hidden, and an unstamped error is untouched.
/// №955 (the audit 12.11 — gh#1922): the CONSERVATIVE error-text form
/// used while the runtime has no value labels (№952): a string argument
/// quoted in an error message is replaced by its type and length — the
/// runtime cannot tell a public string from a labeled one, so the
/// honest form quotes nothing. After №952 the mask becomes conditional
/// on the value's label (the call sites keep the ONE helper).
pub fn masked_string(s: &str) -> String {
    format!("string(len={})", s.chars().count())
}

pub fn coded_error(code: &str, msg: impl std::fmt::Display) -> String {
    format!("[{}] {}", code, msg)
}

/// Split an origin stamp off the front of an error string.
///
/// Returns `(code, rest_without_stamp)` when `err` starts with a whitelisted
/// `[<CODE>] ` marker, `None` otherwise. Only a marker at position 0 counts —
/// a `[CODE]`-looking substring mid-message is content, not a stamp, so a
/// program cannot forge a classification by echoing a marker into its text.
pub fn split_origin_stamp(err: &str) -> Option<(&'static str, &str)> {
    for code in ORIGIN_STAMPED_CODES {
        let marker = format!("[{}] ", code);
        if let Some(rest) = err.strip_prefix(marker.as_str()) {
            return Some((code, rest));
        }
    }
    None
}

/// The ONE classification point for `try.error.code` (naryad №385).
///
/// Called by ALL THREE sewing points (TW `Expr::Try` in
/// `src/interpreter/execution.rs`, VM `Instruction::TryEval` in `src/vm.rs`)
/// so TW and VM necessarily agree: the same error string classifies to the
/// same code on both backends — parity by construction, divergence is a bug
/// caught by the crosscheck parity gate plus `tests/naryad_385_try_codes.rs`.
///
/// Classification is by ORIGIN STAMP (the failing subsystem's own marker),
/// never by parsing message prose: an unstamped error — whatever its text —
/// is honestly `RUNTIME_ERROR`.
pub fn stable_try_error_code(err: &str) -> &'static str {
    split_origin_stamp(err)
        .map(|(code, _)| code)
        .unwrap_or(CODE_RUNTIME_ERROR)
}

/// Prepend `head` to an error while keeping its origin stamp at the FRONT.
///
/// Wrapper layers ("call_llm() failed: …", "All LLM providers failed. …")
/// must not bury the origin stamp mid-message — the classifier reads only
/// position 0, so a naive `format!("{}: {}", head, err)` would demote a
/// stamped provider failure to an unspecific `RUNTIME_ERROR`. Unstamped
/// errors wrap exactly as before.
pub fn wrap_error_preserving_code(head: &str, err: &str) -> String {
    match split_origin_stamp(err) {
        Some((code, rest)) => coded_error(code, format!("{}: {}", head, rest)),
        None => format!("{}: {}", head, err),
    }
}

/// Opaque / sensitive values that must not be rendered by print.
/// Наряд №114.
pub fn is_nonprintable(v: &Value) -> bool {
    matches!(
        v,
        Value::Html(_)
            | Value::Query(_)
            | Value::Secret(_)
            | Value::Encrypted(_)
            | Value::Hash(_)
            | Value::Subgraph(_)
            | Value::Reflex(_)
            | Value::BpeVocab(_)
            // Naryad #390 (ADR-0155 rule 2): a grant is a capability —
            // printing/displaying it is refused like every other opaque
            // security value.
            | Value::Grant(_)
            // Naryad #387 (ADR-0149 D1/D6): likeness handles are opaque
            // security credentials — printing them is refused like every
            // other opaque handle (the ADR-0114 convention).
            | Value::LikenessChallenge(_)
            | Value::Likeness(_)
            // Наряд №210: Vision handle is opaque — must not be printed directly.
            | Value::Vision(_)
            // Наряд №302: Voice/Audio handles are opaque.
            | Value::Voice(_)
            | Value::Audio(_)
            // Наряд №307: Video handle is opaque.
            | Value::Video(_)
            // Наряд №275 (ADR-0137): LLM stream handle is opaque —
            // printing it would leak the active stream's identity
            // (provider, model, handle index) but no PII; still, the
            // convention for all opaque handles is non-printable.
            | Value::LlmStream(_)
            // Наряд №331 (ADR-0162): media handles are opaque — printing
            // them exposes only the index, but the convention for ALL
            // opaque handles is non-printable.
            | Value::Media(_)
            // Наряд №355 (ADR-0159): the embodied handles are opaque —
            // the WorldState leg additionally carries the private-by-
            // default contract (the typed WORLD_STATE_PRIVATE refusal
            // with the audit record lives in the materialization
            // surfaces; the generic opaque refusal is the floor).
            | Value::Device(_)
            | Value::WorldState(_)
            | Value::ActionChunk(_)
            | Value::Pose(_)
            | Value::Trajectory(_)
            | Value::GoalPredicate(_)
            | Value::Proof(_)
            // Naryad #440: the series handle is opaque — the numeric
            // payload (potentially private) NEVER renders. The FORECAST
            // handle is deliberately NOT here: its materialization is
            // the TAINT-CONDITIONAL gate (clean content renders; a
            // tainted forecast refuses with the typed FORECAST_TAINTED
            // stamp on the gated surfaces and its Display is the
            // fail-closed opaque marker).
            | Value::SeriesHandle(_)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secret_debug_never_leaks() {
        let secret = SecretString::new("super-secret-value-12345".to_string());
        let debug_output = format!("{:?}", secret);
        assert!(
            !debug_output.contains("super-secret-value-12345"),
            "Debug output must not contain the actual secret value"
        );
        assert_eq!(debug_output, "SecretString([REDACTED])");
    }

    #[test]
    fn value_secret_debug_never_leaks() {
        let value = Value::Secret(SecretString::new("another-secret".to_string()));
        let debug_output = format!("{:?}", value);
        assert!(
            !debug_output.contains("another-secret"),
            "Value Debug output must not contain the actual secret value"
        );
    }
}
