//! The attest bundle — the signed, timestamped, declared artifact over the
//! №868 evidence package (naryad №1143, issue #2407, волна W-C — C1c).
//!
//! The layers (the dedup guard of ADR-0206 §5):
//! - THIS module is the compliance bundle layer — the names do not
//!   intersect the narrow RSI `AttestCmd`-verify lane (№989 / ADR-0200
//!   W4); the kernel of ADR-0206 (`compliance.rs` / `compliance_pack.rs`)
//!   is CONSUMED, never rewritten;
//! - the release contour is not duplicated: `release.yml` (Sigstore /
//!   SLSA / SBOM) is the release lane, the bundle is the per-artifact
//!   offline supplier/auditor mechanics;
//! - the kernel stays pure — THIS module is pure too (no IO, no clock,
//!   no network); the CLI layer (`cmd_attest_bundle` in the bin) carries
//!   the file/env/TSA-HTTP surfaces.
//!
//! The form (the spec docs/spec/compliance-evidence.md §The bundle +
//! §The determinism contract):
//! - the SIGNED PAYLOAD = the RFC 8785 canonical JSON of
//!   `{bundle_version, kind, package{format,package_digest,rows_total,
//!   rows_live,text}, declaration{format,digest}}`;
//! - `bundle_digest` = SHA-256 over the canonical payload bytes;
//! - the SIGNATURE = ed25519 over exactly those canonical bytes (the
//!   seed from METALOGOS_ATTEST_KEY at build time; a third party
//!   verifies with the public key — `--key` overrides the embedded one);
//! - the TIMESTAMP = the RFC 3161 token from the configured TSA, or the
//!   honest `unsigned` marking (the kernel carries no network — the TSA
//!   request is the CLI's act; no TSA configured = the loud unsigned
//!   marking, never a silent omission);
//! - the DECLARATION = the deterministic `declaration.md` (its SHA-256
//!   pins the payload; the file rides beside the bundle).
//!
//! The double-run byte-identity is the acceptance gate (the №868 form):
//! the same inputs produce the same bundle bytes (tests/attest_bundle.rs
//! pins it in the unsigned mode).

pub mod jcs;
pub mod policy_packs;
pub mod timestamp;

use crate::compliance_pack;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

pub const BUNDLE_VERSION: &str = "v1";
pub const BUNDLE_KIND: &str = "metalogos-attest-bundle";
pub const DECLARATION_FORMAT: &str = "metalogos-declaration-v1";
pub const SIGNATURE_ALGORITHM: &str = "ed25519";

/// The bundle refusal set — loud, named, fail-closed.
#[derive(Debug)]
pub enum BundleError {
    /// The package text is not a v1 package / carries no rows.
    PackageFormat(String),
    /// The embedded package text no longer matches its stamped digest.
    PackageDigestMismatch { expected: String, stated: String },
    /// A row's pinned digest no longer matches its own fields (the
    /// package was edited after compilation).
    RowIntegrity(String),
    /// The bundle's `bundle_digest` does not match the recomputed
    /// canonical payload digest.
    BundleDigestMismatch { expected: String, stated: String },
    /// The ed25519 signature does not verify over the canonical payload.
    Signature,
    /// A key (the build seed or the verify public key) is malformed.
    KeyFormat(String),
    /// The timestamp block is malformed / the token is missing.
    Timestamp(String),
    /// The freshness refusal: no live row covers the verification moment.
    Freshness {
        live: usize,
        covered: usize,
        at: u64,
    },
    /// The bundle document does not carry the required shape.
    Malformed(String),
    /// The canonicalization refused (the jcs boundary).
    Jcs(jcs::JcsError),
}

impl std::fmt::Display for BundleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BundleError::PackageFormat(m) => {
                write!(f, "attest bundle: the package refused — {m}")
            }
            BundleError::PackageDigestMismatch { expected, stated } => write!(
                f,
                "attest bundle: the package digest mismatch — the embedded text hashes {expected}, the header states {stated} (the package was edited after compilation)"
            ),
            BundleError::RowIntegrity(m) => write!(f, "attest bundle: {m}"),
            BundleError::BundleDigestMismatch { expected, stated } => write!(
                f,
                "attest bundle: the bundle digest mismatch — the payload canonicalizes to {expected}, the document states {stated}"
            ),
            BundleError::Signature => write!(
                f,
                "attest bundle: the ed25519 signature does NOT verify over the canonical payload (the wrong key or the payload was altered after signing)"
            ),
            BundleError::KeyFormat(m) => write!(f, "attest bundle: {m}"),
            BundleError::Timestamp(m) => write!(f, "attest bundle: the timestamp — {m}"),
            BundleError::Freshness { live, covered, at } => write!(
                f,
                "attest bundle: expired freshness — {live} live row(s) and {covered} cover the verification moment {at}; the bundle does not vouch for NOW"
            ),
            BundleError::Malformed(m) => write!(f, "attest bundle: {m}"),
            BundleError::Jcs(e) => write!(f, "attest bundle: {}", e),
        }
    }
}

impl std::error::Error for BundleError {}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    hex::encode(digest)
}

/// The deterministic declaration.md (the spec's §The bundle artifact):
/// the honest claim page whose SHA-256 pins the signed payload. The
/// ADR-0206 §5 honest limits ride VERBATIM (the same block ADR-0242 §4
/// carries). NOTE: the declaration carries NO bundle digest — the digest
/// is computed over the payload that already pins THIS declaration's own
/// digest (the cycle cannot exist).
pub fn declaration_for(package_digest: &str, rows_total: usize, rows_live: usize) -> String {
    format!(
        r#"# METALOGOS compliance declaration

**Package:** the METALOGOS compliance package v1 (the evidence compiler of ADR-0206 §2.4, №868)
**Package digest (SHA-256):** `{package_digest}`
**Rows:** {rows_total} total, {rows_live} live at compile time
**Mapping registry:** `policy/mapping/registry.yaml` — the №1141 rule → norm claims (the engineering correspondence, ADR-0242)
**Signature:** ed25519 over the RFC 8785 canonical form of the bundle payload (naryad №1143)

## What this declaration claims

This declaration accompanies the signed attest bundle over the compiled
compliance evidence package. It claims the ENGINEERING facts the package
carries — the digest-pinned attestations of the named evidence artifacts,
each re-runnable by a third party through its named verifier — and
NOTHING beyond them.

## Honest limits (ADR-0206 §5 — carried VERBATIM)

- **Not a legal opinion and not a certification.** The map compiles
  verifiable evidence about a toolchain; it makes no legal-effect
  claim of any kind (the R38 (6) discipline). The 8H-1 legal-claim
  layer is a later subphase.
- **Not tamper-PROOF.** The digests make mismatches LOUD (the
  ADR-0167 boundary verbatim: tamper-EVIDENT, not tamper-PROOF). An
  attacker who controls both the artifact and the map can re-digest;
  the counter-signature and the external anchoring are future
  subphases, not this one.
- **Not a signature under a document.** The evidence digest binds the
  artifact bytes — nothing more. No cryptographic signature
  semantics, no counterparty, no document-binding claim.
- **Not IO, not network, not UI.** The value layer is pure (the
  portable-kernel boundary of §3); the package leaves the process as
  a plain file/string the caller owns.
- **Not a new refusal surface.** The map aggregates; it never gates a
  builtin, never widens a sink, never adds a DenyEvent class (№385 —
  the 14-word vocabulary is frozen).
- **Not the C4 attestation.** `src/nn/attest.rs` (the Reflex
  distillation certificates, №825) stays the model-provenance domain;
  this record's `Attestation`/`AttestationMap` live in the compliance
  kernel module and NEVER rename, move or wrap the C4 surface (the
  №832 freeze). The two domains share a root word, not a contract.
- **Publication and distribution are the owner's acts.** The npm/crate
  publication of the package format and any market claim are outside
  the wave's naryads (§16.0-7, the ADR-0201 §5 boundary).

## The boundary

The mapping rows are ENGINEERING claims to external norms' themes — not a
legal opinion, not a certification (ADR-0242 §3; the §5 block above). The
freshness verdict is the CONSUMER's comparison of each row's window
against their own verification date (the package carries no wall clock —
ADR-0206 §3). The RFC 3161 timestamp token rides the bundle verbatim; its
certificate-chain validation is the auditor's offline act, not a claim of
this declaration.
"#
    )
}

/// The validated package facts + the canonical payload — the sign-ready
/// state. The package integrity is checked BEFORE anything is signed
/// (the fail-closed posture: a broken package never reaches the signer).
pub struct PayloadParts {
    pub payload: Value,
    pub canonical: String,
    pub bundle_digest: String,
    pub package_digest: String,
    pub rows_total: usize,
    pub rows_live: usize,
}

/// Build and canonicalize the signed payload over a compiled v1 package.
/// Refuses a package whose digest does not match its header or whose row
/// digests no longer re-derive (the tamper traps of the pack).
pub fn bundle_payload(
    package_text: &str,
    declaration_text: &str,
) -> Result<PayloadParts, BundleError> {
    bundle_payload_with_policy_packs(package_text, declaration_text, &[])
}

/// The payload build with the №1161 ADDITIVE `policy_packs` section
/// (ADR-0245 §2.3): an EMPTY entry list leaves the payload bytes exactly
/// as before (the W-C byte-identity contract — the §868 guard stays
/// green); a non-empty list adds ONE deterministic section (the pack
/// digest + the per-view digests per source, `policy_packs::build_entries`).
/// The section rides the SIGNED payload: a tampered section breaks the
/// digest before the signature is consulted.
pub fn bundle_payload_with_policy_packs(
    package_text: &str,
    declaration_text: &str,
    policy_packs: &[policy_packs::PolicyPackEntry],
) -> Result<PayloadParts, BundleError> {
    let package_digest =
        compliance_pack::package_digest_of(package_text).map_err(BundleError::PackageFormat)?;
    compliance_pack::verify_row_digests(package_text).map_err(BundleError::RowIntegrity)?;
    let rows_total = compliance_pack::count_raw_rows(package_text);
    let rows_live = compliance_pack::count_live_rows(package_text);

    // The header digest is the compiler's stamp — the consumer's re-hash
    // (package_digest_of) recomputes from the row block; the equality
    // with the STATED header value is the tamper check.
    let stated = package_text
        .lines()
        .find_map(|l| l.strip_prefix("# package_digest: "))
        .ok_or_else(|| {
            BundleError::PackageFormat(
                "the package carries no `# package_digest:` header".to_string(),
            )
        })?
        .trim()
        .to_string();
    if stated != package_digest {
        return Err(BundleError::PackageDigestMismatch {
            expected: package_digest,
            stated,
        });
    }

    let declaration_digest = sha256_hex(declaration_text.as_bytes());
    let mut payload = json!({
        "bundle_version": BUNDLE_VERSION,
        "kind": BUNDLE_KIND,
        "package": {
            "format": compliance_pack::PACKAGE_VERSION,
            "package_digest": package_digest,
            "rows_total": rows_total,
            "rows_live": rows_live,
            "text": package_text,
        },
        "declaration": {
            "format": DECLARATION_FORMAT,
            "digest": declaration_digest,
        },
    });
    if !policy_packs.is_empty() {
        let obj = match payload.as_object_mut() {
            Some(o) => o,
            None => {
                return Err(BundleError::Malformed(
                    "the payload is not a JSON object — the section cannot ride it".to_string(),
                ))
            }
        };
        obj.insert(
            "policy_packs".to_string(),
            policy_packs::section_value(policy_packs),
        );
    }
    let canonical = jcs::canonicalize(&payload).map_err(BundleError::Jcs)?;
    let bundle_digest = sha256_hex(canonical.as_bytes());
    Ok(PayloadParts {
        payload,
        canonical,
        bundle_digest,
        package_digest,
        rows_total,
        rows_live,
    })
}

/// Sign the canonical payload bytes with the ed25519 key. Returns the
/// (public key, signature) pair as lowercase hex.
pub fn sign_canonical(canonical: &str, signing_key: &SigningKey) -> (String, String) {
    let signature = signing_key.sign(canonical.as_bytes());
    let verifying = signing_key.verifying_key();
    (
        hex::encode(verifying.as_bytes()),
        hex::encode(signature.to_bytes()),
    )
}

/// The seed-entry form for the CLI layer: the 32-byte seed in, the
/// (public key, signature) hex pair out — the ed25519 types stay inside
/// the kernel (the bin never imports the crypto crate).
pub fn sign_canonical_with_seed(canonical: &str, seed: &[u8; 32]) -> (String, String) {
    let signing_key = SigningKey::from_bytes(seed);
    sign_canonical(canonical, &signing_key)
}

/// Assemble the bundle document: the payload fields, the signature block,
/// the timestamp block and the bundle digest. The digest is RECOMPUTED
/// here (the caller never supplies it — the fail-closed determinism).
pub fn assemble_bundle(
    payload: &Value,
    public_key_hex: &str,
    signature_hex: &str,
    timestamp_block: &Value,
) -> Result<String, BundleError> {
    let canonical = jcs::canonicalize(payload).map_err(BundleError::Jcs)?;
    let bundle_digest = sha256_hex(canonical.as_bytes());
    let mut doc = payload.clone();
    let Some(map) = doc.as_object_mut() else {
        return Err(BundleError::Malformed(
            "the payload is not a JSON object".to_string(),
        ));
    };
    map.insert(
        "signature".to_string(),
        json!({
            "algorithm": SIGNATURE_ALGORITHM,
            "public_key": public_key_hex,
            "signature": signature_hex,
        }),
    );
    map.insert("timestamp".to_string(), timestamp_block.clone());
    map.insert("bundle_digest".to_string(), json!(bundle_digest));
    serde_json::to_string_pretty(&doc)
        .map_err(|e| BundleError::Malformed(format!("the bundle did not serialize: {e}")))
}

/// The verify verdict — the facts a third party can re-run.
#[derive(Debug)]
pub struct BundleVerdict {
    pub bundle_digest: String,
    pub package_digest: String,
    pub rows_total: usize,
    pub rows_live: usize,
    pub rows_covered_at: usize,
    pub timestamp_mode: String,
    pub verified_with: String,
    pub declaration_checked: bool,
}

/// Verify a bundle the way a third party does (RFC 8785 §5 — the sanity
/// chain): (1) parse; (2) rebuild the payload from the document's own
/// fields, canonicalize, compare with the stated `bundle_digest`; (3)
/// verify the ed25519 signature over the canonical bytes (the given
/// third-party key, or the embedded one); (4) the package integrity (the
/// digest re-hash + the row-digest re-derivation); (5) the freshness —
/// the live rows' windows judged against `at`; a package with rows and
/// ZERO live coverage refuses (the expired-freshness form). The
/// declaration digest is checked when its text is supplied.
pub fn verify_bundle(
    document_text: &str,
    key_hex: Option<&str>,
    declaration_text: Option<&str>,
    at: u64,
) -> Result<BundleVerdict, BundleError> {
    let doc: Value = serde_json::from_str(document_text)
        .map_err(|e| BundleError::Malformed(format!("the bundle JSON did not parse: {e}")))?;
    if doc["kind"].as_str() != Some(BUNDLE_KIND) {
        return Err(BundleError::Malformed(format!(
            "the bundle kind is {:?}, expected {BUNDLE_KIND:?}",
            doc["kind"].as_str().unwrap_or("(missing)")
        )));
    }
    if doc["bundle_version"].as_str() != Some(BUNDLE_VERSION) {
        return Err(BundleError::Malformed(format!(
            "the bundle version is {:?}, expected {BUNDLE_VERSION:?}",
            doc["bundle_version"].as_str().unwrap_or("(missing)")
        )));
    }
    // (2) the payload rebuild — ONLY the signed fields, verbatim from
    // the document; anything edited breaks the digest before the
    // signature is even consulted. №1161: the ADDITIVE `policy_packs`
    // section rides the signed payload too — present in the document,
    // rebuilt verbatim here; absent → the legacy four-field rebuild (the
    // W-C byte-identity contract of the old bundles is untouched).
    let package = doc
        .get("package")
        .ok_or_else(|| BundleError::Malformed("the bundle carries no package block".to_string()))?;
    let declaration = doc.get("declaration").ok_or_else(|| {
        BundleError::Malformed("the bundle carries no declaration block".to_string())
    })?;
    let mut payload = json!({
        "bundle_version": doc["bundle_version"],
        "kind": doc["kind"],
        "package": package,
        "declaration": declaration,
    });
    if let Some(section) = doc.get("policy_packs") {
        payload
            .as_object_mut()
            .ok_or_else(|| {
                BundleError::Malformed("the rebuilt payload is not a JSON object".to_string())
            })?
            .insert("policy_packs".to_string(), section.clone());
    }
    let canonical = jcs::canonicalize(&payload).map_err(BundleError::Jcs)?;
    let bundle_digest = sha256_hex(canonical.as_bytes());
    let stated_digest = doc["bundle_digest"]
        .as_str()
        .ok_or_else(|| BundleError::Malformed("the bundle carries no bundle_digest".to_string()))?;
    if bundle_digest != stated_digest {
        return Err(BundleError::BundleDigestMismatch {
            expected: bundle_digest,
            stated: stated_digest.to_string(),
        });
    }

    // (3) the signature — the third party's key when given, else the
    // embedded one (the key the signer published inside the bundle).
    let signature_block = doc.get("signature").ok_or_else(|| {
        BundleError::Malformed("the bundle carries no signature block".to_string())
    })?;
    if signature_block["algorithm"].as_str() != Some(SIGNATURE_ALGORITHM) {
        return Err(BundleError::Malformed(
            "the signature algorithm is not ed25519".to_string(),
        ));
    }
    let embedded = signature_block["public_key"].as_str().ok_or_else(|| {
        BundleError::Malformed("the signature block carries no public_key".to_string())
    })?;
    let used_key = key_hex.unwrap_or(embedded);
    let key_bytes: [u8; 32] = decode_key(used_key)?;
    let verifying_key = VerifyingKey::from_bytes(&key_bytes)
        .map_err(|e| BundleError::KeyFormat(format!("the verifying key refuses: {e}")))?;
    let signature_hex = signature_block["signature"].as_str().ok_or_else(|| {
        BundleError::Malformed("the signature block carries no signature".to_string())
    })?;
    let signature_bytes: [u8; 64] = decode_signature(signature_hex)?;
    let signature = Signature::from_bytes(&signature_bytes);
    verifying_key
        .verify(canonical.as_bytes(), &signature)
        .map_err(|_| BundleError::Signature)?;

    // (4) the package integrity — the embedded text re-hashes and every
    // row re-derives.
    let package_text = package["text"]
        .as_str()
        .ok_or_else(|| BundleError::Malformed("the package block carries no text".to_string()))?;
    let package_digest =
        compliance_pack::package_digest_of(package_text).map_err(BundleError::PackageFormat)?;
    let stated_package_digest = package["package_digest"].as_str().ok_or_else(|| {
        BundleError::Malformed("the package block carries no package_digest".to_string())
    })?;
    if package_digest != stated_package_digest {
        return Err(BundleError::PackageDigestMismatch {
            expected: package_digest,
            stated: stated_package_digest.to_string(),
        });
    }
    compliance_pack::verify_row_digests(package_text).map_err(BundleError::RowIntegrity)?;
    let rows_total = compliance_pack::count_raw_rows(package_text);
    let rows_live = compliance_pack::count_live_rows(package_text);

    // (5) the freshness — the live rows' windows against `at`.
    let mut covered = 0usize;
    for line in package_text.lines() {
        if !line.starts_with("row ") {
            continue;
        }
        let parts: Vec<&str> = line.split(' ').collect();
        if parts.len() < 3 || parts[2] != "live" {
            continue;
        }
        let att = compliance_pack::parse_row_line(line).map_err(BundleError::RowIntegrity)?;
        if att.issued_at <= at && at < att.expires_at {
            covered += 1;
        }
    }
    if rows_total > 0 && covered == 0 {
        return Err(BundleError::Freshness {
            live: rows_live,
            covered,
            at,
        });
    }

    // The declaration digest — checked when the text is supplied.
    let mut declaration_checked = false;
    if let Some(text) = declaration_text {
        let stated_declaration = declaration["digest"].as_str().ok_or_else(|| {
            BundleError::Malformed("the declaration block carries no digest".to_string())
        })?;
        if sha256_hex(text.as_bytes()) != stated_declaration {
            return Err(BundleError::Malformed(
                "the declaration digest does not match the supplied declaration.md".to_string(),
            ));
        }
        declaration_checked = true;
    }

    // The timestamp block — the mode recorded; the rfc3161 form demands a
    // token (the parse-time guarantee of the CLI layer).
    let timestamp_block = doc.get("timestamp").ok_or_else(|| {
        BundleError::Malformed("the bundle carries no timestamp block".to_string())
    })?;
    let timestamp_mode = timestamp_block["mode"]
        .as_str()
        .ok_or_else(|| BundleError::Malformed("the timestamp block carries no mode".to_string()))?;
    if timestamp_mode == "rfc3161" && timestamp_block["token"].as_str().is_none() {
        return Err(BundleError::Timestamp(
            "the rfc3161 block carries no token".to_string(),
        ));
    }

    Ok(BundleVerdict {
        bundle_digest,
        package_digest,
        rows_total,
        rows_live,
        rows_covered_at: covered,
        timestamp_mode: timestamp_mode.to_string(),
        verified_with: used_key.to_string(),
        declaration_checked,
    })
}

fn decode_key(hex_str: &str) -> Result<[u8; 32], BundleError> {
    let raw = hex::decode(hex_str.trim())
        .map_err(|e| BundleError::KeyFormat(format!("the ed25519 key is not hex: {e}")))?;
    let got = raw.len();
    raw.try_into().map_err(|_| {
        BundleError::KeyFormat(format!(
            "the ed25519 key must carry exactly 32 bytes (64 hex chars), got {got}"
        ))
    })
}

fn decode_signature(hex_str: &str) -> Result<[u8; 64], BundleError> {
    let raw = hex::decode(hex_str.trim())
        .map_err(|e| BundleError::KeyFormat(format!("the signature is not hex: {e}")))?;
    let got = raw.len();
    raw.try_into().map_err(|_| {
        BundleError::KeyFormat(format!(
            "the ed25519 signature must carry exactly 64 bytes (128 hex chars), got {got}"
        ))
    })
}
