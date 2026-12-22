# conformance/profile-fintech — the N2 conformance set of niche C13

**The spec under test:** [docs/spec/vertical-profiles.md](../../docs/spec/vertical-profiles.md)
— the niche-C13 Proposed standard, format v0.1 (2026-12-12) (the
vertical profile as the typed configuration of limits over the six
mandatory contours, the by-reference composition, the carrier digest
pin, the fail-closed consumption with no default attach, the
ADR-0219 legal-shield boundary; ADR-0220 over ADR-0219). **The set
version:** v1 — **20 cases** (13 positive/boundary in `cases/`,
7 negative in `negative/`). The counter is ONLY-UP: a case is added,
never removed or merged away; a shrink is a red (the runner asserts
the recorded floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not
a unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the seed profile
  constructs from the canonical derivation and equals the registry
  seed byte-for-byte (the fail-closed constructor, the full-six
  contract), the append-only registry roster (`payments` +
  `public-sector`, the fixed order, every profile with the full
  six), the six contour names in canonical order, every contour
  naming its live parent module (ADR-0209 / ADR-0205 / ADR-0210 /
  ADR-0217 / ADR-0202 / the frozen №385 dictionary — the by-reference
  discipline), the canonical anchor derivation
  (`<id> contour (<position>) <name> — <parents>`) equal to the seed
  literals and stable across recomputation, the self-describing
  carrier digest pin (64-hex SHA-256, recomputation identity), the
  id-discriminating pins (two verticals, two digests), the
  field-sensitive digest (a moved version-pin moves the pin), the
  canonical serialization (id + the six anchors + the version-pin
  over `\x1f` = 8 parts, id first, deterministic), the live-pin
  consumption verdict (`payments` and `public-sector` both attach
  their named profile), the no-default-attach negative control
  (`vertical_verdict(None)` → `Ok(None)`: ZERO behavioral mutations
  on the undeclared path), and the live-id parse roundtrip
  (`payments`, `public-sector`).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  backlog id `medicine` (the refusal names the registry's two live
  ids AND the honest backlog reason «medicine is backlog until the
  PHI expertise» — R38(5)), the case typo `Payments` (the lowercase
  ids are the contract — a typo refuses, no fuzzy match), the
  unknown declared id `healthcare` at the verdict site (no default,
  no closest match), the cross-generation digest pin (the OTHER live
  profile's derivation — a real mismatch of attestation generations,
  not a made-up hex), the partial contour set (the duplicate contour
  refuses AT CONSTRUCTION — №879/№888), the drifted anchor literal
  (the roster needle can never lie — it must equal the canonical
  derivation), and the empty version-pin (contour (6) is mandatory —
  the frozen vocabulary is referenced, never restated).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «расширение решётки метками профиля», «добавка
sink'ов», «6 обязательных контуров профиля», «конфликт профиль↔ядро»
and «изоляция профиля». The spec v0.1 fixes the honest contours
(§The six mandatory contours, §What this means for labels and sinks,
honestly, §The profile object, §The consumption contract, §Honest
limits):

- **The lattice extension with profile labels**: ABSENT in v0.1 —
  a profile-scoped label/sink vocabulary is ABSENT (verified: no
  label/sink surface in `src/vertical.rs`); extending the lattice
  per-vertical would be a semantics-change naryad with the owner's
  gate, never a profile field. The honest contour is the
  BY-REFERENCE composition: the six referenced contour modules carry
  the semantics (the `parents()` forms pinned by case 004), the
  profile carries no label of its own.
- **The sink additions**: the same ABSENT contour — a profile adds
  NO sink of its own; the №316 classification stays the language's
  SSOT surface. The battery pins the live profile object: exactly
  `id` + the six contours + the anchor literals + the version-pin +
  the carrier digest — no sink field exists to populate.
- **The six mandatory contours**: direct — the fail-closed
  constructor (the full-six contract: each contour exactly once; a
  duplicate/missing refuses; every anchor literal equals the
  canonical derivation; the version-pin non-empty).
- **The profile↔kernel conflict**: the never-widens boundaries of
  the spec's REFERENCES paragraph (ADR-0203 rights SSOT, ADR-0207
  egress SSOT, №385 frozen vocabulary, ADR-0220 §3 by-reference) are
  not a runtime conflict resolver — the machine form is the fail-
  closed construction (a drifted claim refuses AT CONSTRUCTION) and
  the digest binding (the pin moves when ANY bound field moves:
  cases 007/008), plus the consumption refusing the unknown id with
  no fuzzy match and no default.
- **The profile isolation**: direct — the no-default-attach negative
  control: the absence of the `[vertical]` declaration attaches
  NOTHING (case 012); the undeclared path is byte-identical.

## How to run

```bash
cargo test --test conformance_profile-fintech
```

The runner reads `conformance/profile-fintech/{cases,negative}/*.yaml`,
drives the reference implementation (the vertical kernel —
`VerticalProfile` / `VerticalId` / `VerticalContour` /
`canonical_anchor` / `vertical_registry` / `vertical_verdict`,
`src/vertical.rs`, the issue's own anchor; the VERTICAL_PROFILES
12/12 fact of №921), and fails loudly on the first divergence class,
listing every failed case.

## The case schema

```yaml
id: profile-fintech-017-neg-verdict-digest-mismatch  # the stable case id
spec_norm: "docs/spec/vertical-profiles.md v0.1 §The consumption contract"  # the norm the case probes
op: verdict_digest_mismatch            # the scenario the runner performs
profile: payments                      # the registry id the case drives
version: "385-frozen-2026-12"          # the alt version-pin (the field-sensitivity op)
expect:
  verdict: ok | error                  # error = the refusal is the contract
  code: "vertical: vertical digest pin mismatch"  # a substring of the refusal text
  contains: ["verdict=attached"]       # substrings of the ok payload
  names: ["jurisdiction-coverage", …]  # the expected contour-name sequence
  roster: ["payments", "public-sector"]  # the expected registry order
  parents: ["ADR-0209", …]             # the per-contour parent needles (by-reference)
  digest_len: 64                       # the SHA-256 hex width
  digest_stable: true                  # the recomputation identity
  digest_diverges: true                # a moved field moves the pin
```

Ops: `profile_construct` (the seed equals the canonical derivation),
`registry_roster` (the append-only two-vertical order),
`contour_set_full` (the canonical six names), `parents_by_reference`
(the six parent needles), `anchor_canonical` (the literal = the
derivation contract), `digest_pin` (the self-describing pin),
`digest_discriminates` (the id moves the pin), `digest_field_sensitive`
(the version-pin moves the pin), `canonical_serialization` (the
`\x1f` row, 8 parts), `verdict_live_pin` (the consumption attaches),
`verdict_no_declaration` (no default attach),
`parse_live_ids` (the roundtrip), `parse_unknown_id` (the backlog +
the typo refusals), `verdict_unknown_id` (the no-default refusal),
`verdict_digest_mismatch` (the cross-generation pin),
`profile_partial_set` / `profile_drifted_anchor` /
`profile_empty_version` (the three constructor refusals).

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of
  the implementation — the kernel's own suite lives in
  `tests/naryad_921_vertical_profiles.rs` (the №921 pin + the
  mutation contract) and the gate_045 roster.
- The reference implementation is the vertical kernel of the issue's
  own anchor (`src/vertical.rs`). The package path
  (`mlogpkg verify`) composes the verdict AFTER the №911 integrity
  pass — that ORDER is pinned by the integrity lane's own tests; the
  battery drives the library seam the package path calls.
- The run-path/serve-path composition (attaching the verdict to the
  interpreter loop / server startup) is OUTSIDE the spec v0.1
  (ADR-0220 §5(4)) — the battery pins the live seam, not the future
  forms.
- No profile-scoped labels, no profile-scoped sinks, no third
  vertical (`medicine` is the named backlog — R38(5), the owner
  decision), no PCI/ISO certificate claim (the external
  correspondence table is the dictionary only, the certification is
  an owner act outside the repo), no institutional-act surface (the
  filings and the banking live outside the repository — ADR-0219 §2)
  — ABSENT in v0.1; the battery pins the spec's live surface.
- The plan's ≥50-cases-per-set metric: this first battery records 20
  (the issue's own target); the counter grows with the niche, never
  shrinks. An external implementation passing this battery is the
  plan's year-scale N2 metric (≥1 per year) — outside this naryad.
