# conformance/audit-evidence — the N2 battery of the package format

**The spec under test:** [docs/spec/non-permeability.md](../../docs/spec/non-permeability.md)
v0.2 §The audit-evidence package — the deterministic, digest-pinned
evidence artifact of niche C9 ([ADR-0247](../../docs/adr/0247-audit-evidence-package.md):
the five parts in the fixed canonical order, the SHA-256 digest pin
(the №868 form), the determinism contract (§2.2), the fail-closed
refusals (§2.3)).
**The set version:** v2 — **27 cases** (10 positive/boundary in
`cases/`, 17 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor). v1 was the first battery (20 cases, №1170); v2 is the red-team round — the independent adversary pass
docs/audits/red-team-2026-12-31-n1170/ found the envelope bypasses
(the smuggled bytes outside the pinned parts) and the executor
answered with the strict-form / self-recheck / LF-discipline
refusals, pinned here as the seven new negatives.

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML — the verdict, the needle forms, the counts); the runner
knows nothing outside the case files: the fixture SSOT bytes, the
index paths, the tamper needles and the expected refusal words ride
the probes.

- **Positive/boundary** (`cases/*.yaml`, `expect.verdict: ok`): the
  build over the fixture package (the five parts assembled, the five
  machine facts quoted VERBATIM from their own SSOTs, the 64-hex
  digest pin, the honest `signature: unsigned` marking and the keyed
  `signature: ed25519` marking — the marking is NOT part of the pin),
  the verbatim-quote discipline (the fact rows ride the artifact
  byte-for-byte — no recomputation), the №1164 F2 consumer recheck
  (verify recomputes the pin over the QUOTED parts and matches the
  build pin, the counts agree), the byte-identity double build over
  the same inputs (the unsigned AND the keyed one — the ed25519
  signature is deterministic by construction, the pin is
  marking-free), the companion bundle subject pinning (the bundle's
  subject IS the package digest pin, its own kind word, the 64-hex
  bundle digest) and the bundle double identity.
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  tampered fact byte inside the quoted part (the DIGEST PIN diverges),
  the cut fact row and the section-scoped cut index entry (the pin
  diverges — the red-team F2 form), the whole-section cut (the
  refusal names the missing section), the emptied section (the
  delimiters stay, the content is gone — the loud EMPTY refusal), the
  broken snapshot anchor on BOTH sides (the non-hex form refuses at
  the re-verify; the unresolvable anchor refuses AT THE BUILD, before
  the assembly), the DUPLICATE section (a duplicated part marker is an
  altered package — the consumer refuses loudly), the machine fact
  missing from its SSOT (the refusal names the fact and the frozen
  SINK_CLEARANCE class), the unknown flag of the producer (the REAL
  `mlog` CLI refuses it at parse time, exit 2 — the producer surface
  itself, not a library shim); and the №1170 RED-TEAM ROUND negatives
  (docs/audits/red-team-2026-12-31-n1170/): the CRLF SSOT (the
  verbatim quote is an LF discipline — the build refuses), the
  section-marker row smuggled through a QUOTED fact (the build runs
  its OWN recheck and refuses), the reordered sections, the junk in
  the gaps, the duplicated header field, the unknown marking word, the
  trailing bytes — the CANONICAL FORM is enforced byte-strictly by the
  consumer, any extra, missing, reordered or smuggled bytes refuse.

## How to run

```bash
cargo test --test conformance_audit-evidence
```

The runner reads `conformance/audit-evidence/{cases,negative}/*.yaml`,
drives the reference implementation — the producer kernel
(`src/audit_evidence.rs`: `build_package`, `verify_package`,
`evidence_bundle` — the ONE assembly routine of №1169) and, for the
`producer_unknown_flag` op, the REAL `mlog` CLI binary (the on-demand
build seam of the C12 registry battery) — and fails loudly on the
first divergence class, listing every failed case. The kernel tests
inside `src/audit_evidence.rs` pin the same refusals at construction
time; this battery pins the FORMAT contract seams over the case DATA,
not the runtime.

## The case schema

```yaml
id: audit-004-consumer-recheck-pin
spec_norm: "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the fail-closed refusals (ADR-0247 §2.3 …)"
op: consumer_recheck
probes:
  - commit_sha: "0123456789abcdef0123456789abcdef01234567"
    version: "0.43.1"
    grammar_rev: "1"
    metrics_lines: ["| TAINT_GENERATOR_SPACE (…) | 442147839441466715799120 |", …]
    property_line: "**The set version:** v1 — **137 cases** …"
    index_paths: ["docs/spec/non-permeability.md", …]
    signed: false
expect:
  verdict: ok
  digest_matches_build: true
  counts_match_build: true
```

- `id` — `audit-<NNN>-<slug>` (positive) or `audit-neg-<NNN>-<slug>`
  (negative); the numbering is the case's identity inside the set.
- `spec_norm` — the cited norm of the spec under test (YAML-ONLY: the
  runner never reads it; the citation is the case's contract anchor).
- `op` — the operation the runner performs against the reference
  implementation. The closed vocabulary: `build_fixture`,
  `consumer_recheck`, `double_build_identity`, `bundle_subject_pin`,
  `bundle_double_identity`, `static_fact` — and the negative claim
  forms `verify_tamper` (the scenarios `fact_flip`, `fact_row_cut`,
  `index_entry_cut`), `verify_section_fault` (`section_cut`,
  `emptied_section`), `verify_anchor_fault` (`anchor_form_at_verify`,
  `anchor_unresolvable_at_build`), `verify_duplicate_section`,
  `build_missing_fact`, `producer_unknown_flag` — and the №1170
  red-team round forms `build_fault` (`crlf_ssot`, `marker_in_fact`),
  `verify_structural_fault` (`reorder`, `junk_gap`, `dup_commit_sha`,
  `sig_word`, `trailing_ws`).
- `probes` — the per-case data: the fixture (the SSOT bytes + the
  index paths + the anchor fields + the `signed` marking), the tamper
  needles, the scenarios, the expected refusal needles. The fs probe
  accepts exactly the listed index paths — the kernel stays pure.
- `expect.verdict` — `ok` (the format answers as the case expects) or
  `error` (the claim MUST be refused; a silent pass is the runner's
  failure). The negative cases carry `err_contains` (every needle
  must ride the refusal) and, for the CLI op, `exit_code`.

## Honest boundary (recorded, not silenced)

The battery checks the FORMAT and the producer, **NOT the content
correctness of the facts** — the package quotes its SSOTs verbatim,
and whether «TAINT_GENERATOR_SPACE = 442147839441466715799120» is TRUE
is the burden of the generators + the CI gates gate_033–046 (the
№735-discipline: the fact rides with its checker). The battery does
not re-run the metrics machine, does not verify the quoted numbers
against the world, and does not assert any verdict about the language
(the package is evidence material, not a verdict — ADR-0247 §5
verbatim). The DUPLICATE-section refusal and the strict-form /
self-recheck / LF-discipline round are the №1170 ADDITIVE hardenings
(the previously-accepted malformed forms now refuse; no existing
refusal changed, no floor moved — the №385 vocabulary stays frozen,
the class word rides SINK_CLEARANCE). The independent red-team pass
(docs/audits/red-team-2026-12-31-n1170/) rides the SAME posture: the
executor's answers are code or named boundaries, never rewordings.
The audit window/procurement is the R38(3) owner act outside the repo
(ADR-0201 §3.2): the battery prepares the evidence seams, spends no
budget. The external-implementation conformance run is the year-scale
N2 metric, not part of this naryad; the machine line in metrics.md is
a separate owner decision — gen_metrics is untouched.
