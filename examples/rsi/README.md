# examples/rsi/ — the RSI-1 night loop (the end-to-end example)

`nightly_promoter.mlog` (№1129, issue #2341, plan RSI §4.4) is the
ONE-FILE demonstration of the ADR-0240 improvement contour assembled
from the RSI-1 "Substrate" wave's language surface:

- persisted memory (`memory { persist }`, §4.9) — the loop's run ledger;
- a reflex head (`reflex`, ADR-0117) — the FIXED local trainer;
- a learnable pattern with the distill lane (`distill_to`, №181) — the
  teacher→head lowering;
- the gate contract (`gate NightlyGate`, №1126) — quality/regression/
  cost/security/promote/budget, the holdout seal-harvest (№1119);
- the governor surface (`gate_charge`, №1127) — the budget execution;
- the promote chain (`pattern_source` → `pattern_compile` →
  `gate_report` → `pattern_promote`, №1122–№1125) inside the
  cron-scheduled night window (№35/№418).

## Honest scope (the notes the example header carries)

1. **The code-layer promote requires the OPERATOR approve (I6).** The
   approve word lives ONLY in the gate block (№1126);
   `pattern_promote` re-verifies it against the gate report — an auto
   path without the gate dictionary refuses
   `[RSI_PROMOTE_NO_APPROVAL]` (№1125). This example demonstrates the
   loop SHAPE; it does not promote anything by itself.
2. **A mock run is NOT evidence (ADR-0112).** The measurement sources
   are the typed words `sim_env` / `battery` (№1120); `production`
   parses but refuses `[LIM-RSI-6]` until RSI-3. A mock pass improves
   the mock, not the quality.
3. **This folder is OUTSIDE the golden scan by design.**
   `tests/golden.rs` and `tests/run_leak_suite.rs` scan `examples/`
   NON-recursively (the top level only — see the runner header), so
   `examples/rsi/` never rides the golden cycle and never counts into
   the leak-corpus floors. Nothing here is hidden: the parse pin lives
   in `tests/naryad_1129_rsi_docs_sync.rs`, and the same note is in the
   example header itself.
4. **The loop's triggers stay in human hands.** The force-run of the
   scheduled window (`cron_run`) is a human-oversight carrier
   (№957/ADR-0211): a program call refuses `IRREVERSIBLE_NO_GRANT`
   without a VERIFIED operator mandate issued OUTSIDE the program
   (`mlog approve carrier:cron_run ...`). The example keeps the live
   path on `cron_add` and leaves the force-run commented out — the
   same I6 posture as the promote itself.

## How to run

```bash
# The static check (the DEFAULT build: the gate contract, the seal
# harvest, the sandbox contract and the full audit ride the check):
./target/debug/mlog check examples/rsi/nightly_promoter.mlog

# The green run (the live part: memory + cron; the RSI calls stay in
# the declared-but-not-dispatched pattern):
./target/debug/mlog run examples/rsi/nightly_promoter.mlog

# The RSI dispatch itself is feature-gated (ADR-0240 §2):
cargo build --features rsi-intercepts
./target/debug/mlog run examples/rsi/nightly_promoter.mlog
# …driving NightlyPromote executes the loop on the feature lane; on the
# DEFAULT build the same calls refuse loudly at the fail-closed shadow
# row (№748) — the refusal names itself.
```

The holdout fixture the gate declares (`fixtures/holdout_nightly.tsv`)
is committed — the seal-harvest resolves the path at the declaration
processing (№1126), the same committed-fixture posture as the leak
corpus's `ok_1121_gate_contract_legal.mlog`.
