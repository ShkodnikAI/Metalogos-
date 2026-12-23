# ADR-0242: the compliance mapping registry — the audit rules onto the external norms

**Status:** Proposed (executed within naryad №1141, the W-C wave, P1, [process][security] — the status flips to Accepted at the owner's acceptance; the plan marks the naryad `owner_decision: true`, so the Acceptance is a separate owner's word)
**Date:** 2026-12-23
**Naryad:** №1141 (issue #2405; the W-C dispatch gh#2411)
**Depends on:** ADR-0206 (the compliance evidence compiler — the claim families, the §5 honest limits carried verbatim below), docs/spec/compliance-evidence.md v0.1 (the rule-mapping registry section and the UNMAPPED_RULE section), №385/ADR-0169 (the frozen 14-word deny-reason vocabulary — this record mints NO new deny word), ADR-0201 (the niche-C1 strategy context)
**Extends:** the C1 compliance line — the completion of 8A-1/C1 to a sellable artifact per METALOGOS-2027-MASTER-PLAN §V (the C1a subphase), on top of the accepted kernel (ADR-0206: `compliance.rs`, `compliance_pack.rs`, the 46-row v1 export). Supersedes nothing.
**Owner decisions:** the owner's word of 2026-12-23 opens the W-C wave — the verbatim word is recorded in the dispatch (gh#2411) and is not restated here. The technical decisions recorded HERE: the registry is a YAML data file consumed by a conformance test, not a compiler change; the mapping is a claim row, never a legal statement; the plan's stale norm counter is NOT carried — the count is computed as fact from the tree.
**ADR numbering note:** the plan numbered this wave's ADR-0195, but the number is taken (`docs/adr/0195-release-034-gate-criteria.md`, the drift the dispatch itself records); this record takes the next free number 0242 per the index's duplicate check (empty as of 2026-12-23, tail 0240-rsi-contour, 0241-local-inference-lane).

## 1. Context

The spec exists, the carrier did not. docs/spec/compliance-evidence.md v0.1 (2026-12-12) defines the rule-mapping registry — «the engineering correspondence between the claim families the bundle can prove and the vocabulary of the named external frameworks» — and pins the fail-closed consumer verdict: a rule with no registry row consumes as `UNMAPPED_RULE`, «NOT-COVERED — never a silent "compliant"». Until this record the registry had no in-repo carrier: no `policy/` directory existed (ls, 2026-12-23), and the spec's own family-level table was the only mapping content.

The mapping base is sufficient and is counted as fact: `src/audit.rs` carries **43** unique `check_id` literals (the extraction regex `check_id:\s*"([A-Z0-9_]+)"`, run on main `dfda8a9f`, 2026-12-23) — the static auditor's named rules, from `SECRET_LEAK` and `SQL_DYNAMIC` to `MEDIA_SYNTHETIC_UNMARKED` and `VIDEO_LIKENESS_NO_CONSENT`. The naryad's «≥30 rules» threshold is closed by this universe with headroom; the plan's stale counter («33 = 13+14+6») is NOT found anywhere in the tree (grep over docs/metrics.md and gen_metrics.py — empty) and is not carried: the fact is 43.

## 2. The decision

The registry lands as DATA plus a CONFORMANCE TEST, not as a compiler change — the ADR-0206 kernel (`compliance.rs`, `compliance_pack.rs`) is consumed, never rewritten:

1. **`policy/mapping/audit-rules.yaml`** — the registry, one row per audit rule (43 rows over the full check_id universe). Each row: the rule name, a one-line `what` (the engineering description of OUR rule), and the mapping entries `norm` + `item`. Every citation resolves to a canonical basis quote stored ONCE at `norms.<id>.items.<item>` — quote + verification date — so the quotes cannot drift between rows; a citation without a quote refuses the test (fail-closed).
2. **The norms catalog** — four frameworks, each with the verification discipline:
   - EU AI Act (Regulation (EU) 2024/1689) — Art. 10(3), 12(1), 13(1), 14(1), 15(1), 26(1), 50(2); `quote_kind: verbatim`; verified 2026-12-23 via the AI Act Explorer (artificialintelligenceact.eu, the article pages) after EUR-Lex refused automated access; the inline definition clauses are elided from the quotes.
   - ISO/IEC 42001:2023 Annex A — A.6, A.7, A.8, A.9, A.10; `quote_kind: area-name` — the standard text is paywalled, ONLY the area names are quoted (the public verbatim); no control text is quoted and none is paraphrased.
   - NIST AI RMF 1.0 (NIST AI 100-1, January 2023) — GOVERN 3.2, MANAGE 3.2, MANAGE 4.1, MAP 2.3, MEASURE 2.5/2.6/2.7/2.10; `quote_kind: verbatim`, verified from the official PDF (nvlpubs.nist.gov).
   - OWASP Top 10 for LLM Applications 2025 — LLM02, LLM03, LLM04, LLM05, LLM06, LLM09, LLM10; `quote_kind: verbatim`, verified from the official content repository (OWASP/www-project-top-10-for-large-language-model-applications, `2_0_vulns/*.md`).
3. **`tests/naryad_1141_mapping_registry.rs`** — the conformance test, red on:
   - a dangling registry row (a rule absent from `src/audit.rs`) — the desync the naryad names;
   - a duplicate row (one rule — one row);
   - a tree rule without a row — the silent-gap refusal (the same PR adds the row);
   - a citation without a canonical quote or a malformed verification date;
   - the threshold dropping below 30 (computed as fact);
   - a report drift from the checked-in bytes (the №868 determinism form).
   The regeneration rides the №863 form: `METALOGOS_GEN_MAPPING=1 cargo test --test naryad_1141_mapping_registry`, the refreshed `policy/mapping/audit-mapping-report.txt` committed in the SAME PR as the `audit.rs` change.
4. **`policy/mapping/audit-mapping-report.txt`** — the checked-in honest-gap artifact: the per-rule verdict lines (`MAPPED <rule> | <norm>:<item>…`, sorted, byte-identical across runs), the `rules_total/mapped/unmapped` counts. This is the «report» the spec's UNMAPPED_RULE verdict lives in until the №1145 consumer (the SARIF → bundle converter with the GitHub Action — ABSENT, вне спеки v0.1) renders the verdicts to third parties.

## 3. The claim discipline (what a row asserts)

A registry row asserts an ENGINEERING correspondence: «our rule R checks a failure mode that framework F names in item I» — the quote of I is the BASIS, not a proof, and never a statement that the toolchain «complies» with F. The spec's own wording (v0.1) is the boundary: the registry is «an ENGINEERING table — not a legal opinion, not a certification, and not a claim of conformance to any external standard». The ISO rows are the honest extreme of this discipline: the framework text is paywalled, so the rows cite area NAMES only, and `quote_kind: area-name` makes the weakness machine-visible.

## 4. The numbered-norms drift, recorded

The spec v0.1's family-level table cites ISO 42001 areas by names/numbers that do not match the published Annex A objective list (38 controls in nine objectives A.2–A.10, verified 2026-12-23 via public listings: A.6 «AI system life cycle», A.7 «Data for AI systems», A.8 «Information for interested parties», A.9 «Use of AI systems», A.10 «Third-party and customer relationships»). This record does NOT edit the spec's table silently; the registry rows carry the verified area names, and the spec-table numbering is hereby recorded as an engineering-level sketch superseded at the ROW level by the verified citations. A spec-page correction remains the owner's edit, not this ADR's.

## 5. Honest limits — what the mapping registry is NOT

The ADR-0206 §5 honest limits, carried verbatim (the naryad's requirement), still bound this record's subject:

- **Not a legal opinion and not a certification.** The map compiles verifiable evidence about a toolchain; it makes no legal-effect claim of any kind (the R38 (6) discipline). The 8H-1 legal-claim layer is a later subphase.
- **Not tamper-PROOF.** The digests make mismatches LOUD (the ADR-0167 boundary verbatim: tamper-EVIDENT, not tamper-PROOF). An attacker who controls both the artifact and the map can re-digest; the counter-signature and the external anchoring are future subphases, not this one.
- **Not a signature under a document.** The evidence digest binds the artifact bytes — nothing more. No cryptographic signature semantics, no counterparty, no document-binding claim.
- **Not IO, not network, not UI.** The value layer is pure (the portable-kernel boundary of §3); the package leaves the process as a plain file/string the caller owns.
- **Not a new refusal surface.** The map aggregates; it never gates a builtin, never widens a sink, never adds a DenyEvent class (№385 — the 14-word vocabulary is frozen).
- **Not the C4 attestation.** `src/nn/attest.rs` (the Reflex distillation certificates, №825) stays the model-provenance domain; this record's `Attestation`/`AttestationMap` live in the compliance kernel module and NEVER rename, move or wrap the C4 surface (the №832 freeze). The two domains share a root word, not a contract.
- **Publication and distribution are the owner's acts.** The npm/crate publication of the package format and any market claim are outside the wave's naryads (§16.0-7, the ADR-0201 §5 boundary).

And the registry-specific limits, stated plainly:

- **A mapping row is a claim, not a norm.** The quote is the basis of the claim; two reasonable engineers can disagree about the correspondence — the row is falsifiable engineering judgment, not a legal conclusion.
- **The ISO citations stop at the area names.** The paywalled control text is neither quoted nor paraphrased; a deeper ISO mapping needs the licensed text (the owner's act).
- **The coverage is the static auditor's universe.** The registry covers the 43 `check_id` literals of `src/audit.rs`; the runtime/deny vocabularies (the frozen 14, №385/ADR-0169) and the other subsystems are a DIFFERENT surface, not silently claimed as mapped.
- **The UNMAPPED_RULE consumer is not here.** The in-repo verdict renderer is this record's report file and test; the third-party consumer (the SARIF → bundle converter, the GitHub Action) is №1145 — ABSENT, outside spec v0.1.
- **The AI Act quotes ride a verbatim secondary.** EUR-Lex refused automated access; the AI Act Explorer (artificialintelligenceact.eu) carries the regulation verbatim and is the verification channel of record for this ADR — the source line in the registry says so explicitly.

## 6. Consequences

- №1142 (the SARIF export, `mlog audit --format sarif`) consumes the registry as the rule metadata source: a SARIF rule without a registry row carries the `UNMAPPED_RULE`-grade metadata, fail-closed by the same test.
- №1143 (the attest bundle) and №1145 (the converter + the GitHub Action) inherit the verdict semantics: an unmapped rule is NOT-COVERED, loud, never «compliant».
- The registry is append-plus-recount: a new `check_id` literal in `src/audit.rs` without a same-PR registry row turns the conformance test red — the tree drives the registry, never the reverse.
- The metrics recount once per the gen_metrics run (the ADR count row picks up 0242); no plan-counter is carried into docs/metrics.md.

## 7. Acceptance

The record ships Proposed. The flip to Accepted is the owner's separate word (the plan's `owner_decision: true`; the ADR-0235–0241 precedent). The machine pins shipped in the same PR: the conformance test (three tests: the well-formedness + the desync red lines, the report byte-identity, the UNMAPPED_RULE negative control), the checked-in report, the registry, the ADR, the index row.
