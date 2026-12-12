# Model Passport — the License-Typed Weights Artifact (niche C4)

**Status: Proposed standard — ниша C4, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the model passport — the one typed object per model that
the compilation and audit lanes read — its field set, the
license-rights vocabulary, the freshness window and the fail-closed
behavior at an unknown license. The machine content is live on
main: `src/model_passport.rs` (864 lines — the type, the hygiene,
`PASSPORT_FRESHNESS_DAYS = 180`), `src/backends.rs` (1045 lines — the
backend registry with the license classes and the SHA-pin contract of
ADR-0163, the `TEACHER_REGISTRY` overlay of №975), the profile rule
of №839 (`LICENSE_CLASS_NOT_ALLOWED` — REFERENCE), the leak-suite
negatives `examples/leak/n450` / `n451`. The ADR record is
[ADR-0202](../adr/0202-model-passport.md); the acceptance machine
facts are `LICENSED_FLOOR` 10000 bp (19/19) and `PASSPORT_FRESH`
10000 bp (19/19) — №841, both floors in `scripts/ci/gate_035_goals.txt`,
only-up.

## The passport — the mandatory field set

Every field is REQUIRED — a passport without any of them does not
construct (a loud `Result` error, never a partial object; ADR-0202 §2.1):

| Field | Meaning | Anchor |
|---|---|---|
| `identity` | the registry identifier — the same key the №333 gate matches | `backends.rs` |
| `digest` | the SHA-256 pin this passport vouches for (hex, lowercase; entries without an artifact pin carry the record digest of the passport's own fields — **never a fabricated hash**) | the ADR-0163 contract |
| `license` | the class `Osi` / `NonOsi` / `Restrictive` — the ADR-0163 enum REUSED verbatim (no new taxonomy) | `model_passport.rs` |
| `license_note` | the license and its classification basis (the ADR-0163 one-line claims rule — a record is only as honest as its basis note) | the registry |
| `version` / `source` | the model version and the origin source (the HF repo id or the in-tree statement) | the registry |
| `verified_at` | the verification date — the freshness anchor | the hygiene |
| `origin` | the origin-chain link (the ADR-0164 lineage applied to model records) | `model_passport.rs` |

The passport is the SINGLE source of truth about the model for
compilation and audit: consumers (the profile rule of №839, the fact
machines of №841, the hygiene of №842) read the passport — they do not
re-derive license facts from files. The static passport table is keyed
1:1 to the registry (arity tested both directions); the runtime weights
manifest reads the same passport through the same key — no second
copy.

## The license-rights vocabulary and the fail-closed posture

- **The classes:** `Osi` / `NonOsi` / `Restrictive` (the ADR-0163
  taxonomy, reused in the `TEACHER_REGISTRY` overlay, №975 — the same
  three words everywhere, no synonyms).
- **Default-deny:** an UNVERIFIED license is `Restrictive` — the
  fail-closed posture is not weakened and not re-defined by anything
  in this spec.
- **The profile binding (№839):** a program may reference a
  `NonOsi`/`Restrictive` backend only when its profile explicitly
  permits the class — `profile licensing { allow_license_class:
  "non-osi" }` is the spelling; absence of the permit = only `Osi`
  is allowed; the refusal is loud, BEFORE run:
  `LICENSE_CLASS_NOT_ALLOWED` (the ladder rung names the backend and
  the named unlock). The default-deny weights posture
  (`MODEL_WEIGHTS_UNSAFE`) sits UNDER the named permit, never instead
  of it.
- **The freshness window:** 180 days (`PASSPORT_FRESHNESS_DAYS`);
  the consumer compares `verified_at` against their own verification
  moment (the G5 «дата сверки» form — the passport carries no clock).
  A stale passport is an honest finding, not a silent pass.

## The distill teacher rule (ADR-0200 §9, №975)

The teacher registry is a DECLARATION, not a fact-check (№975-b,
verbatim from docs/limitations.md): `TEACHER_REGISTRY` records
re-state the license classes the tree already carries and carry the
honest `training_on_output_allowed` flag with its named basis — the
machine cannot read the actual license text of an external model; a
record is only as honest as its basis note (the ADR-0163 §2.1 claims
discipline). The `DISTILL_TEACHER_UNLICENSED` gate consults the
registry at the DISTILL TRAIN boundary (TW spawn / VM trigger / hub
worker — one gate fn, three sites). The license-FACT vs
license-DECLARATION boundary is this spec's own spine: a passport is
honest about what was verified, when, and on what basis — nothing
more.

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| a passport missing any mandatory field | the constructor REFUSES (a loud `Result` error) | ADR-0202 §2.1, №838 |
| a `NonOsi`/`Restrictive` backend referenced without the profile permit | `LICENSE_CLASS_NOT_ALLOWED` — loud, before run | №839, `examples/leak/n450`/`n451` |
| weights whose digest does not match the passport pin | `passport digest mismatch` — fail-closed (the №828 pattern) | №842 |
| a stale passport (past the 180-day window) | the freshness verdict — an honest finding, never a silent pass | №842, `PASSPORT_FRESH` |
| a revoked passport | the consumption REFUSES (the revocation is a consumption refusal, not a deletion) | ADR-0202 §2.4 |
| weights unverifiable against the registry posture | `MODEL_WEIGHTS_UNSAFE` (the default-deny class — unchanged) | the registry |
| an unlicensed teacher at the distill train boundary | `DISTILL_TEACHER_UNLICENSED` | №975, ADR-0200 §9 |

## Vocabulary

- **passport** — the one typed object per model (the field set above);
  the single source of truth for compilation and audit.
- **license class** — `Osi` / `NonOsi` / `Restrictive` (ADR-0163).
- **basis note** — the one-line license + classification basis; the
  honesty carrier of every class claim.
- **freshness window** — the 180-day `verified_at` horizon.
- **re-pin** — the explicit hygiene act: a new digest + a new
  verification date in ONE act (never a drift).
- **the profile permit** — `allow_license_class`: the named, loud
  unlock of a class for one program.
- **the teacher registry** — the distill-side declaration layer
  (№975): re-states the classes with named bases; a declaration, not a
  fact-check.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the license vocabulary | the SPDX License List | the reference DICTIONARY for open-license identification (the SPDX ids appear in basis notes); this spec claims no SPDX conformance and adds no license texts |
| the passport field set | the model-card practice (the field dictionary) | the overlapping fields (version, source, license, intended use) as the engineering correspondence — the passport is machine-typed, not a prose card |
| the explicit teacher license at distillation | ADR-0200 §4/§9 | the requirement the distill rule encodes: the teacher's license is stated with a named basis BEFORE the distill train |
| the freshness window | the supply-chain attestation practice (the verification-date discipline) | the G5 «дата сверки» form — the consumer supplies the moment |

## Honest limits

- **A passport is a declaration with a named basis, not a legal
  fact.** The machine cannot read the actual license text of an
  external model — the №975-b boundary verbatim (docs/limitations.md);
  the class is as honest as its basis note.
- **No legal fine-reading.** No license texts, no legal analysis in
  the tree (the ADR-0163 boundary, preserved verbatim); the legal
  consultation contour is outside the spec.
- **Serialization is out of scope here.** The internal type is the
  v0.1 machine; passport FILES and release-manifest serialization are
  future work (ADR-0202 §2.5) — ABSENT — вне спеки v0.1. The
  public license-parser page (N3) — ABSENT — вне спеки v0.1.
- **The leak-suite deficit is honest and named:** only TWO
  `license_class` negatives live in `examples/leak/` (n450 NonOsi /
  n451 Restrictive) against the «≥5 MODEL_LICENSE-class negatives» of
  the 0.35 gate's vocabulary — the N2 set (№1091, conformance/
  model-passport/ — 25 cases on the real licenses MIT/Apache/Llama/
  RAIL/custom) closes the deficit and versions against THIS spec.
- **Publication outside the repo** (the license registry as an
  external publication, N3) — the owner's trigger, not this page.
