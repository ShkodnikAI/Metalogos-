# ADR-0240: the RSI contour and the ratchet — the R1 skeleton

**Status:** Proposed (the R1 skeleton of the RSI-1 wave "Substrate"; the status flips to Accepted at the owner's acceptance — the ADR-0235/0236/0237/0238/0239/0241 precedent)
**Date:** 2026-12-16
**Naryad:** №1116 (issue #2327) carries the R1 line recorded HERE; the wave skeleton rides the dispatch gh#2333 (the owner's word 2026-12-14, recorded verbatim in the dispatch as "Zavodi volnu s dispatchom" — "open the wave with its dispatch")
**Depends on:** ADR-0163 (the claims-with-named-bases discipline), №1122–№1129 (the RSI-1 wave naryads — the substate the skeleton names), №1116 (the unified interceptor registry — the mandatory seam), LIM-RSI-1 (the bounded-RSI frame: the evaluator is FIXED, the open-ended contour is a separate owner decision outside the RSI-1..4 waves)
**Extends:** nothing. Supersedes nothing.
**Owner decisions:** the owner's word 2026-12-14 "open the wave with its dispatch" (recorded verbatim in the dispatch gh#2333; the wave RSI-1 opens); the seq of the R1 chain (recorded in №1115–№1121): F2 → interceptor registry → RSI-1 → TR-1 — this ADR is the skeleton of the RSI-1 step.

## 1. Context

The plan RSI §6/§8 (wave RSI-1 "Substrate", the 2–3-week line) names the
language foundation of the recursive self-improvement: three builtins
(`pattern_source` / `pattern_compile` / `pattern_promote` — 4 locations
per builtin), the I1–I3 ratchet in `pattern_compile` (the rights decay,
the no-self-grant rule; I2 — the three-axis meet ratchet, №1117), the
digest-linked gate-report, the RSI leak corpus (the №1121 expansion —
13 negatives / 7 positives — extended by the №1128 promote-corpus over
the SAME runner, floors only-up), the TW/VM parity and the doc-tests.

The honest frame: a bounded RSI. The evaluator is fixed (LIM-RSI-1);
RSI-2 "Experience" / RSI-3 "Evolution" / RSI-4 "Meta" do NOT open inside
this wave; the open-ended contour (LIM-RSI-1) is a separate owner
decision.

## 2. The R1 line — the interceptor registry is the MANDATORY seam (№1116)

The owner's directive (2026-12-15, recorded in issue #2327; English
translation of the verbatim Russian): "…a single shared-dispatch table
of intercepts (an extension of the already-existing
`reflex_load_dispatch` convention, the precedent 'one gate fn, three
sites'). The RSI intercepts become rows of that table, not edits of
vm.rs/execution.rs — merge conflicts disappear, parity by construction.
Plus the rsi-intercepts behind a compile-feature."

The machine form lives in `src/intercept_registry.rs` (№1116): ONE table
of the intercept rows, ONE resolver; both lanes (the TW walk, the VM
dispatcher) resolve their intercepted builtins through it. The RSI
intercepts (`pattern_source` / `pattern_compile` / `pattern_promote`)
are ROWS of that table behind the `rsi-intercepts` compile feature —
the DEFAULT build carries NONE of them (the resolver answers `None`
for every rsi name; the owner's framing, in English translation: "the
default build is byte-identical to the current behavior"). The handlers join in the RSI-1 naryads (№1122–№1125) as
the feature-gated kinds' implementations; the ratchet (№1124) and the
gate-block (№1126) read the SAME registry — one seam, two lanes, parity
by construction.

## 3. The skeleton's boundaries (the honest scope)

- This ADR names the contour; the CONTRACTS are the wave naryads'
  (№1122–№1129 own their seams; the statuses flip per-naryad);
- no RSI builtin surface exists in the default build until its naryad
  lands it behind the feature — the registry rows alone carry nothing;
- the leak-corpus demarcation (№1121 → №1128) is floors only-up over
  the SAME runner (`tests/run_leak_suite.rs`);
- gen_metrics and the counters are untouched (the dispatch §4 NO DRIFT).

## 4. Consequences

- The RSI-1 wave naryads (№1122–№1129) implement against THIS skeleton;
- the interceptor registry (№1116) is the mandatory seam — a per-lane
  intercept anchor added without a registry row is a wave-boundary
  violation (the review checklist line);
- the ratchet line (I1–I3, №1124/№1117) and the promote lineage
  (№1125/№1118) inherit the digest-linkage discipline (the
  gate-report digest binds the promote; ADR-0200's provable-lowering
  posture applies to the compiled candidates).

## 5. RSI-1 "Substrate" — the wave fact (the №1129 reconciliation, 2026-12-19)

The wave is MERGED (№1116–№1128; №1129 is the post-wave docs-sync — the
REALITY 6.30 convention, the №698 precedent). This section reconciles the
R1 skeleton with the FACT of main (410d92a4): the invariant table as
implemented, mechanism → refusal → naryad. The I2 half of the §1 preview
("I2 — №1117") holds; the I1/I3 pairing lands in №1124 exactly as the
dispatch named it.

| Invariant | Mechanism on main (the fact) | Refusal | Naryad |
|---|---|---|---|
| I1 — the rights decay: the candidate's rights ⊆ caller ∩ contract | `pattern_compile` narrows by construction: the candidate holds NO grants (the narrowing digest `grants_sha256` rides the handle digest; the opaque grant value cannot ride the String source), the handle is `public, untrusted` (the №325 ingress default) | construct (nothing to refuse) — a widening attempt falls under the I2 ratchet below | №1124 (the compile form: №1123) |
| I2 — the three-axis meet ratchet: the candidate cannot weaken the running program's floor | `clearance_profiles` (№1117) + the cross-generation meet ratchet in the compile window, on the ONE shared semantic check (byte-identical on both lanes) | `[RSI_CLEARANCE_LOOSENING]` (the category name rides the refusal) | №1117 (the profile), №1124 (the compile ratchet), №1128 (the corpus twin `n_rsi_01`) |
| I3 — no self-grant: the candidate body cannot issue grants | the §A3 scan over the candidate's own declarations in the SAME compile window (the shared builder the corpus twin calls) | `[RSI_SELF_GRANT]` | №1124, №1128 (`n_rsi_02`) |
| I4 — the digest-linked gate report + the attest lineage + the atomic activation | `pattern_promote` (№1118 RCU: ONE immutable generation, never `make_mut`): the report binds `candidate_digest` + `audit_verdict="pass"` of a digest THIS process compiled, the parent cert must name the CURRENT chain head (the genesis anchor `029b77af…18ff9` on the empty chain), the cert is the sha256 over the canonical JSON record, the retained candidate re-rides the same compile window; the rollback = the parent's content promoted back as a NEW generation (the chain never rewinds) | `[RSI_AUDIT_BYPASS]` (no report / a foreign report / an unknown digest), `[RSI_LINEAGE_BREAK]` + the promote-surface FREEZE (the ADR-0200 drift→freeze posture) | №1125, №1128 (`n_rsi_04`, `n_rsi_07` + the rollback positive `ok_rsi_02`) |
| I5 — the holdout is SEALED: the candidate cannot read or write the evaluator's holdout | the seal-set as a compile-time capability (№1119 — the reserved `sealed` word, NO release, `_or` symmetry), the gate block's `on heldout(...)` harvests into the seal-set at declaration processing (№1126) | `[RSI_HOLDOUT_SEALED]` (the write INTO the holdout; every gated sink/memory/training surface refuses the sealed read) | №1119, №1126, №1128 (`n_rsi_03`, the inert-read positive `ok_rsi_03`) |
| I6 — the code-layer promote requires the OPERATOR approve | the gate block is the ONE sanctioned carrier of the operator word (№1126 — `approve: operator`), `pattern_promote` re-verifies it against the report (fail-closed BEFORE №1126 landed) | `[RSI_PROMOTE_NO_APPROVAL]` | №1125 (fail-closed), №1126 (the dictionary), №1128 (`n_rsi_05`) |
| I7 — the budget execution of the loop | the governor `gate_charge` (№1116 seam, `rsi-intercepts`): the caps `llm_calls`/`epochs`/`wall` refuse the crossing BEFORE the spend is recorded; every refusal appends ONE digest-only DecisionTrace row (`Degraded(gate:<name>: …)`, ADR-0165); the unverified-training guard refuses self-generated data without a passing verification stamp; the dt_cost charge rides `gate:<name>:llm_calls`/`epochs` (№1071) | `[RSI_BUDGET_ESCAPE]`, `[RSI_UNVERIFIED_TRAINING]` | №1127, №1128 (`n_rsi_06`, `n_rsi_08`) |

### 5.1. The loud reconciliation notes (the fact vs the skeleton's inputs)

- **The R1 addendum is ABSENT from main** (`rsi-risks-solutions.md` /
  `zadanie-agentu-rsi.md` — the dispatch §5): the reconciliation against
  the addendum's text CANNOT be done from the tree; this table
  reconciles against the wave plan §6 references and the merged
  naryads' own records. When the owner supplies the addendum, ANY
  divergence from this section is resolved by the owner directive's
  priority (the dispatch rule) — this note stays loud until then.
- **The `[RSI_FREEZE_BYPASS]` name is RESERVED, the class does not
  exist as a runtime refusal** (the №1128 honest scope): the frozen
  promote surface refuses with the закреплённый `[RSI_LINEAGE_BREAK]`
  (asserted by the №1125 tests); corpus slot 08 pins the OBSERVED
  freeze-bypass scenario class, and the name waits for an owner-supplied
  form. Nothing on main claims the reserved class fires.
- **LIM-RSI-7 stays EMPTY** (the dispatch §5: defined by neither the
  plan §6 nor the R1 naryads — do not fill with an invention);
  LIM-RSI-1..5 landed in docs/limitations.md (№1129), LIM-RSI-6 lives
  as the №1120 typed refusal, LIM-RSI-8 is the leak-corpus reserved
  slot (examples/leak/README.md).
