# ADR-0249: Verifiable Mandate Revocation — the Host-Side Lifecycle Ritual (the 8B-2 / C11 Subphase, the Wave W-J Record)

- Status: **Proposed** (executed within naryad №1181, волна W-J, P1 —
  the status flips to Accepted at the owner's acceptance; the
  ADR-0242…0248 precedent)
- Date: 2027-01-01
- Naryad: №1181 (issue #2517, волна W-J, dispatch gh#2522 — the owner's
  verbatim word of 2027-01-01 recorded in the dispatch issue)
- Depends on: [ADR-0205](0205-typed-approval.md) (the typed mandate
  carrier — the fields, the window, the `revoked` permanence),
  [ADR-0211](0211-verifiable-mandate-actor.md) (the verifiable mandate
  actor — the host-boundary trust anchor, the verified class, §6 п.6
  the named open tail this record closes), №957 (the issuance side —
  `mlog approve`, `mandate_issue_verified`, the persisted host-owned
  store), №861/№862 (the gate and the APPROVAL_COVERAGE machine,
  gate_036 floor 10000 bp only-up), №385/ADR-0169 (the frozen refusal
  vocabulary — no new codes), №735 (the fact-comes-with-its-checker
  form)
- Extends: the C11 line (8B-2) — the LIFECYCLE layer ON TOP of the
  verified mandate (the revocation ritual; the battery is №1183, the
  drill №1184). Supersedes nothing.
- Owner decisions: the ADR file is Proposed — the Acceptance is the
  separate owner word (the ADR-0242…0248 precedent).

## §1. Context — the named open tail of the verified mandate lifecycle

The verified mandate contour is live since №957: the HOST CLI
`mlog approve <target> --actor <name> [--ttl S]` mints the only
counted class (`actor_verified: true`) into the persisted host-owned
store (`METALOGOS_MANDATE_STORE` or `~/.metalogos/mandates.json`,
atomic tmp+rename, 0600 — ADR-0211 §6 п.2), and the gate
`authorize_overseen_call` reads that store AT CALL TIME.

The lifecycle is HALF-OPEN: the issuance has its ritual, the
revocation does not. ADR-0211 §6 п.6 records it by name: «a dedicated
`mlog revoke` is the natural companion surface and is NOT in this
naryad (the naryad's contract fixes the issuance side; the revocation
ritual follows the owner's acceptance)». Today the only way to revoke
a verified mandate is a HAND edit of the host store file — an
unversioned, unritual, error-prone mutation of the very file whose
integrity the gate refuses to silently degrade (a torn hand edit
turns the store corrupt and the whole carrier class fail-closed). The
typed carrier already carries the semantics (the `revoked` field is
PERMANENT — a revoked mandate never verifies again, even inside the
original window; ADR-0205 §2.1, the ADR-0155 handle posture; the
in-language `approval_revoke` is idempotent and permanent over the
IN-MEMORY class) — what is missing is the host-side SURFACE that
marks the persisted verified class with the same discipline the
issuance side has.

The plan's W-J slot J1 assigns the contract FIRST — the ADR + the
spec v0.2 before any product code (the ADR-0201 §2.4 rule; the
№1085, №1158, №1163, №1168, №1174 precedents). The ADR booking 0249
is free (0248 is taken by №1174, the wave W-I; docs/adr max = 0248).

## §2. Decision — the revocation is the host ritual, the mirror of the issuance

### 2.1 The trust boundary does not move

The machine never approves — and never UN-approves. The revocation of
a verified mandate lives OUTSIDE the program, on the same host
boundary as the issuance (ADR-0211 §2.2/§3): no `.mlog` builtin
reaches the verified store (the №455 sensitive-path deny vocabulary —
`.metalogos/**`, `mandates.json`, `mandates.json.tmp` — is structural,
not a check the program could talk past), and no new program-reachable
surface is added by this record. The revoke ritual is the host's act,
like `mlog approve`.

### 2.2 The ritual — `mlog revoke <target>`

The canonical call form (the companion of the issuance, №957):

```text
mlog revoke <target>
```

- `<target>` — the carrier form `carrier:<name>` (the same target
  binding the issuance speaks — the digest is computed over the same
  canonical parts, `target_digest`).
- The ritual marks EVERY verified mandate over the target's digest in
  the persisted store `revoked` — a revocation MARKS, it never
  deletes (the append-only store discipline of №957 §6 п.2 — the
  history stays auditable).
- The write is ATOMIC and host-private: the same tmp+rename, 0600
  discipline as the issuance write (a torn write would be a corrupt
  store — the fail-closed refusal of every later carrier call).

### 2.3 Permanence and idempotence

- **Permanent**: a revoked verified mandate never verifies again —
  even inside its original window (the typed contract of ADR-0205
  §2.1; the gate refuses through the existing `verify()` branch; the
  gate semantics do not change).
- **Idempotent**: a repeated `mlog revoke` over an already-revoked
  target is OK — the quiet idempotent answer, not an error, not a
  second write (nothing to mark; the store bytes stay untouched).
- **Loud on the unknown**: a `mlog revoke` over a target the store
  has never heard of REFUSES LOUDLY (fail-closed — the host must see
  that it revoked nothing; a silent success would paper over a
  misspelled target and leave a live mandate behind).
- **Loud on the broken store**: a corrupt or unreadable store refuses
  the ritual loudly (the same fail-closed posture as the gate — the
  host's authority never degrades into a silent pass).

### 2.4 The classes do not cross

The in-language `approval_revoke(mandate)` keeps its IN-MEMORY scope
(the №861 store — the program's own mandates, never counted); the
host ritual speaks to the PERSISTED verified class only. Neither
surface reaches the other's store: the program cannot revoke a
verified mandate (the deny vocabulary is structural), the host ritual
never touches the in-memory class. The refusal vocabulary stays the
frozen 14 (№385/ADR-0169) — the gate's cause is the existing
`IRREVERSIBLE_NO_GRANT` class, the detail rides the `human` field;
the remedy text carries BOTH lifecycle commands (approve/revoke —
the remedy pair, the spec v0.2 form).

### 2.5 The honest coverage posture (floor follows the fact)

APPROVAL_COVERAGE (gate_036, floor 10000 bp only-up, №862) counts
the human-oversight carriers covered by the verified-class gate
sites. The revocation of a carrier's mandate reds the LIVE coverage
of that carrier honestly — the roster carrier stands, its verified
mandate does not, the gate refuses until the owner re-issues (the
re-issue is the host act: `mlog approve` again). Named behavior, not
a defect: the floor follows the fact (№862 form). The machine fact's
structural half is protected by the mutation traps — any mutation
that lets a revoked (or program-issued) mandate through the gate
edits the verified-site marker line and drops the machine fact to 0
against the only-up floor (the M1/M2 pair of №957, extended by the
revoked-counting form of №1182).

## §3. The parents are consumed by reference — what this record does NOT redefine

- `src/approval.rs` types and `verify()` semantics are not rewritten
  — the `revoked` field exists since ADR-0205/№957; the gate reads it
  through the existing branch (the implementation slot is №1182).
- The builtins `approval_issue`/`approval_revoke` are untouched — the
  in-memory class keeps its scope (§2.4).
- The store format is not reinvented — the file-SSOT of №957 stands;
  the ritual writes the same `{"mandates":[...]}` shape atomically.
- The frozen vocabulary stays frozen (№385/ADR-0169) — no new codes.
- The gate_036 floor is not edited — only-up (№776/№862).
- The №957 pins (`tests/naryad_957_verified_mandate.rs`,
  `metalogos-server/tests/naryad_957_cli_approve.rs`,
  `scripts/mutation_verify_957.sh`) are EXTENDED, never rewritten
  (their slots are №1182/№1183/№1184).
- The endpoint form of the lifecycle (HTTP + secret, ADR-0211 §2.2)
  stays outside this wave — the host-contour decision of the owner.
- WebAuthn/N3, the per-call digest binding, the multi-host
  transferable proof — the spec v0.1 honest limits, carried verbatim
  into v0.2 (the naryad №1181 boundary: the honest limits hold).

## §4. The consumption contracts — what №1181–№1184 land

| Naryad | Lands | The contract point |
|---|---|---|
| №1181 | this ADR + the spec `docs/spec/typed-approval.md` v0.2 — the verb vocabulary gains `mlog revoke` (the canonical form, the refusal branches), the refusal table's revocation rows, the remedy pair, the surface registry (the battery/drill rows ABSENT until their slots) | §2.1–2.5 |
| №1182 | `mlog revoke` — the host CLI + the library seam `mandate_revoke_verified` (atomic, idempotent, loud); the remedy pair in `approval_refusal()`; the mutation pair extension (the revoked-counting form); the Rust pins + the REAL binary e2e (refuse → approve → pass → revoke → refuse) | §2.2–2.4 |
| №1183 | conformance/approval — the battery v0.2 revocation class (only-up): revoked-in-window, idempotence, persist across restart, store negatives, the reachability fix | §2.3–2.5 |
| №1184 | the blocking CI approval-surface-drill — the full lifecycle of the real binary (refuse → approve → pass → revoke → refuse; the program-issued class never counts; the corrupt-store loud refusal; the repro leg) | §2.2–2.3 |
| №1185 | the post-wave docs-sync (REALITY 2027-01, PLAN-SUMMARY, the wave fact, honest boundaries) — strictly last | the docs-sync convention |

## §5. Honest limits — what this record is NOT

- **The revocation is not an in-language power.** No `.mlog` surface
  reaches the verified store — by construction (the deny vocabulary),
  not by a check. The in-language `approval_revoke` keeps its
  in-memory scope; the classes never cross (§2.4).
- **The host boundary is the trust anchor — both ways.** Whoever
  holds the host can issue verified mandates AND revoke them (the
  ADR-0211 §5 limit carries verbatim); this record removes the
  PROGRAM from the revocation path, it does not defend the host.
- **The ritual revokes the TARGET, not the person.** The binding is
  the target digest (the class-level `carrier:<name>`); an actor-side
  revocation (revoke everything a named human ever approved) is NOT
  this contract — it would be a new binding shape, a documented
  future transaction, never a silent widening.
- **The coverage red is named behavior.** Revoking a carrier's
  mandate reds the live coverage until the owner re-issues (§2.5);
  the machine floor is not moved by the wave and not edited by the
  ritual — the only-up floor follows the fact through its traps.
- **Not a signature, not a legal act, not an audit mechanism** — the
  ADR-0205 §5 boundaries carry verbatim; the revocation answers the
  live question «is the consent withdrawn NOW», the Ledger's trace is
  a different surface.
- **The plan-word drift is recorded honestly** — the wave letter is
  W-J in the December-cycle sequencing while the registry §23 line
  8B-2·C11 reads «W-D» (the ADR-0244 §6 drift precedent); the ADR
  number takes the next free booking 0249 (0248 is taken by №1174).

## §6. Acceptance

Proposed now. The Acceptance flips at the owner's word (the
ADR-0242…0248 pattern) after the production check of the wave: the
№1182 ritual (the atomic idempotent revoke with its loud refusals),
the №1183 battery (the revocation class), the №1184 drill (the
lifecycle of the real binary) — each closed with its machine
evidence.
