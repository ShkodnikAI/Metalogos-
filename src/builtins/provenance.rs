// ── №1149 (issue #2422, волна W-D — D3, P1, [core][security]): the
// program-side verify surface of the tri-state provenance contract ─────
//
// `verify_provenance(data, label)` — the inbound artifact's bytes and
// the claimed record digest (the X-Content-Provenance header value /
// the trailer's AI-Attestation digest — the №1148 label channels). The
// kernel tri-state (`provenance::verify_inbound`, ADR-0243 §4) decides:
//   "ok"       — the label present, the digest equality holds;
//   "tampered" — the covered bytes diverge from the pinned row;
//   "unsigned" — the label absent/unresolvable — a VERDICT, not a pass.
//
// Every non-OK verdict LOUDLY announces on stderr AND flags the bytes
// as `unverified_provenance` (the session origin-digest registry) — the
// flagged bytes refuse at `db_execute` / `db_execute_with_grant`
// (the use-site gate; fail-closed: the program cannot wave the verdict
// through — the refusal happens at the sink regardless of what the
// program branches on). The verify does NOT re-invent signatures: the
// label is a digest fact; the cryptographic signature lives in the
// attest contour (ADR-0206, №1143).

use crate::interpreter::Value;

use super::core::expect_string_arg;

/// `verify_provenance(data, label)` — the tri-state provenance verify
/// (№1149, issue #2422, ADR-0243 §4): returns the verdict word — `ok`
/// (the label present, the digest equality holds at the use site),
/// `tampered` (the covered bytes diverge from the pinned row — one bit
/// is enough), `unsigned` (the label absent — a VERDICT, never a pass).
/// `label` is the record digest of the boundary row — the SAME digest
/// family the №1148 label channels carry (the `X-Content-Provenance`
/// header value / the trailer's `AI-Attestation` digest). Every non-OK
/// verdict announces loudly on stderr AND flags the bytes
/// `unverified_provenance` (the session origin-digest registry) — the
/// flagged bytes refuse at `db_execute` / `db_execute_with_grant`
/// (fail-closed: the refusal happens at the sink regardless of what the
/// program branches on; the refusal rides the frozen SINK_CLEARANCE
/// semantics, no new deny word). The verify does NOT re-invent
/// signatures — the label is a digest fact; the cryptographic signature
/// lives in the attest contour (ADR-0206, №1143).
pub(crate) fn builtin_verify_provenance(args: &[Value]) -> Result<Value, String> {
    if args.len() != 2 {
        return Err(format!(
            "verify_provenance() requires exactly 2 arguments (data, label), got {}",
            args.len()
        ));
    }
    let data = expect_string_arg("verify_provenance", args, 0)?;
    let label = expect_string_arg("verify_provenance", args, 1)?;
    match crate::provenance::verify_inbound(data.as_bytes(), &label)? {
        crate::provenance::ProvenanceVerdict::Ok => Ok(Value::String("ok".to_string())),
        verdict => {
            // The loud announcement + the unverified_provenance flag —
            // the flagged bytes refuse at the db_execute use-site gate
            // (ADR-0243 §4: an unverified carrier does not pass).
            eprintln!(
                "[PROVENANCE] verify_provenance: {} — {} (the bytes are flagged \
                 unverified_provenance; they refuse at db_execute)",
                verdict.word(),
                verdict.reason()
            );
            crate::provenance::note_unverified_bytes(data.as_bytes());
            Ok(Value::String(verdict.word().to_string()))
        }
    }
}
