# conformance/model-passport — the N2 conformance set of niche C4

**The spec under test:** [docs/spec/model-passport.md](../../docs/spec/model-passport.md)
— the niche-C4 Proposed standard, format v0.1 (2026-12-12) (the
license-typed weights artifact: the mandatory field set, the
Osi/NonOsi/Restrictive rights vocabulary, the 180-day freshness
window, the fail-closed unknown-license posture; ADR-0202).
**The set version:** v1 — **36 cases** (22 positive/boundary in
`cases/`, 14 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the validating constructor
  over the real license families (the record digest deterministic
  over the same fields; a fresh passport is born un-revoked), the
  REAL registry rows pinned one case per license family (MIT —
  whisper-large-v3-turbo; Apache-2.0 — qwen2.5-vl-7b-instruct; the
  Llama Community License — llama3; the NVIDIA Open Model License —
  nemotron; the closed commercial custom terms — gpt-4o; the
  UNVERIFIED row — wall-oss-0.5), the SSOT integrity (every passport
  self-consistent; the 1:1 arity against `BACKEND_REGISTRY`), the
  freshness boundaries (age 0 and 180 — the window is inclusive; the
  Flag staleness mode consumes a stale passport — the honest finding
  is the freshness predicate's job, not a refusal), the explicit
  re-pin transaction (the new digest AND the new date in ONE act,
  anchors re-captured, the revocation cleared), the №839 profile
  permit predicate (the default posture allows `Osi`; the named
  unlocks; the advisory bridge implies its blanket), and the №975
  teacher registry (the permissive gate passes; the declarations
  re-state their classes with named bases — a declaration, not a
  fact-check).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  missing mandatory field (the license note — the class is only as
  honest as its basis; the origin link), the malformed SHA-256 pin,
  the invalid `verified_at`, the forged Record-kind digest (never a
  fabricated hash — the digest must equal the passport's own record
  digest), the stale passport past the 180-day window (the honest
  finding), the fail-closed default-deny of the №839 predicate
  (`LICENSE_CLASS_NOT_ALLOWED` for non-osi and restrictive without
  the named permit), the consumption refusals (the digest mismatch,
  the revocation), the post-construction tamper (the detempo-guard —
  the integrity check is fail-closed) and the
  `DISTILL_TEACHER_UNLICENSED` rule (№975): the restrictive teacher,
  the non-permissive teacher (the conservative read) and the
  no-record teacher (default-deny).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «реальные лицензии MIT/Apache/Llama/RAIL/кастом».
**RAIL is ABSENT from the tree** — no registry row carries it
(chatterbox records MIT; a RAIL-class row would land through the
explicit registry transaction, never by a silent string), so the
battery pins the REAL rows instead: the two MIT rows, the Apache-2.0
rows, the Llama Community License (non-osi), the NVIDIA Open Model
License (non-osi), the closed commercial terms (restrictive) and the
unverified row (restrictive by default-deny — the spec's honest
«unknown license → fail-closed» posture already live in the SSOT).
The «просроченный паспорт» is the 180-day window (011/012 fresh — the
inclusive boundary, 028 stale). The «класс без лицензионной заметки»
is the empty `license_note` construction refusal (023). The «distill
от непермиссивного учителя» is the №975 gate (034/035/036).

## How to run

```bash
cargo test --test conformance_model-passport
```

The runner reads `conformance/model-passport/{cases,negative}/*.yaml`,
drives the reference implementation (`src/model_passport.rs`,
`src/backends.rs`, `src/profile.rs` — the №839 predicate), and fails
loudly on the first divergence class, listing every failed case.

## The case schema

```yaml
id: passport-003-registry-license-mit      # the stable case id
spec_norm: "docs/spec/model-passport.md v0.1 §The license-rights vocabulary"
op: registry_license                       # the scenario the runner performs
weights_id: "whisper-large-v3-turbo"       # the registry key (the №333 gate's key)
expect:
  verdict: ok | error                      # error = the refusal is the contract
  license: "osi"                           # the pinned class word
  note_contains: "MIT"                     # the basis-note substring (the honesty carrier)
  pin_kind: "artifact-pin"                 # artifact-pin | record-digest
  code: "LICENSE_CLASS_NOT_ALLOWED"        # a substring the refusal must carry
  fresh: true                              # the freshness predicate pin
  allows: false                            # the teacher-declaration flag pin
```

Construct ops carry the full mandatory field set (`identity`,
`license`, `license_note`, `digest`, `pin_kind`, `version`, `source`,
`verified_at` — `today` resolves to the compile path's UTC date —
`origin`); the freshness ops add `age_days` (the runner computes the
relative `verified_at`, so the boundaries hold on any run date).

Ops: `construct`, `registry_license`, `registry_self_consistent`,
`registry_arity`, `freshness`, `consume_flag_stale`, `re_pin_act`,
`profile_permit`, `teacher_gate`, `teacher_declaration`,
`consume_mismatch`, `consume_revoked`, `tampered`.

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of the
  implementation — the implementation's own suite lives in
  `tests/naryad_838_model_passport.rs`, `naryad_839_license_class_rule.rs`,
  `naryad_842_passport_hygiene.rs` and the №841 fact machines
  (`LICENSED_FLOOR`/`PASSPORT_FRESH` 10000 bp).
- The reference implementation is the LIVE typed contour. Passport
  FILES / release-manifest serialization and the public license-parser
  page are ABSENT — вне спеки v0.1 (ADR-0202 §2.5) — the battery
  versions the LIVE typed forms only; the leak-suite deficit this set
  closes is the «≥5 MODEL_LICENSE-class negatives» line of the 0.35
  gate (the two `examples/leak/n450`/`n451` programs remain the
  compile-lane negatives; this battery is the FORMAT lane).
- The battery pins the LIVE registry rows (weights ids, classes, basis
  notes) — a registry reclassification is a loud case update, never a
  silent drift (the case 1:1 discipline of №838 extends to the
  battery).
- The plan's ≥50-cases-per-set metric: this first battery records 36
  (above the issue's own 25 target); the counter grows with the
  niche, never shrinks. An external implementation passing this
  battery is the plan's year-scale N2 metric (≥1 per year) — outside
  this naryad. The machine row in metrics.md is a separate owner
  decision (untouched).
