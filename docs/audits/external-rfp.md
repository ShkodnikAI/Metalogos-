# External audit — the RFP brief (naryad №1101; the v0.2 raise №1171 —
the evidence package + the fresh fact snapshot)

**Status: the prepared artifact of ADR-0221 §2.3a п.4 (Accepted, the owner's verbatim 2026-12-11, №1075) — the N4 protocol of the strategy plan.**
This brief is WHAT the owner forwards when the audit window opens; opening the
window, choosing the procurement model (the targeted collection vs the direct
contract), selecting the contractor, and every commercial term (the budget line
R38(3), the prices, the dates, the contractor names) are the OWNER's
institutional side and stay OUTSIDE the repository (ADR-0201 §3.2). This
document carries none of them — by construction, not by omission.

## 1. Why the audit exists

The 1.0 gate (ADR-0221 §2.3a) requires an audit-evidence artifact AND an
external break attempt — in the responsibility niches «checked by an independent
party» is the only argument that buys; self-declaration does not work (the N4
protocol verbatim). The internal evidence base is real but internal: the red-team
series `docs/audits/red-team-*`, the taint-saturation machine (ADR-0217), the
standing leak suite (the BLOCKING gate), the both-backend differential agreement
(№904). The audit's job is to convert that base into an INDEPENDENT verdict —
and to try to break the property from outside the team's assumptions.

## 2. The scope — what the audit covers

1. **The C9 non-permeability core.** The formal property and its implementation:
   the label lattice (the two axes), the three taint lanes and their joins
   (`secret` / `sql` / `html`), the sink classification SSOT and the clearance
   gates, the action-bridge both-axes rule (№391), the runtime backstop twins,
   the counter-example methodology (the saturation ratchet; ADR-0217). The
   claimed vocabulary: `docs/spec/non-permeability.md` (v0.2 — the evidence
   package is part of the claimed form since the №1168 raise) — the audit
   verifies the implementation against the spec, not the prose against itself.
2. **The C2/C8 contours — grants and the forensic ledger.** The capability-token
   algebra (the attenuation-only subgrant, the cascading revocation, the single
   consumption point, the ledger binding; ADR-0203) and the hash-chained
   decision trace with the replay contract (REPLAY_MATCH; ADR-0210). The audit
   answers: can a grant escalate, be replayed after revocation, or be consumed
   twice; can a ledger entry be forged or spliced undetected.
3. **The release train and CI.** The release provenance chain (SHA256SUMS over
   the fresh downloads, the CycloneDX SBOM, the SLSA build-provenance
   attestations bound to the binary digest, BUILD-INFO — the form fixed by the
   kamerton cycle, `docs/audits/kamerton-report-v0.29.0.md`), the
   REPRO_BITFORBIT chain (№912), and the BLOCKING gate set the CI actually
   enforces. The audit verifies the provenance claims end to end: download →
   verify → reproduce.
4. **The machine facts.** `docs/metrics.md` is the generated single place of the
   repository's machine numbers, recomputed independently by
   `tests/readme_consistency.rs`. The audit receives it as the CLAIMED-FACTS
   surface: every generator-vs-claim pairing is a testable assertion, and the
   honest-maturity split is part of the claim set — as of main `2002c2d2`
   (2026-12-31): `TERMINAL_STOP` structural 13/13, **behavioural 1/13**,
   user-surface 9/13 (№959; the №1143 raise 8 → 9, волна W-C). The audit sees
   this split; the aggregate alone is not the maturity
   claim.
5. **The evidence package** (№1168/№1169 — the v0.2 addition to the scope).
   The auditee hands the auditor ONE deterministic, digest-pinned artifact —
   the audit-evidence package built by `mlog audit evidence build` over the
   live tree: the snapshot anchor + the machine facts quoted VERBATIM from
   their own SSOTs + the evidence index (the paths: the specs, the conformance
   sets with their floors, the red-team series, the wave-81 report, this brief
   and the break-attempt form) + the repro commands + the SHA-256 digest pin
   over parts 1–4 (ADR-0247 §2.1). The auditor rechecks the pin VERBATIM with
   `mlog audit evidence verify` before relying on anything the package quotes
   — the pin is checked, not assumed (the №1164 F2 posture); a tampered,
   cut, duplicated or reordered package refuses loudly (the consumer enforces
   the canonical form byte-strictly — the №1170 battery + the red-team round
   pins the refusals: `conformance/audit-evidence/`, 27 cases). The package's
   repro commands are the SAME commands the CI drill №1172 runs green on the
   live tree (the double build over the same inputs is byte-identical — the
   determinism contract ADR-0247 §2.2), so the auditor's rebuild is a diff
   against a machine-pinned expectation, not against prose.

**Explicit non-goals** (out of scope, declared): the ML layer's model quality,
the LLM provider backends' behavior, performance benchmarks, the legacy profile
`profile legacy { egress: permissive_with_audit }` — a DECLARED exclusion whose
property claim does not cover it (the spec's honest limits); the audit may
verify only that the exclusion is loud (the advisory gate records every hit as
an audit event, the burn-down measured by the event count).

## 3. The acceptance criteria for the audit report

1. **Every finding is a program or a command**, reproducible against a pinned
   release (the tag + the sha256 of the verified asset) — real runs, never
   recollection (the kamerton discipline). A finding without a reproduction is
   a hypothesis, not a finding.
2. **Verdicts per finding**: the affected versions, the severity, and — for the
   non-permeability findings — the bypass class from the C9 taxonomy
   (`docs/spec/non-permeability.md` §«The bypass taxonomy»; the same vocabulary
   the public break-attempt form uses, `docs/audits/break-attempt-form.md`).
3. **The corrections clause.** The auditee may publish corrections to the
   auditor's matrix — verbatim, attributed, never silent (the t92 precedent of
   the kamerton cycle: two matrix cells were corrected publicly, and the
   corrections are part of the audit record). A correction never changes a
   verified verdict, only an attribution or a form.
4. **The honest coverage statement.** The report names what was NOT covered —
   the surfaces not reached, the tools not run, the claims taken from the
   machine facts without re-derivation.
5. **No confidential sweep.** The report contains no keys, no tokens, no
   non-public deployment data; the audit runs against the public releases and
   the public repository state.

## 4. Independence — the conflict-of-interest rules

- No financial or employment ties to the repository owner during the window and
  the three months prior; any prior contribution to the audited code is
  disclosed before the contract.
- The deliverable may not be a re-pack of the internal corpora: the internal
  red-team material is the auditee's evidence base, not the audit. The auditor
  is free to USE the public artifacts (the specs, the leak corpus, the
  reproducibility chain) as the starting vocabulary — the findings must be the
  auditor's own.
- The report is published in full, or not at all — no partial independent
  endorsement of a private report.

## 5. The public report format

1. The summary verdict (one page): what was audited at which commit/digest, the
   findings count by severity, the explicit statement of what the verdict does
   NOT mean (not a correctness proof — the honest-limits clause of the C9 spec
   applies verbatim).
2. The findings table: id, class (the C9 taxonomy where applicable), the minimal
   repro, the affected releases, the correcting release when it lands.
3. The provenance section: the audit build's inputs (the release assets, their
   digests, the BUILD-INFO), so the audit itself is reproducible.
4. The corrections section (the auditee's verbatim responses, if any).
5. Publication: the owner's channel; the repository receives the artifact
   reference (an entry in `docs/audits/` + the CHANGELOG row + the llms.txt
   line), never the commercial terms.

## 6. What this brief deliberately does not contain

The contractor names, the prices, the budget, the window dates, the procurement
model, the bounty amounts — all of it is ADR-0201 §3.2 (outside the repo). The
bounty page itself is the owner's N3 publication trigger; this brief and the
break-attempt form are the artifacts it will link.

## 7. Honest limits

- This brief PREPARES; it does not open, select, or spend. The owner's trigger
  (the verbatim word, recorded per §13.14 п.6) is the only activation.
- The maturity split quoted above is the machine fact of main `2002c2d2`
  (2026-12-31, the №1171 re-snapshot of the №1101 `c7aca25` frame — the
  user-surface leg moved 8 → 9 with №1143); the auditor brief expects it to
  move further — the brief is parameter-free on purpose, no dates are baked in.
- The internal №907 report remains the machine-verifiable internal artifact;
  this brief does not replace or supersede it.
