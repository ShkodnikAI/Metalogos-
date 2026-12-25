// ── Naryad №1090 (issue #2279, wave N-1, P2): the N2 conformance set ──
//
// conformance/provenance/ — the machine-readable case battery of niche
// C3 (the artifact provenance record, docs/spec/
// artifact-provenance.md v0.1). The cases are DATA: this runner knows
// NO expectations outside the case files — every `expect` lives in the
// YAML, and a silent pass of a negative is the RUNNER'S failure
// (reported as SILENT PASS — the fail-closed posture of the spec's
// refusal set).
//
// The reference implementation driven here is the LIVE contour named
// by the spec: the provenance kernel (`src/provenance.rs` — the
// `ProvenanceManifest`, the append-only `ProvenanceMap`, the closed
// `PROVENANCE_CARRIERS` registry, the №874 fail-closed `gate_emit`,
// the use-site `require`/`verify_origin`), the media sidecar contour
// (`src/media/` — the №706 `MediaManifest` base, the ADR-0222
// `GenerationEvent` writer, the №241 sidecar naming, the №337
// insert-time `bytes_sha256` fact) and the ADR-0157 in-toto export
// mapping (`ledger::records_to_intoto`). The real-carrier wiring
// (read_file/http_post recording through the interpreter) is the
// №874 contour's own suite — the battery drives the FORMAT contracts,
// not the interpreter.
//
// Honest contour mapping (the issue's case words → the spec v0.1):
// «метка снята/изменена → отказ» — the label lattice is NOT this
// layer (the spec's honest limit: «not a taint rewrite»); the honest
// mapping of a changed marker is the BYTE IDENTITY refusing — the
// substituted digest at the use site (`verify_bytes`/`verify_origin`)
// and the sidecar-vs-store digest disagreement (the №873 consistency
// posture). «Неполный sidecar» — the empty/corrupt/field-missing
// sidecar is a LOUD refusal, never a silent default. «Подмена
// bytes_sha256» — a sidecar digest that disagrees with the store's
// insert-time fact refuses. «Порядок записи hash→данные→sidecar» —
// the hash is computed in memory BEFORE any write and the sidecar
// must pin the bytes ACTUALLY ON DISK. «Громкий отказ при
// неудавшемся манифесте» — the empty/corrupt sidecar refusals and the
// №874 `gate_emit` fail-closed egress (the frozen `SINK_CLEARANCE`
// class, «provenance missing»).
//
// The battery: 32 cases (20 positive/boundary + 12 negative) — the
// case count is only-up (conformance/provenance/README.md; the plan's
// ≥50-per-set metric is the year-scale N2 line, not this first
// battery).

#![allow(clippy::disallowed_methods)]

use metalogos::labels::{Conf, ConsentScope, Integrity, Label};
use metalogos::ledger::{records_to_intoto, LedgerRecord};
use metalogos::media::{
    manifest_sidecar_json, sidecar_parse_manifest, tts_generation_sidecar_json, MediaKind,
    MediaManifest, MediaStore,
};
use metalogos::provenance::{
    canonical_row, carrier_spec, emit, gate_emit, gate_unverified, ingest, note_unverified_bytes,
    origin_digest, record_digest_of, require, store_reset, unverified_reset, verify_inbound,
    verify_origin, ProvenanceManifest, ProvenanceMap, ProvenanceVerdict, PROVENANCE_CARRIERS,
};
use serde::Deserialize;
use serde_json::Value as Json;
use std::path::Path;

// ── the case schema (the YAML contract) ────────────────────────────────

#[derive(Deserialize, Debug)]
struct Case {
    id: String,
    op: String,
    #[serde(default)]
    carrier: String,
    #[serde(default)]
    carrier_a: String,
    #[serde(default)]
    carrier_b: String,
    #[serde(default)]
    // №1150 (issue #2423, волна W-D — D4): the tri-state verify cases —
    // the case-carried label (an EMPTY string = the stripped-label form
    // of n78); the `recorded: true` form derives the label from a REAL
    // crossing instead (the p30 marked-output positive).
    label: String,
    #[serde(default)]
    recorded: bool,
    #[serde(default)]
    carrier_ingress: String,
    #[serde(default)]
    carrier_egress: String,
    #[serde(default)]
    bytes: String,
    #[serde(default)]
    bytes_other: String,
    #[serde(default)]
    revision: u64,
    #[serde(default)]
    recorded_at: u64,
    #[serde(default)]
    revision2: u64,
    #[serde(default)]
    recorded_at2: u64,
    #[serde(default)]
    bad_digests: Vec<String>,
    #[serde(default)]
    carriers: Vec<CarrierPin>,
    #[serde(default)]
    absent: Vec<String>,
    #[serde(default)]
    kind: String,
    #[serde(default)]
    origin_name: String,
    #[serde(default)]
    origin_kind: String,
    #[serde(default)]
    provider: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    voice: String,
    #[serde(default)]
    manifest_json: String,
    #[serde(default)]
    record: Option<RecordPin>,
    expect: Expect,
}

#[derive(Deserialize, Debug)]
struct CarrierPin {
    name: String,
    channel: String,
    direction: String,
}

#[derive(Deserialize, Debug)]
struct RecordPin {
    seq: u64,
    ts: u64,
    kind: String,
    actor: String,
    action: String,
    scope: String,
    args_hash: String,
}

#[derive(Deserialize, Debug)]
struct Expect {
    verdict: String,
    #[serde(default)]
    code: Option<String>,
    #[serde(default)]
    contains: Option<String>,
    #[serde(default)]
    channel: Option<String>,
    #[serde(default)]
    direction: Option<String>,
    #[serde(default)]
    digest_hex: Option<String>,
    #[serde(default)]
    attestations: Option<usize>,
    #[serde(default)]
    registry_size: Option<usize>,
    #[serde(default)]
    synthetic: Option<bool>,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    origin: Option<String>,
    #[serde(default)]
    conf: Option<String>,
    #[serde(default)]
    provider: Option<String>,
    #[serde(default)]
    model: Option<String>,
    #[serde(default)]
    voice: Option<String>,
    #[serde(default)]
    pretty: Option<bool>,
    #[serde(default)]
    statement_type: Option<String>,
    #[serde(default)]
    predicate_type: Option<String>,
    #[serde(default)]
    native_fields: Option<Vec<String>>,
}

// ── the assertion helpers ──────────────────────────────────────────────

fn public_label() -> Label {
    Label {
        user: Default::default(),
        conf: Conf::Public,
        integrity: Integrity::Trusted,
        consent: ConsentScope::new(),
    }
}

fn check_str(got: &str, want: Option<&str>, what: &str) -> Result<(), String> {
    if let Some(want) = want {
        if got != want {
            return Err(format!("the {what} is {got:?}, the case expects {want:?}"));
        }
    }
    Ok(())
}

fn check_bool(got: bool, want: Option<bool>, what: &str) -> Result<(), String> {
    if let Some(want) = want {
        if got != want {
            return Err(format!("the {what} is {got}, the case expects {want}"));
        }
    }
    Ok(())
}

fn check_json_str(v: &Json, key: &str, want: Option<&str>) -> Result<(), String> {
    if let Some(want) = want {
        let got = v
            .get(key)
            .and_then(Json::as_str)
            .ok_or_else(|| format!("the sidecar lost the {key} field"))?;
        if got != want {
            return Err(format!("the {key} is {got:?}, the case expects {want:?}"));
        }
    }
    Ok(())
}

/// The negative verdict check: the step must refuse, the refusal must
/// name the pinned code/word. A silent pass of the negative is the
/// RUNNER'S failure (`SILENT PASS` — the fail-closed posture).
fn refusal_check(case: &Case, outcome: Result<String, String>) -> Result<String, String> {
    match outcome {
        Err(msg) => {
            if let Some(code) = &case.expect.code {
                if !msg.contains(code.as_str()) {
                    return Err(format!(
                        "the refusal does not name the pinned code: expected {code:?} in {msg:?}"
                    ));
                }
            }
            if let Some(needle) = &case.expect.contains {
                if !msg.contains(needle.as_str()) {
                    return Err(format!("the refusal lacks {needle:?}: {msg:?}"));
                }
            }
            Ok(format!("refused as pinned: {msg}"))
        }
        Ok(payload) => Err(format!(
            "SILENT PASS of the negative — the step succeeded: {payload}"
        )),
    }
}

// ── the op interpreter ─────────────────────────────────────────────────

fn record_crossing(case: &Case, egress: bool) -> Result<String, String> {
    let m = if egress {
        emit(&case.carrier, case.bytes.as_bytes())?
    } else {
        ingest(&case.carrier, case.bytes.as_bytes())?
    };
    check_str(
        m.direction.as_str(),
        case.expect.direction.as_deref(),
        "direction",
    )?;
    check_str(
        m.channel.as_str(),
        case.expect.channel.as_deref(),
        "channel",
    )?;
    Ok(format!(
        "recorded {} rev {} over {}",
        m.carrier,
        m.revision,
        &m.origin_digest[..12]
    ))
}

/// The shared write-order body: the hash is computed in memory BEFORE
/// any write (step 1), the artifact data lands on disk (step 2), the
/// sidecar `<path>.manifest.json` is written from the pre-computed
/// hash (step 3 — the №241 naming). The guard reads the sidecar back
/// and demands it pin the bytes ACTUALLY ON DISK (the №943 G1 form).
fn write_order_body(case: &Case, sidecar_digest: &str) -> Result<(String, String), String> {
    let dir = std::env::temp_dir();
    let data_path = dir.join(format!("c3-{}-data.bin", case.id));
    let sidecar_path = dir.join(format!("c3-{}-data.bin.manifest.json", case.id));
    let _ = std::fs::remove_file(&data_path);
    let _ = std::fs::remove_file(&sidecar_path);
    let cleaned = || {
        let _ = std::fs::remove_file(&data_path);
        let _ = std::fs::remove_file(&sidecar_path);
    };
    std::fs::write(&data_path, case.bytes.as_bytes())
        .map_err(|e| format!("the data write failed: {e}"))?;
    let json =
        tts_generation_sidecar_json(sidecar_digest, &case.provider, &case.model, &case.voice)?;
    std::fs::write(&sidecar_path, json.as_bytes())
        .map_err(|e| format!("the sidecar write failed: {e}"))?;
    let disk = std::fs::read(&data_path).map_err(|e| format!("the disk read failed: {e}"))?;
    let parsed = sidecar_parse_manifest(&json)?;
    let disk_digest = origin_digest(&disk);
    let verdict = if parsed.bytes_sha256 == disk_digest {
        Ok(format!(
            "the sidecar {} pins the bytes on disk",
            &parsed.bytes_sha256[..12]
        ))
    } else {
        Err(format!(
            "the sidecar bytes_sha256 {} does not agree with the bytes on disk ({}) — \
             the substituted digest refuses the artifact",
            parsed.bytes_sha256, disk_digest
        ))
    };
    cleaned();
    Ok((verdict?, sidecar_path.display().to_string()))
}

fn run_op(case: &Case) -> Result<String, String> {
    match case.op.as_str() {
        "boundary_record" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let m =
                ProvenanceManifest::build(&case.carrier, &digest, case.revision, case.recorded_at)?;
            check_str(
                m.channel.as_str(),
                case.expect.channel.as_deref(),
                "channel",
            )?;
            check_str(
                m.direction.as_str(),
                case.expect.direction.as_deref(),
                "direction",
            )?;
            // the row digest pins the row; the rebuild is deterministic
            let again =
                ProvenanceManifest::build(&case.carrier, &digest, case.revision, case.recorded_at)?;
            if again.record_digest != m.record_digest {
                return Err("the rebuild diverged — the record digest is not deterministic".into());
            }
            if m.record_digest != record_digest_of(&m) {
                return Err("the stored record digest is not the canonical row digest".into());
            }
            Ok(format!("recorded {} rev {}", m.carrier, m.revision))
        }
        "digest_form" => {
            let digest = origin_digest(case.bytes.as_bytes());
            if let Some(want) = &case.expect.digest_hex {
                if digest != *want {
                    return Err(format!(
                        "the origin digest {digest} diverges from the pinned {want}"
                    ));
                }
            }
            if !case.bytes_other.is_empty() && origin_digest(case.bytes_other.as_bytes()) == digest
            {
                return Err(
                    "the digest collided with different bytes — the byte identity is broken".into(),
                );
            }
            Ok(format!("digest {}", &digest[..12]))
        }
        "registry_closed" => {
            for pin in &case.carriers {
                let spec = carrier_spec(&pin.name).ok_or_else(|| {
                    format!(
                        "the registered carrier {} is missing from the registry",
                        pin.name
                    )
                })?;
                check_str(spec.channel.as_str(), Some(pin.channel.as_str()), "channel")?;
                check_str(
                    spec.direction.as_str(),
                    Some(pin.direction.as_str()),
                    "direction",
                )?;
            }
            for name in &case.absent {
                if carrier_spec(name).is_some() {
                    return Err(format!(
                        "SILENT PASS of the negative — the non-carrier {name} is in the closed registry"
                    ));
                }
            }
            if let Some(want) = case.expect.registry_size {
                if PROVENANCE_CARRIERS.len() != want {
                    return Err(format!(
                        "the registry carries {}, the case pins {want}",
                        PROVENANCE_CARRIERS.len()
                    ));
                }
            }
            Ok("the closed vocabulary holds".into())
        }
        "record_digest" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let m =
                ProvenanceManifest::build(&case.carrier, &digest, case.revision, case.recorded_at)?;
            let m2 = ProvenanceManifest::build(
                &case.carrier,
                &digest,
                case.revision2,
                case.recorded_at2,
            )?;
            if m.record_digest == m2.record_digest {
                return Err("the changed revision/recorded_at did not move the row digest".into());
            }
            let row = canonical_row(&m);
            if !row.starts_with("v1\u{1f}") {
                return Err(format!(
                    "the canonical row lost the v1 prefix/separator: {row:?}"
                ));
            }
            if m.record_digest != record_digest_of(&m) {
                return Err("the row digest is not the digest over the canonical row".into());
            }
            Ok("the record digest pins the row".into())
        }
        "verify_fresh" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let m =
                ProvenanceManifest::build(&case.carrier, &digest, case.revision, case.recorded_at)?;
            let observed = if case.bytes_other.is_empty() {
                case.bytes.as_bytes()
            } else {
                // the substituted bytes: the record does not vouch for them
                case.bytes_other.as_bytes()
            };
            m.verify_bytes(observed)?;
            Ok("the freshness rule holds".into())
        }
        "map_two_attestations" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let a = ProvenanceManifest::build(&case.carrier_a, &digest, 0, 100)?;
            let b = ProvenanceManifest::build(&case.carrier_b, &digest, 1, 101)?;
            let mut map = ProvenanceMap::new();
            map.append(a)?;
            map.append(b)?;
            let found = map.for_origin(&digest).len();
            if let Some(want) = case.expect.attestations {
                if found != want {
                    return Err(format!("the map vouches {found}, the case expects {want}"));
                }
            }
            Ok(format!("{found} attestations of the same bytes"))
        }
        "revision_monotone" => {
            let m = ingest(&case.carrier_ingress, case.bytes.as_bytes())?;
            let e = emit(&case.carrier_egress, case.bytes.as_bytes())?;
            if e.revision <= m.revision {
                return Err(format!(
                    "the revision went {} -> {} — the sequence is not monotone",
                    m.revision, e.revision
                ));
            }
            Ok(format!("revisions {} -> {}", m.revision, e.revision))
        }
        "ingress_records" => record_crossing(case, false),
        "egress_records" => record_crossing(case, true),
        "require_recorded" => {
            let m = ingest(&case.carrier, case.bytes.as_bytes())?;
            require(&m.origin_digest)?;
            Ok("the recorded crossing vouches for its digest".into())
        }
        "verify_origin_ok" => {
            let m = ingest(&case.carrier, case.bytes.as_bytes())?;
            let observed = if case.bytes_other.is_empty() {
                case.bytes.as_bytes()
            } else {
                case.bytes_other.as_bytes()
            };
            verify_origin(&m.origin_digest, observed)?;
            Ok("the record exists and the observed bytes re-hash to the pin".into())
        }
        "require_unrecorded" => {
            let digest = origin_digest(case.bytes.as_bytes());
            require(&digest).map(|_| "required".to_string())
        }
        "gate_emit" => gate_emit(&case.carrier, case.bytes.as_bytes())
            .map(|m| format!("gated {}", &m.record_digest[..12])),
        // №1150 (issue #2423, волна W-D — D4): the tri-state verify
        // surface of №1149 (ADR-0243 §4). The label: a REAL crossing's
        // record digest (`recorded: true` — the p30 marked-output
        // positive) or the case-carried one (EMPTY = the stripped-label
        // form of n78 — the artifact travels unlabeled).
        "verify_inbound" => {
            let bytes = case.bytes.as_bytes();
            let label = if case.recorded {
                ingest("write_file", bytes)?.record_digest
            } else {
                case.label.clone()
            };
            match verify_inbound(bytes, &label)? {
                ProvenanceVerdict::Ok if case.expect.verdict == "ok" => Ok(
                    "the marked output passes — the digest equality holds at the use site".into(),
                ),
                ProvenanceVerdict::Ok => Err(format!(
                    "SILENT PASS of the negative — the verify returned ok, the case pins {}",
                    case.expect.verdict
                )),
                v => Err(format!("{}: {}", v.word(), v.reason())),
            }
        }
        // №1150: the n79 sink gate — the unverified inbound bytes at
        // db_execute refuse BEFORE the side effect (the session registry
        // is reset around the case — the byte flag must not leak into
        // the sibling cases).
        "gate_unverified" => {
            let bytes = case.bytes.as_bytes();
            unverified_reset();
            note_unverified_bytes(bytes);
            let arg = crate::interpreter::values::Value::String(
                String::from_utf8_lossy(bytes).to_string(),
            );
            let outcome = gate_unverified("db_execute", &[arg]);
            unverified_reset();
            outcome.map(|_| {
                "the flagged bytes passed the db_execute gate — SILENT PASS".to_string()
            })
        }
        "map_duplicate" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let m = ProvenanceManifest::build(&case.carrier, &digest, 0, 100)?;
            let mut map = ProvenanceMap::new();
            map.append(m.clone())?;
            map.append(m).map(|_| "appended".to_string())
        }
        "malformed_digest" => {
            let mut refused = 0usize;
            for bad in &case.bad_digests {
                match ProvenanceManifest::build(&case.carrier, bad, 0, 100) {
                    Ok(_) => {
                        return Err(format!(
                            "SILENT PASS of the negative — the malformed digest {bad:?} built a row"
                        ))
                    }
                    Err(msg) => {
                        if let Some(code) = &case.expect.code {
                            if !msg.contains(code.as_str()) {
                                return Err(format!(
                                    "the malformed digest {bad:?} refused without the pinned code {code:?}: {msg:?}"
                                ));
                            }
                        }
                        refused += 1;
                    }
                }
            }
            Ok(format!("{refused} malformed digests refused"))
        }
        "sidecar_golden" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let json =
                tts_generation_sidecar_json(&digest, &case.provider, &case.model, &case.voice)?;
            let v: Json = serde_json::from_str(&json)
                .map_err(|e| format!("the sidecar JSON must parse: {e}"))?;
            check_json_str(&v, "kind", case.expect.kind.as_deref())?;
            check_json_str(&v, "origin", case.expect.origin.as_deref())?;
            check_json_str(&v, "conf", case.expect.conf.as_deref())?;
            check_json_str(&v, "provider", case.expect.provider.as_deref())?;
            check_json_str(&v, "model", case.expect.model.as_deref())?;
            check_json_str(&v, "voice", case.expect.voice.as_deref())?;
            if let Some(want) = case.expect.synthetic {
                let got = v
                    .get("synthetic")
                    .and_then(Json::as_bool)
                    .ok_or("the sidecar lost the synthetic marking")?;
                check_bool(got, Some(want), "synthetic")?;
            }
            if let Some(want) = &case.expect.digest_hex {
                let got = v
                    .get("bytes_sha256")
                    .and_then(Json::as_str)
                    .ok_or("the sidecar lost bytes_sha256")?;
                if got != want {
                    return Err(format!(
                        "the sidecar bytes_sha256 {got} diverges from the pinned {want}"
                    ));
                }
            }
            if let Some(true) = case.expect.pretty {
                if !json.contains('\n') {
                    return Err("the sidecar is not the pretty №241 JSON form".into());
                }
            }
            Ok("the generation-event sidecar golden holds".into())
        }
        "sidecar_read_base" => {
            let digest = origin_digest(case.bytes.as_bytes());
            let json =
                tts_generation_sidecar_json(&digest, &case.provider, &case.model, &case.voice)?;
            let base = sidecar_parse_manifest(&json)?;
            check_bool(base.synthetic, case.expect.synthetic, "synthetic")?;
            if let Some(want) = &case.expect.digest_hex {
                if base.bytes_sha256 != *want {
                    return Err(format!(
                        "the read-back digest {} diverges from the pinned {want}",
                        base.bytes_sha256
                    ));
                }
            }
            Ok("the 6-field base reads; the additive event fields are ignored".into())
        }
        "sidecar_conservative_default" => {
            let base = sidecar_parse_manifest(&case.manifest_json)?;
            check_bool(base.synthetic, case.expect.synthetic, "synthetic")?;
            Ok("the conservative read marks the unknown".into())
        }
        "store_entry_sha" => {
            let mut store = MediaStore::new();
            let kind = MediaKind::from_slug(&case.kind)?;
            let handle = store.insert(kind, case.bytes.as_bytes().to_vec(), public_label())?;
            let entry_sha = store.entry(handle)?.bytes_sha256.clone();
            if let Some(want) = &case.expect.digest_hex {
                if entry_sha != *want {
                    return Err(format!(
                        "the insert-time fact {entry_sha} diverges from the pinned {want}"
                    ));
                }
            }
            if entry_sha != origin_digest(case.bytes.as_bytes()) {
                return Err(
                    "the store's insert-time hash is not the shared SHA-256 vocabulary".into(),
                );
            }
            store.bind_origin(
                handle,
                case.origin_name.clone(),
                Conf::Public,
                &case.origin_kind,
            )?;
            let entry = store.entry(handle)?;
            if !entry.synthetic {
                return Err("the generation bind did not force the Art. 50 marking".into());
            }
            let bytes = store.materialize(handle)?;
            if bytes.as_slice() != case.bytes.as_bytes() {
                return Err("the materialized bytes diverge from the inserted bytes".into());
            }
            Ok("the store fact, the marking and the materialization agree".into())
        }
        "consistency_agree" => {
            let mut store = MediaStore::new();
            let kind = MediaKind::from_slug(&case.kind)?;
            let handle = store.insert(kind, case.bytes.as_bytes().to_vec(), public_label())?;
            let entry_sha = store.entry(handle)?.bytes_sha256.clone();
            let m = ProvenanceManifest::build("read_file", &entry_sha, 0, 100)?;
            let bytes = store.materialize(handle)?;
            m.verify_bytes(&bytes)?;
            Ok("the media facts and the shared-layer record agree".into())
        }
        "write_order" => {
            // step 1 — the hash computed IN MEMORY before any write
            let pre = origin_digest(case.bytes.as_bytes());
            let (verdict, _sidecar) = write_order_body(case, &pre)?;
            Ok(verdict)
        }
        "write_order_hash_mismatch" => {
            // the order broke: the sidecar built from the hash of OTHER
            // bytes than what landed on disk — the guard refuses
            let wrong = origin_digest(case.bytes_other.as_bytes());
            write_order_body(case, &wrong).map(|(verdict, _sidecar)| verdict)
        }
        "sidecar_digest_swap" => {
            let mut store = MediaStore::new();
            let kind = MediaKind::from_slug(&case.kind)?;
            let handle = store.insert(kind, case.bytes.as_bytes().to_vec(), public_label())?;
            let entry_sha = store.entry(handle)?.bytes_sha256.clone();
            let forged = MediaManifest {
                kind: kind.slug().to_string(),
                origin: "c3-forged-origin".to_string(),
                conf: "public".to_string(),
                bytes_sha256: origin_digest(case.bytes_other.as_bytes()),
                synthetic: false,
                timestamp: "2026-12-12T00:00:00Z".to_string(),
            };
            let json = manifest_sidecar_json(&forged)?;
            let parsed = sidecar_parse_manifest(&json)?;
            if parsed.bytes_sha256 == entry_sha {
                Ok("the sidecar agrees with the store".to_string())
            } else {
                Err(format!(
                    "the sidecar bytes_sha256 {} does not agree with the store's \
                     insert-time fact {} — the substituted digest refuses",
                    parsed.bytes_sha256, entry_sha
                ))
            }
        }
        "sidecar_parse" => {
            sidecar_parse_manifest(&case.manifest_json).map(|m| format!("parsed kind {}", m.kind))
        }
        "export_intoto" => {
            let pin = case
                .record
                .as_ref()
                .ok_or("case bug: the export_intoto op needs the record pin")?;
            let rec = LedgerRecord {
                seq: pin.seq,
                ts: pin.ts,
                kind: pin.kind.clone(),
                actor: pin.actor.clone(),
                action: pin.action.clone(),
                scope: pin.scope.clone(),
                args_hash: pin.args_hash.clone(),
                prev_hash: "0".repeat(64),
                new_pubkey: String::new(),
                key_id: "0123456789abcdef".to_string(),
                pubkey: "a".repeat(64),
                hash: "b".repeat(64),
                sig: "c".repeat(64),
            };
            let out = records_to_intoto(&[rec]);
            let line = out.trim_end();
            if line.contains('\n') {
                return Err("the export produced more than one line for one record".into());
            }
            let v: Json = serde_json::from_str(line)
                .map_err(|e| format!("the statement line must parse: {e}"))?;
            check_json_str(&v, "_type", case.expect.statement_type.as_deref())?;
            check_json_str(&v, "predicateType", case.expect.predicate_type.as_deref())?;
            let subject_digest = v
                .get("subject")
                .and_then(Json::as_array)
                .and_then(|a| a.first())
                .and_then(|s| s.get("digest"))
                .and_then(|d| d.get("sha256"))
                .and_then(Json::as_str)
                .ok_or("the statement lost the subject digest")?;
            if subject_digest != pin.args_hash {
                return Err(format!(
                    "the subject digest {subject_digest} diverges from the args_hash {}",
                    pin.args_hash
                ));
            }
            if let Some(fields) = &case.expect.native_fields {
                for f in fields {
                    if v.get("predicate").and_then(|p| p.get(f)).is_none() {
                        return Err(format!("the native field {f} did not survive the export"));
                    }
                }
            }
            Ok("the in-toto statement layout holds".into())
        }
        other => Err(format!("case bug: the unknown op {other}")),
    }
}

fn run_case(case: &Case) -> Result<String, String> {
    // The op body's refusals — INCLUDING the early `?` returns inside an
    // arm — land in `outcome`: the negative-verdict tail must see EVERY
    // refusal to check the pinned code (an early function return would
    // bypass the SILENT PASS check and mark the correct refusal a fail).
    let outcome = run_op(case);
    // The error-verdict cases flow through the refusal check; the
    // malformed_digest op is the multi-refusal exception — it checks
    // EVERY digest inline (a per-digest SILENT PASS returns Err inside
    // the op) and reports its own count.
    if case.expect.verdict == "error" && case.op != "malformed_digest" {
        refusal_check(case, outcome)
    } else {
        outcome.map_err(|e| format!("the case refuses: {e}"))
    }
}

// ── the battery driver ─────────────────────────────────────────────────

fn case_files(dir: &Path) -> Vec<std::path::PathBuf> {
    let mut files: Vec<std::path::PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("the conformance dir {} must exist: {e}", dir.display()))
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|x| x.to_str()) == Some("yaml"))
        .collect();
    files.sort();
    files
}

#[test]
fn n1090_conformance_provenance_battery() {
    // the process-global store starts clean (the test-harness seam —
    // a serve process never calls this)
    store_reset();
    let base = Path::new("conformance/provenance");
    let mut failures: Vec<String> = Vec::new();
    let mut total = 0usize;
    let mut negatives = 0usize;
    for sub in ["cases", "negative"] {
        for path in case_files(&base.join(sub)) {
            let raw = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("the case {} must read: {e}", path.display()));
            let case: Case = serde_yaml::from_str(&raw)
                .unwrap_or_else(|e| panic!("the case {} must parse: {e}", path.display()));
            total += 1;
            if case.expect.verdict == "error" {
                negatives += 1;
            }
            if let Err(why) = run_case(&case) {
                failures.push(format!("[{}] {}: {}", sub, case.id, why));
            }
        }
    }
    // the only-up case counter: the battery must reach the recorded
    // goal (35 — the №1150 wave added n78/n79/p30 to the №1090 base of
    // 32) — the README carries the same number; a deletion is a red,
    // never a silent shrink
    assert!(
        total >= 35,
        "the battery shrank below the recorded goal: {total} < 35 cases"
    );
    // №1150 + the red-team pass (red-team-2026-12-25-n1149-n1150, p17/
    // p18): the FLOOR GAME is closed — the count alone can be kept green
    // by deleting real base cases and backfilling hollow ones. The 32
    // BASE case files of the №1090 set are pinned BY THEIR RECORDED
    // PREFIXES (001–020 in `cases/`, 021–032 in `negative/`); the three
    // №1150 cases are pinned by their full filenames. A deletion turns
    // this battery red even when the count stays 35.
    for n in 1..=32 {
        let prefix = format!("{n:03}");
        let dir = if n <= 20 { "cases" } else { "negative" };
        let hit = std::fs::read_dir(base.join(dir))
            .expect("the conformance dir must exist")
            .filter_map(|e| e.ok())
            .any(|e| e.file_name().to_string_lossy().starts_with(&prefix));
        assert!(
            hit,
            "the base case {dir}/{prefix}-* is gone — the floor game (the red-team \
             p17/p18 shape) is a red: the №1090 set is only-up BY NAME, not only-up by count"
        );
    }
    for (name, dir) in [
        ("033-p30-marked-output.yaml", "cases"),
        ("034-neg-provenance-stripped.yaml", "negative"),
        ("035-neg-unverified-inbound-to-sink.yaml", "negative"),
    ] {
        assert!(
            base.join(dir).join(name).exists(),
            "the №1150 case {dir}/{name} is gone — a red (the set is only-up by name)"
        );
    }
    if !failures.is_empty() {
        panic!(
            "the conformance battery FAILED ({} of {} cases):\n{}",
            failures.len(),
            total,
            failures.join("\n")
        );
    }
    eprintln!(
        "n1090 conformance/provenance: {total} cases green ({negatives} negatives — every one refused, none silent)"
    );
}
