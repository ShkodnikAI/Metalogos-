# Capability Grant — the Typed Carrier of a Grant (niche C2)

**Status: Proposed standard — ниша C2, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the capability token — the typed carrier of a grant and the
single consumption contract for an irreversible action — plus the
grant-issue / attenuation / revocation / verification semantics. The
machine content is live on main: the grant algebra
(`src/grants.rs`, 870 lines — ADR-0155: the classes, the
attenuation law, the cascading revocation, the typed error
vocabulary), the capability layer (`src/capability.rs`, 973 lines —
the single dispatch choke point of ADR-0203), the typed carrier in
the value domain (`Value::Grant` — the opaque `GrantHandle`), and the
Ledger binding (`src/ledger.rs`, 1061 lines — the Action Ledger with
the Ed25519 prev-hash chain, №393/ADR-0167). The ADR record is
[ADR-0203](../adr/0203-capability-token.md) over the parent
[ADR-0155](../adr/0155-grant-algebra.md); the acceptance machine fact
is `GRANT_COVERAGE` 10000 bp (57/57 — every irreversible carrier's
rights decision passes the capability layer; №846, the floor 10000 in
`scripts/ci/gate_034_goals.txt`, only-up).

This page REFERENCES the frozen contracts, it never redefines them:
the deny-reason vocabulary stays the frozen 14 (№385/ADR-0169 — the
typed `GRANT_*` texts ride the event's `human` field, they are NOT new
deny words), and the grant ledger stays the SSOT behind every token
field.

## The token — the typed view over the ledger row

The capability token is a READ-ONLY typed view over the grant-ledger
row — never a second source of power: the token is an untrusted cache,
the ledger is the truth (ADR-0203 §2.1 — a stale token cannot revive a
revoked power). The ledger row (the `grant_state` table — the live
schema of `src/grants.rs`): `id`, `parent_id`, `scope`, `class`,
`remaining`, `issued_at`, `expires_at`, `issuer`, `state`
(`active` | `consumed` | `revoked`).

| Token field | Meaning | Anchor |
|---|---|---|
| `scope` | the carrier the grant opens (`builtin:<name>` / `db:…` forms) | `grant_issue` |
| `class` | `once` / `n` / `unlimited` — the use discipline (below) | `GrantClass` (grants.rs) |
| `ttl` | the expiry instant (`ttl_secs == 0` at issue stores the no-window MAX) | grants.rs |
| `quota` | the REMAINING uses (a live view, decremented at the consume point) | grants.rs |
| `revoked` | the revocation state — cascading from any ancestor | `grant_revoke` |
| `grant` | the handle identity binding the view to its ledger row | `Value::Grant` |

The token is non-printable and non-serializable by value: a String can
never occupy a token position (the `Value::Grant` posture of
REFERENCE §4.15.1 — the token never crosses the language boundary as
data).

## The verb vocabulary — the live language surface

The verbs of this spec are the LIVE builtins (REFERENCE §4.15); a CLI
form (`mlog grant …`) does NOT exist on main — ABSENT — вне спеки
v0.1 (the N3 line owns the offline verifier binary):

- **`grant_issue(scope, ttl, class?, uses?)`** — mint a fresh grant
  (ADR-0155 §3.1). The classes: `once` (statically linear — one use,
  the compile-time linearity of №390), `n` + uses (the runtime quota),
  `unlimited` (copyable, every use audited). Default: `once`.
- **`grant_subgrant(g, scope, ttl, class, uses)`** — ATTENUATION-ONLY:
  the scope narrows, the TTL shortens, the class power only decreases
  (`unlimited` > `n` > `once`) — every widening is `GRANT_ESCALATION`.
- **`grant_revoke(g)`** — CASCADING revocation (the №335 consent-cascade
  precedent): the grant and every descendant transition to `revoked`;
  returns the count; revoking an already-revoked grant is legal and
  revokes 0 additional rows. A revocation never deletes the row — the
  loud-bookkeeping posture.
- **`grant_use(g)`** — the SINGLE consumption point: a valid token
  consumes; a revoked/expired/exhausted token refuses LOUDLY — never a
  silent degradation (ADR-0203 §2.2).

## The consumption contract — one decision, fail-closed

Every consumption of an irreversible carrier passes the capability
layer BEFORE the action (the single dispatch choke point —
`src/capability.rs`; the machine-built carrier roster from the two
classification sources: `builtins_classification.rs`
(`Reversibility::Irreversible`, the №316 GENERATED SSOT) and
`mcp_policy.rs` (`irreversible: true`) — no hand-written roster,
ADR-0203 §2.3). Two dispositions, no silence (the №845 frame):

- **GrantAlways** — the destructive classes: a valid grant is required
  ALWAYS (the ADR-0155 linear actions, the destructive-SQL arm).
- **ProfilePermit** — the delivery / egress / host-effect classes:
  allowed only when the program's profile carries the carrier in an
  explicit permit roster (the №839 `allow_license_class` spelling
  precedent); the no-profile baseline is itself a NAMED profile, not
  silence.

Absence of both routes = the refusal BEFORE the action, with the
existing DenyEvent class `IRREVERSIBLE_NO_GRANT` (the №325 historical
class name kept). The once-linearity stays at compile time
(`GRANT_REUSED`, №390 — the runtime never re-decides what the compiler
already refused).

## The Ledger binding

The consume, revoke and deny events journal where the actions execute —
the ACTION paths of the Action Ledger (ADR-0167 §3.4): every record is
chained by `prev-hash` and signed with Ed25519 (`ed25519-dalek`, №393
— the in-toto/PROV profile), with signer continuity carried by the
rotation records. No parallel logging surface exists or is added by
this spec.

### Verification

The offline-verification posture of v0.1: the ledger is IN-PROCESS (an
embedded SQLite store — no network, no external service); a
verification reads the ledger row against the token view and refuses
on any drift (fail-closed). The public offline verifier (a static
`mlog grant verify` binary), the key rotation (JWKS-style endpoint)
and the token's on-disk serialization are the N3 line — ABSENT — вне
спеки v0.1 (the ledger's canonical form is the ADR-0155 record; the
token is the typed view over it).

## The refusal set (format → verdict)

The typed error vocabulary (ADR-0155 §3.5, live in `src/grants.rs`;
the `GRANT_*` texts ride the DenyEvent `human` field — the deny
vocabulary itself stays frozen at 14, ADR-0203 §2.4):

| Violation | Verdict | Anchor |
|---|---|---|
| an action needing a grant with none issued | `IRREVERSIBLE_NO_GRANT` (the №325 historical class) | `src/capability.rs` |
| a `once` grant used a second time | `GRANT_REUSED` — REFUSED at compile time (the №390 linearity) | `registry.rs` |
| a subgrant widening scope/TTL/class power | `GRANT_ESCALATION` — refused at subgrant | grants.rs |
| a grant past its TTL at consumption | `GRANT_EXPIRED` | grants.rs |
| an `n`-class grant with the quota spent | `GRANT_EXHAUSTED` | grants.rs |
| a revoked grant (or a descendant of a revoked one) at consumption | `GRANT_REVOKED` | grants.rs |
| the carrier's scope not matching the grant | `GRANT_SCOPE_MISMATCH` | grants.rs |
| a missing/absent grant handle | `GRANT_MISSING` | grants.rs |
| a grant that is missing/revoked/consumed/expired/exhausted on ANY path | fail-closed — a typed refusal, NEVER a panic, NEVER a silent degrade | grants.rs header |

**The replay identity.** v0.1 carries NO separate nonce field: the
replay protection is the once-linearity (compile-time) + the quota
metering (the `remaining` counter at the single consume point) + the
ledger row identity (`id`, unique per mint). The
nonce-reuse/forgery/expiry/budget case battery is the N2 set's
(№1089, conformance/grant/ — 35 cases) — it versions against THIS
spec.

## Vocabulary

- **capability token** — the typed, read-only carrier of a grant
  (the `Value::Grant` handle over the ledger row).
- **grant** — the ledger record: scope + class + TTL + quota + the
  revocation state (ADR-0155).
- **attenuation** — the ONLY legal subgrant direction: narrower scope,
  shorter TTL, class power only decreasing.
- **revocation (cascading)** — the grant and every descendant marked
  revoked; the row is never deleted.
- **consumption (the single point)** — one place (`grant_use`
  semantics) where a token is checked against its ledger row and the
  quota is metered.
- **coverage** — GRANT_COVERAGE: the share of irreversible carriers
  whose rights decision passes the capability layer (10000 bp =
  57/57 — the machine fact with its floor, №846).
- **carrier roster** — the machine-built list of irreversible
  carriers (the classification sources, never a hand-written list).

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| capability token | OAuth access tokens (RFC 9068 — JWT Profile) | the REFERENCE DICTIONARY only: scope/lifetime/audience bounding; the grant token is NOT a JWT and no wire format is claimed |
| attenuation-only subgrant | the capability-based security principle (the principle of least privilege; attenuation in object-capability models) | the subgrant law is the ocap attenuation discipline made machine-checked |
| the single consumption point | the capability-based security principle (the one-point reference monitor) | the №845 choke point every carrier passes |
| the ledger binding (grant/deny/irreversible events) | ADR-0210 (the forensic Ledger contract — niche C8) | the journaling requirement: the issuance/consume/revoke events are Ledger records |
| revocation semantics | OAuth token revocation practices (RFC 7009 as the dictionary) | the cascade + the no-delete row posture |

## Honest limits

- **The token is not a wire format.** No serialization of the token
  crosses the process boundary in v0.1 — the ledger record (ADR-0155)
  is the only canonical form; the on-disk token form is N3.
- **No key rotation, no JWKS, no hosting** — the public verifier
  binary and the endpoint are outside this spec (the N3 line).
- **The revoked-token publication contour is niche C12** (the
  registry), not this page — a yanked/revoked registry row is a
  registry fact; a revoked grant is a ledger fact.
- **No new deny words.** The `GRANT_*` texts ride the `human` field of
  the existing events; the frozen 14 stay the machine vocabulary
  (№385/ADR-0169).
- **Not a proof of the caller's identity.** The token carries the
  RIGHTS decision (action authorization), not an identity claim — the
  actor identification contours (passkeys and similar) are not in
  this spec and not in the v0.1 machine (the C2/C11 boundary).
- **The class vocabulary is closed** (`once`/`n`/`unlimited`);
  extending it is a semantics-change naryad with the owner's gate.
