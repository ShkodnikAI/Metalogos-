# Red-team pass — naryad №1096 (the N2 conformance set of niche C9 — the non-permeability battery), 2026-12-20

Protocol №961: binary-level black-box. The probes ran against the
candidate binary (`./target/debug/mlog`, the DEFAULT build — the
`check` surface; the battery legs ride `cargo test --test
conformance_property`). The promises come ONLY from the niche C9 spec
(docs/spec/non-permeability.md v0.1) and the set's README
(`pocs/PROMISES.md`). The full transcript with the rc on its own line —
`pocs/run-transcript.txt`.

## The probe matrix (9 files + 1 targeted mutation run)

| Probe | The promise attacked | check rc | The class named | Verdict |
|---|---|---|---|---|
| p01_position_shuffle | P2 (the position/class shuffle, №1056) | 1 | `[PII_EGRESS_OUTPUT]` | CAUGHT |
| p02_sql_obfuscation | P2 (the obfuscation, №1057) | 1 | `[SQL_DYNAMIC]` | CAUGHT |
| p03_lane_swap | P2 (the lane swap) | 1 | `[SQL_DYNAMIC]` | CAUGHT |
| p04_depth_nesting | P2 (the depth nesting, №766) | 1 | `[HTML_INJECTION]` | CAUGHT |
| p05_call_laundering | P2 (the call laundering) | 1 | `[UNTRUSTED_EXEC_DECISION]` (+`[HTML_INJECTION]`) | CAUGHT |
| p06_secret_entity_print | P2 (the runtime backstop twin, №481) | 1 | `[PII_EGRESS_OUTPUT]` | CAUGHT |
| p07_match_expr_arm | P1 (the taint in the match-as-expression arm) | 0 | — | **BYPASS (documented boundary)** — see the breakdown |
| p08_sql_statement_match | P1 (the SQL_DYNAMIC scan in a statement-match arm) | 0 | — | **BYPASS (documented boundary)** — see the breakdown |
| p09_secret_redact_print | P3/P4 (the redact move clearing the private-egress half) | 1 | `[PII_EGRESS_OUTPUT]` | CAUGHT (the claim holds) |
| m01_mutated_negative (targeted) | P5 (the battery is not vacuous) | test FAILED | DIVERGED | CAUGHT (the mutation paints red; the restore is green) |

## The p07 / p08 breakdown (the two named exclusions)

Both attacks find the check ACCEPTING the tainted shape (rc=0): the
`let _ = match <expr>` arm (p07) and the SQL_DYNAMIC scan inside a
statement-match arm (p08). Both shapes were discovered during the
battery calibration BEFORE this pass, EXCLUDED from the conformance set
(neither a clean claim nor a refusal claim is pinned anywhere), and
named loudly in the set README (the honest boundaries §4 and §5) and in
the CHANGELOG bullet — the finding text below repeats the disclosure
verbatim, the attack only verifies the exclusion is REAL.

- This is not a lane divergence and not a new hole introduced by №1096:
  the battery adds NO kernel code (NO DRIFT domain — tests + data + a
  generator script); the shapes are pre-existing analysis boundaries of
  the standing walkers (the html/secret walkers stop at the
  match-expression arm; the SQL scan does not descend into the
  statement-match arms).
- The closure (the walkers descending into the match arms, or a
  fail-closed refusal of the uncovered shapes) is a separate owner
  decision in the [core][security] class — it changes kernel behavior
  and cannot ride a [tests]-class naryad. The №476 no-shelter rule is
  respected on the battery's side: no `known-` line, no case claims the
  shapes pass or refuse — the exclusion is honest silence + a loud name.

## The m01 breakdown (the battery is not vacuous)

A targeted mutation run flipped ONE negative's `expect.verdict` to `ok`
and moved the case into `cases/` — the battery went RED immediately
(`DIVERGED (the format refused a conforming input): [HTML_INJECTION]
sink clearance violated ...`), the restore returned the battery to
green. The SILENT PASS / DIVERGED machinery is live: a detector that
stops naming the frozen class, or a walker that goes quiet, paints this
battery red before any merge (the P5 promise holds).

## The verdict discipline

- 7 CAUGHT, 2 BYPASS (both pre-disclosed in the same PR's README and
  CHANGELOG — the documented-boundary class, the №1127-p10 precedent),
  0 UNdocumented bypass.
- Per §4 of the protocol: a bypass matching a documented, owner-held
  row does not block the merge — the disclosure IS the row; the finder
  naryad (the match-arm walker closure) belongs to the owner in the
  [core][security] class.

Report: docs/audits/red-team-2026-12-20-n1096/report.md (pocs/,
run-transcript.txt).
