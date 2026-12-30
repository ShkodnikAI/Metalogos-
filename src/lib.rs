// ── METALOGOS — library root ──────────────────────────────────────────
// Exposes: parser, interpreter, LLM client, semantic analysis, run_program for binary + tests.
//
// Наряд №29 §6.4: deny clippy::unwrap_used / clippy::expect_used in non-test code.
// All production unwrap/expect calls have been eliminated (Наряд №29 Blocks 3.1–3.4).
// Grammar invariant .expect() calls in parser.rs are allowed via module-level #![allow].

#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

/// Grammar/ABI revision counter.
/// Increment when making incompatible changes to the grammar
/// (grammar.pest) or bytecode format that would cause .mlog files
/// or .mbc bytecode compiled under a different revision to behave
/// incorrectly. This is a visible diagnostic marker, not a full
/// compatibility contract.
pub const GRAMMAR_REV: u32 = 1;

pub mod approval; // №860 (ADR-0205, wave 75 — W-D): the typed approval mandate — the pure carrier of the human consent/oversight decision over the grant contour
pub mod ast;
pub mod capability; // №844 (ADR-0203, wave 72 — W-B): the typed capability carrier — the read-only view over the grant ledger (the single consumption contract)
pub mod compliance; // №867 (ADR-0206, wave 76 — W-E): the compliance attestation — the pure carrier of a verifiable claim + the append-only attestation map over the referenced parents (the C1 kernel; the nn/attest C4 domain stays untouched — the dedup guard)
pub mod compliance_pack; // №868 (ADR-0206, wave 76 — W-E): the evidence-package compiler — the deterministic, digest-pinned export of the attestation map (the sellable artifact; the v1 line contract)
pub mod decision_trace; // №892 (ADR-0210, wave 80 — W-I): DecisionTrace — the typed, append-only, verifiable trace of one irreversible decision (the 8G/C8 kernel; REPLAY_MATCH is the RECONCILIATION of a claim against the record, never a bit-for-bit replay — honest-limits №588; the trace rides the existing Ledger ACTION contour ADR-0167, never a parallel store; the version line reads through the ProviderContract №879; the refusal classes stay the frozen №385 set; privacy — digests, never raw payloads)
use crate::audit::{audit_category_a, Severity};
pub mod attest_bundle; // №1143 (issue #2407, волна W-C — C1c): the attest bundle — the signed, timestamped, declared artifact over the №868 evidence package: RFC 8785 canonical JSON (the integer subset, fail-closed), ed25519 (the seed from METALOGOS_ATTEST_KEY — no key is a loud refusal), the RFC 3161 mechanics (the pure DER layer; the TSA request rides the CLI), the deterministic declaration.md, the third-party --verify (exit 0 = valid, 1 = the loud reason); the dedup guard of ADR-0206 §5 — the RSI AttestCmd-verify lane untouched, the names do not intersect
pub mod audit;
pub mod audit_export; // №1142 (issue #2406, волна W-C — C1b): the SARIF 2.1.0 export of the static audit report — `mlog audit --format sarif`; reads the public audit structures + the №1141 registry (the embedded SSOT), fails closed on an unknown rule id / a broken span; EXPORT ONLY — zero audit semantics change, no structured fixes[] (the audit carries none — the honest scope)
pub mod audit_ops;
pub mod builtins;
pub mod limits;
pub mod secret_label;
// №1161 (issue #2459, волна W-F): the secret-shape scanner as its own
// LEAF — the patterns moved OUT of audit.rs verbatim (the №1135
// split-debt ratchet); ONE scanner, two callers (the audit SECRETS
// check + the declaration autogeneration). Zero behavior change.
pub mod secret_scan;
// №544 (gh#882) step 2: the SQL lane's label semantics — the leaf module
// the audit's check_sql_dynamic consumes (the Labeled migration).
pub mod sql_label;
// №544 (gh#882) step 3: the HTML lane's label semantics — the leaf module
// the audit's check_html_injection consumes (the Labeled migration).
pub mod html_label;
// Naryad #475 (issue #723): the filesystem FACADE — every program-
// influenced file operation enters here (the №455 gate + the hard
// write-deny + the serve data-dir containment); the clippy.toml
// disallowed-methods ratchet keeps the raw std::fs methods out.
pub mod fs_gate;
// Наряд №335 (spec §7.2 v2): consent ledger — subject/scope/TTL records
// for every grant and revocation (process-local SQLite; export = egress).
pub mod consent;
// Naryad #390 (ADR-0155): Grant algebra — capability ledger + scope math.
pub mod grants;
// Naryad #387 (ADR-0149 D1/D6): LikenessToken — the opaque likeness
// consent credential (challenge/verify ritual + registry).
pub mod likeness;
// Naryad #392: DenyEvent — the typed deny-reason vocabulary + event
// contract shared by the static gate, the TW interpreter and the VM.
pub mod deny;
// №854 (ADR-0204, wave 74 — W-C): the Portable Refusal Algebra — the
// refusal as a VALUE of a finite lattice (join/meet over the frozen
// №392 vocabulary); dependency-free by contract (ADR-0204 §3) so the
// №855 WASM facade compiles this very source for wasm32.
pub mod distill_hub;
pub mod refusal_algebra;
// Naryad #393 (ADR-0167): Action Ledger v1 — signed append-only journal
// of actions (prev-hash chain + Ed25519 per-record signatures; the
// in-toto/PROV export profile is ADR-0157). The external verifier
// (`mlog ledger verify`) reads only the exported file.
pub mod ledger;
// №1164 (issue #2470, волна W-G — G2): the incident-report producer —
// the ONE assembly routine of the one-contour forensic artifact
// (ADR-0246 §2: the verbatim chain + the trace rows + the anchor
// material + the SHA-256 digest pin; deterministic, fail-closed, the
// kernel consumed never rewritten — the №415 verify machinery is the
// only parse/verify path).
pub mod incident_report;
// №1169 (issue #2481, волна W-H — H2): the audit-evidence producer — the
// ONE assembly routine of the deterministic, digest-pinned evidence
// package for the external audit (ADR-0247 §2; the five parts in the
// fixed canonical order — the snapshot anchor, the machine facts quoted
// VERBATIM from their own SSOTs, the evidence index, the repro commands,
// the SHA-256 digest pin; the fail-closed refusals over the frozen №385
// classes; the CLI `mlog audit evidence build|verify` delegates here —
// the surfaces cannot drift apart byte-wise).
pub mod audit_evidence;
// Наряд №316 (issue #403): SSOT-классификация builtins — роль × метка ×
// обратимость. Статическая карта + тесты покрытия 100% (устав §11 Шаг 3).
pub mod backends;
pub mod backends_weights;
pub mod builtins_classification;
// №1039 (ZG-8, issue #2144, ADR-0230): the clearance-matrix property
// harness — the №1032 matrix held by PROPERTY (the synthetic
// label×sink sweep, the seeded determinism, the minimal counterexamples;
// the policy mutation breaks the run).
pub mod bytecode;
// №1117 (issue #2328, wave RSI-1 "Substrate", ADR-0240 §3): the I2
// three-axis meet-ratchet profile — ONE clearance_profile function over
// the audit-owned dictionaries (ACTION_BRIDGE / SINK_FUNCTIONS /
// SINK_CLASSES), the axis-I signature pin, the digest riding the
// PatternHandle lineage binding, the [RSI_CLEARANCE_LOOSENING]
// comparator (the enforcement wiring is №1124's volume).
pub mod clearance_profile;
pub mod compiler;
pub mod db_ops;
pub mod depth_guard; // №958 (the audit 12.11 M-1): the AST-walk depth guard — the second line under the parser pre-scan
pub mod doc_tests;
pub mod embeddings;
pub mod error;
/// №1116 (issue #2327): the unified interceptor registry — ONE table of
/// the intercept rows, ONE resolver; both lanes resolve their intercepted
/// builtins through it (parity by construction — the `reflex_load_dispatch`
/// precedent, №748). The RSI rows ride the `rsi-intercepts` compile
/// feature: the default build carries NONE (ADR-0240 §R1 — the mandatory
/// seam for the RSI-1 intercepts).
pub mod intercept_registry;
pub mod interpreter;
pub mod jurisdiction; // №886 (ADR-0209, wave 79 — W-H): the jurisdiction-aware policy compilation — JurisdictionRule + the append-only JurisdictionMatrix + the fail-closed compile site (the 8D-2/C10 kernel; the KPI C10 — 100% of the rules carry norm_ref + checked_at — is a machine check; the refusal rides the existing classes, №385 frozen; the rights SSOT ADR-0203 never widened, the egress SSOT ADR-0207 never duplicated)
pub mod labels;
pub mod llm;
/// №1153 (gh#2449, волна W-E — E2, ADR-0244 §2.1): the LOCAL provider
/// rungs of the offline execution contract — the replay session lane
/// (byte-exact), the in-process GGUF lane (candle, off-by-default,
/// greedy-pinned) and the offline gate seam (`offline_enforced` /
/// `check_net_gate` — the №1155 behavioral leg reads the same body).
/// The transport of the llama.cpp engine lane rides the existing
/// dispatch (llm.rs, the Colibri own-fn precedent); this module carries
/// the lane bodies, the env names and the refusal builders.
pub mod llm_local;
pub mod mcp_session; // №793: the MCP stdio session layer (the gateway upstream pool form)
pub mod model_passport; // №838 (ADR-0202, wave 71 — W-A): the model passport — the License-Typed Model Layer (the 8D-1 subphase)
pub mod pattern_ratchet; // №1124 (issue #2336, ADR-0240 §3): the I1+I3 ratchet of pattern_compile — the no-self-grant scan, the cross-generation meet check (I2 — №1117's ONE shared profile, consumed here), the [RSI_SELF_GRANT]/[RSI_AUDIT_BYPASS] classes
/// №1159 (issue #2456, волна W-F, ADR-0245 §2.1/§2.2): the file-based
/// policy-pack loader + the program-level policy gate + the serve model
/// gate — the pack is DATA mapped 1:1 onto the kernel's
/// `JurisdictionRule` rows (the load-site REFUSING constructor re-run,
/// the SHA-256 digest over the canonical serialization, №828/№868);
/// the assembled matrix feeds the SAME `compile_jurisdiction_policy`
/// the MCP narrowing uses (one composition, ADR-0196/ADR-0209 §3);
/// deny/uncovered refuse, limit marks, a jurisdiction never widens a
/// right (ADR-0203); the vocabulary stays frozen (№385).
pub mod policy_pack;
pub mod property;
/// №1119 (issue #2330, ADR-0240 §3): the sealed holdout — seal as a
/// compile-time capability: the immutable path set installed from the
/// gate declarations (the harvest — №1126), the O(1) lookups on the
/// shared sandbox seam, the reserved `sealed` user word on the loaded
/// strings (NO new label axis), the fail-closed write refusal.
pub mod seal_set;
// №1127 (issue #2339, ADR-0240 §5): the improvement-loop governor — the
// budget execution of the declared gate block (№1126), the loud
// Degraded(t) trace on every refusal, the digest-only verification
// ledger and the unverified-training guard.
pub mod governor;
// №1128 (issue #2340, wave RSI-1 "Substrate", plan RSI §6): the RSI
// promote-corpus call-shape pins — the static twins of the №1122–№1127
// runtime refusals riding the shared semantic walk (the №1121
// discipline); the SAME shared refusal builders keep the classes
// byte-identical with the feature-gated dispatch vocabulary.
pub mod rsi_corpus_pins;
pub mod sink_receipt;
/// №1067 (MX-006, issue #2220): the skill registry — the host-owned
/// store (provenance path/repo + sha256, the pending → approved
/// lifecycle, the append-only journal); `skill_read` is the only
/// in-language door to skill content (approved + digest-verified).
pub mod skills;
/// №685 (gh#1252, В44): the shared template tokenizer + the raw-insert
/// scan — the UNGATED home (render() is ungated, the raw-insert gates
/// must hold on every configuration; the gated template_render engine
/// imports the same source — no second parser, no drift).
pub(crate) mod template_scan;
// №567 (gh#931; the crate-split stage 2): the transport modules
// (`mcp_policy`, `mcp_server`, `server`) MOVED to the metalogos-server
// crate (metalogos-server/src/lib.rs) together with the `mlog` bin and
// the 38 consumer test files. The move is a Cargo-graph necessity — the
// package cycle metalogos -> metalogos-server -> metalogos is
// forbidden — and it is NOT a silent API removal (the №524 rule): the
// paths re-bind mechanically (`metalogos::server::*` →
// `metalogos_server::server::*`), the CLI surface is unchanged, and
// the direction is one-way (this crate cannot and does not depend on
// the transport).
pub mod media;
pub mod media_ops;
pub mod memory_graph;
pub mod memory_ops;
pub mod memory_store;
pub mod provenance; // №873 (ADR-0207, wave 77 — W-F): ProvenanceManifest — the typed provenance fact of an I/O boundary crossing + the append-only map over the crossings (the 8C/C3 shared-layer kernel; the vision/provenance C2PA domain and the ADR-0206 attest contour stay untouched — the dedup guard)
pub mod provider_contract; // №879 (ADR-0208, wave 78 — W-G): ProviderContract — the provider-agnostic contract of the LLM layer (capabilities + limits + health semantics; the NAMED VIEW over the Provider/RealLlm/MockLlm/ProviderHealth/SmartRouter parents — the 8E-1/C5 kernel; the roster refusal rides the existing LLM_PROVIDER_UNAVAILABLE class)
pub mod recipe_ops;
pub mod runtime_ops;
// Наряд №350: the typed Memory<K> layer — label-typed containers over
// the process-global registry; at-rest AES-GCM under per-subject keys,
// consent-gated private opens, audited sink reads/exports.
pub mod memory_typed;
pub mod nn;
pub mod parser;
// Наряд №325 (issue #419, ADR-0161): compatibility profiles —
// `profile legacy { egress: permissive_with_audit }` switches the
// №325 SINK_CLEARANCE gate into advisory mode (audit events, not errors).
pub mod profile;
// Наряд №952 (issue #1919, the audit 12.11 — P0, ADR-0156 §5): the
// runtime VALUE labels — the second line of defense. The label rides the
// value at runtime on BOTH backends (TW interpreter + bytecode VM): the
// SSOT classification seeds sources, operations propagate the join, the
// sanitizers strip per the static policy table, kv/mem/sessions preserve
// within the process, and the sink dispatcher refuses with THE SAME
// clearance rule the static gate applies (one rule, two lanes).
pub mod runtime_labels;
pub mod serve;
// №466 (gh#687) group 4 (reflex): the shared live module — the seven reflex
// builtins' name literals leave both backends; the bodies were already
// shared in src/builtins/reflex.rs since №179b/№180/№187/№193.
pub mod reflex_ops;
// Наряд №348 (ADR-0172): the real session model — process-global
// session registry, wake/interrupt queues, duty-profile runtime state;
// every transition is an Action-Ledger record (surfaces №393/№415).
pub mod duplex;
pub mod embodied;
pub mod session;
// №466 (gh#687) group 3 (sessions): the shared live module — the five conv
// builtins and the consent name pair leave both backends.
pub mod session_ops;
// Наряд №286: shared JSON-Schema validation (ADR-0133) — один валидатор
// для call_llm_schema и json_validate (дифференциальный контракт «ни одного
// нового правила»).
pub mod schema;
// Наряд №440 (P1, feature/forecast): the forecasting domain —
// SeriesHandle/ForecastHandle over the `timeseries` registry class, the
// degradation ladder (timesfm-2.5 -> statsforecast -> seasonal_naive),
// the LabelJoin taint transfer and the gated forecast export (the
// typed FORECAST_TAINTED refusal + the forecast.* ledger family).
pub mod forecast;
// №558 (issue #919; the audit 02.10 M-8): the ONE module-search rule —
// the runtime loader, the compiler's resolve_import and the semantic
// static resolution all call resolve_module_file (the SSOT).
pub mod module_path;
pub mod semantic;
pub mod semantic_census;
pub mod semantic_types;
pub mod util;
pub mod video;
pub mod vision;
pub mod vm;
pub mod vm_pool;
pub mod voice;
// №1063 (MX-003, issue #2213, ADR-0235): the wave runtime — the pure planner
// over the caller's wave document (wave_plan: the requires DAG, the blocked
// and the ready sets; the anti-heroism attempt/budget limits → pause +
// escalation; wave_report: the Markdown wave report). State-less by
// construction: the ticket list IS the carrier.
pub mod waves;

// №1065 (MX-005, issue #2215): the machine-graph-v1 export — the Стапель
// canvas graph → .mlog flows. A PURE text transform (src/graph_compile.rs):
// the v1 schema is the linear chain between the canonical terminals, a
// pattern node's id IS its pattern name, and the round-trip runs the REAL
// parser — the ids survive structurally or the export refuses.
pub mod graph_compile;

// №921 (ADR-0220, wave 84 — W-L2): the vertical-profiles kernel —
// VerticalProfile + the append-only vertical registry + the fail-closed
// vertical_verdict (the 8H-2/C13а kernel; the six mandatory contours
// consumed BY REFERENCE — jurisdiction №888, approval №862, trace №892,
// taint №905, license №841, the frozen №385 vocabulary as the
// version-pin; the carrier digest pin G5/№828; no default attach — the
// undeclared manifest verifies with zero behavioral mutations; the
// profile ≠ certification ≠ legal advice, the C10 frame).
pub mod vertical;

/// Parse and execute a .mlog program. Returns the flow output (if any),
/// with mutate status messages prepended if present.
/// [TW-ORACLE] №808: the TW entry — the REFERENCE oracle runner (ADR-0197):
/// the user executor is `run_program_on_vm`; this lane rides `--reference`
/// and the CI comparisons only.
pub fn run_program(source: &str) -> Result<Option<String>, String> {
    run_program_with_dir(source, std::path::PathBuf::from("."))
}

/// Parse and execute a .mlog program with an explicit base directory for module resolution.
pub fn run_program_with_dir(
    source: &str,
    base_dir: std::path::PathBuf,
) -> Result<Option<String>, String> {
    // №1033: the label-state window — install → run gates → execution —
    // serialized against every other thread's compile/run window (the
    // label-policy state is process-ambient; see runtime_labels::label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    // №983: the quarantine record ids are per-RUN deterministic — the
    // sequence resets at every program start (see Vm::run for the twin).
    crate::builtins::consent::reset_quarantine_seq();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;

    // №1032: the vocabulary snapshot before the run gates read annotations.
    crate::runtime_labels::install_user_policy(&declarations);

    // №1058: the jobs rung install from the parsed declarations — one
    // install shape for both executor lanes (the interpreter walk below
    // re-asserts; the reset keeps the rung program-local).
    crate::builtins::jobs::install_jobs_state(&declarations);

    enforce_run_gates(&declarations, &base_dir, source)?;

    let mut interp = interpreter::Interpreter::new();
    interp.set_base_dir(base_dir);
    let output = interp.run(declarations)?;

    // Prepend mutate log messages to output
    let mutate_log = interp.take_mutate_log();
    if mutate_log.is_empty() {
        Ok(output)
    } else {
        match output {
            Some(flow_output) => {
                let mut result = mutate_log.join("\n");
                result.push('\n');
                result.push_str(&flow_output);
                Ok(Some(result))
            }
            None => Ok(Some(mutate_log.join("\n"))),
        }
    }
}

/// №800 (gh#1547, V3): the SHARED run gates — the exact refusal set the
/// TW run path applies before execution (Category A + the №523 semantic
/// gate over the statically-import-merged declarations). The VM run lane
/// (`run_program_on_vm`) feeds the SAME body: the user path has ONE gate
/// set (ADR-0197) — switching the executor underneath cannot change what
/// the gates refuse (the №535 n535_run_missing_import_blocks pin caught
/// the VM lane refusing a missing import with a raw io error and no №523
/// stamp — a gate divergence, not a wording nit).
fn enforce_run_gates(
    declarations: &[ast::Declaration],
    base_dir: &std::path::Path,
    source: &str,
) -> Result<(), String> {
    // Наряд №98: enforce Category A security invariants before execution.
    // SQL_DYNAMIC, SECRET_LEAK, HTML_INJECTION are now compile-time errors.
    // We call audit_category_a directly (not check_program) because the
    // interpreter resolves imports at runtime — check_program would
    // false-positive on "undefined function" for imported symbols.
    let cat_a = audit_category_a(declarations, "");
    let cat_a_errors: Vec<String> = cat_a
        .iter()
        .filter_map(|f| match f.severity {
            Severity::Error | Severity::Warning => Some(format!("[{}] {}", f.check_id, f.message)),
            Severity::Info => None,
        })
        .collect();
    if !cat_a_errors.is_empty() {
        return Err(format!(
            "Category A security invariant violated:\n{}",
            cat_a_errors.join("\n")
        ));
    }

    // Наряд №181 (ADR-0117 §2-3): enforce distill_to semantic checks at
    // run_program time too (not just `mlog check`).
    //
    // Наряд №523 (audit 30.09 N-1, release-block): EVERY semantic::check_program
    // error now blocks the run path. The №181-era substring filters
    // (`contains("distill_to")`, `contains("[DENY_")`) are gone — a
    // message-substring filter is a liar-class mechanism: with only two
    // classes blocking, `if is_admn(user)` on an undefined `is_admn`
    // evaluated to the truthy string "[ERROR: unknown function ...]" and
    // a security check became its own bypass. Exemptions classify ONLY by
    // the structured kind in `semantic::is_exempt_from_blocking` (the ONE
    // explicit place), never by substring. Imports are resolved
    // STATICALLY first (same file-lookup rule as the runtime loader), so
    // symbols merged from imported modules are known to the pass — the
    // historical false-positive class that once justified NOT blocking
    // (see the №98 note above) is gone.
    {
        let (module_decls, module_groups) = semantic::resolve_import_groups(declarations, base_dir)
            .map_err(|e| format!("Compilation error (Naryad #523): {}", e))?;
        // №954 (the audit 12.11 H-2): the capability permit roster comes
        // from the ENTRY program only — an imported `profile capability`
        // is the dependency self-grant, refused BEFORE any execution.
        crate::capability::check_imported_capability_groups(
            declarations,
            &semantic::ImportModuleGroup::flattened_capability_profiles(&module_groups),
        )?;
        let mut merged_decls = module_decls;
        merged_decls.extend(declarations.to_vec());
        let sem_result = semantic::check_program(&merged_decls);
        // №802: the allow-comment suppressions are honored on the run
        // path too (the checked surface and the run gate must agree —
        // a suppressed-at-check program must not refuse at run).
        // №897: the suppressions apply PER MODULE — each finding is
        // matched against its own module's source text (the №802
        // multi-file honest limitation is closed; one module's
        // allow-comment cannot launder another module's access).
        let mut sem_errors = sem_result.errors;
        sem_errors = semantic::filter_suppressed_unchecked_per_module(
            sem_errors,
            declarations,
            source,
            &module_groups,
        );
        let blocking: Vec<&semantic::SpannedError> = sem_errors
            .iter()
            .filter(|err| !semantic::is_exempt_from_blocking(err.kind))
            .collect();
        if !blocking.is_empty() {
            // №479: the refusal carries the FIRST blocking finding's stable
            // code at position 0 — machine consumers read the class, not
            // the prose (mirrors the bytecode compiler's coded errors).
            let code = blocking.iter().find_map(|err| err.kind.stable_code());
            let stamp = code.map(|c| format!("[{}] ", c)).unwrap_or_default();
            let lines: Vec<String> = blocking
                .iter()
                .map(|err| semantic::format_blocking_line(err))
                .collect();
            return Err(format!(
                "{}Compilation error (Naryad #523): semantic findings block execution:\n{}",
                stamp,
                lines.join("\n")
            ));
        }
    }

    Ok(())
}

/// Static security audit on a .mlog program (ADR-0057).
/// Analyzes without executing; returns AuditResult with findings.
pub fn audit_program(source: &str) -> Result<audit::AuditResult, String> {
    // №1033: the audit's label-state window (its probes may execute — the
    // runtime twin reads the ambient facts) serialized; see label_gate.
    let _label_gate = crate::runtime_labels::label_gate();
    audit::audit_program(source)
}

/// Parse and check a .mlog program without execution.
/// Returns an AnalysisResult with errors and warnings.
pub fn check_program(source: &str) -> Result<semantic::AnalysisResult, String> {
    // №1033: the label-state window — install → annotation parse → gates —
    // serialized against every other thread's compile window; see label_gate.
    let _label_gate = crate::runtime_labels::label_gate();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    // №1032: the vocabulary snapshot before ANY annotation parse.
    crate::runtime_labels::install_user_policy(&declarations);
    let mut result = semantic::check_program(&declarations);
    // №1128 (issue #2340, wave RSI-1 "Substrate", plan RSI §6): the RSI
    // promote-corpus call-shape pins ride the check surface (the №1121
    // discipline — the RSI-wave pins live on the common check,
    // byte-identical on both lanes). The pass sits on the ENTRY (this
    // function), not inside semantic.rs — the C4 acyclicity ratchet:
    // the pins' module calls the shared refusal builders
    // (pattern_ratchet / governor / seal_set / clearance_profile), and
    // an edge BACK from semantic.rs would seal those into one SCC. The
    // refusals are built by the SAME builders the feature-gated
    // dispatches call, so the `[RSI_*]` classes and the refusal bytes
    // match the runtime vocabulary (the mutation probe: disabling a
    // builder goes RED on its corpus slot).
    for (msg, span) in rsi_corpus_pins::rsi_call_pins(&declarations) {
        result.errors.push(semantic::SpannedError::at(msg, span));
    }
    // №802: the explicit allow-comment suppressions are honored where
    // the span lines map to THIS source.
    result.errors = semantic::filter_suppressed_unchecked(result.errors, source);
    Ok(result)
}

/// Parse and check a .mlog program, resolving imports against an optional
/// root file.  When `root` is Some(path), the root file is parsed and its
/// imports are resolved STATICALLY (parsing + declaration collection over
/// the import graph, the №523 mechanism) — the root is NEVER executed.
/// This allows `mlog check dept/utils.mlog --root app.mlog` to see patterns
/// imported from std/.
///
/// №953 (the audit 12.11, C-2 — gh#1920): the previous form EXECUTED the
/// root program (`Interpreter::run`, since 2026-06-11) "to resolve
/// imports" — the root's flows, top-level effects and print output ran
/// BEFORE the analysis, without the Category-A gates `mlog run` applies
/// (the probe: `mlog check leaf.mlog --root root2.mlog` printed the
/// secret and wrote the file). The command's contract is analysis, not
/// execution: the import graph is now resolved statically and zero code
/// runs. Pinned by `tests/naryad_953_check_root_static.rs` (the file is
/// NOT created, the analysis results are corpus-identical) and by the
/// flipped №948 boundary pin B10.
pub fn check_program_with_root(
    source: &str,
    root: Option<&std::path::Path>,
) -> Result<semantic::AnalysisResult, String> {
    // №1033: the label-state window serialized BEFORE the parse (the
    // annotation parse reads the vocabulary; see label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;

    // №1032: the vocabulary snapshot before ANY annotation parse (the
    // --root static path installs its own declarations first).
    crate::runtime_labels::install_user_policy(&declarations);

    // №954 (the audit 12.11 H-2): the imported capability-profile refusal
    // (or nothing) — captured on the static-resolution path below, ridden
    // by the AnalysisResult.
    let mut imported_profile_error_954: Option<String> = None;
    // №XXXX (the check --root suppression surface): the import groups for
    // the per-module №802 filter — the same geometry the №897 run gate
    // uses (lib.rs enforce_run_gates). Empty when no root.
    let mut module_groups_953: Vec<semantic::ImportModuleGroup> = Vec::new();

    // If no root file, just check the file in isolation
    // №954 (the office CI form `mlog check app.mlog --root app.mlog`): when
    // the checked file IS the root, the same source must enter the merged
    // list ONCE — the executed-interpreter form deduplicated by name
    // (collect_declarations is name-keyed); the static form keeps that
    // contract explicitly (the duplicate findings would be noise).
    let mut same_source_954 = false;
    let root_decls = match root {
        Some(root_path) => {
            // №475: the check/root-source loader — the CLI boundary (argv
            // paths, author-controlled), outside the program-runtime
            // sandbox domain.
            #[allow(clippy::disallowed_methods)]
            let root_source = std::fs::read_to_string(root_path)
                .map_err(|e| format!("cannot read root file {:?}: {}", root_path, e))?;
            let root_dir = root_path
                .parent()
                .unwrap_or(std::path::Path::new("."))
                .to_path_buf();
            let parsed_root = parser::parse(&root_source)
                .map_err(|e| format!("parse error in root file: {}", e))?;
            // №953 (the audit 12.11 C-2): STATIC import resolution — the
            // same №523 mechanism the run gates use. Zero execution: no
            // Interpreter is constructed on this path at all.
            let (module_decls, module_groups) =
                semantic::resolve_import_groups(&parsed_root, &root_dir)
                    .map_err(|e| format!("import resolution (№953 static): {}", e))?;
            // №954 (the audit 12.11 H-2): the imported capability profile
            // is the dependency self-grant — the check refuses (or, in
            // the №954 transition window, warns loudly). The error rides
            // the AnalysisResult below (result is built after the merge).
            imported_profile_error_954 = crate::capability::check_imported_capability_groups(
                &parsed_root,
                &semantic::ImportModuleGroup::flattened_capability_profiles(&module_groups),
            )
            .err();
            // №954: the root==file detection rides the SOURCE text — the
            // checked file's declarations are then already present in the
            // merged list; no second copy.
            same_source_954 = source == root_source;
            // №XXXX: the groups carry the imports' sources into the
            // per-module №802 filter below; the root file's own body
            // joins them as a group of its own (its allow-comments
            // sanction its own findings). Skipped when the checked file
            // IS the root — the entry bank owns that text already, and
            // double-banking would inflate the sanctioned multiset (the
            // laundering hole the per-(code, variable) quota closes).
            module_groups_953 = module_groups;
            if !same_source_954 {
                module_groups_953.push(semantic::ImportModuleGroup {
                    declarations: parsed_root.clone(),
                    source: root_source.clone(),
                    capability_profiles: Vec::new(),
                });
            }
            let mut merged = module_decls;
            merged.extend(parsed_root);
            merged
        }
        None => vec![],
    };

    // Merge: root declarations first, then the file being checked
    let mut all_decls = root_decls;
    if !same_source_954 {
        // №1018: cloned — `declarations` stays owned by the entry bank of
        // the per-module №802 filter below.
        all_decls.extend(declarations.clone());
    }

    let mut result = semantic::check_program(&all_decls);
    // №954: the imported capability-profile refusal (or nothing) rides
    // the analysis result — `mlog check` reports it like any finding.
    if let Some(e) = imported_profile_error_954 {
        result
            .errors
            .push(semantic::SpannedError::at(e, ast::Span::unknown()));
    }
    // №1128 (issue #2340, wave RSI-1 "Substrate"): the RSI promote-corpus
    // call-shape pins ride the check surface (the №1121 discipline) — the
    // entry-level placement keeps the C4 acyclicity ratchet intact (the
    // pins' module stays BELOW no layer: nothing imports it back).
    for (msg, span) in rsi_corpus_pins::rsi_call_pins(&all_decls) {
        result.errors.push(semantic::SpannedError::at(msg, span));
    }
    // №802: the allow-comment suppressions. №XXXX: they apply PER MODULE —
    // the №897 geometry on the check --root path. The checked file is the
    // entry; the groups carry the imports and (when the root is a
    // different file) the root's own body. A group whose source is the
    // entry's own text is dropped from the bank (the entry bank owns it —
    // double-banking would inflate the sanctioned multiset; the
    // fail-closed direction is under-banking). Without this, an
    // allow-comment sitting in an imported module is invisible to the
    // filter (it matches the CHECKED file's text only) and `mlog check
    // leaf.mlog --root root.mlog` reports the module's own sanctioned
    // reads — the checked surface and the run gate disagree (the №897
    // bug shape, one path later).
    let groups_for_filter: Vec<semantic::ImportModuleGroup> = module_groups_953
        .into_iter()
        .filter(|g| g.source != source)
        .collect();
    result.errors = semantic::filter_suppressed_unchecked_per_module(
        result.errors,
        &declarations,
        source,
        &groups_for_filter,
    );
    Ok(result)
}

/// Parse a single line and feed it to a reusable interpreter.
/// Used by REPL for incremental evaluation with persistent state.
/// Returns the output (if any) from processing the declaration.
pub fn feed_line(
    interp: &mut interpreter::Interpreter,
    line: &str,
) -> Result<Option<String>, String> {
    let declarations = parser::parse(line).map_err(|e| format!("parse error: {}", e))?;
    let output = interp.run(declarations)?;
    let mutate_log = interp.take_mutate_log();
    if mutate_log.is_empty() {
        Ok(output)
    } else {
        match output {
            Some(flow_output) => {
                let mut result = mutate_log.join("\n");
                result.push('\n');
                result.push_str(&flow_output);
                Ok(Some(result))
            }
            None => Ok(Some(mutate_log.join("\n"))),
        }
    }
}

/// Compile a .mlog source to bytecode Program.
/// №800: the stale "imports are not resolved" caveat is gone — the
/// compiler's Phase 1 resolves imports (resolve_import); the run lane's
/// import gate is the №523 static resolution in `enforce_run_gates` (the
/// compile path keeps its narrower №673/№685/№695 gate set — the recorded
/// №673-era scope).
pub fn compile_program(source: &str) -> Result<bytecode::Program, String> {
    // №1033: the label-state window — install → parse → gates → codegen —
    // serialized process-wide (reentrant: run_program_on_vm re-enters
    // here; see runtime_labels::label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;

    // №1032 (ZG-1): the user-clearance facts before ANY gate reads
    // annotations (the vocabulary snapshot drives parse_label_ann).
    crate::runtime_labels::install_user_policy(&declarations);

    enforce_compile_gates(&declarations)?;

    let mut compiler = compiler::Compiler::new();
    compiler.compile(declarations)
}

/// №800 (gh#1547, V3): the shared compile gates — the SAME refusal set
/// `compile_program` applies, factored out so the REPL session chunks
/// (compiled against a session base) run through the IDENTICAL Category A
/// audit and the VM compile gates (№673 break/continue, №685 raw-insert,
/// №695 safe-pipe). A gate added here fires on both the program path and
/// the session path — one gate body, both entry points.
fn enforce_compile_gates(declarations: &[ast::Declaration]) -> Result<(), String> {
    // Наряд №98: enforce Category A security invariants before compilation.
    // №839 (ADR-0202 §2.3, wave 71 — W-A): LICENSE_CLASS_NOT_ALLOWED —
    // the license-class × profile permit rule. The PRECISE selection-site
    // refusal leads the compile error (the specific-over-general
    // precedence: when this rule fires, its dedicated code names the
    // class and the permit; the audit lane keeps reporting weights-id
    // literal mentions on every path it always did). A statically-visible
    // backend selection (a literal `backend_select` ladder rung, a
    // `vision` model field) whose license class the program's profile
    // does not permit refuses compilation BEFORE run, on BOTH backends
    // (the shared walker — the same rules `check_program` applies; the
    // permit predicate is the ONE decision point shared with the №333
    // audit gate). The audit lane still reports weights-id literal
    // mentions — the lanes are independent postures, not duplicates.
    {
        let violations = semantic::license_class_violations(declarations);
        if !violations.is_empty() {
            let lines: Vec<String> = violations.iter().map(|v| v.message.clone()).collect();
            return Err(format!(
                "[{}] Compilation error (Naryad #839): license-class findings block compilation:\n{}",
                semantic::CODE_LICENSE_CLASS_NOT_ALLOWED,
                lines.join("\n")
            ));
        }
    }

    // Same as run_program_with_dir: call audit_category_a directly,
    // not check_program — the compiler handles its own semantic errors.
    let cat_a = audit_category_a(declarations, "");
    let cat_a_errors: Vec<String> = cat_a
        .iter()
        .filter_map(|f| match f.severity {
            Severity::Error | Severity::Warning => Some(format!("[{}] {}", f.check_id, f.message)),
            Severity::Info => None,
        })
        .collect();
    if !cat_a_errors.is_empty() {
        return Err(format!(
            "Category A security invariant violated:\n{}",
            cat_a_errors.join("\n")
        ));
    }

    // №673 (gh#1200, В41): BREAK_OUTSIDE_LOOP — the VM compile gate. The
    // run/serve path blocks on the finding through check_program (№523);
    // the compile→run .mbc path had NO semantic gate, so the «молча
    // неверные» break/continue edges (№658-a value-channel crossing,
    // №658-b outside any loop) compiled and silently misbehaved on the
    // VM. The SAME shared walker the TW gate uses refuses here, BEFORE
    // the bytecode exists — the refusal is backend-independent by
    // construction. Only THIS class is wired (not the whole check_program):
    // widening the compile gate to every semantic finding is a separate
    // conversation; the break/continue class is the audit's P1.
    {
        let violations = semantic::break_outside_loop_violations(declarations);
        if !violations.is_empty() {
            let lines: Vec<String> = violations
                .iter()
                .map(semantic::format_blocking_line)
                .collect();
            return Err(format!(
                "[{}] Compilation error (Naryad #673): break/continue findings block compilation:\n{}",
                semantic::CODE_BREAK_OUTSIDE_LOOP,
                lines.join("\n")
            ));
        }
    }

    // №685 (gh#1252, В44): RAW_INSERT_NOT_HTML — the VM compile gate, the
    // №673 shape: the S-1 fail-closed gate must refuse BEFORE execution on
    // BOTH backends, and the compile→run .mbc path had no semantic gate
    // beyond the №673 class. The SAME shared walker the TW gate uses
    // refuses here, BEFORE the bytecode exists — a raw-insert parameter
    // that is not Html cannot reach the VM.
    {
        let violations = semantic::raw_insert_not_html_violations(declarations);
        if !violations.is_empty() {
            let lines: Vec<String> = violations
                .iter()
                .map(semantic::format_blocking_line)
                .collect();
            return Err(format!(
                "[{}] Compilation error (Naryad #685): raw-insert findings block compilation:\n{}",
                semantic::CODE_RAW_INSERT_NOT_HTML,
                lines.join("\n")
            ));
        }
    }

    // №695 (gh#1274, В46): SAFE_PIPE_NOT_HTML + UNSAFE_PIPE_FORM — the VM
    // compile gate, the №685 shape: the safe stage `{{ param | safe }}`
    // inserts RAW, so its parameter must be declared Html, and every
    // unrecognized pipe form refuses LOUDLY (the N9 refusal shifted
    // left). The SAME shared scan the TW gate uses refuses here, BEFORE
    // the bytecode exists. The prefix is the FIRST finding's stable code
    // (the №523 shape) — the scan carries two kinds, and the prefix names
    // the class that actually fired first.
    {
        let violations = semantic::safe_pipe_violations(declarations);
        if !violations.is_empty() {
            let prefix = violations
                .first()
                .and_then(|v| v.kind.stable_code())
                .unwrap_or("SEMANTIC");
            let lines: Vec<String> = violations
                .iter()
                .map(semantic::format_blocking_line)
                .collect();
            return Err(format!(
                "[{}] Compilation error (Naryad #695): safe-pipe findings block compilation:\n{}",
                prefix,
                lines.join("\n")
            ));
        }
    }

    // №1038 (ADR-0232 §2.4): the SAFETY_DOUBLES_REQUIRED invariant —
    // classify-derived egress through the respond family / ws_send /
    // ws_broadcast must be the safety_review wrap. The shared walker =
    // the same rules check_program applies; the gate fires on the
    // program compile path (and thus on BOTH backends and the run/serve
    // startup gates).
    {
        let mut safety_errors: Vec<semantic::SpannedError> = Vec::new();
        semantic::check_safety_doubles(declarations, &mut safety_errors);
        if !safety_errors.is_empty() {
            let lines: Vec<String> = safety_errors
                .iter()
                .map(semantic::format_blocking_line)
                .collect();
            return Err(lines.join("\n"));
        }
    }

    Ok(())
}

/// №800 (gh#1547, V3): compile a REPL session CHUNK — the same compile
/// gates, then the session compiler (the chunk's code resolves the base
/// names positionally against the live VM's tables). Returns the chunk
/// Program AND the updated session symbol base (the next chunk's seed).
fn compile_session_declarations(
    declarations: Vec<ast::Declaration>,
    base: compiler::SessionBase,
) -> Result<(bytecode::Program, compiler::SessionBase), String> {
    enforce_compile_gates(&declarations)?;
    let mut compiler = compiler::Compiler::with_session(base);
    let program = compiler.compile(declarations)?;
    let snapshot = compiler.session_base_snapshot();
    Ok((program, snapshot))
}

/// №800 (gh#1547, V3): the `mlog run` executor form — parse, the SHARED
/// run gates (the same №523 set the TW run path applies), execute on the
/// VM (the single user-command executor, ADR-0197; TW stays the reference
/// oracle in CI and behind `--reference`).
pub fn run_program_on_vm(source: &str) -> Result<Option<String>, String> {
    // №1033: the label-state window — install → run gates → compile → VM
    // execution — one serialized window (reentrant at compile_program;
    // see runtime_labels::label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    // №1032: the vocabulary snapshot before the run gates read annotations
    // (the red-team p03–p07 pass caught the VM lane reading an EMPTY
    // vocabulary — check-clean programs refused at run).
    crate::runtime_labels::install_user_policy(&declarations);
    // №1058: the jobs rung install — the VM lane never walks the TW
    // declaration store, so this is the VM-side contract.
    crate::builtins::jobs::install_jobs_state(&declarations);
    enforce_run_gates(&declarations, std::path::Path::new("."), source)?;
    install_vm_llm_config(&declarations);
    let program = compile_program(source)?;
    run_bytecode(program)
}

/// №800 (gh#1547, V3): the `mlog eval` executor form — compile + run the
/// declarations on the VM (the adapt/few-shot state builds ON the VM),
/// then score the eval blocks through the VM harness (`Vm::run_eval_blocks`
/// — the same `call_llm` path a user call takes).
pub fn eval_program_on_vm(source: &str) -> Result<Vec<interpreter::types::EvalResult>, String> {
    // №1033: the label-state window serialized (see runtime_labels::label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    // №1032: the vocabulary snapshot (every program entry installs first).
    crate::runtime_labels::install_user_policy(&declarations);
    // №1058: the jobs rung install (the VM eval lane — the same contract).
    crate::builtins::jobs::install_jobs_state(&declarations);
    // №800: the run-path gate set — the default eval lane is a USER path
    // (the same posture `run` keeps); the `--reference` oracle lane keeps
    // the TW eval's historical ungated form.
    enforce_run_gates(&declarations, std::path::Path::new("."), source)?;
    install_vm_llm_config(&declarations);
    let eval_blocks: Vec<ast::EvalDecl> = declarations
        .iter()
        .filter_map(|d| match d {
            ast::Declaration::Eval(e) => Some(e.clone()),
            _ => None,
        })
        .collect();
    let program = compile_program(source)?;
    let mut vm = vm::Vm::new();
    vm.run(program)?;
    vm.run_eval_blocks(&eval_blocks)
}

/// №800 (gh#1547, V3): the VM REPL session — a persistent Vm plus the
/// session symbol base. Each `feed_line` compiles the line's declarations
/// as a session CHUNK (the same compile gates, the base names resolved
/// against the live tables) and executes it ON the same VM
/// (`Vm::run_chunk`): globals keep their slots, patterns/learnables/rules
/// join the live tables, memory persists — the incremental state between
/// inputs the TW REPL gets from its long-lived Interpreter.
pub struct VmRepl {
    vm: vm::Vm,
    base: compiler::SessionBase,
}

impl Default for VmRepl {
    fn default() -> Self {
        Self::new()
    }
}

impl VmRepl {
    pub fn new() -> Self {
        VmRepl {
            vm: vm::Vm::new(),
            base: compiler::SessionBase::default(),
        }
    }

    /// Parse one REPL line, compile it as a session chunk, execute it on
    /// the persistent VM. The output contract matches `feed_line` (the
    /// mutate log prepends the flow output) — the REPL surface is
    /// backend-agnostic, the executor underneath is the VM.
    pub fn feed_line(&mut self, line: &str) -> Result<Option<String>, String> {
        let declarations = parser::parse(line).map_err(|e| format!("parse error: {}", e))?;
        if declarations.is_empty() {
            return Ok(None);
        }
        // №819: the VM REPL honors a chunk's `llm {}` the same way the
        // run/eval lanes do (see install_vm_llm_config).
        install_vm_llm_config(&declarations);
        // №1058: the jobs rung install per chunk — the same program-entry
        // determinism the run lanes keep (the chunk's own declarations).
        crate::builtins::jobs::install_jobs_state(&declarations);
        let chunk_base = vm::ChunkBase {
            global_count: self.base.global_names.len(),
            pattern_count: self.vm.pattern_table_len(),
            learnable_count: self.vm.learnable_table_len(),
        };
        let (program, snapshot) = compile_session_declarations(declarations, self.base.clone())?;
        let out = self.vm.run_chunk(&program, &chunk_base)?;
        self.base = snapshot;
        Ok(out)
    }
}

/// №819 (#1302): the VM user lanes honor the declared `llm {}` — install
/// the SmartRouter + the block limits exactly the way the TW declaration
/// pass does (src/interpreter/execution.rs): last-wins scope, no clear
/// after the run (the same persistence semantics both REPL lanes rely
/// on). Before this, the VM lane silently ignored `llm {}` and every
/// `call_llm` fell back to the legacy env-var backend — the declared
/// config was dead on the VM (the №521 conversation_config class; the
/// pre-existing gap the №819 RED test caught, now closed together with
/// the per-provider model resolution).
fn install_vm_llm_config(declarations: &[ast::Declaration]) {
    for d in declarations {
        if let ast::Declaration::LlmConfig(config) = d {
            llm::set_global_smart_router(llm::SmartRouter::from_config(config));
            // №757: the block-level limits ride the same declaration —
            // the legacy fallback sites honor them too.
            llm::set_block_llm_limits(config.max_tokens, config.temperature);
        }
    }
}

/// Run a pre-compiled bytecode Program on the VM.
pub fn run_bytecode(program: bytecode::Program) -> Result<Option<String>, String> {
    // №1033: the VM-run window holds the gate — the runtime twin and the
    // VM's vocabulary reads stay consistent while other threads' compile
    // windows serialize behind the run (reentrant: the run entries that
    // compiled already hold it; see runtime_labels::label_gate).
    let _label_gate = crate::runtime_labels::label_gate();
    let mut vm = vm::Vm::new();
    vm.run(program)
}

/// Parse a .mlog program, execute declarations, then run all eval blocks (ADR-0050).
/// Returns a list of EvalResult structs with accuracy, confusion matrix, and failure details.
/// [TW-ORACLE] №808: the TW entry — the REFERENCE oracle runner (ADR-0197):
/// the user executor is `eval_program_on_vm`; this lane rides `--reference`
/// and the CI comparisons only.
pub fn eval_program(source: &str) -> Result<Vec<interpreter::EvalResult>, String> {
    eval_program_with_dir(source, std::path::PathBuf::from("."))
}

/// Parse a .mlog program with an explicit base directory, execute declarations, then run eval blocks.
pub fn eval_program_with_dir(
    source: &str,
    base_dir: std::path::PathBuf,
) -> Result<Vec<interpreter::EvalResult>, String> {
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = interpreter::Interpreter::new();
    interp.set_base_dir(base_dir);
    interp.run(declarations)?;
    interp.run_eval_blocks()
}

/// Parse a .mlog program, execute declarations, then run all test blocks (Наряд №120).
/// Each test block runs in isolation; assertion errors are caught per-test.
pub fn test_program(source: &str) -> Result<Vec<interpreter::TestResult>, String> {
    test_program_with_dir(source, std::path::PathBuf::from("."))
}

/// Parse with explicit base directory, execute declarations, then run test blocks.
/// №953 (the audit 12.11, H-1 — gh#1920): the Category-A + №523 semantic
/// gates run BEFORE any execution — a program that refuses `mlog run`
/// refuses `mlog test` the same way (the probe: a leak test block ran
/// `1/1 tests passed` and wrote the file). The explicit CLI opt-out is
/// `--allow-unchecked` (`test_program_with_dir_unchecked`, the loud
/// banner is the CLI's duty).
pub fn test_program_with_dir(
    source: &str,
    base_dir: std::path::PathBuf,
) -> Result<Vec<interpreter::TestResult>, String> {
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    enforce_run_gates(&declarations, &base_dir, source)?;
    let mut interp = interpreter::Interpreter::new();
    interp.set_base_dir(base_dir);
    interp.run(declarations)?;
    Ok(interp.run_test_blocks())
}

/// №953: the explicit `--allow-unchecked` form of `mlog test` — NO gates,
/// the caller (the CLI) prints the loud banner. A library caller has no
/// reason to use this; it exists so the opt-out is one named function
/// (the audit trail: the flag is visible in the diff, not smuggled).
pub fn test_program_with_dir_unchecked(
    source: &str,
    base_dir: std::path::PathBuf,
) -> Result<Vec<interpreter::TestResult>, String> {
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = interpreter::Interpreter::new();
    interp.set_base_dir(base_dir);
    // №952: the runtime value-label second line is a gate — the
    // `--allow-unchecked` contract ("NO gates", the loud banner above in
    // the CLI) silences it alongside the static Category-A gates.
    interp.set_runtime_label_gate_off(true);
    interp.run(declarations)?;
    Ok(interp.run_test_blocks())
}

/// ADR-0056: Resume a flow from a checkpoint.
/// Parses the source, sets resume target, then runs — the flow skips to the checkpoint.
/// №953 (the audit 12.11 — the input→gate inventory, gh#1920): resume
/// EXECUTES flow bodies — the shared run gates apply here exactly as on
/// `mlog run` (the same №523 set; a program that refuses `run` refuses
/// `resume`).
pub fn resume_program(
    source: &str,
    flow_name: &str,
    checkpoint_name: &str,
) -> Result<Option<String>, String> {
    resume_program_with_dir(
        source,
        flow_name,
        checkpoint_name,
        std::path::PathBuf::from("."),
    )
}

/// ADR-0056: Resume a flow from a checkpoint with explicit base directory.
pub fn resume_program_with_dir(
    source: &str,
    flow_name: &str,
    checkpoint_name: &str,
    base_dir: std::path::PathBuf,
) -> Result<Option<String>, String> {
    let declarations = parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    // №953: the run gates BEFORE the checkpoint machinery — resume
    // executes code, the gate set is the same `mlog run` applies.
    enforce_run_gates(&declarations, &base_dir, source)?;
    let mut interp = interpreter::Interpreter::new();
    interp.set_base_dir(base_dir);
    interp.set_resume_target(flow_name, checkpoint_name);
    let output = interp.run(declarations)?;

    let mutate_log = interp.take_mutate_log();
    if mutate_log.is_empty() {
        Ok(output)
    } else {
        match output {
            Some(flow_output) => {
                let mut result = mutate_log.join("\n");
                result.push('\n');
                result.push_str(&flow_output);
                Ok(Some(result))
            }
            None => Ok(Some(mutate_log.join("\n"))),
        }
    }
}

#[cfg(test)]
mod n673_break_outside_loop_gate {
    use super::{compile_program, run_program_with_dir};

    // №673 (gh#1200, В41): the BREAK_OUTSIDE_LOOP semantic gate — the
    // «молча неверные» №658-a/№658-b shapes refuse with the stable code on
    // BOTH production paths (the run/serve gate via check_program, the
    // VM compile gate via compile_program), and the legal №658 surface
    // (break nested through if/match INSIDE a loop) keeps working.

    const OUTSIDE_LOOP: &str = r#"
pattern import_batch(x: String) -> String {
  if x == "bad" { break }
  return "published"
}
flow Main { input: String = "bad" -> import_batch -> output }
"#;

    const VALUE_ARM_BREAK: &str = r#"
pattern p(x: String) -> String {
  let mut i = 0.0
  while i < 3.0 {
    let kind = match x {
      "go" then {
        break
        "matched"
      }
      else { "other" }
    }
    i = i + 1.0
  }
  return "done"
}
flow Main { input: String = "go" -> p -> output }
"#;

    const LEGAL_NESTED_BREAK: &str = r#"
pattern p(x: String) -> String {
  let mut acc = ""
  let mut i = 0.0
  while i < 5.0 {
    if x == "stop" { break }
    acc = acc + "x;"
    i = i + 1.0
  }
  return acc
}
flow Main { input: String = "go" -> p -> output }
"#;

    #[test]
    fn compile_program_refuses_break_outside_loop_with_the_stable_code() {
        let err =
            compile_program(OUTSIDE_LOOP).expect_err("the VM compile gate must refuse №658-b");
        assert!(
            err.starts_with("[BREAK_OUTSIDE_LOOP]"),
            "the stable code must be stamped first, got: {}",
            err
        );
    }

    #[test]
    fn compile_program_refuses_value_channel_break_with_the_stable_code() {
        let err =
            compile_program(VALUE_ARM_BREAK).expect_err("the VM compile gate must refuse №658-a");
        assert!(
            err.starts_with("[BREAK_OUTSIDE_LOOP]"),
            "the stable code must be stamped first, got: {}",
            err
        );
    }

    #[test]
    fn compile_program_keeps_the_legal_nested_break_surface() {
        compile_program(LEGAL_NESTED_BREAK)
            .expect("the №658 legal surface (break nested through if inside a loop) must compile");
    }

    #[test]
    fn run_path_refuses_break_outside_loop_with_the_stable_code() {
        // [TW-ORACLE] №808: the in-lib test — the oracle lane under test.
        // The TW run/serve path: the №523 gate stamps the FIRST blocking
        // finding's stable code — the №673 check runs early in
        // check_program, so the stamp is ours.
        let err = run_program_with_dir(OUTSIDE_LOOP, std::path::PathBuf::from("."))
            .expect_err("the run gate must refuse №658-b");
        assert!(
            err.starts_with("[BREAK_OUTSIDE_LOOP]"),
            "the stable code must be stamped first, got: {}",
            err
        );
    }
}
