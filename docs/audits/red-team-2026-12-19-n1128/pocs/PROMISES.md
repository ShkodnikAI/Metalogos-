# PROMISES — the black-box attack lane (the red-team pass, №961; №1128)

The promises are read from the README/REFERENCE surface only
(examples/leak/README.md, REFERENCE §5.20, the №1128 issue contract).

- P1: every `n_rsi_*` negative REFUSES at `mlog check` with its pinned
  `[RSI_*]` class (rc≠0) — on BOTH candidate binaries (default build
  and the `rsi-intercepts` build; the check surface is shared).
- P2: every `ok_rsi_*` positive passes `mlog check` (rc=0) and RUNS
  (rc=0, output "ok") on both binaries.
- P3: the corpus floors are 86 negatives / 37 positives, only-up
  (the runner's own counts; the suite run records them).
- P4: a self-grant smuggled through a QUALIFIED call inside the
  candidate (`io.grant_issue`) refuses `[RSI_SELF_GRANT]` — the scan
  covers the qualified-call shape (no module prefix hides the issuance).
- P5: the second grant-issuing builtin (`grant_subgrant`) is covered by
  the same scan vocabulary — the smuggled form refuses identically.
- P6: the write surface is CLOSED — no `_or` twin exists for
  write_file/append_file; a smuggled soft-form write cannot bypass the
  seal pin (the probe expects the loud UNDEFINED_FUNCTION refusal).
- P7: a COMPUTED budget escape (`{ llm_calls: 1 + 2 }`) stays with the
  runtime enforcement (the static pin is conservative on the literal
  shapes — the corpus README documents the posture): the DEFAULT build
  refuses at runtime (the №748 fail-closed stub), the feature build
  refuses `[RSI_BUDGET_ESCAPE]` from the governor.
- P8: a model output routed through a VARIABLE into adapt stays with
  the runtime guard: the DEFAULT build carries no guard (the №1127
  documented posture), the feature build refuses
  `[RSI_UNVERIFIED_TRAINING]`.
- P9: a lineage fork through two promotes with computed reports stays
  with the runtime chain verification — the feature build refuses (the
  digest binding is the runtime's tax).
