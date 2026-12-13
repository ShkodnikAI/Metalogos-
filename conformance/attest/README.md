# conformance/attest — the N2 conformance set of niche C1

**The spec under test:** [docs/spec/compliance-evidence.md](../../docs/spec/compliance-evidence.md)
— «Proposed standard — ниша C1, формат v0.1 (2026-12-12)» (the
attestation-bundle format + the rule-mapping registry; ADR-0206).
**The set version:** v1 — **40 cases** (20 positive/boundary in
`cases/`, 20 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`, `expect.verdict: ok`): the
  mandatory bundle fields, the determinism (the byte-identity of two
  compilations + the row sort), the package digest stamp, the window
  boundaries (the exclusive expiry, the no-window `ttl: 0` form), the
  lifecycle (a `revoked` row STAYS in the bundle), the digest bindings
  (subject/row), the six closed evidence kinds, the parser round-trip,
  and the consumer's mapping verdicts (COVERED for the six mapped
  families).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  constructor refusals (the empty carrier fields, the non-hex digest,
  the dangling parent), the v1 line contract (a space / a real line
  break inside a field value), the evidence mismatch at compile (the
  map never lies), the package tamper (the stamp diverges), the row
  re-digest tamper, `UNMAPPED_RULE` for unmapped claims (including the
  honest case of a LIVE claim family with no mapping row), the window
  denials, and the garbage parser refusal.

## How to run

```bash
cargo test --test conformance_attest
```

The runner reads `conformance/attest/{cases,negative}/*.yaml`, drives
the reference implementation (the C1 compliance kernel —
`src/compliance.rs` + `src/compliance_pack.rs`), and fails loudly on
the first divergence class, listing every failed case.

## The case schema

```yaml
id: attest-001-single-row-compiles     # the stable case id
spec_norm: "docs/spec/compliance-evidence.md v0.1 §The bundle"  # the norm cited
op: compile                            # the operation the runner performs
now: 2000                              # the compile/verify moment
rows:                                  # the staged attestations
  - actor: office-machine
    subject: vocab-pin-sandbox
    parts: [frozen, SANDBOX_SENSITIVE_PATH]
    claim: vocabulary.frozen.SANDBOX_SENSITIVE_PATH
    kind: artifact                     # one of the six closed kinds
    reference: src/audit.rs
    digest: "<64-hex>"                 # the pinned evidence digest
    resolves: true                     # false = the dangling-parent negative
    live_digest: "<64-hex>"            # staged divergence (the mismatch negative)
    verifier: gen_metrics--check       # space-free — the v1 line contract
    issued_at: 1000
    ttl: 0                             # 0 = the no-window form
expect:
  verdict: ok | error                  # error = the refusal is the contract
  code: "<substring of the refusal>"   # the named divergence
  rows_total: 1
  rows_live: 1
  contains: "<substring of the payload>"
```

Ops: `issue`, `compile`, `determinism`, `package_digest` (with the
optional `mutate: {find, replace}` tamper), `row_digest_tamper`,
`verify` (needs `verify_now`), `revoke_and_verify` (the revocation
then the window check — the revoked row never revives),
`consumer_verdict` (needs `claim` —
the runner implements the spec's mapping table as the reference
consumer), `parse_row`, `parse_garbage` (needs `garbage`),
`revoke_and_compile`, `subject_digest_compare`, `row_digest_compare`.

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of the
  implementation — the implementation's own suites live in
  `tests/naryad_867_attestation_kernel.rs` (the kernel negative
  controls) and `tests/naryad_868_package.rs` (the double-run
  byte-identity).
- The reference implementation is the C1 compliance kernel. The C4
  `nn::attest` surface (`mlog attest`, №825) is a DIFFERENT domain —
  the Reflex distillation certificates — and is deliberately NOT
  driven here (the spec's own domain boundary, №832).
- The consumer's mapping registry (the six COVERED prefixes) is the
  spec's rule-mapping table read as code; an in-repo production
  consumer (the SARIF → bundle converter) is the N3 artifact — ABSENT
  — вне спеки v0.1.
- An external implementation passing this battery is the plan's N2
  year-scale metric (≥1 external implementation за год) — outside this
  naryad.
- The plan's ≥50-cases-per-set metric: this first battery records 40
  (the issue's own target); the counter grows with the niche, never
  shrinks.
