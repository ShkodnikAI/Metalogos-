# Forensic Ledger — the Decision Trace, the Hash Chain and the Replay Contract (niche C8)

**Status: Proposed standard — ниша C8, формат v0.2 (2026-12-30; v0.1 2026-12-12, №1082).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the forensic journal — the decision trace, the hash chain,
the anchoring and the replay contract — plus the incident-report
format (v0.2). The machine content is live on main: the Action
Ledger (`src/ledger.rs`, 1061 lines — the append-only Ed25519-signed
prev-hash chain of ADR-0167, №393), the decision-trace kernel
(`src/decision_trace.rs`, 839 lines — №892), the operational runbook
[docs/ledger-runbook.md](../ledger-runbook.md) (the export, the
out-of-band anchor, the periodic verification). The ADR record is
[ADR-0210](../adr/0210-deterministic-replay-forensic-ledger.md); the
machine fact is `REPLAY_MATCH` 10000 bp (2/2 — the registered
decision carriers whose traces are written AND verified; №894, the
gate_041 floor 10000, only-up).

**v0.2 (the wave W-G record, ADR-0246, №1163):** the incident-report
surface the v0.1 §«The incident-report export» declared as a form —
assembled from ONE contour, digest-pinned end to end — moves INTO the
specified sections below (§The incident-report format, §The surface
registry); its code lands as №1164 (the producer + the CLI). Every
LIVE row of this spec is fact-checked against the code by
`tests/spec_forensic_ledger_check.rs` (the №735 form: the fact comes
with its checker); the registry of the checked claims is §The surface
registry.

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

## The incident-report format (v0.2 — ADR-0246, the code lands as №1164)

The forensic export form (the runbook §2–3): `ledger_export(path)`
writes the verifiable chain WITHOUT stopping the runtime — the JSONL
stream + the in-toto sidecar (ADR-0157); the periodic verification
runs via the native cron (0.21.0); the out-of-band anchor protocol
re-publishes the head digest outside the machine. The incident
report a forensic auditor consumes is assembled from ONE contour by
ONE producer (the ADR-0210 §1 gap closed): a hand-assembled artifact
from five scattered contours cannot be pinned, appended honestly, or
verified.

**The parts and the canonical order (ADR-0246 §2.1):**

| # | Part | Content | The constraint |
|---|---|---|---|
| 1 | the chain | the exported JSONL chain, VERBATIM | the exact export bytes — a byte drift between the chain and the report's copy REFUSES; the report quotes the evidence, it never rewrites it |
| 2 | the trace rows | the decision-trace rows extracted from the ACTION contour of the SAME chain | the №892 canonical `\x1f` form; the selection rides the chain's own rows — never a parallel store |
| 3 | the anchor material | the `head_hash` + the `key_id` at the snapshot / export points | the runbook §3 out-of-band form; the report CARRIES the material, it does not re-anchor |
| 4 | the digest pin | SHA-256 over the canonical serialization of parts 1–3 in the fixed order | the №868 form: the report pins its own assembly end to end |

**The determinism contract (ADR-0246 §2.2):** identical inputs → a
byte-identical report; the producer is a PURE function over the chain
bytes + the selection parameters — canonical sorting where the format
sorts, NO wall-clock inside the artifact body, no runtime state
consulted (the W-C bundle and the №1161 declaration precedents). A
double build over the same inputs is the machine evidence.

**The fail-closed refusals (ADR-0246 §2.3):** a chain that fails the
internal verification refuses BEFORE anything is assembled (a broken
chain never becomes a report); a selection that yields ZERO trace
rows refuses (an incident report about nothing is a lie); a missing
anchor material (`head_hash` / `key_id`) refuses; a digest mismatch
on re-verification refuses. The refusals ride the EXISTING classes —
the №385 vocabulary stays frozen. The consumer re-verification is a
SHIPPED surface: `mlog ledger incident-verify <report> [--json]`
(exit 0 = the pin holds; 1 = tampered/malformed, the loud reason) —
it recomputes the pin over the quoted parts AND structurally
re-verifies the quoted chain (the red-team-2026-12-30-n1164 finding
F2 closure: the pin is checked by a command, not assumed). The
out-of-band pin semantics are the №415 contract verbatim: the HEAD
pin is the head hash; the KEY pin is the FULL SIGNER PUBKEY (the
`chain_key_id` header field is the DERIVED 16-hex id — it does not
pin; the red-team-2026-12-30-n1164 F4 observation recorded the
asymmetry honestly).

**The producer surfaces (ADR-0246 §2.4, live as №1164):** the builtin
`ledger_incident_report` (the assembly over the live Ledger contour)
and the CLI `mlog ledger incident-report` (the OFFLINE producer over
an exported chain file — the №415 precedent: verification without the
runtime). Both share ONE assembly routine — the surfaces cannot drift
apart byte-wise.

## The surface registry (v0.2 — the fact-checked claims, №735 form)

Every LIVE row names the code anchor it addresses;
`tests/spec_forensic_ledger_check.rs` re-checks each row against the
live tree and refuses the drift (exit 1). Rows whose status names a
slot (№1164) are checked to carry the slot — never a filled-in claim.

| # | Claim (the surface) | Anchor | Status |
|---|---|---|---|
| 1 | the append-only chain (the prev-hash + Ed25519 append) | `src/ledger.rs::append_record` | live |
| 2 | the verbatim JSONL export | `src/ledger.rs::export_jsonl` | live |
| 3 | the in-toto sidecar export | `src/ledger.rs::export_intoto` | live |
| 4 | the snapshot pin | `src/ledger.rs::snapshot` | live |
| 5 | the chain verification (обрыв/подмена detection) | `src/ledger.rs::verify_records` | live |
| 6 | the typed decision trace + the canonical digest | `src/decision_trace.rs::canonical_trace_digest` | live |
| 7 | the replay comparison | `src/decision_trace.rs::verify_replay` | live |
| 8 | the replay gate (record-on-refusal-only) | `src/decision_trace.rs::replay_gate` | live |
| 9 | the incident-report producer (the one-contour assembly + the digest pin) | `src/incident_report.rs::build_incident_report` | live |
| 10 | the CLI form `mlog ledger incident-report` | `metalogos-server/src/bin/mlog.rs::cmd_ledger_incident_report` | live |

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
| a chain that fails verification at the report build | the producer REFUSES before the assembly | ADR-0246 §2.3; `src/incident_report.rs::build_incident_report` (live, №1164) |
| an incident selection with ZERO trace rows | the producer REFUSES | ADR-0246 §2.3; `src/incident_report.rs::build_incident_report` (live, №1164) |
| a missing anchor material in the report build | the producer REFUSES | ADR-0246 §2.3; `src/incident_report.rs::build_incident_report` (live, №1164) |
| a digest mismatch on the report re-verification | the re-verify REFUSES | ADR-0246 §2.3; `src/incident_report.rs::build_incident_report` (live, №1164) |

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
- **the incident report** — the one-contour forensic artifact: the
  verbatim chain + the trace rows + the anchor material, pinned by
  the report digest (the four parts, §The incident-report format).
- **the digest pin** — SHA-256 over the canonical serialization of
  the report parts in the fixed order; the report's identity (№868).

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
  логах/блокчейн — вне»); the report CARRIES the anchor material, it
  does not replace the protocol.
- **The producer is live (№1164)** — the incident-report format was specified as of v0.2 (ADR-0246, №1163); the producer `src/incident_report.rs` (the builtin `ledger_incident_report` + the CLI `mlog ledger incident-report`) landed as №1164 — ONE assembly routine, the surfaces cannot drift apart byte-wise (ADR-0246 §2.4); the surface-registry rows flipped to live in the landing change (the fact-checker verifies the anchors resolve).
- **The report is evidence material, not a verdict** — it packages
  the chain, the traces and the anchor for a forensic auditor; it
  cannot say «who is guilty» or «the incident is closed».
- **No SIEM integrations** — the export form is the file/JSONL chain;
  the consumer-side tooling is outside (recorded, not silenced).
- **No new refusal vocabulary** — the frozen 14 stay the classes; the
  report introduces no verdict words of its own (№385).
