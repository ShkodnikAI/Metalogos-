# ADR-0246: Incident Report — the One-Contour Forensic Artifact (the 8G / C8 Subphase, the Wave W-G Record)

- Status: **Proposed** (executed within naryad №1163, волна W-G, P1 —
  the status flips to Accepted at the owner's acceptance; the plan C8
  `owner_decision: true`; the ADR-0242…0245 precedent)
- Date: 2026-12-30
- Naryad: №1163 (issue #2469, волна W-G, dispatch gh#2474 — the owner's
  verbatim word of 2026-12-30 recorded in the dispatch issue)
- Depends on: [ADR-0210](0210-deterministic-replay-forensic-ledger.md)
  (the deterministic-replay / forensic-ledger line this record extends),
  [ADR-0167](0167-action-ledger-v1.md) (the append-only Ed25519
  prev-hash chain, №393 — consumed, never rewritten), №892
  (the decision-trace kernel: the fail-closed constructor, the
  canonical `\x1f` row, `verify_replay`), №828/№868 (the canonical-row
  and digest-pinning forms), №415 (the offline verification precedent —
  `mlog ledger verify` works without the runtime), №385/ADR-0169 (the
  frozen 14-word refusal vocabulary), №1082 (the niche C8 spec v0.1
  this record raises to v0.2)
- Extends: the C8 line (8G) — the artifact layer ON TOP of the kernel
  (the format + the producer contract; the build surface itself is the
  №1164 slot). Supersedes nothing.
- Owner decisions: the ADR files Proposed — the Acceptance is the
  separate owner word (the plan C8a `owner_decision: true`; the
  ADR-0242…0245 precedent).

## §1. Context — the spec names the form, the build surface does not exist

The C8 kernel is live: `src/ledger.rs` (the append-only Ed25519-signed
prev-hash chain of ADR-0167, №393 — `export_jsonl`, `export_intoto`,
`snapshot`, `verify_records`), `src/decision_trace.rs` (№892 — the
fail-closed constructor, the canonical `\x1f` row, `verify_replay`,
`replay_gate` record-on-refusal-only), the runbook
`docs/ledger-runbook.md` §2–§6. The machine fact of the subphase is
`REPLAY_MATCH` 10000 bp (2/2, the gate_041 floor 10000 only-up) —
GREEN since В80; the wave does not move it (the decision-carrier
registry does not grow).

The spec (docs/spec/forensic-ledger.md v0.1, №1082) §«The
incident-report export» already declares the FORM: «the exported chain
+ the trace rows + the anchor — assembled from ONE contour,
digest-pinned end to end». The build surface does NOT exist: the
`incident_report` / `incident-report` search over `src/` is 0
matches; the runbook §5 step 3 («Freeze the state») is a MANUAL copy —
a hand-assembled artifact from scattered contours cannot be pinned,
appended honestly, or verified (the gap the v0.1 text itself named).

The plan's W-G slot G1 (naryads.yaml) assigns the contract FIRST —
the ADR + the spec v0.2 before any product code (the ADR-0201 §2.4
rule; the №1085 and №1158 precedents). The producer lands as №1164.

## §2. Decision — the report is a four-part artifact assembled by ONE producer

### 2.1 The parts and the canonical order

An incident report is a single artifact with FOUR parts in a FIXED
canonical order:

1. **the chain** — the exported JSONL chain, VERBATIM: the exact bytes
   the export contour produced; no re-serialization, no re-sorting, no
   pretty-printing — a byte drift between the exported chain and the
   report's copy is a REFUSAL (the report quotes the evidence, it does
   not rewrite it);
2. **the trace rows** — the decision-trace rows extracted from the
   ACTION contour of the SAME chain (the №892 canonical `\x1f` form —
   the selection rides the chain's own rows, never a parallel store);
3. **the anchor material** — the `head_hash` + the `key_id` at the
   snapshot / export points (the runbook §3 out-of-band form — the
   wholesale-rewrite catch rides the report as material, the report
   does not re-anchor);
4. **the digest pin** — SHA-256 over the canonical serialization of
   parts 1–3 in the fixed order (the №868 form): the report pins its
   own assembly end to end.

The one-contour rule is the point of the design: every part comes
from the SAME Ledger contour (the dedup guard of ADR-0210 §1) —
a report assembled from five scattered contours cannot be pinned.

### 2.2 The determinism contract

Identical inputs produce a byte-identical report — the producer is a
PURE function over the chain bytes + the selection parameters:
canonical sorting where the format sorts, NO wall-clock inside the
artifact body, no runtime state consulted (the W-C bundle and the
№1161 declaration precedents). A double build over the same inputs is
the machine evidence (the wave DoD).

### 2.3 The fail-closed refusals

The producer refuses LOUDLY, using the EXISTING classes (№385 stays
frozen — no new refusal words):

- a chain that fails the internal verification (`verify_records`,
  ADR-0167) refuses BEFORE anything is assembled — a broken chain
  never becomes a report;
- a selection that yields ZERO trace rows refuses — an incident
  report about nothing is a lie, not an empty document;
- a missing anchor material (no `head_hash`, no `key_id` at the
  named points) refuses;
- a digest mismatch on re-verification refuses (the pin is checked,
  not assumed).

### 2.4 The producer surfaces (№1164)

- the builtin `ledger_incident_report` — the assembly over the live
  Ledger contour inside the interpreter (the existing ledger builtin
  family posture — the egress surfaces stay classified, the report
  rides the same contour);
- the CLI `mlog ledger incident-report` — the OFFLINE producer over
  an exported chain file: the №415 precedent (verification without
  the runtime), the report is built where the evidence lives, not
  where the incident happened;
- both surfaces share ONE assembly routine — the builtin and the CLI
  cannot drift apart byte-wise; the surface registry row of the spec
  flips to `live` in the SAME change that lands the code.

## §3. The parents are consumed by reference — what this record does NOT redefine

- The kernel (`src/ledger.rs`, `src/decision_trace.rs`) is not
  rewritten, renamed or re-versioned — the producer FEEDS on the
  public exports (`export_jsonl`, `snapshot`, `verify_records`, the
  trace rows); the chain format is ADR-0167's, the trace format is
  №892's.
- The №415 contract (`mlog ledger verify [--json]
  [--expect-head] [--expect-key]`) is not mutated — the report adds a
  surface, it does not change the verification command's behavior.
- The replay contract stays a COMPARISON (ADR-0210 §1) — the report
  carries the traces and the anchor, it never re-runs the model.
- The refusal vocabulary stays frozen (№385) — §2.3 rides the
  existing classes.
- The egress posture is untouched — `ledger_export` /
  `ledger_export_intoto` remain the classified FILE-EGRESS surfaces;
  the report does not open a new egress class.

## §4. The consumption contracts — what №1164–№1167 land

| Naryad | Lands | The contract point |
|---|---|---|
| №1164 | `src/incident_report.rs` (the one assembly routine), the builtin `ledger_incident_report`, the CLI `mlog ledger incident-report`, the spec registry rows flip live | §2.1–§2.4 |
| №1165 | the operational drill `examples/incident_report_demo` (build → export → verify → fault branch → report), runbook §5 through the producer, the golden battery | §2.2 |
| №1166 | conformance/replay +4 cases (40 → 44, only-up): the build determinism / the chain substitution / the cut trace rows / the contradicting anchor | §2.3 |
| №1167 | the post-wave docs-sync (REALITY, PLAN-SUMMARY, the wave fact, honest boundaries) — strictly last | the docs-sync convention |

## §5. Honest limits — what this record is NOT

- **Tamper-EVIDENT, not tamper-proof** — the runbook §6 line holds
  verbatim for the report: the digest pin proves the report's parts
  were not ALTERED; proving they were not REPLACED still requires the
  anchor published OUTSIDE the machine. The report CARRIES the anchor
  material; it does not replace the out-of-band protocol.
- **The report is evidence material, not a verdict** — it packages
  the chain, the traces and the anchor for a forensic auditor; it
  cannot say «who is guilty» or «the incident is closed». The
  interpretation is the auditor's; the artifact is the evidence set.
- **No SIEM integrations** — the consumer-side tooling is outside
  (the v0.1 limit stays); the report is a file artifact, not a feed.
- **The external anchoring stays the N5 contour** (ADR-0210 §5) —
  public logs / external publication are out; recorded here, not
  silenced.
- **No new refusal vocabulary** — the frozen 14 stay the classes
  (§2.3); the report introduces no verdict words of its own.
- **The plan-word drift is recorded honestly** — the wave letter is
  W-G in December sequencing while the registry §23 line 8G·C8 reads
  «W-I» (the ADR-0244 §6 drift precedent); the ADR number takes the
  next free booking 0246 (0245 is taken by №1158).

## §6. Acceptance

Proposed now. The Acceptance flips at the owner's word (the
ADR-0242…0245 pattern) after the production check of the wave: the
№1164 producer (the byte-identical double build, the fail-closed
refusals with the class names), the №1165 drill run, the №1166
44-case conformance run — each closed with its machine evidence.
