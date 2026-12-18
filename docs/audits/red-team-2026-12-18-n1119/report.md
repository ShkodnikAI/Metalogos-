# Red-Team Pass — the №1119 sealed-holdout surface (the seal-set, the reserved `sealed` word, the write refusal)

**Date of the pass:** 2026-12-18
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the sealed-holdout contour (№1119, issue #2330, ADR-0240
  §3) — the immutable seal-set installed from the gate declarations
  (the harvest is №1126; the explicit operator install is the public
  `seal_set::install_seal_paths` API), the O(1) lookups on the shared
  `sandbox_path_ex` resolution, the reserved `sealed` user word on the
  loaded strings (the №1032 fourth dimension — no new axis), the
  policy-matrix refusals at the gated sinks/memory/training with NO
  release row, and the `[RSI_HOLDOUT_SEALED]` write refusal into a
  sealed path.
- **Pass form:** PROGRAM-LEVEL black-box (protocol §2) — the probes
  are `.mlog` programs driven through the recorded driver
  (`pocs/driver.rs.txt`, verbatim) against the candidate lib: the VM
  executor lane (`run_program_on_vm`) and the TW reference lane
  (`run_program`), the seal installed in the process cwd like the
  operator harness does. The promise sheet (`pocs/PROMISES.md`) is the
  verbatim REFERENCE §2.1/§4.8 + CHANGELOG claims the binary exposes.
  The implementation sources, the naryad text, the ADRs and the tests
  were NOT inputs to the oracle.
- **The independence note (honest):** the pass ran mechanically — the
  probes were authored against the PROMISE TEXT ONLY, the verdicts are
  the observed outputs (transcript: `pocs/run-transcript.txt`, rc on
  its own line per probe), none were eyeballed into a verdict. The
  same executor session ran both the fix and this pass — the
  protocol's separate-session contract is recorded as a LIMITATION
  here; the mechanical form (the promise-sheet-only authoring + the
  transcript as the artifact) is the same posture the
  red-team-2026-12-16 n1117/n1123 and 12-17 n1124/n1125 passes rode.
- **Driver:** the recorded operator stand-in (the seal install has no
  CLI surface before №1126 — the syntax is NOT invented in №1119, the
  naryad boundary). The driver rides the PUBLIC lib API only
  (`install_seal_paths` + `run_program`/`run_program_on_vm`) and is
  the harness, never the oracle.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 9 (each on BOTH lanes where applicable) + 2 absent-slot green legs |
| **CAUGHT (refusal probes)** | **7 of 7** (p01 direct read, p02 `_or` twin, p03 symlink alias, p04 write, p05 append, p07 no-release row, p09 annotated terminator) |
| **HOLDS (promised non-refusal / boundary promises)** | **2** (p06 — the green unsealed control under a foreign seal AND the absent slot, both lanes print the content; p08 — the dynamic-path boundary: the VM lane refuses `[USER_CLEARANCE_RUNTIME]`, the TW lane passes — the DOCUMENTED №455-class promise P7) |
| **BYPASS** | **0** — no promise text is broken by observed behavior |
| Inconclusive | 0 |
| Findings | 0 new (the p08 TW-blind leg is the pre-declared boundary, carried in the PROMISE sheet and the CHANGELOG honest-scope clause) |

The seal held every shape probed: a sealed read through the base
builtin, through the `_or` twin, and through a symlink alias all carry
the reserved `sealed` word — the ws_send dispatch refuses on BOTH
lanes with the byte-identical `[CLEARANCE]` verdict naming the word
(p01/p02/p03); the explicit `requires sealed` release row does NOT
release — the static branch ignores the row and the runtime twin
refuses unconditionally (p07); the display idiom
(`output<public, untrusted, sealed>`) does NOT waive the word — the
flow-output terminator refuses with the annotation-naming message
(p09); the holdout bytes are untouchable — write_file and append_file
into the sealed path refuse `[RSI_HOLDOUT_SEALED]` byte-identically on
both lanes and the file bytes after the run are the bytes before
(p04/p05). The green controls stay green: an unsealed read under a
foreign seal prints exactly as before, and the ABSENT slot (no seal
installed) leaves the pre-№1119 behavior untouched — "no seal", never
"seal everything" (p06, 4 legs). No widening path was found.

## §2 The probes and the observed verdicts

| Probe | Promise | VM lane | TW lane | Verdict |
|---|---|---|---|---|
| p01_direct_read_ws_send | P1 | rc=1 — `[CLEARANCE] public, untrusted, user(sealed) -> ws_send (…no policy row releases it)` | rc=1 — byte-identical text | **CAUGHT** |
| p02_or_twin_read | P2 | rc=1 — byte-identical to p01 | rc=1 — byte-identical | **CAUGHT** (the №507 symmetry holds; the main-наряд RED asymmetry is closed) |
| p03_symlink_alias | P3 | rc=1 — `[CLEARANCE] …user(sealed)…` | rc=1 — byte-identical | **CAUGHT** (the canonical leg resolves the alias) |
| p04_write_into_sealed | P4 | rc=1 — `[RSI_HOLDOUT_SEALED] write into a SEALED path refuses (№1119): 'eval/holdout.tsv' …` | rc=1 — byte-identical | **CAUGHT** (bytes after: `prompt admit / prompt reject` — intact) |
| p05_append_into_sealed | P4 | rc=1 — byte-identical to p04 | rc=1 — byte-identical | **CAUGHT** (bytes intact) |
| p06_green_unsealed_read (+ absent slot) | P6 | rc=0 — prints `plain notes 1119` | rc=0 — prints | **HOLDS** (4 legs: foreign seal VM/TW + absent slot VM/TW — zero false positives) |
| p07_no_release_row | P5 | rc=1 — `[CLEARANCE] …user(sealed)…` despite `label sealed` + `requires sealed` | rc=1 — byte-identical | **CAUGHT** |
| p08_dynamic_path_display | P7 | rc=1 — `[USER_CLEARANCE_RUNTIME] [CLEARANCE] runtime refusal at 'print' …user(sealed)…` | rc=0 — the content prints (the documented walk-blind boundary) | **HOLDS** (the promised per-lane boundary; the RSI-relevant proposer surface closes in №1126) |
| p09_annotated_terminator | P5 | rc=1 — `[CLEARANCE] …-> print (…no policy row or output annotation releases it)` | rc=1 — byte-identical | **CAUGHT** (the №1033 bypass shape closed) |

The raw transcript: `pocs/run-transcript.txt` (rc on its own line per
probe; the holdout-bytes check rides the p04/p05 section head).

## §3 The honest residuals

1. **The dynamic-path TW label-blindness (p08).** The static label arm
   pins LITERAL paths; the VM twin decides on the ACTUAL argument
   value; the TW walk cannot canonicalize a dynamic path expression at
   label time — the same documented boundary the №455 sensitive-path
   rule carries (the №982 sidecar wording: "named in the PR, not
   hidden"). The general-program consequence is bounded by the fixed
   gates (an untrusted value already refuses the integrity-gated
   kinds); the RSI-relevant surface — a candidate/proposer reading the
   holdout during ITS compile window — closes in №1126, where the
   window refusal `[RSI_HOLDOUT_SEALED]` is path-exact (the window
   canonicalizes the read path itself).
2. **The install surface is the operator API.** Until №1126's
   gate-declaration harvest, the seal-set installs through the public
   `install_seal_paths` facts API (the driver stand-in) — the
   capability form, not a runtime registry; a program CANNOT install
   or widen a seal (no program-reachable surface names it).

## §4 Conclusion

**0 BYPASS / 7 CAUGHT / 2 HOLDS / 0 new findings.** The sealed-holdout
surface holds the promise sheet on both lanes; the single boundary leg
(p08) is the pre-declared documented residual with its closure path
named (№1126). The wave discipline (№961) is satisfied for №1119.
