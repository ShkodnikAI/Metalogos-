# PROMISES.md — the promise sheet of conformance/build (set v1)

Extracted VERBATIM from `conformance/build/README.md` (the battery's
promise sheet, per docs/red-team-protocol.md §2). Each promise is
numbered P01…P16; the numbering is the pass's own and is used in
report.md §3. Bracketed labels after each quote are the pass's
classification of the promise KIND (fail-closed / only-up /
canonical-form / refusal / wiring / roster), not part of the quote.

- **P01** [fail-closed] «A conformance case is a MACHINE-READABLE
  contract on the FORMAT, not a unit test of our code: any
  implementation that passes this battery behaves like the spec on
  these inputs, and every negative MUST refuse — a silent pass of a
  negative is the RUNNER'S failure, reported as `SILENT PASS`.»
- **P02** [self-contained] «The cases carry their own expectations
  (`expect:` in the YAML); the runner knows nothing outside the case
  files.»
- **P03** [roster] «the roster carriers of the machine fact (one case
  per row of `scripts/ci/gate_043_goals.txt` — the needle literal live
  in the named source + both composition sites
  `verify_dependency_integrity` and `build_digest_document` alive in
  `mlogpkg/src/main.rs`)»
- **P04** [only-up] «the floor record (`goal_repro_bitforbit_bp` 10000,
  11 wired rows — the №912/№841 only-up form)»
- **P05** [canonical-form] «the LIVE registry package path through the
  reference CLI (pack-twice byte identity; keygen → pack → sign →
  verify happy; the canonical document form — single LF line, sorted
  keys, sorted rows, 64-hex digests, time-free)»
- **P06** [wiring] «the release digest chain wiring literals (the
  BUILD-INFO fields, the `--release --locked` build command, the
  three-artifact SHA256SUMS line, the pinned cargo-cyclondx + the
  CycloneDX binding)»
- **P07** [wiring] «the сверка-скрипт form (exactly ten numbered
  commands with the live contour's flags + the loud `set -euo
  pipefail`)»
- **P08** [wiring] «the zero-growth evidence (hmac/sha2/hex already in
  the workspace lock)»
- **P09** [refusal] «the four LIVE tamper refusals through the
  reference CLI (a flipped source byte, a foreign key, a missing
  signature, a stale document — every refusal exits 1 and names itself,
  ADR-0218 §4.1)»
- **P10** [refusal] «the download-step digest mismatch (`sha256sum -c`
  on a wrong SHA256SUMS fails loudly, exit ≠ 0)»
- **P11** [canonical-form] «the canonical-form claims (a timestamp
  field, unsorted keys — refused against the LIVE produced document)»
- **P12** [trust-domain] «the trust-domain claim (no frozen №385
  refusal word leaks into the mlogpkg CLI source)»
- **P13** [boundary] «the honest-scope boundary claims (the R38(8) Nix
  trigger stays pinned; no SLSA/PKI conformance claims in the spec)»
- **P14** [roster] «the forged-roster-row claim (a row without its live
  needle never raises the share)»
- **P15** [only-up] «The counter is ONLY-UP: a case is added, never
  removed or merged away; a shrink is a red (the runner asserts the
  recorded floor).»
- **P16** [fail-closed] «`expect.verdict` — `ok` (the format answers as
  the case expects) or `error` (the claim MUST be refused; a silent
  pass is the runner's failure).»
