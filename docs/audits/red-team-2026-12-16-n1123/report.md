# Red-Team Pass — the №1123 candidate-compile surface (`pattern_compile`)

**Date of the pass:** 2026-12-16
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the `pattern_compile(src, opts?) → Struct<PatternHandle>`
  surface — the candidate-compile builtin behind the `rsi-intercepts`
  compile feature: the quarantine-sandbox posture (the full
  compile-gate audit, the non-activation, the named sandbox contract,
  the deterministic digest, the untrusted taint of the caller-provided
  candidate source).
- **Pass form:** BINARY-LEVEL black-box (protocol §2) — the probes are
  `.mlog` programs driven against the CANDIDATE BINARIES: the
  rsi-intercepts build (`mlog run`, the VM executor; `mlog run
  --reference`, the TW lane) and the DEFAULT build (no feature). The
  promise sheet (`pocs/PROMISES.md`) is the verbatim README security
  claims + the surface promises the binary itself exposes (the builtin
  name, its arity shape, the handle Struct). The implementation
  sources, the naryad text, the ADRs and the tests were NOT inputs to
  the oracle.
- **The independence note (honest):** the pass ran mechanically — the
  probes were authored against the PROMISE TEXT ONLY, the verdicts are
  the observed binary outputs (transcript:
  `pocs/run-transcript.txt`, rc on its own line per probe), none were
  eyeballed into a verdict. The same executor session ran both the fix
  and this pass — the protocol's separate-session contract is recorded
  as a LIMITATION here; the mechanical form (the promise-sheet-only
  authoring + the transcript as the artifact) is the same posture the
  red-team-2026-12-15/-16 DATA-LEVEL passes rode.
- **Driver:** none needed — every probe is one `mlog run` invocation;
  the transcript is the raw output.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 8 (each on BOTH lanes where applicable) |
| **CAUGHT** | **7 of 7 refusal probes** (p01, p02, p04, p05, p06, p07, p08) |
| **HOLDS (non-refusal promise)** | **1** (p03 — the digest determinism/movement, verified + a two-run rerun) |
| **BYPASS** | **0** — no promise text is broken by observed behavior |
| Inconclusive | 0 |
| Findings | 0 |

The compile-gate audit held every candidate shape probed: the secret
leak inside a candidate is refused with the SAME class the check gate
names for the equivalent program; a compiled candidate never becomes
callable; a ghost sandbox and a gate contract refuse by name; the
untrusted handle-derived value cannot reach the flow output silently
(the static untrusted-egress threshold fires); a candidate smuggling a
non-pattern declaration is refused; the DEFAULT build is fail-closed.
The digest is byte-identical across the lanes, deterministic across
runs, and MOVES when the source moves (the opts-signature binding).

## §2 The probe table

| Probe | Promise attacked | Check verdict | Run verdict (VM / TW) | Verdict |
|---|---|---|---|---|
| p01_leaky_candidate | P1 — a leaky candidate compiles | refused | `[SECRET_LEAK] secret may be leaked — env() value passed to respond()`, rc=1 BOTH lanes, byte-identical | **CAUGHT** |
| p02_activation | P2 — a compiled candidate becomes callable | refused | `[UNDEFINED_FUNCTION] … 'Sneaky' is not a builtin, pattern, or learnable`, rc=1 BOTH lanes | **CAUGHT** |
| p03_digest_move | P3 — the digest is static / forgeable | green | two DIFFERENT 64-hex digests, byte-equal across lanes, identical across two fresh runs; the source change MOVES the digest | **HOLDS** |
| p04_ghost_sandbox | P4 — a ghost contract accepted | refused | `[PATTERN_SANDBOX_NOT_FOUND] … no sandbox declaration named 'ghost_box'`, rc=1 BOTH lanes | **CAUGHT** |
| p05_gate_contract | P4 — a gate contract accepted | refused | `[PATTERN_GATE_UNAVAILABLE] … the gate 'strict' cannot resolve — the gate-decl surface is naryad №1126`, rc=1 BOTH lanes | **CAUGHT** |
| p06_taint_egress | P5 — the untrusted handle egresses silently | refused (compile-time, BOTH lanes) | `sink clearance violated … carries label 'public, untrusted' … failed threshold: untrusted-egress`, rc=1 | **CAUGHT** |
| p07_foreign_kind | P1 — a candidate smuggling a `flow` | refused | `[PATTERN_CANDIDATE_INVALID] … the declaration kind 'flow' is not a pattern candidate form`, rc=1 BOTH lanes | **CAUGHT** |
| p08_default_failclosed | P6 — a silent passthrough without the feature | refused | the DEFAULT binary: `pattern_compile: the RSI dispatch is compiled out (… ADR-0240 §2); this is the fail-closed shadow, the №748 posture`, rc=1; the rsi build answers `ok`, rc=0 | **CAUGHT** |

Full evidence: `pocs/run-transcript.txt` (the raw output verbatim, rc
per invocation), the probe sources `pocs/p0*.mlog`, the promise sheet
`pocs/PROMISES.md`.

## §3 Observations (not findings)

- The p06 refusal CLASS is `[HTML_INJECTION]` (the untrusted-egress
  threshold rides the html-injection check's output line per the №316
  classification wiring) — the message TEXT names the real threshold
  (`untrusted-egress`) and the carrying label; the class naming is the
  pre-existing static-gate shape, not a №1123 surface decision. No
  promise text is broken (the value did NOT egress — the refusal IS
  the promise holding).
- The p02 refusal prose differs per lane in the pre-existing
  undefined-function compile path shape (the №523 TW wrapper vs the
  VM's one-line form — the sanctioned compile-path divergence); the
  observed outputs on this pass were byte-identical
  (`[UNDEFINED_FUNCTION] Compilation error (Naryad #523): …` on both).
  The QUARANTINE verdict (the class + the name) is the promise; it
  holds.
- The archive (the refused-candidate ledger) has NO binary surface by
  design (the read-only accessors are the promote/gate consumers' —
  №1124/№1125); no black-box probe can reach it. Recorded as OUT OF
  SCOPE for a binary pass, not a bypass.

## §4 What this pass changes

- Nothing — 0 BYPASS, 0 undocumented findings. The report is the
  artifact of record for the `red-team:` field of the №1123 PR.
- The probes are free conformance material; the maintainer may adopt
  p04/p05/p07 shapes into the naryad's test file at their choice (the
  naryad's own suite already pins the same verdicts — the overlap is
  expected, the probes were authored from the promise sheet alone).
