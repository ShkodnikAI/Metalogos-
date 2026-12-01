//! Unified media builtins (Наряд №331, ADR-0162).
//!
//! Лекало: the vision family (`src/builtins/vision.rs`) — the interpreter
//! and the VM each hold their own `MediaStore` and route through these
//! shared dispatch functions (state-carrying interception before the
//! generic registry fallback; the `spec!` stubs below are last-resort
//! handlers + the arity/type contract for LSP and checks).
//!
//! Byte-egress discipline (ADR-0162 §2.5): the ONLY byte path out of the
//! store is `media_save` — a classified Sink. Compile-time, the №325
//! sink-clearance gate refuses private-labelled handles (`private-egress`
//! when the data's static label is non-public); at runtime the backstop
//! refuses materializing a non-public entry (the №320 static+runtime
//! split). File writes go through the io sandbox (№252/№254 — loud
//! `SANDBOX_VIOLATION`).

use crate::interpreter::Value;
use crate::labels::{Integrity, Label};
use crate::media::{parse_sensitivity, MediaHandle, MediaKind, MediaStore};

/// Extract a media handle argument (loud type errors).
fn expect_media_handle(fn_name: &str, args: &[Value], idx: usize) -> Result<MediaHandle, String> {
    match args.get(idx) {
        Some(Value::Media(h)) => Ok(*h),
        Some(other) => Err(format!(
            "{}: argument {} must be a media handle (Image/Audio/VideoFrame/VideoSegment), got {}",
            fn_name,
            idx + 1,
            other.type_name()
        )),
        None => Err(format!("{}: missing argument {}", fn_name, idx + 1)),
    }
}

/// Extract a String argument (loud type errors).
fn expect_string(fn_name: &str, args: &[Value], idx: usize) -> Result<String, String> {
    match args.get(idx) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Err(format!(
            "{}: argument {} must be a String, got {}",
            fn_name,
            idx + 1,
            other.type_name()
        )),
        None => Err(format!("{}: missing argument {}", fn_name, idx + 1)),
    }
}

/// Shared body of the four `media_store_*` builtins (ADR-0162 §2.2/§2.3):
/// validate the declared sensitivity loudly, build the entry label
/// (declared conf, trusted integrity, empty consent scope — the static
/// lattice tracks the FULL label through №323 flow; this declared conf
/// drives at-rest sealing + the runtime backstop), insert into the store.
pub fn media_store_dispatch(
    store: &mut MediaStore,
    kind: MediaKind,
    args: &[Value],
) -> Result<Value, String> {
    let fn_name = match kind {
        MediaKind::Image => "media_store_image",
        MediaKind::Audio => "media_store_audio",
        MediaKind::VideoFrame => "media_store_video_frame",
        MediaKind::VideoSegment => "media_store_video_segment",
    };
    if args.len() != 2 {
        return Err(format!(
            "{}: expects 2 arguments (data, sensitivity), got {}",
            fn_name,
            args.len()
        ));
    }
    let data = expect_string(fn_name, args, 0)?;
    let sensitivity = expect_string(fn_name, args, 1)?;
    let conf = parse_sensitivity(&sensitivity).map_err(|e| format!("{}: {}", fn_name, e))?;
    let label = Label {
        user: Default::default(),
        conf,
        integrity: Integrity::Trusted,
        consent: Default::default(),
    };
    let handle = store.insert(kind, data.into_bytes(), label)?;
    Ok(Value::Media(handle))
}

/// `media_save(handle, path[, token])` — the sanctioned materialization sink
/// (ADR-0162 §2.5). Runtime backstop: non-public entries are refused
/// unless the №387 likeness credential is presented — a third argument
/// carrying a registry-issued `LikenessToken` (the static layer already
/// restricts the token path to camera/likeness origins; the runtime
/// verifies the credential itself is real). Writes through the io
/// sandbox (ForWrite, loud violations).
pub fn media_save_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let fn_name = "media_save";
    if args.len() != 2 && args.len() != 3 {
        return Err(format!(
            "{}: expects 2..3 arguments (handle, path[, likeness_token]), got {}",
            fn_name,
            args.len()
        ));
    }
    let handle = expect_media_handle(fn_name, args, 0)?;
    let path = expect_string(fn_name, args, 1)?;
    let entry = store.entry(handle)?;
    if entry.label.conf != crate::labels::Conf::Public {
        // №397 (kitchen-camera e2e): quarantine never materializes (the
        // static twin: poisoned clears every sink, ADR-0154 §2.1) — no
        // credential lifts it, the likeness path included.
        if entry.label.conf == crate::labels::Conf::Poisoned {
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_MEDIA_SEALED_EGRESS,
                format!(
                    "{} is quarantined (consent revoked) — poisoned media materializes through no sink (ADR-0154 §2.1)",
                    handle
                ),
            ));
        }
        // №387: the likeness credential — the third argument must be a
        // registry-issued LikenessToken. A String (or any other value)
        // in the credential position is a LOUD type refusal: a token
        // cannot be forged from text (the P1-7 unforgeability contract).
        let cred_ok = match args.get(2) {
            Some(Value::Likeness(h)) => h.is_issued()?,
            Some(other) => {
                return Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_MEDIA_SEALED_EGRESS,
                    format!(
                        "the likeness credential must be a LikenessToken (a String can never occupy a token position), got {}",
                        other.type_name()
                    ),
                ))
            }
            None => false,
        };
        // №397: the consent credential — consent_grant recorded the
        // scope ON THE ENTRY (consent_grant_dispatch), so a consented
        // entry materializes. This is the runtime twin of the static
        // consented-egress rule (the №387 audit accepts a non-empty
        // consent scope): before it, a consent-clean compile was sealed
        // at runtime — the layers disagreed and the kitchen-camera e2e
        // could not run end to end.
        let consented = !entry.label.consent.is_empty();
        if !cred_ok && !consented {
            // №385: stamped via the shared `coded_error` — the marker was
            // `MEDIA_SEALED_EGRESS: …` before naryad №385 and is now the
            // uniform `[CODE] ` origin-stamp format the try classifier reads.
            return Err(crate::interpreter::values::coded_error(
                crate::interpreter::values::CODE_MEDIA_SEALED_EGRESS,
                format!(
                    "{} carries declared sensitivity '{}' — private/consented \
                     media is sealed at rest and cannot be materialized without a \
                     likeness credential or an in-force consent grant (№325 sink \
                     clearance + №387: bind `likeness_verify(likeness_challenge(<subject>), …)` \
                     and pass the token, or extend the scope with `consent_grant`; \
                     ADR-0162 §2.5 / ADR-0149 D1 / №397 runtime consent)",
                    handle,
                    entry.label.conf.as_str()
                ),
            ));
        }
    }
    let bytes = store.materialize(handle)?;
    // №131 (ForWrite) + №252/№254: sandbox violations are LOUD here —
    // they are programmer errors, not environmental failures.
    let safe_path =
        crate::builtins::io::sandbox_path_ex(&path, crate::builtins::io::SandboxMode::ForWrite)
            .map_err(crate::builtins::io::sandbox_violation)?;
    // №475 (issue #723): the egress write is GATED — the hard write-deny
    // (no media_save onto app.mlog/.env) + the deny-list with the
    // allowlist crane + the serve data-dir containment.
    crate::fs_gate::precheck_write_raw(&path, fn_name)?;
    crate::fs_gate::gate_write_resolved(&path, &safe_path, fn_name)?;
    if let Some(parent) = safe_path.parent() {
        // №500: parent prep on an already-gated safe_path (the media
        // store's own dir plumbing).
        #[allow(clippy::disallowed_methods)]
        let _ = std::fs::create_dir_all(parent); // best-effort, as write_file
    }
    let mut file = crate::builtins::io::open_sandbox_write(&safe_path, false)
        .map_err(crate::builtins::io::sandbox_violation)?;
    std::io::Write::write_all(&mut file, bytes.as_slice())
        .map_err(|e| format!("{}: write to {}: {}", fn_name, path, e))?;
    // №337 (ADR-0166 §2.2): the sidecar manifest is part of the SINK —
    // the №241 continuity (the same-named `<path>.manifest.json` the
    // vision export writes). Built from the ENTRY's manifest facts, so
    // the origin chain (№332) and the C2PA record cannot disagree. A
    // failed sidecar write is a LOUD error — a manifest-less media
    // egress cannot happen through media_save.
    let sidecar_path = safe_path.with_extension(format!(
        "{}.manifest.json",
        safe_path
            .extension()
            .map(|e| e.to_string_lossy().to_string())
            .unwrap_or_default()
    ));
    let manifest = crate::media::MediaManifest {
        kind: entry.kind.slug().to_string(),
        origin: entry.origin.clone().unwrap_or_default(),
        conf: entry.label.conf.as_str().to_string(),
        bytes_sha256: entry.bytes_sha256.clone(),
        synthetic: entry.synthetic,
        timestamp: chrono::Utc::now().to_rfc3339(),
    };
    let json = crate::media::manifest_sidecar_json(&manifest)?;
    // №475: the derived sidecar goes through the same gate (the resolved
    // sidecar sits next to the gated main file; the name re-check keeps
    // the symlink-proof posture).
    let sidecar_name = sidecar_path
        .file_name()
        .map(|n| n.to_string_lossy().to_string())
        .unwrap_or_else(|| "media.manifest.json".to_string());
    crate::fs_gate::gate_write_resolved(&sidecar_name, &sidecar_path, fn_name)?;
    let mut sidecar = crate::builtins::io::open_sandbox_write(&sidecar_path, false)
        .map_err(crate::builtins::io::sandbox_violation)?;
    std::io::Write::write_all(&mut sidecar, json.as_bytes())
        .map_err(|e| format!("{}: write sidecar {}: {}", fn_name, path, e))?;
    Ok(Value::String(path))
}

/// `media_manifest(handle)` — the in-program provenance read (№337,
/// ADR-0166 §2.4): `Struct { kind, origin, conf, synthetic, bytes_sha256,
/// refs, sealed }` WITHOUT materializing bytes (the hash is the
/// entry-level insert-time fact).
pub fn media_manifest_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let fn_name = "media_manifest";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (handle), got {}",
            fn_name,
            args.len()
        ));
    }
    let handle = expect_media_handle(fn_name, args, 0)?;
    let entry = store.entry(handle)?;
    let mut fields = std::collections::HashMap::new();
    fields.insert(
        "kind".to_string(),
        Value::String(entry.kind.slug().to_string()),
    );
    fields.insert(
        "origin".to_string(),
        Value::String(entry.origin.clone().unwrap_or_default()),
    );
    fields.insert(
        "conf".to_string(),
        Value::String(entry.label.conf.as_str().to_string()),
    );
    fields.insert("synthetic".to_string(), Value::Bool(entry.synthetic));
    fields.insert(
        "bytes_sha256".to_string(),
        Value::String(entry.bytes_sha256.clone()),
    );
    fields.insert("refs".to_string(), Value::Float(entry.refs as f64));
    fields.insert(
        "sealed".to_string(),
        Value::Bool(matches!(
            entry.payload,
            crate::media::MediaPayload::Sealed(_)
        )),
    );
    Ok(Value::Struct {
        type_name: "MediaManifest".to_string(),
        fields,
    })
}

/// `media_manifest_read(path)` — the sidecar READ path (№337, ADR-0166
/// §2.4): parses a `<...>.manifest.json` from the sandbox and returns
/// the same struct shape as media_manifest. Missing/empty/corrupt
/// manifests are LOUD errors (№320 posture); a manifest without
/// `synthetic` reads TRUE (conservative, unknown ⇒ marked). Stateless —
/// a plain registry builtin.
pub(crate) fn builtin_media_manifest_read(args: &[Value]) -> Result<Value, String> {
    let fn_name = "media_manifest_read";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (path), got {}",
            fn_name,
            args.len()
        ));
    }
    let path = expect_string(fn_name, args, 0)?;
    // №254 outcome split with the №337 posture: a MISSING sidecar is a
    // loud provenance refusal (not a sandbox violation, not a soft
    // failure — "вход без манифеста" is exactly what the read path
    // surfaces); textual violations (absolute path, `..`) stay loud
    // SANDBOX_VIOLATION.
    let safe_path = match crate::builtins::io::sandbox_path(&path) {
        Ok(p) => p,
        Err(e) => {
            if crate::builtins::io::sandbox_path_missing(&path) {
                return Err(format!(
                    "{}: cannot read sidecar '{}': no such file — provenance you \
                     cannot read is refused, never defaulted (№320 posture)",
                    fn_name, path
                ));
            }
            return Err(crate::builtins::io::sandbox_violation(e));
        }
    };
    // №475: the read goes through the facade handle (io::Read, not the
    // raw std::fs::read_to_string).
    let mut sidecar_file = crate::fs_gate::open_gated(&safe_path).map_err(|e| {
        format!(
            "{}: cannot read sidecar '{}': {} — provenance you cannot read is \
             refused, never defaulted (№320 posture)",
            fn_name, path, e
        )
    })?;
    use std::io::Read;
    let mut json = String::new();
    sidecar_file.read_to_string(&mut json).map_err(|e| {
        format!(
            "{}: cannot read sidecar '{}': {} — provenance you cannot read is \
                 refused, never defaulted (№320 posture)",
            fn_name, path, e
        )
    })?;
    let manifest = crate::media::sidecar_parse_manifest(&json)?;
    let mut fields = std::collections::HashMap::new();
    fields.insert("kind".to_string(), Value::String(manifest.kind));
    fields.insert("origin".to_string(), Value::String(manifest.origin));
    fields.insert("conf".to_string(), Value::String(manifest.conf));
    fields.insert("synthetic".to_string(), Value::Bool(manifest.synthetic));
    fields.insert(
        "bytes_sha256".to_string(),
        Value::String(manifest.bytes_sha256),
    );
    fields.insert("timestamp".to_string(), Value::String(manifest.timestamp));
    Ok(Value::Struct {
        type_name: "MediaManifest".to_string(),
        fields,
    })
}

/// `media_retain(handle)` — refcount +1 (ADR-0162 §2.4); returns the
/// same handle (chainable).
pub fn media_retain_dispatch(store: &mut MediaStore, args: &[Value]) -> Result<Value, String> {
    let handle = expect_media_handle("media_retain", args, 0)?;
    store.retain(handle)?;
    Ok(Value::Media(handle))
}

/// `media_release(handle)` — refcount −1; 0 evicts the entry (sealed
/// bytes zeroized). Returns the remaining refcount as a Float.
pub fn media_release_dispatch(store: &mut MediaStore, args: &[Value]) -> Result<Value, String> {
    let handle = expect_media_handle("media_release", args, 0)?;
    let refs = store.release(handle)?;
    Ok(Value::Float(refs as f64))
}

/// `media_meta(handle)` — store metadata WITHOUT materializing bytes:
/// `Struct { kind: String, conf: String, refs: Float, sealed: Bool }`.
pub fn media_meta_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let handle = expect_media_handle("media_meta", args, 0)?;
    let entry = store.entry(handle)?;
    let mut fields = std::collections::HashMap::new();
    fields.insert(
        "kind".to_string(),
        Value::String(entry.kind.slug().to_string()),
    );
    fields.insert(
        "conf".to_string(),
        Value::String(entry.label.conf.as_str().to_string()),
    );
    fields.insert("refs".to_string(), Value::Float(entry.refs as f64));
    fields.insert(
        "sealed".to_string(),
        Value::Bool(matches!(
            entry.payload,
            crate::media::MediaPayload::Sealed(_)
        )),
    );
    // №332 (ADR-0164): the bound origin name — the provenance of the
    // handle, observable WITHOUT materializing bytes. Empty string when
    // the entry was constructed unbound (pre-№332 store API surface).
    fields.insert(
        "origin".to_string(),
        Value::String(entry.origin.clone().unwrap_or_default()),
    );
    Ok(Value::Struct {
        type_name: "MediaMeta".to_string(),
        fields,
    })
}

/// Runtime shape of a declared origin for the dispatch layer (extracted
/// from the compiled declaration; conf re-validated loudly).
fn runtime_origin(
    origins: &std::collections::HashMap<String, crate::bytecode::CompiledOriginDecl>,
    fn_name: &str,
    name: &str,
) -> Result<(String, MediaKind, crate::labels::Conf, Option<String>), String> {
    let decl = origins.get(name).ok_or_else(|| {
        format!(
            "{}: unknown origin '{}' (no `origin` declaration in this program)",
            fn_name, name
        )
    })?;
    let conf =
        parse_sensitivity(&decl.conf).map_err(|e| format!("origin '{}': {}", decl.name, e))?;
    let media =
        MediaKind::from_slug(&decl.media).map_err(|e| format!("origin '{}': {}", decl.name, e))?;
    Ok((decl.kind.clone(), media, conf, decl.path.clone()))
}

/// `media_source_capture(origin_name)` — the HandleSource runtime
/// (№332, ADR-0164): resolves the declared origin and captures through
/// the store. `kind: file` reads the sandboxed path (loud on missing
/// files); `kind: likeness` is file-backed in MVP too (№387 — the same
/// sandbox discipline, the likeness ritual gates the EGRESS side);
/// `kind: camera` is a loud PARKED boundary (real capture
/// hardware does not exist in this environment — №294 class); the
/// STATIC origin chain is unaffected (compile-time denies still hold).
pub fn media_source_capture_dispatch(
    store: &mut MediaStore,
    origins: &std::collections::HashMap<String, crate::bytecode::CompiledOriginDecl>,
    args: &[Value],
) -> Result<Value, String> {
    let fn_name = "media_source_capture";
    if args.len() != 1 {
        return Err(format!(
            "{}: expects 1 argument (origin name), got {}",
            fn_name,
            args.len()
        ));
    }
    let name = expect_string(fn_name, args, 0)?;
    let (kind, media, conf, path) = runtime_origin(origins, fn_name, &name)?;
    match kind.as_str() {
        // №387: likeness origins are file-backed in MVP (path required
        // at declaration) — the ritual gates the egress side, not capture.
        "file" | "likeness" => {
            let path = path.ok_or_else(|| {
                format!("{}: origin '{}' (file) has no path", fn_name, name)
            })?;
            // №131/№252/№254: sandboxed read, loud violations, missing
            // file classified loudly (the capture source MUST exist).
            // №475: through the facade — the full ingest gate (deny-list,
            // serve containment) on top of the sandbox.
            let bytes = crate::fs_gate::read_bytes(&path, fn_name).map_err(|e| {
                format!(
                    "{}: cannot capture from '{}' ({}): {}",
                    fn_name, name, path, e
                )
            })?;
            let handle = store.insert(
                media,
                bytes,
                Label { user: Default::default(),
                    conf,
                    integrity: crate::labels::Integrity::Trusted,
                    consent: Default::default(),
                },
            )?;
            store.bind_origin(handle, name.clone(), conf, &kind)?;
            Ok(Value::Media(handle))
        }
        "camera" => Err(format!(
            "{}: camera capture for origin '{}' is a PARKED boundary (real capture hardware does not exist in this environment; №294 class) — use a file-backed origin for end-to-end runs; the static origin chain is unaffected (compile-time denies still hold)",
            fn_name, name
        )),
        other => Err(format!(
            "{}: origin '{}' has kind '{}' — source capture requires camera | file",
            fn_name, name, other
        )),
    }
}

/// `media_bind_origin(origin_name, handle)` — the ProvBind runtime
/// (№332, ADR-0164): binds the store entry's origin and joins the
/// declared origin conf into the entry label (re-sealing when a public
/// entry becomes non-public). The handle value passes through unchanged.
pub fn media_bind_origin_dispatch(
    store: &mut MediaStore,
    origins: &std::collections::HashMap<String, crate::bytecode::CompiledOriginDecl>,
    args: &[Value],
) -> Result<Value, String> {
    let fn_name = "media_bind_origin";
    if args.len() != 2 {
        return Err(format!(
            "{}: expects 2 arguments (origin name, handle), got {}",
            fn_name,
            args.len()
        ));
    }
    let name = expect_string(fn_name, args, 0)?;
    let handle = expect_media_handle(fn_name, args, 1)?;
    let (kind, _, conf, _) = runtime_origin(origins, fn_name, &name)?;
    // №337 (ADR-0166 §2.3): the declared kind drives the Art. 50 marking
    // — a generation bind FORCES synthetic: true on the bound entry.
    store.bind_origin(handle, name, conf, &kind)?;
    Ok(Value::Media(handle))
}

// ── №599 (ADR-0182 §3.3 step 1): the Image media-input bridge ────────
//
// `vision_understand(image, …)` and `ocr_extract(image, …)` gain a SECOND
// input form (the №493 multi-form overload posture): argument 1 may be an
// `Image` media handle — materialized through the store's SANCTIONED read
// path (`MediaStore::materialize` — lazy, sealed entries decrypt only
// inside the sanctioned consumer) and fed to the SAME stateless call body
// the String form uses (one body per builtin over the shared registry —
// ADR-0163's marshaling split; the golden behavior of the String forms is
// untouched). The call is PROCESSING, not byte egress (the Voice
// precedent): no likeness/consent credential is required here — the
// handle's static label joins the RESULT's label through the existing
// №323 inference (private image in → private description out) and the
// №325 sink gate keeps governing every real egress. Any OTHER media kind
// is a LOUD fail-closed refusal.

/// Resolve the `image` argument of the two image-consuming backend
/// builtins (№599). The String form passes through untouched (the golden
/// path); the `MediaHandle::Image` form materializes through the store
/// and is replaced by the payload string; any other media kind refuses
/// loudly (fail-closed). The store's own "unknown handle" error surfaces
/// for evicted/never-stored handles.
fn resolve_image_input(
    fn_name: &str,
    store: &MediaStore,
    args: &[Value],
) -> Result<Vec<Value>, String> {
    let Some(Value::Media(handle)) = args.first() else {
        // String form (or an arity error the call body owns) — unchanged.
        return Ok(args.to_vec());
    };
    // Fail-closed on a foreign kind: the handle TYPE is the language-level
    // truth (an Audio handle can never name an Image entry through a
    // sanctioned construction).
    if handle.kind() != crate::media::MediaKind::Image {
        return Err(format!(
            "{}: image input must be an Image handle (or a String payload reference), got {} {} — \
             the Audio/VideoFrame inputs join in the following naryads of the ADR-0182 line (№600+)",
            fn_name,
            handle.kind().type_name(),
            handle
        ));
    }
    // Defense-in-depth: the entry behind the handle must be an Image
    // entry too (a direct store misuse cannot launder through the
    // sanctioned read path).
    let entry_kind = store.entry(*handle)?.kind;
    if entry_kind != crate::media::MediaKind::Image {
        return Err(format!(
            "{}: media entry behind {} is kind '{}', not image — refusing loudly (fail-closed, №599)",
            fn_name,
            handle,
            entry_kind.slug()
        ));
    }
    // The sanctioned read path (lazy; decryption only inside the
    // sanctioned consumer). The store's language-level constructions
    // (`media_store_*`) carry String payloads, so the UTF-8 conversion
    // succeeds for every sanctioned program; a non-UTF-8 payload (only
    // reachable through the direct Rust store API) is a LOUD refusal —
    // never a silent lossy rewrite.
    let bytes = store.materialize(*handle)?;
    let payload = String::from_utf8(bytes.to_vec()).map_err(|_| {
        format!(
            "{}: the payload of {} is not valid UTF-8 text — the sanctioned \
             media constructions carry String payloads only; binary media \
             ingestion is the real-inference path (PARKED by hardware, №294)",
            fn_name, handle
        )
    })?;
    let mut resolved = args.to_vec();
    resolved[0] = Value::String(payload);
    Ok(resolved)
}

/// `vision_understand(image, prompt?, model?)` — the store-backed input
/// bridge (№599): resolves the Image-handle form through the store, then
/// runs the stateless call body (the SSOT of the call contract). The
/// String form routes through unchanged — the golden surface is shared.
pub fn vision_understand_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let args = resolve_image_input("vision_understand", store, args)?;
    crate::vision::understand::builtin_vision_understand(&args)
}

/// `ocr_extract(image, lang?, model?)` — the store-backed input bridge
/// (№599): the ocr twin of `vision_understand_dispatch` (one body per
/// builtin, both backends route here).
pub fn ocr_extract_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let args = resolve_image_input("ocr_extract", store, args)?;
    crate::vision::ocr::builtin_ocr_extract(&args)
}

// ── №938 (ADR-0182 §3.3 step 2): the Audio media-input bridge ─────────
//
// `stt_transcribe(audio, …)` and `omni_ask(prompt, media?, …)` gain the
// Audio-handle input form (the №493 multi-form overload posture — the
// №599 step-1 architecton verbatim): argument 1 of `stt_transcribe` and
// the OPTIONAL media argument (argument 2) of `omni_ask` may be an
// `Audio` media handle — materialized through the store's SANCTIONED
// read path (`MediaStore::materialize` — lazy, sealed entries decrypt
// only inside the sanctioned consumer) and fed to the SAME stateless
// call body the String form uses (one body per builtin over the shared
// registry — ADR-0163's marshaling split; the golden behavior of the
// String forms is untouched). The call is PROCESSING, not byte egress
// (the Voice precedent): no likeness/consent credential is required
// here — the handle's static label joins the RESULT's label through the
// existing №323 inference (private audio in → private transcript out)
// and the №325 sink gate keeps governing every real egress. Any OTHER
// media kind is a LOUD fail-closed refusal.

/// Loud fail-closed refusal for a foreign media kind on the Audio bridge
/// (№938) — the Audio twin of the №599 image refusal. The handle TYPE is
/// the language-level truth: an Image handle can never name an Audio
/// entry through a sanctioned construction.
fn audio_kind_refusal(fn_name: &str, arg_role: &str, handle: crate::media::MediaHandle) -> String {
    format!(
        "{}: {} must be an Audio handle (or a String payload reference), got {} {} — \
         the Image input is the vision builtins' surface (№599); the VideoFrame input \
         joins in the following naryad of the ADR-0182 line (№939)",
        fn_name,
        arg_role,
        handle.kind().type_name(),
        handle
    )
}

/// Materialize an `Audio` handle through the sanctioned read path and
/// replace the argument at `idx` with the payload string (№938). The
/// defense-in-depth entry-kind check refuses a forged Audio-typed handle
/// naming a non-Audio entry (a direct store misuse cannot launder); the
/// UTF-8 posture is the №599 one (the sanctioned constructions carry
/// String payloads; a non-UTF-8 payload is a LOUD refusal, never a
/// silent lossy rewrite).
fn materialize_audio_arg(
    fn_name: &str,
    store: &MediaStore,
    handle: crate::media::MediaHandle,
    args: &[Value],
    idx: usize,
) -> Result<Vec<Value>, String> {
    // Defense-in-depth: the entry behind the handle must be an Audio
    // entry too.
    let entry_kind = store.entry(handle)?.kind;
    if entry_kind != crate::media::MediaKind::Audio {
        return Err(format!(
            "{}: media entry behind {} is kind '{}', not audio — refusing loudly \
             (fail-closed, №938)",
            fn_name,
            handle,
            entry_kind.slug()
        ));
    }
    let bytes = store.materialize(handle)?;
    let payload = String::from_utf8(bytes.to_vec()).map_err(|_| {
        format!(
            "{}: the payload of {} is not valid UTF-8 text — the sanctioned \
             media constructions carry String payloads only; binary media \
             ingestion is the real-inference path (PARKED by hardware, №294)",
            fn_name, handle
        )
    })?;
    let mut resolved = args.to_vec();
    resolved[idx] = Value::String(payload);
    Ok(resolved)
}

/// Resolve the `audio` argument (the first argument) of `stt_transcribe`
/// (№938). The String form passes through untouched (the golden path);
/// the `MediaHandle::Audio` form materializes through the store; any
/// other media kind refuses loudly (fail-closed). The store's own
/// "unknown handle" error surfaces for evicted/never-stored handles.
fn resolve_stt_audio_input(
    fn_name: &str,
    store: &MediaStore,
    args: &[Value],
) -> Result<Vec<Value>, String> {
    let Some(Value::Media(handle)) = args.first() else {
        // String form (or an arity error the call body owns) — unchanged.
        return Ok(args.to_vec());
    };
    if handle.kind() != crate::media::MediaKind::Audio {
        return Err(audio_kind_refusal(fn_name, "audio input", *handle));
    }
    materialize_audio_arg(fn_name, store, *handle, args, 0)
}

/// Resolve the OPTIONAL media argument (the second argument, store
/// index 1) of `omni_ask` (№938). Absent or String — unchanged; an
/// `Audio` handle materializes through the store; any other media kind
/// refuses loudly (fail-closed).
fn resolve_omni_media_input(
    fn_name: &str,
    store: &MediaStore,
    args: &[Value],
) -> Result<Vec<Value>, String> {
    let Some(Value::Media(handle)) = args.get(1) else {
        // No media argument, the String media form, or a prompt-type
        // error the call body owns — unchanged.
        return Ok(args.to_vec());
    };
    if handle.kind() != crate::media::MediaKind::Audio {
        return Err(audio_kind_refusal(fn_name, "media input", *handle));
    }
    materialize_audio_arg(fn_name, store, *handle, args, 1)
}

/// `stt_transcribe(audio, model?)` — the store-backed input bridge
/// (№938): resolves the Audio-handle form through the store, then runs
/// the stateless call body (the SSOT of the call contract). The String
/// form routes through unchanged — the golden surface is shared.
pub fn stt_transcribe_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let args = resolve_stt_audio_input("stt_transcribe", store, args)?;
    crate::voice::backend::builtin_stt_transcribe(&args)
}

/// `omni_ask(prompt, media?, model?)` — the store-backed input bridge
/// (№938): the omni twin of `stt_transcribe_dispatch` (one body per
/// builtin, both backends route here); only the OPTIONAL media argument
/// accepts the handle form.
pub fn omni_ask_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let args = resolve_omni_media_input("omni_ask", store, args)?;
    crate::voice::backend::builtin_omni_ask(&args)
}

// ── №939 (ADR-0182 §3.3 step 3) + №945 (ADR-0182 §7.3): the video
// media-input bridge ──────────────────────────────────────────────────
//
// `video_understand(segment, …)` accepts the handle input forms (the
// №493 multi-form overload posture — the №599/№938 step architecton
// verbatim): argument 1 may be a
// `Value::Media(MediaHandle::VideoFrame(_))` (№939) or a
// `Value::Media(MediaHandle::VideoSegment(_))` (№945 — the
// consumer-path completion, ADR-0182 §7.3: the handle family's fourth
// member joins the backend-input line, the §13.4 2.1 line closes) —
// materialized through the store's SANCTIONED read path and fed to the
// SAME stateless call body the String form uses (one body per builtin
// over the shared registry; the golden behavior of the String form is
// untouched — the №706 mock golden and the №697 real-path posture
// included, and the №939 VideoFrame goldens are untouched). The call is
// PROCESSING, not byte egress: the handle's static label joins the
// RESULT's label through the existing №323 inference (private segment
// in → private description out, the same carrier both twins ride) and
// the №325 sink gate keeps governing every real egress. Any OTHER media
// kind is a LOUD fail-closed refusal; a handle whose kind the SELECTED
// backend record does not declare refuses loudly too (the §3.2
// fail-closed selection — a capability-naming call never steps sideways
// into an unsatisfied record, №945). The whole bridge is `video`-gated
// (the builtin's own gate). The payload posture is the №939 one: the
// sanctioned constructions carry String payloads, the UTF-8 check is
// loud — binary media ingestion is the real-inference path (PARKED by
// hardware, №294).

/// Loud fail-closed refusal for a foreign media kind on the video
/// bridge (№939/№945) — the step-3/4 twin of the №599/№938 refusals.
/// The handle TYPE is the language-level truth: an Image or Audio
/// handle can never name a video entry through a sanctioned
/// construction.
#[cfg(feature = "video")]
fn video_understand_kind_refusal(fn_name: &str, handle: crate::media::MediaHandle) -> String {
    format!(
        "{}: segment input must be a VideoFrame or VideoSegment handle (or a String payload \
         reference), got {} {} — the Image input is the vision builtins' surface (№599); \
         the Audio input is the voice builtins' surface (№938)",
        fn_name,
        handle.kind().type_name(),
        handle
    )
}

/// §3.2 fail-closed selection (№945): a call that names a media
/// capability (the handle kind IS the capability the call names) must
/// select a backend record that DECLARES it — the selection never steps
/// sideways into an unsatisfied record (the loud-refusal discipline is
/// the №263 `STREAM_LIMIT_REACHED` precedent). The model-argument
/// resolution mirrors the stateless call body (the same default, the
/// same lowercasing); an unknown or non-String model is NOT refused
/// here — the call body owns its registry-pointer and arity errors, so
/// the refusal texts of the String form do not move.
#[cfg(feature = "video")]
fn ensure_video_capability_declared(
    fn_name: &str,
    model_arg: Option<&Value>,
    kind: crate::media::MediaKind,
) -> Result<(), String> {
    let model = match model_arg {
        Some(Value::String(s)) => s.to_lowercase(),
        // Default model = the registry canon (the call body's own
        // default); a non-String model arg is the call body's type
        // error — pass through.
        None => "qwen2.5-vl-7b-instruct".to_string(),
        Some(_) => return Ok(()),
    };
    let Some(entry) = crate::backends::find_by_weights_id(&model) else {
        // Unknown model: the call body owns the «no registry record»
        // refusal — pass through.
        return Ok(());
    };
    if !entry.inputs.contains(&kind) {
        return Err(format!(
            "{}: the selected backend '{}' does not declare {} capability (inputs: {:?}) — \
             a {}-handle call never steps sideways into an unsatisfied capability \
             (fail-closed, ADR-0182 §3.2, №945)",
            fn_name,
            entry.name,
            kind.slug(),
            entry.inputs,
            kind.slug()
        ));
    }
    Ok(())
}

/// Resolve the `segment` argument (the first argument) of
/// `video_understand` (№939/№945). The String form passes through
/// untouched (the golden path); the `MediaHandle::VideoFrame` (№939)
/// and `MediaHandle::VideoSegment` (№945) forms materialize through
/// the store; any other media kind refuses loudly (fail-closed). The
/// defense-in-depth entry-kind check is per-form (a direct store
/// misuse cannot launder through the sanctioned read path — the
/// №939 anti-laundering, both twins); the §3.2 capability check
/// rides the selected record (№945).
#[cfg(feature = "video")]
fn resolve_video_understand_input(
    fn_name: &str,
    store: &MediaStore,
    args: &[Value],
) -> Result<Vec<Value>, String> {
    let Some(Value::Media(handle)) = args.first() else {
        // String form (or an arity error the call body owns) — unchanged.
        return Ok(args.to_vec());
    };
    let kind = handle.kind();
    if kind != crate::media::MediaKind::VideoFrame && kind != crate::media::MediaKind::VideoSegment
    {
        return Err(video_understand_kind_refusal(fn_name, *handle));
    }
    // Defense-in-depth: the entry behind the handle must be an entry of
    // the SAME kind (a forged VideoFrame-typed handle naming a
    // non-VideoFrame entry, or the VideoSegment twin, cannot launder
    // through the sanctioned read path).
    let entry_kind = store.entry(*handle)?.kind;
    if entry_kind != kind {
        return Err(format!(
            "{}: media entry behind {} is kind '{}', not {} — refusing loudly \
             (fail-closed, №939/№945)",
            fn_name,
            handle,
            entry_kind.slug(),
            kind.slug()
        ));
    }
    // §3.2 fail-closed selection (№945): the selected record must
    // declare the capability the handle names.
    ensure_video_capability_declared(fn_name, args.get(2), kind)?;
    let bytes = store.materialize(*handle)?;
    let payload = String::from_utf8(bytes.to_vec()).map_err(|_| {
        format!(
            "{}: the payload of {} is not valid UTF-8 text — the sanctioned \
             media constructions carry String payloads only; binary media \
             ingestion is the real-inference path (PARKED by hardware, №294)",
            fn_name, handle
        )
    })?;
    let mut resolved = args.to_vec();
    resolved[0] = Value::String(payload);
    Ok(resolved)
}

/// `video_understand(segment, prompt?, model?)` — the store-backed input
/// bridge (№939/№945): resolves the VideoFrame/VideoSegment-handle
/// forms through the store, then runs the stateless call body (the SSOT
/// of the call contract). The String form routes through unchanged —
/// the golden surface is shared.
#[cfg(feature = "video")]
pub fn video_understand_dispatch(store: &MediaStore, args: &[Value]) -> Result<Value, String> {
    let args = resolve_video_understand_input("video_understand", store, args)?;
    crate::video::understand::builtin_video_understand(&args)
}

// ── Registry last-resort handlers (лекало vision stubs) ──────────────
//
// The real paths are state-carrying: interpreter and VM intercept these
// names BEFORE the generic registry fallback and route through the
// dispatch functions above. The stubs exist for the spec! arity/type
// contract (LSP, checks) and must never be reached on live paths — a
// loud error keeps any missed interception honest instead of silent.

/// `media_store_image(data, sensitivity)` — wraps provided bytes into an opaque Image handle (ADR-0162). Sensitivity: public | consented | private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_store_image_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_store_image: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_store_audio(data, sensitivity)` — wraps provided bytes into an opaque Audio handle (ADR-0162). Sensitivity: public | consented | private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_store_audio_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_store_audio: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_store_video_frame(data, sensitivity)` — wraps provided bytes into an opaque VideoFrame handle (ADR-0162). Sensitivity: public | consented | private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_store_video_frame_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_store_video_frame: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_store_video_segment(data, sensitivity)` — wraps provided bytes into an opaque VideoSegment handle (ADR-0162). Sensitivity: public | consented | private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_store_video_segment_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_store_video_segment: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_save(handle, path)` — the ONLY sanctioned media materialization: writes the exact bytes to a sandboxed file (№131/№252). Sink: №325 clearance at compile time (SECRET_LEAK for private labels) + runtime backstop MEDIA_SEALED_EGRESS for sealed entries. Returns the path.
pub(crate) fn builtin_media_save_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_save: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_retain(handle)` — refcount +1 on a media handle (ADR-0162 §2.4); returns the same handle (chainable).
pub(crate) fn builtin_media_retain_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_retain: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_release(handle)` — refcount −1; at 0 the entry is evicted (sealed bytes zeroized). Returns the remaining refcount. Loud on unknown handles.
pub(crate) fn builtin_media_release_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_release: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_meta(handle)` — store metadata WITHOUT materializing bytes: Struct { kind, conf, refs, sealed } (ADR-0162 §2.4).
pub(crate) fn builtin_media_meta_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_meta: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0162); the generic fallback must not be reached".to_string())
}

/// `media_source_capture(origin_name)` — the HandleSource runtime (№332, ADR-0164): resolves the declared origin and captures a handle through the media store. `kind: file` reads the sandboxed path (loud on missing files); `kind: camera` is a loud PARKED boundary (real capture hardware does not exist in this environment). Source: the handle label is the origin's declared conf. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_source_capture_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_source_capture: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0164); the generic fallback must not be reached".to_string())
}

/// `media_bind_origin(origin_name, handle)` — the ProvBind runtime (№332, ADR-0164): binds the store entry's origin and joins the declared origin conf into the entry label (re-sealing when a public entry becomes non-public). The handle value passes through unchanged. Pure: store bookkeeping, no byte movement. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_bind_origin_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_bind_origin: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0164); the generic fallback must not be reached".to_string())
}

/// `media_manifest(handle)` — the in-program provenance read (№337, ADR-0166 §2.4): Struct { kind, origin, conf, synthetic, bytes_sha256, refs, sealed } WITHOUT materializing bytes. State-carrying: interpreter/VM intercept before the generic fallback.
pub(crate) fn builtin_media_manifest_stub(_args: &[Value]) -> Result<Value, String> {
    Err("media_manifest: state-carrying media builtin — dispatched via interpreter/vm interception (ADR-0166); the generic fallback must not be reached".to_string())
}
