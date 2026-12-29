# conformance/policy — the N2 conformance set of niche C10

**The spec under test:** [docs/spec/policy-pack.md](../../docs/spec/policy-pack.md)
— the niche-C10 Proposed standard, format v0.2 (2026-12-29;
v0.1 2026-12-12; the jurisdiction-aware policy pack: the typed rule
DSL, the strictest-wins conflict semantics, the fail-closed compile,
the EU/RU/US-CA seed instances; ADR-0209 + ADR-0245). **The set
version:** v2 — **33 cases** (18 positive/boundary in `cases/`, 15
negative in `negative/`). The counter is ONLY-UP: a case is added, never removed
or merged away; a shrink is a red (the runner asserts the recorded
floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not
a unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the canonical row (the
  `v1` field order over the `\x1f` separator — the №828/№868 form),
  the digest pin (SHA-256, 64 hex, stable, field-sensitive), the
  append-only matrix (the issue order, the distinct jurisdiction
  codes), the validated jurisdiction-code forms (`EU` / `RU` /
  `US-CA`), the closed three-word effect vocabulary
  (`allow` / `deny` / `limit`), the seed matrix facts (three
  jurisdictions, four rows — the `JURISDICTION_MATRIX` = 3 machine
  fact, №888), the seed verdicts (the erasure `allow` over `forget`
  in EU / RU / US-CA, the data-minimisation `limit` over `http_post`
  in EU), the strictest-wins conflict resolution (deny > limit >
  allow over the same carrier), and the compiled view (the
  `deny` / `limit` / `allow` buckets, the `matrix_digest` binding,
  the recompile identity — the byte-identical reproduction).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  empty and the lowercase jurisdiction code, the `GOV` form (no
  `gov` jurisdiction exists — GOV is not even a valid code form),
  the rule without its norm reference (the KPI C10 at the
  constructor), the rule with a fake verification date (`2026-02-30`
  — a real-calendar-day check), the exact-duplicate matrix row
  (append-only, no duplicates), the unknown jurisdiction at the
  compile site (fail-closed BEFORE anything runs), the incomplete
  rule smuggled past the constructor (a serde payload with an empty
  `norm_ref` — the compile-site re-check refuses it: the KPI C10 is
  a machine check on the compiled path, not a constructor courtesy),
  and the uncovered carrier at the consumption point (the gate
  verdict refuses — never an implicit allow).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «eu/us-ca/gov», `UNMAPPED_RULE`, «автогенерация
декларации» and «byte-identical против SARIF/action-экспорта». The
spec v0.1 fixes the honest contours (§The reference instances, §The
refusal set, §Honest limits):

- **The jurisdictions**: the LIVE seed set is `EU` / `RU` / `US-CA`
  — no `gov` jurisdiction exists on main, and adding one is an
  append-only matrix transaction with its norm pointer and its
  verification date. The battery drives the live three and pins the
  `GOV`-form refusal.
- **UNMAPPED_RULE**: no such refusal code exists on main (the
  refusal vocabulary is frozen, №385); the honest contour is the
  uncovered-carrier refusal at the consumption point
  (`jurisdiction_verdict` — the №845 fail-closed form).
- **The declaration autogeneration**: ABSENT in v0.1 (§Honest
  limits); the honest contour is the compiled view's digest binding
  plus the recompile identity — the declaration fact stays
  verifiable from its matrix.
- **The byte-identity against the exports**: the canonical row
  serialization (the byte-deterministic №828 form) and the
  recompile-identical view; the `policy-check` Action (№856) rides
  the frozen 14-word refusal vocabulary — its own surface, not this
  battery.

## How to run

```bash
cargo test --test conformance_policy
```

The runner reads `conformance/policy/{cases,negative}/*.yaml`, drives
the reference implementation (the jurisdiction kernel —
`JurisdictionRule` / the append-only `JurisdictionMatrix` /
`compile_jurisdiction_policy` / `jurisdiction_verdict` / the seed
matrix, `src/jurisdiction.rs`), and fails loudly on the first
divergence class, listing every failed case.

## The case schema

```yaml
id: policy-012-conflict-deny-beats-allow   # the stable case id
spec_norm: "docs/spec/policy-pack.md v0.1 §The conflict semantics"  # the norm the case probes
op: conflict_effect                        # the scenario the runner performs
jurisdiction: EU                           # the jurisdiction code (where the op takes one)
carrier: mail.send                         # the carrier name (the existing name space)
rules:                                     # the matrix rows the scenario issues
  - jurisdiction: EU
    carrier: mail.send
    effect: allow
    norm_ref: "GDPR (EU) 2016/679 Art. 17"
    checked_at: "2026-11-03"
    source: conformance-c10
expect:
  verdict: ok | error                      # error = the refusal is the contract
  effect: "deny"                           # the resolved strictest effect
  code: "no rule covers"                   # a substring of the refusal text
  contains: ["v1"]                         # substrings of the ok payload
  jurisdictions: [EU, RU]                  # the distinct codes assert
  rows: 3                                  # the matrix size assert
  digest_len: 64                           # the SHA-256 hex width
  digest_stable: true                      # the recomputation identity
  digest_diverges: true                    # a changed field moves the digest
  sep_count: 6                             # the \x1f separators of the canonical row
  deny: [carrier] / limit: [carrier] / allow: [carrier]   # the view buckets
  digest_matches: true                     # the view digest = the matrix digest
  recompile_identical: true                # the recompiled view equals the first
```

Ops: `rule_new` (the fail-closed constructor), `rule_canonical` (the
canonical row), `rule_digest` (the digest pin), `id_form` (the
jurisdiction-code validator), `effect_vocab` (the closed three-word
vocabulary), `matrix_append` (the append-only store),
`conflict_effect` (the strictest-wins resolution), `seed_facts` +
`seed_compile` (the seed matrix as CODE DATA), `compile_view` (the
compiled view + the digest binding + the recompile identity),
`compile_unknown` (the fail-closed compile site), `serde_incomplete`
(the constructor-bypass re-check), `verdict_uncovered` (the №845
consumption-point refusal).

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of
  the implementation — the kernel's own suite lives inside
  `src/jurisdiction.rs` (the №887 e2e trace over both backends).
- The reference implementation is the jurisdiction kernel
  (`src/jurisdiction.rs`, the issue's own anchor — the
  `JURISDICTION_MATRIX` machine fact №888). No CLI form exists on
  main and none is named by the spec v0.1 — the set drives the
  library kernel.
- The `gov` jurisdiction, the file-based policy pack (a loadable
  pack document), the declaration autogeneration and the
  `mlog check --policy=…` flag form are ABSENT in v0.1 — the battery
  pins the spec's live surface, not the plan's future forms.
- The vertical profiles (C13) extend the lattice — the boundary with
  docs/spec/vertical-profiles.md: a profile adds labels/sinks, the
  policy pack configures limits; neither rewrites the other.
- The plan's ≥50-cases-per-set metric: this battery records 33 (25 of №1097 + 8 of №1159)
  (the issue's own target); the counter grows with the niche, never
  shrinks. An external implementation passing this battery is the
  plan's year-scale N2 metric (≥1 per year) — outside this naryad.
