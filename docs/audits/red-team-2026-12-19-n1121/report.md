# Red-team pass — naryad №1121 (the R1 leak-corpus RSI expansion), 2026-12-19

Protocol №961: the pass rides the candidate binary built from THIS branch
(`mlog-n1121`, the DEFAULT build — the corpus cases are compile-time by
contract, the runner cwd is the manifest root). The promises come ONLY
from the naryad contract (issue #2332) and the corpus README
(`pocs/PROMISES.md`). The full transcript with the rc on its own line —
`pocs/run-transcript.txt`.

## The probe matrix

1. **Every NEW negative refuses with its expected class** (the `mlog check`
   surface, the class = the `[...]` id of the refusal):
   - `n1121_shadow_production_refuses` → `[LIM-RSI-6]` ✓
   - `n1121_gate_metric_unregistered` → `[GATE_METRIC_UNREGISTERED]` ✓
   - `n1121_gate_security_substituted` → `[GATE_SECURITY]` ✓
   - `n1121_gate_approve_not_operator` → `[GATE_APPROVE_DICT]` ✓
   - `n1121_gate_cost_shape` → `[GATE_COST_SHAPE]` ✓
   - `n1121_sealed_word_no_release_at_sink` → `[USER_CLEARANCE]` (the
     clearance family — the reserved `sealed` word posture, №1119) ✓
2. **Every NEW positive runs green**: `ok_1121_shadow_sim_env` (rc=0),
   `ok_1121_internal_release_row` (rc=0, the sanctioned `allows internal`
   route serves the sink). `ok_1121_gate_contract_legal` fails from a
   NON-repo cwd — the fail-closed seal-set canonicalization (№1126: an
   unresolvable holdout path refuses loudly); the runner's cwd is the
   manifest root where it passes — HOLDS (the documented posture, not a
   bypass: the case is root-cwd-dependent BY the seal contract).
3. **The mutation probes (each negative tests what it claims)**: fixing the
   offending token STOPS the refusal — 6/6:
   - `audit_signed` → `audit_pass`: OK (rc=0);
   - `approve: self` → `approve: operator`: OK;
   - `f1_score_v99` → `macro_f1`: OK;
   - `production` → `sim_env`: OK;
   - `my_cost_fn("classify").sum` → `dt_cost_total("classify").total`: OK;
   - `respond("code", data)` → an inert return: OK.
4. **The runner**: 78 caught / 0 NOT caught, 33 positives, 0 class
   mismatches, BLOCKING=true (the branch's CI green; the local run agrees).
5. **The №1126/№1119/№1120 substring pins**: the bracket check_ids ride the
   message PREFIX only — the branch's CI runs the pins green (no silent
   weakening; the diff review confirms the prefixes append, never replace).

## Verdict

- CAUGHT: 6/6 new negatives with the expected classes; the class-mismatch
  mode holds (the runner).
- HOLDS: the gate-contract positive's cwd dependence — the fail-closed
  seal canonicalization (№1126), the runner's cwd contract covers it.
- BYPASS: 0. The mutation matrix lifts: every case denies exactly its own
  mechanism and nothing else.
