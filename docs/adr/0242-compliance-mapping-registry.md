# ADR-0242: the compliance mapping registry — the audit check classes mapped to the external norms, fail-closed

**Status:** accepted (naryad №1141, волна W-C, issue #2405 — the owner's acceptance word of 2026-12-29, verbatim: «Делай всё, моё решение есть. Делай» — recorded in the acceptance comment on issue #2405; the flip leg carries the word reference, the №926 ADR-status-pass form)
**Date:** 2026-12-23
**Naryad:** №1141 (issue #2405, the dispatch gh#2411 — the owner's verbatim word of 2026-12-23 recorded in the dispatch issue)
**Depends on:** ADR-0206 (the compliance evidence compiler — the honest-limits §5 carried verbatim below), docs/spec/compliance-evidence.md v0.1 (§"The rule-mapping registry — claims onto the external norms" and §"UNMAPPED_RULE — the fail-closed mapping verdict"), ADR-0163 (the claims-with-named-bases discipline), №383 (the docs language lint — the registry and this ADR sit in technical English)
**Extends:** the C1 line (8A-1) — the mapping layer ON TOP of the accepted kernel (compliance.rs / compliance_pack.rs are consumed, never rewritten). Supersedes nothing; corrects the spec's EXAMPLE-table ISO numbering (§3 below).
**Owner decisions:** the ADR filed Proposed (the plan C1a `owner_decision: true`; the ADR-0235…0241 precedent) — **accepted by the owner's word of 2026-12-29** (see Status).

## 1. Context

The contract exists, the carrier did not. `docs/spec/compliance-evidence.md` v0.1 defines the rule-mapping registry (the engineering correspondence between the claim families the bundle can prove and the vocabulary of the named external frameworks) and the `UNMAPPED_RULE` verdict (a rule with no row consumes as NOT-COVERED — never a silent "compliant"). The `policy/` directory did not exist in the tree before this ADR's naryad.

The fact-base, recounted from the tree (the plan's "33 = 13+14+6" counter digit is NOT carried — the count is the machine fact):

- The LIVE audit roster is the `check_id` vocabulary of `src/audit.rs`. The machine scan (the exact rule the conformance test runs — every quoted class-word form in the file minus the documented EXCUSED set) counts **63 unique classes**: the direct `check_id: "..."` literals, the `let check_id = match … => "X"` companion arms (BACKEND_SELECT_*/FORECAST_*/RECALL_*/RETAIN_TTL — №336/№440/№442/№445), the `sink_check_id` SSOT body (the egress/db/voice family — the SAME vocabulary the VM runtime deny path and the №392 DenyEvent reasons use), and the two `check_consent_events` event classes (`QUARANTINE_EGRESS`, `CONSENT_LEDGER_EXPORT`, №335). The EXCUSED set is the file's documented non-class vocabulary (the secret-detection dictionary words and key prefixes, the HTTP method words, the severity render words, the environment/configuration names, the secret-fixture marker) — every entry names its reason, and growing it is a decision, not an accident.
- The naryad's "≥30 rules" threshold closes with 63 — the floor the test asserts is 30 (only-up).
- The №961 red-team pass of 2026-12-23 (docs/audits/red-team-2026-12-23-n1141/, 17 named probes, 33 observed runs: 7 BYPASS / 22 CAUGHT / 4 INCONCLUSIVE — all four inconclusives are recorded boundaries) caught the first scan shape red-handed: the literal-only roster missed the 8 live match-arm classes and the pristine suite sat GREEN over an uncovered audit surface (the fail-closed P1 broken by the scan, not by the registry). Per the №956 п.3 rule the fixes land in THIS PR: the whole-file scan (the match-arm shape joins the roster), the documented EXCUSED set, the extension-case-insensitive one-carrier leg, the char-counted quote leg, and the 8 missing registry rows. The report is the adversary's artifact of record — the executor does not edit it.

## 2. The decision

`policy/mapping/registry.yaml` is the registry carrier. One row = one audit rule → the external norm(s) with the basis citation. The four named frameworks of the spec's table: the EU AI Act (Regulation (EU) 2024/1689), ISO/IEC 42001:2023 (Annex A), the NIST AI RMF 1.0, and the OWASP LLM Top 10 (2025). The row schema:

- `rule` — the audit check class, exactly the `check_id` string;
- `rationale` — the one-paragraph engineering basis (what the check does, why the norm's theme corresponds);
- `norms[]` — `framework` + `ref` + `verified` (the verification date) + `quote` (EU rows only, verbatim OJ text);
- the registry is DATA — no code consumes it in this naryad; the consumers are №1142 (the SARIF export names the same vocabulary), №1143 (the attest bundle), №1145 (the converter that implements the consumer verdict).

`tests/conformance_mapping.rs` is the registry's engine and the fail-closed enforcement:

- the roster scan is the whole-file emission scan over `src/audit.rs` (every quoted class-word form minus the EXCUSED set) — the SAME scan this ADR's fact-base states; no brace walking, no function-body targeting (the scan shape cannot be blinded by a comment, the №961 p13b class);
- every roster rule without a row reds the test naming `UNMAPPED_RULE` (the spec's consumer verdict, carried by the spec v0.1; the in-repo consumer itself is №1145 — ABSENT per the spec's own N3 boundary);
- every registry row naming a class that is not in the live roster reds the test (the desync leg — the registry cannot drift from the tree);
- the norm-discipline leg (every row carries a rationale, ≥1 norm, a non-empty ref, a verification date, and the EU rows carry the verbatim quote).

## 3. The norm-verification discipline

A mapping is an ENGINEERING claim that a norm's THEME corresponds to a check's purpose — not a legal opinion, not a certification, not a claim of conformance to any external standard (the spec's own boundary; ADR-0206 §5 below; ADR-0201 §5). The citations, all verification-dated 2026-12-23:

- **EU AI Act** — the quotes are VERBATIM text of Regulation (EU) 2024/1689 as published in the Official Journal, read at artificialintelligenceact.eu (Articles 10, 12, 13, 14, 15, 26, 50). The inline glosses of the explorer pages (the term-definition tooltips) are stripped; the quoted fragments are the article sentences themselves.
- **ISO/IEC 42001:2023 Annex A** — the rows cite the control NUMBER + NAME only (A.2–A.10, 38 controls; the names verified against the published list). The clause BODIES are ISO-copyrighted and are not reproduced. The spec's example table (compliance-evidence.md §"The rule-mapping registry") named ISO cells in a pre-verification numbering ("A.8 operational-planning controls", "A.6 resources controls", …) that does not match the published Annex A — this registry is the verified SSOT and the correction is RECORDED here, not silently applied to the spec.
- **OWASP LLM Top 10 (2025)** — the rows cite the published entry names (genai.owasp.org; the LLM02:2025 title verified directly at the verification date). The entry names are the norm-strings.
- **NIST AI RMF 1.0** — the rows cite the FUNCTION level (GOVERN / MAP / MEASURE / MANAGE — the four-function core). The SI RMF 2.0 draft (published 2026-12-09, comments open to 2027-02-08) is NOT the citation basis — a draft does not carry claims.

The names-and-quotes discipline has a machine leg: the registry test reds an EU row without a verbatim quote and any row without a ref and a verification date.

## 4. The honest limits (ADR-0206 §5 — carried VERBATIM)

The registry adds a mapping VIEW over the same evidence domain; the honest limits of the domain transfer unchanged and word-for-word:

> - **Not a legal opinion and not a certification.** The map compiles verifiable evidence about a toolchain; it makes no legal-effect claim of any kind (the R38 (6) discipline). The 8H-1 legal-claim layer is a later subphase.
> - **Not tamper-PROOF.** The digests make mismatches LOUD (the ADR-0167 boundary verbatim: tamper-EVIDENT, not tamper-PROOF). An attacker who controls both the artifact and the map can re-digest; the counter-signature and the external anchoring are future subphases, not this one.
> - **Not a signature under a document.** The evidence digest binds the artifact bytes — nothing more. No cryptographic signature semantics, no counterparty, no document-binding claim.
> - **Not IO, not network, not UI.** The value layer is pure (the portable-kernel boundary of §3); the package leaves the process as a plain file/string the caller owns.
> - **Not a new refusal surface.** The map aggregates; it never gates a builtin, never widens a sink, never adds a DenyEvent class (№385 — the 14-word vocabulary is frozen).
> - **Not the C4 attestation.** `src/nn/attest.rs` (the Reflex distillation certificates, №825) stays the model-provenance domain; this record's `Attestation`/`AttestationMap` live in the compliance kernel module and NEVER rename, move or wrap the C4 surface (the №832 freeze). The two domains share a root word, not a contract.
> - **Publication and distribution are the owner's acts.** The npm/crate publication of the package format and any market claim are outside the wave's naryads (§16.0-7, the ADR-0201 §5 boundary).

One boundary addition of THIS record: the narrow RSI attest lane (`AttestCmd`, №989 / ADR-0200 W4) keeps its name — the registry maps audit CHECK classes and never touches the attest vocabulary (the dispatch's boundary; the dedup guard of ADR-0206 §5).

## 5. Consequences

- №1142 (SARIF) consumes the same `check_id` vocabulary — the export's rule names and the registry rows stay in lockstep by the SAME roster scan (a drift reds both).
- №1143 (attest bundle) can cite `norms[]` rows as the mapping evidence of a bundle row; №1145 (the converter + the Action) implements the consumer verdict this spec defines — `UNMAPPED_RULE` for an uncovered rule, NEVER a silent "compliant".
- Growth discipline: a new audit class lands ONLY with its registry row in the same PR (the test is blocking; the red names the class). A norm re-verification (a newer сверка date) is a docs-only row edit.
- The registry stays the ONE mapping SSOT — no per-framework copies, no README duplication; this ADR records the form, the registry carries the data, the test carries the enforcement.
