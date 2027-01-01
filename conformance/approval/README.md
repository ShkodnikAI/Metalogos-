# conformance/approval — the N2 conformance set of niche C11

**The spec under test:** [docs/spec/typed-approval.md](../../docs/spec/typed-approval.md)
— the niche-C11 Proposed standard, format v0.2 (2027-01-01; the v0.1
of 2026-12-12 + the №1181 raise) (the human mandate as the typed
carrier of consent: the mandate object, the window/revocation
semantics, the verified class, the fail-closed gate, the consent
ledger; ADR-0205 over ADR-0211 over ADR-0249). **The set version:**
v2 — **28 cases** (19 positive/boundary in `cases/`, 9 negative in
`negative/`): the 20 v0.1 cases of №1098 + the v0.2 revocation class
of №1183 (8 cases over the host ritual `mandate_revoke_verified`,
№1182). The counter is ONLY-UP: a case is added, never removed or
merged away; a shrink is a red (the runner asserts the recorded
floor — 28).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not
a unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the mandate fields (the
  window closes at `granted_at + ttl`, the program-reachable
  constructor NEVER mints the verified mark), the no-window form
  (`ttl == 0` stores `u64::MAX`), the saturating overflow (a mandate
  never wraps into the past), the window edges (`granted_at` → allow,
  `expires_at − 1` → allow, the EXCLUSIVE `expires_at` → deny), the
  canonical target digest (SHA-256 over the `\x1f`-joined parts, 64
  hex, stable, field-sensitive), the PERMANENT idempotent revocation
  (a revoked mandate never verifies again, even inside the original
  window), the verified-class birth (only `issue_verified` mints
  `actor_verified: true`), the serde marking (the mark survives the
  roundtrip; a store row WITHOUT the mark reads fail-closed `false`
  — never-counted, never forged), the roster boundary (the closed
  `HUMAN_OVERSIGHT` transaction; a carrier outside the class
  resolves trivially), the gate opened by a live VERIFIED mandate
  (the persisted host store), the transition window (a live
  program-issued mandate opens the carrier ONLY under the legacy
  key, loudly), and the consent ledger (one table, two record kinds;
  the row-order active-grant truth; the export carries both kinds).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  foreign digest (a mandate is never transferable across targets),
  the expired window, the revoked mandate, the human-oversight
  carrier with no live VERIFIED mandate (the refusal names the
  frozen `IRREVERSIBLE_NO_GRANT` class and the exact human remedy
  `mlog approve carrier:<name> …` verbatim), the PROGRAM-issued
  mandate that NEVER counts (a program cannot approve itself — the
  ADR-0211 §3 marking), the CORRUPT verified store (the loud
  fail-closed refusal — the host's authority never degrades into a
  silent pass), and the empty consent scope at grant.
- **The v0.2 revocation class (№1183)** — the host ritual
  `mlog revoke` / `mandate_revoke_verified` (№1182) against the spec
  v0.2 §The revocation ritual: the REVOKED verified mandate refuses
  INSIDE its original window with the remedy pair (permanence — the
  M3 mutation target), the IDEMPOTENT repeat (the quiet ok — no
  second write, the store bytes compared), the PERSISTED revoked row
  (the gate refuses the next call — the store is read AT CALL TIME),
  the honest coverage red (the open gate = the covered carrier, the
  refusal = the honest red until the owner re-issues — the floor
  follows the fact, №862 form), the store REACHABILITY fix (the №455
  deny vocabulary — `.metalogos/**`, `mandates.json`,
  `mandates.json.tmp` — is structural in the io SSOT; the
  program-reachable surface of the revoke path is 0), and the two
  loud-refusal negatives (an UNKNOWN target — `nothing to revoke`; a
  CORRUPT store — the ritual never degrades into a silent pass; a
  silent ok of either is the RUNNER'S failure, reported as SILENT
  PASS).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «пороги согласия», «срок действия и отзыв»,
«журналирование решения», «WebAuthn-верификация» and
«regulator-facing текст отказа». The spec v0.1 fixes the honest
contours (§The mandate object, §The gate, §Honest limits, §The
external correspondence table):

- **The consent thresholds**: v0.1 carries NO threshold/quorum
  concept — the honest contour is the WINDOW semantics (the typed
  fields of ADR-0205 §2.1: the exclusive `expires_at`, the no-window
  form, the saturating overflow) — the machine form of «specific»
  consent.
- **The expiry and the revocation**: direct — the `verify()` window
  plus the permanent idempotent `revoke()`.
- **The decision journaling**: the append-only mandate store (a
  revocation MARKS, never deletes) + the consent ledger (one table,
  two record kinds; the active-grant read is the row-order truth).
- **The WebAuthn verification**: ABSENT in v0.1 (§Honest limits — no
  authenticator protocol on main, the WebAuthn/CTAP2 dictionary is
  the EXTERNAL reference only); the honest contour is the
  `actor_verified` MARKING mechanic: the program-reachable
  constructor never mints the verified class, `issue_verified()` is
  its only birth, and a missing mark reads fail-closed `false`.
- **The regulator-facing refusal text**: the refusal names the exact
  human remedy verbatim (`mlog approve carrier:<name> …`) over the
  frozen `IRREVERSIBLE_NO_GRANT` class; the non-developer explanation
  PAGE is the N3 line — ABSENT.

## How to run

```bash
cargo test --test conformance_approval
```

The runner reads `conformance/approval/{cases,negative}/*.yaml`,
drives the reference implementation (the typed-approval seam —
`TypedApproval` / `target_digest` / `authorize_overseen_call` / the
mandate stores, `src/approval.rs`, plus the consent ledger
`src/consent.rs` — the issue's own anchors), and fails loudly on the
first divergence class, listing every failed case.

## The case schema

```yaml
id: approval-004-verify-window-edges   # the stable case id
spec_norm: "docs/spec/typed-approval.md v0.1 §The mandate object"  # the norm the case probes
op: verify_edges                       # the scenario the runner performs
actor: owner                           # the human actor's name (recorded verbatim)
parts: [carrier:cron_run]              # the digest parts (the target binding)
parts_b: [goal, other]                 # the foreign binding (the verify-foreign op)
granted_at: 1000                       # the epoch second the mandate was granted
ttl: 600                               # seconds; 0 = the no-window form
now: 1100                              # the probe moment (the host passes it in — the pure kernel)
carrier: cron_run                      # the roster carrier for the gate ops
expect:
  verdict: ok | error                  # error = the refusal is the contract
  code: "IRREVERSIBLE_NO_GRANT"        # a substring of the refusal text
  contains: ["gate-open=true"]         # substrings of the ok payload
  edges: ["allow", "allow", "deny"]    # the per-probe window edges
  roster: [cron_run]                   # the closed HUMAN_OVERSIGHT transaction
  verified: false                      # the actor_verified mark assert
  no_window: true                      # the u64::MAX no-window form
  digest_len: 64                       # the SHA-256 hex width
  digest_stable: true                  # the recomputation identity
  digest_diverges: true                # a changed part moves the digest
```

Ops: `mandate_issue` (the fields + the window + the marking),
`verify_edges` (the exclusive boundary), `digest_canonical` /
`digest_diverges` (the target binding), `revoke_permanent`,
`verified_birth` (the two constructors), `serde_marking` (the
roundtrip + the fail-closed legacy row), `roster_boundary`,
`gate_verified` (the persisted host store), `gate_transition` (the
legacy window), `gate_refusal` (the remedy text),
`gate_program_never_counts`, `gate_corrupt` (the fail-closed store),
`consent_journal` (the one-table-two-kinds ledger),
`consent_empty_scope`, `verify_foreign` / `verify_expired` /
`verify_revoked` (the negative controls of the refusal set), and the
v0.2 revocation ops: `revoke_verified_permanent`,
`revoke_verified_idempotent`, `revoke_verified_persist`,
`gate_refusal_pair` (the remedy pair),
`coverage_honest_red`, `store_reachability` (the №455 structural
deny probe), `revoke_verified_unknown` /
`revoke_verified_corrupt` (the loud-refusal negatives).

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of
  the implementation — the seam's own suite lives in
  `tests/naryad_957_verified_mandate.rs` + the №957 CLI e2e and the
  mutation harness.
- The reference implementation is the typed-approval seam of the
  issue's own anchors (`src/approval.rs` + `src/consent.rs`). The
  `mlog approve` CLI itself is e2e-pinned elsewhere — the battery
  drives the library seam the CLI calls (`mandate_issue_verified`),
  the same path.
- No WebAuthn, no biometrics, no authenticator protocol, no
  threshold/quorum, no non-developer explanation page, no
  per-call digest binding (the class-level `carrier:<name>` is the
  live transaction), no multi-host transferable proof — ABSENT in
  v0.1; the battery pins the spec's live surface, not the plan's
  future forms.
- The consent ledger is PROCESS-GLOBAL and cumulative: the
  journaling case namespaces its scope (`c11-…`) and asserts the
  DELTA, never absolute counts — the battery is order-independent.
- The plan's ≥50-cases-per-set metric: the battery records 28 (the
  №1098 issue's own 20 + the №1183 revocation class); the counter
  grows with the niche, never shrinks. An external implementation
  passing this battery is the plan's year-scale N2 metric (≥1 per
  year) — outside this naryad.
- The honest coverage red is pinned at the RUNTIME half (the gate's
  open/refuse over the carrier — the same surface the machine fact
  rides); the MACHINE half (the gate_036 structural marker) is
  protected by the mutation traps (the M1–M4 pair of
  scripts/mutation_verify_957.sh — the battery does not run
  gen_metrics; the machine floor follows the fact through its traps,
  №862 form).
