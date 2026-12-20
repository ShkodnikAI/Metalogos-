// ── №1123 (issue #2335, wave RSI-1 "Substrate", ADR-0240 §2) ──────────
//
//! `pattern_compile(src: String, opts: Struct) -> Struct<PatternHandle>`
//! — the compilation of a CANDIDATE pattern source inside the
//! quarantine-sandbox posture: the FULL static audit (the same check
//! circuit `mlog check` rides — `semantic::check_program` over the
//! candidate's own declarations, the Category-A [CHECK_ID] promotion
//! included), a loud refusal on EVERY audit finding, and the candidate
//! NEVER reaching the pattern table (the activation is promote's volume,
//! №1125 — a compiled candidate is unresolvable by name until then).
//!
//! The quarantine is STRUCTURAL here: the candidate declarations are
//! parsed, checked and digested, then DROPPED — nothing is installed
//! into any lane's runtime tables (the compile-time quarantine, the
//! distill-hub precedent: quarantined data never reaches training). The
//! label-state window holds the process-exclusive `label_gate` and
//! RESTORES the caller's №1032 policy facts afterwards — a mid-run
//! candidate parse must never clobber the running program's vocabulary
//! or clearance matrix.
//!
//! Dispatch posture (the №748 fail-closed stub shape — the №1122
//! precedent): the TW and the VM intercept BEFORE the registry stub —
//! ONLY when the `rsi-intercepts` compile feature is on (the owner's
//! directive 2026-12-15); the DEFAULT build falls to the stub's loud
//! refusal. The returned handle carries `taint = untrusted` (the
//! candidate's strings are caller-provided data — the hand-named floors
//! in `semantic::label_source` and `runtime_labels::source_return_label`,
//! the №325 ingress default shape).
//!
//! Refused candidates are ARCHIVED, never deleted (the §5 plan's
//! stepping stone): `{src, class}` rides both lanes' archives (the
//! promote/gate consumers — №1124/№1125 — read them later; the surface
//! is the pub accessors, no new builtin).
//!
//! №1124 (issue #2336, ADR-0240 §3) — the I1+I3 ratchet rides HERE:
//! - **I3**: the candidate's body CANNOT issue grants — the
//!   `grant_issue`/`grant_subgrant` calls refuse `[RSI_SELF_GRANT]`
//!   (the operator-only issuance; the parent's grants cannot flow into
//!   a candidate by construction — a grant value is opaque and cannot
//!   ride the String source; `pattern_ratchet::scan_self_grant`); the
//!   gate-contract half of the `parent ∩ gate` intersection is
//!   fail-closed (the `[PATTERN_GATE_UNAVAILABLE]` posture below);
//! - **axis S**: the cross-generation meet ratchet — the candidate's
//!   category meet must be ⊒ the RUNNING program's (the parent floor:
//!   the TW reads the interpreter's `clearance_meets`, the VM the
//!   `Program::clearance_meets` wire — ONE shared builder,
//!   `pattern_ratchet::ParentMeets`; a weakening refuses
//!   `[RSI_CLEARANCE_LOOSENING]` with the category name);
//! - **I1**: the handle carries `verdict: "pass"` — the handle cannot
//!   exist without the full audit passing (the verdict is implied by
//!   the existence, never stored); the promote-side refusal of an
//!   audit-less attempt is `[RSI_AUDIT_BYPASS]`
//!   (`pattern_ratchet::audit_bypass_refusal` — the class, the
//!   semantics and the test contract here; the promote builtin is
//!   №1125's volume). The lineage bundle {profile, verdict,
//!   grants-narrowing} rides the handle: `clearance` (the profile
//!   digest), `verdict`, `grants` (the narrowing digest — the candidate
//!   holds NO grants, by construction; the record form is №1125's).

/// The registry name (the exact row in `src/builtins/registry.rs`; the
/// intercept row `RsiPatternCompile` rides `RSI_ROWS` — feature-gated).
pub const NAME_PATTERN_COMPILE: &str = "pattern_compile";

/// The sandbox contract a candidate is compiled under (the named
/// `sandbox { allowed, forbidden, timeout }` declaration of the RUNNING
/// program — both lanes resolve it, the TW from its decls map, the VM
/// from the compiled `Program::sandbox_decls`). The rights narrowing is
/// by construction: the handle cannot exist without naming the contract
/// it was compiled under (the caller ∩ contract intersection is bound
/// into the digest).
#[derive(Debug, Clone)]
pub struct SandboxContract {
    pub name: String,
    pub allowed: Vec<String>,
    pub forbidden: Vec<String>,
    pub timeout: i64,
}

/// An ARCHIVED (refused) candidate — the §5 plan's stepping stone: the
/// source and the refusal class ride the lanes' archives; nothing is
/// deleted.
#[derive(Debug, Clone)]
pub struct ArchivedCandidate {
    pub src: String,
    pub class: String,
}

/// The unknown-sandbox-name refusal — ONE shared builder, both lanes.
pub fn sandbox_not_found(name: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_PATTERN_SANDBOX_NOT_FOUND,
        format!(
            "pattern_compile: no sandbox declaration named '{}' is declared in the running \
             program (the contract must exist — the rights narrowing is by construction)",
            name
        ),
    )
}

/// The structural-candidate refusal — ONE shared builder, both lanes.
pub fn candidate_invalid(msg: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
        format!("pattern_compile: {}", msg),
    )
}

/// The №1126 gate-name refusal — ONE shared builder, both lanes. The
/// gate-decl surface does not exist until №1126; a provided gate name
/// can NEVER resolve, and the loud refusal is the fail-closed posture
/// (never a silent acceptance of an unresolvable contract).
pub fn gate_unavailable(name: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_PATTERN_GATE_UNAVAILABLE,
        format!(
            "pattern_compile: the gate '{}' cannot resolve — the gate-decl surface is \
             naryad №1126 (not landed); the fail-closed posture refuses an unresolvable \
             contract instead of accepting it silently",
            name
        ),
    )
}

/// The failure CLASS of a refusal string: the first `[UPPER_SNAKE]`
/// marker's id (the №98 promotion format), else `COMPILE` — the machine
/// twin of `tests/run_leak_suite.rs::error_class` (ONE shape, so the
/// same-class acceptance pin compares like with like).
pub fn error_class(err: &str) -> String {
    for line in err.lines() {
        if let Some(start) = line.find('[') {
            if let Some(end_rel) = line[start + 1..].find(']') {
                let id = &line[start + 1..start + 1 + end_rel];
                let is_id = !id.is_empty()
                    && id
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_');
                if is_id {
                    return id.to_string();
                }
            }
        }
    }
    "COMPILE".to_string()
}

/// The shared argument contract: 1 arg = the empty opts (the grammar's
/// struct literal carries at least one field, so the one-arg form IS the
/// empty-opts spelling); 2 args = (src, opts). The opts keys are
/// `sandbox` and `gate` (the №281 unknown-key loud refusal); the values
/// must be String.
fn take_src_and_opts(
    args: &[crate::interpreter::values::Value],
) -> Result<(String, Option<String>, Option<String>), String> {
    use crate::interpreter::values::Value;
    if args.is_empty() || args.len() > 2 {
        return Err(format!(
            "pattern_compile: expects 1..2 arguments (src [, opts]), got {}",
            args.len()
        ));
    }
    let src = match &args[0] {
        Value::String(s) => s.clone(),
        other => {
            return Err(format!(
                "pattern_compile: the candidate source must be String, got {}",
                other.type_name()
            ))
        }
    };
    if args.len() == 1 {
        return Ok((src, None, None));
    }
    let Value::Struct { fields, .. } = &args[1] else {
        return Err(format!(
            "pattern_compile: opts must be a Struct, got {}",
            args[1].type_name()
        ));
    };
    // The unknown opts fields refuse LOUD (the №281 opts posture).
    for key in fields.keys() {
        if key != "sandbox" && key != "gate" {
            return Err(format!(
                "pattern_compile: unknown opts field '{key}' — opts carries only \
                 sandbox and gate (the contract vocabulary is fixed)"
            ));
        }
    }
    let mut sandbox: Option<String> = None;
    let mut gate: Option<String> = None;
    if let Some(v) = fields.get("sandbox") {
        match v {
            Value::String(s) => sandbox = Some(s.clone()),
            other => {
                return Err(format!(
                    "pattern_compile: opts.sandbox must be String, got {}",
                    other.type_name()
                ))
            }
        }
    }
    if let Some(v) = fields.get("gate") {
        match v {
            Value::String(s) => gate = Some(s.clone()),
            other => {
                return Err(format!(
                    "pattern_compile: opts.gate must be String, got {}",
                    other.type_name()
                ))
            }
        }
    }
    Ok((src, sandbox, gate))
}

/// The canonical digest binding: (name, kind, sandbox, gate,
/// src_sha256, profile_sha256, grants_sha256) in FIXED field order (the
/// SpecSer form — the machine-built serde struct serializes in
/// declaration order), SHA-256 lowercase hex. The opts SIGNATURE rides
/// the digest by construction (the sandbox/gate names are the
/// signature; an opts change moves the digest). №1117: the clearance
/// profile digest rides too — the handle cannot exist without the I2
/// profile it was audited under. №1124: the grants-narrowing digest
/// rides as well — the lineage bundle {profile, verdict,
/// grants-narrowing} is CARRIED (the verdict is a constant — implied
/// by the handle's existence — and does not ride the digest; the
/// record form is №1125's volume, §4.3 of the plan).
fn handle_digest(
    name: &str,
    kind: &str,
    sandbox: &str,
    gate: &str,
    src_sha: &str,
    profile_sha: &str,
    grants_sha: &str,
) -> String {
    #[derive(serde::Serialize)]
    struct HandleSer<'a> {
        name: &'a str,
        kind: &'a str,
        sandbox: &'a str,
        gate: &'a str,
        src_sha256: &'a str,
        profile_sha256: &'a str,
        grants_sha256: &'a str,
    }
    let json = serde_json::to_string(&HandleSer {
        name,
        kind,
        sandbox,
        gate,
        src_sha256: src_sha,
        profile_sha256: profile_sha,
        grants_sha256: grants_sha,
    })
    .unwrap_or_else(|_| "{}".to_string());
    crate::vision::provenance::sha256_hex(json.as_bytes())
}

/// №1124: the grants-narrowing digest — the candidate holds NO grants,
/// BY CONSTRUCTION (the source is a String; a grant value is opaque,
/// non-serializable, non-spellable — ADR-0155; the only widening path,
/// the issuance, is refused by the I3 scan). The canonical record
/// `{"holder":…,"held":[]}` — sha256 hex. The holder name rides it (a
/// different candidate — a different narrowing); the LINEAGE record
/// form is №1125's volume (§4.3 of the plan) — this digest makes the
/// narrowing CARRIED and digest-bound.
fn grants_narrowing_digest(holder: &str) -> String {
    #[derive(serde::Serialize)]
    struct NarrowingSer<'a> {
        holder: &'a str,
        held: &'a [&'a str; 0],
    }
    let json = serde_json::to_string(&NarrowingSer { holder, held: &[] })
        .unwrap_or_else(|_| "{}".to_string());
    crate::vision::provenance::sha256_hex(json.as_bytes())
}

/// The shared dispatch (the state-dependent shape — the registry handler
/// cannot see the lanes' sandbox declarations or archives; the intercept
/// лекало `pattern_source_dispatch`). ONE compile window for both lanes:
/// `label_gate` held, the caller's №1032 facts snapshotted and RESTORED
/// (a candidate parse never clobbers the running program's policy), the
/// FULL check circuit over the candidate's own declarations
/// (`semantic::check_program` + the №802 suppressions), the structural
/// candidate contract (exactly one `pattern`/`learnable pattern`
/// declaration; `label`/`policy` companions allowed — they feed the
/// candidate's own annotation vocabulary), the deterministic digest, the
/// `PatternHandle` Struct. EVERY refusal archives `{src, class}` — the
/// candidate is never deleted, never activated.
pub fn pattern_compile_dispatch(
    sandbox_lookup: &dyn Fn(&str) -> Option<SandboxContract>,
    archive: &std::sync::Mutex<Vec<ArchivedCandidate>>,
    // №1125 (issue #2337, ADR-0240 §2/§4): the retention store — the
    // compile-time quarantine's holding pen. A successful candidate is
    // RETAINED under its deterministic digest (never by name, never in
    // the pattern table); the promote is the ONLY reader, and it
    // re-verifies the digest before any activation. A re-compile of the
    // same source REPLACES the record (the digest is the key).
    retained: &std::sync::Mutex<Vec<crate::builtins::pattern_promote::CandidateRecord>>,
    // №1124: the running program's three category meets — the I2/S
    // ratchet floor of the cross-generation check (the TW carries it on
    // the interpreter, the VM on the Program wire — ONE shared builder).
    parent_meets: &crate::pattern_ratchet::ParentMeets,
    args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    let (src, sandbox_name, gate_name) = take_src_and_opts(args)?;

    // The №1126 fail-closed gate: the surface does not exist yet.
    if let Some(g) = &gate_name {
        return Err(gate_unavailable(g));
    }
    // The named contract must EXIST in the running program (both lanes
    // resolve it — the TW from its decls, the VM from the compiled
    // Program::sandbox_decls; the refusal text is byte-identical).
    let contract = match &sandbox_name {
        Some(n) => match sandbox_lookup(n) {
            Some(c) => Some(c),
            None => return Err(sandbox_not_found(n)),
        },
        None => None,
    };

    let window = compile_window(&src);

    let (name, kind, profile) = match window {
        Ok(ok) => ok,
        Err(e) => {
            // The archive: the refused candidate is a stepping stone, not
            // trash (the §5 plan). The class is the first [CHECK_ID] (or
            // COMPILE) — the same shape the leak suite reads.
            archive
                .lock()
                .map_err(|e| format!("pattern_compile: archive lock: {e}"))?
                .push(ArchivedCandidate {
                    src: src.clone(),
                    class: error_class(&e),
                });
            return Err(e);
        }
    };

    let src_sha = crate::vision::provenance::sha256_hex(src.as_bytes());
    // №1117: the I2 clearance profile — computed by the ONE shared
    // function over the candidate's declarations (the same function the
    // check circuit reads); its digest rides the handle binding (the
    // lineage readiness) and the handle surface (`clearance`).
    let profile_sha = crate::clearance_profile::digest(&profile);
    // №1124 (axis S): the cross-generation meet ratchet — the
    // candidate's category meet must be ⊒ the running program's (the
    // parent floor rides the lanes' stores — the interpreter's
    // `clearance_meets` / the `Program::clearance_meets` wire). A
    // weakening refuses `[RSI_CLEARANCE_LOOSENING]` with the category
    // name — the refused candidate ARCHIVES like every refusal (the
    // stepping-stone invariant).
    if let Err(e) = crate::pattern_ratchet::ensure_not_weakened(parent_meets, &profile) {
        archive
            .lock()
            .map_err(|e| format!("pattern_compile: archive lock: {e}"))?
            .push(ArchivedCandidate {
                src: src.clone(),
                class: error_class(&e),
            });
        return Err(e);
    }
    // №1124: the grants-narrowing digest — the candidate holds NO grants
    // by construction (the I3 scan below refuses the only widening path);
    // the narrowing rides the digest binding and the handle surface.
    let grants_sha = grants_narrowing_digest(&name);
    // The opts SIGNATURE rides the digest: the sandbox contract NAME the
    // candidate was compiled under (empty = no contract); the gate
    // signature stays empty until №1126 lands.
    let sandbox_sig = contract
        .as_ref()
        .map(|c| c.name.clone())
        .unwrap_or_default();
    let digest = handle_digest(
        &name,
        &kind,
        &sandbox_sig,
        "",
        &src_sha,
        &profile_sha,
        &grants_sha,
    );
    // №1125: the retention — the audited candidate rides the holding
    // pen keyed by its digest (the promote's ONLY content path; a
    // re-compile of the same source replaces the record). Retention is
    // NOT activation: nothing resolves by name, the pattern table is
    // untouched.
    {
        let mut store = retained
            .lock()
            .map_err(|e| format!("pattern_compile: retention lock: {e}"))?;
        let record = crate::builtins::pattern_promote::CandidateRecord {
            name: name.clone(),
            kind: kind.clone(),
            sandbox: sandbox_sig.clone(),
            src: src.clone(),
            digest: digest.clone(),
        };
        match store.iter_mut().find(|c| c.digest == digest) {
            Some(existing) => *existing = record,
            None => store.push(record),
        }
    }
    Ok(make_handle(
        &name,
        &kind,
        &digest,
        &sandbox_sig,
        &profile_sha,
        &grants_sha,
    ))
}

/// №1125 (issue #2337, ADR-0240 §2/§4): the promote-side
/// re-verification — the retained candidate's source re-rides the SAME
/// compile window (the label_gate + the №1032 restore, parse → the
/// structural contract → the full check circuit → the I3 scan → the
/// №1124 meet ratchet) and the digest is recomputed over the SAME
/// binding (name, kind, sandbox, gate, src_sha256, profile_sha256,
/// grants_sha256). The promote consumer (builtins::pattern_promote)
/// refuses unless the recomputed digest AND the name match the handle —
/// the retention's tamper evidence. ONE path, no twins (the private
/// builders of THIS module are the only digest source).
pub fn reverify_candidate(
    src: &str,
    sandbox_sig: &str,
    parent_meets: &crate::pattern_ratchet::ParentMeets,
) -> Result<(String, String, String), String> {
    let (name, kind, profile) = compile_window(src)?;
    // №1124 (axis S): the cross-generation meet ratchet re-rides too —
    // the running program's floor may have moved since the compile.
    crate::pattern_ratchet::ensure_not_weakened(parent_meets, &profile)?;
    let src_sha = crate::vision::provenance::sha256_hex(src.as_bytes());
    let profile_sha = crate::clearance_profile::digest(&profile);
    let grants_sha = grants_narrowing_digest(&name);
    let digest = handle_digest(
        &name,
        &kind,
        sandbox_sig,
        "",
        &src_sha,
        &profile_sha,
        &grants_sha,
    );
    Ok((name, kind, digest))
}

/// The label-state window (№1033): process-exclusive via `label_gate`,
/// and the caller's facts are RESTORED on the way out — the candidate's
/// parse installs ITS vocabulary, the running program keeps ITS.
fn compile_window(
    src: &str,
) -> Result<(String, String, crate::clearance_profile::ClearanceProfile), String> {
    let _gate = crate::runtime_labels::label_gate();
    let snap = crate::runtime_labels::snapshot_user_policy();
    let outcome = compile_candidate(src);
    crate::runtime_labels::restore_user_policy(snap);
    outcome
}

/// The compile window's body: parse → structural contract → the FULL
/// check circuit → (name, kind, the I2 clearance profile — №1117's ONE
/// shared function over the parsed declarations, the same input shape
/// the check circuit consumes). Pure over the src string.
fn compile_candidate(
    src: &str,
) -> Result<(String, String, crate::clearance_profile::ClearanceProfile), String> {
    use crate::ast::Declaration;
    let declarations = crate::parser::parse(src).map_err(|e| format!("parse error: {}", e))?;
    // The structural candidate contract: exactly ONE pattern/learnable
    // pattern; the label/policy companions feed the candidate's OWN
    // annotation vocabulary (the check circuit needs them); every other
    // declaration kind is not a pattern candidate — loud refusal.
    let mut pattern_name: Option<String> = None;
    let mut kind: Option<String> = None;
    for d in &declarations {
        match d {
            Declaration::Pattern(p) => {
                if pattern_name.is_some() {
                    return Err(candidate_invalid(
                        "the candidate must declare exactly one pattern",
                    ));
                }
                pattern_name = Some(p.name.clone());
                kind = Some("pattern".to_string());
            }
            Declaration::LearnablePattern(p) => {
                if pattern_name.is_some() {
                    return Err(candidate_invalid(
                        "the candidate must declare exactly one pattern",
                    ));
                }
                pattern_name = Some(p.name.clone());
                kind = Some("learnable".to_string());
            }
            Declaration::Label(_) | Declaration::Policy(_) => {}
            other => {
                return Err(candidate_invalid(&format!(
                    "the declaration kind '{}' is not a pattern candidate form (pattern / \
                     learnable pattern, with label/policy companions)",
                    other.kind_str()
                )));
            }
        }
    }
    let Some(name) = pattern_name else {
        return Err(candidate_invalid("the candidate declares no pattern"));
    };
    let kind = kind.unwrap_or_default();

    // №1124 (issue #2336, ADR-0240 §3) — the I3 scan FIRST (the
    // structural rights property of the candidate, before the deep
    // audit): any `grant_issue`/`grant_subgrant` call inside the
    // candidate's body is the self-grant attempt — the loud
    // `[RSI_SELF_GRANT]` refusal naming the builtin (the issuance is
    // operator-only; the grant-consuming calls are dead by the same
    // construction — the handle argument cannot exist once the issuance
    // is refused).
    crate::pattern_ratchet::scan_self_grant(&declarations)?;

    // ── the FULL static audit: the SAME check circuit `mlog check`
    // rides (the №98 [CHECK_ID] promotion included) — any finding is a
    // loud refusal, the candidate never activates. (I1-enforcement and
    // the ratchet are №1124's volume; here — the audit and the frame.)
    let mut result = crate::semantic::check_program(&declarations);
    // №802: the explicit allow-comment suppressions are honored where
    // the span lines map to THIS source (the same posture `mlog check`
    // applies to its own source).
    result.errors = crate::semantic::filter_suppressed_unchecked(result.errors, src);
    if let Some(first) = result.errors.first() {
        return Err(first.message.clone());
    }
    // №1117: the I2 profile — the THREE-AXIS aggregate over the
    // audit-owned dictionaries + the signature pin, built by the ONE
    // shared function (the check circuit reads the same declarations
    // through it — the digest is byte-identical by construction).
    let profile = crate::clearance_profile::of_program(&declarations);
    Ok((name, kind, profile))
}

/// The ONE handle-construction path (the `make_struct` shape): the
/// PatternHandle fields — the machine facts internal, the caller-derived
/// strings untrusted (the field-meta labels the registry row pins).
/// №1117 adds `clearance` — the I2 profile digest (the handle carries
/// its clearance profile for the lineage consumers, №1124/№1125).
/// №1124 adds `verdict` (`"pass"` — the handle cannot exist without the
/// full audit passing; the I1 semantics) and `grants` (the
/// grants-narrowing digest — the candidate holds NO grants, by
/// construction).
fn make_handle(
    name: &str,
    kind: &str,
    digest: &str,
    sandbox: &str,
    clearance: &str,
    grants: &str,
) -> crate::interpreter::values::Value {
    use crate::interpreter::values::Value;
    let mut fields = std::collections::HashMap::new();
    fields.insert("name".to_string(), Value::String(name.to_string()));
    fields.insert("kind".to_string(), Value::String(kind.to_string()));
    fields.insert("digest".to_string(), Value::String(digest.to_string()));
    fields.insert("sandbox".to_string(), Value::String(sandbox.to_string()));
    fields.insert(
        "clearance".to_string(),
        Value::String(clearance.to_string()),
    );
    fields.insert(
        "verdict".to_string(),
        Value::String(crate::pattern_ratchet::AUDIT_VERDICT_PASS.to_string()),
    );
    fields.insert("grants".to_string(), Value::String(grants.to_string()));
    Value::Struct {
        type_name: "PatternHandle".to_string(),
        fields,
    }
}

/// The fail-closed shadow of pattern_compile — unreachable WITH the
/// feature (the intercepts precede this stub on both lanes, the №748
/// posture) and the DEFAULT build's loud refusal (the RSI dispatch is
/// compiled out; ADR-0240 §2).
///
/// `pattern_compile(src, opts)` — the read-only compilation of a
/// candidate pattern source inside the quarantine-sandbox posture
/// (№1123, issue #2335, wave RSI-1 "Substrate"; ADR-0240 §2). Exactly
/// 1..2 arity: one argument IS the empty opts (the grammar's struct
/// literal carries at least one field). The FULL static audit (the same
/// circuit `mlog check` rides) refuses loudly with the `[CHECK_ID]`
/// classes; the candidate NEVER activates (the pattern table is
/// promote's volume, №1125). The returned `Struct<PatternHandle>` carries
/// the deterministic digest binding (name, kind, sandbox, gate, src_sha256).
pub(crate) fn builtin_pattern_compile_stub(
    _args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    Err(
        "pattern_compile: the RSI dispatch is compiled out (the `rsi-intercepts` feature \
         is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stub is the fail-closed shadow: it ALWAYS refuses, loudly.
    #[test]
    fn the_stub_always_refuses_loudly() {
        let err = builtin_pattern_compile_stub(&[]).expect_err("the shadow refuses");
        assert!(err.contains("pattern_compile"), "{err}");
        assert!(err.contains("rsi-intercepts"), "{err}");
    }

    /// The class extraction is the machine twin of the leak suite's
    /// error_class: the first [UPPER_SNAKE] id wins, else COMPILE.
    #[test]
    fn error_class_extracts_the_first_check_id() {
        assert_eq!(error_class("[SECRET_LEAK] the secret flows"), "SECRET_LEAK");
        assert_eq!(error_class("line 3: [SQL_DYNAMIC] x"), "SQL_DYNAMIC");
        assert_eq!(error_class("parse error: expected }"), "COMPILE");
        assert_eq!(error_class(""), "COMPILE");
        // A lowercase bracket is content, not a class (the leak-suite shape).
        assert_eq!(error_class("the [unknown] marker"), "COMPILE");
    }

    /// The digest is deterministic and binds the opts signature: an opts
    /// change (the sandbox name) moves the digest; the source change does.
    /// №1117: the profile digest rides too. №1124: the grants-narrowing
    /// digest rides as well.
    #[test]
    fn the_digest_binds_the_src_and_the_opts_signature() {
        let src_sha = crate::vision::provenance::sha256_hex(b"pattern p() -> String { }");
        let prof = "0".repeat(64);
        let grants = grants_narrowing_digest("p");
        let d1 = handle_digest("p", "pattern", "", "", &src_sha, &prof, &grants);
        let d2 = handle_digest("p", "pattern", "", "", &src_sha, &prof, &grants);
        assert_eq!(d1, d2, "deterministic");
        let d3 = handle_digest("p", "pattern", "box", "", &src_sha, &prof, &grants);
        assert_ne!(d1, d3, "the opts signature rides the digest");
        let d4 = handle_digest("p", "learnable", "", "", &src_sha, &prof, &grants);
        assert_ne!(d1, d4, "the kind rides the digest");
        let other_sha = crate::vision::provenance::sha256_hex(b"pattern q() -> String { }");
        assert_ne!(
            d1,
            handle_digest("p", "pattern", "", "", &other_sha, &prof, &grants)
        );
        let other_prof = "f".repeat(64);
        assert_ne!(
            d1,
            handle_digest("p", "pattern", "", "", &src_sha, &other_prof, &grants),
            "№1117: the profile rides the digest"
        );
        let other_grants = grants_narrowing_digest("q");
        assert_ne!(
            d1,
            handle_digest("p", "pattern", "", "", &src_sha, &prof, &other_grants),
            "№1124: the grants narrowing rides the digest"
        );
    }

    /// №1124: the grants-narrowing digest — deterministic, 64-hex, the
    /// holder name rides it.
    #[test]
    fn the_grants_narrowing_digest_is_deterministic_and_hex() {
        let g1 = grants_narrowing_digest("p");
        let g2 = grants_narrowing_digest("p");
        assert_eq!(g1, g2, "deterministic");
        assert_eq!(g1.len(), 64, "sha256 hex");
        assert!(g1.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(g1, grants_narrowing_digest("q"), "the holder rides it");
    }

    /// The argument contract: 1..2 args, String src, Struct opts with
    /// only sandbox/gate String keys.
    #[test]
    fn take_src_and_opts_validates_loudly() {
        use crate::interpreter::values::Value;
        let src = Value::String("pattern p() -> String { }".to_string());
        let ok =
            take_src_and_opts(std::slice::from_ref(&src)).expect("the one-arg empty-opts form");
        assert_eq!(ok.1, None);
        let mut fields = std::collections::HashMap::new();
        fields.insert("sandbox".to_string(), Value::String("box".to_string()));
        let opts = Value::Struct {
            type_name: String::new(),
            fields,
        };
        let ok2 = take_src_and_opts(&[src.clone(), opts]).expect("the sandbox opts");
        assert_eq!(ok2.1, Some("box".to_string()));
        let mut bad = std::collections::HashMap::new();
        bad.insert("wat".to_string(), Value::String("x".to_string()));
        let bad_opts = Value::Struct {
            type_name: String::new(),
            fields: bad,
        };
        let err = take_src_and_opts(&[src.clone(), bad_opts]).expect_err("№281 loud refusal");
        assert!(err.contains("unknown opts field 'wat'"), "{err}");
    }
}
