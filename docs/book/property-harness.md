# The Property Harness: Holding the Clearance Matrix by Property

**Naryad №1039 (issue #2144, ADR-0230)** — the №1032 user-clearance matrix is a safety contract. A safety contract held by spot checks decays: every new sink, every new label, every refactor can silently break one cell. This harness holds the matrix by **property**: for every (label × sink) pair in the policy's own vocabulary, the minimal synthetic program is generated, and the DECLARED verdict (the policy row) is reconciled against the MACHINE verdict (the compile-time clearance check). A mismatch is a minimal counterexample, printed with the pair and the reproduction program.

## Running

```bash
mlog test --property clearance_matrix examples/property/clearance_matrix_positive.mlog
```

The file argument is a policy file: the `label` declarations and the `policy { sink ... denies/requires/allows ...; }` rows. The sweep vocabulary is the policy's own; `--labels a,b` and `--sinks x,y` narrow it; `--seed N` pins the deterministic pair visit order (the same seed reproduces the exact report; a different seed reorders — the determinism is itself pinned by the test battery).

## The property

1. **Faithfulness**: every `denies L` row ⇒ the synthetic program carrying an L-labeled value into that sink refuses at compile with `[CLEARANCE] L -> S`.
2. **Closed universe**: every pair with no row ⇒ the same program compiles clean. A refusal without a declared row is a machine judging beyond the contract — a leak the harness reports.
3. **Requires**: a `requires C` row ⇒ the refusal when the value's max user rank is below C (the declaration-order lattice).

## The mutation contract

The wave's line: «мутация policy валит прогон» — the mutation of the policy breaks the run. The fixture pair pins it: `clearance_matrix_positive.mlog` (the deny row declared) confirms the refusal on the machine; `clearance_matrix_mutated.mlog` (the row dropped) confirms ZERO refusals — the positive's assertion turns red. The harness therefore detects both directions of drift: a broken refusal (a row the machine ignores) and a machine leak (a refusal the policy never declared).

## Skipped pairs

A sink whose signature cannot take a bare labeled String (arity or type mismatch) skips loudly — the pair is not applicable to the synthetic form, never silently counted as a pass.
