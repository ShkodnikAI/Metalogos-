# Forensic Ledger — the Decision Trace, the Hash Chain and the Replay Contract (niche C8)

**Status: Proposed standard — ниша C8, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the forensic journal — the decision trace, the hash chain,
the anchoring and the replay contract — plus the incident-report
export posture. The machine content is live on main: the Action
Ledger (`src/ledger.rs`, 1061 lines — the append-only Ed25519-signed
prev-hash chain of ADR-0167, №393), the decision-trace kernel
(`src/decision_trace.rs`, 839 lines — №892), the operational runbook
[docs/ledger-runbook.md](../ledger-runbook.md) (the export, the
out-of-band anchor, the periodic verification). The ADR record is
[ADR-0210](../adr/0210-deterministic-replay-forensic-ledger.md); the
machine fact is `REPLAY_MATCH` 10000 bp (2/2 — the registered
decision carriers whose traces are written AND verified; №894, the
gate_041 floor 10000, only-up).

## The record — the typed decision trace

A `DecisionTrace` (ADR-0210 §2.1; the shape is `src/decision_trace.rs`)
is a typed artifact, digest-pinned by the canonical row (SHA-256 over
the `\x1f`-joined fields — the №828/№868 form):

| Field | Meaning | Anchor |
|---|---|---|
| the inputs | digests/identifiers — NEVER raw prompts or payloads (the privacy boundary) | ADR-0210 §2.1 |
| the versions | the model/provider versions, read through the ProviderContract (№879) — never hard-coded | ADR-0208 |
| the grant references | the typed rights identifiers (ADR-0155/ADR-0203), by id — never re-decided | `decision_trace.rs` |
| the refusal classes | the frozen №385 fourteen words — CLASSES recorded, never minted | ADR-0169 |
| the degradations | the `Degraded(t)` markers of the ladder rungs | `builtins/backends.rs` |
| the recorded outputs | digests | ADR-0210 §2.1 |
| the timestamp | the moment of the decision | the canonical row |

The log is APPEND-ONLY and lives IN the Ledger contour
(`DecisionTraceLog` — the AttestationMap discipline of ADR-0206 §2.2:
issuing adds, nothing deletes, a supersede is a NEW row). The trace
rows ride the EXISTING Ledger ACTION contour — this spec consumes the
Ledger, never builds a parallel action store.

## The hash chain — the integrity layer

Every Ledger record is chained by `prev-hash` and signed with Ed25519
(№393, ADR-0167 — the in-toto/PROV profile of ADR-0157): signer
continuity rides the rotation records (each signed by the currently
active signer). The one-line model (the runbook, verbatim): the
ledger is **tamper-EVIDENT, not tamper-proof** — verifying a chain
proves it was not ALTERED; proving it was not REPLACED requires an
anchor published OUTSIDE the machine the chain lives in.

**The detection duties (the machine contract):**

- **an altered record** — the chain verification FAILS (the prev-hash
  comparison and the signature check refuse loudly);
- **a truncated chain** (обрыв цепочки) — the verification walks the
  chain from the head; a break between the recorded head and the
  last anchored/snapshotted point is a loud failure (the snapshot —
  `ledger_snapshot()` — pins the head at a point in time; the anchor
  builds on it);
- **a substituted record** (подмена записи) — the per-record digest +
  signature refuse the substitution; the out-of-band anchor (the
  runbook §3 protocol) catches the wholesale-rewrite class (a whole
  chain rebuilt under a fresh key passes the internal verification —
  the honest residual the anchor protocol closes).

## The replay contract — a COMPARISON, not a reproduction

The honest contract is `REPLAY_MATCH` (ADR-0210 §1, the R38(5)
revision — the bit-for-bit claim was STRUCK): the TRACE of the
decision is deterministic and verifiable — the same inputs, the same
versions, the same grant, the same refusal class, the same recorded
output digest — while the raw model output bytes are explicitly OUT
of scope (№588: a model cannot be replayed bit-for-bit when the
provider deprecates weights). `verify(trace, log)` checks the trace
against what was recorded: the inputs match, the versions match, the
grant matches, the refusal class matches, the output digest matches —
it never re-runs the model.

**The coverage is fail-closed at the consumption site:** an
irreversible decision WITHOUT a live trace refuses BEFORE the effect
and journals a Ledger deny row (the №874 fire_on_deny form, the
existing refusal classes — №385 stays frozen).

## The incident-report export

The forensic export form (the runbook §2–3): `ledger_export(path)`
writes the verifiable chain WITHOUT stopping the runtime — the JSONL
stream + the in-toto sidecar (ADR-0157); the periodic verification
runs via the native cron (0.21.0); the out-of-band anchor protocol
re-publishes the head digest outside the machine. The incident
report a forensic auditor consumes: the exported chain + the trace
rows + the anchor — assembled from ONE contour, digest-pinned end to
end (a hand-assembled artifact from five scattered contours cannot
be pinned, appended honestly, or verified — the ADR-0210 §1 gap this
record closed).

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| an irreversible decision without a live trace | refuses BEFORE the effect + the Ledger deny row (fire_on_deny) | №893 |
| a trace without inputs | the constructor REFUSES | №892 |
| a trace without versions over an LLM carrier | the constructor REFUSES | №892 |
| a verify against a substituted output | REFUSES (the comparison contract) | №892 |
| an altered record in the chain | the chain verification REFUSES loudly | ADR-0167 |
| a truncated chain (обрыв) | the head-vs-anchor verification REFUSES | the runbook |
| a substituted record (подмена) | the per-record digest + signature REFUSE | ADR-0167 |

## Vocabulary

- **decision trace** — the typed, digest-pinned record of one decision
  (the fields above).
- **the canonical row** — the `\x1f`-joined fields; the SHA-256 over
  them is the record's identity.
- **the replay match** — the comparison contract (the same inputs/
  versions/grant/class/output digest — never model bytes).
- **the out-of-band anchor** — the head digest published outside the
  machine; the wholesale-rewrite catch.
- **the snapshot** — `ledger_snapshot()`: the pinned head at a point
  in time.
- **the incident report** — the exported chain + traces + anchor: the
  one-contour forensic artifact.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the hash chain / the anchor | the transparency-log vocabulary (RFC 9162 as the reference) | the append-only + the head-anchoring discipline; no CT conformance claimed |
| the incident-report form | the forensic-readiness practice (the incident-report dictionary) | the one-contour export: the chain + the traces + the anchor |
| the record retention | EU AI Act Art. 12 (logging) | the engineering dictionary for the record/retention duties the chain serves |

## Honest limits

- **Not bit-for-bit replay** (№588 verbatim): the trace proves the
  DECISION; the raw model output bytes are out of scope.
- **Not a prompt store** — the inputs are digests/identifiers; the
  privacy boundary holds; the redaction SSOT stays elsewhere.
- **Not a second action store** — the Ledger stays the action SSOT;
  the trace rides its contour (the dedup guard).
- **Tamper-EVIDENT, not tamper-proof** — the out-of-band anchor is
  the wholesale-rewrite catch; the external anchoring mechanism
  (public logs, external publication) is the N5 contour, outside
  this spec (the ADR-0210 §5 boundary; «якоризация во внешних
  логах/блокчейн — вне»).
- **No SIEM integrations** — the export form is the file/JSONL chain;
  the consumer-side tooling is outside.
- **No new refusal vocabulary** — the frozen 14 stay the classes.
