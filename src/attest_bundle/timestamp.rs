//! The RFC 3161 timestamp mechanics — the pure byte layer (naryad №1143).
//!
//! This module carries NO network: the kernel stays pure (ADR-0206 §3 —
//! no IO, no clock, no network). The HTTP POST to the TSA rides the CLI
//! layer (`cmd_attest_bundle`, the metalogos-server bin — reqwest with
//! the blocking + rustls-tls features is already in the tree). The
//! builder and the response parser here are pure bytes-in/bytes-out and
//! fully unit-testable.
//!
//! The honest scope of the timestamp: the bundle carries the TSA's token
//! VERBATIM (the base64 TimeStampToken); the cryptographic validation of
//! the token against the TSA's certificate chain is the AUDITOR's act (a
//! third-party offline check), never this module's — a bundle-level
//! «the token parses and its status says GRANTED» is recorded, nothing
//! more (the claim discipline of ADR-0206 §5: the machine vouches only
//! for what it verified).

/// The SHA-256 algorithm OID: 2.16.840.1.101.3.4.2.1.
const OID_SHA256: &[u8] = &[0x60, 0x86, 0x48, 0x01, 0x65, 0x03, 0x04, 0x02, 0x01];

/// The DER TimeStampReq over a SHA-256 imprint:
/// SEQUENCE { INTEGER 1, SEQUENCE { SEQUENCE { OID sha256, OCTET STRING
/// (the 32-byte hash) }, BOOLEAN TRUE (certReq — the TSA cert rides the
/// token) } }.
pub fn build_timestamp_request(sha256: &[u8; 32]) -> Vec<u8> {
    let mut hashed_message = vec![0x04, 0x20];
    hashed_message.extend_from_slice(sha256);
    let mut imprint = vec![0x30, hashed_message.len() as u8 + 11];
    imprint.extend_from_slice(&[0x06, OID_SHA256.len() as u8]);
    imprint.extend_from_slice(OID_SHA256);
    imprint.extend_from_slice(&hashed_message);
    let mut body = vec![0x02, 0x01, 0x01]; // version INTEGER 1
    body.extend_from_slice(&imprint);
    body.extend_from_slice(&[0x01, 0x01, 0xFF]); // certReq BOOLEAN TRUE
    let mut req = vec![0x30, body.len() as u8];
    req.extend_from_slice(&body);
    req
}

/// Parse the TimeStampResp: SEQUENCE { PKIStatusInfo { INTEGER status, …
/// }, [0] EXPLICIT TimeStampToken }. Returns the token bytes when the
/// status is GRANTED (0) or GRANTED_WITH_MODS (1); any other status (or a
/// malformed shape) refuses loudly. The token rides the bundle verbatim —
/// its certificate-chain validation is the auditor's act, not ours.
pub fn parse_timestamp_response(resp: &[u8]) -> Result<Vec<u8>, String> {
    let (status_info, _) = read_sequence(resp, "TimeStampResp")?;
    // The PKIStatusInfo is itself a SEQUENCE wrapping the status INTEGER.
    let (pki_seq, remainder) = read_tlv(status_info.1, "PKIStatusInfo")?;
    if pki_seq.0 != 0x30 {
        return Err(format!(
            "rfc3161: the PKIStatusInfo is not a SEQUENCE (tag {:#x})",
            pki_seq.0
        ));
    }
    let (status_val, _) = read_tlv(pki_seq.1, "the status INTEGER")?;
    if status_val.0 != 0x02 {
        return Err(format!(
            "rfc3161: the PKIStatusInfo does not open with an INTEGER (tag {:#x})",
            status_val.0
        ));
    }
    let status = parse_small_integer(status_val.1)?;
    if status != 0 && status != 1 {
        return Err(format!(
            "rfc3161: the TSA refused the request (PKIStatus {status} — not GRANTED)"
        ));
    }
    // The [0] EXPLICIT TimeStampToken — the context tag wraps the token's
    // own content bytes.
    let (token_wrap, _) = read_tlv(remainder, "TimeStampResp[1]")?;
    if token_wrap.0 != 0xA0 {
        return Err(format!(
            "rfc3161: the TimeStampToken container is missing (tag {:#x}) — the response carries no token",
            token_wrap.0
        ));
    }
    let (token, _) = read_tlv(token_wrap.1, "TimeStampToken")?;
    if token.0 != 0x30 {
        return Err("rfc3161: the TimeStampToken is not a SEQUENCE".to_string());
    }
    Ok(token.1.to_vec())
}

type Tlv<'a> = (u8, &'a [u8]);

fn read_tlv<'a>(bytes: &'a [u8], what: &str) -> Result<(Tlv<'a>, &'a [u8]), String> {
    if bytes.len() < 2 {
        return Err(format!("rfc3161: {what} is truncated (no TLV header)"));
    }
    let tag = bytes[0];
    let (len, header) = decode_length(&bytes[1..], what)?;
    // The content starts AFTER the tag byte AND the length header — the
    // header is relative to bytes[1..] (the off-by-one the first local
    // run caught: the content slice must skip the tag too).
    let content_start = 1 + header;
    let total = content_start + len;
    if bytes.len() < total {
        return Err(format!(
            "rfc3161: {what} is truncated (declared {total}, have {})",
            bytes.len()
        ));
    }
    Ok(((tag, &bytes[content_start..total]), &bytes[total..]))
}

fn read_sequence<'a>(bytes: &'a [u8], what: &str) -> Result<(Tlv<'a>, &'a [u8]), String> {
    let (tlv, rest) = read_tlv(bytes, what)?;
    if tlv.0 != 0x30 {
        return Err(format!(
            "rfc3161: {what} is not a SEQUENCE (tag {:#x})",
            tlv.0
        ));
    }
    Ok((tlv, rest))
}

fn decode_length(bytes: &[u8], what: &str) -> Result<(usize, usize), String> {
    let first = bytes[0];
    if first < 0x80 {
        Ok((first as usize, 1))
    } else {
        let count = (first & 0x7F) as usize;
        if count == 0 || count > 4 || bytes.len() < 1 + count {
            return Err(format!("rfc3161: {what} carries an unsupported DER length"));
        }
        let mut len = 0usize;
        for b in &bytes[1..1 + count] {
            len = (len << 8) | *b as usize;
        }
        Ok((len, 1 + count))
    }
}

fn parse_small_integer(content: &[u8]) -> Result<i64, String> {
    if content.is_empty() || content.len() > 4 {
        return Err("rfc3161: the PKIStatus INTEGER is malformed".to_string());
    }
    let mut v: i64 = if content[0] & 0x80 != 0 { -1 } else { 0 };
    for b in content {
        v = (v << 8) | *b as i64;
    }
    Ok(v)
}

/// The token's base64 form (the bundle carries the token verbatim in the
/// standard RFC 4648 encoding — the base64 crate stays a kernel dep, the
/// bin never touches it).
pub fn token_to_base64(token: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(token)
}
