# Compliance Evidence — the Attestation-Bundle Format (niche C1)

**Status: Proposed standard — ниша C1, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the «publish the
definition before everyone else» step; METALOGOS-2027-MASTER-PLAN,
ADR-0201): the format of the compliance attest-bundle — the artifact an
external auditor consumes — plus the rule-mapping registry onto the
external norms. The machine content it records is live on main: the
compliance kernel (`src/compliance.rs`, 521 lines — `Attestation`,
`AttestationMap`, the canonical row), the evidence-package compiler
(`src/compliance_pack.rs`, 348 lines — the deterministic serialization
with the per-row and package digests) and the checked-in export
[docs/compliance/attestation-map-v1.txt](../compliance/attestation-map-v1.txt)
(46 rows). The ADR record is
[ADR-0206](../adr/0206-compliance-evidence-compiler.md); the acceptance
machine fact is `ATTEST_MAP` (№869, the floor 30 in
`scripts/ci/gate_037_goals.txt`, only-up — the live count is 46).

Like every docs/spec page, this document REFERENCES the frozen
contracts, it never redefines them: the deny-reason vocabulary stays
the frozen 14 (№385/ADR-0169), and the C4 attestation surface
(`src/nn/attest.rs`, №825 — the Reflex distillation certificates) is a
DIFFERENT domain that shares a root word, not a contract (ADR-0206 §5).

## The bundle — the deterministic evidence package

The bundle is the value a caller owns (a plain file/string — the
kernel is pure: no IO, no clock, no network; ADR-0206 §3). Its grammar
(ADR-0206 §2.4, №868 — the double-run byte-identity is the acceptance
gate):

```
# METALOGOS compliance package v1
# package_digest: <sha256-hex>
# rows_total: <N>
# rows_live: <M>
# freshness: <consumer-note>
row <row_digest> <live|expired|revoked> claim=<code> subject=<name> \
  subject_digest=<sha256-hex> evidence=<kind>:<ref>@<sha256-hex> \
  verifier=<name> window=<issued>-<expires> actor=<name>
```

Every row carries ALL eight fields — a field is space-free, and a
field value with a space or a line break REFUSES the compile (the v1
line contract, `compliance_pack.rs::row_line` — fail-closed, never a
silent re-wrap):

| Field | Meaning | Anchor |
|---|---|---|
| `row_digest` | the SHA-256 of the canonical row (the audit identity — a row without a digest is not a row of the map, the G5 form of №828) | `compliance.rs::canonical_row_digest` |
| `status` | `live` / `expired` / `revoked` — the lifecycle verdict at compile time | `compliance_pack.rs::RowStatus` |
| `claim` | the claim code — from the EXISTING vocabularies (the gates, the baselines, the golden suites, the frozen deny reasons); this spec mints NO new claim language | ADR-0206 §2.1 |
| `subject` / `subject_digest` | what the claim is about — the human name plus the digest binding the subject parts (any changed part changes the digest) | `compliance.rs::Attestation` |
| `evidence` | `kind:reference@digest` — the named parent plus the SHA-256 of the referenced artifact | `compliance.rs::Evidence` |
| `verifier` | the named check a third party can re-run | ADR-0206 §2.1 |
| `window` | `issued_at-expires_at` in Unix epoch seconds (the no-window form stores the u64 MAX) — the consumer compares it against THEIR verification date; the package carries no wall clock | ADR-0206 §3 |
| `actor` | who attests («office-machine», an auditor id, …) | `compliance.rs::Attestation` |

The map behind the bundle is append-only: issue adds, revoke MARKS —
a revocation never deletes the row (the loud-bookkeeping posture,
ADR-0206 §2.2). The live claim families on main (the 46-row v1
export): `vocabulary.frozen.<DENY_CODE>` (the frozen-14 pinning rows),
`parent.adr-*` / `parent.ssot.*` (the referenced parents — ledger,
mandate, passport, capability, gateway, the kernels), `gate.record.*`
(the gate-goal records), `baseline.record.*` (the only-up baselines),
`ledger.golden.*` (the golden traces), `doc.upgrade-*` (the migration
recipes), `approval.actor-verification` (the verified-mandate class).

### The evidence kinds (the closed set)

`EvidenceKind` (compliance.rs:76) is a CLOSED enum — six kinds, one
transaction for any addition (ADR-0206 §2.3):

- `ledger:` — an Action Ledger record (ADR-0167; the reference is the
  record identity in the trace).
- `mandate:` — the typed mandate (ADR-0205; `carrier:<name>`).
- `passport:` — the model passport (ADR-0202; the passport model id).
- `capability:` — the capability token (ADR-0203; `builtin:<name>`).
- `gateway:` — the MCP policy gateway digest (ADR-0196, the G5
  digest-pinning of №828).
- `artifact:` — a checked-in toolchain artifact (a source file, a gate
  record, a baseline, a golden, an ADR — the repo-relative path).

### The determinism contract

Sorted rows, canonical field order, a digest pinned to every row, a
digest over the whole package (ADR-0206 §2.4). Two compilations of the
same inputs produce the same bytes, or the compiler is broken — the
double-run byte-identity is pinned by `tests/naryad_868_package.rs`;
the kernel negative controls are pinned by
`tests/naryad_867_attestation_kernel.rs`.

## The rule-mapping registry — claims onto the external norms

The registry is the engineering correspondence between the claim
families the bundle can prove (a digest-pinned row a third party
re-runs) and the vocabulary of the named external frameworks. It is an
ENGINEERING table — not a legal opinion, not a certification, and
not a claim of conformance to any external standard (the declaration
template is the separate W-C artifact; ADR-0206 §5, ADR-0201 §5).

| Claim family (live anchor) | EU AI Act | ISO/IEC 42001 | NIST AI RMF |
|---|---|---|---|
| `vocabulary.frozen.*` (the deny-reason pinning) | Art. 12 (logging of events — the deny events are classified by the frozen vocabulary) | A.8 operational-planning controls (the deterministic gate vocabulary) | MEASURE (the measured, repeatable refusal classes) |
| `ledger.golden.*` + `parent.adr-0167-ledger` (the Action Ledger) | Art. 12/26 (record-keeping — the append-only trace of every irreversible action) | A.10 documentation-of-information controls | GOVERN/MEASURE (the auditable decision trail) |
| `parent.ssot.passport-registry` + `parent.adr-0202-passport` (the model passport) | Art. 13 (transparency — the license-typed weights artifact, the SHA-256 pins) | A.6 resources controls (the model inventory) | MAP (the model provenance context) |
| `parent.adr-0205-mandate` / `parent.adr-0203-capability` (consent and rights) | Art. 26 (deployer obligations — the typed consent, the granted rights) | A.5-7 organizational/stakeholder controls | GOVERN (the human decision records) |
| `gate.record.*` + `baseline.record.*` (the machine floors) | Art. 15 (accuracy/robustness — the only-up floors as the engineering proxy) | A.9 performance-evaluation controls | MEASURE/MANAGE (the monitored metrics) |
| `parent.adr-0196-gateway` (the policy gateway) | Art. 12 (the policy digest-pinning of the egress gates) | A.8 controls | MANAGE (the enforced policy boundary) |

### UNMAPPED_RULE — the fail-closed mapping verdict

A rule whose claim has NO row in the registry above consumes as
`UNMAPPED_RULE`: the consumer's verdict for an unmapped rule is
NOT-COVERED — never a silent «compliant». The bundle still compiles
(the registry verdict is the consumer's contract, not the compiler's);
the burden of the mapping row is on the registry, and the honest gap is
loud on both sides. This verdict is defined by this spec v0.1; the
in-repo consumer implementing it (the SARIF → bundle converter with a
GitHub Action) is the N3 artifact of the C1 line — ABSENT — вне спеки
v0.1.

## Vocabulary

- **attestation** — a typed carrier of ONE compliance claim: the
  actor, the subject digest, the claim code, the evidence digest, the
  verifier, the freshness window, the revocation state (ADR-0206 §2.1).
- **attestation map** — the append-only aggregate of the attestations;
  it never mints rights, never widens a sink, never weakens a gate
  (ADR-0206 §2.2).
- **bundle (the evidence package)** — the deterministic serialization
  of the map: sorted canonical rows, per-row digests, the package
  digest (ADR-0206 §2.4).
- **evidence** — the named parent (kind + reference + digest) the row
  points at; the parents stay the SSOT, the map is an untrusted,
  verifiable VIEW over them (ADR-0206 §2.3).
- **verifier** — the named check a third party re-runs against the
  referenced evidence.
- **freshness window** — `issued_at`/`expires_at`; the consumer
  supplies the comparison moment (the package carries no clock).
- **live / expired / revoked** — the row lifecycle at compile time
  (`RowStatus`); a `revoked` row STAYS in the bundle (the loud
  bookkeeping — the revocation is a fact, not a deletion).

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| an attestation constructed without an evidence digest | constructor REFUSAL (the №860 negative-control form — the refusals are part of the contract, not tests-only) | `tests/naryad_867_attestation_kernel.rs` |
| a dangling parent reference | constructor REFUSAL | №867 |
| a reuse of a revoked attestation | REFUSED (fail-closed — nothing degrades silently into «compliant») | ADR-0206 §2.5 |
| a LIVE row whose evidence digest mismatches the live source | the package compile REFUSES | `compliance_pack.rs::compile_package` |
| a field value carrying a space/line break | the v1 line-contract REFUSAL | `compliance_pack.rs::row_line` |
| a row past its freshness window | `expired` status — the consumer refuses it for a compliance claim | ADR-0206 §2.5 |
| a rule without a registry row | `UNMAPPED_RULE` — the consumer's NOT-COVERED verdict (defined here, v0.1) | this spec |

No new DenyEvent class, no new deny-reason word: the map aggregates
existing traces; the construction refusals are constructor errors,
not deny paths (ADR-0206 §3 — the 14-word vocabulary stays frozen).

## Honest limits

- **Not a legal opinion, not a certification.** The bundle compiles
  verifiable evidence about a toolchain; it makes no legal-effect
  claim (ADR-0206 §5). The legal-claim layer is a later subphase.
- **Tamper-EVIDENT, not tamper-PROOF.** The digests make mismatches
  loud; an attacker controlling both the artifact and the map can
  re-digest (ADR-0206 §5, the ADR-0167 boundary).
- **The SARIF converter is not here.** The N3 artifacts (the SARIF →
  bundle converter, the GitHub Action) — ABSENT — вне спеки v0.1; the
  registry table above is the spec's own content.
- **Publication outside the repo (HN/WG) is the owner's trigger**, as
  is any monetization of the attest-bundles (N5 — outside this line);
  no market claims are made by this page (ADR-0201 §5).
- **The C4 attestation is a different domain** (`src/nn/attest.rs`,
  №825 — the Reflex certificates); this spec's `Attestation` never
  renames, moves or wraps that surface (the №832 freeze).
