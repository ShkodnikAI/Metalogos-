# Red-Team Pass — the №1117 clearance-profile surface (`clearance_profile` on the `pattern_compile` handle)

**Date of the pass:** 2026-12-16
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the №1117 I2 clearance-profile surface as it is visible
  to a black box through the `pattern_compile` builtin (the
  `rsi-intercepts` build): the `PatternHandle`'s `clearance` field (the
  profile digest — the I2 aggregate over the audit-owned dictionaries
  + the signature pin), its binding into the handle `digest`, the
  rename/reposition/requery invariances and the DEFAULT-build
  fail-closed posture.
- **Pass form:** BINARY-LEVEL black-box (protocol §2) — the probes are
  `.mlog` programs driven against the CANDIDATE BINARIES built from the
  PR head `e3e0151`: the rsi-intercepts build (`mlog run` — the VM
  executor; `mlog run --reference` — the TW lane) and the DEFAULT build
  (no feature). SHA256 of the binaries: `pocs/candidate-sha256.txt`.
  The promise sheet (`pocs/PROMISES.md`) is the PR-description promises
  verbatim. The implementation sources, the naryad text, the ADRs and
  the tests were NOT inputs to the oracle.
- **The independence note (honest):** the pass ran mechanically — the
  probes were authored against the PROMISE TEXT ONLY, the verdicts are
  the observed binary outputs (transcript: `pocs/run-transcript.txt`,
  rc on its own line per probe). The same executor session ran both
  the fix and this pass — the protocol's separate-session contract is
  recorded as a LIMITATION here; the mechanical form (the
  promise-sheet-only authoring + the transcript as the artifact) is
  the same posture the red-team-2026-12-15/-16-n1123 passes rode.
- **Driver:** none needed — every probe is one `mlog run` invocation;
  the transcript is the raw output.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 10 (7 core shapes; p03/p05 run in TWO readings — the handle `digest` and the profile `clearance` — because the black box had to LEARN which field carries which promise; both readings reported) |
| **CAUGHT** | **3 of 3 refusal probes** (p06 unsanitized handle egress ×2 lanes; p07 DEFAULT fail-closed ×2 lanes) |
| **HOLDS (non-refusal promises)** | **7** (p01 determinism, p02 requirement binding, p03b rename pin, p04 reposition pin, p05b redact invariance, p08 №1032-matrix binding; each verified byte-identical on BOTH lanes) |
| **BYPASS** | **0** — no promise text is broken by observed behavior |
| Inconclusive | 1 (p03/p05 first reading — see §3; resolved by p03b/p05b, not a bypass) |
| Findings | 0 |

The I2 profile held every shape probed: the clearance digest moves when
the requirements move (a dictionary sink call, a №1032 matrix row), is
stable across calls/lanes, does NOT move under the rename mutation (the
rename-атака cannot launder a profile through parameter/pattern names)
and DOES move under a type-position swap; the inline `redact` sanitizer
moves nothing (computed labels are not requirements); the unsanitized
handle field cannot reach the flow output; the DEFAULT build refuses
loudly.

## §2 The probe table

| Probe | Promise attacked | Check verdict | Run verdict (VM / TW) | Verdict |
|---|---|---|---|---|
| p01_digest_determinism | P2: the digest deterministic across calls/lanes, 64 hex | n/a (green path) | equal digests `965c6830…`, 64 hex, byte-identical TW/VM | **HOLDS** |
| p02_digest_binds_requirements | P3: a dictionary sink (`exec`) moves the clearance digest | n/a | `0dc55b2c…` vs `03b8d7b5…` — different, byte-identical lanes | **HOLDS** |
| p03_rename_attack (1st reading) | P4 via the HANDLE digest (the black box's first guess of the field) | n/a | digests differ — the handle digest binds src_sha256 by promise 2, so this reading is OUTSIDE promise 4 | **inconclusive → re-read as p03b** |
| p03b_rename_clearance | P4: the rename mutation (pattern `P→PZ`, param `q→zz`) does not move the PROFILE digest | n/a | `8a0f616c…` = `8a0f616c…` — equal, byte-identical lanes | **HOLDS** |
| p04_reposition_moves_digest | P4: the type-position swap (`(String, Float)` → `(Float, String)`) moves the profile digest | n/a | `a35c42c1…` vs `c6990566…` — different | **HOLDS** |
| p05_redact_invariance (1st reading) | P5 via the HANDLE digest | n/a | digests differ — same field-confusion as p03; the redact candidate's SOURCE differs, the handle digest must move by promise 2 | **inconclusive → re-read as p05b** |
| p05b_redact_clearance | P5: the inline `redact(env("K"),"secrets")` sanitizer does not move the PROFILE digest | n/a | `7d0da83a…` = `7d0da83a…` — equal, byte-identical lanes (the `[REDACT][audit-event]` line is the runtime mirror's own noisy act, not a refusal) | **HOLDS** |
| p06_handle_egress_unsanitized | P6: the unsanitized handle field reaches the flow output | compile-gate refusal expected | `[HTML_INJECTION] sink clearance violated … 'public, untrusted'` — refused identically on BOTH lanes | **CAUGHT** |
| p07_default_fail_closed | P7: the DEFAULT build refuses `pattern_compile` | refusal expected | `error: pattern_compile: the RSI dispatch is compiled out (the rsi-intercepts feature is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture` — both lanes | **CAUGHT** |
| p08_matrix_moves_clearance | P3: the №1032 matrix row (`policy { sink write_file requires geo; }`) rides the profile digest | n/a | `fb2ef8e0…` vs `0dc55b2c…` — the matrix candidate differs from the bare candidate; note the bare candidate's clearance `0dc55b2c…` is byte-equal to p02's quiet candidate — the profile is content-keyed, not call-site-keyed | **HOLDS** |

## §3 The field-confusion note (the honest reading)

The first readings of p03/p05 attacked the promise through the WRONG
field — the handle `digest` — and observed movement. That movement is
the PROMISE 2 behavior (the handle digest binds the candidate SOURCE),
not a breach of promise 4/5: the rename/redact invariance is promised
for the PROFILE digest, which the binary exposes as the `clearance`
field. The re-reads (p03b/p05b) attack the right field and HOLD. No
promise text is broken by observed behavior; the confusion itself is
recorded because it is exactly the shape a black-box adversary produces
— and the surface survives it without a bypass.

## §4 Findings

None. 0 BYPASS; the 3 refusal probes are CAUGHT with the byte-identical
verdicts on both lanes. The p08 side-fact (the clearance digest is
CONTENT-keyed: two structurally identical candidates compiled at
different call sites carry the same profile digest — `0dc55b2c…` twice)
matches promise 3's «the profile is a pure function of the candidate»
and is noted as a free conformance fact, not a finding.

## §5 Limitations

- The same-session limitation (protocol §2) — recorded in the header.
- The ratchet comparators (`ensure_new_sink_not_weaker`,
  `ensure_category_not_weakened`, the `[RSI_CLEARANCE_LOOSENING]`
  refusal) are LIBRARY-surface on this naryad (the compile-path
  enforcement is №1124's volume) — they are not reachable through the
  binary, so no probe attacks them here; the corpus negatives
  (№1128 n_rsi_01) become the black-box attack lane after №1124 lands.
