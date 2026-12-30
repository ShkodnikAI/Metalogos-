// ── Naryad #393 (ADR-0167 §3.5): Action Ledger language surface ───────
//
// Builtins, NOT new AST nodes — the consent-component precedent (№335):
// the flow layer needs no new syntax, the record writes live in the
// action paths themselves (src/ledger.rs §3.4 hooks), and the surface
// below is introspection + egress only.
//
//   - `ledger_count()`   — in-process record count (a READ, not egress);
//   - `ledger_head()`    — the current head hash (designed to be
//     published out-of-band — the external anchor of ADR-0167 §7);
//   - `ledger_export(path)` — FILE EGRESS: the verifiable JSONL chain to
//     a sandboxed path, classified Sink (the `consent_ledger_export`
//     precedent — the №326 "policy as value" audit posture);
//   - `ledger_export_intoto(path)` — FILE EGRESS: the in-toto Statement
//     profile (ADR-0157), same Sink classification;
//   - `ledger_rotate()`  — append a key-rotation record (signed by the
//     still-active key); returns the new key id;
//   - `ledger_snapshot()` — append a snapshot record pinning the head;
//     returns the snapshot record hash (the archive anchor).

use crate::interpreter::values::Value;

/// `ledger_count()` — number of records in the process-local journal.
pub(crate) fn builtin_ledger_count(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err(format!(
            "ledger_count: expects 0 arguments, got {}",
            args.len()
        ));
    }
    let n = crate::ledger::count()?;
    Ok(Value::Float(n as f64))
}

/// `ledger_head()` — the current head hash ("" for an empty journal).
pub(crate) fn builtin_ledger_head(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err(format!(
            "ledger_head: expects 0 arguments, got {}",
            args.len()
        ));
    }
    Ok(Value::String(crate::ledger::head_hash()?))
}

/// Shared egress path for the two export profiles: sandboxed write (the
/// consent_ledger_export posture — FILE EGRESS, classified Sink).
fn export_to(path: &str, content: String, fn_name: &str) -> Result<Value, String> {
    // №475 (issue #723): the egress write goes through the facade — the
    // hard write-deny (no ledger_export onto app.mlog/.env) + the
    // deny-list with the allowlist crane + the serve containment, on top
    // of the sandbox it already had.
    crate::fs_gate::write_bytes(path, fn_name, content.as_bytes())
        .map_err(|e| format!("{}: {}", fn_name, e))?;
    let safe_path =
        crate::builtins::io::sandbox_path_ex(path, crate::builtins::io::SandboxMode::ForWrite)
            .map_err(crate::builtins::io::sandbox_violation)?;
    Ok(Value::String(safe_path.display().to_string()))
}

/// `ledger_export(path)` — dump the verifiable JSONL chain to a sandboxed
/// path. FILE EGRESS — classified Sink, audited. Returns the written path.
pub(crate) fn builtin_ledger_export(args: &[Value]) -> Result<Value, String> {
    const FN_NAME: &str = "ledger_export";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (path), got {}",
            FN_NAME,
            args.len()
        ));
    }
    let path = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: path must be String, got {}",
                FN_NAME,
                other.type_name()
            ))
        }
    };
    let jsonl = crate::ledger::export_jsonl()?;
    export_to(&path, jsonl, FN_NAME)
}

/// `ledger_export_intoto(path)` — dump the in-toto Statement profile
/// (ADR-0157) to a sandboxed path. FILE EGRESS — classified Sink.
pub(crate) fn builtin_ledger_export_intoto(args: &[Value]) -> Result<Value, String> {
    const FN_NAME: &str = "ledger_export_intoto";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (path), got {}",
            FN_NAME,
            args.len()
        ));
    }
    let path = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: path must be String, got {}",
                FN_NAME,
                other.type_name()
            ))
        }
    };
    let stream = crate::ledger::export_intoto()?;
    export_to(&path, stream, FN_NAME)
}

/// `ledger_rotate()` — append a key-rotation record (signed by the
/// still-active key); returns the NEW key id. Subsequent records are
/// signed by the fresh key (signer continuity, ADR-0167 §3.2).
pub(crate) fn builtin_ledger_rotate(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err(format!(
            "ledger_rotate: expects 0 arguments, got {}",
            args.len()
        ));
    }
    let key_id = crate::ledger::rotate()?;
    Ok(Value::String(key_id))
}

/// `ledger_snapshot()` — append a snapshot record pinning the head;
/// returns the snapshot record hash (the `mlog ledger archive` anchor).
pub(crate) fn builtin_ledger_snapshot(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err(format!(
            "ledger_snapshot: expects 0 arguments, got {}",
            args.len()
        ));
    }
    let hash = crate::ledger::snapshot()?;
    Ok(Value::String(hash))
}

/// `ledger_verify(path)` — Naryad #415 (P2-2 residue): READ (ingress, NOT
/// egress) — a sandboxed read of an exported JSONL chain that returns the
/// STRUCTURAL verification verdict as a `LedgerVerdict` struct:
///   `ok`, `records`, `head_hash`, `distinct_keys`, `anchored_start`,
///   `error_record` (1-based Float, or Unit when the fault is chain-level
///   or absent), `error_reason` ("" when ok).
/// The chain checks are the library's `ledger_verify` — the crypto is not
/// re-implemented here. A missing file is a soft verdict (`ok=false`,
/// "cannot read") per the №254 read contract; a sandbox escape stays a
/// loud `[SANDBOX_VIOLATION]`.
pub(crate) fn builtin_ledger_verify(args: &[Value]) -> Result<Value, String> {
    const FN_NAME: &str = "ledger_verify";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (path), got {}",
            FN_NAME,
            args.len()
        ));
    }
    let path = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: path must be String, got {}",
                FN_NAME,
                other.type_name()
            ))
        }
    };
    if crate::builtins::io::sandbox_path_missing(&path) {
        // №254 soft read contract: the file is not there — report it as a
        // failed verification instead of a loud breach (nothing escaped).
        let mut fields = std::collections::HashMap::new();
        fields.insert("ok".to_string(), Value::Bool(false));
        fields.insert("records".to_string(), Value::Float(0.0));
        fields.insert("head_hash".to_string(), Value::String(String::new()));
        fields.insert("distinct_keys".to_string(), Value::Float(0.0));
        fields.insert("anchored_start".to_string(), Value::Bool(false));
        fields.insert("error_record".to_string(), Value::Unit);
        fields.insert(
            "error_reason".to_string(),
            Value::String(format!("cannot read ledger file {}: no such file", path)),
        );
        return Ok(Value::Struct {
            type_name: "LedgerVerdict".to_string(),
            fields,
        });
    }
    let safe_path =
        crate::builtins::io::sandbox_path_ex(&path, crate::builtins::io::SandboxMode::ForRead)
            .map_err(crate::builtins::io::sandbox_violation)?;
    let verdict = crate::ledger::ledger_verify(
        crate::ledger::LedgerVerifySource::File(&safe_path),
        None,
        None,
    );
    Ok(verdict_to_value(&verdict))
}

/// `ledger_incident_report(path, opts?)` — №1164 (issue #2470, волна
/// W-G — G2, ADR-0246 §2.4): assemble the ONE-CONTOUR incident report
/// (the verbatim chain + the trace rows + the anchor material + the
/// SHA-256 digest pin) over the LIVE ledger contour and write it to a
/// sandboxed path. FILE EGRESS — classified Sink, audited (the
/// `ledger_export` posture). The opts argument is a CLOSED dictionary:
/// `anchor_head` / `anchor_key` (the optional out-of-band pins — the
/// runbook §3 form); an unknown field refuses loudly (the №1060/№284
/// form). The assembly shares the ONE library routine with the CLI —
/// the surfaces cannot drift apart byte-wise (ADR-0246 §2.4); the
/// fail-closed refusals ride the frozen №385 classes (ADR-0246 §2.3).
pub(crate) fn builtin_ledger_incident_report(args: &[Value]) -> Result<Value, String> {
    const FN_NAME: &str = "ledger_incident_report";
    if args.is_empty() || args.len() > 2 {
        return Err(format!(
            "{}: expects 1 argument (path) or 2 (path, opts), got {}",
            FN_NAME,
            args.len()
        ));
    }
    let path = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "{}: path must be String, got {}",
                FN_NAME,
                other.type_name()
            ))
        }
    };
    // The closed opts dictionary (the №1060/№284 form): an unknown
    // field refuses loudly — never silently ignored.
    let (mut anchor_head, mut anchor_key) = (None, None);
    if let Some(opts) = args.get(1) {
        let fields = match opts {
            Value::Struct { fields, .. } => fields,
            other => {
                return Err(format!(
                    "{}: opts must be a Struct (the closed dictionary), got {}",
                    FN_NAME,
                    other.type_name()
                ))
            }
        };
        for (k, v) in fields {
            match k.as_str() {
                "anchor_head" => match v {
                    Value::String(s) => anchor_head = Some(s.clone()),
                    other => {
                        return Err(format!(
                            "{}: opts.anchor_head must be String, got {}",
                            FN_NAME,
                            other.type_name()
                        ))
                    }
                },
                "anchor_key" => match v {
                    Value::String(s) => anchor_key = Some(s.clone()),
                    other => {
                        return Err(format!(
                            "{}: opts.anchor_key must be String, got {}",
                            FN_NAME,
                            other.type_name()
                        ))
                    }
                },
                other => {
                    return Err(format!(
                        "{}: unknown opts field `{other}` — the vocabulary is \
                         closed (anchor_head, anchor_key) (fail-closed, №1060/№284)",
                        FN_NAME
                    ))
                }
            }
        }
        // An EXPLICITLY EMPTY pin is a contradiction in the making —
        // refuse rather than silently drop it (fail-closed).
        if anchor_head.as_deref() == Some("") || anchor_key.as_deref() == Some("") {
            return Err(format!(
                "{}: an anchor pin is present but EMPTY — pass the real \
                 out-of-band anchor or omit the field (fail-closed, ADR-0246 §2.3)",
                FN_NAME
            ));
        }
    }
    // The live contour: the verbatim JSONL chain (the report quotes the
    // evidence — the bytes export_jsonl produced, never re-serialized).
    let chain = crate::ledger::export_jsonl()?;
    let rep = crate::incident_report::build_incident_report(
        &chain,
        anchor_head.as_deref(),
        anchor_key.as_deref(),
    )
    .map_err(|e| format!("{}: {}", FN_NAME, e))?;
    // The artifact bytes are FIXED before the write — the audit event
    // of the write itself never enters the quoted chain (the report
    // quotes the contour it was built from, byte-identical rebuilds).
    export_to(&path, rep.report, FN_NAME)
}

/// `LedgerVerdict` → the script-visible struct value (flat fields; the
/// fault position is a Float when the fault points at a record).
fn verdict_to_value(v: &crate::ledger::LedgerVerdict) -> Value {
    let mut fields = std::collections::HashMap::new();
    fields.insert("ok".to_string(), Value::Bool(v.ok));
    fields.insert("records".to_string(), Value::Float(v.records as f64));
    fields.insert("head_hash".to_string(), Value::String(v.head_hash.clone()));
    fields.insert(
        "distinct_keys".to_string(),
        Value::Float(v.distinct_keys as f64),
    );
    fields.insert("anchored_start".to_string(), Value::Bool(v.anchored_start));
    fields.insert(
        "error_record".to_string(),
        match &v.fault {
            Some(f) => match f.record {
                Some(n) => Value::Float(n as f64),
                None => Value::Unit,
            },
            None => Value::Unit,
        },
    );
    fields.insert(
        "error_reason".to_string(),
        Value::String(
            v.fault
                .as_ref()
                .map(|f| f.reason.clone())
                .unwrap_or_default(),
        ),
    );
    Value::Struct {
        type_name: "LedgerVerdict".to_string(),
        fields,
    }
}
