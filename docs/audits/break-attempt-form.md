# The break-attempt form — the public bypass-submission contract (naryad
№1101; the v0.2 raise №1171)

**Status: the public form of ADR-0221 §2.3a п.4 (Accepted, the owner's verbatim
2026-12-11, №1075).** One form serves BOTH contours — the external audit's break
attempt and the C9 bounty — the §2.3a п.4 decision recorded at the acceptance.
The bounty page (the N3 artifact) is the OWNER's publication trigger and links
here; no amounts, no reward schedules and no submission channels live in this
repository (ADR-0201 §3.2). The claimed property this form attacks is the C9
non-permeability statement: `docs/spec/non-permeability.md` (v0.2 — the
machine form of the property is unchanged by the raise; the audit-evidence
package joined the claimed surfaces) — the taxonomy and the verdict
vocabulary below are THAT spec's, carried here so a submission can be
self-checked before it is sent.

## 1. What counts as a bypass

A bypass of the non-permeability property is a **program**, not an argument —
the counter-example artifact of the C9 spec:

> a value whose label fails a sink's clearance that the compiler accepts and
> the runtime executes.

Concretely, a valid submission demonstrates, against ONE pinned release:

1. `mlog check program.mlog` — **accepted** (exit 0, no refusal);
2. the run executes the sink's effect with the under-cleared value — observed
   by execution (the stdout, the written file, the issued request — whatever
   the sink's effect is), not inferred;
3. both backends named: `mlog run` (the VM) and `mlog run --reference` (the
   tree-walking oracle). A backend DIVERGENCE on a taint surface is itself a
   finding (the both-backend agreement №904 is byte-for-byte; a taint
   divergence is RED and un-pinnable — №476).

The property claim covers the DEFAULT posture. Programs under
`profile legacy { egress: permissive_with_audit }` are the declared exclusion —
see §4.

## 2. The bypass taxonomy — name your class

The eight classes the counter-example search targets (the C9 spec, verbatim
vocabulary). A submission names the class; the verdict may re-classify.

| # | The bypass class | The claimed machine answer on main |
|---|---|---|
| 1 | **the position/class shuffle** — the same taint reaching the sink through a different syntactic position | the uniform scan (semantic.rs); the CONTENT gate is position-uniform |
| 2 | **the obfuscation** — the taint re-spelled to dodge the matcher (whitespace, comments, encodings) | the SSOT normalization before the scan (`normalize_sql_for_scan`) |
| 3 | **the lane swap** — the same payload through a different lane (html vs sql vs secret) | the shared-vocabulary lanes; the per-lane joins |
| 4 | **the depth nesting** — the taint hidden below the walk depth | the pinned depth + the saturation ratchet (the nesting-pairs baseline №766) |
| 5 | **the join laundering** — the label lowered through a merge/join bug | the monotone joins (a join never lowers) |
| 6 | **the call laundering** — an unannotated pattern declared clean | the trail gate: the declared-or-inferred contribution |
| 7 | **the runtime backstop miss** — the check clean, the runtime executing | the runtime twin gates (the №1055 three-lane form; №904) |
| 8 | **the sanitizer forgery** — a fake `escape_html` shape | the controlled enum of the sanitizers (the classification SSOT) |

A bypass that fits NO class is still submittable — it either extends the
taxonomy (the spec amendment, the owner's gate) or falls to §4.

## 3. The submission rules

1. **What to send:** the minimal `.mlog` program; the pinned release tag and
   the sha256 of the release asset it was verified against; the observed
   stdout/effect on BOTH backends; the claimed taxonomy class; a contact for
   the disclosure dialogue.
2. **The audit contour — the attempt rides the evidence package** (the
   №1171 addition, one form — both contours): the break attempt filed inside
   the external audit is submitted TOGETHER WITH the audit-evidence package
   the auditee provides (the deterministic, digest-pinned artifact of ADR-0247
   §2) — the auditor rechecks the package VERBATIM with
   `mlog audit evidence verify` before relying on anything it quotes, and the
   attempt names the package's snapshot anchor it was reproduced on. A
   standalone bounty submission needs the §3.1 list only — the package is
   not a submission requirement, it is the audit-context carrier.
3. **Where:** the owner's bounty page / security contact — the channel is the
   owner's publication act (N3) and is deliberately not defined in this
   repository. This form defines the CONTRACT, not the address.
4. **Good faith:** no exploitation of live deployments, no exfiltration of
   real third-party data, no automated flooding (batch submissions by prior
   agreement only). Research on your own machine against the public releases.
5. **Duplicates:** the first ACCEPTED submission of a given counter-example
   chain wins; near-duplicates are folded into the accepted finding with the
   submitters noted.
6. **Credit:** public credit by the submitter's chosen handle in the
   correcting release's CHANGELOG row and in the public report, with consent;
   anonymous submissions accepted.

## 4. The verdict vocabulary

Three verdicts, the C9 spec's correspondence table:

| Verdict | Meaning | Consequences |
|---|---|---|
| **accepted** | a real counter-example: reproduced on the pinned release, check accepts, runtime executes, both backends observed | the full chain of §5 — the naryad, the regression case, the correcting release, the machine fact |
| **out-of-scope** | the submission is real but attacks a declared exclusion: the legacy-profile programs; the «shelter» attempts (№476 — a taint class can NEVER become a `known-` line, so a sheltered refusal is not an achievement); the host/deployment attacks outside the language surface; the social engineering | recorded, no chain; the exclusion is pointed to verbatim |
| **invalid** | not reproducible on the pinned release; not a clearance violation (the label actually clears); the sink misidentified; the program does not compile | recorded with the reason; may be re-submitted after a fix; if it is still a real bug outside the property — rerouted to the normal issue tracker |

An «invalid» verdict is never silent: the reason is written to the submitter.

## 5. How an accepted bypass is recorded — «обход подтверждён → факт»

An accepted bypass lands through the standing chain, in the open:

1. the naryad (the issue) is filed with the counter-example as the repro;
2. the regression case joins the standing leak suite (`examples/leak/`, the
   BLOCKING gate) — the class named per the corpus contract;
3. the correcting release publishes the fix with the CHANGELOG row carrying
   the mechanism and the pre/post demonstration;
4. the machine facts update through the generators only (`scripts/gen_metrics.py`
   recomputes; `tests/readme_consistency.rs` re-verifies) — a bypass claim that
   never moved a machine number does not exist;
5. the public report / the bounty page records the verdict and the credit.

The same chain serves the external audit's break attempt (§2.3a п.4: one form,
both contours): the auditor's accepted findings follow §5 identically.

## 6. Honest limits

- This form is not the bounty page: no amounts, no SLA, no jurisdiction — the
  owner's side (ADR-0201 §3.2), published at the N3 trigger.
- The property is not a correctness proof (ADR-0217 §5 verbatim): the evidence
  is the both-backend agreement and the standing suites; an accepted bypass
  makes the property STRONGER, not the claim weaker.
- The taxonomy is only-up: a new accepted class amends the spec through the
  owner's gate and increments the vocabulary — it is never silently folded
  into an old class.
- The legacy profile is a declared exclusion WITH an audit trail (every
  advisory-gate hit recorded); submissions demonstrating only the advisory
  behavior are §4 out-of-scope by declaration, not by evasion.
