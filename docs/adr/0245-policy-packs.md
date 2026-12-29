# ADR-0245: Policy Packs — the File Format, the CLI Flags and the Declaration Autogeneration (the 8D-2 / C10 Subphase, the Wave W-F Record)

- Status: **Proposed** (executed within naryad №1158, волна W-F, P1 —
  the status flips to Accepted at the owner's acceptance; the plan C10a
  `owner_decision: true`; the ADR-0235…0244 precedent)
- Date: 2026-12-29
- Naryad: №1158 (issue #2455, волна W-F, dispatch gh#2461 — the owner's
  verbatim word of 2026-12-29 recorded in the dispatch issue)
- Depends on: [ADR-0209](0209-jurisdiction-aware-policy-compilation.md)
  (the jurisdiction kernel this record builds ON — consumed, never
  rewritten), docs/spec/policy-pack.md v0.1 (№1085 — the format spec
  this record raises to v0.2),
  [ADR-0202](0202-model-passport.md) (the model passport — the point
  the region-deny of models attaches to),
  [ADR-0203](0203-capability-token.md) (the rights SSOT — deny/limit
  only), [ADR-0207](0207-provenance-native-io.md) (the egress SSOT —
  no second network gate), [ADR-0206](0206-compliance-evidence-compiler.md)
  (the append-only store discipline and the attest-bundle contour),
  №828/№868 (the canonical-row and digest-pinning forms),
  №385/ADR-0169 (the frozen 14-word refusal vocabulary)
- Extends: the C10 line (8D-2) — the file/CLI/declaration layers ON TOP
  of the accepted kernel (the three ABSENT surfaces the v0.1 honest
  limits named verbatim). Supersedes nothing.
- Owner decisions: the ADR files Proposed — the Acceptance is the
  separate owner word (the plan C10a `owner_decision: true`; the
  ADR-0242…0244 precedent). The GOV-jurisdiction decision is ALSO an
  owner action (№1160 prepares candidates, the plan's «gov» word is
  adapted honestly — §5 below).

## §1. Context — the format spec names the surfaces the plan assigns, as ABSENT

The C10 kernel is live and accepted (ADR-0209, wave 79): the typed
`JurisdictionRule` with the REFUSING constructor, the append-only
`JurisdictionMatrix`, the fail-closed `compile_jurisdiction_policy`,
the strictest-wins `effect_of`, the seed matrix EU/RU/US-CA as CODE
DATA (№886), the machine fact `JURISDICTION_MATRIX` = 3 (№888, the
gate_040 floor 3 only-up). The format spec
(docs/spec/policy-pack.md v0.1, №1085) pins the DSL, the precedence
and the compiled view.

The plan's W-F slot (naryads.yaml line 1660) assigns three surfaces
the v0.1 honest limits named ABSENT verbatim:

1. **the file-based policy pack** — a loadable pack DOCUMENT (the
   rules as data, not code);
2. **the CLI flag form** — `mlog check --policy=…` and
   `mlog serve --policy --region` (the live form today is only the
   Action №856, a different layer);
3. **the declaration autogeneration** — a per-policy compliance
   declaration produced from the matrix, byte-identical.

The wave W-F lands these three as №1159 (loader + CLI + region-deny),
№1160 (the three pack files EU/RU/US-CA + the CI matrix) and №1161
(`--emit-declaration` + the `policy_packs` section in the attest
bundle). This record fixes the CONTRACT before the code — the
ADR-0201 §2.4 rule, the №1085 precedent.

## §2. Decision — the pack document is DATA mapped 1:1 onto the kernel rows

### 2.1 The file format (№1159 consumes it)

A pack document is a UTF-8 text file where each non-comment line is
one `JurisdictionRule` in the canonical `\x1f`-joined field order
(`jurisdiction`, `carrier`, `effect`, `norm_ref`, `checked_at`,
`source`) — the SAME canonical form the kernel's `canonical_rule`
digests (№828/№868). Design constraints:

- the pack is **DATA, never code**: it carries no logic, no program
  text, no legal text — only the six fields per row;
- **no new carrier name space**: the carriers are the existing names
  `ToolPolicy` and `builtins_classification` speak (ADR-0209 §3);
- the loader re-runs the kernel's REFUSING constructor per row —
  a rule without `norm_ref`/`checked_at`, an unknown jurisdiction
  code, an unknown effect word refuse AT LOAD, loud, before anything
  runs (fail-closed at the load-site — the defence-in-depth re-check
  of the compile-site stays);
- **append-only discipline rides the row**: a changed rule is a NEW
  row that supersedes; the loader never silently overwrites a matrix
  row (the ADR-0206 §2.2 form);
- the pack carries a **SHA-256 digest of its canonical serialization**
  — the pack is verifiable against its compiled view (the №868 form).

### 2.2 The CLI contract (№1159)

- `mlog check --policy=<pack|code|…>,… <file.mlog>` — semantic
  analysis with the program checked under the named policy sources:
  comma-separated pack-file paths plus the reserved word `code` for
  the built-in seed matrix. Multiple sources assemble ONE matrix; the
  kernel's strictest-wins resolves conflicts («the last one wins» is
  impossible by construction — a `deny` never degrades because a
  weaker row exists).
- `mlog serve --policy=<…> --region=<code>` — the HTTP server with
  the runtime jurisdiction gate: a carrier covered by `deny` in the
  region refuses the request BEFORE any network effect (the №845
  fail-closed form); `model_region` restrictions read the C4
  passport registry (ADR-0202) — deny/limit only, a jurisdiction
  NEVER widens a right (ADR-0203).
- an unknown jurisdiction in the list refuses BEFORE any pass.
- the composition is ONE — the serve gate and the MCP narrowing
  (ADR-0196) consume the same `compile_jurisdiction_policy`;
  byte-identical behaviour when no policy is given.

### 2.3 The declaration autogeneration (№1161)

`--emit-declaration` produces, per policy source, a compliance
declaration FILE: the jurisdiction, the rule composition (carrier,
effect, norm_ref, checked_at), the pack digest, the `matrix_digest`
of the compiled view and the format version. Determinism contract:
two runs in a row are byte-identical (the W-C bundle precedent) —
canonical sorting, no wall-clock inside the declaration body. The
attest bundle gains an ADDITIVE `policy_packs` section (the pack
digest + the compiled-view digest); the byte-identical bundle
contract of W-C stays green. A declaration carries POINTERS and
DIGESTS — never program content, never secrets, never legal texts
(the secret posture of №858/№860: a secret in a declaration field
refuses).

## §3. The parents are consumed by reference — what this record does NOT redefine

- The kernel (`src/jurisdiction.rs`) is not rewritten, renamed or
  re-versioned — the loader FEEDS rows into the same
  `JurisdictionMatrix`; the compile/verdict paths are the kernel's.
- The conflict semantics are the kernel's strictest-wins — no
  pack-level priorities exist (the plan's «приоритеты пакетов» wording
  resolves to strictest-wins, honestly).
- The refusal vocabulary stays frozen (№385): the pass/refuse verdicts
  ride the existing classes (clearance / IRREVERSIBLE_NO_GRANT /
  SANDBOX_VIOLATION / the jurisdiction refusals of the kernel).
- The egress contour (ADR-0207) stays the network policy — the
  jurisdiction `deny` rides the capability/clearance path, never a
  second network gate.
- The Action №856 and the MCP narrowing (ADR-0196) are not mutated —
  the flag form is an additional layer over the same algebra.

## §4. The consumption contracts — what №1159–№1162 land

| Naryad | Lands | The contract point |
|---|---|---|
| №1159 | `src/policy_pack.rs` (the loader, the digest), `mlog check --policy`, `mlog serve --policy --region`, the region-deny over the C4 passports, the conformance additions | §2.1, §2.2 |
| №1160 | `policy/eu.pack`, `policy/ru.pack`, `policy/us-ca.pack` (the live seed set, 1:1 verified against `seed_matrix()` — the compiled views digest-match), the CI matrix step, `policy/README.md` | §2.1; the GOV decision stays the owner's |
| №1161 | `--emit-declaration`, the `policy_packs` bundle section, the conformance additions | §2.3 |
| №1162 | the wave record in REALITY / PLAN-SUMMARY, the metrics facts | the docs-sync convention |

## §5. Honest limits — what this record is NOT

- **Not legal advice, not a compliance verdict** — ADR-0209 §5 verbatim:
  the layer carries POINTERS and DATES; it cannot say «this is legal in
  X». Legal texts stay outside the repository.
- **The GOV jurisdiction is NOT invented** — the plan's «eu/us-ca/gov»
  wording predates the live seed (№886 is EU/RU/US-CA; №1097 recorded
  the absence honestly). The wave lands the LIVE set; adding GOV is an
  append-only matrix transaction with REAL norm pointers and a
  verification date — the decision (and the verified dates) is the
  owner's action (№1160 prepares candidates, does not invent norms).
- **The plan-word drift is recorded honestly** — the plan numbered the
  F1 ADR «0202», which is taken (the model passport); the wave takes
  the next free number 0245 (the drift precedent W-D/W-E).
- **The declaration is not a compliance verdict** — it is the
  machine-generated composition statement (what the policy restricts,
  with which norm pointers and dates); it cannot attest that the
  program COMPLIES with the law.
- **No second network gate, no vocabulary growth, no rights widening** —
  §3 holds for every layer this record books.

## §6. Acceptance

Proposed now. The Acceptance flips at the owner's word (the
ADR-0242/0243/0244 pattern) after the production check of the wave:
the №1159 loader/CLI, the №1160 packs and CI matrix, the №1161
declaration — each closed with its machine evidence (the one program ×
two policies pass/refuse pair, the strictest-wins pin, the
byte-identical declaration runs, the CI matrix legs).
