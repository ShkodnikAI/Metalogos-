// ── №1125 (issue #2337, wave RSI-1 "Substrate", ADR-0240 §2/§4) ────────
//
//! `pattern_promote(handle, report) -> Struct<PatternPromoted>` — the
//! atomic ACTIVATION of a compiled candidate: the ONE publication of a
//! new immutable pattern-table generation through the №1118 RCU
//! mechanism, riding a digest-bound gate-report and an append-only
//! attest-lineage chain.
//!
//! The contract (the RSI plan §4.1, in substance verbatim):
//! `pattern_promote | Struct, Struct -> Struct | the atomic replacement
//! of an implementation ONLY with a valid gate-report (the digest
//! binding to the candidate); the attest-lineage append; the old version
//! → the archive. TW/VM parity mandatory.`
//!
//! **The digest binding (I1, №1124's continuation).** The report is
//! valid ONLY when its `candidate_digest` matches the handle's `digest`
//! (the №1123 deterministic binding) and its `audit_verdict` is the
//! `"pass"` constant (`pattern_ratchet::AUDIT_VERDICT_PASS`). A promote
//! without a report, with a foreign report, or under a digest that never
//! compiled in this process refuses `[RSI_AUDIT_BYPASS]` — the ONE
//! shared builder `pattern_ratchet::audit_bypass_refusal` (byte-identical
//! on both lanes).
//!
//! **The attest-lineage chain (§4.3 of the plan).** Every promote
//! appends ONE hash-SSOT record {seq, parent_cert_sha256, mutation_
//! digest, fitness_report_digest, audit_verdict, budget_spent, actor,
//! handle_digest, pattern_name, generation} whose `cert_sha256` is the
//! SHA-256 over the canonical serde JSON of the other fields — the
//! `src/nn/attest.rs:124` hash-SSOT form (the ADR-0200 discipline; the
//! ADR-0200 fields are not cut). The chain verifies by re-hashing (the
//! replay contract, №1082/№1094); the report's `parent_cert_sha256`
//! must name the CURRENT chain head (or the genesis anchor on the empty
//! chain) — a stale parent cert is a lost update, `[RSI_LINEAGE_BREAK]`.
//! A drifted link (a recomputed cert disagrees, a seq gap, a broken
//! parent linkage) or a retained candidate that no longer re-hashes to
//! its digest FREEZES the lane's promote surface (the existing
//! drift→freeze posture, ADR-0200 §drift): every further promote
//! refuses `[RSI_LINEAGE_BREAK]` fail-closed.
//!
//! **I6 — the operator approve (the code layer).** The pattern table IS
//! the code layer; a production promote rides ONLY the operator approve
//! — the report's `approve` must be `"operator"` (the gate-block
//! vocabulary, №1126). Without it: `[RSI_PROMOTE_NO_APPROVAL]`. The
//! soft-layer (few-shot/memory) auto-approve path is NOT this volume —
//! it lands with the gate-block (№1126); here the code layer is loud
//! and fail-closed.
//!
//! **The quarantine retention.** The candidate compiled by №1123 is
//! RETAINED under its digest (the compile-time quarantine becomes a
//! holding pen): the record never resolves by name, never reaches the
//! pattern table, and the ONLY reader is the promote — which re-rides
//! the SAME compile window (`pattern_compile::reverify_candidate`:
//! parse → structural contract → the full check circuit → the I3 scan →
//! the meet ratchet) and refuses unless the recomputed digest matches
//! the handle. Retention is not activation; a digest the process never
//! compiled cannot promote.
//!
//! **The publication.** The lane-specific activation (the TW replaces
//! the name-keyed `CompiledPattern`, the VM remaps the candidate's
//! positional self-calls and swaps the Arc through
//! `Vm::promote_pattern_table`) is the ONLY writer; the old
//! implementation moves to the lane's promote archive — never deleted.
//! The rollback is №1118's form: the operator compiles the parent
//! content as a candidate and promotes it — a NEW generation, the chain
//! never rewinds.

/// The registry name (the exact row in `src/builtins/registry.rs`; the
/// intercept row `RsiPatternPromote` rides `RSI_ROWS` — feature-gated).
pub const NAME_PATTERN_PROMOTE: &str = "pattern_promote";

/// The lineage-break refusal class — the stale parent certificate, the
/// drifted chain link, the drifted retained candidate.
pub const CLASS_LINEAGE_BREAK: &str = "RSI_LINEAGE_BREAK";

/// The I6 refusal class — the code-layer promote without the operator
/// approve (the gate-block vocabulary, №1126).
pub const CLASS_PROMOTE_NO_APPROVAL: &str = "RSI_PROMOTE_NO_APPROVAL";

/// The ONLY approve word that opens the code-layer promote (the
/// gate-block vocabulary, №1126; the operator-approve precedents
/// №1067/№1072).
pub const APPROVE_OPERATOR: &str = "operator";

/// The genesis anchor — the parent certificate of the FIRST promote on
/// an empty chain. A fixed digest over a documented constant (the
/// deterministic, lane-independent anchor; both lanes compute the SAME
/// string so the TW/VM parity of the chain holds byte-identically).
pub fn lineage_genesis() -> String {
    crate::vision::provenance::sha256_hex(
        b"metalogos-pattern-lineage-genesis (the SS4.3 anchor; the empty chain's parent)",
    )
}

/// The lineage-break refusal — ONE shared builder, both lanes
/// (byte-identical by construction).
pub fn lineage_break_refusal(detail: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_LINEAGE_BREAK,
        format!("pattern_promote: {}", detail),
    )
}

/// The I6 refusal — ONE shared builder, both lanes.
pub fn no_approval_refusal(pattern_name: &str) -> String {
    crate::interpreter::values::coded_error(
        CLASS_PROMOTE_NO_APPROVAL,
        format!(
            "pattern_promote: the code-layer promote of '{pattern_name}' rides ONLY the \
             operator approve (report.approve must be '{approve}' — the gate-block \
             vocabulary, №1126); the soft-layer (few-shot/memory) auto-approve path is \
             the gate-block's volume, not this builtin's",
            approve = APPROVE_OPERATOR
        ),
    )
}

/// The shape refusal — ONE shared builder, both lanes. The replacement
/// must keep the LIVE signature's arity: the running program's callers
/// pass positional arguments against the live param count, a
/// narrower/wider candidate would break every existing call site the
/// moment the new generation went live.
pub fn shape_mismatch_refusal(pattern_name: &str, live: usize, candidate: usize) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_PATTERN_PROMOTE_SHAPE,
        format!(
            "pattern_promote: the candidate '{pattern_name}' carries {candidate} parameters \
             against the live implementation's {live} — the replacement must keep the live \
             signature's arity (the running callers bind positionally; the fail-closed \
             posture refuses the shape change instead of breaking the call sites)",
        ),
    )
}

/// A RETAINED compiled candidate — the compile-time quarantine's
/// holding pen (№1123 compiles, audits and digests the candidate, then
/// retains it HERE; nothing resolves by name, the ONLY reader is the
/// promote, which re-verifies the digest before any activation).
#[derive(Debug, Clone)]
pub struct CandidateRecord {
    /// The candidate's pattern name (the structural contract: exactly
    /// one pattern per candidate).
    pub name: String,
    /// "pattern" | "learnable" (the №1123 structural contract).
    pub kind: String,
    /// The sandbox contract NAME the candidate was compiled under (the
    /// opts signature — empty when no contract was named).
    pub sandbox: String,
    /// The candidate source text — the re-verification input (the
    /// promote re-rides the SAME compile window over THIS string).
    pub src: String,
    /// The deterministic handle digest (the №1123 binding) — the store
    /// key.
    pub digest: String,
}

/// The lineage record — the §4.3 form (the fields the plan names; the
/// ADR-0200 fields are not cut). The `cert_sha256` is the hash-SSOT
/// over the OTHER fields' canonical serde JSON (`src/nn/attest.rs:124`
/// form) — computed by [`lineage_cert`], stored, re-verified by
/// [`verify_lineage`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LineageRecord {
    /// 1-based position in the chain (contiguity is pinned by
    /// [`verify_lineage`]).
    pub seq: u64,
    /// The parent certificate this promote rides (the chain head at
    /// report-build time, or [`lineage_genesis`] on the empty chain).
    pub parent_cert_sha256: String,
    /// The mutation's digest — the handle digest (the content being
    /// installed).
    pub mutation_digest: String,
    /// The fitness-report digest from the gate-report (carried
    /// verbatim; the gate-block №1126 owns the report's semantics).
    pub fitness_report_digest: String,
    /// The audit verdict the promote rode (`"pass"` — the ONLY value
    /// the I1 binding accepts).
    pub audit_verdict: String,
    /// The budget spent, normalized to its canonical string (the
    /// gate-block №1126 owns the budget semantics).
    pub budget_spent: String,
    /// The actor ("" = anonymous — the honest absence, never invented).
    pub actor: String,
    /// The handle digest (== the mutation digest; carried separately so
    /// the record names its handle even if a future volume re-points
    /// the mutation at a wider content digest).
    pub handle_digest: String,
    /// The pattern name that was activated.
    pub pattern_name: String,
    /// The generation number the publication produced (monotonic — the
    /// №1118 counter never rewinds).
    pub generation: u64,
    /// The SSOT cert over the other fields.
    pub cert_sha256: String,
}

/// The canonical cert hash — sha256 over the serde JSON of the record's
/// fields WITHOUT `cert_sha256` (the hash-SSOT form; serde emits the
/// fields in declaration order — the canonical form).
fn lineage_cert_input(r: &LineageRecord) -> impl serde::Serialize + '_ {
    #[derive(serde::Serialize)]
    struct CertSer<'a> {
        seq: u64,
        parent_cert_sha256: &'a str,
        mutation_digest: &'a str,
        fitness_report_digest: &'a str,
        audit_verdict: &'a str,
        budget_spent: &'a str,
        actor: &'a str,
        handle_digest: &'a str,
        pattern_name: &'a str,
        generation: u64,
    }
    CertSer {
        seq: r.seq,
        parent_cert_sha256: &r.parent_cert_sha256,
        mutation_digest: &r.mutation_digest,
        fitness_report_digest: &r.fitness_report_digest,
        audit_verdict: &r.audit_verdict,
        budget_spent: &r.budget_spent,
        actor: &r.actor,
        handle_digest: &r.handle_digest,
        pattern_name: &r.pattern_name,
        generation: r.generation,
    }
}

/// The SSOT cert of a record — sha256 over the canonical JSON of every
/// field except `cert_sha256` (the `src/nn/attest.rs:124` form).
pub fn lineage_cert(r: &LineageRecord) -> String {
    let json = serde_json::to_string(&lineage_cert_input(r)).unwrap_or_else(|_| "{}".to_string());
    crate::vision::provenance::sha256_hex(json.as_bytes())
}

/// The chain store — the append-only lineage plus the freeze flag (the
/// drift→freeze posture: a drifted link freezes the promote surface
/// fail-closed; the unfreeze is an operator attestation outside this
/// volume).
#[derive(Debug, Default)]
pub struct LineageStore {
    pub chain: Vec<LineageRecord>,
    pub frozen: bool,
}

/// The chain verifier — the replay contract (№1082/№1094 form): the
/// seq contiguity, the genesis anchor on the first record, the parent
/// linkage, and EVERY cert re-hashed from its fields. A single drift
/// refuses naming the link. The callers freeze on `Err` (the
/// drift→freeze posture).
pub fn verify_lineage(chain: &[LineageRecord]) -> Result<(), String> {
    let mut parent = lineage_genesis();
    for (i, rec) in chain.iter().enumerate() {
        if rec.seq != (i + 1) as u64 {
            return Err(format!(
                "the chain's seq moved: record {} carries seq {} (expected {})",
                i + 1,
                rec.seq,
                i + 1
            ));
        }
        if rec.parent_cert_sha256 != parent {
            return Err(format!(
                "record {} breaks the parent linkage (carries '{}' against the expected '{}')",
                i + 1,
                rec.parent_cert_sha256,
                parent
            ));
        }
        let recomputed = lineage_cert(rec);
        if recomputed != rec.cert_sha256 {
            return Err(format!(
                "record {} drifted: the stored cert disagrees with the re-hashed fields",
                i + 1
            ));
        }
        parent = rec.cert_sha256.clone();
    }
    Ok(())
}

/// The promote decision — what the shared core validated and what the
/// lane must activate.
pub struct PromoteDecision {
    /// The appended lineage record (the cert computed; the generation
    /// baked in by the caller).
    pub record: LineageRecord,
    /// The candidate's pattern name.
    pub pattern_name: String,
    /// The verified candidate source (the lane re-parses/re-compiles
    /// THIS string — the retention's content).
    pub src: String,
}

/// The parsed gate-report — the fixed vocabulary, every required field
/// normalized to its canonical string (the actor defaults to the honest
/// absence, never an invented name).
#[derive(Debug, Clone)]
pub struct ParsedReport {
    pub candidate_digest: String,
    pub audit_verdict: String,
    pub parent_cert_sha256: String,
    pub fitness_report_digest: String,
    pub budget_spent: String,
    pub approve: String,
    pub actor: String,
}

/// The shared argument contract (the №281 opts posture): exactly 2
/// args — (handle, report); the handle is `Struct<PatternHandle>` with
/// `name`/`digest` Strings; the report is a Struct with the fixed
/// vocabulary {candidate_digest, audit_verdict, parent_cert_sha256,
/// fitness_report_digest, budget_spent, approve, actor?} — unknown
/// keys refuse LOUD.
fn take_handle_and_report(
    args: &[crate::interpreter::values::Value],
) -> Result<(String, String, ParsedReport), String> {
    use crate::interpreter::values::Value;
    if args.len() != 2 {
        return Err(format!(
            "pattern_promote: expects 2 arguments (handle, report), got {}",
            args.len()
        ));
    }
    let Value::Struct {
        type_name: handle_type,
        fields: handle_fields,
    } = &args[0]
    else {
        return Err(format!(
            "pattern_promote: the handle must be Struct<PatternHandle>, got {}",
            args[0].type_name()
        ));
    };
    if handle_type != "PatternHandle" {
        return Err(format!(
            "pattern_promote: the handle must be Struct<PatternHandle>, got Struct<{handle_type}>"
        ));
    }
    let handle_name = match handle_fields.get("name") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "pattern_promote: the handle's name must be String, got {}",
                other.type_name()
            ))
        }
        None => {
            return Err(
                "pattern_promote: the handle carries no name — a PatternHandle always names \
                 its pattern"
                    .to_string(),
            )
        }
    };
    let handle_digest = match handle_fields.get("digest") {
        Some(Value::String(s)) => s.clone(),
        Some(other) => {
            return Err(format!(
                "pattern_promote: the handle's digest must be String, got {}",
                other.type_name()
            ))
        }
        None => {
            return Err(
                "pattern_promote: the handle carries no digest — a PatternHandle is always \
                 digest-bound (№1123)"
                    .to_string(),
            )
        }
    };
    let Value::Struct { fields, .. } = &args[1] else {
        return Err(format!(
            "pattern_promote: the report must be a Struct, got {}",
            args[1].type_name()
        ));
    };
    const REPORT_KEYS: [&str; 7] = [
        "candidate_digest",
        "audit_verdict",
        "parent_cert_sha256",
        "fitness_report_digest",
        "budget_spent",
        "approve",
        "actor",
    ];
    for key in fields.keys() {
        if !REPORT_KEYS.contains(&key.as_str()) {
            return Err(format!(
                "pattern_promote: unknown report field '{key}' — the report carries only \
                 candidate_digest, audit_verdict, parent_cert_sha256, fitness_report_digest, \
                 budget_spent, approve, actor (the vocabulary is fixed)"
            ));
        }
    }
    let take_string = |key: &str| -> Result<String, String> {
        match fields.get(key) {
            Some(Value::String(s)) => Ok(s.clone()),
            Some(Value::Float(f)) => Ok(format!("{f}")),
            Some(Value::Bool(b)) => Ok(b.to_string()),
            Some(other) => Err(format!(
                "pattern_promote: report.{key} must be String, got {}",
                other.type_name()
            )),
            None => Err(format!(
                "pattern_promote: report.{key} is required — the gate-report carries the \
                 full binding (no field is invented)"
            )),
        }
    };
    let report = ParsedReport {
        candidate_digest: take_string("candidate_digest")?,
        audit_verdict: take_string("audit_verdict")?,
        parent_cert_sha256: take_string("parent_cert_sha256")?,
        fitness_report_digest: take_string("fitness_report_digest")?,
        budget_spent: take_string("budget_spent")?,
        approve: take_string("approve")?,
        actor: match fields.get("actor") {
            Some(Value::String(s)) => s.clone(),
            Some(other) => {
                return Err(format!(
                    "pattern_promote: report.actor must be String, got {}",
                    other.type_name()
                ))
            }
            None => String::new(),
        },
    };
    Ok((handle_name, handle_digest, report))
}

/// The shared activation parse — ONE builder for both lanes (byte-identical
/// refusals by construction): parse the VERIFIED candidate source and
/// extract its single pattern declaration. The re-verification in
/// `pattern_promote_core` already rode the full audit; the parse here
/// cannot fail on a well-formed candidate, but the loud refusal stays.
/// The parse lives on the builtins seam (not on the lanes directly) —
/// the C4 intra-cycle edge ratchet stays frozen (№961 discipline).
#[cfg(feature = "rsi-intercepts")]
pub(crate) fn extract_single_pattern(src: &str) -> Result<crate::ast::PatternDecl, String> {
    let declarations = crate::parser::parse(src).map_err(|e| format!("parse error: {}", e))?;
    let mut pattern: Option<crate::ast::PatternDecl> = None;
    for d in &declarations {
        if let crate::ast::Declaration::Pattern(p) = d {
            if pattern.is_some() {
                return Err(crate::interpreter::values::coded_error(
                    crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
                    "pattern_promote: the candidate must declare exactly one pattern",
                ));
            }
            pattern = Some(p.clone());
        }
    }
    match pattern {
        Some(p) => Ok(p),
        None => Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
            "pattern_promote: the candidate declares no pattern",
        )),
    }
}

/// The shared promote core — ONE validation path for both lanes (the
/// №1123/№1124 one-builder discipline; byte-identical refusals by
/// construction). The lane supplies its stores (already locked), the
/// running program's category meets (the I2/S re-verification floor)
/// and the generation number the publication will produce; the core
/// validates, appends the lineage record and returns the decision.
pub fn pattern_promote_core(
    candidates: &mut [CandidateRecord],
    lineage: &mut LineageStore,
    parent_meets: &crate::pattern_ratchet::ParentMeets,
    generation: u64,
    args: &[crate::interpreter::values::Value],
) -> Result<PromoteDecision, String> {
    let (handle_name, handle_digest, report) = take_handle_and_report(args)?;
    let candidate_digest = report.candidate_digest;
    let audit_verdict = report.audit_verdict;
    let parent_cert = report.parent_cert_sha256;
    let fitness_report_digest = report.fitness_report_digest;
    let budget_spent = report.budget_spent;
    let approve = report.approve;
    let actor = report.actor;

    // ── I1: the digest binding — the report binds the handle's digest
    // and the audit verdict (the audit is the universal tax, №1124).
    if candidate_digest != handle_digest {
        return Err(crate::pattern_ratchet::audit_bypass_refusal(&format!(
            "the report's candidate_digest does not bind the handle's digest (the report \
             rides '{}', the handle carries '{}')",
            candidate_digest, handle_digest
        )));
    }
    if audit_verdict != crate::pattern_ratchet::AUDIT_VERDICT_PASS {
        return Err(crate::pattern_ratchet::audit_bypass_refusal(&format!(
            "the report's audit_verdict is '{}' — the ONLY promotable verdict is '{}'",
            audit_verdict,
            crate::pattern_ratchet::AUDIT_VERDICT_PASS
        )));
    }

    // ── The retained candidate must exist under the handle's digest —
    // a digest the process never compiled cannot promote (the
    // quarantine retention is the ONLY content path).
    let retained = match candidates.iter().find(|c| c.digest == handle_digest) {
        Some(c) => c.clone(),
        None => {
            return Err(crate::pattern_ratchet::audit_bypass_refusal(&format!(
                "no retained candidate under the digest '{}' — the quarantine store holds \
                 only the candidates THIS process compiled and audited (a foreign digest \
                 cannot promote)",
                handle_digest
            )));
        }
    };
    if retained.name != handle_name {
        return Err(crate::pattern_ratchet::audit_bypass_refusal(&format!(
            "the handle names '{}' while the retained candidate under its digest is '{}' — \
             the binding is tampered",
            handle_name, retained.name
        )));
    }

    // ── I6: the code layer rides ONLY the operator approve.
    if approve != APPROVE_OPERATOR {
        return Err(no_approval_refusal(&handle_name));
    }

    // ── The lineage: the freeze flag first (the drift→freeze posture),
    // then the chain verification, then the parent-certificate match.
    if lineage.frozen {
        return Err(lineage_break_refusal(
            "the lineage chain is FROZEN — a drifted link was recorded; promote refuses \
             fail-closed until an operator attests the chain (the ADR-0200 drift→freeze \
             posture)",
        ));
    }
    if let Err(e) = verify_lineage(&lineage.chain) {
        lineage.frozen = true;
        return Err(lineage_break_refusal(&format!(
            "the lineage chain drifted: {e} — the chain is FROZEN (the drift→freeze posture)"
        )));
    }
    let expected_parent = match lineage.chain.last() {
        Some(rec) => rec.cert_sha256.clone(),
        None => lineage_genesis(),
    };
    if parent_cert != expected_parent {
        return Err(lineage_break_refusal(&format!(
            "the report's parent certificate does not match the chain head (the report \
             rides '{}', the chain head is '{}') — the promote would fork the lineage; \
             rebuild the report against the current head",
            parent_cert, expected_parent
        )));
    }

    // ── The re-verification: the retained source re-rides the SAME
    // compile window (parse → structural contract → the full audit →
    // the I3 scan → the meet ratchet) and the recomputed digest MUST
    // match the handle (tamper evidence). A drift FREEZES the chain
    // (the retained candidate is a lineage link's content).
    let (name, kind, digest) = match crate::builtins::pattern_compile::reverify_candidate(
        &retained.src,
        &retained.sandbox,
        parent_meets,
    ) {
        Ok(ok) => ok,
        Err(e) => {
            lineage.frozen = true;
            return Err(lineage_break_refusal(&format!(
                "the retained candidate no longer passes its own compile window ({e}) — \
                 the chain is FROZEN (the drift→freeze posture)"
            )));
        }
    };
    if digest != handle_digest || name != handle_name {
        lineage.frozen = true;
        return Err(lineage_break_refusal(&format!(
            "the retained candidate drifted from its digest (recomputed '{}' / '{}', the \
             handle carries '{}' / '{}') — the chain is FROZEN (the drift→freeze posture)",
            name, digest, handle_name, handle_digest
        )));
    }
    // The learnable candidate activation is the distill lane's volume —
    // pattern_promote activates the CODE layer only (the honest scope).
    if kind != "pattern" {
        return Err(crate::interpreter::values::coded_error(
            crate::interpreter::values::CODE_PATTERN_CANDIDATE_INVALID,
            format!(
                "pattern_promote: the retained candidate is a '{kind}' — the learnable \
                 activation is the distill lane's volume; pattern_promote activates the \
                 code layer only"
            ),
        ));
    }

    // ── The append (the §4.3 form; the ADR-0200 fields are not cut).
    let mut record = LineageRecord {
        seq: lineage.chain.len() as u64 + 1,
        parent_cert_sha256: parent_cert,
        mutation_digest: handle_digest.clone(),
        fitness_report_digest,
        audit_verdict,
        budget_spent,
        actor,
        handle_digest: handle_digest.clone(),
        pattern_name: name.clone(),
        generation,
        cert_sha256: String::new(),
    };
    record.cert_sha256 = lineage_cert(&record);
    lineage.chain.push(record.clone());

    Ok(PromoteDecision {
        record,
        pattern_name: name,
        src: retained.src,
    })
}

/// The shared result constructor — the `Struct<PatternPromoted>` both
/// lanes return (byte-identical fields; the machine facts internal,
/// the pattern name untrusted — the caller-derived string).
pub fn make_promoted_struct(
    record: &LineageRecord,
    archived: bool,
) -> crate::interpreter::values::Value {
    use crate::interpreter::values::Value;
    let mut fields = std::collections::HashMap::new();
    fields.insert(
        "name".to_string(),
        Value::String(record.pattern_name.clone()),
    );
    fields.insert("seq".to_string(), Value::Float(record.seq as f64));
    fields.insert(
        "generation".to_string(),
        Value::Float(record.generation as f64),
    );
    fields.insert(
        "cert".to_string(),
        Value::String(record.cert_sha256.clone()),
    );
    fields.insert(
        "parent_cert".to_string(),
        Value::String(record.parent_cert_sha256.clone()),
    );
    fields.insert(
        "mutation_digest".to_string(),
        Value::String(record.mutation_digest.clone()),
    );
    fields.insert(
        "audit_verdict".to_string(),
        Value::String(record.audit_verdict.clone()),
    );
    fields.insert("archived".to_string(), Value::Bool(archived));
    Value::Struct {
        type_name: "PatternPromoted".to_string(),
        fields,
    }
}

/// The Rust-side report constructor — the tests' (and the serve
/// backends') twin of the language struct literal: the SAME fixed
/// vocabulary, `audit_verdict` pinned to the ONLY promotable verdict.
pub fn make_report_value(
    candidate_digest: &str,
    parent_cert: &str,
    fitness_report_digest: &str,
    budget_spent: i64,
    approve: &str,
) -> crate::interpreter::values::Value {
    use crate::interpreter::values::Value;
    let mut fields = std::collections::HashMap::new();
    fields.insert(
        "candidate_digest".to_string(),
        Value::String(candidate_digest.to_string()),
    );
    fields.insert(
        "audit_verdict".to_string(),
        Value::String(crate::pattern_ratchet::AUDIT_VERDICT_PASS.to_string()),
    );
    fields.insert(
        "parent_cert_sha256".to_string(),
        Value::String(parent_cert.to_string()),
    );
    fields.insert(
        "fitness_report_digest".to_string(),
        Value::String(fitness_report_digest.to_string()),
    );
    fields.insert(
        "budget_spent".to_string(),
        Value::Float(budget_spent as f64),
    );
    fields.insert("approve".to_string(), Value::String(approve.to_string()));
    Value::Struct {
        type_name: String::new(),
        fields,
    }
}

/// The fail-closed shadow of pattern_promote — unreachable WITH the
/// feature (the intercepts precede this stub on both lanes, the №748
/// posture) and the DEFAULT build's loud refusal (the RSI dispatch is
/// compiled out; ADR-0240 §2).
///
/// `pattern_promote(handle, report)` — the atomic activation of a
/// compiled candidate (№1125, issue #2337, wave RSI-1 "Substrate";
/// ADR-0240 §2/§4): ONE publication of a new immutable pattern-table
/// generation through the №1118 RCU mechanism, ONLY with a digest-bound
/// gate-report (`[RSI_AUDIT_BYPASS]` otherwise), the attest-lineage
/// append (`[RSI_LINEAGE_BREAK]` on a stale parent or a drifted link —
/// drift freezes the surface), the old implementation archived, the
/// operator approve required for the code layer
/// (`[RSI_PROMOTE_NO_APPROVAL]`).
pub(crate) fn builtin_pattern_promote_stub(
    _args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    Err(
        "pattern_promote: the RSI dispatch is compiled out (the `rsi-intercepts` feature \
         is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::interpreter::values::Value;

    /// The genesis anchor is deterministic, 64-hex, and lane-independent
    /// (both lanes compute the SAME string — the chain parity).
    #[test]
    fn the_genesis_anchor_is_deterministic_hex() {
        let g1 = lineage_genesis();
        let g2 = lineage_genesis();
        assert_eq!(g1, g2, "deterministic");
        assert_eq!(g1.len(), 64, "sha256 hex");
        assert!(g1.chars().all(|c| c.is_ascii_hexdigit()));
    }

    /// The cert is deterministic and moves on ANY field change (the
    /// hash-SSOT discipline).
    #[test]
    fn the_lineage_cert_binds_every_field() {
        let mk = |actor: &str, budget: &str| LineageRecord {
            seq: 1,
            parent_cert_sha256: lineage_genesis(),
            mutation_digest: "d".repeat(64),
            fitness_report_digest: "f".repeat(64),
            audit_verdict: "pass".to_string(),
            budget_spent: budget.to_string(),
            actor: actor.to_string(),
            handle_digest: "d".repeat(64),
            pattern_name: "p".to_string(),
            generation: 1,
            cert_sha256: String::new(),
        };
        let r = mk("", "0");
        let c1 = lineage_cert(&r);
        let c2 = lineage_cert(&r);
        assert_eq!(c1, c2, "deterministic");
        assert_eq!(c1.len(), 64);
        let r_actor = mk("op", "0");
        assert_ne!(c1, lineage_cert(&r_actor), "the actor rides the cert");
        let r_budget = mk("", "7");
        assert_ne!(c1, lineage_cert(&r_budget), "the budget rides the cert");
    }

    /// The chain verifier: a fresh chain verifies; a tampered cert, a
    /// seq gap, or a broken parent linkage each refuse naming the link.
    #[test]
    fn verify_lineage_catches_the_drifted_link() {
        let mut rec = LineageRecord {
            seq: 1,
            parent_cert_sha256: lineage_genesis(),
            mutation_digest: "d".repeat(64),
            fitness_report_digest: "f".repeat(64),
            audit_verdict: "pass".to_string(),
            budget_spent: "0".to_string(),
            actor: String::new(),
            handle_digest: "d".repeat(64),
            pattern_name: "p".to_string(),
            generation: 1,
            cert_sha256: String::new(),
        };
        rec.cert_sha256 = lineage_cert(&rec);
        assert!(verify_lineage(&[rec.clone()]).is_ok(), "the fresh chain");
        // The tampered cert.
        let mut tampered = rec.clone();
        tampered.cert_sha256 = "0".repeat(64);
        assert!(verify_lineage(&[tampered]).is_err());
        // The seq gap.
        let mut gap = rec.clone();
        gap.seq = 5;
        gap.cert_sha256 = lineage_cert(&gap);
        assert!(verify_lineage(&[gap]).is_err(), "the seq must be 1");
        // The broken parent linkage on the second record.
        let mut rec2 = rec.clone();
        rec2.seq = 2;
        rec2.parent_cert_sha256 = "x".repeat(64);
        rec2.cert_sha256 = lineage_cert(&rec2);
        assert!(verify_lineage(&[rec, rec2]).is_err());
    }

    /// The argument contract: 2 args, Struct<PatternHandle> handle, the
    /// fixed report vocabulary (unknown keys refuse — №281).
    #[test]
    fn take_handle_and_report_validates_loudly() {
        let mut handle_fields = std::collections::HashMap::new();
        handle_fields.insert("name".to_string(), Value::String("p".to_string()));
        handle_fields.insert("digest".to_string(), Value::String("d".repeat(64)));
        let handle = Value::Struct {
            type_name: "PatternHandle".to_string(),
            fields: handle_fields,
        };
        let mut report_fields = std::collections::HashMap::new();
        report_fields.insert(
            "candidate_digest".to_string(),
            Value::String("d".repeat(64)),
        );
        report_fields.insert("audit_verdict".to_string(), Value::String("pass".into()));
        report_fields.insert(
            "parent_cert_sha256".to_string(),
            Value::String(lineage_genesis()),
        );
        report_fields.insert(
            "fitness_report_digest".to_string(),
            Value::String("f".repeat(64)),
        );
        report_fields.insert("budget_spent".to_string(), Value::Float(0.0));
        report_fields.insert("approve".to_string(), Value::String("operator".into()));
        let report = Value::Struct {
            type_name: String::new(),
            fields: report_fields,
        };
        // The valid pair (the two-arg slice built through a binding —
        // the pair order is (handle, report)).
        let first_arg = handle.clone();
        let args_pair = [first_arg, report.clone()];
        let ok = take_handle_and_report(&args_pair).expect("the valid pair");
        assert_eq!(ok.0, "p");
        assert_eq!(ok.2.approve, "operator");
        // The foreign struct is not a handle.
        let not_handle = Value::Struct {
            type_name: "Other".to_string(),
            fields: std::collections::HashMap::new(),
        };
        let foreign_pair = [not_handle, report.clone()];
        assert!(take_handle_and_report(&foreign_pair).is_err());
        // The unknown report key refuses.
        let mut bad = std::collections::HashMap::new();
        bad.insert("wat".to_string(), Value::String("x".to_string()));
        let bad_report = Value::Struct {
            type_name: String::new(),
            fields: bad,
        };
        let good_handle = handle;
        let rogue_pair = [good_handle, bad_report];
        let err = take_handle_and_report(&rogue_pair).expect_err("№281 loud refusal");
        assert!(err.contains("unknown report field 'wat'"), "{err}");
        // The arity.
        assert!(take_handle_and_report(&[]).is_err());
        assert!(take_handle_and_report(&[Value::Unit]).is_err());
    }
}
