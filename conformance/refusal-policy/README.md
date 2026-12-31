# conformance/refusal-policy — the N2 battery of the policy format

**The spec under test:** [docs/spec/refusal-policy.md](../../docs/spec/refusal-policy.md)
v0.1 — the versioned consumption contract of the Portable Refusal
Algebra (niche C6, [ADR-0248](../../docs/adr/0248-refusal-policy-format.md):
the policy document v1, the kernel semantics verbatim from the №855
facade contract, the canonical JCS serialization, the expect contract,
the fail-closed table).
**The set version:** v1 — **22 cases** (12 positive/boundary in
`cases/`, 10 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor). The plan's ≥50-per-set metric is the
year-scale N2 line, not this first battery.

## The oracle — the cross-consumer byte-identity (№645 applied)

Every positive case is evaluated by BOTH live consumers and the
verdict reports must be **BYTE-IDENTICAL**, then — a match against the
case's expected canonical report:

1. **the native CLI** `mlog sema policy <file> --json` (№1175 — the
   REAL binary, the on-demand build seam of the C12 registry battery);
2. **the wasm facade** — the REAL `refusal_wasm.wasm` artifact (the
   on-demand `cargo build -p refusal-wasm --target
   wasm32-unknown-unknown --release`) driven through the REAL consumer
   module [refusal-wasm/consume.mjs](../../refusal-wasm/consume.mjs)
   (`loadFacade`/`runPolicy` — the ONE consumer implementation the
   Action №856 drives) via the battery driver
   [wasm_driver.mjs](wasm_driver.mjs) (node).

The parity by construction (ONE `src/refusal_algebra.rs` through the
`#[path]` seam, №855) becomes a continuously CHECKED fact here; the
blocking CI drill №1178 pins the same parity as the contract on the
live tree. The runner: `tests/conformance_refusal-policy.rs`.

## What «conforms» means here

The cases carry their own expectations (`expect:` in the YAML — the
exit code, the exact canonical report bytes, the refusal needles); the
runner knows nothing outside the case files. A silent pass of a
negative is the RUNNER'S failure, reported as `SILENT PASS`.

- **Positive/boundary** (`cases/*.yaml`, `kind: cross`): the kernel
  semantics pinned over BOTH consumers — `join` folds the MORE severe
  cause (the lower №392 rank), `meet` the LESS severe, `verdict` the
  plain fold, an EMPTY reasons list is `allow` (the №855 contract
  verbatim), duplicates are idempotent, the composed name fallback
  `op(reason1,reason2,...)` (the №856 form), the expect contract
  (`ok:true` rows, exit 0) and its loud mismatch (`ok:false`, exit 1,
  the report still on stdout — the `expect:"error"` row can only ever
  mismatch under v1, recorded honestly), the aggregate verdict+code
  computed BY the algebra (the join across the denying codes — rank 5
  dominates 10 and 11; empty at allow).
- **Negatives** (`negative/`):
  - `kind: cross-refusal` — BOTH consumers refuse (exit 1, no report,
    the class named): the malformed JSON, the unknown vocabulary word
    (the kernel is CLOSED — ADR-0204 §6), the unknown op, the
    non-string reasons entry, the empty document (the №856 consumer
    refuses: «the policy carries no requests»);
  - `kind: cross` with `exit: 1` — the tampered expect (allow over a
    deny row): the step fails on BOTH consumers while the canonical
    report (ok:false) rides stdout;
  - `kind: cli-only` — the fail-closed classes the wasm consumer does
    NOT validate today (a top-level field beyond `requests`, a request
    key beyond the closed five, the expect outside deny|allow|error,
    the expect_code outside the frozen 14): the CLI refuses with the
    violated norm's SPEC SECTION; **the wasm side gains its v1
    pre-evaluation validation in №1177** (`validatePolicyV1`, the ONE
    point) and the cli-only cases promote to cross IN THE SAME CHANGE
    (only-up, v2). Recorded honestly, not silenced — the v1 contract's
    own boundary.

## The mutation probe (the №1170 posture — SILENT PASS excluded)

[scripts/mutate_n1176.sh](../../scripts/mutate_n1176.sh) patches the
REAL consumer module so the expect check is DISABLED, re-runs the
tampered-expect case through the driver and asserts the produced
report DIFFERS from the case's expected canonical form — a consumer
that ignores the expect contract is FLAGGED by the battery, never
passed silently. The runner carries the same probe as a test
(`the_mutation_probe_disabling_expect_is_caught`) over the driver's
documented `--no-expect` mutation.

## Honest boundaries

- The battery checks the FORMAT and the consumer seams, NOT the
  correctness of the language's refusal decisions — the kernel's own
  laws ride `tests/naryad_854_refusal_algebra.rs` (the №854 14×14
  proof) and the topic-7 S-RA pairs (№858).
- The refusal NEEDLES differ between the consumers today (the CLI
  names the spec section per the fail-closed table; the wasm driver
  surfaces the kernel detail) — the case YAML pins each consumer's own
  needle; №1177 aligns the wasm side to the spec-section form and the
  pins tighten (only-up).
- The vocabulary is the FROZEN 14 (№385/№392) — no case invents a
  code; extending it is a semantics-change naryad with the owner's
  gate.
- **The cross-consumer envelope** (the red-team-2026-12-31-n1176 P5
  boundary): the battery's cases stay inside the facade's documented
  64 KiB per-request input pool (`rw_pool_len` = 65536, №855 — the
  overflow refuses LOUD on the wasm side: exit 1, no report); the
  native CLI is pool-free by construction — a >64 KiB single request
  diverges across the consumers BY ENVELOPE, not by format. The
  envelope limit is each consumer's OWN contract, recorded here, not a
  case.
- **The mutation tripwire** (the P6 posture): `--no-expect` on an
  all-ok battery is invisible BY DESIGN — the catch rides the
  tampered-expect case (cross-006: the honest ok:false vs the mutated
  ok:true) and the runner's dedicated probe test; an all-ok battery
  cannot distinguish a consumer that checks expects from one that
  does not.
- **The refusal LEVEL** (the P9/P10 posture): on the cli-only classes
  the CLI refuses PRE-evaluation (the spec-section name) while the
  wasm side evaluates and mismatches at the check level — BOTH fail
  the step loudly; №1177 aligns the wasm side to the spec-section form
  and the pins tighten in the same change (only-up).
