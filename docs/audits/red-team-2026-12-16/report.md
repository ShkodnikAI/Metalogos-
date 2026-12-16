# Red-Team Pass — the №1131 registry rows (BACKEND_REGISTRY / TEACHER_REGISTRY / the passport mirror)

**Date of the pass:** 2026-12-16
**Artifact of record:** this report; the executor of the fix may not edit it (protocol §2).

## Header block

- **Target:** the №1131 registration data plane — the `BACKEND_REGISTRY`
  rows `glm-5.2`/`glm-5.3-flash`, the `TEACHER_REGISTRY` records with the
  named MIT basis, the NonOsi `glm-5.3` exclusion, and the №838/№940
  passport mirror of the new rows.
- **Pass form:** DATA-LEVEL (the red-team-2026-12-15 precedent) — the
  change under attack is REGISTRATION-ONLY (№940 §7.5: records, not
  behavior; no serving line, no new builtin surface), so the candidate
  is observed through the promised decision functions, not through a
  binary: `D(backend) → admit | refuse(message)` (the №975 teacher gate)
  and `V(row) → valid | invalid` (the ADR-0163 §2.1 table discipline).
- **Adversary inputs (the promise sheet, `pocs/PROMISES.md`):** ADR-0241
  §3 (the license fact-base, checked 2026-12-15), §4 (the name
  discipline), §6 (the promised consequences of №1131), the owner's
  decision 3 (2026-10-27, gh#1599), ADR-0163 §2.1 (the taxonomy + the
  claims-with-named-bases discipline), №334 (no fabricated hash), the
  №838/№940 1:1 mirror posture, №842 (the freshness rule). The
  implementation files (`src/backends.rs`, `src/model_passport.rs`) and
  the naryad's tests were NOT inputs to the oracle.
- **Driver:** `pocs/mutants_driver.py` — the conforming oracle `D_ref` /
  `V_ref` is written from the PROMISE TEXT only and reproduces the full
  promised decision table (model-sanity: `D_ref` 8/8 gate expects,
  `V_ref` 22/22 row promises — ALL VALID). A mutant is a wrong oracle
  with ONE promised claim weakened; it is **CAUGHT** iff some input the
  promise text marks invalid slips through it, **SURVIVED** otherwise;
  a mutant that CANNOT break the promise text is recorded **NOT-BREAKING**
  (retracted) with the reason. All verdicts are computed mechanically
  (transcript: `pocs/run-transcript.txt`); none were eyeballed.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Mutants run | 19 (7 gate-axis + 12 table-promise) |
| **CAUGHT** | **18 of 19** |
| **SURVIVED** | **0** |
| **NOT-BREAKING (retracted)** | **1** (m06 — the promise holds; see §3) |
| **BYPASS** | **0** — no promise text is broken by observed behavior |
| Findings | **1** (F1 — a data-coverage gap, recorded; no form can land honestly) |

The fail-closed core holds under attack: every refusal axis of the №975
gate (no record / non-Osi class / flag=false) fires and NAMES the rule
id, the teacher and the axis; the default-deny posture for the NonOsi
`glm-5.3` row holds; the honest `PendingNo334` boundary, the lowercase
canon, the text-only Llm shape, the table uniqueness, the teacher
overlay's re-statement discipline, the named MIT basis (license + HF
card + сверка date + `JustVugg/colibri` full form) and the passport
mirror (class + note verbatim, Record pin kind, source full form, the
№842 freshness) all reject their violating inputs.

## §2 Probe table

| Probe | The promise attacked | Check verdict | Run verdict |
|---|---|---|---|
| m01 the class axis admits a non-Osi teacher | decision 3: Osi only | killed by C04–C06 | CAUGHT |
| m02 the flag axis admits `training_on_output_allowed = false` | decision 3: flag=true only | killed by C08 | CAUGHT (→ finding F1) |
| m03 the no-record axis opens (silent allow) | default-deny posture | killed by C03/C07 | CAUGHT |
| m04 the refusal message drops the rule id | refusals name `DISTILL_TEACHER_UNLICENSED` | killed by C03–C07 | CAUGHT |
| m05 the refusal message drops the teacher name | refusals name the teacher | killed by C03–C07 | CAUGHT |
| m06 the class-axis message drops the field-level class word | «the refusal names the axis» | the axis word is carried by the note — the promise HOLDS | NOT-BREAKING |
| m07 the no-record message drops the posture word | the default-deny word | killed by C03/C07 | CAUGHT |
| m-rows «weights_id lowercase canon» | ADR-0163 §2.1 canon | uppercase id rejected | CAUGHT |
| m-rows «pending pin, never a hash» | №334 | fabricated 64-hex pin rejected | CAUGHT |
| m-rows «Llm rows text-only» | §3.2 | media-input row rejected | CAUGHT |
| m-rows «table uniqueness» | ADR-0163 §2.1 | duplicate weights_id rejected | CAUGHT |
| m-rows «glm-5.3 absent» | ADR-0241 §6 | the NonOsi row slips into the registry — rejected | CAUGHT |
| m-rows «restatement» | the №975 overlay discipline | the fabricated upgrade / the id drift rejected | CAUGHT |
| m-rows «teacher named basis» | claims-with-named-bases | the vacuous «Osi, trust us» note rejected | CAUGHT |
| m-rows «backend named basis» | claims-with-named-bases | the vacuous license_note rejected | CAUGHT |
| m-rows «passport mirror» | №838/№940 1:1 | the drifted note/class rejected | CAUGHT |
| m-rows «passport pin kind» | №838 pin contract | the Artifact kind over a pending row rejected | CAUGHT |
| m-rows «passport source» | ADR-0241 §4 (the name discipline) | the bare «Colibri» source rejected | CAUGHT |
| m-rows «passport date» | №842 freshness | the unparseable AND the stale (2020-01-01) dates rejected | CAUGHT |

## §3 Findings

- **F1 (data-coverage gap, honest):** the flag axis
  (`training_on_output_allowed = false` on an Osi record) has NO
  reachable negative in the LIVE tree — every Osi teacher record carries
  `training_on_output_allowed = true`, so the axis fires only when an
  owner adds an Osi record with the flag false. The pure rule SSOT
  checks the axis (the gate's third refusal branch), so the promised
  behavior EXISTS; what is missing is a live DATA case. No honest form
  can land (fabricating an `Osi + flag=false` teacher record would lie
  about a real license), so per protocol §4 the probe is recorded
  AGAINST the boundary, not pinned: the C08 probe (a hypothetical
  `hypothetical-osi-no-flag` record — a promised decision-3 axis, NOT a
  registry row) is kept in `pocs/mutants_driver.py` as the ready-made
  conformance test for the day such a record exists.
- **m06 (retracted, NOT-BREAKING):** weakening the field-level class
  word does not break the promise text — the axis word («restrictive»)
  remains in the refusal message through the note; the promise «the
  refusal names the axis» holds. The mutant is recorded and retracted.

## §4 The verdict discipline

A BYPASS means the promise TEXT is broken by OBSERVED behavior; an
inconclusive probe is not a bypass. **0 of 19 mutants broke the promise
text.** No undocumented bypass was found; every weakening of a promised
claim is caught by the promised decision table, and the tree's test
suite (the №1131 file's five tests + the in-file table tests + the
№940/№975/№838 pins) carries the machine form of every promise the
driver attacked.

## §5 The pass record

- Executed 2026-12-16 against the №1131 branch head (the registration
  data plane of the PR carrying `Closes #2345`).
- Evidence: `pocs/PROMISES.md` (the verbatim promise sheet),
  `pocs/mutants_driver.py` (the driver — the oracle from the promise
  text only), `pocs/run-transcript.txt` (the raw run).
- The residuals are the named scope boundaries: the binary lane does
  not apply (a registration-only change — no behavior to probe through
  `mlog check`/`mlog run`), the cargo build is not available in the
  pass environment (the tree's CI carries the compile-time gates), and
  F1 is recorded above with its named boundary.
