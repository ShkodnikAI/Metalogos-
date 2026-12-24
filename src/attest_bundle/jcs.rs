//! RFC 8785 (JCS) canonicalization over `serde_json::Value` — the pure
//! core of the attest bundle (naryad №1143, issue #2407, волна W-C — C1c).
//!
//! The subset contract (the honest boundary, fail-closed):
//! - strings, objects, arrays, and the literals `null`/`true`/`false` —
//!   the full JCS treatment (RFC 8785 §3.2.2);
//! - numbers — INTEGERS only, within the I-JSON safe range
//!   (±9007199254740991, RFC 8785 §3.2.2.3 note 1): a floating-point or
//!   out-of-range number REFUSES. The ES6 float serialization (§3.2.2.3)
//!   is deliberately out of this subset — the bundle's fields (the
//!   package text, the digests, the counters, the epochs) carry no
//!   floats, and a silent float handling would be an invention. The RFC
//!   §3.2.2/§3.2.3 sample (the numbers array) is pinned in
//!   tests/attest_bundle.rs as the REFUSAL vector.
//! - strings carry no lone surrogates — a Rust `char` cannot be one
//!   (the str type is valid UTF-8), so the §3.2.2.2 termination rule is
//!   satisfied by construction.
//!
//! The sorting is by UTF-16 code units (§3.2.3) — the pinned RFC vector
//! distinguishes it from a UTF-8 byte sort (😀 U+1F600 sorts AFTER דּ
//! U+FB33 in UTF-16 and BEFORE it in UTF-8 bytes; the vector fails a
//! byte-sorting implementation).

use serde_json::{Map, Value};

/// The canonicalization refusal set — loud, named, fail-closed.
#[derive(Debug)]
pub enum JcsError {
    /// A floating-point or out-of-I-JSON-range number — outside the
    /// bundle's integer subset (the documented boundary).
    Number(String),
}

impl std::fmt::Display for JcsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            JcsError::Number(raw) => write!(
                f,
                "jcs: the number {raw} is outside the bundle's integer subset (the I-JSON safe range; floats refuse — RFC 8785 §3.2.2.3, the documented boundary)"
            ),
        }
    }
}

impl std::error::Error for JcsError {}

/// The JCS canonical form of a JSON value (RFC 8785): no whitespace, the
/// object members sorted by their UTF-16 code units, the strings escaped
/// per §3.2.2.2, the integers in the plain decimal form.
pub fn canonicalize(value: &Value) -> Result<String, JcsError> {
    let mut out = String::new();
    write_value(value, &mut out)?;
    Ok(out)
}

fn write_value(value: &Value, out: &mut String) -> Result<(), JcsError> {
    match value {
        Value::Null => out.push_str("null"),
        Value::Bool(true) => out.push_str("true"),
        Value::Bool(false) => out.push_str("false"),
        Value::Number(n) => write_number(n, out)?,
        Value::String(s) => write_string(s, out),
        Value::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_value(item, out)?;
            }
            out.push(']');
        }
        Value::Object(map) => write_object(map, out)?,
    }
    Ok(())
}

fn write_number(n: &serde_json::Number, out: &mut String) -> Result<(), JcsError> {
    // The I-JSON safe range (RFC 8785 §3.2.2.3 note 1): ±9007199254740991.
    const SAFE_MAX: i64 = 9_007_199_254_740_991;
    if let Some(i) = n.as_i64() {
        if !(-SAFE_MAX..=SAFE_MAX).contains(&i) {
            return Err(JcsError::Number(n.to_string()));
        }
        out.push_str(&i.to_string());
        return Ok(());
    }
    if let Some(u) = n.as_u64() {
        if u > SAFE_MAX as u64 {
            return Err(JcsError::Number(n.to_string()));
        }
        out.push_str(&u.to_string());
        return Ok(());
    }
    // Floats (and NaN/Infinity, which serde_json never stores) refuse —
    // the documented boundary of the bundle subset.
    Err(JcsError::Number(n.to_string()))
}

fn write_string(s: &str, out: &mut String) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{0008}' => out.push_str("\\b"),
            '\u{0009}' => out.push_str("\\t"),
            '\u{000A}' => out.push_str("\\n"),
            '\u{000C}' => out.push_str("\\f"),
            '\u{000D}' => out.push_str("\\r"),
            c if (c as u32) < 0x20 => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

fn write_object(map: &Map<String, Value>, out: &mut String) -> Result<(), JcsError> {
    // The §3.2.3 sort: by the UTF-16 code units of the RAW (unescaped)
    // names — never the internal Map order (a BTreeMap sorts by UTF-8
    // bytes, which the pinned RFC vector disproves).
    let mut pairs: Vec<(&str, &Value)> = map.iter().map(|(k, v)| (k.as_str(), v)).collect();
    pairs.sort_by(|a, b| a.0.encode_utf16().cmp(b.0.encode_utf16()));
    out.push('{');
    for (i, (k, v)) in pairs.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        write_string(k, out);
        out.push(':');
        write_value(v, out)?;
    }
    out.push('}');
    Ok(())
}
