# conformance/refusal — the N2 conformance set of niche C6

**The spec under test:** [docs/spec/refusal-algebra.md](../../docs/spec/refusal-algebra.md)
— Topic 7, the Portable Refusal Algebra (normative per the №645
protocol; ADR-0204). **The set version:** v1 — **120 cases** (110
positive/boundary in `cases/`, 10 negative in `negative/`). The counter
is ONLY-UP: a case is added, never removed or merged away; a shrink is
a red (the runner asserts the recorded floor). The niche's ≥60 goal and
the plan's ≥50-per-set metric are both exceeded by this first battery.

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in the
YAML); the runner knows nothing outside the case files.

The case vocabulary rides the **consumption contract** the spec records
(§The portable surface): the JSON request
`{"op":"join"|"meet"|"verdict","reasons":[...]}` answered by
`{"verdict":"allow"}` / `{"verdict":"deny","code":...,"cause":...}` /
`{"verdict":"error","detail":...}` — the form the `refusal-wasm` facade
(№855) and the `policy-check` Action (№856) consume.

- **Positive/boundary** (`cases/*.yaml`): the deny verdict for every
  frozen word (the 14-word №392 vocabulary, one case each) and the
  empty-reasons allow; the join contract over 46 pairs (the MORE severe
  cause — the lower canonical index — carries the verdict); the meet
  contract over 20 pairs (the LESS severe cause); the four lattice laws
  sampled over the table (commutativity, associativity, idempotence,
  absorption — the FULL 14×14 machine proof lives in
  `tests/naryad_854_refusal_algebra.rs`); the html-lane protocol swings
  (the llm/user-input/plain sources against the sink question and the
  binding walk — the ONE walk of the lane, `src/html_label.rs`).
- **Negative** (`negative/*.yaml`): the unknown vocabulary word (the
  closed-set rule — the contract answers error, never an invented
  code), the op outside the contract vocabulary, the non-array reasons,
  the severity conflations (join ≠ the less severe; meet ≠ the more
  severe; the legacy word does not dominate the core), the invented
  code claim (the verdict carries the frozen code), and the html-lane
  misreadings (an untrusted source claimed safe at the sink; a plain
  value claimed untrusted).

## How to run

```bash
cargo test --test conformance_refusal
```

The runner reads `conformance/refusal/{cases,negative}/*.yaml`,
evaluates the contract against the KERNEL ITSELF
(`src/refusal_algebra.rs` — the dependency-free SSOT the facade
compiles verbatim via the `#[path]` seam) and the html-lane label
predicates, and fails loudly on the first divergence class, listing
every failed case. A contract divergence goes red here before any
facade build.

## The case schema

```yaml
id: refusal-1046-join-dominant
spec_norm: "docs/spec/refusal-algebra.md §The portable surface — the consumption contract (ADR-0204 §2–§5)"
op: join
request: {"op": "join", "reasons": ["VOICE_EGRESS_UNCONSENTED", "SECRET_LEAK"]}
expect:
  verdict: ok          # the case-level verdict: the format answers as the case expects
  answer: deny         # the CONTRACT response form (the contract ops)
  code: VOICE_EGRESS_UNCONSENTED
  cause: VOICE_EGRESS_UNCONSENTED
```

- `id` — `refusal-<NNN>-<slug>` (positive) or `refusal-neg-<NNN>-<slug>`
  (negative); the numbering is the case's identity inside the set.
- `spec_norm` — the cited norm of the spec under test (YAML-ONLY: the
  runner never reads it; the citation is the case's contract anchor).
- `op` — the closed vocabulary: the contract ops `verdict`, `join`,
  `meet` (the request rides the consumption contract's JSON form); the
  negative claim forms `contract_request`, `contract_claim_join`,
  `contract_claim_meet`, `contract_claim_code`, `html_claim_untrusted`;
  the lattice laws `law_commutative`, `law_associative`,
  `law_idempotent`, `law_absorption`; the html-lane ops
  `html_source_untrusted`, `html_binding_flow`.
- `expect.verdict` — `ok` (the format answers as the case expects) or
  `error` (the claim MUST be refused; a silent pass is the runner's
  failure). `expect.answer` — the contract's own response form for the
  contract ops.

## Honest boundary

The set tests the FORMAT (the spec), not the quality of the reference
implementation: a battery pass means «behaves like the spec on these
inputs», nothing stronger. **The SARIF-export case family from the
issue text is intentionally absent**: no live SARIF export seam exists
in the reference implementation (the word appears only in
docs/spec/compliance-evidence.md prose) — pinning a non-existent
surface would be an invention, and building one would leave the
NO-DRIFT domain (a tests naryad does not grow surfaces). The external
realization conformance run is the year-scale N2 metric, not part of
this naryad; the machine line in metrics.md is a separate owner
decision — gen_metrics is untouched. The Ledger stays outside (the
kernel computes verdicts; the Ledger records what the HOST did with
them — ADR-0167 §3.4).
