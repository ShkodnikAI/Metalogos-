// ── Naryad #1164 (issue #2470, волна W-G — G2, P1): the incident-report
// producer ─────────────────────────────────────────────────────────────
//
// The ONE assembly routine of the one-contour forensic artifact
// (ADR-0246 §2, spec forensic-ledger.md v0.2 §The incident-report
// format). The report = FOUR parts in a FIXED canonical order:
//   (1) the chain — the exported JSONL VERBATIM (a byte drift between
//       the chain and the report's copy REFUSES — the report quotes the
//       evidence, it never rewrites it);
//   (2) the trace rows — the chain's OWN `decision_trace` rows rendered
//       canonically (the selection rides the chain's own rows — never a
//       parallel store; the №892 `\x1f` discipline);
//   (3) the anchor material — the verified `head_hash` + `key_id` of the
//       chain head (the runbook §3 out-of-band form; the report CARRIES
//       the material, it does not re-anchor);
//   (4) the digest pin — SHA-256 over parts (1)+(2)+(3) in the fixed
//       order (the №868 form).
//
// Contracts:
//   - DETERMINISM (ADR-0246 §2.2): identical inputs → byte-identical
//     report; the producer is a PURE function over the chain bytes +
//     the selection — NO wall-clock inside the artifact body (the only
//     timestamps are the chain's own record fields).
//   - FAIL-CLOSED (ADR-0246 §2.3, the №385 vocabulary stays frozen):
//     an empty chain refuses (the runbook §3 posture — a pinned empty
//     chain fails loudly, never an ok empty report); a chain failing
//     the structural verification refuses BEFORE the assembly (the
//     №415 verdict rides verbatim); a chain with ZERO `decision_trace`
//     rows refuses (an incident report about nothing is a lie — the
//     SINK_CLEARANCE generic class, the replay_gate posture); a missing
//     anchor material refuses (an unpinned head never reaches the
//     report); a digest mismatch on re-verification refuses.
//
// The kernel is CONSUMED, never rewritten: `records_from_jsonl` +
// `verify_records` (ADR-0167/№415) are the ONLY parse/verify paths —
// nothing about the record format, hashing or signatures is
// re-implemented here (the №415 single-implementation rule).

use sha2::{Digest, Sha256};

/// The report format marker (the first line of every artifact).
pub const REPORT_FORMAT: &str = "incident-report/v1";

/// The ledger action the decision-trace rows ride (№892 §record_trace —
/// the journal of the decision is a Ledger row keyed by the trace
/// digest, never a parallel store).
pub const TRACE_ROW_ACTION: &str = "decision_trace";

/// The trace-rows section delimiters (the report quotes the rows
/// verbatim between them; the JSONL chain lines start with `{`, so the
/// delimiter is unambiguous).
pub const TRACE_BEGIN: &str = "---BEGIN TRACE ROWS---";
pub const TRACE_END: &str = "---END TRACE ROWS---";
pub const CHAIN_BEGIN: &str = "---BEGIN CHAIN (VERBATIM)---";
pub const CHAIN_END: &str = "---END CHAIN (VERBATIM)---";

/// A built incident report (the artifact bytes + the machine facts the
/// CLI `--json` verdict surfaces).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IncidentReport {
    /// The verified chain length (records).
    pub records: u64,
    /// The decision-trace rows in the chain.
    pub traces: u64,
    /// The verified head hash (the anchor material, part 3).
    pub head_hash: String,
    /// The head record's key id (the anchor material, part 3).
    pub key_id: String,
    /// Whether the chain starts at an anchored snapshot.
    pub anchored_start: bool,
    /// The artifact bytes (deterministic — byte-identical rebuilds).
    pub report: String,
    /// The digest pin (part 4) — SHA-256 over parts 1–3 in the fixed order.
    pub report_digest: String,
}

/// The CLI `--json` verdict contract (№415 posture: the machine-readable
/// surface carries the SAME facts the human line prints).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct IncidentReportVerdict {
    pub ok: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fault: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub records: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub traces: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub head_hash: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_digest: Option<String>,
}

impl IncidentReportVerdict {
    pub fn from_ok(r: &IncidentReport) -> Self {
        Self {
            ok: true,
            fault: None,
            records: Some(r.records),
            traces: Some(r.traces),
            head_hash: Some(r.head_hash.clone()),
            key_id: Some(r.key_id.clone()),
            report_digest: Some(r.report_digest.clone()),
        }
    }

    pub fn from_fault(e: &str) -> Self {
        Self {
            ok: false,
            fault: Some(e.to_string()),
            records: None,
            traces: None,
            head_hash: None,
            key_id: None,
            report_digest: None,
        }
    }
}

/// The digest pin input: parts (1)+(2)+(3) concatenated in the FIXED
/// canonical order — the verbatim chain bytes, the trace-rows block
/// (each row line `\n`-terminated), the anchor line (`head\x1fkey\n`).
fn digest_pin(chain_verbatim: &str, trace_block: &str, anchor_line: &str) -> String {
    let digest = Sha256::digest(
        [
            chain_verbatim.as_bytes(),
            trace_block.as_bytes(),
            anchor_line.as_bytes(),
        ]
        .concat(),
    );
    let mut hex = String::with_capacity(digest.len() * 2);
    for byte in digest {
        hex.push_str(&format!("{:02x}", byte));
    }
    hex
}

/// Assemble the incident report over a supplied chain (the ONE routine —
/// the builtin (the live contour) and the CLI (the exported file) both
/// delegate here; the surfaces cannot drift apart byte-wise, ADR-0246
/// §2.4).
///
/// `expect_head` / `expect_key` — the optional out-of-band anchor pins
/// (the runbook §3 form): when present, the structural verification
/// refuses a chain whose head/key does not match (the contradicting
/// anchor is a fault, never a softened verdict).
pub fn build_incident_report(
    chain_jsonl: &str,
    expect_head: Option<&str>,
    expect_key: Option<&str>,
) -> Result<IncidentReport, String> {
    // Fail-closed: an empty chain never becomes a report (the runbook
    // §3 posture — a pinned empty chain fails loudly).
    if chain_jsonl.trim().is_empty() {
        return Err(format!(
            "incident report: the chain is EMPTY — the runbook §3 posture: \
             a pinned empty chain fails loudly, never an ok empty report \
             ({REPORT_FORMAT}; ADR-0246 §2.3)"
        ));
    }
    // The verbatim contract starts HERE: the exact bytes supplied ride
    // the report unchanged — a parse roundtrip NEVER re-serializes the
    // chain section.
    let records = crate::ledger::records_from_jsonl(chain_jsonl)?;
    // The structural verification FIRST (the №415 verdict rides
    // verbatim — a chain that fails verification refuses BEFORE the
    // assembly; a broken chain never becomes a report).
    let verify = crate::ledger::verify_records(&records, expect_head, expect_key)?;
    // The trace rows: the chain's OWN decision_trace rows (append order).
    let trace_rows: Vec<&crate::ledger::LedgerRecord> = records
        .iter()
        .filter(|r| r.action == TRACE_ROW_ACTION)
        .collect();
    if trace_rows.is_empty() {
        return Err(format!(
            "incident report: the chain carries ZERO {TRACE_ROW_ACTION} rows — \
             an incident report about nothing is a lie, not an empty document \
             (SINK_CLEARANCE, fail-closed; ADR-0246 §2.3)"
        ));
    }
    // The anchor material (part 3): the verified head + the head
    // record's key id. After a successful verification both exist — a
    // missing/unpinned anchor never reaches the report.
    let head_hash = verify.head_hash;
    let head_record = records.last().ok_or_else(|| {
        "incident report: the verified chain lost its head record — \
         the anchor material is unpinnable (fail-closed, ADR-0246 §2.3)"
            .to_string()
    })?;
    let key_id = head_record.key_id.clone();
    if key_id.is_empty() || head_hash.is_empty() {
        return Err(
            "incident report: the anchor material is MISSING (empty head_hash \
             or key_id) — the report refuses rather than ship unpinned \
             evidence (fail-closed; ADR-0246 §2.3)"
                .to_string(),
        );
    }
    // Part 2: the trace rows rendered canonically — the chain's own
    // fields, `\x1f`-joined (the №892/№828 discipline), one row per
    // line, append order. NO invented data, NO wall-clock.
    let trace_block: String = trace_rows
        .iter()
        .map(|r| {
            format!(
                "{}\x1f{}\x1f{}\x1f{}\x1f{}\x1f{}\n",
                r.seq, r.ts, r.kind, r.actor, r.scope, r.args_hash
            )
        })
        .collect();
    let anchor_line = format!("{}\x1f{}\n", head_hash, key_id);
    let report_digest = digest_pin(chain_jsonl, &trace_block, &anchor_line);
    let report = format!(
        "METALOGOS INCIDENT REPORT — {REPORT_FORMAT}\n\
         format: {REPORT_FORMAT} (ADR-0246 §2.1; spec: docs/spec/forensic-ledger.md v0.2)\n\
         chain_records: {}\n\
         trace_rows: {}\n\
         anchored_start: {}\n\
         chain_head: {}\n\
         chain_key_id: {}\n\
         anchor_expect_head: {}\n\
         anchor_expect_key: {}\n\
         {TRACE_BEGIN}\n\
         {trace_block}\
         {TRACE_END}\n\
         {CHAIN_BEGIN}\n\
         {chain_jsonl}\
         {CHAIN_END}\n\
         report_digest: {report_digest}\n",
        records.len(),
        trace_rows.len(),
        verify.anchored_start,
        head_hash,
        key_id,
        expect_head.unwrap_or("-"),
        expect_key.unwrap_or("-"),
    );
    Ok(IncidentReport {
        records: records.len() as u64,
        traces: trace_rows.len() as u64,
        head_hash,
        key_id,
        anchored_start: verify.anchored_start,
        report,
        report_digest,
    })
}

/// The consumer's re-verification (ADR-0246 §2.3: «the digest pin is
/// CHECKED, not assumed»): parse the artifact back, recompute the pin
/// over the QUOTED parts (the verbatim chain + the trace block + the
/// anchor line) and compare with the pinned value; the quoted chain is
/// ALSO structurally re-verified (the evidence itself must still hold).
pub fn verify_incident_report(report: &str) -> Result<(), String> {
    let report_digest = extract_field(report, "report_digest: ").ok_or_else(|| {
        "incident report re-verify: the report_digest line is missing".to_string()
    })?;
    let chain = extract_section(report, CHAIN_BEGIN, CHAIN_END).ok_or_else(|| {
        "incident report re-verify: the verbatim chain section is missing".to_string()
    })?;
    let trace_block = extract_section(report, TRACE_BEGIN, TRACE_END).ok_or_else(|| {
        "incident report re-verify: the trace-rows section is missing".to_string()
    })?;
    let head_hash = extract_field(report, "chain_head: ")
        .ok_or_else(|| "incident report re-verify: the chain_head line is missing".to_string())?;
    let key_id = extract_field(report, "chain_key_id: ")
        .ok_or_else(|| "incident report re-verify: the chain_key_id line is missing".to_string())?;
    if head_hash.is_empty() || key_id.is_empty() {
        return Err("incident report re-verify: the anchor material is empty — \
             the pin cannot be recomputed (fail-closed, ADR-0246 §2.3)"
            .to_string());
    }
    let anchor_line = format!("{}\x1f{}\n", head_hash, key_id);
    let recomputed = digest_pin(&chain, &trace_block, &anchor_line);
    if recomputed != report_digest {
        return Err(format!(
            "incident report re-verify: the DIGEST PIN diverges — the report was \
             altered after the build (expected {report_digest}, recomputed \
             {recomputed}; fail-closed, ADR-0246 §2.3)"
        ));
    }
    // The quoted evidence itself must still verify structurally (the
    // consumer does not trust the builder's verdict).
    let records = crate::ledger::records_from_jsonl(&chain)?;
    crate::ledger::verify_records(&records, None, None)?;
    Ok(())
}

/// One `key: value` header line (the value runs to the end of the line).
fn extract_field(report: &str, key: &str) -> Option<String> {
    for line in report.lines() {
        if let Some(rest) = line.strip_prefix(key) {
            return Some(rest.trim().to_string());
        }
    }
    None
}

/// The verbatim section between the delimiters (the inner bytes, WITHOUT
/// the delimiters and their newlines — exactly what the pin covered).
fn extract_section(report: &str, begin: &str, end: &str) -> Option<String> {
    let start = report.find(begin)? + begin.len() + 1;
    let stop = report[start..].find(end)? + start;
    Some(report[start..stop].to_string())
}

#[cfg(test)]
mod kernel_tests {
    //! The negative controls are part of the CONTRACT (ADR-0246 §2.3 —
    //! the №867/№886 form: the refusals run at construction time, not
    //! only in the integration suite).

    use super::*;
    use crate::ledger::{build_chain, records_to_jsonl};

    fn chain_with_traces() -> String {
        records_to_jsonl(&build_chain(&[
            ("ledger.rotate", "n1164", "kernel"),
            ("decision_trace", "n1164", "kernel"),
            ("decision_trace", "n1164", "kernel"),
            ("irreversible.db_execute", "n1164", "kernel"),
        ]))
    }

    #[test]
    fn determinism_double_build_is_byte_identical() {
        let chain = chain_with_traces();
        let a = build_incident_report(&chain, None, None).expect("build");
        let b = build_incident_report(&chain, None, None).expect("rebuild");
        assert_eq!(a.report, b.report, "the double build is byte-identical");
        assert_eq!(a.report_digest, b.report_digest);
        // The artifact carries NO wall-clock of its own: the only
        // timestamps are the chain's own record fields.
        assert!(a.report.starts_with("METALOGOS INCIDENT REPORT"));
        assert_eq!(a.records, 4);
        assert_eq!(a.traces, 2);
    }

    #[test]
    fn empty_chain_refuses() {
        let e = build_incident_report("", None, None).expect_err("empty refuses");
        assert!(e.contains("EMPTY"), "the reason names the posture: {e}");
        let ws = build_incident_report("   \n  ", None, None).expect_err("blank refuses");
        assert!(ws.contains("EMPTY"));
    }

    #[test]
    fn zero_trace_rows_refuse_with_the_class_name() {
        let chain = records_to_jsonl(&build_chain(&[("ledger.rotate", "n1164", "kernel")]));
        let e = build_incident_report(&chain, None, None).expect_err("zero traces refuse");
        assert!(
            e.contains("SINK_CLEARANCE") && e.contains("ZERO"),
            "the refusal names the frozen class: {e}"
        );
    }

    #[test]
    fn broken_chain_refuses_before_the_assembly() {
        let chain = chain_with_traces();
        let mut lines: Vec<String> = chain.lines().map(String::from).collect();
        // One byte of the second record's body → the hash mismatch at
        // that record (the №415 fault rides verbatim).
        lines[1] = lines[1].replacen("\"actor\"", "\"actór\"", 1);
        let tampered = lines.join("\n") + "\n";
        let e = build_incident_report(&tampered, None, None).expect_err("tampered refuses");
        assert!(
            e.contains("record 2") && e.contains("hash mismatch"),
            "the №415 fault rides verbatim: {e}"
        );
    }

    #[test]
    fn contradicting_anchor_refuses() {
        let chain = chain_with_traces();
        let e = build_incident_report(&chain, Some(&"a".repeat(64)), None)
            .expect_err("the wrong head pin refuses");
        assert!(
            e.contains("head anchor"),
            "the anchor contradiction is a fault, not a softening: {e}"
        );
    }

    #[test]
    fn tampered_report_fails_the_pin_recheck() {
        let chain = chain_with_traces();
        let r = build_incident_report(&chain, None, None).expect("build");
        verify_incident_report(&r.report).expect("the honest report re-verifies");
        // Flip ONE byte of the QUOTED chain → the pin diverges.
        let tampered = r.report.replacen("n1164", "n1165", 1);
        assert_ne!(tampered, r.report, "the flip must land");
        let e = verify_incident_report(&tampered).expect_err("the tamper is caught");
        assert!(e.contains("DIGEST PIN diverges"), "the pin is checked: {e}");
        // DELETE one trace-row line → the pin diverges too (the
        // red-team F2 form: the consumer recheck catches the row cut,
        // the incident-report-verify surface rides the same routine).
        let begin = r.report.find(TRACE_BEGIN).expect("trace section");
        let row_start = r.report[begin..].find('\n').expect("newline") + begin + 1;
        let row_end = r.report[row_start..].find('\n').expect("row end") + row_start;
        let row_cut = r.report[..row_start].to_string() + &r.report[row_end..];
        assert_ne!(row_cut, r.report, "the row cut must land");
        let e = verify_incident_report(&row_cut).expect_err("the row cut is caught");
        assert!(
            e.contains("DIGEST PIN diverges"),
            "the cut row diverges: {e}"
        );
        // Cut the digest line → the structure refusal.
        let cut = r
            .report
            .lines()
            .filter(|l| !l.starts_with("report_digest:"))
            .collect::<Vec<_>>()
            .join("\n");
        let e = verify_incident_report(&cut).expect_err("the pin-less report refuses");
        assert!(e.contains("report_digest line is missing"));
    }
}
