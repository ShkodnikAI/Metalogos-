# The Refusal Policy Format — the Consumption Contract of the Portable Refusal Algebra (niche C6)

**Status: Proposed standard — ниша C6, формат v0.1 (2026-12-31).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
VERSIONED consumption contract over the Portable Refusal Algebra —
what a refusal-policy FILE is, how the consumers evaluate it, what
they emit and what they refuse. The algebra itself — the lattice, the
frozen 14-word vocabulary, the honest limits — lives in
[ADR-0204](../adr/0204-portable-refusal-algebra.md) and
[refusal-algebra.md](refusal-algebra.md) (topic 7): referenced, never
redefined. The contract record is
[ADR-0248](../adr/0248-refusal-policy-format.md) (№1174, волна W-I);
the de-facto form the `policy-check` Action (№856) and the facade
consumer (`refusal-wasm/consume.mjs`, №855) hold today is accepted as
the v1 BASE — nothing valid changes its behavior.

## The policy document (format v1)

A refusal policy is a UTF-8 JSON document of the form:

```text
{"requests":[{"name"?, "op", "reasons", "expect"?, "expect_code"?}]}
```

- `requests` — a NON-EMPTY array; the document carries no other
top-level field (the object is CLOSED).
- Every request object is CLOSED — exactly the five keys:

| field | type | closed vocabulary | meaning |
|---|---|---|---|
| `name` | string, optional | — | the human label of the row; the composed fallback is `op(reason1,reason2,...)` (the №856 form verbatim) |
| `op` | string, mandatory | `join` \| `meet` \| `verdict` | the lattice operation over the asserted causes |
| `reasons` | array of strings, mandatory | the FROZEN 14-word vocabulary (`DENY_REASONS`, №392; case-sensitive) | the refusal causes the request asserts; duplicates are legal (the lattice is idempotent); an EMPTY array is legal and evaluates to `allow` (the kernel semantic, №855) |
| `expect` | string, optional | `deny` \| `allow` \| `error` | the expected verdict — the row is CHECKED when present |
| `expect_code` | string, optional | one frozen word | the expected code — the row is CHECKED when present |

An example (the canonical form, §The canonical serialization):

```text
{"requests":[{"expect":"deny","expect_code":"SECRET_EGRESS_NETWORK","name":"egress-join","op":"join","reasons":["SECRET_EGRESS_NETWORK","PII_EGRESS_NETWORK"]},{"name":"empty-is-allow","op":"verdict","reasons":[]},{"expect":"deny","expect_code":"HTML_INJECTION","name":"sink-meet","op":"meet","reasons":["SINK_CLEARANCE","HTML_INJECTION"]}]}
```

## The evaluation semantics (the kernel, verbatim)

The consumers evaluate every request through the SAME algebra kernel
(`src/refusal_algebra.rs`, №854 — called, never re-implemented; the
facade compiles it verbatim via the `#[path]` seam, №855). The
semantics below are the facade's JSON contract recorded as written
(`refusal-wasm/src/lib.rs`) — the spec does not redefine them:

- `join` folds the MORE SEVERE cause (the lower №392 rank wins);
- `meet` folds the LESS SEVERE cause (the higher №392 rank wins);
- `verdict` is the plain fold over the asserted causes — the kernel
  folds it as `join` (the dominant cause of the asserted denial);
- a request with a NON-EMPTY valid `reasons` always evaluates to
  `deny` carrying the folded code (the request ASSERTS refusal
  causes; `code` = `cause` = the folded word);
- an EMPTY `reasons` evaluates to `allow` (the bottom element);
- an unknown word, an unknown op or a malformed request is the
  `error` verdict — the kernel's fail-closed loud refusal
  (ADR-0204 §6: no new codes).

The example above evaluates to: row 1 `deny` /
`SECRET_EGRESS_NETWORK` (rank 5 dominates rank 6), row 2 `allow`,
row 3 `deny` / `HTML_INJECTION` (rank 11 is the less severe of
ranks 10/11).

## The aggregate (verdict + code)

- `verdict` = `deny` if ANY request denies, else `allow`;
- `code` = the ALGEBRA's join across the DENYING codes — one
  aggregate join request through the same kernel, NEVER a local
  ranking in the consumer (the №856 discipline verbatim);
- `code` is empty (`null`) when the aggregate verdict is `allow`.

The example evaluates to the aggregate `deny` /
`SECRET_EGRESS_NETWORK`.

## The expect contract

A request carrying `expect` and/or `expect_code` is CHECKED; the
row's `ok` is false on a mismatch, and a run with any `ok: false` row
FAILS with exit 1 — the loud refusal of the step (the №856 semantics
verbatim, now normative). A request without an expectation is
reported only. `expect: "error"` stays in the closed vocabulary (the
№856 base); under the v1 validation an `error` verdict is unreachable
for a valid document (§The fail-closed table), so such a row can only
ever mismatch — recorded honestly, not silenced.

## The canonical serialization

The canonical serialization of a v1 artifact is the JCS discipline
(RFC 8785 — the canonical JSON the attest kernel carries in
`src/attest_bundle/jcs.rs`, №1144): object keys sorted, no
insignificant whitespace, minimal string escaping, UTF-8. TWO
artifacts serialize canonically:

1. the policy document itself — the diff-comparable input of the
   №1178 drill;
2. the verdict REPORT every consumer emits — the cross-consumer
   byte-identity oracle (№1176/№1178). The report shape (one object;
   `rows` in the document order; each row carries the request and its
   verdict):

```text
{"aggregate":{"code":"SECRET_EGRESS_NETWORK","verdict":"deny"},"format":"refusal-policy-v1","rows":[{"code":"SECRET_EGRESS_NETWORK","expect":"deny","expect_code":"SECRET_EGRESS_NETWORK","name":"egress-join","ok":true,"op":"join","reasons":["SECRET_EGRESS_NETWORK","PII_EGRESS_NETWORK"],"verdict":"deny"},{"code":null,"expect":null,"expect_code":null,"name":"empty-is-allow","ok":true,"op":"verdict","reasons":[],"verdict":"allow"},{"code":"HTML_INJECTION","expect":"deny","expect_code":"HTML_INJECTION","name":"sink-meet","ok":true,"op":"meet","reasons":["SINK_CLEARANCE","HTML_INJECTION"],"verdict":"deny"}]}
```

`rows[].verdict` is the per-request verdict (`allow` | `deny`; an
`error` verdict never reaches the report — the malformed inputs
refuse BEFORE the evaluation). `rows[].ok` is the expect contract's
verdict for the row. The example above serializes to exactly this
report.

## The fail-closed table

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
| the document is not parseable JSON | `error` | §The policy document (format v1) | 1 |
| `requests` missing / not an array / empty (the №856 consumer refuses: "the policy carries no requests") | `error` | §The policy document (format v1) | 1 |
| a top-level field beyond `requests` | `error` | §The policy document (format v1) | 1 |
| a request key beyond the five; `op` missing or outside `join`\|`meet`\|`verdict` | `error` | §The policy document (format v1) | 1 |
| a `reasons` entry that is not a string or is outside the frozen 14 | `error` | §The policy document (format v1) — the frozen vocabulary | 1 |
| `name` not a string; `expect` outside `deny`\|`allow`\|`error`; `expect_code` outside the frozen 14 | `error` | §The policy document (format v1) | 1 |
| an `error` verdict observed from the kernel on a VALIDATED document (unreachable by construction — fails loudly if ever observed) | `error` | §The fail-closed table | 1 |

The v1 tightening is honest and narrow: a malformed input that today
MAY pass quietly (an `error`-verdict row without `expect` exits 0
through `runPolicy`) refuses with exit 1 under v1; a VALID document
evaluates exactly as №856 does today — zero behavior change for
valid inputs. SILENT PASS is excluded: no defect below reaches the
report as a green row.

## The consumer contract

A v1 consumer (the CLI №1175, the battery runner №1176, the Action
№1177):

- validates the document BEFORE the evaluation — ONE validation
  point, no duplicates;
- evaluates through the SAME algebra kernel (calls, no copies);
- emits the canonical report (§The canonical serialization);
- exits 0 only when every row is ok and nothing refused; exits 1 on
  ANY refusal (the fail-closed table, any expect mismatch) with the
  refusal named on the error channel; exits 2 on a usage error (the
  №856 form).

## The surface registry (v0.1 — the fact-checked claims, №735 form)

Every row is LIVE — the №1177 flip closed the v0.1 registry (every
promised surface exists in the tree);
`tests/spec_refusal_policy_check.rs` re-checks each row against the
live tree and refuses the drift (exit 1); a slot status in any row is
a loud failure (no open slots remain in v0.1).

| # | Claim (the surface) | Anchor | Status |
|---|---|---|---|
| 1 | the algebra kernel — the SSOT of join/meet/verdict over the frozen 14-word vocabulary | `src/refusal_algebra.rs` | live |
| 2 | the facade consumer module — the ONE host-side consumer implementation (`loadFacade`/`runPolicy`) | `refusal-wasm/consume.mjs` | live |
| 3 | the reusable Action over the algebra — the de-facto policy form this format versions | `action.yml` | live |
| 4 | the topic-7 record of the refusal SURFACE the format consumes | `docs/spec/refusal-algebra.md` | live |
| 5 | the machine fact of the niche (`SEMA_EXTERNAL`, the floor only-up) | `scripts/ci/gate_035_goals.txt` | live |
| 6 | the lattice laws pinned over the FULL 14×14 table | `tests/naryad_854_refusal_algebra.rs` | live |
| 7 | the native CLI evaluator of the policy format (the canonical report, the fail-closed table) | `metalogos-server/src/bin/mlog.rs::cmd_sema_policy` | live |
| 8 | the N2 battery of the policy format (the cross-consumer byte-identity oracle) | `conformance/refusal-policy/README.md` | live |
| 9 | the Action's v1 pre-evaluation validation (the ONE point) | `refusal-wasm/consume.mjs::validatePolicyV1` | live |

## Honest limits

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
  frozen №385/ADR-0169 code set are untouched; the fail-closed table
  speaks the closed response vocabulary and the spec-section names
  only. Extending either vocabulary is a semantics-change naryad with
  the owner's gate.
- **The canonical form is a discipline, not a proof** — the
  byte-identity of the cross-consumer report is PROVEN by the battery
  (№1176) and pinned green permanently by the drill (№1178); this
  page defines the form, it does not assert the parity.
- **Publication is not adoption** — publishing the facade (npm/crate)
  or the Action (Marketplace) is the owner's act; `SEMA_EXTERNAL`
  counts live artifacts on main, not downloads (№857).
- **The SEMA_EXTERNAL floor is only-up** — the 3→4 move is №1175's
  same-PR fact+checker (the №735 form); the floor 1 in
  `gate_035_goals.txt` is never edited.
