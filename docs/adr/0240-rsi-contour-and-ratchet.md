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
