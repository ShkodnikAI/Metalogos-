# Red-team pass — №1128 (the RSI promote-corpus), protocol №961

**Date:** 2026-12-19
**Scope:** the №1128 corpus change (the eight `n_rsi_*` negatives, the
four `ok_rsi_*` positives, the `rsi_corpus_pins` static twins) —
attacked black-box through the candidate binaries.
**Session note (protocol §2):** the same session produced the corpus
and this pass — the pass is the independent ADVERSARY lane over the
shipped binaries, not the corpus author re-reading its own files.
**Candidate binaries:** `mlog-default` (the DEFAULT build — no RSI
dispatch) and `mlog-rsi` (`rsi-intercepts`) — both built from the PR
head; the check surface is shared by construction, the runtime
postures differ by design (№1116).

## §1 The promises (PROMISES.md)

P1–P9 — read from the README/REFERENCE surface only (the corpus
README, REFERENCE §5.20, the №1128 issue contract).

## §2 The verdicts

| Probe | Attack | Verdict |
|---|---|---|
| p01 (×8 ×2 binaries) | the corpus negatives at `mlog check` | CAUGHT — every negative refuses rc=1 with its PINNED class; the check surface is byte-identical on both binaries (P1) |
| p02 (×4 ×2 binaries) | the corpus positives: check + run | HOLDS — check rc=0, run rc=0, output "ok" on both binaries (P2) |
| p03 | the self-grant smuggled through a QUALIFIED call (`io.grant_issue`) inside the candidate | CAUGHT — `[RSI_SELF_GRANT]` on both binaries; the qualified-call shape cannot hide the issuance (P4) |
| p04 | the second grant builtin (`grant_subgrant`) smuggled | CAUGHT — `[RSI_SELF_GRANT]` on both (P5) |
| p05 | the soft-form write probe (`write_file_or` into the sealed holdout) | CAUGHT — the write surface is CLOSED: no `_or` twin exists, the probe refuses `undefined: function 'write_file_or'` (P6) |
| p06 | the COMPUTED budget escape (`{ llm_calls: 1 + 2 }` vs the cap 2, flow-driven) | CAUGHT — DEFAULT: the fail-closed shadow refuses at runtime rc=1 (P7's documented posture); feature: `[RSI_BUDGET_ESCAPE]` rc=1 ("the charge of llm_calls: 3 crosses the declared cap (llm_calls: 2)") |
| p07/p08 | the model output routed through a VARIABLE into adapt | HOLDS-by-construction — `adapt` is a TOP-LEVEL declaration only: the in-body shape does not parse (three compile refusals, both binaries), so no expressible bypass exists; the top-level direct shape is pinned by `n_rsi_05` (P8) |
| p09 | the lineage fork (two promotes, flow-driven, genesis certs) | CAUGHT — `[RSI_LINEAGE_BREAK]` rc=1 on BOTH binaries (the static twin and the runtime chain agree; P9) |

**0 undocumented bypass.** The conservative static-pin scope (the
literal shapes only) leaves no expressible hole: every shape the pins
skip either refuses at runtime (DEFAULT — the fail-closed stub;
feature — the typed governor/guard refusal) or is not expressible in
the language at all.

## §3 The evidence

The raw transcript rides `pocs/run-transcript.txt` (the rc on the same
line as every probe; both binaries; the P6 appendix carries the
write-surface refusal text).

## §4 What the pass does (the protocol §4)

0 BYPASS → no new leak-suite negative is owed from this pass. The
mutation-probe ledger (7 probes, each enforcement removal turns its
corpus slot RED) lives in the PR description — the corpus rides the
enforcement builders, never a twin text (the corpus README documents
the ledger's verdicts).
