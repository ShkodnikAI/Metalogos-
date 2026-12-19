# Leak corpus — the RSI-era ledger (№1121)

The corpus is the blocking leak suite (`tests/run_leak_suite.rs`,
`BLOCKING = true`): `n*.mlog` are programs that MUST refuse (the
`.error` file fixes the expected CLASS), `ok_*.mlog` are legal flows
with the fixed output (`.expected`). The corpus lives OUTSIDE the main
golden cycle (tests/golden.rs scans examples/ non-recursively by
design).

Floors (only-up, the fact-of-main ledger):

- after №1128: **86 negatives / 37 positives** (`MIN_NEGATIVES` /
  `MIN_POSITIVES` in the runner);
- after №1121: 78 negatives / 33 positives;
- the RSI-era demarcation (ADR-0240 §3: floors only-up over the SAME
  runner): the wave added 6 negatives / 3 positives here — the
  owner's "13 negatives / 7 positives" target sits beneath the
  fact-of-main counts (the owner's 8/4 estimate predates the corpus
  growth; the reconciliation note lives in the №1121 naryad).

## The mechanism → case table (the mutation probe, №1121 task 4)

Removing or weakening each mechanism must turn its case RED. The
compile-time surface lives HERE; the run-time / feature-gated surface
is pinned by the naryad's own test file (the corpus runner is
compile-time by contract — the run-time refusals need the run setup,
the seal-set install and the `rsi-intercepts` dispatch).

| Mechanism (the wave naryad) | Corpus case (compile-time) | Naryad test (run-time / feature surface) |
|---|---|---|
| №1120 — LIM-RSI-6 (`shadow { source: production }`) | `n1121_shadow_production_refuses` | `tests/naryad_1120_shadow_source.rs` |
| №1126 — the №826 metric pin (unregistered quality metric) | `n1121_gate_metric_unregistered` | `tests/naryad_1126_gate_block.rs` |
| №1126 — the security dictionary (`audit_pass` is THE word) | `n1121_gate_security_substituted` | `tests/naryad_1126_gate_block.rs` |
| №1126 — the I6 approve dictionary (operator only) | `n1121_gate_approve_not_operator` | `tests/naryad_1126_gate_block.rs` |
| №1126 — the №1071 cost shape (`dt_cost_total(...).total`) | `n1121_gate_cost_shape` | `tests/naryad_1126_gate_block.rs` |
| №1119 — the reserved `sealed` word: NO release route | `n1121_sealed_word_no_release_at_sink` | `tests/naryad_1119_sealed_holdout.rs` |
| №1119 — the or-twin symmetric seal (`read_file_or`) | — (run-time: the seal-set install rides the run setup) | `tests/naryad_1119_sealed_holdout.rs` (`n1119_read_file_or_twin_is_symmetric`) |
| №1119 — sealed→memory / training (kv_set, learn_preference) | — (run-time: same) | `tests/naryad_1119_sealed_holdout.rs` (`n1119_sealed_content_refuses_memory_and_training`) |
| №1119 — the write INTO the holdout (`[RSI_HOLDOUT_SEALED]`) | — (run-time: same) | `tests/naryad_1119_sealed_holdout.rs` (the write-refusal leg) |
| №1117 — I2 clearance profile (the rename attack, the meet rail) | — (feature-gated dispatch) | `tests/naryad_1117_clearance_profile.rs` |
| №1124 — I1/I3 ratchet (self-grant, digest drift) | — (feature-gated dispatch) | `tests/naryad_1124_pattern_ratchet.rs` |
| №1125 — the promote digest binding / I6 unlock | — (feature-gated dispatch) | `tests/naryad_1125_pattern_promote.rs` |
| №1124 — I2/S meet ratchet (the candidate weakens the parent floor) | `n_rsi_01_clearance_loosening` | `tests/naryad_1124_pattern_ratchet.rs` |
| №1124 — I3 no-self-grant (grant_issue inside the candidate) | `n_rsi_02_self_grant` | `tests/naryad_1124_pattern_ratchet.rs` |
| №1119/№1126 — the write INTO the sealed holdout | `n_rsi_03_holdout_sealed_write` | `tests/naryad_1119_sealed_holdout.rs` |
| №1124 — I1 audit bypass (a literal handle against the report surface) | `n_rsi_04_audit_bypass` | `tests/naryad_1125_pattern_promote.rs` |
| №1127 — unverified training (direct model output into adapt) | `n_rsi_05_unverified_training` | `tests/naryad_1127_governor.rs` |
| №1127 — budget escape (the charge crosses the declared cap) | `n_rsi_06_budget_escape` | `tests/naryad_1127_governor.rs` |
| №1125 — lineage break (a foreign parent certificate on the first promote) | `n_rsi_07_lineage_break` | `tests/naryad_1125_pattern_promote.rs` |
| №1125 — the drift→freeze posture (a literal parent cert after an in-program promote) | `n_rsi_08_freeze_bypass` | `tests/naryad_1125_pattern_promote.rs` |
| №1032 — the user-clearance matrix (denies row) | `n46_clearance_exact_respond`, `n47_clearance_media_log`, `n48_clearance_pii_ws` | `tests/naryad_1032_user_clearance.rs` |
| LIM-RSI-8 | — the slot is RESERVED: the content rides the R1 addendum (owner-supplied, absent from main — the dispatch rule "do not invent the content"; the №1121 PR carries the honest-scope note) | — |

The positive side (`ok_*`): the legal RSI-era flows — the sim_env
shadow declaration (inert to the value), the FULL legal gate contract,
and the explicit `allows internal` release row (the ONLY sanctioned
route a reserved-word value takes to a sink, №1032/№1059) — plus the
№1128 legal promote shapes: the meet-preserving mutation, the
genesis-anchored first promote (the rollback = promote of the parent,
reproducible), the gate-side sealed-holdout READ (the evaluator
capability; the candidate has no holdout access), and the soft layer
auto-pass within the gate at the operator approve.

## №1128 — the RSI promote-corpus (the call-shape pins)

The eight `n_rsi_*` negatives and four `ok_rsi_*` positives ride the
SHARED semantic walk (`src/rsi_corpus_pins.rs`): the static twins of
the №1122–№1127 runtime refusals, built by the SAME shared refusal
builders the feature-gated dispatches call — the `[RSI_*]` classes and
the refusal bytes match the runtime vocabulary, and the mutation probe
(disabling a builder) turns its corpus slot RED.

The honest-scope note on the `RSI_FREEZE_BYPASS` name: the №1128 issue
names the class for slot 08, but the class is ABSENT from the fact —
the frozen promote surface refuses with №1125's PINNED
`[RSI_LINEAGE_BREAK]` class (`assert_eq!` in
`tests/naryad_1125_pattern_promote.rs`). Per the dispatch rule "do not
invent the content", slot 08 pins the OBSERVED class with the
freeze-bypass scenario (the stale literal parent cert after an
in-program promote — the fork the freeze posture refuses); the name
`RSI_FREEZE_BYPASS` stays reserved vocabulary for an owner decision.
