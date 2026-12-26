// ── Naryad №873 (wave 77 — W-F, P1, [core][provenance]): ProvenanceManifest
//
// ADR-0207 §2: provenance is a typed fact about an I/O boundary
// crossing — the origin digest (the SHA-256 of the value bytes that
// crossed, the G5 digest-pinning form of №828), the channel (file /
// network / respond / print), the direction (ingress / egress), the
// revision (a monotone per-process record sequence — later records of
// the same bytes are revisions, never replacements) and the fact of
// record (the record digest that pins the row itself).
//
// The map is APPEND-ONLY (ADR-0207 §2.3): a crossing adds a row,
// nothing edits or deletes a row (the loud-bookkeeping posture of
// №335, the attestation-map form of ADR-0206 §2.2). Two records of
// the same bytes never contradict — they are two attestations of the
// same origin digest (the media-consistency guard: the C2PA contour
// of №337 hashes the same bytes with the same SHA-256; the guard test
// pins the agreement).
//
// THE DEDUP GUARD (the R55 fact-check, ADR-0207 §5): this module is
// the SHARED I/O layer (8C/C3). The word *provenance* is alive in
// OTHER domains — `src/vision/provenance.rs` (the vision/C2PA origin
// hashes, ADR-0152/ADR-0166) and `media_manifest` (the №337 sidecar
// surface, src/media_ops.rs) — this module builds OVER the shared
// boundary and never renames, moves, wraps or re-exports those
// surfaces; the name-separation test in
// tests/naryad_873_provenance_kernel.rs pins the boundary mechanically.
// The `Attestation` contour of ADR-0206 (src/compliance.rs) is a THIRD
// domain (the compliance evidence map) — the two share the
// digest-pinning pattern, not the contract.
//
// Purity (the portable-kernel boundary of ADR-0207 §3 — the
// ADR-0204/ADR-0205/ADR-0206 form): the carrier layer below the seam
// is pure — no clock, no network, no filesystem, no Ledger; the host
// passes the moment and the bytes in. Hashing is the only computation
// and it is deterministic.
//
// The refusal vocabulary does not grow (№385/ADR-0207 §3): the
// «provenance missing» refusal is NOT a new deny word — it rides the
// EXISTING `SINK_CLEARANCE` class (the generic sink-clearance word)
// with the typed detail in the refusal text (№874 composes the gate);
// the construction refusals (an unregistered carrier, a malformed
// digest) are constructor errors (`Result::Err`), not DenyEvent
// vocabulary.
//
// Migration 1:1 (the №844/№860/№867 pattern): this module only ADDS
// the carrier and the boundary record — no existing constructor,
// builtin signature, Ledger record or golden file changes shape (the
// ledger-golden and conformance suites stay green with ZERO golden
// edits; the happy path adds NO Ledger records).

use sha2::{Digest, Sha256};

/// The Struct type_name reserved for the future language-visible view
/// of the manifest (the №844 `Capability` pattern). The pure Rust
/// carrier is the SSOT; any wiring that surfaces it to programs is a
/// future explicit registry transaction — NOT this naryad (no new
/// builtin surfaces).
pub const PROVENANCE_TYPE: &str = "ProvenanceManifest";

/// The channels of the shared I/O layer (ADR-0207 §2.1). CLOSED — a
/// new channel lands as an explicit ADR/registry transaction, never
/// by a silent string.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Channel {
    /// The filesystem boundary (read_file / write_file and their
    /// shared-path twins — the fs_gate facade).
    File,
    /// The outbound network boundary (http_get / http_post — the
    /// SSRF-guarded client surface).
    Network,
    /// The HTTP-response boundary (respond — the value the server
    /// materializes).
    Respond,
    /// The stdout boundary (print — the human-observable channel).
    Print,
}

impl Channel {
    pub fn as_str(self) -> &'static str {
        match self {
            Channel::File => "file",
            Channel::Network => "network",
            Channel::Respond => "respond",
            Channel::Print => "print",
        }
    }
}

/// The crossing direction (ADR-0207 §2.1): a value entering the
/// program (ingress) or leaving it (egress).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Direction {
    Ingress,
    Egress,
}

impl Direction {
    pub fn as_str(self) -> &'static str {
        match self {
            Direction::Ingress => "ingress",
            Direction::Egress => "egress",
        }
    }
}

/// The typed provenance manifest (ADR-0207 §2.1): a pure value pinning
/// one boundary crossing. The row is content-addressed (the origin
/// digest) and self-pinned (the record digest — the G5 form: a record
/// without a digest is not a row of the map).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProvenanceManifest {
    /// The carrier that performed the crossing (a
    /// `PROVENANCE_CARRIERS` name — the registry is the closed
    /// vocabulary of the shared layer).
    pub carrier: String,
    /// The channel of the crossing.
    pub channel: Channel,
    /// The crossing direction.
    pub direction: Direction,
    /// SHA-256, lowercase hex, of the value bytes that crossed.
    pub origin_digest: String,
    /// The monotone per-process record sequence (revisions never
    /// replace — they append).
    pub revision: u64,
    /// Unix epoch seconds when the crossing was recorded (the G5
    /// «дата сверки» — the verification date the use-site check
    /// compares against, ADR-0207 §2.4).
    pub recorded_at: u64,
    /// The row digest (the G5 form of №828): SHA-256 over the
    /// canonical serialization of every field above. The fact of
    /// record — a row without it is not a row of the map.
    pub record_digest: String,
}

/// The canonical origin digest: SHA-256 over the exact bytes that
/// crossed, hex-encoded. The SAME hash form the media contour uses
/// for `bytes_sha256` (src/media/mod.rs — the №337 insert-time fact;
/// the consistency guard pins the agreement) and the passports/ledger
/// use for their pins: one SHA-256 vocabulary across the domains, no
/// re-derivation.
pub fn origin_digest(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

fn is_sha256_hex(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// The canonical row serialization (the determinism contract of
/// ADR-0207 §3 — the fixed field order, the `\x1f` separator, the
/// house form of approval.rs/compliance.rs). Pure and deterministic:
/// the same fields always produce the same bytes.
pub fn canonical_row(m: &ProvenanceManifest) -> String {
    [
        "v1",
        &m.carrier,
        m.channel.as_str(),
        m.direction.as_str(),
        &m.origin_digest,
        &m.revision.to_string(),
        &m.recorded_at.to_string(),
    ]
    .join("\u{1f}")
}

/// The record digest: SHA-256 over `canonical_row`, hex-encoded (the
/// G5 form of №828 — the fact of record).
pub fn record_digest_of(m: &ProvenanceManifest) -> String {
    let digest = Sha256::digest(canonical_row(m).as_bytes());
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

impl ProvenanceManifest {
    /// Build a manifest row with the full negative controls (the №860
    /// form — the refusals are part of the contract): (1) the carrier
    /// must be a REGISTERED shared-layer carrier (the registry is the
    /// closed vocabulary — an unregistered name is not a crossing,
    /// it is a forgery); (2) the origin digest must be a well-formed
    /// lowercase SHA-256 hex; (3) the row digest pins the row.
    pub fn build(
        carrier: &str,
        origin_digest_hex: &str,
        revision: u64,
        recorded_at: u64,
    ) -> Result<Self, String> {
        let spec = carrier_spec(carrier).ok_or_else(|| {
            format!(
                "provenance record: '{carrier}' is not a registered I/O carrier — \
                 the registry is the closed vocabulary (ADR-0207 §4, №873)"
            )
        })?;
        if !is_sha256_hex(origin_digest_hex) {
            return Err(format!(
                "provenance record: the origin digest must be a lowercase SHA-256 hex (64 chars), got {:?}",
                origin_digest_hex
            ));
        }
        let mut m = Self {
            carrier: carrier.to_string(),
            channel: spec.channel,
            direction: spec.direction,
            origin_digest: origin_digest_hex.to_string(),
            revision,
            recorded_at,
            record_digest: String::new(),
        };
        m.record_digest = record_digest_of(&m);
        Ok(m)
    }

    /// The freshness/use rule (ADR-0207 §2.4, the G5 digest-pinning
    /// form of №828): the observed bytes re-hash to the pinned origin
    /// digest, or the record does not vouch for them. A substituted
    /// digest — the bytes changed between the crossing and the use —
    /// refuses LOUDLY (the tamper control (б) of №873).
    pub fn verify_bytes(&self, observed: &[u8]) -> Result<(), String> {
        let observed_digest = origin_digest(observed);
        if observed_digest == self.origin_digest {
            return Ok(());
        }
        Err(format!(
            "provenance digest mismatch: the record {} pins {}, the observed bytes hash {} — \
             the bytes changed between the crossing and the use (the G5 digest-pinning rule, \
             ADR-0207 §2.4)",
            self.record_digest, self.origin_digest, observed_digest
        ))
    }
}

/// The append-only provenance map (ADR-0207 §2.3): a crossing adds a
/// row; nothing edits or deletes a row. The rows stay in REVISION
/// order (the record sequence is the map order).
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ProvenanceMap {
    rows: Vec<ProvenanceManifest>,
}

impl ProvenanceMap {
    pub fn new() -> Self {
        Self { rows: Vec::new() }
    }

    /// Append one manifest (the kernel form — the seam assigns the
    /// revision BEFORE the append). An EXACT duplicate (the same
    /// record digest) refuses: the same row twice is a construction
    /// error, not a record (the attestation-map posture of
    /// ADR-0206 §2.2 — re-crossing the same bytes later is a NEW row
    /// with a new revision).
    pub fn append(&mut self, m: ProvenanceManifest) -> Result<usize, String> {
        if self.rows.iter().any(|r| r.record_digest == m.record_digest) {
            return Err(format!(
                "provenance map: the exact record {} is already in the map (append-only, no duplicates)",
                m.record_digest
            ));
        }
        self.rows.push(m);
        Ok(self.rows.len() - 1)
    }

    /// The read-only row view.
    pub fn rows(&self) -> &[ProvenanceManifest] {
        &self.rows
    }

    /// Every live record vouching for the origin digest (the use-site
    /// lookup: two crossings of the same bytes are two rows — both
    /// vouch, neither contradicts, ADR-0207 §2.3).
    pub fn for_origin(&self, origin_digest: &str) -> Vec<&ProvenanceManifest> {
        self.rows
            .iter()
            .filter(|r| r.origin_digest == origin_digest)
            .collect()
    }

    /// The live-record check the use-site rule reads (ADR-0207 §2.5):
    /// at least one recorded row vouches for the digest.
    pub fn has_origin(&self, origin_digest: &str) -> bool {
        self.rows.iter().any(|r| r.origin_digest == origin_digest)
    }

    /// The next revision the seam hands out (the map length — the
    /// monotone record sequence).
    pub fn next_revision(&self) -> u64 {
        self.rows.len() as u64
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }
}

// ── The executor seam (the approval.rs form): the explicit registry ──
// transaction, the process store, and the boundary record functions.
// This section is NOT the portable kernel of ADR-0207 §3 (it keeps
// process state and reads the wall clock; the pure carrier above
// stays pure).

/// The carrier spec: the channel and direction the registry pins for
/// a shared-layer carrier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CarrierSpec {
    pub name: &'static str,
    pub channel: Channel,
    pub direction: Direction,
}

/// The wave-77 carrier registry (the EXPLICIT registry transaction,
/// ADR-0207 §4 — no silent shelves, the №845/№861 roster form): the
/// six shared-boundary carriers of the dispatch fact line (read_file
/// 12 src-files, write_file 17, respond 20, http_get 9, http_post 10,
/// print 9 — R55 over main `89d06850`). Every name here is a
/// classified Source/Sink builtin (the totality test pins the
/// reachability against the classification SSOT — a non-carrier name
/// reddens loudly). The shared-path twin (`read_file_or` — the
/// read_file_impl body) rides the SAME boundary record through the
/// shared body; `read_file_tokens` has its OWN read body
/// (builtins/office/text.rs) and joins the registry via an explicit
/// future transaction (the honest-limits note of the wave-77 report).
/// Adding the media carriers (media_save, vision_export, …) to the
/// registry is the ADR-0207 §5 boundary — the media domain is
/// consumed, never rewritten.
pub const PROVENANCE_CARRIERS: &[CarrierSpec] = &[
    CarrierSpec {
        name: "read_file",
        channel: Channel::File,
        direction: Direction::Ingress,
    },
    CarrierSpec {
        name: "write_file",
        channel: Channel::File,
        direction: Direction::Egress,
    },
    CarrierSpec {
        name: "http_get",
        channel: Channel::Network,
        direction: Direction::Ingress,
    },
    CarrierSpec {
        name: "http_post",
        channel: Channel::Network,
        direction: Direction::Egress,
    },
    // №1040 (ZG-9, ADR-0231 §3): the streaming POST open — the same
    // network-egress boundary crossing (the №874 gate applies; the
    // next/close are the local slot ops, not boundary crossings).
    CarrierSpec {
        name: "http_post_stream_open",
        channel: Channel::Network,
        direction: Direction::Egress,
    },
    CarrierSpec {
        name: "respond",
        channel: Channel::Respond,
        direction: Direction::Egress,
    },
    CarrierSpec {
        name: "print",
        channel: Channel::Print,
        direction: Direction::Egress,
    },
];

/// The registry lookup (the closed-vocabulary check the record
/// constructor and the wiring both read).
pub fn carrier_spec(name: &str) -> Option<&'static CarrierSpec> {
    PROVENANCE_CARRIERS.iter().find(|s| s.name == name)
}

fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The in-process provenance store (ADR-0207 §2.3 — append-only; the
/// approval-store seam form). The lock error propagates (the house
/// `with_conn` form) — the wiring turns it into a loud stderr note
/// (№873: the record failure never flips the outcome; №874 flips the
/// EGRESS outcome fail-closed — the ADR-0207 §2.5 rule).
fn provenance_store() -> &'static std::sync::Mutex<ProvenanceMap> {
    static MAP: std::sync::OnceLock<std::sync::Mutex<ProvenanceMap>> = std::sync::OnceLock::new();
    MAP.get_or_init(|| std::sync::Mutex::new(ProvenanceMap::new()))
}

fn lock_store() -> Result<std::sync::MutexGuard<'static, ProvenanceMap>, String> {
    provenance_store()
        .lock()
        .map_err(|e| format!("the provenance store lock: {}", e))
}

/// Record one INGRESS crossing at the boundary (read_file /
/// http_get and the shared-path twins). The origin digest is computed
/// over the exact bytes the program receives. The revision is the
/// store's monotone sequence; the moment is the wall clock NOW (the
/// executor seam — the kernel never reads a clock).
pub fn ingest(carrier: &str, bytes: &[u8]) -> Result<ProvenanceManifest, String> {
    let digest = origin_digest(bytes);
    let mut store = lock_store()?;
    let revision = store.next_revision();
    let m = ProvenanceManifest::build(carrier, &digest, revision, now_epoch())?;
    store.append(m.clone())?;
    Ok(m)
}

/// Record one EGRESS crossing at the boundary (write_file / http_post
/// / respond / print) — BEFORE the side effect completes (ADR-0207
/// §2.2; №874 makes the record a CONDITION of the side effect, №873
/// records it beside).
pub fn emit(carrier: &str, bytes: &[u8]) -> Result<ProvenanceManifest, String> {
    ingest(carrier, bytes)
}

// ── №874 (wave 77 — W-F, P1, [provenance][core]): the coverage rule ──
//
// The fail-closed egress gate (ADR-0207 §2.5): an egress carrier whose
// boundary record did not land does NOT perform the side effect — the
// refusal is loud, names «provenance missing», and journals itself
// through the EXISTING Ledger ACTION path (`ledger::record`, the
// fire_on_deny form of ADR-0167 §3.4 — no new record kind, the
// action/detail ride the existing fields). The deny CLASS stays the
// frozen SINK_CLEARANCE (№385 — the 14-word vocabulary does not grow).
// The ingress side of the rule is the USE-site check (`require` /
// `verify_origin`): a value whose crossing is not recorded refuses ON
// USE — «молча пропустить» is forbidden (the №584/№601 posture).

/// The canonical egress refusal text (the frozen class word + the
/// typed detail — the honest refusal form of №845/№861).
fn provenance_missing_refusal(carrier: &str, why: &str) -> String {
    format!(
        "SINK_CLEARANCE: provenance missing: '{carrier}' performed no live boundary record \
         ({why}) — the egress side effect is refused (ADR-0207 §2.5, №874: fail-closed, \
         a silent pass is forbidden)"
    )
}

/// THE coverage gate for the EGRESS carriers (№874/ADR-0207 §2.5):
/// the boundary record MUST land before the side effect completes.
/// `Ok(manifest)` — the record is live, the side effect may proceed;
/// `Err` — the fail-closed refusal: the caller MUST NOT perform the
/// side effect, the refusal already journaled itself through the
/// existing Ledger ACTION path (action `deny.SINK_CLEARANCE`, scope
/// `provenance`, the typed detail hashed into args — the №393 form).
pub fn gate_emit(carrier: &str, bytes: &[u8]) -> Result<ProvenanceManifest, String> {
    match emit(carrier, bytes) {
        Ok(m) => Ok(m),
        Err(e) => {
            crate::ledger::record(
                "deny.SINK_CLEARANCE",
                "runtime",
                "provenance",
                &format!("{carrier}|provenance missing|{e}"),
            );
            eprintln!(
                "[PROVENANCE] {carrier}: the egress record failed — the side effect is refused: {e}"
            );
            Err(provenance_missing_refusal(carrier, &e))
        }
    }
}

/// The use-site lookup (ADR-0207 §2.4): at least one recorded row
/// vouches for the digest, or the use refuses «provenance missing».
/// The refusal TEXT names the remedy; the deny CLASS stays the frozen
/// SINK_CLEARANCE (№385 — no new words; №874 composes the egress
/// gate over this check).
pub fn require(origin_digest_hex: &str) -> Result<(), String> {
    let store = lock_store()?;
    if store.has_origin(origin_digest_hex) {
        return Ok(());
    }
    Err(format!(
        "SINK_CLEARANCE: provenance missing: no recorded I/O crossing vouches for the \
         origin digest {} — the shared-layer boundary record is the condition of the use \
         (ADR-0207 §2.5, №874: fail-closed, a silent pass is forbidden)",
        origin_digest_hex
    ))
}

/// The substitution check (the G5 form, ADR-0207 §2.4): the record
/// for the pinned digest must exist AND the observed bytes must
/// re-hash to it. The use of tampered bytes refuses even when a row
/// with the pinned digest exists (the digest-pinning negative
/// control of №828).
pub fn verify_origin(origin_digest_hex: &str, observed: &[u8]) -> Result<(), String> {
    require(origin_digest_hex)?;
    let observed_digest = origin_digest(observed);
    if observed_digest == origin_digest_hex {
        return Ok(());
    }
    Err(format!(
        "SINK_CLEARANCE: provenance digest mismatch: the pinned origin {} does not match the \
         observed bytes ({}) — the bytes changed between the crossing and the use \
         (the G5 digest-pinning rule, ADR-0207 §2.4)",
        origin_digest_hex, observed_digest
    ))
}

/// The process-map read-only view (the diagnostic read — the
/// capability_state posture: a read consumes and mutates nothing). A
/// lock error reads an empty map (a diagnostic never lies loudly —
/// the honest count is the store's).
pub fn snapshot() -> ProvenanceMap {
    lock_store().map(|s| s.clone()).unwrap_or_default()
}

/// The test-harness reset seam: the store is process-global, the
/// serial e2e harness resets it between scenarios (the approval-store
/// seam posture — a serve process never calls this, documented).
pub fn store_reset() {
    if let Ok(mut store) = lock_store() {
        *store = ProvenanceMap::new();
    }
}

// ── The three label channels — the emitters (№1148, волна W-D, P1;
// ADR-0243 §2, spec v0.2 §The three label channels) ────────────────────
//
// The HTTP channel carries the SAME digest family the boundary record
// pins; the code channel renders the closed trailer vocabulary. The
// section is ADDITIVE ONLY: no existing constructor, builtin, Ledger
// record or DenyEvent changes shape or semantics (ADR-0207 §6 — the 1:1
// migration discipline; the №385 deny vocabulary does not grow — the
// label is a digest fact, never a refusal class).

/// The strict three-state read of the attest signing key surface
/// (`METALOGOS_ATTEST_KEY` — the №1143 contour; the №1134 posture):
///   - `Ok(None)` — the variable is unset or empty (the HONEST dev
///     state; the keyed header is absent, announced loudly once —
///     never silently degraded);
///   - `Ok(Some(seed))` — a valid 64-hex-char 32-byte seed;
///   - `Err` — the variable is set but malformed (a DEFECT — the keyed
///     label cannot be built over a key nobody can reason about; the
///     refuse-capable carriers propagate, the rest announce loudly).
fn attest_seed_from_env() -> Result<Option<[u8; 32]>, String> {
    static UNSET_NOTE: std::sync::Once = std::sync::Once::new();
    let raw = std::env::var("METALOGOS_ATTEST_KEY").unwrap_or_default();
    let raw = raw.trim();
    if raw.is_empty() {
        UNSET_NOTE.call_once(|| {
            eprintln!(
                "[PROVENANCE] METALOGOS_ATTEST_KEY is unset — the Content-Signature header \
                 is absent (the honest dev state, the №1134 posture; set a 64-hex-char \
                 32-byte seed to label the keyed binding)"
            );
        });
        return Ok(None);
    }
    let bytes = decode_seed_32(raw)?;
    Ok(Some(bytes))
}

/// The 64-hex → 32-byte decode (the №1143 CLI form — the same refusal
/// wording family: the length and the hex faults are named separately).
fn decode_seed_32(raw: &str) -> Result<[u8; 32], String> {
    if raw.len() != 64 {
        return Err(format!(
            "METALOGOS_ATTEST_KEY must carry exactly 32 bytes (64 hex chars), got {} chars",
            raw.len()
        ));
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&raw[i * 2..i * 2 + 2], 16)
            .map_err(|e| format!("METALOGOS_ATTEST_KEY is not hex: {e}"))?;
    }
    Ok(out)
}

/// The HTTP-channel label headers (spec v0.2 §HTTP headers, №1148):
///   - `X-Content-Provenance` — the manifest's record digest (the digest
///     binding of the boundary row — the same digest family the record
///     pins);
///   - `Content-Signature` — `hmac-sha256=<hex>` over the EXACT response
///     bytes under the attest key (the keyed-digest mechanics the tree
///     already carries — `hmac_sha256`/`hash_keyed`; NO new cryptography
///     is introduced: the signature discipline stays with the attest
///     contour's key surface, the spec §HTTP headers wording).
///
/// Pure and deterministic over `(manifest, body, key)` — the env-reading
/// wrapper below is the production entry; this form is the testable core.
pub fn provenance_headers_with_key(
    m: &ProvenanceManifest,
    body: &[u8],
    key: Option<&[u8; 32]>,
) -> Vec<(String, String)> {
    let mut headers = vec![("X-Content-Provenance".to_string(), m.record_digest.clone())];
    if let Some(seed) = key {
        use hmac::{Hmac, KeyInit, Mac};
        // Unreachable by construction: the seed is a non-empty 32-byte
        // key (HMAC accepts every length ≥ 1) — the attest-seed decode
        // above guarantees the shape. The №1137 ratchet forbids expect;
        // the match makes the impossible arm explicit and loud.
        let mut mac = match <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(seed) {
            Ok(mac) => mac,
            Err(e) => panic!("the HMAC construction refused a 32-byte attest seed: {e}"),
        };
        mac.update(body);
        let out = mac.finalize().into_bytes();
        let mut sig = String::with_capacity(64);
        for byte in out.iter() {
            sig.push_str(&format!("{byte:02x}"));
        }
        headers.push((
            "Content-Signature".to_string(),
            format!("hmac-sha256={sig}"),
        ));
    }
    headers
}

/// The production entry: reads the attest key surface (the strict
/// three-state ladder above) and builds the label headers. `Err` — the
/// malformed-key defect: the refuse-capable carriers (the gated respond
/// path, №874) propagate the refusal; the never-refusing html family
/// announces it loudly and ships unlabeled.
pub fn provenance_headers(
    m: &ProvenanceManifest,
    body: &[u8],
) -> Result<Vec<(String, String)>, String> {
    match attest_seed_from_env()? {
        None => Ok(provenance_headers_with_key(m, body, None)),
        Some(seed) => Ok(provenance_headers_with_key(m, body, Some(&seed))),
    }
}

/// The code-channel trailer block (spec v0.2 §Code trailers — the plan
/// §IV C3 vocabulary, VERBATIM; the vocabulary is CLOSED the same way
/// the carrier registry is: a field the caller does not carry does not
/// appear — an unknown field is NOT invented):
///   - `AI-Generated-By: mlog/<version>` — always (the generating
///     runtime; the crate version at compile time);
///   - `AI-Model` / `AI-Provider` / `AI-Grant` — present only when the
///     caller carries one (a bare boundary manifest carries none);
///   - `AI-Policy: sha256:<digest>` — the digest of the policy/evidence
///     package the artifact was built over;
///   - `AI-Attestation: sha256:<digest>` — the digest of the attestation
///     artifact that pins the bytes (for a bare manifest: its own record
///     digest — the fact-of-record is the attestation of the crossing).
///
/// The digest args must be 64-hex (the digest-family discipline — a
/// malformed digest is a loud Err, never a silent pass-through).
pub fn trailer_lines(
    model: Option<&str>,
    provider: Option<&str>,
    grant: Option<&str>,
    policy_digest: Option<&str>,
    attestation_digest: Option<&str>,
) -> Result<String, String> {
    let mut lines = vec![format!(
        "AI-Generated-By: mlog/{}",
        env!("CARGO_PKG_VERSION")
    )];
    if let Some(v) = model {
        lines.push(format!("AI-Model: {v}"));
    }
    if let Some(v) = provider {
        lines.push(format!("AI-Provider: {v}"));
    }
    if let Some(v) = grant {
        lines.push(format!("AI-Grant: {v}"));
    }
    for (name, value) in [
        ("AI-Policy", policy_digest),
        ("AI-Attestation", attestation_digest),
    ] {
        if let Some(d) = value {
            if !is_sha256_hex(d) {
                return Err(format!(
                    "{name} must carry a 64-hex sha256 digest, got {d:?}"
                ));
            }
            lines.push(format!("{name}: sha256:{d}"));
        }
    }
    Ok(lines.join("\n"))
}

/// The manifest-form wrapper: the trailer of a bare boundary manifest —
/// the generator line plus the manifest's own record digest as the
/// attestation of the crossing (the honest closed-vocabulary form; the
/// optional fields stay absent — the manifest does not carry them).
pub fn trailer_block(m: &ProvenanceManifest) -> Result<String, String> {
    trailer_lines(None, None, None, None, Some(&m.record_digest))
}

// ── №1149 (issue #2422, волна W-D — D3, P1, [core][security]): the
// tri-state verify contract (ADR-0243 §4, spec v0.2 §The tri-state
// verify contract) ──────────────────────────────────────────────────────
//
// `verify_inbound` returns ONE of three verdicts, fail-closed, and the
// absence of a label is a VERDICT, not a pass (the spec wording):
//   OK       — the label present, the digest equality holds at the use
//              site (§The freshness rule — verify_bytes, the №828 form);
//   TAMPERED — the covered bytes diverge from the pinned row → the loud
//              refusal with the named reason (the digest-pinning
//              negative control of №828/№873);
//   UNSIGNED — the label absent — NOT a silent pass; the inbound
//              artifact becomes an unverified carrier.
//
// The verify does NOT re-invent signatures: the label is a digest fact
// (the record digest the №1148 label channels carry); the cryptographic
// signature lives in the attest contour (ADR-0206, №1143). The refusal
// vocabulary stays frozen (№385): the use-site gate rides the existing
// sink-clearance semantics — no new deny word.

/// The tri-state verdict of an inbound verification (the spec §The
/// tri-state verify contract table, verbatim).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProvenanceVerdict {
    /// The label present, the digest equality holds at the use site.
    Ok,
    /// The covered bytes diverge from the pinned row — the named reason
    /// rides the verdict (the loud refusal text is built from it).
    Tampered(String),
    /// The label absent or unresolvable — the artifact is an unverified
    /// carrier (never a pass; the named reason rides).
    Unsigned(String),
}

impl ProvenanceVerdict {
    /// The verdict word the program surface sees (`verify_provenance`
    /// returns it as a String — the program branches on it; the gate
    /// refuses regardless of what the program decides).
    pub fn word(&self) -> &'static str {
        match self {
            ProvenanceVerdict::Ok => "ok",
            ProvenanceVerdict::Tampered(_) => "tampered",
            ProvenanceVerdict::Unsigned(_) => "unsigned",
        }
    }

    /// The named reason for a non-OK verdict (empty for OK — the
    /// honest form: an OK verdict carries nothing extra).
    pub fn reason(&self) -> &str {
        match self {
            ProvenanceVerdict::Ok => "",
            ProvenanceVerdict::Tampered(r) | ProvenanceVerdict::Unsigned(r) => r,
        }
    }
}

/// The tri-state inbound verification (ADR-0243 §4). `label` — the
/// record digest of the boundary row (the X-Content-Provenance header
/// value / the trailer's AI-Attestation digest — the SAME digest family
/// the №1148 channels carry). `bytes` — the EXACT observed bytes.
///
/// - a malformed label (not 64-hex) → `Unsigned` (the label does not
///   resolve to any recorded fact — the honest verdict, never a pass);
/// - no recorded row carries the label → `Unsigned` (the named reason);
/// - a row exists but the observed bytes hash differently → `Tampered`
///   (the digest-pinning negative control — one bit is enough);
/// - the row exists and the bytes match → `Ok`.
pub fn verify_inbound(bytes: &[u8], label: &str) -> Result<ProvenanceVerdict, String> {
    if !is_sha256_hex(label) {
        return Ok(ProvenanceVerdict::Unsigned(
            "the label is not a 64-hex sha256 record digest — it resolves to no recorded fact — \
             the inbound artifact is an unverified carrier (the absence of a label is a verdict, \
             not a pass)"
                .to_string(),
        ));
    }
    let store = lock_store()?;
    let row = store.rows().iter().find(|m| m.record_digest == label);
    let Some(m) = row else {
        return Ok(ProvenanceVerdict::Unsigned(
            "no recorded boundary fact carries this label — the inbound artifact is an \
             unverified carrier (the absence of a label is a verdict, not a pass)"
                .to_string(),
        ));
    };
    if let Err(e) = m.verify_bytes(bytes) {
        return Ok(ProvenanceVerdict::Tampered(format!(
            "the covered bytes diverge from the pinned row: {e}"
        )));
    }
    Ok(ProvenanceVerdict::Ok)
}

// ── The unverified_provenance registry (the session-scoped byte flag) ──
//
// The runtime taint of №1149: an inbound artifact whose verification
// FAILED (or whose label was absent) is flagged BY ITS ORIGIN DIGEST
// for the rest of the session. The class word is
// `labels::UNVERIFIED_PROVENANCE`; the use-site gate (`gate_unverified`
// — wired at db_execute / db_execute_with_grant) refuses the flagged
// bytes BEFORE the side effect. Byte-scoped by construction: the tree
// carries no per-value runtime labels (the label twin is
// expression-scoped) — the digest flag is the conservative fact that
// survives variable rebinding and is BOTH-backends by one body.

static UNVERIFIED: std::sync::OnceLock<std::sync::Mutex<std::collections::HashSet<String>>> =
    std::sync::OnceLock::new();

type UnverifiedSet = std::collections::HashSet<String>;

fn lock_unverified() -> Result<std::sync::MutexGuard<'static, UnverifiedSet>, String> {
    UNVERIFIED
        .get_or_init(|| std::sync::Mutex::new(std::collections::HashSet::new()))
        .lock()
        .map_err(|e| format!("the unverified-provenance registry lock: {}", e))
}

/// Flag the bytes as an unverified carrier (the origin digest joins the
/// session registry). The program surface calls this THROUGH the
/// `verify_provenance` builtin on every non-OK verdict — never directly.
pub fn note_unverified_bytes(bytes: &[u8]) {
    let digest = origin_digest(bytes);
    if let Ok(mut set) = lock_unverified() {
        set.insert(digest);
    }
}

/// The use-site check: do these bytes carry the unverified_provenance
/// flag?
pub fn is_unverified_bytes(bytes: &[u8]) -> bool {
    let digest = origin_digest(bytes);
    lock_unverified()
        .map(|set| set.contains(&digest))
        .unwrap_or(false)
}

/// The test-harness reset seam: the serial e2e harness clears the
/// unverified registry together with the manifest store (the same
/// posture as `store_reset`).
pub fn unverified_reset() {
    if let Ok(mut set) = lock_unverified() {
        set.clear();
    }
}

/// The use-site gate (ADR-0243 §4: «an unverified carrier does not pass
/// to db_execute»): refuses when ANY String argument's bytes carry the
/// unverified_provenance flag. The refusal rides the FROZEN
/// SINK_CLEARANCE semantics (no new deny word — №385); the reason names
/// the class, the origin digest and the gate. Wired at
/// db_execute / db_execute_with_grant (the ONE body — both backends).
pub fn gate_unverified(
    name: &str,
    args: &[crate::interpreter::values::Value],
) -> Result<(), String> {
    for arg in args {
        gate_unverified_value(name, arg)?;
    }
    Ok(())
}

/// The recursive arm: the flagged bytes ride STRINGS anywhere in the
/// argument tree — including the db params LIST (bind_params unpacks the
/// List AFTER the gate: a top-level-only scan would let a flagged param
/// reach the execute — the CI-caught miss, the e2e leg's own refusal).
fn gate_unverified_value(
    name: &str,
    arg: &crate::interpreter::values::Value,
) -> Result<(), String> {
    match arg {
        crate::interpreter::values::Value::String(s) => {
            if is_unverified_bytes(s.as_bytes()) {
                let digest = origin_digest(s.as_bytes());
                return Err(format!(
                    "SINK_CLEARANCE: provenance unverified: '{name}' receives bytes carrying the \
                     unverified_provenance flag (origin digest {digest}) — an unverified carrier \
                     does not pass to this sink (ADR-0243 §4, №1149: fail-closed, the absence of \
                     a label is a verdict, not a pass)"
                ));
            }
            Ok(())
        }
        crate::interpreter::values::Value::List(items) => {
            for v in items {
                gate_unverified_value(name, v)?;
            }
            Ok(())
        }
        _ => Ok(()),
    }
}

#[cfg(test)]
mod kernel_tests {
    // The reset-heavy tests share the process-global registry: a
    // sibling's `unverified_reset()` wipes the flag mid-test — the
    // CI-caught flake (the unwrap_err-on-Ok panic). ONE guard
    // serializes the two registry-coupled tests; the rest stay parallel.
    static GATE_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn gate_lock() -> std::sync::MutexGuard<'static, ()> {
        GATE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    // The negative controls are part of the CONTRACT (ADR-0207 §4,
    // the №860 form): the refusals run at construction/verification
    // time, not only in the integration suite.

    use super::*;

    const GOOD: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

    #[test]
    fn build_refuses_an_unregistered_carrier_and_a_malformed_digest() {
        // (1) the registry is the closed vocabulary — a forged carrier
        // name is not a crossing (the media/vision surfaces stay out
        // of the shared registry, ADR-0207 §5).
        let err = ProvenanceManifest::build("media_save", GOOD, 0, 100).unwrap_err();
        assert!(
            err.contains("not a registered I/O carrier"),
            "the unregistered carrier refuses at construction, got: {err}"
        );
        // (2) the digest is the G5 pin — a malformed one refuses.
        for bad in ["", "zz", "AAAA", "a", &"a".repeat(65)] {
            let err = ProvenanceManifest::build("read_file", bad, 0, 100).unwrap_err();
            assert!(
                err.contains("SHA-256"),
                "the bad digest {bad:?} refuses at construction, got: {err}"
            );
        }
    }

    #[test]
    fn verify_bytes_refuses_a_substituted_digest() {
        // The tamper control (б): the bytes changed between the
        // crossing and the use — the record does not vouch for them.
        let m = ProvenanceManifest::build("read_file", &origin_digest(b"payload"), 0, 100).unwrap();
        assert_eq!(m.channel, Channel::File);
        assert_eq!(m.direction, Direction::Ingress);
        assert!(m.verify_bytes(b"payload").is_ok());
        let err = m.verify_bytes(b"tampered").unwrap_err();
        assert!(
            err.contains("digest mismatch"),
            "the substituted bytes refuse the verify, got: {err}"
        );
    }

    #[test]
    fn the_map_is_append_only_and_two_records_of_the_same_bytes_agree() {
        let mut map = ProvenanceMap::new();
        let a = ProvenanceManifest::build("read_file", &origin_digest(b"x"), 0, 100).unwrap();
        let b = ProvenanceManifest::build("write_file", &origin_digest(b"x"), 1, 101).unwrap();
        assert_eq!(map.append(a).unwrap(), 0);
        assert_eq!(map.append(b).unwrap(), 1);
        assert_eq!(map.len(), 2);
        // two crossings of the same bytes: both rows vouch, neither
        // contradicts (ADR-0207 §2.3 — the consistency posture).
        assert_eq!(map.for_origin(&origin_digest(b"x")).len(), 2);
        assert!(map.has_origin(&origin_digest(b"x")));
        assert!(!map.has_origin(&origin_digest(b"y")));
        // the exact duplicate refuses (append-only)
        let dup = ProvenanceManifest::build("read_file", &origin_digest(b"x"), 0, 100).unwrap();
        assert!(
            map.append(dup).unwrap_err().contains("already in the map"),
            "the exact duplicate refuses"
        );
    }

    #[test]
    fn the_record_digest_pins_the_row_and_is_deterministic() {
        let m = ProvenanceManifest::build("respond", &origin_digest(b"body"), 7, 123).unwrap();
        assert_eq!(m.channel, Channel::Respond);
        assert_eq!(m.direction, Direction::Egress);
        assert_eq!(record_digest_of(&m), m.record_digest);
        let m2 = ProvenanceManifest::build("respond", &origin_digest(b"body"), 7, 123).unwrap();
        assert_eq!(m.record_digest, m2.record_digest, "deterministic");
        // any changed part changes the digest
        let m3 = ProvenanceManifest::build("respond", &origin_digest(b"body"), 8, 123).unwrap();
        assert_ne!(m.record_digest, m3.record_digest, "the revision is pinned");
        let m4 = ProvenanceManifest::build("print", &origin_digest(b"body"), 7, 123).unwrap();
        assert_ne!(m.record_digest, m4.record_digest, "the channel is pinned");
    }

    #[test]
    fn the_registry_is_the_six_shared_carriers_with_pinned_directions() {
        let names: Vec<&str> = PROVENANCE_CARRIERS.iter().map(|s| s.name).collect();
        assert_eq!(
            names,
            [
                "read_file",
                "write_file",
                "http_get",
                "http_post",
                "http_post_stream_open",
                "respond",
                "print"
            ],
            "the registry transaction is explicit (ADR-0207 §4; the №1040 addition — ADR-0231 §3: the streaming POST open joins the http_post network-egress boundary, the same pinned direction)"
        );
        for s in PROVENANCE_CARRIERS {
            match s.name {
                "read_file" | "http_get" => assert_eq!(s.direction, Direction::Ingress),
                _ => assert_eq!(s.direction, Direction::Egress),
            }
        }
        // the channel classes are pinned (the classification SSOT
        // agrees — the totality test in the integration suite pins
        // the roles)
        assert_eq!(carrier_spec("read_file").unwrap().channel, Channel::File);
        assert_eq!(carrier_spec("http_post").unwrap().channel, Channel::Network);
        assert_eq!(carrier_spec("respond").unwrap().channel, Channel::Respond);
        assert_eq!(carrier_spec("print").unwrap().channel, Channel::Print);
        assert!(
            carrier_spec("media_save").is_none(),
            "the media domain stays out (ADR-0207 §5)"
        );
    }

    #[test]
    fn the_missing_refusal_names_the_frozen_class() {
        // The «provenance missing» refusal rides the EXISTING
        // SINK_CLEARANCE class — the vocabulary does not grow (№385).
        let digest = origin_digest(b"never-crossed");
        let err = require(&digest).unwrap_err();
        assert!(
            err.starts_with("SINK_CLEARANCE"),
            "the refusal carries the frozen class word, got: {err}"
        );
        assert!(err.contains("provenance missing"));
        // the substitution check refuses on a foreign digest too
        let err = verify_origin(&digest, b"other-bytes").unwrap_err();
        assert!(err.starts_with("SINK_CLEARANCE"), "got: {err}");
    }

    #[test]
    fn the_ingest_emit_seam_records_and_the_lookup_finds() {
        store_reset();
        let payload = b"the seam records the crossing";
        let m = ingest("read_file", payload).unwrap();
        assert_eq!(m.origin_digest, origin_digest(payload));
        assert_eq!(m.direction, Direction::Ingress);
        let e = emit("write_file", payload).unwrap();
        assert_eq!(e.direction, Direction::Egress);
        assert_eq!(e.channel, Channel::File);
        // revisions are monotone
        assert!(e.revision > m.revision);
        // the lookups find both
        let snap = snapshot();
        assert_eq!(snap.for_origin(&origin_digest(payload)).len(), 2);
        assert!(require(&origin_digest(payload)).is_ok());
        assert!(verify_origin(&origin_digest(payload), payload).is_ok());
        // the use-site rule refuses a never-crossed digest
        assert!(require(&origin_digest(b"never")).is_err());
        store_reset();
        assert!(snapshot().is_empty(), "the reset seam clears the store");
    }

    // ── №1148: the label-channel emitters (ADR-0243 §2) ──

    #[test]
    fn the_headers_carry_the_record_digest_and_the_keyed_signature() {
        let m = ProvenanceManifest::build("respond", &origin_digest(b"body"), 7, 123).unwrap();
        let body = b"the exact response bytes";
        // No key → the provenance header only (the honest dev state).
        let bare = provenance_headers_with_key(&m, body, None);
        assert_eq!(bare.len(), 1);
        assert_eq!(bare[0].0, "X-Content-Provenance");
        assert_eq!(bare[0].1, m.record_digest);
        // With the key → the keyed signature over the EXACT bytes.
        let seed: [u8; 32] = core::array::from_fn(|i| i as u8);
        let labeled = provenance_headers_with_key(&m, body, Some(&seed));
        assert_eq!(labeled.len(), 2);
        assert!(labeled[1].0 == "Content-Signature" && labeled[1].1.starts_with("hmac-sha256="));
        let hex_sig = labeled[1].1.trim_start_matches("hmac-sha256=");
        assert_eq!(hex_sig.len(), 64, "the signature is 64 hex chars");
        // The signature re-computes (the keyed-digest mechanics — the
        // hmac_sha256 idiom of builtins/string.rs).
        use hmac::{Hmac, KeyInit, Mac};
        let mut mac = <Hmac<sha2::Sha256> as KeyInit>::new_from_slice(&seed).unwrap();
        mac.update(body);
        let expected: String = mac
            .finalize()
            .into_bytes()
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        assert_eq!(hex_sig, expected);
        // The bytes changed → the signature changes (the binding is real).
        let other = provenance_headers_with_key(&m, b"tampered", Some(&seed));
        assert_ne!(other[1].1, labeled[1].1);
    }

    #[test]
    fn the_seed_decode_names_the_length_and_hex_faults_separately() {
        let err = decode_seed_32("abc").unwrap_err();
        assert!(err.contains("64 hex chars"), "got: {err}");
        let err = decode_seed_32(&"zz".repeat(32)).unwrap_err();
        assert!(err.contains("not hex"), "got: {err}");
        let ok = decode_seed_32(&"11".repeat(32)).unwrap();
        assert_eq!(ok, [0x11u8; 32]);
    }

    #[test]
    fn the_trailer_vocabulary_is_closed_absent_fields_are_absent() {
        // The bare manifest form: the generator line + the record digest
        // as the attestation of the crossing — nothing invented.
        let m = ProvenanceManifest::build("respond", &origin_digest(b"body"), 7, 123).unwrap();
        let t = trailer_block(&m).unwrap();
        let lines: Vec<&str> = t.lines().collect();
        assert_eq!(
            lines[0],
            format!("AI-Generated-By: mlog/{}", env!("CARGO_PKG_VERSION"))
        );
        assert_eq!(
            lines[1],
            format!("AI-Attestation: sha256:{}", m.record_digest)
        );
        assert_eq!(lines.len(), 2, "no invented fields, got: {t:?}");
        assert!(
            !t.contains("AI-Model")
                && !t.contains("AI-Provider")
                && !t.contains("AI-Grant")
                && !t.contains("AI-Policy")
        );
        // The caller-carried facts appear in the plan's order.
        let full = trailer_lines(
            Some("teacher-7b"),
            Some("colibri"),
            Some("g-123"),
            Some(&"ab".repeat(32)),
            Some(&"cd".repeat(32)),
        )
        .unwrap();
        let fl: Vec<&str> = full.lines().collect();
        assert_eq!(fl.len(), 6);
        assert_eq!(fl[1], "AI-Model: teacher-7b");
        assert_eq!(fl[2], "AI-Provider: colibri");
        assert_eq!(fl[3], "AI-Grant: g-123");
        assert_eq!(fl[4], format!("AI-Policy: sha256:{}", "ab".repeat(32)));
        assert_eq!(fl[5], format!("AI-Attestation: sha256:{}", "cd".repeat(32)));
        // The malformed digest refuses loudly (the digest-family
        // discipline — never a silent pass-through).
        let err = trailer_lines(None, None, None, Some("not-a-digest"), None).unwrap_err();
        assert!(err.contains("64-hex sha256 digest"), "got: {err}");
    }

    // ── №1149: the tri-state verify contract (ADR-0243 §4) ──

    #[test]
    fn the_tri_state_verdicts_are_fail_closed() {
        let _g = gate_lock();
        store_reset();
        unverified_reset();
        // The crossing records; the label = the record digest.
        let payload = b"the verified artifact bytes";
        let m = ingest("write_file", payload).unwrap();
        // OK: the exact bytes + the exact label.
        let v = verify_inbound(payload, &m.record_digest).unwrap();
        assert_eq!(v, ProvenanceVerdict::Ok);
        // TAMPERED: one bit of the covered bytes → the digest diverges,
        // the loud reason names the divergence.
        let mut flipped = payload.to_vec();
        flipped[4] ^= 0x01;
        let v = verify_inbound(&flipped, &m.record_digest).unwrap();
        assert!(matches!(v, ProvenanceVerdict::Tampered(_)), "got: {v:?}");
        assert!(
            v.reason().contains("diverge"),
            "the reason names it: {}",
            v.reason()
        );
        assert_eq!(v.word(), "tampered");
        // UNSIGNED: the label absent (no row carries it) — a verdict,
        // never a pass.
        let v = verify_inbound(payload, &"ab".repeat(32)).unwrap();
        assert!(matches!(v, ProvenanceVerdict::Unsigned(_)), "got: {v:?}");
        assert!(v.reason().contains("unverified carrier"));
        // UNSIGNED: a malformed label — the honest refusal, not a panic.
        let v = verify_inbound(payload, "not-hex").unwrap();
        assert!(matches!(v, ProvenanceVerdict::Unsigned(_)), "got: {v:?}");
        // the store_reset clears; the store lock error path stays loud
        store_reset();
        unverified_reset();
    }

    #[test]
    fn the_unverified_gate_refuses_flagged_bytes_at_the_named_sink() {
        let _g = gate_lock();
        store_reset();
        unverified_reset();
        let flagged = b"the unverified inbound artifact";
        assert!(!is_unverified_bytes(flagged), "clean until flagged");
        note_unverified_bytes(flagged);
        assert!(is_unverified_bytes(flagged));
        // one bit → the flag does NOT follow (the flag is byte-scoped)
        let mut other = flagged.to_vec();
        other[3] ^= 0x01;
        assert!(!is_unverified_bytes(&other));
        // the gate: the flagged String arg refuses at the named sink
        use crate::interpreter::values::Value;
        let args = vec![
            Value::String("INSERT INTO t VALUES (1)".to_string()),
            Value::String(String::from_utf8(flagged.to_vec()).unwrap()),
        ];
        // the flagged bytes INSIDE the params List refuse too (the
        // bind_params unpacks after the gate — the top-level-only scan
        // was the CI-caught miss)
        let in_list = vec![
            Value::String("INSERT INTO t VALUES (?1)".to_string()),
            Value::List(vec![Value::String(
                String::from_utf8(flagged.to_vec()).unwrap(),
            )]),
        ];
        let err_list = gate_unverified("db_execute", &in_list).unwrap_err();
        assert!(
            err_list.starts_with("SINK_CLEARANCE"),
            "the frozen class: {err_list}"
        );
        let err = gate_unverified("db_execute", &args).unwrap_err();
        assert!(err.starts_with("SINK_CLEARANCE"), "the frozen class: {err}");
        assert!(
            err.contains("unverified_provenance"),
            "the class word: {err}"
        );
        assert!(err.contains("db_execute"), "the gate names the sink: {err}");
        // the clean args pass (no semantics change for verified flows)
        let clean = vec![Value::String("SELECT 1".to_string())];
        assert!(gate_unverified("db_execute", &clean).is_ok());
        // non-String args are not flagged bytes — they pass
        let mixed = vec![
            Value::Float(1.0),
            Value::String(String::from_utf8(other.to_vec()).unwrap()),
        ];
        assert!(gate_unverified("db_execute", &mixed).is_ok());
        unverified_reset();
        assert!(!is_unverified_bytes(flagged), "the reset seam clears");
    }
}
