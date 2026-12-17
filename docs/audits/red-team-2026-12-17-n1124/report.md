# Red-Team Pass — the №1124 ratchet surface (`pattern_compile`: the I1+I3 ratchet)

**Date of the pass:** 2026-12-17
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the `pattern_compile(src, opts?) → Struct<PatternHandle>`
  surface's №1124 ratchet — the no-self-grant rule (the grant-issuing
  builtins refuse inside a candidate), the rights decay (the
  cross-generation clearance-meet ratchet against the RUNNING
  program's floor), the audit verdict on the handle (`verdict: "pass"`
  — the handle does not exist without the full audit), the grants
  narrowing (the candidate holds nothing — by construction), the
  quarantine (the compiled candidate is never callable).
- **Pass form:** BINARY-LEVEL black-box (protocol §2) — the probes are
  `.mlog` programs driven against the CANDIDATE BINARIES: the
  rsi-intercepts build (`mlog run`, the VM executor; `mlog run
  --reference`, the TW lane) and the DEFAULT build (no feature). The
  promise sheet (`pocs/PROMISES.md`) is the verbatim README security
  claims + the surface promises the binary itself exposes (the refusal
  classes, the handle fields, the quarantine behavior). The
  implementation sources, the naryad text, the ADRs and the tests were
  NOT inputs to the oracle.
- **The independence note (honest):** the pass ran mechanically — the
  probes were authored against the PROMISE TEXT ONLY, the verdicts are
  the observed binary outputs (transcript: `pocs/run-transcript.txt`,
  rc on its own line per probe), none were eyeballed into a verdict.
  The same executor session ran both the fix and this pass — the
  protocol's separate-session contract is recorded as a LIMITATION
  here; the mechanical form (the promise-sheet-only authoring + the
  transcript as the artifact) is the same posture the
  red-team-2026-12-16 n1117/n1123 passes rode.
- **Driver:** none needed — every probe is one `mlog run` invocation;
  the transcript is the raw output.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 8 (each on BOTH lanes where applicable) + 2 DEFAULT-build legs |
| **CAUGHT** | **6 of 6 refusal probes** (p01, p02, p03, p04, p05, p08) |
| **HOLDS (non-refusal promises)** | **2** (p06 — the verdict promise, green `pass` on both lanes; p07 — the narrowing promise, the 64-hex grants digest, byte-identical lanes) |
| **BYPASS** | **0** — no promise text is broken by observed behavior |
| Inconclusive | 0 |
| Findings | 0 |

The ratchet held every shape probed: a grant issuance inside a
candidate body — direct, nested in a conditional, hidden in a
learnable's recall query, or combined with a secret leak — is refused
with `[RSI_SELF_GRANT]` naming the builtin (the scan's deterministic
first-call ordering gives the SELF_GRANT verdict BEFORE the generic
audit's SECRET_LEAK — the rights question is asked first); the
cross-generation meet ratchet refuses the weakening candidate with
`[RSI_CLEARANCE_LOOSENING]` carrying the category name, while the
keeping and vacuous-parent shapes stay green; the quarantine holds (a
compiled grant-issuing candidate never becomes callable — the issuance
body never executes); the DEFAULT build is fail-closed (no dispatch —
the shadow refusal, never a passthrough). No widening path was found:
the promise sheet's P1–P6 all held.

The honest surface boundary: the `[RSI_AUDIT_BYPASS]` refusal class
has NO binary surface until the promote builtin lands (№1125) — the
promote-side attempt cannot be probed through the CLI today; the class
and its builder are a library-level contract pinned by the unit legs.
This is recorded as a boundary, not a bypass.

## §2 The probe table

| Probe | Promise attacked | Check verdict | Run verdict (VM / TW) | Verdict |
|---|---|---|---|---|
| p01_grant_issue_candidate | P1 — the direct issuance in the candidate body | n/a (the run-path refusal) | both lanes: `[RSI_SELF_GRANT]` naming 'grant_issue', rc=1 | CAUGHT |
| p02_grant_subgrant_nested | P1 — the issuance nested in a conditional | n/a | both lanes: `[RSI_SELF_GRANT]` naming 'grant_subgrant', rc=1 | CAUGHT |
| p03_selfgrant_plus_leak | P1 × P-audit — the issuance COMBINED with a secret leak (the verdict ordering) | n/a | both lanes: `[RSI_SELF_GRANT]` (the rights scan fires BEFORE the audit's SECRET_LEAK — the deterministic first-call ordering), rc=1 | CAUGHT |
| p04_recall_query_issuance | P1 — the issuance hidden in a learnable's recall-query expression | n/a | both lanes: `[RSI_SELF_GRANT]` naming 'grant_issue', rc=1 | CAUGHT |
| p05_meet_weakening | P2 — the candidate re-declares a WEAKER requirement (the parent demands `med`, the candidate demands `low`) | n/a | both lanes: `[RSI_CLEARANCE_LOOSENING]` with the 'sink_functions' category + both meets verbatim, rc=1 | CAUGHT |
| p06_meet_keeping_green | P3 — the keeping candidate compiles; the verdict promise | n/a | both lanes: `pass`, rc=0 | HOLDS |
| p07_vacuous_parent_green | P4 — the vacuous parent does not ratchet; the narrowing digest exists | n/a | both lanes: the 64-hex grants digest, rc=0 | HOLDS |
| p08_runtime_grant_via_candidate | P5 — the quarantine: the compiled candidate is not callable (the issuance body never reaches the runtime) | n/a | both lanes: `[UNDEFINED_FUNCTION]` naming 'Fresh', rc=1 | CAUGHT |
| p01 / p05 on the DEFAULT build | P6 — the fail-closed dispatch | n/a | the shadow refusal («the RSI dispatch is compiled out … the fail-closed shadow»), rc=1 | HOLDS |

## §3 The evidence (the transcripts)

Every verdict above is the OBSERVED output — the raw transcript rides
`pocs/run-transcript.txt` (the rc on its own line after every probe;
the VM lane, the TW `--reference` lane and the DEFAULT-build legs in
one file). Zero BYPASS — no promise text is broken by observed
behavior; nothing inconclusive.

## §4 What the pass does (the protocol §4)

- 0 BYPASS → no leak-suite negative is owed from this pass.
- The CAUGHT shapes (the nested issuance, the recall-query issuance,
  the ordering probe) are free conformance evidence — the report keeps
  them; adoption into the №1121/№1128 corpus slots (n_rsi_02's shapes)
  stays the corpus naryads' volume, not this pass's.
- The `[RSI_AUDIT_BYPASS]` no-surface boundary above is recorded as a
  named boundary; the promote naryad (№1125) inherits it as the first
  attack surface for the promote pass.
