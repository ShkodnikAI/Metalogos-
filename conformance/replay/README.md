# conformance/replay — the N2 conformance set of niche C8

**The spec under test:** [docs/spec/forensic-ledger.md](../../docs/spec/forensic-ledger.md)
— niche C8, format v0.1 (2026-12-12): the typed decision trace, the
prev-hash chain, the REPLAY_MATCH comparison contract and the
incident-report export posture (ADR-0210).
**The set version:** v1 — **40 cases** (20 positive/boundary in
`cases/`, 20 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor). The issue's target (30) is exceeded by the
first battery.

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in the
YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`, `expect.verdict: ok`): the
  fail-closed constructor over BOTH carriers (the language carrier with
  its mandatory №879 version line; the local carrier without), the
  digest determinism over identical fields, the canonical `\x1f` row
  (the digest = the SHA-256 over it), the refusal CLASSES recorded in
  sorted/deduped form (the frozen №385 words, never minted), the
  `Degraded(t)` markers round-tripped, the append-only log (the rows,
  `rows_for`, the log digest deterministic over identical logs), the
  REPLAY_MATCH happy path (verify returns the recorded row — the model
  never re-runs), the №893 replay_gate happy path (the record-on-
  refusal-only posture — the happy path journals nothing), the Ledger
  chain (verify against the live head, the prev-hash linkage re-derived,
  the snapshot pinning the head, the args-hash and the key_id
  fingerprints, the JSONL round-trip, the №415 structural verdict, the
  in-toto Statement export, the VerifyReport shape) and the runbook's
  honest posture (tamper-EVIDENT, not tamper-proof — verbatim).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  constructor refusals (the empty decision name, no inputs, a raw
  payload where a digest belongs — the privacy boundary, the language
  carrier without the contract name or the versions, an out-of-
  vocabulary refusal word, an empty grant reference), the exact-
  duplicate append refusal (append-only, no duplicates), the REPLAY_MATCH
  refusals (the altered claim that does not re-derive its digest; the
  honestly re-derived claim diverging on the FIRST named field —
  `outputs`; the unknown decision — the fail-closed coverage; the
  outputless trace — №893 б; the None-claim gate refusing BEFORE the
  effect), the chain detection duties (an altered record, a substituted
  record — the №415 structural fault at the named position; a truncated
  chain against the out-of-band head anchor; a foreign anchor) and the
  honest-scope claims (no bit-for-bit replay, no prompt store, no
  parallel action store).

## How to run

```bash
cargo test --test conformance_replay
```

The runner reads `conformance/replay/{cases,negative}/*.yaml`, drives
the reference implementation — the decision-trace kernel
(`src/decision_trace.rs`: the constructor, `canonical_trace(_digest)`,
`verify_replay`, `replay_gate`) and the Action Ledger (`src/ledger.rs`:
`record`, `head_hash`, `snapshot`, `all_records`, `export_jsonl`,
`export_intoto`, `records_from_jsonl`, `verify_records`, `ledger_verify`)
— and fails loudly on the first divergence class, listing every failed
case. The trace log is a pure in-memory struct; the Ledger is the
process-global in-memory contour this test binary owns end to end (each
test file is its own process; the single `#[test]` runs sequentially).
The live replay/verify pins are `tests/naryad_415_ledger_verify.rs` and
the kernel tests inside `src/decision_trace.rs` — this battery pins the
FORMAT contract seams, not the runtime.

## The case schema

```yaml
id: replay-009-replay-match-happy
spec_norm: "docs/spec/forensic-ledger.md v0.1 §The replay contract (REPLAY_MATCH — ADR-0210 §1, the R38(5) revision: the bit-for-bit claim was STRUCK)"
op: replay_match_happy
probes:
  - decision: "invoke_db_execute_with_grant"
    carrier: "language"
    inputs: ["aaaaaaaa…64 hex…"]
    contract_name: "local-roster"
    model_version: "mock-1"
    provider_version: "provider-1"
    grants: ["grant-1"]
    refusals: []
    degradations: []
    outputs: ["bbbbbbbb…64 hex…"]
    ts: 1700000000
expect:
  verdict: ok
```

- `id` — `replay-<NNN>-<slug>` (positive) or `replay-neg-<NNN>-<slug>`
  (negative); the numbering is the case's identity inside the set.
- `spec_norm` — the cited norm of the spec under test (YAML-ONLY: the
  runner never reads it; the citation is the case's contract anchor).
- `op` — the operation the runner performs against the reference
  implementation. The closed vocabulary: `construct_trace`,
  `trace_digest_determinism`, `canonical_row_form`, `log_append`,
  `log_digest_determinism`, `replay_match_happy`, `replay_gate_ok`,
  `ledger_chain_verify`, `ledger_head_linkage`, `ledger_snapshot`,
  `ledger_args_hash`, `ledger_key_id_form`, `ledger_jsonl_roundtrip`,
  `ledger_jsonl_verdict_ok`, `ledger_intoto_export`,
  `ledger_verify_report_shape`, `static_fact` — and the negative claim
  forms `construct_refusal`, `log_duplicate_append`,
  `replay_claim_altered`, `replay_output_swap`, `replay_unknown_decision`,
  `replay_no_outputs`, `replay_gate_none`, `ledger_altered_record`,
  `ledger_truncated_chain`, `ledger_substituted_record`,
  `ledger_foreign_anchor`, `absence_claim` — and the №1166 incident
  forms `incident_report_assemble` (the determinism + the pin form)
  and `incident_report_tamper` (the scenarios `chain_mismatch` — the
  spliced CHAIN section diverges the pin; `traces_stripped` — the
  deleted trace-row line diverges the pin, the red-team F2 form;
  `anchor_contradicts` — the wrong head pin refuses AT THE PRODUCER,
  the runbook §3 posture).
- `probes` — the per-case data (trace fields, scenarios, fault
  positions, claim tokens). The trace payloads are ALWAYS 64-hex
  digests — the shape the constructor accepts.
- `expect.verdict` — `ok` (the format answers as the case expects) or
  `error` (the claim MUST be refused; a silent pass is the runner's
  failure).

## Honest boundary

The set tests the FORMAT (the spec v0.1), not the quality of the
reference implementation: a battery pass means «behaves like the spec on
these inputs», nothing stronger. REPLAY_MATCH is a COMPARISON contract —
the trace proves the DECISION, the raw model output bytes are out of
scope (№588 verbatim; the battery pins the struck-claim boundary as a
negative). The inputs are digests/identifiers — the privacy boundary is
enforced at the construction site and pinned as a negative. The Ledger
stays the action SSOT (no parallel store — pinned). Tamper-EVIDENT, not
tamper-proof: the out-of-band anchor is the wholesale-rewrite catch, and
the external anchoring mechanism is the N5 contour, outside this spec —
the battery pins the anchor-VERIFICATION seam only. No SIEM integrations,
no new refusal vocabulary (the frozen 14 stay the classes). The
external-implementation conformance run is the year-scale N2 metric (≥1
external implementation), not part of this naryad; the machine line in
metrics.md is a separate owner decision — gen_metrics is untouched.
