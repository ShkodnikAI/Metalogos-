# policy/ — the live policy packs of the jurisdiction kernel

**Status:** live (naryad №1160, issue #2458, wave W-F, P2 — the
dispatch gh#2461, the owner's verbatim word of 2026-12-29 recorded
there). **The contract:** [docs/spec/policy-pack.md](../spec/policy-pack.md)
v0.2 §The file-based pack document + [ADR-0245](../adr/0245-policy-packs.md)
§2.1. **The kernel:** `src/jurisdiction.rs` (the seed matrix, №886) +
`src/policy_pack.rs` (the №1159 loader).

## What lives here

| File | Jurisdiction | Rows | Digest (SHA-256, first 12) |
|---|---|---|---|
| `eu.pack` | `EU` | 2 | `8e53d962fd9d` |
| `ru.pack` | `RU` | 1 | `41ac637bff5a` |
| `us-ca.pack` | `US-CA` | 1 | `bbae2bbca147` |

Each pack is **DATA, never code** (ADR-0245 §2.1): the rows are the
seed-matrix rows of ONE jurisdiction materialized as files — the
canonical `\x1f`-joined six fields (`jurisdiction`, `carrier`,
`effect`, `norm_ref`, `checked_at`, `source`), followed by the
`digest=<64-hex>` line (the SHA-256 over the canonical serialization,
the №868 form). The rows are **byte-equal to the seed rows** — the
1:1 contract is machine-checked by
`tests/naryad_1160_policy_packs.rs` (per-row canonical digest
equality, matrix-digest equality of the pack-built vs seed-built
matrices, compiled-view equality) and by the conformance case
`policy-020-pack-seed-equivalence`; a divergence is a loud refusal,
never a silent rewrite.

## The composition (every norm = a real pointer + a verification date, KPI C10)

| Pack | Carrier | Effect | Norm pointer | Checked at | Source |
|---|---|---|---|---|---|
| `eu.pack` | `forget` | `allow` | GDPR (EU) 2016/679 Art. 17 | 2026-11-03 | `seed/wave-79 (№886)` |
| `eu.pack` | `http_post` | `limit` | GDPR (EU) 2016/679 Art. 5(1)(c) | 2026-11-03 | `seed/wave-79 (№886)` |
| `ru.pack` | `forget` | `allow` | 152-ФЗ «О персональных данных» ст. 21 | 2026-11-03 | `seed/wave-79 (№886)` |
| `us-ca.pack` | `forget` | `allow` | Cal. Civ. Code §1798.105 (CPRA) | 2026-11-03 | `seed/wave-79 (№886)` |

The legal TEXTS stay outside the repository — the packs carry
pointers and dates only (ADR-0209 §5 verbatim). The append-only
discipline rides the row: a changed rule is a NEW row that
supersedes, never a silent overwrite (ADR-0206 §2.2).

## The CI matrix (`policy-pack-matrix`, a blocking job)

`scripts/ci/policy_pack_matrix.sh` drives the №1159 flag form
(`mlog check --policy=<pack>`) over `policy/examples/`:

- **9 positive legs** — the three erasure examples
  (`erasure_query.mlog`, `erasure_days.mlog`, `erasure_tool.mlog`;
  the audited carrier `[forget]`) PASS under ALL THREE packs (the
  erasure `allow` every live pack carries);
- **3 coverage legs** — `minimisation_http_post.mlog` (the audited
  carrier `[http_post]`) PASSes under `eu.pack` (the data-minimisation
  `limit`) and LOUDLY REFUSES under `ru.pack` and `us-ca.pack` (the
  uncovered carrier — the №845 form, never an implicit allow). This
  is the plan's «jurisdictions ≥ 3 in the CI matrix» DoD on the LIVE
  packs; the `gate_040` floor (№888) is not touched by hand;
- **2 negative legs** — a digest-drifted pack (a norm-pointer edit
  with the stale digest) and a pack with an unknown jurisdiction code
  both REFUSE the run: fail-closed proven in CI, not only in tests.

## The GOV jurisdiction — the owner's action, prepared NOT executed

The plan-word «gov» does not invent the norms: no `gov` jurisdiction
exists on main (№1097), and adding one is an append-only matrix
transaction — seed rules with REAL norm pointers + verified dates +
the `gate_040` registry rows (both parts; the tamper-traps catch a
registry line without a live rule). **The decision, the pointers and
the verification dates are the owner's** (the naryad's owner-actions
block; the KPI C10 forbids a rule without its real pointer).
What №1160 prepares as candidates, machine facts only:

- candidate carriers — the irreversible sinks of
  `src/builtins_classification.rs` (`exec`, `git_push`, `delete_file`,
  `http_post_stream_open` — the classes the kernel's doc names,
  ADR-0209 §3);
- the candidate mapping frame — the neutral control vocabulary of
  ISO/IEC 42001 (the spec's external correspondence table);
- the mechanical path once the owner decides — append the seed rules
  to `src/jurisdiction.rs::seed_matrix` + append the `gate_040`
  registry rows (the `JURISDICTION_MATRIX` 3→4 only-up transaction),
  then append the new pack file `policy/gov.pack` with its rows.

Until that decision, the live set stays EU/RU/US-CA and the plan's
DoD «jurisdictions ≥ 3» is already satisfied by the three live packs.

## How to consume

```bash
# the semantic check under one pack (the №1159 flag form)
mlog check --policy=policy/eu.pack policy/examples/erasure_query.mlog

# the runtime jurisdiction gate (the pair; the deny/uncovered refuses the start)
mlog serve app.mlog --policy=policy/eu.pack --region=EU

# the built-in seed matrix instead of a file
mlog check --policy=code policy/examples/erasure_query.mlog
```

## Honest scope

- **Not legal advice, not a compliance verdict** — the packs are a
  configuration of limits: pointers, dates and effects; they cannot
  say «this is legal in X» (ADR-0209 §5; the plan's own frame is
  quoted verbatim in the spec's §Honest limits).
- **The packs mirror the seed, they do not replace it** — the seed
  matrix CODE DATA (№886) stays the kernel's SSOT; the packs are the
  loadable form of the same rows. The `code` reserved word and the
  packs assemble ONE matrix; conflicts resolve strictest-wins.
- **GOV is not added here** — see the owner's-action section above;
  nothing in this directory invents a norm.
- **The declaration autogeneration is the №1161 slot** — the
  `--emit-declaration` form lands with its own byte-identical
  contract (the spec v0.2 §The declaration autogeneration).
