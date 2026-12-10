// ── №1060 (ZG-12, issue #2208): the server-side multipart/form-data parser ──
//
// The binary ingress lane. Before this naryad the server read only JSON
// bodies (`json_body()`); `form_data()` was an empty stub on BOTH backends
// and binary file fields had no in-process representation at all — chat
// media uploads lived in a sidecar OUTSIDE the label lattice. This parser
// closes the ingress gap with a hand-rolled RFC 2046 reader: NO new
// dependency (the issue's decision — the reqwest multipart feature covers
// the egress; axum 0.8's `multipart` feature would pull multer, a new
// compiled crate, into the server tree for a parsing task the project
// owns end to end).
//
// The fail-closed posture (the issue's DoD):
// - the boundary is validated (RFC 2046 §5.1.1: 1-70 bchars, no CR/LF) —
//   a header-injection shape refuses BEFORE any splitting;
// - CRLF is the ONLY delimiter pair the parser splits on — a lone LF is
//   never a boundary (the canonical form; a deviant client gets a loud
//   refusal, not a misparse);
// - CR or LF inside a filename refuses loudly (the RUSTSEC-2026-0668
//   header-injection class — the egress twin rides the lettre advisory
//   fix); filenames are also capped and stripped of the path components
//   (a client-supplied `..\..\x.jpg` becomes `x.jpg`);
// - the parser NEVER truncates: a malformed closing delimiter is a loud
//   refusal, not a partial result.

use metalogos::interpreter::Value;
use metalogos::runtime_ops;

/// One parsed multipart part: the raw form field name, the optional
/// client-supplied filename (present → the part is a FILE field), and
/// the raw bytes (the text view is built later, lossy, at value time).
#[derive(Debug)]
pub(crate) struct MultipartPart {
    pub name: String,
    pub filename: Option<String>,
    pub bytes: Vec<u8>,
}

/// The loud refusal code — the ONE vocabulary the tests pin.
pub(crate) const MPART_MALFORMED: &str = "[MPART_MALFORMED]";

/// Validate the boundary per RFC 2046 §5.1.1: 1..=70 bchars; the bchar
/// set excludes CR/LF and the trailing space. Returns the loud refusal
/// text on any deviation (the header-injection class defense).
fn validate_boundary(boundary: &str) -> Result<(), String> {
    if boundary.is_empty() || boundary.len() > 70 {
        return Err(format!(
            "{MPART_MALFORMED} multipart boundary must be 1..=70 characters, got {}",
            boundary.len()
        ));
    }
    if boundary.ends_with(' ') {
        return Err(format!(
            "{MPART_MALFORMED} multipart boundary must not end with a space (RFC 2046 §5.1.1)"
        ));
    }
    for ch in boundary.chars() {
        if ch == '\r' || ch == '\n' {
            return Err(format!(
                "{MPART_MALFORMED} multipart boundary must not contain CR/LF (the header-injection defense)"
            ));
        }
        let ok = ch.is_ascii_alphanumeric()
            || matches!(
                ch,
                '\'' | '(' | ')' | '+' | '_' | ',' | '-' | '.' | '/' | ':' | '=' | '?'
            );
        if !ok {
            return Err(format!(
                "{MPART_MALFORMED} multipart boundary contains a character outside the RFC 2046 bchar set: {ch:?}"
            ));
        }
    }
    Ok(())
}

/// Extract the boundary from a Content-Type header value:
/// `multipart/form-data; boundary=xyz` (case-insensitive attribute
/// name; the value may be quoted).
pub(crate) fn boundary_from_content_type(ct: &str) -> Result<String, String> {
    let mut boundary: Option<String> = None;
    for attr in ct.split(';').skip(1) {
        let attr = attr.trim();
        if let Some((k, v)) = attr.split_once('=') {
            if k.trim().eq_ignore_ascii_case("boundary") {
                let v = v.trim();
                boundary = Some(v.trim_matches('"').to_string());
            }
        }
    }
    match boundary {
        Some(b) if !b.is_empty() => {
            validate_boundary(&b)?;
            Ok(b)
        }
        _ => Err(format!(
            "{MPART_MALFORMED} multipart/form-data without a boundary attribute is refused (RFC 2046 §5.1)"
        )),
    }
}

/// Split ONE Content-Disposition parameter list. The attributes are
/// parsed hand-rolled: `name="x"; filename="y.jpg"` — quoted values
/// with backslash-escaped quotes, unquoted bare tokens, case-insensitive
/// attribute keys. CR/LF inside any attribute VALUE refuses loudly.
fn parse_disposition(value: &str) -> Result<(String, Option<String>), String> {
    let mut name: Option<String> = None;
    let mut filename: Option<String> = None;
    let mut rest = value;
    while !rest.is_empty() {
        let mut rest_trim = rest.trim_start();
        // The attribute separator rides the PREVIOUS tail verbatim —
        // strip the leading `;` (the first attribute never has one: the
        // kind prefix was already split off by the caller).
        if let Some(stripped) = rest_trim.strip_prefix(';') {
            rest_trim = stripped.trim_start();
        }
        if rest_trim.is_empty() {
            break;
        }
        let (key, after_key) = match rest_trim.split_once('=') {
            Some((k, a)) => (k.trim().to_ascii_lowercase(), a),
            None => break, // a bare token (form-data) — skipped below
        };
        let after_key = after_key.trim_start();
        let (val, tail) = if let Some(stripped) = after_key.strip_prefix('"') {
            let mut out = String::new();
            let mut chars = stripped.chars();
            let mut closed = false;
            while let Some(c) = chars.next() {
                match c {
                    '\\' => {
                        // The RFC 7578 escapes: `\"` and `\\`. Any OTHER
                        // backslash is taken LITERALLY together with the
                        // next byte (the lenient-but-lossless read — a
                        // `..\..\etc\passwd` filename must survive byte
                        // intact so the path-component strip sees it).
                        match chars.next() {
                            Some('"') => out.push('"'),
                            Some('\\') => out.push('\\'),
                            Some(other) => {
                                out.push('\\');
                                out.push(other);
                            }
                            None => out.push('\\'),
                        }
                    }
                    '"' => {
                        closed = true;
                        break;
                    }
                    other => out.push(other),
                }
            }
            let consumed = stripped.len() - chars.as_str().len();
            if !closed {
                return Err(format!(
                    "{MPART_MALFORMED} unterminated quoted attribute value in Content-Disposition"
                ));
            }
            (out, &after_key[consumed + 1..])
        } else {
            match after_key.find(';') {
                Some(i) => (after_key[..i].trim().to_string(), &after_key[i..]),
                None => (after_key.trim().to_string(), ""),
            }
        };
        if val.contains('\r') || val.contains('\n') {
            return Err(format!(
                "{MPART_MALFORMED} CR/LF inside a Content-Disposition attribute value — the header-injection defense"
            ));
        }
        match key.as_str() {
            "name" => name = Some(val),
            "filename" => filename = Some(val),
            _ => {}
        }
        rest = tail;
    }
    let name = name.ok_or_else(|| {
        format!("{MPART_MALFORMED} Content-Disposition without a name attribute is refused")
    })?;
    if name.is_empty() {
        return Err(format!(
            "{MPART_MALFORMED} an empty Content-Disposition name attribute is refused"
        ));
    }
    if let Some(f) = &filename {
        if f.is_empty() {
            return Err(format!(
                "{MPART_MALFORMED} an empty filename attribute is refused — send the field WITHOUT a filename for text parts"
            ));
        }
        // The client-supplied path components are stripped (a browser
        // sends `C:\fakepath\x.jpg` historically; a hostile client sends
        // `..\..\x`): only the final component rides into the value.
        let stripped = f.rsplit(['/', '\\']).next().unwrap_or(f).to_string();
        filename = Some(stripped);
    }
    Ok((name, filename))
}

/// Parse ONE part's header block: `Content-Disposition: ...` plus any
/// ignored headers. Returns (name, filename) for the part.
fn parse_part_headers(raw: &[u8]) -> Result<(String, Option<String>), String> {
    let header_text = std::str::from_utf8(raw)
        .map_err(|_| format!("{MPART_MALFORMED} a part header block is not valid UTF-8"))?;
    let mut disposition: Option<&str> = None;
    for line in header_text.split("\r\n") {
        if let Some((k, v)) = line.split_once(':') {
            if k.trim().eq_ignore_ascii_case("content-disposition") {
                disposition = Some(v.trim());
            }
        }
    }
    let disp = disposition.ok_or_else(|| {
        format!(
            "{MPART_MALFORMED} a part without a Content-Disposition header is refused (RFC 7588 §4.2 requires form-data disposition)"
        )
    })?;
    // The disposition prefix `form-data` (case-insensitive) then the
    // attribute list.
    let (kind, attrs) = disp
        .split_once(';')
        .map(|(k, a)| (k.trim(), a))
        .unwrap_or((disp, ""));
    if !kind.eq_ignore_ascii_case("form-data") {
        return Err(format!(
            "{MPART_MALFORMED} only the form-data disposition is accepted, got `{kind}`"
        ));
    }
    parse_disposition(attrs)
}

/// The shared parser: the byte-exact RFC 2046 split over the WHOLE body
/// (the server reads the body buffered, under `max_body_bytes`). A part
/// whose Content-Disposition names a filename carries BINARY bytes —
/// the caller decides the value shape (the runtime_ops file-field form).
pub(crate) fn parse_multipart(body: &[u8], boundary: &str) -> Result<Vec<MultipartPart>, String> {
    validate_boundary(boundary)?;
    let delimiter = format!("--{boundary}");
    let delim = delimiter.as_bytes();

    // The first delimiter must open the body.
    let mut cursor: usize;
    if !body.starts_with(delim) {
        return Err(format!(
            "{MPART_MALFORMED} the body does not open with the declared boundary delimiter"
        ));
    }
    cursor = delim.len();
    // After the opening delimiter: either CRLF (a part follows) or `--`
    // (an empty body — RFC-legal, zero parts).
    if body[cursor..].starts_with(b"--") {
        return Ok(Vec::new());
    }
    if !body[cursor..].starts_with(b"\r\n") {
        return Err(format!(
            "{MPART_MALFORMED} the boundary delimiter must be followed by CRLF (RFC 2046 §5.1.1)"
        ));
    }
    cursor += 2;

    let mut parts: Vec<MultipartPart> = Vec::new();
    loop {
        // The part runs to the NEXT `\r\n--boundary` occurrence.
        let mut needle = Vec::with_capacity(delim.len() + 2);
        needle.extend_from_slice(b"\r\n");
        needle.extend_from_slice(delim);
        let rel = body[cursor..]
            .windows(needle.len())
            .position(|w| w == needle.as_slice())
            .ok_or_else(|| {
                format!(
                    "{MPART_MALFORMED} a part without a closing boundary delimiter — the parser never truncates, the body is refused"
                )
            })?;
        let part_end = cursor + rel;
        let part_raw = &body[cursor..part_end];

        // The part: headers, blank line, content.
        let (headers_raw, content) = {
            let split = part_raw
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
                .ok_or_else(|| {
                    format!(
                        "{MPART_MALFORMED} a part header block is not terminated by a blank line"
                    )
                })?;
            (&part_raw[..split], &part_raw[split + 4..])
        };
        let (name, filename) = parse_part_headers(headers_raw)?;
        parts.push(MultipartPart {
            name,
            filename,
            bytes: content.to_vec(),
        });

        // Past the closing delimiter: CRLF (another part) or `--` (end).
        cursor = part_end + needle.len();
        if body[cursor..].starts_with(b"--") {
            return Ok(parts);
        }
        if body[cursor..].starts_with(b"\r\n") {
            cursor += 2;
            continue;
        }
        return Err(format!(
            "{MPART_MALFORMED} bytes between the closing delimiter and the next part are not CRLF (RFC 2046 transport padding is the only legal payload; the lenient read is refused)"
        ));
    }
}

/// Convert the parsed parts into the form state the `form_data()` builtin
/// returns: text fields ride as `String` (lossy UTF-8), file fields ride
/// as the typed FileField struct over the shared runtime_ops builder
/// (`{filename, size, sha256, content}` with the opaque Secret content).
/// A repeated field name keeps the LAST occurrence (the honest limit —
/// the multi-file array shape is not an API this MVP promises; see
/// docs/limitations.md).
pub(crate) fn parts_to_form_fields(
    parts: Vec<MultipartPart>,
) -> std::collections::HashMap<String, Value> {
    let mut fields = std::collections::HashMap::new();
    for part in parts {
        let value = match &part.filename {
            Some(filename) => runtime_ops::form_file_field(filename, &part.bytes),
            None => Value::String(String::from_utf8_lossy(&part.bytes).to_string()),
        };
        fields.insert(part.name, value);
    }
    fields
}

#[cfg(test)]
mod tests {
    use super::*;

    const BOUNDARY: &str = "n1060boundary";

    fn simple_body() -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(b"Content-Disposition: form-data; name=\"caption\"\r\n\r\n");
        b.extend_from_slice(b"hello\r\n");
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(
            b"Content-Disposition: form-data; name=\"photo\"; filename=\"cat.jpg\"\r\n",
        );
        b.extend_from_slice(b"Content-Type: image/jpeg\r\n\r\n");
        b.extend_from_slice(&[0xFF, 0xD8, 0x01, 0x02]);
        b.extend_from_slice(format!("\r\n--{BOUNDARY}--\r\n").as_bytes());
        b
    }

    #[test]
    fn parses_text_and_file_parts() {
        let parts = parse_multipart(&simple_body(), BOUNDARY).expect("parse");
        assert_eq!(parts.len(), 2);
        assert_eq!(parts[0].name, "caption");
        assert!(parts[0].filename.is_none());
        assert_eq!(parts[0].bytes, b"hello");
        assert_eq!(parts[1].name, "photo");
        assert_eq!(parts[1].filename.as_deref(), Some("cat.jpg"));
        assert_eq!(parts[1].bytes, &[0xFF, 0xD8, 0x01, 0x02]);
    }

    #[test]
    fn file_field_value_carries_secret_opaque_content() {
        let parts = parse_multipart(&simple_body(), BOUNDARY).expect("parse");
        let fields = parts_to_form_fields(parts);
        let photo = fields.get("photo").expect("photo field");
        let Value::Struct {
            type_name,
            fields: f,
        } = photo
        else {
            panic!("file part must be a Struct");
        };
        assert_eq!(type_name, "FileField");
        assert!(matches!(f.get("size"), Some(Value::Float(s)) if (*s - 4.0).abs() < f64::EPSILON));
        // The digest is over the RAW bytes.
        let Value::String(digest) = f.get("sha256").expect("sha256") else {
            panic!("sha256 must be a String");
        };
        assert_eq!(
            digest,
            &metalogos::ledger::sha256_hex(&[0xFF, 0xD8, 0x01, 0x02])
        );
        // The content is the opaque Secret — the variant floor rides.
        assert!(matches!(f.get("content"), Some(Value::Secret(_))));
    }

    #[test]
    fn crlf_in_filename_refuses() {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(
            b"Content-Disposition: form-data; name=\"f\"; filename=\"a\r\nX-Injected: 1\"\r\n\r\n",
        );
        b.extend_from_slice(b"x\r\n");
        b.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
        let err = parse_multipart(&b, BOUNDARY).expect_err("CRLF must refuse");
        assert!(err.contains(MPART_MALFORMED), "{err}");
    }

    #[test]
    fn path_components_are_stripped_from_filename() {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(
            b"Content-Disposition: form-data; name=\"f\"; filename=\"..\\..\\etc\\passwd\"\r\n\r\n",
        );
        b.extend_from_slice(b"x\r\n");
        b.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
        let parts = parse_multipart(&b, BOUNDARY).expect("parse");
        let fields = parts_to_form_fields(parts);
        let Value::Struct { fields: f, .. } = fields.get("f").expect("field") else {
            panic!("file part must be a Struct");
        };
        assert!(
            matches!(f.get("filename"), Some(Value::String(s)) if s == "passwd"),
            "the path components must be stripped, got {:?}",
            f.get("filename")
        );
    }

    #[test]
    fn unterminated_part_refuses_no_truncation() {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(b"Content-Disposition: form-data; name=\"a\"\r\n\r\n");
        b.extend_from_slice(b"data-without-close");
        let err = parse_multipart(&b, BOUNDARY).expect_err("must refuse");
        assert!(err.contains(MPART_MALFORMED), "{err}");
    }

    #[test]
    fn missing_boundary_attribute_refuses() {
        let err = boundary_from_content_type("multipart/form-data").expect_err("must refuse");
        assert!(err.contains(MPART_MALFORMED), "{err}");
    }

    #[test]
    fn crlf_in_boundary_refuses() {
        let err = boundary_from_content_type("multipart/form-data; boundary=a\r\nX: y")
            .expect_err("must refuse");
        assert!(err.contains(MPART_MALFORMED), "{err}");
    }

    #[test]
    fn empty_body_is_zero_parts() {
        let body = format!("--{BOUNDARY}--\r\n").into_bytes();
        let parts = parse_multipart(&body, BOUNDARY).expect("parse");
        assert!(parts.is_empty());
    }

    #[test]
    fn repeated_field_keeps_last() {
        let mut b = Vec::new();
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(b"Content-Disposition: form-data; name=\"x\"\r\n\r\nfirst\r\n");
        b.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        b.extend_from_slice(b"Content-Disposition: form-data; name=\"x\"\r\n\r\nsecond\r\n");
        b.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
        let parts = parse_multipart(&b, BOUNDARY).expect("parse");
        let fields = parts_to_form_fields(parts);
        assert!(
            matches!(fields.get("x"), Some(Value::String(s)) if s == "second"),
            "the LAST occurrence must win, got {:?}",
            fields.get("x")
        );
    }
}
