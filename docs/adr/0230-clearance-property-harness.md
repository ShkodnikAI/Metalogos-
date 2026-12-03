# ADR-0230: the clearance-matrix property harness — the matrix held by property

**Status:** Accepted (executed within naryad №1039, gh#2144, ZG-8 out-of-queue, P2 — the ZAGRIBALKA ZG-8 wave: the privacy matrix must be held by property, not by spot checks)
**Date:** 2026-12-03
**Naryad:** №1039 (issue #2144)
**Depends on:** №1032 (the matrix itself — the policy rows the harness reconciles), the compile-time clearance machinery (the semantic lanes the synthetic programs exercise)
**Blocks:** the future property surfaces (the same runner hosts the next properties)

## 1. Context

The №1032 matrix (the per-sink user-clearance rows) is a SAFETY contract. Spot-check tests pin individual cells; any new sink, label or refactor can silently break an unpinned one. The ZG-8 wave demands the matrix held by PROPERTY: the exhaustive (label × sink × grant) sweep generated FROM the policy, reconciled against the machine, with the deterministic seed and the minimal counterexamples.

## 2. Decision

The harness lives in `src/property.rs` (the library — the tests and the CI share it) and the CLI gains `mlog test --property clearance_matrix <policy.mlog>`:

- **Faithfulness**: every `denies L` row ⇒ the minimal synthetic program (an L-labeled value flowing into the sink — the label rides the pattern parameter, the №1032/n50 form) refuses at compile with `[CLEARANCE] L -> S`.
- **Closed universe**: every rowless pair ⇒ the same program compiles clean — a refusal without a declared row is a machine judging beyond the contract (a LEAK the harness reports — the property's negative half, run for every declared row).
- **Requires**: a `requires C` row ⇒ the refusal when the value's max user rank is below C (the declaration-order lattice).
- **The seed**: the Fisher–Yates over the pairs with a seeded LCG — the same seed reproduces the exact report (the determinism pinned by the tests); a different seed reorders.
- **The counterexamples**: the minimal program + the pair + the declared/machine verdicts, printed before the loud exit 1.
- **Skipped pairs**: the sinks whose signature cannot take a bare labeled String skip LOUDLY (the skipped count) — not applicable, never a silent pass.

## 3. The mutation contract

«Мутация policy валит прогон»: the fixture pair pins it — the positive fixture (the deny row declared) confirms the refusal on the machine; the mutated fixture (the row dropped) confirms ZERO refusals, so the positive's assertion (`refusals_confirmed >= 1`) turns red. Both drift directions are caught: a broken refusal and a machine leak.

## 4. The CI integration

The `property-harness` job (blocking) runs the harness over the positive fixture on every push — the matrix holds by property on every change to the lanes, the registry or the policy machinery.

## 5. The honest boundaries

1. The sweep exercises the STRING-shaped synthetic (the sinks that cannot take a bare String skip loudly); the typed-payload synthetics (the Struct/JSON shapes) are the next property's scope.
2. The allows/allows-transform rows (`allows L(mod)`) are recorded in the vocabulary; their transform-tracking verification rides №1033/№1034's transform lane (the harness reconciles denies/requires now).
3. The runtime twin (the gate's runtime half) rides the №1032 runtime machinery the synthetic compile exercises statically; the runtime property sweep is the next scope.
