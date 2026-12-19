# PROMISES — naryad №1127 (the improvement-loop governor), the red-team pass 2026-12-19

The promises come ONLY from the naryad contract (issue #2339) and
REFERENCE §3.9. No promises from ad lines. Every promise is a probeable
surface.

- P1 (fail-closed, №748): on the DEFAULT build `gate_charge` refuses
  loudly — the "fail-closed shadow", byte-identical on TW and VM; no
  silent pass.
- P2 (the budget): crossing ANY declared gate-block cap (llm_calls /
  epochs / wall) refuses `[RSI_BUDGET_ESCAPE]`; the refusal is
  byte-identical on both lanes; the refusal text carries no clock
  readings.
- P3 (fail-closed accounting): a refused (cap-crossing) charge records
  NOTHING — neither into the ledger nor into dt_cost (no event).
- P4 (wall = the monotonic clock): the wall cap is checked by the
  monotonic clock, the clock starts on the gate's FIRST charge; the
  refusal text carries no elapsed value.
- P5 (the unknown/the malformed): an undeclared gate, an unknown spend
  field, a fractional or a negative charge — a loud refusal.
- P6 (unverified-training): self-generated (model-output taint) data
  without a passing verification does NOT enter `adapt add_example` /
  the mutate pairs — `[RSI_UNVERIFIED_TRAINING]`, byte-identical on both
  lanes.
- P7 (the verification stamp): after a passing `grade_exact` the same
  trajectory passes the training write (RED/GREEN).
- P8 (the taint is not washed — restated per the pass facts): kv/memory
  does NOT wash the model-output taint — kv_set is refused outright by
  the existing TAINT_PERSISTENCE gate (Sink/Internal); the redact
  SANITIZER restores the integrity axis by its own sanctioned semantics
  (№274/№326/№327, one rule two lanes) — its output is NOT caught by the
  guard (the documented boundary, see report.md p10; the closure is a
  separate owner decision).
- P9 (mock ≠ evidence): a mock answer (METALOGOS_MOCK_LLM=1) carries the
  model-output taint; without verification it does not enter the
  training write (ADR-0112: a mock run is not evidence).
- P10 (DEFAULT byte-identity): on the DEFAULT build the training guard is
  INERT (the feature is off) — the behavior stays byte-identical to the
  pre-№1127 state; this is a DOCUMENTED boundary (the №1116 owner
  directive), not a bypass.
