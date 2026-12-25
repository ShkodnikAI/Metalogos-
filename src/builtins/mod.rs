// ── Built-in functions for METALOGOS M1+M2 ────────────────────────────

use crate::interpreter::Value;
pub type BuiltinFn = fn(&[Value]) -> Result<Value, String>;

// №467 (gh#688): the stage-0 signature type vocabulary — the `Type`
// enum, the const fill-site parser (`from_path`) and the full parser
// (`parse_type`). The `BuiltinSpec.return_type` field below is filled
// from the string path at registry construction.
pub mod sig_types;
pub use sig_types::Type;

/// Registry of built-in functions.
pub struct Builtins {
    funcs: std::collections::HashMap<String, BuiltinFn>,
}

/// Metadata for a single builtin function.
/// This is the SINGLE SOURCE OF TRUTH for all builtin metadata AND handler.
/// Every consumer (compiler, VM, semantic, runtime) reads from here.
///
/// - `name`: function name as exposed to the DSL
/// - `arity`: minimum arity; 0 = variadic (skip arity check)
/// - `max_arity`: None = exact match (arity is exact), Some(M) = accepts arity..=M
/// - `category`: logical group for documentation and error messages
/// - `layer`: architectural layer — "core", "platform", or "ext"
/// - `return_type`: the stage-0 typed signature (№467): `Type::from_path`
///   of the documented string path at the fill site; `Unknown` = the
///   honest "not typed yet" (the CI share metric counts non-Unknown)
/// - `parameterized`: №623 — the spec string carries `List<T>`/`Struct<Name>`
///   (the third metric's in-tree fact; the enum stays erased)
/// - `field_meta`: №627 — the raw field-label section inner of the spec
///   string (`"f1:label,f2:label"` — the `Struct<Name>{...}` form), `""` =
///   no metadata. The SIDE-TABLE of the stage-2 preparation (ADR-0178):
///   the label metadata lives in the registry, NOT in the `Type` enum.
///   Parse with `sig_types::parse_field_meta` (fail-closed); the in-tree
///   armor test pins every non-empty value to the №627 grammar.
/// - `handler`: the Rust function that implements this builtin.
///   `None` = осознанная заглушка (stub — no runtime handler, e.g.
///   historical placeholders kept for bytecode index stability).
#[derive(Debug, Clone)]
pub struct BuiltinSpec {
    pub name: &'static str,
    pub arity: usize,             // minimum arity; 0 = variadic (skip arity check)
    pub max_arity: Option<usize>, // None = exact match (arity is exact), Some(M) = accepts arity..=M
    pub category: &'static str,
    pub layer: &'static str, // "core" | "platform" | "ext"; default "core"
    pub return_type: Type,   // №467 stage 0: the typed signature (Unknown = not typed yet)
    pub parameterized: bool, // №623: the spec string carries List<T>/Struct<Name> (the third metric's in-tree fact; the enum stays erased)
    pub field_meta: &'static str, // №627: the raw field-label section inner ("f:label,...") or "" — the registry side-table, the enum NOT extended
    pub handler: Option<BuiltinFn>, // None = stub (intentionally no handler)
    /// №796 (gh#1534, Wave 64 P1 — the C3 (a) owner decision): the
    /// maturity tier — `"stable"` | `"experimental" | `"parked"` (the
    /// owner's rule table). REQUIRED by every spec! arm — a registration
    /// without an explicit tier is a compile error (the gate is the
    /// grammar itself).
    pub tier: &'static str,
    /// №802 (gh#1549, wave 65, the C6 R-b 2 static check): the RAW
    /// return-type spelling from the spec! row ("" = the row is
    /// untyped). `Type::Union` is a flat tag — the ARMS live in the
    /// spec! string and are erased by `from_path` (the №740 erasure
    /// discipline); the raw spelling is the SSOT the UNCHECKED_OPTION
    /// walk re-reads to learn whether a union row carries a `Unit` arm
    /// (an `Option<T>` in the ADR-0198 vocabulary). No shadow table —
    /// the same literal feeds both `return_type` and this field.
    pub return_type_raw: &'static str,
}

/// Macro for concise BuiltinSpec construction.
///
/// Stub variants (no handler — `handler: None`):
///   spec!("name", N, "cat")                  → exact arity, core layer
///   spec!("name", N, M, "cat")               → range N..=M, core layer
///   spec!("name", N, "cat" => "ext")         → exact arity, explicit layer
///   spec!("name", N, M, "cat" => "ext")      → range, explicit layer
///
/// Handler variants (use `;` to separate handler from metadata):
///   spec!("name", N, "cat"; handler)         → exact arity, core layer, handler
///   spec!("name", N, M, "cat"; handler)       → range, core layer, handler
///   spec!("name", N, "cat" => "ext"; handler) → exact arity, explicit layer, handler
///   spec!("name", N, M, "cat" => "ext"; handler) → range, explicit layer, handler
#[macro_export]
macro_rules! spec {
    // ── Handler variants (most specific first) ──
    ($name:expr, $arity:expr, $max:expr, $cat:expr => $layer:expr; $handler:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr => $layer:expr; $handler:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $max:expr, $cat:expr; $handler:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr; $handler:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    // ── Stub variants (handler: None) ──
    ($name:expr, $arity:expr, $max:expr, $cat:expr => $layer:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: None,
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr => $layer:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: None,
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $max:expr, $cat:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: None,
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::Unknown,
            return_type_raw: "",
            parameterized: false,
            field_meta: "",
            handler: None,
            tier: $tier,
        }
    };

    // ── №740 (gh#1378, Wave 53, lane α): the TYPED-HANDLERLESS
    // variant ── the row's live handler is the LANE INTERCEPT (the №26
    // P1-7 db gate: the intercepts precede the registry dispatch on
    // BOTH lanes — the t6 fact), so the registry row stays
    // `handler: None` (the context-less dispatch is the loud stub,
    // unchanged) while the row carries the DOCUMENTED LIVE SIGNATURE
    // through the same from_path conversion. The `intercept` marker
    // token distinguishes the arm from the handler variants — a bare
    // string type would otherwise mis-bind as `$handler` and fail the
    // BuiltinFn cast (fail-loud at compile time); placed BEFORE the
    // typed-handler arms so the marker wins the match order.
    ($name:expr, $arity:expr, $max:expr, $cat:expr; intercept, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: None,
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr; intercept, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: None,
            tier: $tier,
        }
    };

    // ── Typed-handler variants (№467 stage 0) ──
    // The trailing `, $rt` after the handler carries the documented
    // string path of the return type; `Type::from_path` converts it to
    // the enum AT THE FILL SITE (an unparseable path is honestly
    // `Unknown`). The stub rows stay untyped until a documented path
    // exists — №740 (lane α) added the ONE exception: the intercept
    // rows above, whose live handler facts are documented by the lane
    // intercepts themselves (the signature rides the registry row, the
    // handler stays None).
    ($name:expr, $arity:expr, $max:expr, $cat:expr; $handler:expr, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr; $handler:expr, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: "core",
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $max:expr, $cat:expr => $layer:expr; $handler:expr, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: Some($max),
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    ($name:expr, $arity:expr, $cat:expr => $layer:expr; $handler:expr, $rt:expr, $tier:expr) => {
        $crate::builtins::BuiltinSpec {
            name: $name,
            arity: $arity,
            max_arity: None,
            category: $cat,
            layer: $layer,
            return_type: $crate::builtins::sig_types::Type::from_path($rt),
            return_type_raw: $rt,
            parameterized: $crate::builtins::sig_types::path_is_parameterized($rt),
            field_meta: $crate::builtins::sig_types::field_meta_of($rt),
            handler: Some($handler as $crate::builtins::BuiltinFn),
            tier: $tier,
        }
    };
    // ── №796 gate: a registration WITHOUT an explicit tier is a compile
    // error — the maturity vocabulary (stable/experimental/parked, the
    // owner's C3 (a) rule) is mandatory on every spec! row.
    ($($rest:tt)*) => {
        compile_error!("spec! without an explicit tier (№796): every registration carries \"stable\" | \"experimental\" | \"parked\" as the trailing argument")
    };
}

pub(crate) mod core;
use core::*;
// №567: pub for the metalogos-server transport (ServeRouteExecGuard).
pub mod io;
use io::*;
pub(crate) mod registry;
pub use registry::*;
pub(crate) mod math;
/// Наряд №182: shared f64 math primitives (sigmoid_raw, softmax_raw) used by
/// both `math.rs` (builtin_sigmoid/builtin_softmax) and `nn/activation.rs`.
pub(crate) mod math_core;
use math::*;
pub(crate) mod collections;
use collections::*;
/// Наряд №595 (Волна 30): the UTC calendar arithmetic — the ISO parse /
/// format / signed day-difference surface. A leaf module (the C4
/// ratchet); the handlers are imported by `registry.rs` explicitly.
pub(crate) mod calendar_utc;
/// Наряд №591 (Волна 30): the spectral contour — the Lomb–Scargle
/// periodogram for unevenly sampled series. A leaf module (the C4
/// ratchet): depends only on core helpers and interpreter values. The
/// handlers are imported by `registry.rs` explicitly (the glob would be
/// an unused-import warning — registry is the single consumer).
pub(crate) mod spectral;
pub mod string;
use string::*;
// Наряд №274 (ADR-0136): core-функция маскирования публична для fuzz-цели
// (конвенция №256) — metalogos::builtins::redact_string.
pub use string::redact_string;
// Наряд №284 (P1, M1): canary-токены недоверенного текста — чистые ядра
// публичны для тестов и fuzz (конвенция №256); модуль pub(crate),
// контрактная поверхность — два билтина в реестре.
pub(crate) mod canary;
use canary::*;
pub use canary::{
    canary_check_core, canary_insert_core, is_canary_id, CanaryCheck, CanaryMark, CANARY_PREFIX,
};
pub(crate) mod crypto;
use crypto::*;
pub(crate) mod session;
use session::*;
pub(crate) mod json;
use json::*;
pub(crate) mod llm;
use llm::*;
// Наряд №269: structured LLM output — pure validator/loop exported for tests
// and embedders (ADR-0133); the module itself stays pub(crate).
pub(crate) mod llm_schema;
use llm_schema::*;
pub use llm_schema::{
    call_llm_schema_core, check_schema_supported, mock_instance_from_schema,
    schema_retries_from_env, validate_json_against_schema,
};
// Наряд №286 (P2, M1): json_validate — валидатор ADR-0133 как standalone
// builtin («shape-before-use»); чистое ядро публично для тестов (лекало
// canary №284). Модуль pub(crate), контрактная поверхность — один билтин.
pub(crate) mod json_validate;
use json_validate::*;
pub use json_validate::{json_validate_core, JsonValidateResult};
pub(crate) mod http;
use http::*;
pub use http::{check_url_ssrf, is_blocked_address};
// N4 (gh#1213): the egress-hardening surface — the pure allowlist matcher
// + the env-driven gate, the robots.txt ruleset/TTL (the contract tests
// pin the matching table, the longest-match verdict and the 24 h TTL).
pub use http::{check_url_host_allowed, host_allowed, RobotsRules, ROBOTS_TTL};
// N3 (gh#1212): the Telegram send-family retry helper — the pure delay
// computation is exported so the 30 s ceiling is pinned without sleeping.
pub use server::{telegram_retry_delay_ms, TgRetryCause, TELEGRAM_RETRY_CAP_MS};
// Наряд №268: MCP stdio-клиент (ADR-0132, Accepted) — модуль pub(crate),
// контрактная поверхность — два билтина в реестре.
pub(crate) mod mcp;
use mcp::*;
// №1061 (MX-001, issue #2211): the Markdown memory provider — the named
// sections of CONTEXT.md, the append-only MEMORY.md journal, the atomic
// tmp+fsync+rename write and the md_flush barrier before compaction.
pub(crate) mod md_memory;
use md_memory::*;
pub(crate) mod memory;
pub(crate) mod memory_typed;
pub use memory::init_kv_persist;
use memory::*;
use memory_typed::*;
// Наряд №352 (ADR-0174): дуплекс-канал — barge-in по лестнице приоритетов сессии №348.
pub(crate) mod duplex;
use duplex::*;
// Наряд №355 (registry В5 — Phase 5 «Embodied, sim-only», ADR-0159): the
// embodied type surfaces — Device/WorldState/ActionChunk/Pose/Trajectory/
// GoalPredicate/Proof over the sim-only contour (state: src/embodied.rs).
pub(crate) mod embodied;
use embodied::*;
// Наряд №272 (ADR-0134): векторный контур — embed / vec_store / vec_search.
// Feature-gate `vec` off-by-default (паттерн candle/vision, ADR-0104);
// в `portable` включён (ADR-0134 D3).
#[cfg(feature = "vec")]
pub(crate) mod vector;
// №546 (ADR-0178 §5.4–5.5): the embedding seam — the secret-family check
// and the contour call budget, shared by the seam's three entry points.
// №567: pub for the metalogos-server transport.
pub mod embed_seam;
// №546: the test-side scope constructor (the same reset the route/tick
// boundaries perform) is part of the public seam surface.
pub use embed_seam::ContourBudgetScope;
pub use memory::{reset_session_store, session_key_count, session_store_count};
#[cfg(feature = "vec")]
use vector::*;
// Наряд №281 (P2, M2): user_profile — детерминированная выжимка
// контейнера (static/dynamic/buckets) из KV-записей container:<c>:...
// с ин-процессным кэшем (поколение KV-записей + mtime файла).
// БЕЗ feature-гейта: kv-контур ядровой, vec не нужен.
pub(crate) mod profile;
use profile::*;
pub use profile::{user_profile_core, CONTAINER_PREFIX};
// Наряд №280 (P2, M2): memory_forget — управляемое забывание с границами
// (dry_run-превью → apply по явным ids; soft-delete ledger с batch_id;
// vec_search получает include_forgotten). Тот же feature-gate `vec`.
#[cfg(feature = "vec")]
pub(crate) mod memory_forget;
#[cfg(feature = "vec")]
use memory_forget::*;
#[cfg(feature = "vec")]
pub use memory_forget::{memory_forget_core, FORGET_BATCH_PREFIX};
// Наряд №285 (P2, feature/memory): text_chunk — структура-осознанное
// чанкование для RAG-пайплайна (каскад разделителей + overlap + слияние,
// markdown-секции с header_path). Без feature-гейта: чистая строковая
// функция; token-бюджет — реюз token_count (memory.rs SSOT-estimate).
pub(crate) mod text_chunk;
use text_chunk::*;
// Наряд №282 (P3, СПАЙК — Tier 3): SMFS-аналог — память как виртуальная
// read-only ФС (префикс sm:) поверх user_profile №281, перехват в io.rs.
// Прототип влит в main решением владельца (PR #349): вердикт спайка GO
// (docs/research/naryad-282-smfs-spike.md), реестр билтинов и аритмии
// файловых билтинов не меняются.
// №418: the reliability core (fire decision, window scans, delivery) is
// part of the public crate API — the integration tests pin it.
pub mod cron;
pub(crate) mod smfs;
pub use cron::init_reminder_persist;
use cron::*;
// Наряд №253: exec-гейт serve-контекста — публичный контракт для тестов
// и эмбеддеров (сам модуль io остаётся pub(crate)).
pub use io::{
    current_exec_context, env_gate, exec_gate, set_process_mode, ExecContext, ProcessMode,
    ServeRouteExecGuard, TopLevelRegistrationGuard,
};
pub mod pdf;
pub use pdf::*;
pub(crate) mod regex;
use regex::*;

// Наряд №179b: Reflex training/prediction builtins.
// Наряд №180:   Reflex persistence (save/load to SQLite ADR-0116).
// Handlers are stubs — real dispatch is in interpreter::execution::invoke()
// and interpreter::reflex_builtin::invoke_reflex_* (for FnCall
// expressions inside pattern bodies). The dispatch functions are pub so
// the interpreter can call them; the stubs are pub(crate) so the spec!
// macro in registry.rs can reference them.
pub mod reflex;
pub mod vision;
// №799 (T2, gh#1488): the parked surface SSOT — the always-compiled
// (name, feature, basis) table behind the [BUILTIN_PARKED] check
// refusal. The rows themselves gate in registry.rs; the parity lock
// (tests/naryad_799_parked_parity.rs) pins table ↔ rows set-equality.
pub mod parked;
pub mod pg;
// Наряд №331 (ADR-0162): unified media layer — media_store_* / media_save /
// media_retain / media_release / media_meta. NOT feature-gated: the store,
// handles, and at-rest sealing have no inference-stack dependencies (mirrors
// the vision-store reasoning: the contract is testable in the default build).
pub mod media;
// Наряд №333 (ADR-0163): backend registry builtins — backend_list().
pub mod backends;
// Наряд №440 (P1, feature/forecast): the forecasting domain —
// series_make/series_pull/forecast_next/forecast_state/forecast_points
// over the `timeseries` registry class (state: src/forecast.rs).
pub(crate) mod forecast;
// Наряд №335 (spec §7.2 v2): consent grant/revoke + quarantine sink +
// ledger export — the consent component's language surface.
pub mod consent;
// Naryad №861 (wave 75 — W-D, ADR-0205 §3): the typed-approval consent
// surface — approval_issue / approval_revoke (the verify side is the
// approval gate composed inside capability::authorize_call).
pub(crate) mod approval;
// Naryad #390 (ADR-0155): Grant algebra builtins — issue/subgrant/revoke/use
// + the granted destructive-SQL action surface.
pub mod grants;
// Naryad #387 (ADR-0149 D1/D6): the likeness ritual surface —
// likeness_challenge / likeness_verify over the opaque LikenessToken.
pub mod likeness;
// Naryad #393 (ADR-0167): Action Ledger v1 builtins — count/head introspection,
// the two FILE-EGRESS export profiles (classified Sink), rotation, snapshot.
pub mod ledger;
// Наряд №825 (ADR-0200): the attest_verify builtin — read-only provenance
// verification of a declared Reflex model against its stored certificate.
pub mod attest;
pub use attest::{attest_verify_dispatch, spec_of_dispatch, NAME_ATTEST_VERIFY, NAME_SPEC_OF};
use attest::{builtin_attest_verify_stub, builtin_spec_of_stub};
// №1149 (issue #2422, волна W-D — D3): the tri-state provenance verify —
// `verify_provenance(data, label)` (ADR-0243 §4; the program-side surface
// of `provenance::verify_inbound`; every non-OK verdict flags the bytes
// unverified_provenance — they refuse at the db_execute use-site gate).
pub(crate) mod provenance;
use provenance::builtin_verify_provenance;
// Наряд №275 (ADR-0137): LLM streaming builtins — llm_stream_open/next/close.
// Module is NOT feature-gated: the opaque handle + registry + SSE parser
// live in `crate::llm` (always available); HTTP streaming requires
// `reqwest::blocking` (always available, no extra feature flag).
pub mod llm_stream;
// №1036 (ZG-5, issue #2141, ADR-0228): the telemetry surface — the log
// records, the process metrics, the span points. The confidentiality-only
// observability lane: the labeled values refuse [CLEARANCE], no implicit
// redact (ADR-0136 D2 stays explicit-only).
pub mod telemetry;
// №1037 (ZG-6, issue #2142, ADR-0229): the durable job queue — the
// idempotent enqueue, the claim/settle cycle, the DLQ. The payload gate
// rides sink_kind "memory" (the persistence vocabulary).
pub mod jobs;
// №1063 (MX-003, issue #2213, ADR-0235): the wave runtime — wave_plan /
// wave_report over the caller's ticket document (the typed core lives in
// src/waves.rs; the rows are Pure: the escalation is a value, never a write).
pub mod waves;
// №1069 (DR-1, issue #2230): the grader-verifiers — grade_exact
// (deterministic, no LLM) and grade_rubric (the schema verdict over the
// LLM lane); both append the DecisionTrace row (the ADR-0210 contour).
pub mod grade;
// №1071 (DR-1, issue #2232): the search-call economics counter — dt_cost
// writes the cost event as its own DecisionTrace row (the v1 canonical
// form is untouched), dt_cost_total reads the per-session aggregate.
pub mod dt_cost;
// №1067 (MX-006, issue #2220): the approved-only skill reader — the only
// in-language door to an installed SKILL.md (the store lives under the
// №455-denied .metalogos/**; pending/tampered refuse loudly).
pub mod skills;
// №1070 (DR-1, issue #2231): the simulated-environment search tools —
// sim_search (the snippet channel) / sim_page (the full document)
// over the typed-memory corpus lane (read-only, public containers).
pub mod gate_report;
// №1127 (issue #2339, plan RSI §5): the improvement loop's budget
// charge surface — the declared caps enforced, the crossing refuses
// [RSI_BUDGET_ESCAPE] (the governor, src/governor.rs).
pub mod gate_charge;
pub mod pattern_compile;
pub mod pattern_promote;
pub mod pattern_source;
pub mod sim_env;
// №1073 (wave AN-1, issue #2241): the live skill-index verifier —
// skill_index_verify(corpus_dir) proves the declarations against the
// real corpus (the shared dispatch both lanes call).
pub mod skill_verify;
// №1065 (MX-005, issue #2215): the machine-graph-v1 export builtin — the
// one-arg String surface over src/graph_compile.rs (Pure: text → text).
pub mod graph;
#[cfg(feature = "candle")]
pub use reflex::{build_reflex_gen_model, build_reflex_seq_model};
pub use reflex::{
    build_reflex_model, reflex_generate_dispatch, reflex_list_dispatch, reflex_load_dispatch,
    reflex_metrics_dispatch, reflex_predict_dispatch, reflex_save_dispatch, reflex_train_dispatch,
};
pub use reflex::{
    builtin_reflex_bpe_decode, builtin_reflex_bpe_encode, builtin_reflex_bpe_save,
    builtin_reflex_bpe_train, builtin_reflex_detokenize, builtin_reflex_tokenize,
};
// Наряд №240 (Vision R4.2): real-path dispatch functions (shared by the
// interpreter and the VM) + last-resort registry stubs.
// Наряд №242 (R6.1): vision_save/vision_load dispatches joined the family
// (state-carrying + the program's db connection).
// Наряд №243 (R6.2): vision_edit dispatch joined the family
// (state-carrying; signed-source contract).
// Наряд №244 (R6.3): LoRA dispatches joined the family (SQLite BLOB store,
// composite provenance). The gated sign/insert contract function
// (`vision_generate_sign_and_insert`) is NOT re-exported here — like its
// №243 лекало, tests import it via the module path.
pub use vision::{
    vision_edit_check_dims_r41, vision_edit_check_dims_vae_factor, vision_edit_dispatch,
    vision_export_dispatch, vision_export_raw_dispatch, vision_generate_dispatch,
    vision_list_dispatch, vision_load_dispatch, vision_lora_check_adapter_path,
    vision_lora_composite_model_sha256, vision_lora_generate_dispatch, vision_lora_load_dispatch,
    vision_save_dispatch,
};
// Наряд №331 (ADR-0162): media dispatch functions (shared TW + VM).
// The last-resort registry stubs are pub(crate) — registry.rs imports
// them directly from the module (лекало vision).
pub use media::{
    media_bind_origin_dispatch, media_manifest_dispatch, media_meta_dispatch,
    media_release_dispatch, media_retain_dispatch, media_save_dispatch,
    media_source_capture_dispatch, media_store_dispatch, ocr_extract_dispatch, omni_ask_dispatch,
    stt_transcribe_dispatch, vision_understand_dispatch,
};
// №939 (ADR-0182 §3.3 step 3) + №945 (ADR-0182 §7.3): the video bridge
// dispatch — the builtin's own `video` gate applies to the whole step.
#[cfg(feature = "video")]
pub use media::video_understand_dispatch;
// Наряд №333 (ADR-0163): backend registry listing.
pub use backends::builtin_backend_list;

impl Default for Builtins {
    fn default() -> Self {
        Self::new()
    }
}

impl Builtins {
    pub fn new() -> Self {
        // Наряд №170: SSOT — all handlers are in BUILTIN_REGISTRY.
        // No manual funcs.insert calls needed. The registry is the
        // single source of truth for both metadata and handlers.
        let mut funcs = std::collections::HashMap::with_capacity(BUILTIN_REGISTRY.len());
        for spec in BUILTIN_REGISTRY {
            if let Some(h) = spec.handler {
                funcs.insert(spec.name.to_string(), h);
            }
        }

        Builtins { funcs }
    }

    /// Наряд №287: заменить хендлер билтина на пользовательский
    /// (doc-тесты: read-only профиль — сетевые/exec-заглушки).
    /// Реестр НЕ меняется (SSOT нетронут) — подмена только в этом
    /// экземпляре Builtins данного Interpreter.
    pub fn override_handler(&mut self, name: &str, f: BuiltinFn) {
        self.funcs.insert(name.to_string(), f);
    }

    /// Verify builtin registry consistency (debug builds).
    #[cfg(debug_assertions)]
    #[allow(dead_code)]
    fn check_registry_sync(&self) {
        for spec in BUILTIN_REGISTRY.iter() {
            if spec.category != "stateful"
                && spec.category != "stub"
                && spec.category != "graph"
                && spec.category != "mtree"
                && spec.category != "cron"
                && spec.category != "test"
            {
                assert!(
                    self.funcs.contains_key(spec.name),
                    "BUILTIN_REGISTRY '{}' has no handler in Builtins::new()",
                    spec.name
                );
            }
        }
    }

    /// Look up a built-in by name.
    pub fn get(&self, name: &str) -> Option<&BuiltinFn> {
        self.funcs.get(name)
    }

    /// Return the set of function names registered in the dispatcher.
    /// Used by registry_sync_check test to detect funcs.insert without paired spec!.
    pub fn dispatcher_names(&self) -> std::collections::HashSet<String> {
        self.funcs.keys().cloned().collect()
    }
}

pub(crate) mod server;
use server::*;
pub(crate) mod office;
use office::*;
pub(crate) mod email;
use email::*;
// №1134 (issue #2384, P0 security): the TLS perimeter of the DAV clients
// (card_*/cal_*) — the shared allow-list decision + the loud bypass event.
pub(crate) mod calendar;
pub(crate) mod dav_tls;
use calendar::*;
pub(crate) mod contacts;
use contacts::*;
// ADR-0192 (N5, gh#1215): the `html` capability feature — the DOM
// extraction family (html_select / html_text / html_links) on the
// html5ever stack. The module is cfg-neutral: the registry surface is
// ALWAYS present (the N559 arity export moves with the registry, the
// vision/voice rhythm), the handlers refuse LOUDLY without the feature
// (naming ADR-0192), never silently.
pub(crate) mod html_dom;
use html_dom::*;
// ADR-0192 (N6, gh#1216): the `xml` capability feature — the feed/XML
// family (feed_parse / sitemap_parse / xml_parse) on the xml5ever stack.
// The module is cfg-neutral like html_dom: the registry surface is
// ALWAYS present, the handlers refuse LOUDLY without the feature.
pub(crate) mod xml_ops;
use xml_ops::*;

// Наряд №74 / №111: SVG Graphics & Diagrams (feature-gated)
#[cfg(any(feature = "svg", feature = "chart", feature = "diagram"))]
pub(crate) mod svg;
#[cfg(any(feature = "svg", feature = "chart", feature = "diagram"))]
use svg::*;
// Наряд №86 / №111: Mini template engine
#[cfg(feature = "template")]
pub(crate) mod template;
#[cfg(feature = "template")]
use template::*;
// Наряд №1038 (ADR-0232): ai_vision_classify — the typed top-k classifier
// with the passport-threshold fail-closed gate, and safety_review — the
// typed review wrap the SAFETY_DOUBLES_REQUIRED invariant demands.
// (No glob: the registry imports the two handlers explicitly, the
// semantic invariant names them by their DSL strings.)
pub(crate) mod ai_vision;
#[cfg(test)]
mod tests;
