# conformance/grant — the N2 conformance set of niche C2

**The spec under test:** [docs/spec/capability-grant.md](../../docs/spec/capability-grant.md)
— the niche-C2 Proposed standard, format v0.1 (2026-12-12) (the
capability token + the grant algebra: issue / subgrant / revoke / use;
ADR-0203 over ADR-0155). **The set version:** v1 — **35 cases** (20
positive/boundary in `cases/`, 15 negative in `negative/`). The
counter is ONLY-UP: a case is added, never removed or merged away; a
shrink is a red (the runner asserts the recorded floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the class DSL (`once` / `n`
  / `unlimited` — the closed vocabulary), the single consumption point
  (the once-consume, the metered quota, the copyable unlimited), the
  attenuation law (the scope narrowing, the quota conservation debit,
  the TTL bound, the linear transfer of a Once parent), the scope
  algebra (the wildcard covers, the shorter scope narrows, the
  case-insensitive segments), the capability gate (the named standard
  baseline; the covering grant that AUTHORIZES AND CONSUMES one use),
  the typed token view (`state_view` over the ledger row, the
  non-serializable `mint_view` roundtrip, the dead `[GRANT]` marker),
  and the Ledger journaling (issued/used/revoked events per row).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the empty
  scope at issue, the unknown class word, `GRANT_EXPIRED` (the ttl-0
  grant expires on arrival), `GRANT_REUSED` (the once replay and the
  amplification oracle — a second child from a consumed Once parent),
  `GRANT_EXHAUSTED` (the budget exceeded), `GRANT_ESCALATION` (the
  scope widening, the extra segment, the TTL outliving, the class
  power raising, the quota over-debit), `GRANT_REVOKED` (the cascading
  revocation — the descendant never revives; the re-revoke is legal
  and moves 0), `GRANT_MISSING` (the fabricated handle and the serde
  tombstone — a forged token has no ledger row, serialization cannot
  revive power), and `IRREVERSIBLE_NO_GRANT` (the gate refusal before
  the action).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «signature forgery / expiry / budget / nonce reuse».
The spec v0.1 fixes the honest contours (§The refusal set, §Honest
limits): the token carries NO signature and NO nonce — the replay
protection IS the once-linearity + the quota metering + the ledger row
identity, and the forgery contour is the token-vs-ledger binding (the
ledger is the truth; a forged handle or a serialized tombstone
refuses). The battery tests THOSE contours; the Ed25519 ledger chain
is the C8 forensic contour (ADR-0210).

## The attenuation direction (what «narrower» means in the algebra)

`scope_attenuates(parent, child)` is true only when the child scope is
a PREFIX of the parent's colon segments — the child is SHORTER (a
shorter scope covers fewer actions: it matches no action path with
more segments), or a parent `*` segment narrows to one concrete
segment (`mcp:* → mcp:mail.send`). A child scope LONGER than the
parent (a longer path) is by law an ESCALATION — the first battery
draft had eight cases that added a `.narrow` segment and CI refused
every one of them; the fix is in the cases, never in the algebra.

## How to run

```bash
cargo test --test conformance_grant
```

The runner reads `conformance/grant/{cases,negative}/*.yaml`, drives
the reference implementation (the library verb layer —
`grants::issue/subgrant/revoke/grant_use` + the
`capability::authorize_call` choke point), and fails loudly on the
first divergence class, listing every failed case.

## The case schema

```yaml
id: grant-005-use-once-consumes       # the stable case id
spec_norm: "docs/spec/capability-grant.md v0.1 §The verb vocabulary"
op: issue_use                         # the scenario the runner performs
scope: c2-once:action                 # the grant scope (unique per case)
ttl: 60                               # seconds; 0 = expires on arrival
class: once                           # once | n | unlimited (uses: for n)
uses: 0
steps: ["ok", "error:GRANT_REUSED"]   # use_sequence: the per-use plan
parent_: … / child_: …                # the subgrant/cascade scenarios
expect:
  verdict: ok | error                 # error = the refusal is the contract
  stage: use                          # where the verdict applies
  code: "GRANT_REUSED"                # the pinned typed refusal class
  contains: "linear"                  # a substring of the refusal text
  remaining: 0                        # the ledger state asserts
  state: consumed
  events: 2                           # the grant_events count (exact)
  revoked_count: 2                    # the cascade width
  gate_remaining: 1                   # the gate consumption assert
  attenuates: true                    # the scope algebra asserts
  covers: false
  opaque_marker: true                 # the [GRANT] dead-marker opacity
```

Ops: `issue`, `class_dsl`, `issue_use`, `use_sequence`, `subgrant`,
`subgrant_twice`, `revoke_cascade`, `forged_handle`, `serde_tombstone`,
`scope_algebra`, `authorize_gate` (modes: baseline / granted /
refused), `state_view`, `mint_view`, `ledger_events`.

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of the
  implementation — the implementation's own suite lives in
  `tests/naryad_390_grants.rs` (the ADR-0155 contract, the TW/VM
  parity, the compile-time Once linearity).
- The reference implementation is the LIBRARY verb layer. The
  `mlog grant …` CLI named in the issue does NOT exist on main — the
  spec marks it ABSENT (the N3 line owns the offline verifier binary)
  — the set drives the library verbs.
- The grant ledger is an in-process SQLite store, fresh per process —
  the cases are self-contained and namespace their scopes
  (`c2-…`) so the battery is order-independent.
- The Ed25519 prev-hash ledger chain, the key rotation and the public
  verifier are the C8/N3 contours — outside this battery.
- The plan's ≥50-cases-per-set metric: this first battery records 35
  (the issue's own target); the counter grows with the niche, never
  shrinks. An external implementation passing this battery is the
  plan's year-scale N2 metric (≥1 per year) — outside this naryad.
