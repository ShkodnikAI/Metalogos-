# Executor response — the red-team-2026-12-31-n1176 answers

The answers are ADDITIVE (the №961 posture: never a rewording, never a
weakening — the findings ride the battery's own surfaces or the honest
boundary records).

## R-P5 (the pool-envelope boundary) — ANSWERED: the boundary recorded on the battery's own README

The finding: a single request whose serialized form exceeds the
facade's 64 KiB `rw_*` input pool refuses LOUD on the wasm side
(`request exceeds the input pool`, exit 1, no report — the fail-closed
posture held) while the native CLI (no pool by construction) would
evaluate the same document — a cross-consumer ENVELOPE divergence, not
a format divergence.

The answer: the battery README's honest-boundary section records the
envelope verbatim — the battery's cases stay inside the 64 KiB
per-request envelope; the envelope limit is the facade's documented
C-ABI contract (№855: `rw_pool_len` = 65536, the refusal `rw_alloc`
u32::MAX → the error verdict), the CLI's pool-free construction is the
native crate's own shape. No case weakens, no consumer changes: the
finding is a TRUE statement about the two consumers' envelope
contracts, now written where the battery's consumers are named. The
v2 promotion path (№1177+) may add an envelope-pin case when the
facade-side limit gains a spec-section form.

## R-P6 (the mutation invisible on all-ok cases) — ANSWERED: the design confirmed, the README carries the probe posture

The finding: `--no-expect` on an all-ok case produces identical bytes —
the mutation is invisible THERE.

The answer: by design — the battery's mutation-catch rides the
tampered-expect case (cross-006: the honest ok:false vs the mutated
ok:true, the expected-match refuses the divergence) AND the dedicated
runner test `the_mutation_probe_disabling_expect_is_caught` pins that
catch. A battery whose every row is ok:true cannot distinguish a
consumer that checks expects from one that does not — the tampered
case is the tripwire, the README's mutation section now says so
verbatim (the answer rode the README edit below, not a rewording).

## R-P9 / R-P10 (the refusal-LEVEL divergence on the cli-only classes) — ANSWERED: already the recorded v1 boundary, tightened wording in the README

The findings match the battery's own cli-only honest boundary (the
CLI refuses pre-evaluation with the spec-section name; the wasm side
evaluates and mismatches at the check level). The README's
honest-boundary bullet already recorded the class list; the answer
extends it with the LEVEL wording (the refusal LEVEL differs — both
fail loudly; №1177 aligns the wasm side to the spec-section form and
the pins tighten in the same change).

## The additive surface changes in THIS response

1. `conformance/refusal-policy/README.md` — the honest-boundary
   section gains: the pool-envelope record (R-P5), the tripwire
   wording (R-P6), the refusal-LEVEL wording (R-P9/P10). No case,
   needle, floor or consumer changes.
2. Nothing else — the pass found no bypass; the battery stands as
   landed.
