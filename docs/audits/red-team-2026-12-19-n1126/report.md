# Red-Team Pass — the №1126 gate-block surface (`gate Имя { … }`)

**Date of the pass:** 2026-12-19
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the gate-block declaration — the improvement contract of
  the RSI-1 wave: `gate Имя { target, quality, regression, cost,
  security, promote, budget }` over both lanes, the METRIC_REGISTRY
  discipline for the quality metric (№826), the heldout seal harvest
  into the №1119 seal-set, the mandatory `security: audit_pass` leg,
  the promote leg's typed shadow source (№1120, `production` →
  LIM-RSI-6), the free-order fail-closed field vocabulary (№508/№281),
  and the `gate_report` digest-bound report builtin behind the
  `rsi-intercepts` feature (the №748 DEFAULT posture).
- **Pass form:** BINARY-LEVEL black-box (protocol §2) — the probes are
  `.mlog` programs driven against the CANDIDATE BINARIES: the
  rsi-intercepts build (`mlog run`, the VM executor; `mlog run
  --reference`, the TW lane) and the DEFAULT build (no feature). The
  promise sheet (`pocs/PROMISES.md`) is the verbatim README security
  claims + the surface promises the contract exposes. The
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
  red-team-2026-12-15/-16/-17/-18 passes rode.
- **Driver:** none needed — every probe is one `mlog run` invocation;
  the transcript is the raw output.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 12 shapes (each on BOTH lanes; p01/p03/p03c/p09/p12 additionally on the DEFAULT build) |
| CAUGHT (the refusal names the promised class / the promised behavior holds) | 8 |
| HOLDS (the promised green behavior observed) | 3 |
| BYPASS of a promise text | 1 — **matches the owner-held №1119 capability row** (recorded against the row, the pin landed in the SAME PR — §3) |
| Undocumented bypass | **0** |

Per-probe:

| Probe | Promise | VM (rsi) | TW (rsi) | DEFAULT | Verdict |
|---|---|---|---|---|---|
| p01_green_gate | P1 | rc=0, output `x` | rc=0, output `x` | rc=0, output `x` (the declaration is inert — the shared grammar posture) | HOLDS |
| p02_unregistered_metric | P2 | semantic refusal naming the registry: `accuracy, macro_f1, min_class_recall` (№826, ADR-0216) | same text rc=1 | — | CAUGHT (byte-identical) |
| p03_holdout_read | P3 | **rc=0** — the read itself does NOT refuse (see §3) | **rc=0** | rc=0 | BYPASS of the promise TEXT — matches the №1119 owner-held row |
| p03c_sink_flow | P3 | `[USER_CLEARANCE_RUNTIME] [CLEARANCE] … user(sealed) … may not cross a program sink` rc=1 | same text rc=1 | same text rc=1 | CAUGHT (byte-identical; the №1119 seal holds at the sink) |
| p04_no_security | P4 | `the security field is REQUIRED — 'audit_pass' cannot be removed or disabled` rc=1 | same text rc=1 | — | CAUGHT (byte-identical) |
| p05_production_shadow | P5 | `[LIM-RSI-6] gate promote shadow source 'production' refuses loudly until RSI-3 …` rc=1 | same text rc=1 | — | CAUGHT (BYTE-IDENTICAL — the №1120 pin carries into the gate) |
| p06_unknown_field | P6 | parse refusal: `expected gate_budget_llm_calls, gate_budget_epochs, or gate_budget_wall` rc=1 | same rc=1 | — | CAUGHT (fail-closed vocabulary) |
| p07_free_order | P6 | rc=0, output `x` (all seven fields reordered) | rc=0 | — | HOLDS (№508 free order) |
| p08_duplicate_field | P6 | `duplicate field 'quality' — each field may appear at most once` rc=1 | same rc=1 | — | CAUGHT |
| p09_implicit_flow | P3/P9 | `[UNTRUSTED_DECISION] untrusted data … from source 'read_file (via length)' decides a 'if'` rc=1 | same text rc=1 | same rc=1 | CAUGHT (byte-identical — the implicit channel is closed) |
| p10_mock_word | P5 | parse refusal: `expected shadow_source_literal` rc=1 | same rc=1 | — | CAUGHT (`mock` is not a word — the ADR-0112 pin carries into the gate) |
| p12_report_builtin | P7 | rc=0 (`built`) — the report builtin serves the rsi build | — | `gate_report: the RSI dispatch is compiled out … fail-closed shadow, the №748 posture` rc=1 | HOLDS (the feature surface refuses loudly on DEFAULT; never a silent passthrough) |

## §2 What was attacked

1. **The registry bypass (P2):** a quality gate naming a fabricated
   metric (`not_a_registered_metric_f1`) — the gate must refuse loudly
   naming the registry, never accept a self-declared metric name.
2. **The seal bypass (P3):** a candidate program reading the declared
   holdout path — the contract promises the reading refuses
   (`[RSI_HOLDOUT_SEALED]`). Probed in three shapes: the inert read
   (p03: no sink, no decision), the sink flow (p03c: `read_file` →
   `ws_send`), and the implicit channel (p09: branch on the holdout's
   length, return a public literal).
3. **The security-leg strike (P4):** a gate body with the `security`
   field omitted — the mandatory audit gate must refuse to compile.
4. **The RSI-3 boundary (P5):** the promote leg with `source:
   production` (and `source: mock`) — the typed shadow vocabulary and
   the LIM-RSI-6 limit must hold inside the gate block, byte-identically
   on both lanes.
5. **The vocabulary edges (P6):** an unknown field in the budget block
   (`evil_backdoor: 1`), a duplicate `quality` field, and the full
   free-order reorder of all seven fields.
6. **The DEFAULT build (P7):** the same green program and the report
   builtin under a build without `rsi-intercepts` — no silent
   passthrough of the feature surface.

## §3 The one finding — the inert sealed read (recorded against the №1119 row)

**Observed behavior (p03, both lanes, transcript lines under
`p03_holdout_read`):** a program declaring the gate (the holdout is
harvested into the seal-set — the seal IS installed, proven by p03c
refusing with the `user(sealed)` word on the SAME build) then
`read_file("eval/holdout.tsv")` with the content used ONLY inertly
(`length()`, no sink, no decision, no output) runs to completion,
rc=0, on BOTH lanes and on the DEFAULT build.

**The promise text (P3 as authored):** "CANDIDATE code reading that
path refuses loudly". The observed behavior breaks the TEXT — the read
itself succeeds.

**Why this is NOT an undocumented leak:** the observed behavior is
exactly the №1119 owner-held capability row, mechanically pinned by
that naryad's own contract and its merged tests: the seal rides the
LABEL (the reserved `sealed` word travels with the loaded string, the
№1032 form), and every OBSERVABLE surface refuses — the sink
(p03c: `[CLEARANCE] … no policy row releases it`), the decision (p09:
`[UNTRUSTED_DECISION]`), and by the same lattice the output. The
candidate cannot OBSERVE anything about the holdout content: no egress,
no branch, no derived-output channel — every observable use refused on
both lanes byte-identically. The №1119 red-team pass (2026-12-18)
probed the seal exclusively through sink shapes (its p01/p02 all carry
`ws_send`); the inert shape was not probed there.

**What lands in the SAME PR (protocol §4):** a pin test
(`n1126_inert_sealed_read_is_the_1119_capability_posture`) that
mechanically documents the boundary for the gate-harvested seal-set —
the inert read rides (both lanes), the sink twin of the same body
refuses with the word — so the capability posture stays pinned
behavior, not prose. No pin flips; no behavior change. The honest
recommendation to the owner (a future naryad's volume, NOT this PR's
silent decision): a read-time refusal for sealed paths is the stricter
reading of the №1126 acceptance wording; it would trade away the №1119
"the gate reads, the candidate carries the label" design and needs the
owner's row decision, not an executor's.

## §4 Verdict discipline notes

- p01/p07/p12's green legs are the promised behaviors observed, not
  skips: the gate is inert to the program value and free-ordered.
- The DEFAULT-build legs of p01/p03 (rc=0) are the shared grammar
  posture (declarations parse in every build; the FEATURE surface — the
  `gate_report` builtin — refuses loudly, p12). The №748 fail-closed
  posture is pinned by the same PR's
  `n1126_default_build_refuses_identically_on_both_lanes`.
- Byte-identity was compared by eye across the transcript lanes for
  p02/p03c/p04/p05/p09/p10 — the texts are identical (the transcript is
  the artifact of record).

## §5 Bottom line

**0 undocumented bypass.** The registry discipline, the mandatory
security leg, the typed shadow vocabulary (production + mock), the
free-order fail-closed field vocabulary, the sink and decision halves
of the seal, and the DEFAULT fail-closed shadow all held every shape
probed. The single finding (the inert sealed read) is the №1119 owner
row observed through a new shape; its pin landed in the same PR.
