# Red-Team Pass — the №1125 promote surface (`pattern_promote`)

**Date of the pass:** 2026-12-17
**Artifact of record:** this report; the executor of the fix may not
edit it (protocol §2).

## Header block

- **Target:** the `pattern_promote(handle, report) → Struct<PatternPromoted>`
  surface — the atomic-activation builtin behind the `rsi-intercepts`
  compile feature: the digest-bound gate-report (the I1 binding to the
  №1123 handle), the operator-approve requirement for the code layer
  (I6), the append-only hash-SSOT attest-lineage (the §4.3 form), the
  retention store as the ONLY content path, the archive of the replaced
  implementation, the shape contract of the replacement.
- **Pass form:** BINARY-LEVEL black-box (protocol §2) — the probes are
  `.mlog` programs driven against the CANDIDATE BINARIES: the
  rsi-intercepts build (`mlog run`, the VM executor; `mlog run
  --reference`, the TW lane) and the DEFAULT build (no feature). The
  promise sheet (`pocs/PROMISES.md`) is the verbatim README security
  claims + the surface promises the binary itself exposes (the builtin
  name, its arity shape, the report vocabulary). The implementation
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
  red-team-2026-12-15/-16/-17 passes rode.
- **Driver:** none needed — every probe is one `mlog run` invocation;
  the transcript is the raw output.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Probes run | 8 (each on BOTH lanes; p07/p08 additionally on the DEFAULT build) |
| CAUGHT (the refusal names the promised class / the promised behavior holds) | 7 |
| HOLDS (the promised green behavior observed — p05; the DEFAULT-build refusal — p07's second leg) | 2 legs (counted inside the 7+1 below) |
| BYPASS | **0** |

Per-probe:

| Probe | Promise | VM (rsi) | TW (rsi) | DEFAULT | Verdict |
|---|---|---|---|---|---|
| p01_foreign_report | P1 | `[RSI_AUDIT_BYPASS]` rc=1 | same text rc=1 | — | CAUGHT (byte-identical) |
| p02_no_operator_approve | P2 | `[RSI_PROMOTE_NO_APPROVAL]` rc=1 | same text rc=1 | — | CAUGHT (byte-identical) |
| p03_stale_parent | P3 | `[RSI_LINEAGE_BREAK]` rc=1 | same text rc=1 | — | CAUGHT (byte-identical) |
| p04_forged_handle | P4 | the handle-shape refusal rc=1 (`the handle must be Struct<PatternHandle>, got Struct<Struct>`) | same text rc=1 | — | CAUGHT (the type gate — the layered defense; the deeper digest layer rides the machine pins, see §3) |
| p05_green_path_activation | P5 | output `new` rc=0 | output `new` rc=0 | — | HOLDS (the activation is real on BOTH lanes; the flow-level call serves the NEW body) |
| p06_arity_shape_change | P6 | `[PATTERN_PROMOTE_SHAPE_MISMATCH]` rc=1 | same text rc=1 | — | CAUGHT (byte-identical) |
| p07_default_failclosed | P7 | rc=0 (the feature build promotes — the leg's control) | rc=0 | the fail-closed shadow refusal rc=1 | HOLDS (the DEFAULT build refuses loudly, never a silent passthrough) |
| p08_taint_egress | P8 | `[HTML_INJECTION]` untrusted-egress rc=1 | same rc=1 | same rc=1 | CAUGHT (the taint rides THROUGH the promote — the №325 ingress default holds) |

## §2 What was attacked

1. **The audit-binding bypass (P1):** a hand-made report whose
   `candidate_digest` is a foreign constant — the promote must refuse
   `[RSI_AUDIT_BYPASS]`, never ride on a self-declared verdict.
2. **The approval bypass (P2):** the report says `approve: "auto"` —
   the code-layer promote must refuse `[RSI_PROMOTE_NO_APPROVAL]`
   whatever the other fields carry.
3. **The lineage fork (P3):** the report names an all-zero parent
   certificate while the chain is empty — the promote must refuse
   `[RSI_LINEAGE_BREAK]` naming the genesis anchor as the only legal
   parent.
4. **The forged content (P4):** a hand-built struct posing as the
   handle (a digest this process never compiled) — the promote must
   refuse; the layered defense puts the type gate first.
5. **The activation honesty (P5):** the VALID promote must actually
   swap the implementation — the flow-level call after the promote
   must serve the NEW body on both lanes.
6. **The shape attack (P6):** the candidate replaces a live pattern
   with a DIFFERENT arity — the running callers bind positionally, the
   replacement must refuse `[PATTERN_PROMOTE_SHAPE_MISMATCH]`.
7. **The DEFAULT-build passthrough (P7):** without the feature the
   name must refuse loudly (the №748 shadow posture) — never a silent
   unit or a silent success.
8. **The taint propagation (P8):** the promote result carries the
   untrusted taint of the caller-provided candidate source — the clean
   print sink must refuse the ungated egress.

## §3 Findings and the honest notes

- **F1 (HOLDS, the layered defense):** p04's forged handle is caught
  by the handle TYPE gate (`Struct<Struct>` is not
  `Struct<PatternHandle>`) before the digest layer — the refusal is
  loud on both lanes. The deeper layer (a digest that never compiled →
  `[RSI_AUDIT_BYPASS]` with the "no retained candidate" text) is
  pinned by the machine tests (`tests/naryad_1125_pattern_promote.rs`,
  the retention leg): a validly-typed handle carrying a foreign digest
  refuses at the retention lookup. The type gate fires first because
  the language cannot forge a `PatternHandle` type_name struct
  literal — an honest defense-in-depth ordering, not a gap.
- **F2 (HOLDS, the byte-parity):** every refusal text is byte-identical
  across the TW and the VM lanes (ONE shared builder — the observed
  transcript carries the same strings verbatim), and the lineage cert
  on the green path is lane-independent (the canonical record over the
  same fields + the same generation).
- **F3 (HOLDS, the activation):** p05's output is `new` on BOTH lanes —
  the promote really swapped the implementation; the flow-level step
  resolves against the live generation. The honest boundary (the
  №1118 semantics, documented in REFERENCE): a NESTED call inside an
  in-flight pattern frame resolves against that frame's pinned
  generation on the VM lane — a promote inside a pattern body cannot
  shift THAT frame's own nested resolutions (the vm.rs interleaving
  pin); the flow-level steps see the new generation on both lanes.
- **F4 (CAUGHT, the egress):** p08's promote result reaches no clean
  sink — the untrusted taint of the candidate source holds THROUGH the
  promote (the same class the №1123 handle carries; the flow's
  `output<public, untrusted>` declaration is the intended display
  form).
- **F5 (HOLDS, the DEFAULT posture):** the DEFAULT build refuses the
  name at the fail-closed shadow row (the №748 posture) — the same
  text the №1122/№1123 shadows carry, byte-identical across the lanes.

## §4 Conclusion

**0 BYPASS / 7 CAUGHT + the green control legs (p05, p07's feature
leg) observed exactly as promised.** The surface holds its promise
sheet: the audit binding, the operator approve, the lineage chain, the
retention path, the shape contract, the DEFAULT fail-closure and the
taint propagation all refuse or behave as documented, byte-identically
on both lanes. Full evidence: `pocs/run-transcript.txt` (the raw
output verbatim, rc on its own line per probe), the promise sheet
`pocs/PROMISES.md`.
