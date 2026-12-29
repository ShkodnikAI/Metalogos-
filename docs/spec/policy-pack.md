# Policy Pack — the Jurisdiction-Aware Policy Format (niche C10)

**Status: Proposed standard — ниша C10, формат v0.2 (2026-12-29; v0.1 2026-12-12, №1085).**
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

**v0.2 (the wave W-F record, ADR-0245, №1158):** the three surfaces
the v0.1 honest limits named ABSENT — the file-based pack document,
the CLI flag form and the declaration autogeneration — move INTO the
specified sections below (§The file-based pack document,
§The CLI flag form, §The declaration autogeneration); their code
lands as №1159 / №1160 / №1161. Every live claim of this spec is
fact-checked against the code by `tests/spec_policy_pack_check.rs`
(the №735 form: the fact comes with its checker); the registry of the
checked claims is §The surface registry.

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

## The file-based pack document (v0.2 — the format; the code is №1159)

A pack document is a UTF-8 text file where each non-comment line is
ONE `JurisdictionRule` in the canonical `\x1f`-joined field order
(`jurisdiction`, `carrier`, `effect`, `norm_ref`, `checked_at`,
`source`) — the same canonical form `canonical_rule` digests
(№828/№868). The contract (ADR-0245 §2.1):

- the pack is **DATA, never code** — no logic, no program text, no
  legal text, only the six fields per row;
- **no new carrier name space** — the carriers are the existing names
  `ToolPolicy` and `builtins_classification` speak;
- the loader re-runs the kernel's REFUSING constructor per row: a
  rule without `norm_ref`/`checked_at`, an unknown jurisdiction code,
  an unknown effect word — a LOUD refusal at the load-site, before
  anything runs;
- **append-only rides the row**: a changed rule is a NEW row that
  supersedes; the loader never silently overwrites a matrix row
  (the ADR-0206 §2.2 form);
- the pack carries a **SHA-256 digest of its canonical serialization**
  — the pack is verifiable against its compiled view.

## The CLI flag form (v0.2 — the contract; the code is №1159)

- `mlog check --policy=<pack|code|…>,… <file.mlog>` — semantic
  analysis under the named policy sources: comma-separated pack-file
  paths plus the reserved word `code` (the built-in seed matrix).
  Multiple sources assemble ONE matrix; conflicts resolve by the
  kernel's strictest-wins («the last one wins» is impossible by
  construction).
- `mlog serve --policy=<…> --region=<code>` — the HTTP server with
  the runtime jurisdiction gate: a `deny`-covered carrier refuses the
  request BEFORE any network effect (the №845 form); `model_region`
  restrictions read the C4 passport registry (ADR-0202) — deny/limit
  only (ADR-0203).
- an unknown jurisdiction in the list refuses BEFORE any pass.
- ONE composition: the serve gate and the MCP narrowing consume the
  same `compile_jurisdiction_policy`; byte-identical when no policy
  is given.

## The declaration autogeneration (v0.2 — the contract; the code is №1161)

`--emit-declaration` produces, per policy source, a compliance
declaration FILE: the jurisdiction, the rule composition (carrier,
effect, `norm_ref`, `checked_at`), the pack digest, the
`matrix_digest` of the compiled view and the format version. The
contract (ADR-0245 §2.3):

- two runs in a row are **byte-identical** (the W-C bundle
  precedent): canonical sorting of the rules, NO wall-clock inside
  the declaration body;
- the attest bundle gains an ADDITIVE `policy_packs` section (the
  pack digest + the compiled-view digest); the byte-identical bundle
  contract of W-C stays green;
- a declaration carries POINTERS and DIGESTS — never program
  content, never secrets, never legal texts (the secret posture of
  №858/№860: a secret in a declaration field refuses);
- `--emit-declaration` without `--policy` refuses loudly (fail-closed,
  not an empty declaration).

## The surface registry (v0.2 — the fact-checked claims, №735 form)

Every LIVE row names the code anchor it addresses;
`tests/spec_policy_pack_check.rs` re-checks each row against the live
tree and refuses the drift (exit 1). Rows whose status names a slot
(№1159 / №1160 / №1161) are checked to carry the slot — never a
filled-in claim.

| # | Claim (the surface) | Anchor | Status |
|---|---|---|---|
| 1 | the typed rule with the REFUSING constructor | `src/jurisdiction.rs::JurisdictionRule::new` | live |
| 2 | the append-only matrix | `src/jurisdiction.rs::JurisdictionMatrix::issue` | live |
| 3 | the canonical row + digest | `src/jurisdiction.rs::canonical_rule_digest` | live |
| 4 | strictest-wins resolution | `src/jurisdiction.rs::effect_of` | live |
| 5 | fail-closed compilation (unknown jurisdiction, incomplete rule) | `src/jurisdiction.rs::compile_jurisdiction_policy` | live |
| 6 | the uncovered-carrier refusal at the consumption point | `src/jurisdiction.rs::jurisdiction_verdict` | live |
| 7 | the seed matrix EU/RU/US-CA as CODE DATA | `src/jurisdiction.rs::seed_matrix` | live |
| 8 | the MCP narrowing — one composition | `metalogos-server/src/mcp_policy.rs::jurisdiction_gate` | live |
| 9 | the policy-check Action (the JSON DSL layer) | `action.yml` | live |
| 10 | the file-based pack loader (the load-site refusals, the pack digest) | `src/policy_pack.rs::load_pack_document` | №1159 |
| 11 | `mlog check --policy=<…>` and `mlog serve --policy --region` | `metalogos-server/src/bin/mlog.rs::cmd_check_policy_sources` | №1159 |
| 12 | the three pack files of the live set (EU/RU/US-CA) + the CI matrix | `policy/eu.pack` | №1160 |
| 13 | `--emit-declaration` + the `policy_packs` bundle section | `src/attest_bundle/policy_packs.rs` | №1161 |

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

## The plan-word adaptation table (v0.2 — honest, the W-D/W-E precedent)

| The plan-word (slot F1–F4) | The live fact on main | The honest resolution |
|---|---|---|
| F1: «ADR-0202 + спека policy-pack.md» | ADR-0202 is taken (the model passport); the spec v0.1 + ADR-0209 already live | the wave takes the free **ADR-0245** and raises the spec to v0.2 (this revision) |
| F2: «загрузчик пакетов + CLI-флаги» | the file loader and the flag form are ABSENT (v0.1 honest limits) | №1159 lands them over the kernel — consumed, not rewritten |
| F3: «eu.mlog / us_ca.mlog / gov.mlog» | the live seed set is **EU/RU/US-CA**; no `gov` jurisdiction exists (№1097) | the packs follow the LIVE set (`.pack` extension per №1158); **GOV stays an owner decision** (append-only transaction with real norm pointers + verified dates) |
| F4: «--emit-declaration» | ABSENT (v0.1 honest limits) | №1161 lands it with the byte-identical contract; the `policy_packs` bundle section is additive |

## Honest limits

- **Not legal advice, not a compliance verdict** — the layer carries
  POINTERS and DATES; it cannot say «this is legal in X» (ADR-0209 §5
  verbatim; the plan's own frame: «конфигурация ограничений, не
  юридический совет»). The legal texts stay outside the repository.
  The generated declaration (№1161) is a composition statement with
  pointers and digests — NOT a verdict that the program complies with
  the law.
- **The pack surfaces are specified, the code lands per-slot** — the
  format, the CLI flags and the declaration are specified as of v0.2
  (ADR-0245); the loader is №1159, the packs are №1160, the
  declaration is №1161. Until each lands, its surface-registry row
  carries the slot — the fact-checker refuses a filled-in claim where
  the slot is named.
- **The GOV jurisdiction is an owner decision** — the plan-word «gov»
  does not invent the norms: adding GOV is an append-only matrix
  transaction (seed rules with REAL norm pointers + verified dates +
  the gate_040 registry rows) and stays with the owner (№1160
  prepares candidates only).
- **No second network gate** — the egress contour (ADR-0207) stays
  the network policy; the jurisdiction `deny` rides the capability/
  clearance path.
- **The vertical profiles (C13) extend the lattice** — the boundary
  with docs/spec/vertical-profiles.md: a profile adds labels/sinks,
  the policy pack configures limits; neither rewrites the other.
- **No new refusal vocabulary** — the frozen 14 stand; the narrowing
  refuses through the existing classes.
- **The Action layer stays its own layer** — №856 checks policy
  THROUGH the Portable Refusal Algebra (ADR-0204) for foreign
  projects without compiling or running the language; the `mlog
  check --policy` flag form is the same-side layer for METALOGOS
  sources — neither replaces the other.
