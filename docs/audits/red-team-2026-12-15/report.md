# Red-Team Pass — the machine-readable conformance battery `conformance/build/`

**Date of the pass:** 2026-12-15
**Artifact of record:** this report; the executor of the fix may not edit it (protocol §2).

## Header block

- **Target:** the machine-readable conformance battery
  `conformance/build/` — the N2 conformance set of niche C7, set
  version **v1** (32 cases: 20 positive/boundary in `cases/`, 12
  negative in `negative/`) — over
  `docs/spec/reproducible-build.md` **v0.1** (2026-12-12).
- **Adversary:** an independent session that did not write the
  battery, holds no merge rights, and worked black-box. The ONLY
  inputs were the spec's normative text, the battery README
  (`conformance/build/README.md`), and the 32 YAML case files. The
  runner (`tests/conformance_build.rs`), the kernel (`mlogpkg/**`,
  `src/**`), `scripts/**`, `.github/**`, `CHANGELOG.md`, `llms.txt`,
  `docs/audits/**` and the authoring branch's git history were NOT
  opened, per `docs/red-team-protocol.md` §2. The attack was
  data-level: against the case files and the README's promise text.
- **Protocol:** `docs/red-team-protocol.md` §1–§4. This pass attaches
  to the `[security]`-class change as its pass-of-record for the
  battery; the report is the artifact of record and is not edited by
  the executor.
- **Pass form:** the mutant-resistance precedent — a battery earns
  trust only if every non-conforming implementation fails at least one
  case. 18 distinct wrong oracles (mutants) were constructed, each
  violating ONE normative claim of the spec or ONE promise of the
  README, and each was run mechanically against all 32 cases.

**The evaluation model (stated explicitly):** a candidate system is
observed only through a decision function `D(case) → ok | error` — what
the battery observes when a case runs against the candidate. The
conforming oracle `D_ref` was written from the SPEC's semantics (the
op-class vocabulary), never from the `expect:` fields, and reproduces
all 32 recorded expects — the model-sanity assert in the driver
(`32/32`). A mutant is `D_ref` perturbed to violate one claim; it is
**CAUGHT** iff at least one case's expected outcome differs under the
mutant, otherwise **SURVIVED**. All verdicts below are computed by
`pocs/mutants_driver.py` (transcript: `pocs/run-transcript.txt`); none
were eyeballed.

## §1 Executive summary

| Verdict | Count |
|---|---|
| Mutants run | 18 |
| **CAUGHT** | **13 of 18** |
| **SURVIVED** | **5** (m03, m08, m11, m12, m18) |
| **BYPASS** | **0 of 18** — no promise text is broken by observed behavior |
| Findings (case-set / promise-text gaps) | **7** (F1–F7) |

The 12 negative cases all fire: every mutant that flips a refusal
decision is killed by exactly the negative case that carries that
refusal, and the degenerate negative-deaf mutant (m13) is killed by all
12. The battery's fail-closed core (the four LIVE tamper refusals, the
download-step mismatch, the canonical-form claims, the trust-domain and
honest-scope claims, the forged-row claim) holds under attack.

The 5 survivors are NOT bypasses: in every case the mutant's verdicts
coincide with a conforming implementation on all 32 recorded inputs
because the case set carries no input that exercises the violated
dimension. Each survivor is a FINDING — a promise with no case behind
it — with a minimal additive fix proposed in §5 (the counter is
only-up, so every fix is an added case or a named boundary).

## §2 The mutant table

| id | Mutant | Violated claim (spec § / README promise) | Verdict | Killing case(s) |
|---|---|---|---|---|
| m01 | timestamp-tolerant canonical document | spec §Vocabulary — the canonical digest document is «LF, no timestamps» (P05, P11) | CAUGHT | build-neg-006-timestamp-claim-refused |
| m02 | unsorted-keys-tolerant canonical document | spec §Vocabulary — «sorted-key JSON» (P05, P11) | CAUGHT | build-neg-007-unsorted-keys-claim-refused |
| m03 | unsorted-rows-tolerant canonical document | README P05 — canonical document form «sorted rows» | **SURVIVED** | — (finding F1) |
| m04 | stale-document accepted by verify | spec §refusal set — verify REFUSES byte-for-byte, ADR-0218 §2.2 (P09) | CAUGHT | build-neg-004-stale-document-refused |
| m05 | tampered source verified OK | spec §refusal set — re-derive, compare byte-for-byte, refuse divergence (P09) | CAUGHT | build-neg-001-source-tamper-refused |
| m06 | foreign verification key accepted | spec §refusal set — MAC comparison failure → refusal, ADR-0218 §2.2 (P09) | CAUGHT | build-neg-002-foreign-key-refused |
| m07 | missing signature treated as valid | README P09 — a missing signature is refused, exits 1, names itself | CAUGHT | build-neg-003-missing-signature-refused |
| m08 | non-constant-time MAC comparison (early-exit compare) | spec §registry package path — «recomputes the MAC in constant time», ADR-0218 §2.2 | **SURVIVED** | — (finding F2; no verdict-level kill exists in the schema) |
| m09 | `sha256sum -c` mismatch not loud (exit 0) | spec §refusal set — digest mismatch FAILS, exit ≠ 0, never ignored (P10) | CAUGHT | build-neg-005-sha256sum-mismatch-loud |
| m10 | forged roster row raises the share | spec §The definition — the count is CHECKED, not declared (P14) | CAUGHT | build-neg-012-forged-row-claim-refused |
| m11 | floor shrink accepted (`goal_bp` < 10000) | spec §The definition — the floor is 10000 bp, only-up, never falls (P04) | **SURVIVED** | — (finding F3) |
| m12 | carrier count decoupled from the floor (any `carriers` passes at `goal_bp` 10000) | spec §The definition — numerator and denominator move together (P04) | **SURVIVED** | — (finding F4) |
| m13 | negative-deaf oracle (silent pass of every negative) | README P01/P16 — every negative MUST refuse; a silent pass is the runner's failure | CAUGHT | all 12 negatives: build-neg-001 … build-neg-012 |
| m14 | frozen №385 vocabulary leak tolerated | spec §registry package path — the №385 vocabulary does not grow; №475 trust domain (P12) | CAUGHT | build-neg-008-language-code-claim-refused |
| m15 | Nix-lane R38(8) trigger pin erased | spec §Honest limits — the toolchain lane stays behind the trigger (P13) | CAUGHT | build-neg-009-nix-lane-claim-refused |
| m16 | SLSA conformance-claim wording tolerated | spec §Honest limits — no conformance claims to external standards (P13) | CAUGHT | build-neg-010-slsa-conformance-claim-refused |
| m17 | PKI/WoT trust-anchor claim tolerated | spec §Honest limits — PKI / Web-of-Trust is out of phase (P13) | CAUGHT | build-neg-011-pki-claim-refused |
| m18 | pack-twice divergence not enforced (pack never compares the two documents) | spec §refusal set row 1 — pack-twice identity diverges → pack REFUSES, ADR-0218 §2.1 (P05) | **SURVIVED** | — (finding F5) |

Measured census (from the driver, `pocs/run-transcript.txt`):
op census — carrier 11, floor 1, mlogpkg_op 3, wiring_literal 3,
verify_script 1, lock_zero_growth 1, mlogpkg_refusal 4,
sha256sum_mismatch 1, doc_claim 2, source_scan_claim 1,
boundary_present 1, absence_claim 2, forged_row_claim 1 (20 positive +
12 negative = 32). Live verb census — pack_twice 1, sign_verify_happy
1, canonical_form 1. doc-claim census — timestamp_field_present 1,
keys_unsorted 1. Refusal-scenario census — source_tamper 1,
foreign_key 1, missing_sig 1, stale_doc 1.

## §3 The promise-text coverage probes

The README's promise sheet (16 promises, extracted verbatim with the
pass's numbering in `pocs/PROMISES.md`) mapped against the cases that
actually pin it:

| Promise | Pinned by | Pin quality |
|---|---|---|
| P01 fail-closed («every negative MUST refuse»; SILENT PASS) | the 12 negatives' `expect.verdict: error` | data-level pinned; the SILENT-PASS reporting half is runner semantics, trusted from the README text (the runner was not opened) |
| P02 self-contained cases | the case schema itself (`expect:` in YAML) | pinned by construction |
| P03 one case per roster row + the two composition sites alive in `mlogpkg/src/main.rs` | build-001…011 (needles in the named test/workflow sources) | **PARTIAL — the composition-site half is UNPINNED** (finding F6): no case probes `verify_dependency_integrity` / `build_digest_document` in `mlogpkg/src/main.rs`; neg-008 scans that file but for the №385 tokens, a different claim |
| P04 floor record 10000 bp / 11 rows, only-up | build-012 (positive record) | **PARTIAL — the shrink side is UNPINNED** (findings F3, F4): no negative case feeds `goal_bp < 10000` or a mismatched carrier count |
| P05 canonical document form: single LF line, sorted keys, sorted rows, 64-hex digests, time-free | build-013, build-014, build-015 (live, positive); neg-006 (time-free), neg-007 (sorted keys) | **PARTIAL — negatively unpinned: single-LF-line, sorted rows, 64-hex digests** (findings F1, F7); positively exercised only through build-015's live `canonical_form` verb |
| P05a pack-twice byte identity (refusal branch) | build-001 (carrier needle), build-013 (live happy path) | **PARTIAL — the divergence REFUSAL is UNPINNED** (finding F5): the refusal scenarios census carries no `pack_twice_divergent` |
| P06 release wiring literals (BUILD-INFO fields, `--release --locked`, three-artifact SHA256SUMS, pinned cargo-cyclonedx + CycloneDX binding) | build-016 (8 literals), build-017 (three-artifact line), build-018 (pinned version 0.5.9 + binding + copy) | pinned (each literal enumerated in probe data) |
| P07 сверка-скрипт form (exactly 10 commands, live flags, `set -euo pipefail`) | build-019 (`command_count: 10` + 8 contains literals incl. `set -euo pipefail`) | pinned (data-level) |
| P08 zero-growth evidence (hmac/sha2/hex in the workspace lock) | build-020 | **PARTIAL — presence-only**: the probes pin that the three packages EXIST in `Cargo.lock`; the «the supply-chain surface does not move» half (absence of new deps) is not expressible from the probe data — honest note, not a numbered finding |
| P09 the four LIVE tamper refusals (exit 1, names itself) | neg-001…004 with `expect_stderr_contains` literals («does not match the tree» ×2, «signature mismatch», «no signature») | pinned (both verdict and self-naming half) |
| P10 download-step digest mismatch loud | neg-005 | pinned |
| P11 canonical-form claims (timestamp, unsorted keys) | neg-006, neg-007 | pinned |
| P12 trust-domain (no №385 leak into the CLI source) | neg-008 (14 tokens enumerated) | pinned |
| P13 honest-scope boundaries (Nix trigger pinned; no SLSA/PKI claims) | neg-009 (trigger literal), neg-010 + neg-011 (forbidden-word lists) | pinned |
| P14 forged-roster-row claim | neg-012 | pinned (verdict half; the row-level mechanics live behind the op) |
| P15 only-up counter (a case is added, never removed; 32-case floor) | the README text itself | NOT case-pinnable by design — enforced by the runner per the README («the runner asserts the recorded floor»); the runner was not opened, so this enforcement is TRUSTED, not verified. Honest note, not a finding |
| P16 `expect.verdict` discipline | the 32 `expect:` fields | pinned by construction |

**Unpinned promises (findings from the text probe):** the
composition-site half of P03 (F6); the negative side of the floor
record P04 (F3, F4); three of five canonical-form dimensions of P05
(F1, F7); the pack-twice divergence refusal of P05a (F5). No promise
TEXT was broken by observed behavior — hence 0 bypasses.

## §4 Full evidence for every SURVIVED mutant and every finding

The oracle logic below is the actual code executed by
`pocs/mutants_driver.py` (the driver's transcript is
`pocs/run-transcript.txt`); the measured case data is the 32-case load
reproduced in §2's census.

### m03 — unsorted-rows-tolerant canonical document (F1)

Oracle logic: the `doc_claim` decision refuses `keys_unsorted` but
answers `ok` for a `rows_unsorted` claim (the row order of the
document's file list is not checked).

Measured result: 0 of 32 cases differ. The doc-claim census carries
exactly two claims — `timestamp_field_present` (neg-006) and
`keys_unsorted` (neg-007). No case in `cases/` or `negative/` contains
any row-order probe; build-015 exercises the live canonical form only
positively (`verb: canonical_form`, `expect: ok`), so the mutant's
laxer check is invisible. The README promise «sorted rows» (P05,
verbatim in PROMISES.md) has no case behind it.

### m08 — non-constant-time MAC comparison (F2)

Oracle logic: the MAC comparison early-exits on the first differing
byte; every verdict-level decision is unchanged (the mutant refuses
exactly where the spec refuses).

Measured result: 0 of 32 cases differ — necessarily, because a timing
side-channel is not expressible in the case schema: no probe field, op
name or expectation in the 32 files carries a timing channel. This is
an honest structural limit of a YAML battery, not an authoring
omission of the same kind as F1/F3/F4/F5; per protocol §4 the minimal
answer is a NAMED BOUNDARY, not a case (see §5).

### m11 — floor shrink accepted (F3)

Oracle logic: the `floor` decision accepts any positive `goal_bp`
(the 10000 bp constant is not enforced).

Measured result: 0 of 32 cases differ. The floor op appears exactly
once (build-012, `goal_bp: 10000`, `carriers: 11`, `expect: ok`); the
mutant answers `ok` there, matching the expect. No negative case feeds
a shrunk floor. The driver verified the proposal of §5 kills the
mutant: a synthetic floor case with `goal_bp: 9500` expecting `error`
produces `ok` under the mutant — a mismatch.

### m12 — carrier count decoupled from the floor (F4)

Oracle logic: the `floor` decision checks only `goal_bp == 10000` and
ignores the carrier count entirely.

Measured result: 0 of 32 cases differ — same single-case coverage as
m11: build-012 records `carriers: 11` but no case ever feeds a
mismatched count. The spec's «a future widening of the roster can only
raise the numerator together with the denominator» is unpinned. The
driver verified the §5 proposal: a synthetic floor case with
`goal_bp: 10000, carriers: 12` expecting `error` produces `ok` under
the mutant — killed.

### m18 — pack-twice divergence not enforced (F5)

Oracle logic: the pack never compares the two produced digest
documents; given the refusal scenario `pack_twice_divergent` the
mutant answers `ok` (no refusal). Every other refusal decision is
unchanged.

Measured result: 0 of 32 cases differ. The refusal-scenario census
carries exactly four scenarios — `source_tamper`, `foreign_key`,
`missing_sig`, `stale_doc` — matching README P09's «the four LIVE
tamper refusals» verbatim. Spec §refusal set row 1 («the pack-twice
byte identity diverges → the pack REFUSES», ADR-0218 §2.1) has its
HAPPY path pinned (build-001 carrier needle
`fn test_n910_pack_twice_byte_identical`; build-013 live
`verb: pack_twice`) but its REFUSAL branch pinned by nothing. The
driver verified the §5 proposal: a synthetic
`mlogpkg_refusal` / `pack_twice_divergent` case expecting `error`
produces `ok` under the mutant — killed.

### F6 — the composition-site half of P03 is unpinned (promise probe)

Measured from the case data: the README promises that the carrier rows
include «both composition sites `verify_dependency_integrity` and
`build_digest_document` alive in `mlogpkg/src/main.rs`». Across all 32
files, the only probe referencing `mlogpkg/src/main.rs` is neg-008,
whose token list is the 14 frozen №385 refusal words — a different
claim. No probe anywhere carries the two composition-site identifiers.
An implementation that lost both composition sites (every carrier
needle in the test files still present) passes all 32 recorded cases.

### F7 — two canonical-form dimensions unpinned (promise probe)

Measured from the case data: README P05 enumerates five canonical-form
dimensions — single LF line, sorted keys, sorted rows, 64-hex digests,
time-free. The negative doc-claim census carries exactly two claims
(`timestamp_field_present`, `keys_unsorted` → time-free and sorted
keys are refused-verified). «Single LF line» and «64-hex digests» have
no negative case (and no enumerated probe); they are covered, if at
all, only inside build-015's opaque live `canonical_form` verb.

## §5 Findings and the minimal fix for each

All fixes are ADDITIVE (the counter is only-up — P15 permits added
cases; nothing is removed or merged away). The proposed kill-cases for
m03/m11/m12/m18 were mechanically verified against the mutants (see
the driver's final section: each proposal KILLS its mutant).

- **F1** (m03, «sorted rows» unpinned): add negative case
  `build-neg-013-rows-unsorted-claim-refused` — `op: doc_claim`,
  probe `claim: rows_unsorted`, `expect.verdict: error`. Verified to
  kill m03.
- **F2** (m08, constant-time MAC unpinned — no verdict-level kill is
  expressible in the case schema): a named boundary, not a case — one
  line in the README's «Honest boundary» section stating that the
  constant-time MAC recomputation (ADR-0218 §2.2) is enforced by
  construction/review at the ADR level and is outside the YAML
  battery's observable surface. (A binary-level timing probe against
  the release candidate belongs to the open binary-level pass, §6.)
- **F3** (m11, floor shrink unpinned): add negative case
  `build-neg-014-floor-shrink-refused` — `op: floor`, probe
  `goal_bp: 9500, carriers: 11`, `expect.verdict: error`. Verified to
  kill m11.
- **F4** (m12, numerator/denominator coupling unpinned): add negative
  case `build-neg-015-carrier-count-mismatch-refused` — `op: floor`,
  probe `goal_bp: 10000, carriers: 12`, `expect.verdict: error`.
  Verified to kill m12.
- **F5** (m18, pack-twice divergence refusal unpinned): add negative
  case `build-neg-016-pack-twice-divergence-refused` —
  `op: mlogpkg_refusal`, probe
  `scenario: pack_twice_divergent` with a self-naming
  `expect_stderr_contains` marker, `expect.verdict: error`. Verified to
  kill m18.
- **F6** (composition sites unpinned): add one positive case —
  `op: wiring_literal` (or `carrier`), two probes
  `file: mlogpkg/src/main.rs` with `contains:
  verify_dependency_integrity` and `contains: build_digest_document`,
  `expect.verdict: ok`.
- **F7** (single-LF-line and 64-hex digest form unpinned): add one
  negative case with two `doc_claim` probes —
  `claim: line_form_not_single_lf` and `claim: digest_not_64hex`,
  `expect.verdict: error` — mirroring the neg-006/neg-007 form.

Per protocol §4: these are findings, not bypasses — each is answered
by a case or by a named boundary in the PR that receives this report;
no pin flips.

## §6 The honest execution limitation

This pass is a DATA-LEVEL pass: the adversary's inputs were the spec's
normative text, the battery README and the 32 YAML case files, and the
attack surface was the case set and the promise text. The reference
implementation was NOT executed (the runner, `mlogpkg/**` and the
build artifacts were not opened, per the independence contract), so
the conforming oracle `D_ref` is a spec-derived model validated only by
reproducing the 32 recorded expects — the reference world is assumed
green. Two consequences remain open:

1. **The binary-level pass.** Per protocol §1, every release candidate
   gets a full pass against the CANDIDATE BINARY (`mlog check` /
   `mlog run`, the mlogpkg CLI verbs driven live). That pass — which
   would also carry the F2 timing probe and the F5 live
   pack-twice-divergence probe against the real CLI — is NOT
   substituted by this report and remains open.
2. **The runner's enforcement half.** Promises whose enforcement lives
   in runner semantics rather than case data (the SILENT-PASS
   reporting of P01, the only-up floor assertion of P15, the
   execution of the per-probe `contains` checks of P06/P07) are
   TRUSTED from the README's text, not verified: the runner source was
   on the forbidden list. A future maintainer-side review of the
   runner closes that residual; it is not an adversary task.

No probe was INCONCLUSIVE: every input the driver needed was
readable, and every mutant verdict was computed mechanically.

Environment note (recorded for honesty, not a finding): the working
tree already carried a pre-existing modification to
`tests/conformance_build.rs` (mtime 14:43, predating this session's
first read at ~14:58). The file was never opened by the adversary; the
pass's only writes are the files under
`docs/audits/red-team-2026-12-15/`.
