// ── №1036 (ZG-5, issue #2141, ADR-0228): the telemetry surface ──────────
//
// log_info / log_warn / log_error(msg, fields?) — the structured log
// records; metric_counter(name, delta?) / metric_histogram(name, value) —
// the process metrics; trace_span(name, fields?) — the span record.
//
// THE LANE RULE (the wave's core claim): observability must not carry
// confidential data — the leak becomes a compile failure. The six builtins
// classify Role::Sink with sink_kind "log" (semantic.rs): the
// CONFIDENTIALITY-ONLY gate — the values labeled Secret/private refuse
// `[SINK_CLEARANCE]`, the №1032 user labels (pii/exact_geo/media) judge
// under the program's policy rows (`[CLEARANCE] L -> log_*`). The UNTRUSTED
// integrity PASSES: logging the request data is the lane's primary use
// (the №951 delivery reasoning — the integrity axis is for data that
// DECIDES something). NO implicit redact: a labeled value either passes
// (Public) or refuses loudly — a silent masking would LAUNDER the leak
// (ADR-0136 D2 keeps redact explicit-only).
//
// The records ride the process journal (the stderr `[LOG]`/`[METRIC]`/
// `[TRACE][audit-event]` lines — the same observable channel as every
// audit event); the metric aggregates live in the process-static registry.
//
// №1059 (ZG-2, issue #2207, ADR-0233): the READ seam — `metric_get(name)`
// returns the aggregate as a Struct (unknown name → Unit, not an error)
// and `metric_list()` lists the counter names of THIS process. Both
// results carry the reserved user word `internal` (semantic.rs /
// runtime_labels.rs): a process metric is perimeter data — it reaches a
// public sink only through the program's explicit №1032 release row
// (`requires internal` / `allows internal`). The CONSTANT-NAME rule: the
// name argument of every journal-writing telemetry builtin must be a
// literal or a public value — the name rides the stderr journal verbatim
// (ADR-0228), so `metric_counter("spot:" + grid_id, 1)` is the
// `area`-label leak and refuses `[TELEMETRY_NAME_TAINT]` (static walk +
// the runtime twin, one verdict rule both lanes). The journal read stays
// absent (the delivery is the deployment's concern — ADR-0228 §5).

use crate::interpreter::values::{coded_error, Value};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// №1059: the builtins whose argument #0 is the JOURNAL NAME position —
/// the string that rides the stderr journal verbatim (ADR-0228). The
/// constant-name rule gates exactly this argument on both lanes (the
/// static walk in semantic.rs and the runtime twin in runtime_labels.rs).
/// `metric_list` takes no name and is not here.
pub const TELEMETRY_NAME_SINKS: &[&str] = &[
    "log_info",
    "log_warn",
    "log_error",
    "metric_counter",
    "metric_histogram",
    "trace_span",
    "metric_get",
];

/// №1059: the loud constant-name code — the static walk and the runtime
/// twin share the spelling (one verdict, two lanes).
pub const CODE_TELEMETRY_NAME_TAINT: &str = "TELEMETRY_NAME_TAINT";

/// The process metric aggregates: (count, sum, min, max) per name.
#[derive(Debug, Clone, Copy, Default)]
pub struct Metric {
    pub count: u64,
    pub sum: f64,
    pub min: f64,
    pub max: f64,
}

static METRICS: Mutex<BTreeMap<String, Metric>> = Mutex::new(BTreeMap::new());

pub const CODE_TELEMETRY_ARG: &str = "TELEMETRY_ARG";

fn string_arg(args: &[Value], index: usize, op: &str) -> Result<String, String> {
    match args.get(index) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Err(coded_error(
            CODE_TELEMETRY_ARG,
            format!(
                "{op} argument #{} must be String, got {}",
                index + 1,
                other.type_name()
            ),
        )),
        None => Err(coded_error(
            CODE_TELEMETRY_ARG,
            format!(
                "{op} argument #{} missing (the arity gate should have refused earlier)",
                index + 1
            ),
        )),
    }
}

fn float_arg(args: &[Value], index: usize, op: &str) -> Result<f64, String> {
    match args.get(index) {
        Some(Value::Float(f)) => Ok(*f),
        Some(other) => Err(coded_error(
            CODE_TELEMETRY_ARG,
            format!(
                "{op} argument #{} must be Float, got {}",
                index + 1,
                other.type_name()
            ),
        )),
        None => Err(coded_error(
            CODE_TELEMETRY_ARG,
            format!("{op} argument #{} missing", index + 1),
        )),
    }
}

/// The optional `fields` argument: a Struct (the typed field map) or the
/// absent tail. Anything else refuses loudly — the telemetry lane does not
/// guess shapes.
fn fields_arg(args: &[Value], index: usize, op: &str) -> Result<Option<Value>, String> {
    match args.get(index) {
        None | Some(Value::Unit) => Ok(None),
        Some(s @ Value::Struct { .. }) => Ok(Some(s.clone())),
        Some(other) => Err(coded_error(
            CODE_TELEMETRY_ARG,
            format!(
                "{op} argument #{} (fields) must be a Struct literal, got {} — the field labels ride the struct values and the sink gate judges them (ADR-0228 §2)",
                index + 1,
                other.type_name()
            ),
        )),
    }
}

/// Render the fields struct for the journal line: `k=v` pairs in the
/// insertion order of the map. Values render through the Display impl.
fn render_fields(v: Option<&Value>) -> String {
    match v {
        Some(Value::Struct { fields, .. }) => fields
            .iter()
            .map(|(k, val)| format!("{k}={val}"))
            .collect::<Vec<_>>()
            .join(" "),
        _ => String::new(),
    }
}

fn log_impl(level: &'static str, args: &[Value]) -> Result<Value, String> {
    let msg = string_arg(args, 0, "log")?;
    let fields = fields_arg(args, 1, "log")?;
    let rendered = render_fields(fields.as_ref());
    if rendered.is_empty() {
        eprintln!("[LOG][audit-event] level={level} msg={msg}");
    } else {
        eprintln!("[LOG][audit-event] level={level} msg={msg} {rendered}");
    }
    Ok(Value::Unit)
}

/// `log_info(msg, fields?)` — the info-level structured record.
pub fn log_info_impl(args: &[Value]) -> Result<Value, String> {
    log_impl("info", args)
}

/// `log_warn(msg, fields?)` — the warn-level structured record.
pub fn log_warn_impl(args: &[Value]) -> Result<Value, String> {
    log_impl("warn", args)
}

/// `log_error(msg, fields?)` — the error-level structured record.
pub fn log_error_impl(args: &[Value]) -> Result<Value, String> {
    log_impl("error", args)
}

/// `metric_counter(name, delta?)` — increment the named counter by delta
/// (the default 1.0); returns the NEW total (the honest read-back — the
/// caller sees the aggregate it just produced). The delta must be finite.
pub fn metric_counter_impl(args: &[Value]) -> Result<Value, String> {
    let name = string_arg(args, 0, "metric_counter")?;
    let delta = match args.get(1) {
        None | Some(Value::Unit) => 1.0,
        Some(_) => float_arg(args, 1, "metric_counter")?,
    };
    if !delta.is_finite() {
        return Err(coded_error(
            CODE_TELEMETRY_ARG,
            "metric_counter: the delta must be a finite number — NaN/Inf refuse loudly",
        ));
    }
    let mut map = METRICS.lock().unwrap_or_else(|e| e.into_inner());
    let m = map.entry(name.clone()).or_default();
    m.count += 1;
    m.sum += delta;
    let total = m.sum;
    eprintln!("[METRIC][audit-event] counter name={name} delta={delta} total={total}");
    Ok(Value::Float(total))
}

/// `metric_histogram(name, value)` — record ONE observation; the aggregate
/// keeps (count, sum, min, max). Returns Unit (the observation is recorded,
/// not read back — the distribution is the operator's surface).
pub fn metric_histogram_impl(args: &[Value]) -> Result<Value, String> {
    let name = string_arg(args, 0, "metric_histogram")?;
    let value = float_arg(args, 1, "metric_histogram")?;
    if !value.is_finite() {
        return Err(coded_error(
            CODE_TELEMETRY_ARG,
            "metric_histogram: the observation must be a finite number — NaN/Inf refuse loudly",
        ));
    }
    let mut map = METRICS.lock().unwrap_or_else(|e| e.into_inner());
    let m = map.entry(name.clone()).or_insert(Metric {
        count: 0,
        sum: 0.0,
        min: value,
        max: value,
    });
    m.count += 1;
    m.sum += value;
    if value < m.min {
        m.min = value;
    }
    if value > m.max {
        m.max = value;
    }
    eprintln!(
        "[METRIC][audit-event] histogram name={name} value={value} count={} sum={} min={} max={}",
        m.count, m.sum, m.min, m.max
    );
    Ok(Value::Unit)
}

/// `trace_span(name, fields?)` — record ONE span-start point (the name +
/// the optional field map). No pairing/close surface in the wave's scope:
/// the span is a POINT record in the journal — the honest semantics
/// documented in ADR-0228 §5 (a paired open/close lane is the owner's
/// separate decision).
pub fn trace_span_impl(args: &[Value]) -> Result<Value, String> {
    let name = string_arg(args, 0, "trace_span")?;
    let fields = fields_arg(args, 1, "trace_span")?;
    let rendered = render_fields(fields.as_ref());
    if rendered.is_empty() {
        eprintln!("[TRACE][audit-event] span name={name}");
    } else {
        eprintln!("[TRACE][audit-event] span name={name} {rendered}");
    }
    Ok(Value::Unit)
}

/// `metric_get(name)` — the aggregate of the named counter as a Struct
/// with the fields `count`, `sum`, `min`, `max` (the same four numbers
/// the process-statics keep for №1036). An unknown name returns Unit —
/// the absence is a VALUE (the `kv_get` form), not an error: the caller
/// branches on it. The counter/histogram split shares the map: a name
/// fed by both forms reports the joined aggregate (count = the number of
/// recorded observations, sum = the delta/histogram sum, min/max = the
/// histogram bounds — a pure counter keeps min=max=0.0 until a histogram
/// observation arrives, the honest zeros of the №1036 registry).
pub fn metric_get_impl(args: &[Value]) -> Result<Value, String> {
    let name = string_arg(args, 0, "metric_get")?;
    let map = METRICS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(m) = map.get(&name) else {
        return Ok(Value::Unit);
    };
    let mut fields = std::collections::HashMap::new();
    fields.insert("count".to_string(), Value::Float(m.count as f64));
    fields.insert("sum".to_string(), Value::Float(m.sum));
    fields.insert("min".to_string(), Value::Float(m.min));
    fields.insert("max".to_string(), Value::Float(m.max));
    Ok(Value::Struct {
        type_name: "Metric".to_string(),
        fields,
    })
}

/// `metric_list()` — the counter names of THIS process, in the registry
/// order (the BTreeMap keeps them sorted — the deterministic listing the
/// dashboards and the self-audit need). The journal read stays absent:
/// names only, no payloads (ADR-0228 §5).
pub fn metric_list_impl(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err(coded_error(
            CODE_TELEMETRY_ARG,
            "metric_list takes no arguments — the listing is process-wide",
        ));
    }
    let map = METRICS.lock().unwrap_or_else(|e| e.into_inner());
    Ok(Value::List(
        map.keys().map(|k| Value::String(k.clone())).collect(),
    ))
}

/// The process metric aggregate read — the TEST seam (the language read
/// surface is `metric_get`/`metric_list` since №1059; this accessor
/// stays for the №1036 unit pins, which assert the RAW aggregate without
/// the label lane).
pub fn metric_snapshot(name: &str) -> Option<Metric> {
    METRICS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .get(name)
        .copied()
}
