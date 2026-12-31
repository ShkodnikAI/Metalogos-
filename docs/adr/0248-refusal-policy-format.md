# ADR-0248: Refusal Policy Format — the Versioned Consumption Contract of the Portable Refusal Algebra (the 8F-1 / C6 Subphase, the Wave W-I Record)

- Status: **Proposed** (executed within naryad №1174, волна W-I, P1 —
  the status flips to Accepted at the owner's acceptance; the plan C6
  `owner_decision: true`; the ADR-0242…0247 precedent)
- Date: 2026-12-31
- Naryad: №1174 (issue #2495, волна W-I, dispatch gh#2501 — the owner's
  verbatim word of 2026-12-31 recorded in the dispatch issue)
- Depends on: [ADR-0204](0204-portable-refusal-algebra.md) (the
  Portable Refusal Algebra record — the lattice, the frozen
  vocabulary, the honest limits; consumed, never redefined), №854
  (the algebra SSOT `src/refusal_algebra.rs` — join/meet/verdict over
  the frozen 14-word №392 vocabulary; the laws pinned 14×14), №855
  (the wasm facade and the `#[path]` seam — one code native↔wasm),
  №856 (the reusable `policy-check` Action — the de-facto policy form
  this record versions; accepted as the BASE, not reinvented), №857
  (the machine fact `SEMA_EXTERNAL` + the gate_035 floor only-up),
  №858 (the topic-7 spec `docs/spec/refusal-algebra.md` — the refusal
  SURFACE this format consumes), №385/ADR-0169 (the frozen stable
  codes), №735 (the fact-comes-with-its-checker form — every claim
  this record pins is machine-checked)
- Extends: the C6 line (8F-1) — the CONTRACT layer ON TOP of the
  algebra kernel (the format + the canonical form + the fail-closed
  table; the CLI is №1175, the battery №1176, the Action contract
  №1177, the drill №1178). Supersedes nothing.
- Owner decisions: the ADR files Proposed — the Acceptance is the
  separate owner word (the plan C6a `owner_decision: true`; the
  ADR-0242…0247 precedent).

## §1. Context — the consumption contract exists de-facto, unspecified

The C6 kernel is live: the algebra SSOT `src/refusal_algebra.rs`
(№854 — join/meet/verdict over the frozen 14-word №392 vocabulary,
the laws pinned over the FULL 14×14 table by
`tests/naryad_854_refusal_algebra.rs`), the wasm32 facade
(`refusal-wasm/`, №855 — the same source via the `#[path]` seam, the
C ABI `rw_*`), the reusable `policy-check` Action (`action.yml`,
№856, the dogfood job) and the machine fact `SEMA_EXTERNAL` = 3
(№857; gate_035, floor 1 only-up — the plan §23 number; GREEN).

The consumption contract exists DE-FACTO and holds implicitly between
two files: `action.yml` (№856) carries the policy shape in its
description — `{"requests":[{"name"?, "op":"join"|"meet"|"verdict",
"reasons":["WORD",...], "expect"?:"deny"|"allow"|"error",
"expect_code"?:"WORD"}]}` — and `refusal-wasm/consume.mjs` is the
ONLY consumer implementation (`runPolicy`: the expect checks, the
aggregate join through the algebra). The format is NOT versioned, the
canonical form does not exist, and the malformed-input behavior is
unspecified: today only the kernel's `error` verdict catches part of
the defect surface, and a consumer may still exit 0 — an
error-verdict row without an `expect` is reported, not refused
(the silent pass of a malformed input). A contract held implicitly
between two files cannot be consumed by a third — the CLI (№1175),
the battery (№1176) and the drill (№1178) all need the WRITTEN form.

The plan's W-I slot I1 assigns the contract FIRST — the ADR + the
spec v0.1 before any product code (the ADR-0201 §2.4 rule; the
№1085, №1158, №1163 and №1168 precedents). The ADR booking 0248 is
free (0247 is taken by №1168, the wave W-H; docs/adr max = 0247).

## §2. Decision — the policy file is a versioned JSON document (format v1)

### 2.1 The document shape

A refusal policy is a UTF-8 JSON document:

```text
{"requests":[{"name"?, "op", "reasons", "expect"?, "expect_code"?}]}
```

- `requests` — a NON-EMPTY array; the document carries no other
top-level field (the object is CLOSED).
- Every request object is CLOSED — exactly the five keys:
  - `name` (optional string) — the human label of the row; the
  composed fallback is `op(reason1,reason2,...)` (the №856 form
  verbatim);
  - `op` (mandatory) — the closed set `join` | `meet` | `verdict`;
  - `reasons` (mandatory) — an array of the FROZEN 14-word vocabulary
  words (`DENY_REASONS`, №392; case-sensitive); duplicates are legal
  (the lattice is idempotent and absorbs them); an EMPTY array is
  legal and evaluates to `allow` (the documented kernel semantic,
  №855);
  - `expect` (optional) — the closed set `deny` | `allow` | `error`;
  - `expect_code` (optional) — one frozen word.
- The №856 actual form is accepted as the BASE, not reinvented:
  every policy the Action consumes today is a valid v1 document.

The kernel semantics are recorded VERBATIM from the facade contract
(`refusal-wasm/src/lib.rs`, №855), never redefined by this record:
`join` folds the MORE SEVERE cause (the lower №392 rank), `meet` the
LESS SEVERE (the higher rank), `verdict` is the plain fold (the
kernel folds it as `join`); a request with non-empty valid `reasons`
evaluates to `deny` carrying the folded code (`code` = `cause` = the
folded word — the request ASSERTS refusal causes); an empty
`reasons` evaluates to `allow`; an unknown word, an unknown op or a
malformed request is the `error` verdict — the kernel's fail-closed
loud refusal (ADR-0204 §6: no new codes).

### 2.2 The canonical serialization (the diff-comparable form)

The canonical serialization of a v1 artifact is the JCS discipline
(RFC 8785 — the canonical JSON the attest kernel carries in
`src/attest_bundle/jcs.rs`, №1144): object keys SORTED, no
insignificant whitespace, minimal string escaping, UTF-8. TWO
artifacts serialize canonically:

1. the policy document itself — a tool may normalize a policy to the
   canonical form; it is the diff-comparable input of the №1178
   drill;
2. the verdict REPORT every consumer emits — the cross-consumer
   byte-identity oracle (№1176/№1178). The report shape:

```text
{"aggregate":{"code":<word|null>,"verdict":"allow"|"deny"},
 "format":"refusal-policy-v1",
 "rows":[{"code":<word|null>,"expect":<word|null>,
          "expect_code":<word|null>,"name":<string>,"ok":<bool>,
          "op":"join"|"meet"|"verdict","reasons":[...],
          "verdict":"allow"|"deny"}]}
```

(the canonical bytes are the JCS form of this object; `rows` ride the
document order). `rows[].verdict` is the per-request verdict; under
the v1 fail-closed validation an `error` verdict is UNREACHABLE for a
validated document (§2.5 — the malformed inputs refuse BEFORE the
evaluation) — recorded honestly. `rows[].ok` = the expect contract
held (§2.3). The aggregate: `verdict` = deny if ANY row denies, else
allow; `code` = the ALGEBRA's join across the denying codes — ONE
aggregate join request through the same kernel, NEVER a local ranking
in the consumer (the №856 discipline verbatim); `code` is null
(empty) when the aggregate verdict is allow.

### 2.3 The expect contract

A request carrying `expect` and/or `expect_code` is CHECKED: the
row's `ok` is false when the verdict (respectively the code)
mismatches, and a run with any `ok: false` row FAILS with exit 1 —
the loud refusal of the step (the №856 semantics verbatim, now
normative). A request without an expectation is reported only.
`expect: "error"` stays in the closed vocabulary (the №856 base);
under the v1 validation an `error` verdict is unreachable for a valid
document (§2.5), so such a row can only ever mismatch — recorded
honestly, not silenced.

### 2.4 The consumer contract

A v1 consumer (the CLI №1175, the battery runner №1176, the Action
№1177):

- validates the document BEFORE the evaluation (§2.5) — ONE
  validation point, no duplicates;
- evaluates through the SAME algebra kernel (calls, no copies —
  `src/refusal_algebra.rs` via the crate for the native CLI, via the
  `#[path]`-seam facade for wasm);
- emits the canonical report (§2.2);
- exits 0 only when every row is ok and nothing refused; exits 1 on
  ANY refusal (a malformed input, an expect mismatch, an error
  verdict) with the refusal named on the error channel; exits 2 on a
  usage error (the №856 form).

### 2.5 The fail-closed table

Every malformed input refuses LOUDLY BEFORE the evaluation. The
refusal carries the verdict class `error` — one of the CLOSED
three-word response vocabulary (`allow`/`deny`/`error`, the facade
response form) — and names the violated norm's SPEC SECTION on the
error channel; the consumer exits 1. No new vocabulary word is
invented anywhere: the CAUSE vocabulary of any deny stays the frozen
14 (№385/№392 — ADR-0204 §6 verbatim); the validation layer speaks
the spec-section names, not new codes.

| Input defect | Verdict class | The refusal names | Exit |
|---|---|---|---|
| the document is not parseable JSON | `error` | §2.1 (the policy document) | 1 |
| `requests` missing / not an array / empty (the №856 consumer refuses: "the policy carries no requests") | `error` | §2.1 (the policy document) | 1 |
| a top-level field beyond `requests` | `error` | §2.1 (the policy document) | 1 |
| a request key beyond the five; `op` missing or outside `join`\|`meet`\|`verdict` | `error` | §2.1 (the request object) | 1 |
| a `reasons` entry that is not a string or is outside the frozen 14 | `error` | §2.1 (reasons — the frozen vocabulary) | 1 |
| `name` not a string; `expect` outside `deny`\|`allow`\|`error`; `expect_code` outside the frozen 14 | `error` | §2.1 (the request object) | 1 |
| an `error` verdict observed from the kernel on a VALIDATED document (unreachable by construction — fails loudly if ever observed) | `error` | §2.5 (the fail-closed table) | 1 |

The v1 tightening is honest and narrow: a malformed input that today
MAY pass quietly (an error-verdict row without `expect` exits 0
through `runPolicy`) refuses with exit 1 under v1; a VALID document
evaluates exactly as №856 does today — zero behavior change for
valid inputs. SILENT PASS is excluded: no defect reaches the report
as a green row.

### 2.6 The consumer surfaces (№1175–№1177)

- the CLI `mlog sema policy <file>` (№1175) — the NATIVE evaluator:
  the same kernel, the canonical report, the fail-closed table; the
  surface registry row flips live in the same PR;
- the battery `conformance/refusal-policy` (№1176) — the N2 set with
  the cross-consumer byte-identity oracle (§4);
- the Action's v1 pre-evaluation validation (№1177) — ONE place:
  `validatePolicyV1` in `refusal-wasm/consume.mjs` (the ONE consumer
  implementation the Action drives — the single point, no duplicates;
  an ADDITION to the file, not a rewrite); the honest limit of the
  Action's header stays verbatim.

## §3. The parents are consumed by reference — what this record does NOT redefine

- The algebra kernel (`src/refusal_algebra.rs`) is not rewritten,
  renamed or re-versioned — join/meet/verdict over the frozen 14 stay
  where they are (№854); the format CALLS the kernel, it never
  re-implements the lattice.
- The facade (`refusal-wasm/`) is not rewritten — `loadFacade` and
  `runPolicy` are consumed as they are; the №1177 validation EXTENDS
  `consume.mjs` with the pre-check (an addition at the single point,
  not a rewrite); `smoke.mjs` untouched.
- `action.yml` is not rewritten (its contract slot is №1177 — the
  description reference to the spec is link-not-duplicate, №676-D3).
- The frozen vocabulary stays frozen (№385/№392; ADR-0204 §6) —
  §2.5 invents no words; extending either vocabulary is a
  semantics-change naryad with the owner's gate.
- The machine fact is untouched by THIS record: `SEMA_EXTERNAL`
  keeps the gate_035 floor 1 only-up (№857); the 3→4 move is №1175's
  same-PR fact+checker (the №735 form, the №863 «the floors follow
  the fact» образец) — the floor file is never edited.
- The topic-7 spec (`docs/spec/refusal-algebra.md`, S-RA-001/002,
  №858) is not rewritten — the refusal SURFACE record stays; this
  format records the FILE contract above it.

## §4. The consumption contracts — what №1175–№1179 land

| Naryad | Lands | The contract point |
|---|---|---|
| №1175 | the CLI `mlog sema policy <file>` — the native evaluator (the canonical report, the fail-closed table); `SEMA_EXTERNAL` 3→4 same-PR (the fact + the checker) | §2.2, §2.4, §2.5 |
| №1176 | conformance/refusal-policy — the N2 battery, the oracle = cross-consumer byte-identity (the CLI ↔ the facade) | §2.2, §2.5 |
| №1177 | the Action policy-check consumes v1 — `validatePolicyV1` (the ONE pre-evaluation point), the dogfood on a spec-conformant policy, the spec references | §2.1, §2.5, §2.6 |
| №1178 | the blocking CI refusal-surface-drill — the golden policy through BOTH consumers → the empty diff → the fail-closed negative → the repro commands green | §2.2, §2.5 |
| №1179 | the post-wave docs-sync (REALITY §6.92, PLAN-SUMMARY, the wave fact, honest boundaries) — strictly last | the docs-sync convention |

## §5. Honest limits — what this record is NOT

- **The format describes the evaluation of DATA, not the running of
  the language** — the honest limit of the №856 Action verbatim: a
  policy is evaluated THROUGH the algebra; nothing here compiles or
  executes METALOGOS.
- **The algebra is not IO** (ADR-0204 §3/§6 verbatim) — the format
  adds no IO: the consumers read the policy file and emit the report;
  the kernel observes nothing.
- **The Ledger stays outside** — the report is not a Ledger record;
  what the HOST did with the verdicts is the host's accounting
  (ADR-0167 §3.4 posture).
- **No new codes, ever** — the frozen 14-word vocabulary and the
  frozen №385/ADR-0169 code set are untouched; §2.5 speaks the closed
  response vocabulary and the spec-section names only. Extending
  either vocabulary is a semantics-change naryad with the owner's
  gate.
- **The canonical form is a discipline, not a proof** — the
  byte-identity of the cross-consumer report is PROVEN by the battery
  (№1176) and pinned green permanently by the drill (№1178); this
  record defines the form, it does not assert the parity (the parity
  by construction is not checked constantly until №1178 — the wave's
  own honest gap).
- **The v1 tightening is behavior-changing for malformed inputs
  ONLY** — §2.5 records it; valid policies keep the exact №856
  behavior; the change direction is fail-closed (quiet report → loud
  refusal), never the reverse.
- **Publication is not adoption** — publishing the facade (npm/crate)
  or the Action (Marketplace) is the owner's act; `SEMA_EXTERNAL`
  counts live artifacts on main, not downloads (№857 posture
  verbatim).
- **The plan-word drift is recorded honestly** — the wave letter is
  W-I in December sequencing while the registry §23 line 8F-1·C6
  reads «W-C» (the ADR-0244 §6 drift precedent); the ADR number takes
  the next free booking 0248 (0247 is taken by №1168).

## §6. Acceptance

Proposed now. The Acceptance flips at the owner's word (the
ADR-0242…0247 pattern) after the production check of the wave: the
№1175 CLI (the canonical report, the fail-closed refusals with the
named sections), the №1176 battery (the cross-consumer
byte-identity), the №1177 dogfood, the №1178 drill — each closed with
its machine evidence.
