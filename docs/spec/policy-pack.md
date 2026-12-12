# Policy Pack — the Jurisdiction-Aware Policy Format (niche C10)

**Status: Proposed standard — ниша C10, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the policy pack — the rule DSL, the precedence, the
conflict semantics and the compiled per-jurisdiction view. The
machine content is live on main: the jurisdiction kernel
(`src/jurisdiction.rs`, 722 lines — `JurisdictionId`,
`JurisdictionRule`, `PolicyEffect`, the append-only
`JurisdictionMatrix`, `compile_jurisdiction_policy`,
`jurisdiction_verdict`), the seed matrix (EU / RU / US-CA — three
reference instances as CODE DATA), the MCP policy composition
(`metalogos-server/src/mcp_policy.rs` — the ADR-0196 narrowing
surface), the feature-flag SSOT (`docs/feature-gates.md`, №676) and
the reusable `policy-check` Action (the root `action.yml` — the
refusal-policy JSON DSL). The ADR record is
[ADR-0209](../adr/0209-jurisdiction-aware-policy-compilation.md);
the machine fact is `JURISDICTION_MATRIX` = 3 (the registered
jurisdictions with ≥ 1 live rule in the seed matrix; №888, the
gate_040 floor 3, only-up).

## The rule DSL — the typed artifact

A rule (`JurisdictionRule`; every field is part of the canonical
row, digest-pinned by SHA-256 over the `\x1f`-joined fields — the
№828/№868 form):

| Field | Meaning | Constraint |
|---|---|---|
| `jurisdiction` | the validated code (an ISO country code, optionally narrowed by an uppercase region — `EU`, `RU`, `US-CA`) | a REFUSING validator — an unknown code does not construct |
| `carrier` / subject | the existing carrier name space (the names `ToolPolicy` and `builtins_classification` speak) | no new name space |
| `effect` | `allow` / `deny` / `limit` | the closed three-word vocabulary |
| `norm_ref` | a REFERENCE to a norm — the pointer, NEVER the legal text (e.g. «GDPR (EU) 2016/679 Art. 17») | REQUIRED — a rule without it refuses the compilation (the KPI C10 as a machine check) |
| `checked_at` | the verification date (ISO) | REQUIRED — the date the pointer was last verified |
| `source` | the provenance of the rule (e.g. `seed/wave-79 (№886)`) | rides the canonical row |

The matrix is APPEND-ONLY (the AttestationMap discipline, ADR-0206
§2.2): issuing adds, nothing deletes; a changed rule is a NEW row that
supersedes — never a silent overwrite.

## The conflict semantics — strictest wins

The effect resolution applies the **deny > limit > allow** precedence
(ADR-0209 §2.3; `effect_of`): when multiple rows cover the same
carrier in one jurisdiction, the STRICTEST effect wins — a `deny`
never degrades to a `limit` or an `allow` by the presence of a
weaker row. The compiled view (`JurisdictionPolicy`) carries the
three lists (`deny` / `limit` / `allow`) plus the `matrix_digest` it
was compiled from (the view is verifiable against its matrix).

### The fail-closed rules

- **an unknown jurisdiction** refuses the compilation BEFORE anything
  runs;
- **a rule without `norm_ref` or `checked_at`** refuses the
  compilation — the defence-in-depth re-check (a rule deserialized
  from a foreign payload bypasses the constructor; the compile-site
  refuses it — the KPI C10 is a machine check on the compiled path,
  not a constructor courtesy);
- **an uncovered carrier** refuses the gate verdict — an uncovered
  carrier CANNOT resolve to an implicit allow («молча пропустить» is
  forbidden — the №845 form, fail-closed at the consumption point).

## The reference instances — the seed matrix

Three jurisdictions as CODE DATA (№886; the live set on main):
`EU` / `RU` / `US-CA` — each with the erasure-right `allow` over the
`forget` carrier (GDPR Art. 17 / 152-ФЗ ст. 21 / Cal. Civ. Code
§1798.105 — the wave-22 erasure posture №521) and the EU
data-minimisation `limit` over `http_post` (GDPR Art. 5(1)(c)). The
наряд's «eu/us-ca/gov» wording does not match the live seed — the
spec records the LIVE set (no `gov` jurisdiction exists on main;
adding one is an append-only matrix transaction with its norm pointer
and verification date).

### The policy-check consumption DSL (the Action)

The reusable Action (`action.yml`, №856) evaluates a refusal policy —
a JSON of lattice requests over the frozen 14-word vocabulary:
`{"requests":[{"op":"join"|"meet"|"verdict","reasons":[…],
"expect":…}]}` — the aggregate verdict + the most severe code are the
outputs. The honest limit rides verbatim: the Action checks policy
THROUGH the Portable Refusal Algebra (ADR-0204) — it does not compile
or run the METALOGOS language, and the vocabulary is closed (no new
codes, ever).

## The compilation — one narrowing, not a parallel gate

`compile_jurisdiction_policy(matrix, jurisdiction)` produces the typed
view; the MCP layer NARROWS its `ToolPolicy` through it (ADR-0196 —
one composition, not a second gate): a pure function over the
policy-compiler output, byte-identical when no narrowing is applied
(the 1:1 migration rule). A jurisdiction effect NEVER widens a right
(ADR-0203 is the rights SSOT — deny or limit only); a jurisdiction
`deny` over an irreversible carrier refuses through the EXISTING
classes (`IRREVERSIBLE_NO_GRANT` / `SANDBOX_VIOLATION` — №385 stays
frozen). The e2e trace (jurisdiction → rule → compiled view →
carrier verdict) runs on BOTH backends (№887).

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| a rule without `norm_ref` or `checked_at` | the constructor AND the compilation REFUSE | `JurisdictionRule::new`, the compile-site re-check |
| an unknown jurisdiction | the compilation REFUSES (fail-closed) | `compile_jurisdiction_policy` |
| an uncovered carrier at the consumption point | the gate verdict REFUSES (never an implicit allow) | `jurisdiction_verdict` |
| a jurisdiction deny over a network/irreversible carrier | refuses through the existing clearance/capability classes | ADR-0209 §3 |

## Vocabulary

- **rule** — the typed jurisdiction artifact (the field set above).
- **matrix** — the append-only rule store; the digest-pinned canonical
  rows.
- **effect** — `allow` / `deny` / `limit` (the closed three).
- **the strictest-wins precedence** — deny > limit > allow.
- **the compiled view** — the per-jurisdiction policy lists + the
  matrix digest they were compiled from.
- **the norm pointer** — `norm_ref` + `checked_at`: the reference and
  its verification date; the honesty carrier of every limit.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the EU package (the seed `EU` rules) | EU AI Act / GDPR (the norm pointers of the seed rows) | the engineering configuration of limits — NOT legal advice (§ «Honest limits») |
| the US-CA package (the seed `US-CA` rules) | the US state requirements (CPRA — the seed's §1798.105 pointer) | the same frame, the state-level instance |
| the RU package (the seed `RU` rules) | 152-ФЗ (the seed's ст. 21 pointer) | the same frame |
| the neutral mapping vocabulary | ISO/IEC 42001 (the AI-management controls) | the neutral control dictionary the norm pointers can be mapped onto |

## Honest limits

- **Not legal advice, not a compliance verdict** — the layer carries
  POINTERS and DATES; it cannot say «this is legal in X» (ADR-0209 §5
  verbatim; the plan's own frame: «конфигурация ограничений, не
  юридический совет»). The legal texts stay outside the repository.
- **The file-based policy pack (a loadable pack document) and the
  declaration autogeneration from the matrix are ABSENT — вне спеки
  v0.1.** The live forms are the CODE-DATA seed matrix and the
  compiled view; the `mlog check --policy=…` CI step for foreign
  projects (N3) — the Action is live, the flag form is not.
- **No second network gate** — the egress contour (ADR-0207) stays
  the network policy; the jurisdiction `deny` rides the capability/
  clearance path.
- **The vertical profiles (C13) extend the lattice** — the boundary
  with docs/spec/vertical-profiles.md: a profile adds labels/sinks,
  the policy pack configures limits; neither rewrites the other.
- **No new refusal vocabulary** — the frozen 14 stand; the narrowing
  refuses through the existing classes.
