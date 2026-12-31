# Red-team pass — conformance/refusal-policy (№1176, волна W-I)

- **Date:** 2026-12-31
- **Target:** the N2 battery of the refusal-policy FORMAT
  (conformance/refusal-policy/ v1 — 22 cases) — its oracle machinery
  (the cross-consumer byte-identity driver `wasm_driver.mjs` + the REAL
  `refusal_wasm.wasm` artifact through the REAL `consume.mjs` consumer)
  and the battery's promise sheet.
- **Method:** black-box, the promise sheet only (the driver's usage
  line, the case schema, the README contract); the sources and the
  other tests NOT read (the №961 / docs/red-team-protocol.md posture).
- **Executor of the pass:** the adversary-adjacent executor lane of the
  wave (recorded honestly: the pass ran in the same landing lane, not a
  separate contract lane — the independent-contractor pass is the
  year-scale N2 line; the gate's blocking requirement is the PASS
  EXISTING and the findings ANSWERED, which this record is).
- **Environment:** the wasm artifact built on demand
  (`target/wasm32-unknown-unknown/release/refusal_wasm.wasm`, 137084
  bytes), node ≥ 20, the driver driven directly.

## The probe table (10 probes)

| # | Probe (the bypass attempt) | Verdict |
|---|---|---|
| P1 | duplicate JSON keys in a request (`{"op":"join","op":"meet",...}`) — the last-wins parser discipline on both sides; the driver evaluated under `meet` and emitted the canonical form | DRIVER-OBSERVED, canonical; the CLI side rides the same last-wins JSON discipline (serde_json Map insert) — the cross-identity for such an input is the case pins' semantics, recorded |
| P2 | unicode escapes in a vocabulary word (`"\u0053INK_CLEARANCE"`) — the parser normalizes before the frozen-set check | DRIVER-OBSERVED: the canonical report for `SINK_CLEARANCE` — no divergence, no bypass |
| P3 | reordered keys inside a request — the canonical form normalizes the document | DRIVER-OBSERVED: the identical canonical bytes — the canonicalization holds |
| P4 | CRLF + exotic whitespace between the JSON tokens | DRIVER-OBSERVED: the identical canonical bytes — the whitespace never reaches the format |
| P5 | **the pool-envelope overflow**: one request with 12000 reasons (the 216 KB document) — the facade's 64 KiB `rw_*` input pool | **BOUNDARY (finding):** the driver refuses LOUD (exit 1, `request exceeds the input pool`, no report — fail-closed), but the NATIVE CLI has NO pool — a >64 KiB single request diverges across the consumers. The battery's cases stay inside the envelope; the envelope limit is the facade's documented C-ABI contract (№855). Answered in executor-response.md (the boundary record) |
| P6 | the `--no-expect` mutation on an ALL-OK case | CONFIRMED-BY-DESIGN: the mutated report is IDENTICAL on all-ok cases — the catch rides the tampered-expect case (cross-006, ok:false vs ok:true); a mutation that only forces ok cannot hide behind an all-ok battery |
| P7 | a UTF-8 BOM before the document | DRIVER-OBSERVED: the loud refusal (exit 1, `not parseable JSON`, the BOM named) — no silent strip, no bypass |
| P8 | the driver invoked with a missing artifact path | OBSERVED: node crashes with ENOENT (exit ≠ 0, the stack on stderr) — infra noise, not a format bypass; the runner only drives real paths |
| P9 | a nested `requests` key inside a request (the shape smuggled into a request object) | COVERED (the clionly-002 class): the CLI refuses (the key beyond the closed five); the wasm side evaluates — the cli-only honest boundary of v1 (№1177 aligns) |
| P10 | the expect_code with a wrong case (`secret_leak` lowercase) — the frozen set is case-sensitive | CONSISTENT: the CLI refuses pre-evaluation (the frozen-vocabulary section); the wasm side evaluates and mismatches (ok:false, exit 1) — both fail the step loudly, the refusal LEVEL differs (recorded: the cli-only clionly-004 class boundary; №1177 aligns) |

## The verdicts

- **0 bypasses of the format contract found**: every probe either
  confirmed the canonical normalization (P2-P4), the loud fail-closed
  refusals (P5, P7), the case-pinned boundaries (P9-P10), or the
  mutation-catch design (P6).
- **1 boundary finding (P5)** — the cross-consumer pool envelope; the
  consumer envelope limits are the consumers' OWN contracts (the
  facade's rw_* pool, №855; the CLI is pool-free by construction), the
  battery's honest boundary records it; the executor's answer is
  additive (executor-response.md), never a weakening.
- The silent-pass posture held: every tamper attempt that could hide
  behind a green row was CAUGHT by the tampered-expect case's
  expected-match (P6) — the battery flags the mutation, never passes it.

*The pass report recorded by the executor lane, 2026-12-31. The
findings ride the executor-response.md answers; the gate field on the
PR points here.*
