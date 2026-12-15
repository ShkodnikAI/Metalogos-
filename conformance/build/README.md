# conformance/build — the N2 conformance set of niche C7

**The spec under test:** [docs/spec/reproducible-build.md](../../docs/spec/reproducible-build.md)
— niche C7, format v0.1 (2026-12-12): the registry package path (the
canonical digest document + the HMAC pin, ADR-0218 §2.2) + the release
digest chain (the live release.yml contour).
**The set version:** v1 — **34 cases** (20 positive/boundary in
`cases/`, 14 negative in `negative/`) + the сверка-скрипт
[`verify_release.sh`](verify_release.sh) — the executable form of the
spec's ≤10-command verification instruction. The counter is ONLY-UP: a
case is added, never removed or merged away; a shrink is a red (the
runner asserts the recorded floor). The pass-of-record
[`docs/audits/red-team-2026-12-15/`](../../docs/audits/red-team-2026-12-15/report.md)
attacked the 32-case v1 snapshot (18 mutants: 13 CAUGHT, 5 SURVIVED,
0 BYPASS); its case-level kill-cases F3/F4 are the two negatives below.

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in the
YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`, `expect.verdict: ok`): the
  roster carriers of the machine fact (one case per row of
  `scripts/ci/gate_043_goals.txt` — the needle literal live in the
  named source + both composition sites `verify_dependency_integrity`
  and `build_digest_document` alive in `mlogpkg/src/main.rs`), the
  floor record (`goal_repro_bitforbit_bp` 10000, 11 wired rows — the
  №912/№841 only-up form), the LIVE registry package path through the
  reference CLI (pack-twice byte identity; keygen → pack → sign →
  verify happy; the canonical document form — single LF line, sorted
  keys, sorted rows, 64-hex digests, time-free), the release digest
  chain wiring literals (the BUILD-INFO fields, the
  `--release --locked` build command, the three-artifact SHA256SUMS
  line, the pinned cargo-cyclondx + the CycloneDX binding), the
  сверка-скрипт form (exactly ten numbered commands with the live
  contour's flags + the loud `set -euo pipefail`) and the
  zero-growth evidence (hmac/sha2/hex already in the workspace lock).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the four
  LIVE tamper refusals through the reference CLI (a flipped source
  byte, a foreign key, a missing signature, a stale document — every
  refusal exits 1 and names itself, ADR-0218 §4.1), the download-step
  digest mismatch (`sha256sum -c` on a wrong SHA256SUMS fails loudly,
  exit ≠ 0), the canonical-form claims (a timestamp field, unsorted
  keys — refused against the LIVE produced document), the trust-domain
  claim (no frozen №385 refusal word leaks into the mlogpkg CLI source),
  the honest-scope boundary claims (the R38(8) Nix trigger stays
  pinned; no SLSA/PKI conformance claims in the spec), the
  forged-roster-row claim (a row without its live needle never raises
  the share), the floor-shrink claim (a goal below the recorded
  10000 bp floor is refused — the F3 kill-case) and the
  carrier-count coupling claim (a count that does not match the wired
  roster is refused — the F4 kill-case).

## How to run

```bash
cargo test --test conformance_build
```

The runner reads `conformance/build/{cases,negative}/*.yaml`, drives
the reference implementation — the mlogpkg CLI (built on demand if
`target/debug/mlogpkg` is absent; the workspace-wide CI jobs have it
prebuilt), the roster registry file, the live release workflow source
and the сверка-скрипт — and fails loudly on the first divergence
class, listing every failed case. The lockfile-determinism carrier is
pinned live by `mlogpkg/tests/naryad_198_lockfile_determinism.rs`; this
battery pins the FORMAT contract seams, not the release infrastructure.

The сверка-скрипт itself runs OUTSIDE the battery (commands 1–5 need
the network, `gh` and `jq`; 6–10 re-derive the binary from the recorded
tree):

```bash
./conformance/build/verify_release.sh vX.Y.Z
```

## The case schema

```yaml
id: build-012-roster-floor
spec_norm: "docs/spec/reproducible-build.md v0.1 §The definition (REPRO_BITFORBIT := verified/all × 10000 bp; the floor is the wave-82 dispatch constant, only-up — never falls)"
op: floor
probes:
  - goal_bp: 10000
    carriers: 11
    roster: "scripts/ci/gate_043_goals.txt"
expect:
  verdict: ok
```

- `id` — `build-<NNN>-<slug>` (positive) or `build-neg-<NNN>-<slug>`
  (negative); the numbering is the case's identity inside the set.
- `spec_norm` — the cited norm of the spec under test (YAML-ONLY: the
  runner never reads it; the citation is the case's contract anchor).
- `op` — the operation the runner performs against the reference
  implementation. The closed vocabulary: `carrier`, `floor`,
  `mlogpkg_op`, `wiring_literal`, `verify_script`, `lock_zero_growth`
  — and the negative claim forms `mlogpkg_refusal`,
  `sha256sum_mismatch`, `doc_claim`, `source_scan_claim`,
  `boundary_present`, `absence_claim`, `forged_row_claim`.
- `probes` — the per-case data (carrier needles, roster counts, verb
  forms, wiring literals, refusal scenarios, claim tokens).
- `expect.verdict` — `ok` (the format answers as the case expects) or
  `error` (the claim MUST be refused; a silent pass is the runner's
  failure).

## Honest boundary

The set tests the FORMAT (the spec v0.1), not the quality of the
reference implementation: a battery pass means «behaves like the spec on
these inputs», nothing stronger. The LIVE mlogpkg cases drive the REAL
filesystem fixtures (the pkg_integration form, №475) through the debug
binary — the same seam the №910/№911 kernel tests use; the release
contour itself is pinned by its WIRING LITERALS (quoted, checked, never
declared — the №912 form), not executed (the publication act is the
owner's; the runners and the signing infrastructure are outside the
spec's honest limits). The bit-for-bit TOOLCHAIN lane (Nix) is behind
the R38(8) trigger — nothing in this battery opens it. The
constant-time MAC recomputation (ADR-0218 §2.2) is enforced at the ADR
level by construction/review and is OUTSIDE the YAML battery's
observable surface — a timing side-channel is not expressible in the
case schema (the red-team pass F2, the named boundary; the binary-level
timing probe belongs to the release-candidate pass). «Verified by a
third party» is the N4 metric, not this set. The external-implementation
conformance run is the year-scale N2 metric (≥1 external
implementation), not part of this naryad; the machine line in
metrics.md is a separate owner decision — gen_metrics is untouched.
