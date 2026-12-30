// ── Naryad №1169 (issue #2481, волна W-H — H2, P1): the audit-evidence
// producer ─────────────────────────────────────────────────────────────
//
// The ONE assembly routine of the deterministic, digest-pinned evidence
// package for the external audit (ADR-0247 §2; the spec
// docs/spec/non-permeability.md v0.2 §The audit-evidence package — the
// format is №1168's, this landing EXECUTES it, it does not extend it).
// The package = FIVE parts in a FIXED canonical order:
//   (1) the snapshot anchor — the commit SHA + the version + the
//       grammar rev of the tree the evidence was taken on (the package
//       pins WHAT it quotes);
//   (2) the machine facts — the rows quoted VERBATIM from their own
//       SSOTs: the metrics rows from `docs/metrics.md` (the
//       TERMINAL_STOP split №959 + `TAINT_GENERATOR_SPACE` №906 +
//       `TAINT_PROGRAMS_PER_RUN` №956) and the property-set floor line
//       from `conformance/property/README.md` (the 137 cases, №1096) —
//       no recomputation, no manual numbers (the №735 discipline: a
//       fact rides with its checker, the package quotes, it never
//       invents);
//   (3) the evidence index — the paths (the C9 spec, the C8/C7 specs,
//       the conformance property set, the wave-81 report, the RFP
//       brief, the break-attempt form, the red-team series): the index
//       quotes paths, it never inlines the files;
//   (4) the repro commands — the exact commands rebuilding the machine
//       facts (the №1081 release-verify posture: the auditor runs the
//       same commands the CI runs);
//   (5) the digest pin — SHA-256 over the canonical serialization of
//       parts (1)+(2)+(3)+(4) in the fixed order (the №868 form).
//
// Contracts:
//   - DETERMINISM (ADR-0247 §2.2): identical inputs → byte-identical
//     package; the producer is a PURE function over the anchor + the
//     SSOT bytes + the index paths — NO wall-clock inside the artifact
//     body; the double build over the same inputs is the machine
//     evidence (the wave DoD).
//   - FAIL-CLOSED (ADR-0247 §2.3, the №385 vocabulary stays frozen —
//     the refusals ride the generic SINK_CLEARANCE class, the
//     incident-report posture): an anchor that does not resolve refuses
//     BEFORE the assembly (an unanchored package is not evidence); a
//     machine fact missing from its SSOT refuses; an evidence-index
//     entry whose file is missing refuses (the probe is INJECTED — the
//     kernel stays pure, the CLI passes the fs probe, the tests pass a
//     fake tree); an empty index entry refuses; a digest mismatch on
//     re-verification refuses; a cut/emptied section refuses with its
//     name — never a silent pass.
//
// The kernels are CONSUMED, never rewritten: the metrics SSOT bytes are
// quoted, never recomputed (`scripts/gen_metrics.py` and its checker
// are untouched); the ed25519/JCS layer is the attest kernel's OWN
// public API (`attest_bundle::jcs::canonicalize` +
// `attest_bundle::sign_canonical_with_seed`); the compliance bundle
// FORMAT is not imitated — its package rows/digest machinery is a
// different artifact kind, so the companion bundle here is the
// audit-evidence subject (its own kind word) with the package digest
// pin as the signed claim; the RFC 3161 timestamp is the compliance
// bundle's own contract and is NOT imitated either — the companion
// ships offline-unsigned by design (recorded, not silenced).

use crate::attest_bundle::{jcs, sign_canonical_with_seed};
use serde_json::json;
use sha2::{Digest, Sha256};

/// The package format marker (the first line of every artifact).
pub const PACKAGE_FORMAT: &str = "audit-evidence/v1";

/// The section delimiters (the pin covers the inner bytes between the
/// delimiters — the verbatim-quote discipline of the incident-report
/// form, ADR-0246 §2.1).
pub const FACTS_BEGIN: &str = "---BEGIN MACHINE FACTS (VERBATIM QUOTES)---";
pub const FACTS_END: &str = "---END MACHINE FACTS---";
pub const INDEX_BEGIN: &str = "---BEGIN EVIDENCE INDEX (PATHS)---";
pub const INDEX_END: &str = "---END EVIDENCE INDEX---";
pub const REPRO_BEGIN: &str = "---BEGIN REPRO COMMANDS---";
pub const REPRO_END: &str = "---END REPRO COMMANDS---";

/// The honest unsigned marking (no `METALOGOS_ATTEST_KEY` — the №1134
/// posture: unset is a HONEST marking, a malformed key refuses loudly).
pub const UNSIGNED_MARKING: &str = "unsigned";

/// The keyed marking word (the companion ed25519 bundle rides the
/// package; the marking line is honest text, NOT part of the pin).
pub const ED25519_MARKING: &str = "ed25519";

/// The KNOWN marking words (the №1170 red-team round F6: a package
/// cannot claim a signature it does not carry — the consumer validates
/// the marking word against this closed pair).
pub const KNOWN_MARKINGS: [&str; 2] = [UNSIGNED_MARKING, ED25519_MARKING];

/// The companion bundle kind word — the audit-evidence subject, NOT the
/// compliance bundle (`metalogos-attest-bundle`, whose package rows
/// machinery this is not).
pub const BUNDLE_KIND: &str = "metalogos-audit-evidence-bundle";

/// The machine facts the package quotes — the LINE PREFIXES in the SSOT
/// tables (the FIRST match wins; the prefix is precise enough that the
/// four rows are unambiguous in their own files). The order here is the
/// canonical quote order (ADR-0247 §2.1(2)).
pub const METRICS_FACT_PREFIXES: [&str; 4] = [
    "| TAINT_GENERATOR_SPACE (",
    "| TAINT_PROGRAMS_PER_RUN (",
    "| TERMINAL_STOP (",
    "| TERMINAL_STOP by CLASS (",
];

/// The property-set floor line prefix (the 137 cases, №1096 — the fact
/// rides its own set README, the №735 form).
pub const PROPERTY_FACT_PREFIX: &str = "**The set version:**";

/// The fixed evidence-index entries (the ADR-0247 §2.1(3) selection —
/// the C9 spec, the C8/C7 specs, the conformance set, the wave-81
/// report, the RFP brief and the break-attempt form). The red-team
/// series rides the `red-team-*` enumeration of the CLI layer (sorted,
/// after these).
pub const INDEX_FIXED: [&str; 7] = [
    "docs/spec/non-permeability.md",
    "docs/spec/forensic-ledger.md",
    "docs/spec/reproducible-build.md",
    "conformance/property/README.md",
    "docs/audits/taint-saturation-2026-11.md",
    "docs/audits/external-rfp.md",
    "docs/audits/break-attempt-form.md",
];

/// The repro commands (ADR-0247 §2.1(4) — the exact commands the CI
/// runs over the machine facts: the metrics checker + its tamper trap,
/// the property-set runner, the №1168 spec fact-checker).
pub const REPRO_COMMANDS: [&str; 4] = [
    "python3 scripts/gen_metrics.py --check",
    "python3 scripts/gen_metrics.py --tamper-test",
    "cargo test --test conformance_property",
    "cargo test --test spec_non_permeability_check",
];

/// A built audit-evidence package (the artifact bytes + the machine
/// facts the CLI `--json` verdict surfaces).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EvidencePackage {
    /// The snapshot anchor (part 1) — the commit SHA.
    pub commit_sha: String,
    /// The language version of the tree.
    pub version: String,
    /// The grammar rev of the tree.
    pub grammar_rev: String,
    /// The quoted machine-fact rows (part 2, verbatim).
    pub facts: Vec<String>,
    /// The evidence-index entries (part 3).
    pub index: Vec<String>,
    /// The repro commands (part 4).
    pub repro: Vec<String>,
    /// The artifact bytes (deterministic — byte-identical rebuilds).
    pub package: String,
    /// The digest pin (part 5) — SHA-256 over parts 1–4 in the fixed order.
    pub package_digest: String,
}

/// The CLI `--json` verdict contract (the №415 posture: the
/// machine-readable surface carries the SAME facts the human line
/// prints).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct AuditEvidenceVerdict {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub commit_sha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub version: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub facts: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repro: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package_digest: Option<String>,
}

impl AuditEvidenceVerdict {
    pub fn from_ok(p: &EvidencePackage) -> Self {
        Self {
            ok: true,
            fault: None,
            commit_sha: Some(p.commit_sha.clone()),
            version: Some(p.version.clone()),
            facts: Some(p.facts.len()),
            index: Some(p.index.len()),
            repro: Some(p.repro.len()),
            package_digest: Some(p.package_digest.clone()),
        }
    }

    pub fn from_fault(e: &str) -> Self {
        Self {
            ok: false,
            fault: Some(e.to_string()),
            commit_sha: None,
            version: None,
            facts: None,
            index: None,
            repro: None,
            package_digest: None,
        }
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

/// True when the anchor is a resolvable commit SHA form (40-hex SHA-1 —
/// the git default — or 64-hex SHA-256, the SHA-256-repo future form).
fn anchor_is_hex(sha: &str) -> bool {
    (sha.len() == 40 || sha.len() == 64)
        && sha.chars().all(|c| c.is_ascii_hexdigit())
        && sha
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

/// The digest pin input: parts (1)+(2)+(3)+(4) concatenated in the FIXED
/// canonical order — the anchor line (`sha\x1fversion\x1fgrammar\n`),
/// the verbatim fact rows (each `\n`-terminated), the index paths, the
/// repro commands (the №868 form over the №1168 canonical order).
fn digest_pin(
    anchor_line: &str,
    facts_block: &str,
    index_block: &str,
    repro_block: &str,
) -> String {
    sha256_hex(
        &[
            anchor_line.as_bytes(),
            facts_block.as_bytes(),
            index_block.as_bytes(),
            repro_block.as_bytes(),
        ]
        .concat(),
    )
}

/// The canonical serialization of the WHOLE artifact (the ONE template
/// the build and the strict-form recheck share — the bytes cannot drift
/// apart; ADR-0247 §2.1). `marking` must be a KNOWN marking word (the
/// caller validates it — KNOWN_MARKINGS).
///
/// The 8-argument form is the deliberate boundary shape (the anchor
/// triple + the three verbatim blocks + the digest + the marking — the
/// template's natural parts); the clippy 7-argument default is waived
/// here, the same waiver `build_package` carries.
#[allow(clippy::too_many_arguments)]
fn canonical_text(
    commit_sha: &str,
    version: &str,
    grammar_rev: &str,
    facts_block: &str,
    index_block: &str,
    repro_block: &str,
    package_digest: &str,
    marking: &str,
) -> String {
    format!(
        "METALOGOS AUDIT EVIDENCE PACKAGE — {PACKAGE_FORMAT}\n\
         format: {PACKAGE_FORMAT} (ADR-0247 §2.1; spec: docs/spec/non-permeability.md v0.2)\n\
         commit_sha: {commit_sha}\n\
         version: {version}\n\
         grammar_rev: {grammar_rev}\n\
         {FACTS_BEGIN}\n\
         {facts_block}\
         {FACTS_END}\n\
         {INDEX_BEGIN}\n\
         {index_block}\
         {INDEX_END}\n\
         {REPRO_BEGIN}\n\
         {repro_block}\
         {REPRO_END}\n\
         package_digest: {package_digest}\n\
         signature: {marking}\n"
    )
}

/// Quote the FIRST SSOT line starting with the prefix (verbatim bytes) —
/// a missing fact refuses with the fact's name (the package quotes the
/// SSOT, it never invents a number — ADR-0247 §2.3).
fn quote_fact(ssot: &str, ssot_name: &str, prefix: &str) -> Result<String, String> {
    ssot.lines()
        .find(|l| l.starts_with(prefix))
        .map(|l| format!("{l}\n"))
        .ok_or_else(|| {
            format!(
                "audit evidence: the machine fact «{}» is MISSING from its SSOT \
                 {} — the package quotes the SSOT, it never invents a number \
                 (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)",
                prefix, ssot_name
            )
        })
}

/// Quote the FIRST SSOT line CONTAINING the needle (verbatim bytes) —
/// for the fact whose SSOT line does not START with its marker (the
/// property-set floor rides a prose sentence in the set README).
fn quote_fact_containing(ssot: &str, ssot_name: &str, needle: &str) -> Result<String, String> {
    ssot.lines()
        .find(|l| l.contains(needle))
        .map(|l| format!("{l}\n"))
        .ok_or_else(|| {
            format!(
                "audit evidence: the machine fact «{}» is MISSING from its SSOT \
                 {} — the package quotes the SSOT, it never invents a number \
                 (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)",
                needle, ssot_name
            )
        })
}

/// Assemble the audit-evidence package (the ONE routine — the CLI build
/// delegates here; the surfaces cannot drift apart byte-wise, ADR-0247
/// §2.4).
///
/// The 8-argument form is the deliberate boundary shape (the injected
/// `probe` keeps the kernel pure; the `signed` flag is the optional
/// signature input) — the clippy 7-argument default is waived here, the
/// parameter groups are the five package parts + the boundary pair.
#[allow(clippy::too_many_arguments)]
///
/// `probe` — the injected fs probe (the kernel stays pure): the index
/// entry whose file the probe cannot see refuses (the CLI passes the
/// live-tree fs probe; the tests pass a fake tree). `signed` — whether
/// a companion ed25519 bundle rides the package (the body marking
/// honestly names the form; the marking line is NOT part of the pin).
pub fn build_package(
    commit_sha: &str,
    version: &str,
    grammar_rev: &str,
    metrics_ssot: &str,
    property_ssot: &str,
    index_paths: &[String],
    probe: &dyn Fn(&str) -> bool,
    signed: bool,
) -> Result<EvidencePackage, String> {
    // Fail-closed: an unresolvable anchor refuses BEFORE anything is
    // assembled (ADR-0247 §2.3 — an unanchored package is not evidence).
    let commit_sha = commit_sha.trim();
    if !anchor_is_hex(commit_sha) {
        return Err(format!(
            "audit evidence: the snapshot anchor does not resolve — the commit \
             SHA «{}» is not a 40/64-hex form (the package refuses BEFORE the \
             assembly; an unanchored package is not evidence, SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3)",
            commit_sha
        ));
    }
    if version.trim().is_empty() || grammar_rev.trim().is_empty() {
        return Err(
            "audit evidence: the snapshot anchor is INCOMPLETE — the version or \
             the grammar rev is empty (the package pins WHAT it quotes; \
             SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    // Fail-closed: a blank SSOT never becomes a package (an empty facts
    // part is a lie, not an empty document — the incident-report posture).
    if metrics_ssot.trim().is_empty() {
        return Err(
            "audit evidence: the metrics SSOT docs/metrics.md is EMPTY — the \
             machine facts cannot be quoted verbatim from nothing \
             (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    // The verbatim quote is an LF discipline (the №1170 red-team round
    // F2): a CR byte in an SSOT cannot survive the verbatim quote (the
    // \n-split drops it silently) — the CRLF SSOT refuses instead of
    // quoting normalized bytes.
    if metrics_ssot.contains('\r') || property_ssot.contains('\r') {
        return Err(
            "audit evidence: the SSOT carries CR bytes (CRLF line endings) — \
             the verbatim quote is an LF discipline and cannot carry the \
             CR byte (normalize the SSOT to LF; SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    // Part 2: the verbatim quotes — the metrics rows first, then the
    // property-set floor line, in the fixed order.
    let mut facts = Vec::new();
    for prefix in METRICS_FACT_PREFIXES {
        facts.push(quote_fact(metrics_ssot, "docs/metrics.md", prefix)?);
    }
    facts.push(quote_fact_containing(
        property_ssot,
        "conformance/property/README.md",
        PROPERTY_FACT_PREFIX,
    )?);
    // Part 3: the evidence index — the paths, never inlined files; every
    // entry must resolve through the probe (an index pointing at nothing
    // is a lie — ADR-0247 §2.3).
    let mut index = Vec::new();
    for path in index_paths {
        let path = path.trim();
        if path.is_empty() {
            return Err(
                "audit evidence: the evidence-index carries an EMPTY entry — \
                 an index pointing at nothing is a lie (SINK_CLEARANCE, \
                 fail-closed; ADR-0247 §2.3)"
                    .to_string(),
            );
        }
        if !probe(path) {
            return Err(format!(
                "audit evidence: the evidence-index entry «{}» is MISSING from \
                 the tree — an index pointing at nothing is a lie \
                 (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)",
                path
            ));
        }
        index.push(path.to_string());
    }
    if index.is_empty() {
        return Err(
            "audit evidence: the evidence index is EMPTY — a package indexing \
             nothing carries no evidence (SINK_CLEARANCE, fail-closed; \
             ADR-0247 §2.3)"
                .to_string(),
        );
    }
    // Part 4: the repro commands — the FIXED list (the auditor runs the
    // same commands the CI runs).
    let repro: Vec<String> = REPRO_COMMANDS.iter().map(|c| c.to_string()).collect();
    // The digest pin (part 5) over the canonical serialization of parts
    // 1–4 in the fixed order.
    let anchor_line = format!(
        "{}\x1f{}\x1f{}\n",
        commit_sha,
        version.trim(),
        grammar_rev.trim()
    );
    let facts_block: String = facts.concat();
    let index_block: String = index.iter().map(|p| format!("{p}\n")).collect();
    let repro_block: String = repro.iter().map(|c| format!("{c}\n")).collect();
    let package_digest = digest_pin(&anchor_line, &facts_block, &index_block, &repro_block);
    let marking = if signed {
        ED25519_MARKING
    } else {
        UNSIGNED_MARKING
    };
    let package = canonical_text(
        commit_sha,
        version.trim(),
        grammar_rev.trim(),
        &facts_block,
        &index_block,
        &repro_block,
        &package_digest,
        marking,
    );
    // The producer delivers nothing its own consumer refuses (the №1170
    // red-team round F7 — the one-contour posture): an SSOT row or an
    // index path that carries a section marker would assemble a package
    // the consumer refuses — the build runs the recheck on its own bytes
    // BEFORE delivering.
    verify_package(&package).map_err(|e| {
        format!(
            "audit evidence build: the assembled package fails its OWN \
             recheck — the producer never delivers a broken package \
             quietly ({e})"
        )
    })?;
    Ok(EvidencePackage {
        commit_sha: commit_sha.to_string(),
        version: version.trim().to_string(),
        grammar_rev: grammar_rev.trim().to_string(),
        facts,
        index,
        repro,
        package,
        package_digest,
    })
}

/// The consumer's re-verification (ADR-0247 §2.3: «the pin is checked,
/// not assumed» — the №1164 F2 lesson rides from day one): parse the
/// artifact back, recompute the pin over the QUOTED parts and compare
/// with the pinned value; the snapshot anchor is checked for the
/// resolvable form (the consumer may be remote — the fs probe is the
/// BUILDER's contract, the recheck is the pin + the structure).
pub fn verify_package(package_text: &str) -> Result<EvidencePackage, String> {
    // The №1170 battery hardening: every part marker must appear
    // EXACTLY once — a DUPLICATED section is an altered package (the
    // consumer refuses loudly, never a silent pass; ADR-0247 §2.3; the
    // №385 vocabulary stays frozen — the refusal rides the
    // SINK_CLEARANCE class).
    for (marker, name) in [
        (FACTS_BEGIN, "machine-facts begin"),
        (FACTS_END, "machine-facts end"),
        (INDEX_BEGIN, "evidence-index begin"),
        (INDEX_END, "evidence-index end"),
        (REPRO_BEGIN, "repro-commands begin"),
        (REPRO_END, "repro-commands end"),
    ] {
        let count = package_text.matches(marker).count();
        if count > 1 {
            return Err(format!(
                "audit evidence re-verify: the DUPLICATE section marker \
                 «{marker}» — the package carries it {count} times (a \
                 duplicated part is an altered package, the pin cannot \
                 be trusted over a doubled structure; SINK_CLEARANCE, \
                 fail-closed; ADR-0247 §2.3; the {name} marker)"
            ));
        }
    }
    let package_digest = extract_field(package_text, "package_digest: ").ok_or_else(|| {
        "audit evidence re-verify: the package_digest line is missing".to_string()
    })?;
    let facts_block = extract_section(package_text, FACTS_BEGIN, FACTS_END).ok_or_else(|| {
        "audit evidence re-verify: the machine-facts section is missing".to_string()
    })?;
    let index_block = extract_section(package_text, INDEX_BEGIN, INDEX_END).ok_or_else(|| {
        "audit evidence re-verify: the evidence-index section is missing".to_string()
    })?;
    let repro_block = extract_section(package_text, REPRO_BEGIN, REPRO_END).ok_or_else(|| {
        "audit evidence re-verify: the repro-commands section is missing".to_string()
    })?;
    let commit_sha = extract_field(package_text, "commit_sha: ")
        .ok_or_else(|| "audit evidence re-verify: the commit_sha line is missing".to_string())?;
    let version = extract_field(package_text, "version: ")
        .ok_or_else(|| "audit evidence re-verify: the version line is missing".to_string())?;
    let grammar_rev = extract_field(package_text, "grammar_rev: ")
        .ok_or_else(|| "audit evidence re-verify: the grammar_rev line is missing".to_string())?;
    if commit_sha.is_empty() || version.is_empty() || grammar_rev.is_empty() {
        return Err(
            "audit evidence re-verify: the snapshot anchor is EMPTY — the pin \
             cannot be recomputed over an unpinned anchor (SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    if !anchor_is_hex(&commit_sha) {
        return Err(format!(
            "audit evidence re-verify: the snapshot anchor «{}» is not a \
             40/64-hex commit SHA form (SINK_CLEARANCE, fail-closed; \
             ADR-0247 §2.3)",
            commit_sha
        ));
    }
    // A cut/emptied section is the loud refusal, never a silent pass
    // (the №1170 battery form).
    if facts_block.trim().is_empty() {
        return Err(
            "audit evidence re-verify: the machine-facts section is EMPTY — \
             a package quoting no facts carries no evidence (SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    if index_block.trim().is_empty() {
        return Err(
            "audit evidence re-verify: the evidence-index section is EMPTY — \
             an index pointing at nothing is a lie (SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    if repro_block.trim().is_empty() {
        return Err(
            "audit evidence re-verify: the repro-commands section is EMPTY — \
             the auditor cannot rerun what the package does not name \
             (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)"
                .to_string(),
        );
    }
    let anchor_line = format!("{}\x1f{}\x1f{}\n", commit_sha, version, grammar_rev);
    let recomputed = digest_pin(&anchor_line, &facts_block, &index_block, &repro_block);
    if recomputed != package_digest {
        return Err(format!(
            "audit evidence re-verify: the DIGEST PIN diverges — the package was \
             altered after the build (expected {package_digest}, recomputed \
             {recomputed}; fail-closed, ADR-0247 §2.3)"
        ));
    }
    // The strict-form gate (the №1170 red-team round, findings F3–F6):
    // the pin covers parts 1–4 but NOT the envelope — the header, the
    // marking line, the inter-part gaps and the part ORDER ride outside
    // the pin. The consumer enforces the CANONICAL FORM byte-strictly:
    // the marking word must be KNOWN, and the artifact must be EXACTLY
    // the canonical serialization — any extra, missing, reordered or
    // smuggled bytes (junk in the gaps, a second header/field line, a
    // section moved out of the fixed order, trailing bytes) refuse
    // loudly, never a silent pass.
    let marking = extract_field(package_text, "signature: ").ok_or_else(|| {
        "audit evidence re-verify: the signature marking line is missing — \
         the artifact ends with `signature: <marking>` (SINK_CLEARANCE, \
         fail-closed; ADR-0247 §2.3, the №1170 red-team round)"
            .to_string()
    })?;
    if !KNOWN_MARKINGS.contains(&marking.as_str()) {
        return Err(format!(
            "audit evidence re-verify: the signature marking «{marking}» is \
             not a known marking (unsigned | ed25519) — a package cannot \
             claim a signature it does not carry (SINK_CLEARANCE, \
             fail-closed; ADR-0247 §2.3, the №1170 red-team round)"
        ));
    }
    let expected = canonical_text(
        &commit_sha,
        &version,
        &grammar_rev,
        &facts_block,
        &index_block,
        &repro_block,
        &package_digest,
        &marking,
    );
    if package_text != expected {
        return Err(
            "audit evidence re-verify: the package bytes DIVERGE from the \
             canonical form — the artifact must be EXACTLY the five parts \
             + the marking line (no extra, missing, reordered or smuggled \
             bytes outside the pinned parts; SINK_CLEARANCE, fail-closed; \
             ADR-0247 §2.1/§2.3, the №1170 red-team round)"
                .to_string(),
        );
    }
    Ok(EvidencePackage {
        commit_sha,
        version,
        grammar_rev,
        facts: facts_block.lines().map(|l| format!("{l}\n")).collect(),
        index: index_block.lines().map(|l| l.to_string()).collect(),
        repro: repro_block.lines().map(|l| l.to_string()).collect(),
        package: package_text.to_string(),
        package_digest,
    })
}

/// The companion ed25519 bundle over the package digest pin (the
/// optional signature — the attest KERNEL's own public API consumed:
/// the RFC 8785 canonical JSON + the deterministic ed25519 signature;
/// the compliance bundle FORMAT is not imitated — this is the
/// audit-evidence subject with its own kind word; the RFC 3161
/// timestamp is the compliance bundle's own contract and is not
/// imitated — the companion ships offline-unsigned by design). Returns
/// (the bundle document bytes, the bundle digest) — both deterministic:
/// the ed25519 signature over the canonical bytes is deterministic by
/// construction, so the keyed double build is byte-identical too.
pub fn evidence_bundle(package_digest: &str, seed: &[u8; 32]) -> Result<(String, String), String> {
    let payload = json!({
        "bundle_version": "v1",
        "kind": BUNDLE_KIND,
        "subject": {
            "format": PACKAGE_FORMAT,
            "package_digest": package_digest,
        },
    });
    let canonical =
        jcs::canonicalize(&payload).map_err(|e| format!("audit evidence bundle: {e}"))?;
    let (public_key_hex, signature_hex) = sign_canonical_with_seed(&canonical, seed);
    let bundle_digest = sha256_hex(canonical.as_bytes());
    let mut doc = payload;
    if let Some(map) = doc.as_object_mut() {
        map.insert(
            "signature".to_string(),
            json!({
                "algorithm": "ed25519",
                "public_key": public_key_hex,
                "signature": signature_hex,
            }),
        );
        map.insert("bundle_digest".to_string(), json!(bundle_digest));
    }
    let text = serde_json::to_string_pretty(&doc)
        .map_err(|e| format!("audit evidence bundle: the document did not serialize: {e}"))?;
    Ok((text, bundle_digest))
}

/// One `key: value` header line (the value runs to the end of the line).
fn extract_field(text: &str, key: &str) -> Option<String> {
    for line in text.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

/// The verbatim section between the delimiters (the inner bytes, WITHOUT
/// the delimiters and their newlines — exactly what the pin covered).
fn extract_section(text: &str, begin: &str, end: &str) -> Option<String> {
    let start = text.find(begin)? + begin.len() + 1;
    let stop = text[start..].find(end)? + start;
    Some(text[start..stop].to_string())
}

#[cfg(test)]
mod kernel_tests {
    //! The negative controls are part of the CONTRACT (ADR-0247 §2.3 —
    //! the №867/№886 form: the refusals run at construction time, not
    //! only in the integration suite).

    use super::*;

    /// The fake SSOT — the four metric rows + the property floor line,
    /// the verbatim-quote fixtures.
    fn fake_metrics() -> String {
        [
            "# header noise",
            "| SOMETHING_ELSE (noise) | 1 |",
            "| TAINT_GENERATOR_SPACE (the 8F-2/C9 machine fact, №906) | 442147839441466715799120 |",
            "| TAINT_PROGRAMS_PER_RUN (the №956 honest counter) | 154 |",
            "| TERMINAL_STOP (the W-T aggregate machine fact, №924) | 13/13 |",
            "| TERMINAL_STOP by CLASS (the №959 honesty split) | structural 13/13 · behavioural 1/13 · user-surface 9/13 |",
            "# tail noise",
        ]
        .join("\n")
    }

    fn fake_property() -> String {
        "noise\n**The set version:** v1 — **137 cases** (92 positive/boundary in `cases/`, 45 negative in `negative/`).\n".to_string()
    }

    fn fake_index() -> Vec<String> {
        INDEX_FIXED.iter().map(|p| p.to_string()).collect()
    }

    fn fake_probe() -> impl Fn(&str) -> bool {
        |p: &str| INDEX_FIXED.contains(&p) || p.starts_with("docs/audits/red-team-")
    }

    fn build_ok() -> EvidencePackage {
        build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &fake_metrics(),
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect("the honest build succeeds")
    }

    #[test]
    fn determinism_double_build_is_byte_identical() {
        let a = build_ok();
        let b = build_ok();
        assert_eq!(a.package, b.package, "the double build is byte-identical");
        assert_eq!(a.package_digest, b.package_digest);
        // The keyed double build is byte-identical too (the ed25519
        // signature is deterministic by construction).
        let seed = [7u8; 32];
        let (bundle_a, digest_a) = evidence_bundle(&a.package_digest, &seed).expect("bundle");
        let (bundle_b, digest_b) = evidence_bundle(&b.package_digest, &seed).expect("bundle");
        assert_eq!(
            bundle_a, bundle_b,
            "the keyed double build is byte-identical"
        );
        assert_eq!(digest_a, digest_b);
        // The artifact carries NO wall-clock of its own.
        assert!(a.package.starts_with("METALOGOS AUDIT EVIDENCE PACKAGE"));
        assert_eq!(
            a.facts.len(),
            5,
            "the four metrics rows + the property floor"
        );
        assert_eq!(a.index.len(), 7);
        assert_eq!(a.repro.len(), 4);
    }

    #[test]
    fn unsigned_marking_is_honest_and_outside_the_pin() {
        // (the real-SSOT shape: the property floor line does not START
        // with its marker — the contains-quote rides the prose line)
        let p = build_ok();
        assert!(
            p.package.contains("signature: unsigned"),
            "the unset key is the honest unsigned marking"
        );
        // The keyed body honestly names the form and keeps the SAME pin
        // (the marking is not part of the pin).
        let signed = build_package(
            &p.commit_sha,
            &p.version,
            &p.grammar_rev,
            &fake_metrics(),
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            true,
        )
        .expect("the signed build succeeds");
        assert!(signed.package.contains("signature: ed25519"));
        assert_eq!(
            signed.package_digest, p.package_digest,
            "the pin is marking-free"
        );
    }

    #[test]
    fn unresolvable_anchor_refuses_before_the_assembly() {
        for bad in [
            "",
            "not-a-sha",
            "1234",
            "0123456789ABCDEF0123456789ABCDEF01234567",
        ] {
            let e = build_package(
                bad,
                "0.43.1",
                "1",
                &fake_metrics(),
                &fake_property(),
                &fake_index(),
                &fake_probe(),
                false,
            )
            .expect_err("the bad anchor refuses");
            assert!(
                e.contains("does not resolve"),
                "the refusal names the posture: {e}"
            );
        }
    }

    #[test]
    fn incomplete_anchor_refuses() {
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "",
            "1",
            &fake_metrics(),
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the empty version refuses");
        assert!(
            e.contains("INCOMPLETE"),
            "the refusal names the posture: {e}"
        );
    }

    #[test]
    fn missing_fact_refuses_with_the_fact_name() {
        let mut metrics = fake_metrics();
        metrics = metrics
            .lines()
            .filter(|l| !l.starts_with("| TAINT_GENERATOR_SPACE"))
            .collect::<Vec<_>>()
            .join("\n");
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &metrics,
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the missing fact refuses");
        assert!(
            e.contains("TAINT_GENERATOR_SPACE")
                && e.contains("MISSING")
                && e.contains("SINK_CLEARANCE"),
            "the refusal names the fact and the frozen class: {e}"
        );
        // The property floor missing refuses too (its own SSOT).
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &fake_metrics(),
            "no floor here",
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the missing property floor refuses");
        assert!(
            e.contains("The set version") && e.contains("conformance/property/README.md"),
            "the refusal names the source SSOT: {e}"
        );
    }

    #[test]
    fn missing_index_file_refuses() {
        let probe = |p: &str| p != "docs/audits/external-rfp.md" && fake_probe()(p);
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &fake_metrics(),
            &fake_property(),
            &fake_index(),
            &probe,
            false,
        )
        .expect_err("the missing index file refuses");
        assert!(
            e.contains("docs/audits/external-rfp.md") && e.contains("MISSING"),
            "the refusal names the entry: {e}"
        );
        // An EMPTY entry refuses (an index pointing at nothing is a lie).
        let mut index = fake_index();
        index.push("   ".to_string());
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &fake_metrics(),
            &fake_property(),
            &index,
            &fake_probe(),
            false,
        )
        .expect_err("the empty entry refuses");
        assert!(e.contains("EMPTY entry"), "{e}");
    }

    #[test]
    fn blank_ssot_refuses() {
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            "   \n ",
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the blank SSOT refuses");
        assert!(e.contains("EMPTY"), "{e}");
    }

    #[test]
    fn verify_positive_and_tamper_refusals() {
        let p = build_ok();
        // The positive: the honest package re-verifies.
        let facts = verify_package(&p.package).expect("the honest package re-verifies");
        assert_eq!(facts.package_digest, p.package_digest);
        assert_eq!(facts.commit_sha, p.commit_sha);
        // A flipped byte of a QUOTED fact row → the pin diverges.
        let tampered =
            p.package
                .replacen("442147839441466715799120", "442147839441466715799121", 1);
        assert_ne!(tampered, p.package, "the flip must land");
        let e = verify_package(&tampered).expect_err("the tamper is caught");
        assert!(e.contains("DIGEST PIN diverges"), "the pin is checked: {e}");
        // A CUT fact row → the pin diverges (the red-team F2 form: the
        // consumer recheck catches the cut, never a silent pass).
        let row = p.facts[0].trim_end();
        let cut = p.package.replacen(row, "", 1);
        assert_ne!(cut, p.package, "the row cut must land");
        let e = verify_package(&cut).expect_err("the cut row is caught");
        assert!(e.contains("DIGEST PIN diverges"), "{e}");
        // An INDEX entry cut → the pin diverges (the cut lands INSIDE the
        // index section — the first path also rides the header line, so a
        // blind first-occurrence replace would miss the section).
        let begin = p.package.find(INDEX_BEGIN).expect("index begin") + INDEX_BEGIN.len() + 1;
        let stop = p.package[begin..].find(INDEX_END).expect("index end") + begin;
        let cut = format!(
            "{}{}{}",
            &p.package[..begin],
            p.package[begin..stop].replacen(p.index[0].as_str(), "", 1),
            &p.package[stop..]
        );
        let e = verify_package(&cut).expect_err("the cut entry is caught");
        assert!(e.contains("DIGEST PIN diverges"), "{e}");
        // The digest line cut → the structure refusal.
        let cut = p
            .package
            .lines()
            .filter(|l| !l.starts_with("package_digest:"))
            .collect::<Vec<_>>()
            .join("\n");
        let e = verify_package(&cut).expect_err("the pin-less package refuses");
        assert!(e.contains("package_digest line is missing"), "{e}");
        // A whole SECTION cut → the section-name refusal.
        let cut = p
            .package
            .lines()
            .filter(|l| {
                !l.starts_with(REPRO_BEGIN)
                    && !l.starts_with(REPRO_END)
                    && !REPRO_COMMANDS.contains(l)
            })
            .collect::<Vec<_>>()
            .join("\n");
        let e = verify_package(&cut).expect_err("the cut section refuses");
        assert!(e.contains("repro-commands section is missing"), "{e}");
        // An EMPTIED section (the delimiters stay, the content is gone) —
        // the loud refusal, never a silent pass.
        let emptied = {
            let begin = p.package.find(INDEX_BEGIN).expect("index begin") + INDEX_BEGIN.len() + 1;
            let stop = p.package[begin..].find(INDEX_END).expect("index end") + begin;
            let mut out = String::new();
            out.push_str(&p.package[..begin]);
            out.push('\n');
            out.push_str(&p.package[stop..]);
            out
        };
        let e = verify_package(&emptied).expect_err("the emptied section refuses");
        assert!(
            e.contains("EMPTY") && e.contains("index"),
            "the emptied section is the loud refusal: {e}"
        );
        // An anchor form broken on re-verify → the anchor refusal.
        let broken = p.package.replacen(&p.commit_sha, "zz", 1);
        let e = verify_package(&broken).expect_err("the broken anchor refuses");
        assert!(e.contains("40/64-hex"), "{e}");
    }

    #[test]
    fn duplicate_section_refuses_loudly() {
        // The №1170 battery hardening: a duplicated section is an
        // ALTERED package — the consumer refuses loudly (SINK_CLEARANCE,
        // fail-closed; ADR-0247 §2.3), never a silent pass.
        let p = build_ok();
        let begin = p.package.find(FACTS_BEGIN).expect("facts begin");
        let stop = p.package[begin..].find(FACTS_END).expect("facts end") + begin;
        let stop_after = stop + FACTS_END.len();
        let doubled = format!(
            "{}\n{}{}",
            &p.package[..stop_after],
            &p.package[begin..stop_after],
            &p.package[stop_after..]
        );
        assert_ne!(doubled, p.package, "the duplication must land");
        let e = verify_package(&doubled).expect_err("the duplicated section refuses");
        assert!(
            e.contains("DUPLICATE") && e.contains("SINK_CLEARANCE"),
            "the refusal names the posture: {e}"
        );
        // The honest package still verifies (each marker exactly once).
        verify_package(&p.package).expect("the honest package re-verifies");
    }

    #[test]
    fn crlf_ssot_refuses_the_verbatim_violation() {
        // The №1170 red-team round F2: a CRLF SSOT cannot be quoted
        // verbatim (the \n-split drops the CR silently) — the build
        // refuses instead of quoting normalized bytes.
        let crlf_metrics = fake_metrics().replace('\n', "\r\n");
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &crlf_metrics,
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the CRLF SSOT refuses");
        assert!(
            e.contains("CR bytes") && e.contains("LF discipline"),
            "the refusal names the LF discipline: {e}"
        );
        // The property SSOT rides the same discipline.
        let crlf_property = fake_property().replace('\n', "\r\n");
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &fake_metrics(),
            &crlf_property,
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the CRLF property SSOT refuses");
        assert!(e.contains("CR bytes"), "{e}");
    }

    #[test]
    fn marker_row_refuses_at_build_own_recheck() {
        // The №1170 red-team round F7: an SSOT row carrying a section
        // marker would assemble a package the consumer refuses — the
        // build runs its OWN recheck and refuses loudly.
        let poisoned = fake_metrics().replacen(
            "| TAINT_GENERATOR_SPACE (",
            "| TAINT_GENERATOR_SPACE (poison ---END MACHINE FACTS---) ",
            1,
        );
        let e = build_package(
            "0123456789abcdef0123456789abcdef01234567",
            "0.43.1",
            "1",
            &poisoned,
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            false,
        )
        .expect_err("the marker-carrying SSOT refuses at build");
        assert!(
            e.contains("fails its OWN recheck") && e.contains("DUPLICATE"),
            "the refusal names the self-recheck: {e}"
        );
    }

    #[test]
    fn strict_form_refuses_reorder_junk_and_smuggled_fields() {
        // The №1170 red-team round F3/F4/F5 (p36, p39–p42, p32): the
        // canonical form is enforced BYTE-STRICTLY by the consumer.
        let p = build_ok();
        // A section moved out of the fixed order (the pin still holds).
        let istart = p.package.find(INDEX_BEGIN).expect("index begin");
        let istop =
            p.package[istart..].find(INDEX_END).expect("index end") + istart + INDEX_END.len();
        let index_span = p.package[istart..istop].to_string();
        let without = format!("{}{}", &p.package[..istart], &p.package[istop..]);
        let fpos = without.find(FACTS_BEGIN).expect("facts begin");
        let reordered = format!("{}{}{}", &without[..fpos], index_span, &without[fpos..]);
        assert_ne!(reordered, p.package);
        let e = verify_package(&reordered).expect_err("the reordered package refuses");
        assert!(
            e.contains("canonical form"),
            "the refusal names the strict form: {e}"
        );
        // Junk in the gap between the repro END marker and the digest.
        let junk = p
            .package
            .replacen("package_digest: ", "ATTACKER WAS HERE\npackage_digest: ", 1);
        assert_ne!(junk, p.package);
        let e = verify_package(&junk).expect_err("the smuggled line refuses");
        assert!(e.contains("canonical form"), "{e}");
        // A duplicated anchor field line (first-wins parsing used to
        // accept it).
        let dup = p.package.replacen(
            "package_digest: ",
            "commit_sha: abababababababababababababababababababab\npackage_digest: ",
            1,
        );
        assert_ne!(dup, p.package);
        let e = verify_package(&dup).expect_err("the duplicated field refuses");
        assert!(e.contains("canonical form"), "{e}");
        // Trailing bytes at EOF.
        let e =
            verify_package(&format!("{}   ", p.package)).expect_err("the trailing bytes refuse");
        assert!(e.contains("canonical form"), "{e}");
        // The honest package still verifies byte-strictly.
        verify_package(&p.package).expect("the honest package re-verifies");
    }

    #[test]
    fn unknown_or_missing_marking_refuses() {
        // The №1170 red-team round F6 (p37/p38): the marking word is
        // validated against the closed pair; a package cannot claim a
        // signature it does not carry.
        let p = build_ok();
        let flipped = p
            .package
            .replacen("signature: unsigned", "signature: signed", 1);
        assert_ne!(flipped, p.package);
        let e = verify_package(&flipped).expect_err("the unknown marking refuses");
        assert!(
            e.contains("not a known marking"),
            "the refusal names the closed marking pair: {e}"
        );
        // The ed25519 marking of a KEYED build is the legal form.
        let signed = build_package(
            &p.commit_sha,
            &p.version,
            &p.grammar_rev,
            &fake_metrics(),
            &fake_property(),
            &fake_index(),
            &fake_probe(),
            true,
        )
        .expect("the keyed build succeeds");
        verify_package(&signed.package).expect("the keyed package re-verifies");
        // The marking line deleted entirely → the structural refusal.
        let deleted = p
            .package
            .lines()
            .filter(|l| !l.starts_with("signature:"))
            .collect::<Vec<_>>()
            .join("\n");
        let e = verify_package(&deleted).expect_err("the marking-less package refuses");
        assert!(e.contains("marking line is missing"), "{e}");
    }

    #[test]
    fn companion_bundle_carries_the_package_digest_as_the_subject() {
        let p = build_ok();
        let seed = [42u8; 32];
        let (bundle, bundle_digest) = evidence_bundle(&p.package_digest, &seed).expect("bundle");
        // The subject IS the package digest pin.
        assert!(bundle.contains(BUNDLE_KIND));
        assert!(bundle.contains(p.package_digest.as_str()));
        assert!(
            bundle.contains("\"format\": \"audit-evidence/v1\"") || bundle.contains(PACKAGE_FORMAT)
        );
        // The bundle digest = SHA-256 over the canonical payload — the
        // deterministic ed25519 signature makes the keyed double build
        // byte-identical (pinned above); here the digest is stable over
        // the same seed.
        let (again, _) = evidence_bundle(&p.package_digest, &seed).expect("bundle");
        assert_eq!(bundle, again);
        let _ = bundle_digest;
        // A different package digest → a different bundle (the subject
        // is really pinned).
        let (other, _) = evidence_bundle(&"f".repeat(64), &seed).expect("bundle");
        assert_ne!(bundle, other);
    }
}
