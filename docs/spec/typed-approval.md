# Typed Approval — the Human Mandate as the Typed Carrier of Consent (niche C11)

**Status: Proposed standard — ниша C11, формат v0.2 (2027-01-01).**
The v0.2 raise (№1181, ADR-0249) adds the HOST REVOCATION RITUAL —
the lifecycle half of the verified mandate (`mlog revoke`, the
companion of `mlog approve`): the permanence/idempotence contract,
the loud refusal branches, the remedy pair, and the fact-checked
surface registry (§The surface registry — the battery and the drill
rows flipped live in their landing PRs №1183/№1184; the v0.2 registry
is CLOSED). The v0.1 content below is carried, never redefined.
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the approval mandate — the typed carrier of the human
consent/oversight decision, the threshold/window semantics, the
revocation and the verified class, plus the consent-ledger record and
the fail-closed gate that refuses a human-oversight carrier without a
live mandate. The machine content is live on main: the mandate type
(`src/approval.rs`, 730 lines — `TypedApproval`, the constructors, the
gate; ADR-0205 §2 fixes the field SEMANTICS, №957/ADR-0211 the
verified class), the consent ledger (`src/consent.rs`, 229 lines — the
№335 grant/revoke store; №1022 the signed-chain record), the gate
composed at the tail of `capability::authorize_call` (both backends —
the ADR-0197 parity), the host CLI `mlog approve`
(`metalogos-server/src/bin/mlog.rs` — №957), the host revocation
ritual `mlog revoke` (№1181/ADR-0249 — the lifecycle contract; the
implementation is slot №1182), and the machine fact
APPROVAL_COVERAGE 10000 bp (the floor `goal_approval_coverage_bp` in
`scripts/ci/gate_036_goals.txt`, only-up, the tamper traps live —
№862/ADR-0205 §4). The ADR records are
[ADR-0205](../adr/0205-typed-approval.md) over the actor-seam record
[ADR-0211](../adr/0211-verifiable-mandate-actor.md) and the
revocation record [ADR-0249](../adr/0249-verifiable-mandate-revocation.md).

This page REFERENCES the frozen contracts, it never redefines them:
the refusal vocabulary stays the frozen 14 (№385/ADR-0169 — the gate's
cause is the existing `IRREVERSIBLE_NO_GRANT` class, the detail rides
the `human` field), the refusal VALUE stays the W-C algebra verdict
(`Verdict::Allow | Deny { code, cause }` — `src/refusal_algebra.rs`,
ADR-0204 §3: consumed, never extended), and the grant contour
(ADR-0155/ADR-0203) stays the single rights machinery — the mandate is
the consent CONDITION layered over the human-oversight class, not a
parallel power store (ADR-0205 §2.2: «a grant without a mandate is a
right nobody asked the human about; a mandate without a grant is
consent nobody can act on»).

## The mandate object — the typed view of the human decision

The mandate is a pure value, no IO (the ADR-0204 §3 kernel boundary —
the host passes the moment in). The Rust shape is
`TypedApproval` (`src/approval.rs:53`); the field semantics are the
ADR-0205 §2.1 contract:

| Field | Meaning | Anchor |
|---|---|---|
| `actor` | WHO approved — the human actor's name, recorded verbatim. A name a program passes is a STRING, not a human (ADR-0211 §1) | `TypedApproval.actor` |
| `target_digest` | WHAT exactly was approved — the digest of the goal/action the approval binds; verify refuses any other digest — never transferable across targets | `target_digest()` (below) |
| `granted_at` | the Unix epoch second the human granted the mandate | `issue()` |
| `expires_at` | the window close (EXCLUSIVE): `ttl_seconds == 0` stores the no-window `u64::MAX` (the consent-ledger convention); otherwise `granted_at + ttl`, overflow SATURATES to the no-window form — a mandate never wraps into the past | `issue()` |
| `revoked` | the revocation state — once true, PERMANENT; a stale mandate cannot revive consent (the ADR-0155 handle posture) | `revoke()` |
| `actor_verified` | whether the mandate was issued OUTSIDE the program's reach (the host path); `serde(default)` = a missing mark reads `false` — never-counted, never forged (ADR-0211 §3) | `issue_verified()` |

**The target digest.** The canonical binding is SHA-256 over the parts
joined with the ASCII unit separator (`\x1f`), hex-encoded
(`src/approval.rs:153`) — pure and deterministic: the same
goal/action text always binds the same mandate target, and any changed
part changes the digest (the foreign-digest negative control is then a
plain string inequality). The wave-75 gate transaction binds the
mandate to the ACTION CLASS — `carrier:cron_run` (`carrier_target()`,
`src/approval.rs:193`), not the full per-call digest; the finer
per-call binding is a documented future transaction, never a silent
widening.

## The verb vocabulary — the live surface

- **`approval_issue(actor, target, ttl_seconds)`** — the
  program-reachable constructor (the registry
  `src/builtins/registry.rs:1415`, the category `security`, returns
  `Struct<TypedApproval>`): records the decision as a mandate that is
  NEVER verified (`actor_verified: false`, always — the №957 marking
  mechanic). A program cannot mint a counted mandate by construction.
- **`approval_revoke(mandate)`** — the revocation verb
  (`registry.rs:1416`); idempotent and permanent — a revoked mandate
  never verifies again, even with a matching digest inside the
  original window.
- **`mlog approve <target> --actor <name> [--ttl S]`** — the HOST CLI
  (№957/ADR-0211 §3, `metalogos-server/src/bin/mlog.rs`): the ONLY
  path that mints `actor_verified: true` — the library seam
  `mandate_issue_verified()` whose call sites live in host tooling;
  no `.mlog` builtin reaches it. The verified mandate PERSISTS (the
  store `~/.metalogos/mandates.json`, `METALOGOS_MANDATE_STORE`
  override — atomic tmp+rename, `0600`), so the approval survives the
  restart.
- **`mlog revoke <target>`** — the HOST CLI revocation ritual (v0.2,
  №1181/ADR-0249, the implementation №1182): the companion of
  the issuance on the same host boundary — the machine never approves
  and never un-approves (ADR-0211 §2.2/§3 posture). Marks every
  verified mandate over the target's digest `revoked` in the
  persisted store — atomically (tmp+rename, `0600`), PERMANENTLY
  (a revoked mandate never revives, even inside its original window),
  IDEMPOTENTLY (a repeat over an already-revoked target is the quiet
  ok, not an error, not a second write); a revoke over an UNKNOWN
  target and over a CORRUPT/UNREADABLE store refuses LOUDLY — never a
  silent pass. The in-language `approval_revoke` keeps its in-memory
  scope; the classes do not cross. See §The revocation ritual.
- **`ask_approval(x)`** — the request surface (№543; the category
  `bot`): sends an approval request to the human — the mandate is the
  record of the ANSWER, not the channel (ADR-0205 §5: no interaction
  channel is added by this spec).
- **`awaiting_approval`** — the office goal status
  (`src/builtins/office/goals.rs:229`): the workflow face of the same
  consent contour; it keeps its semantics, the wave builds OVER it
  (ADR-0205 §6).

## The revocation ritual — the host-side lifecycle (v0.2, ADR-0249)

The verified mandate's lifecycle is a PAIR of host rituals on the
same trust boundary: the issuance (`mlog approve`, №957) and the
revocation (`mlog revoke`, v0.2 — the ADR-0211 §6 п.6 named tail,
closed by №1181/№1182). The contract of the revocation ritual:

- **The trust boundary does not move.** The revocation lives OUTSIDE
  the program (ADR-0211 §2.2/§3 — the machine never approves and
  never un-approves); no `.mlog` surface reaches the verified store
  (the №455 deny vocabulary is structural — `.metalogos/**`,
  `mandates.json`, `mandates.json.tmp`).
- **A revocation MARKS, it never deletes.** Every verified mandate
  over the target's digest is stamped `revoked: true` in the
  append-only store — the history stays auditable (the №957 §6 п.2
  discipline).
- **Permanence.** A revoked verified mandate refuses through the
  EXISTING `verify()` branch — even inside its original window
  (ADR-0205 §2.1, the ADR-0155 posture); the gate semantics do not
  change (the store is read AT CALL TIME — a revoked row refuses the
  next call on a fresh process).
- **Idempotence.** A repeated `mlog revoke` over an already-revoked
  target is the quiet idempotent ok — not an error, not a second
  write (nothing to mark; the store bytes stay untouched).
- **The loud refusals.** A revoke over an UNKNOWN target (the store
  has no mandate over that digest) refuses loudly — a silent success
  would paper over a misspelled target and leave a live mandate
  behind; a revoke over a CORRUPT or UNREADABLE store refuses loudly
  (the same fail-closed posture as the gate — the host's authority
  never degrades into a silent pass).
- **The atomic write.** The same tmp+rename, `0600` discipline as the
  issuance write — a torn write would be a corrupt store, the
  fail-closed refusal of every later carrier call.
- **The honest coverage red.** Revoking a carrier's mandate reds the
  LIVE coverage of that carrier until the owner re-issues (`mlog
  approve` again — the host act): named behavior, not a defect — the
  floor follows the fact (№862 form); the machine floor is not edited
  by the ritual (gate_036, only-up).

The ritual's refusal branches (no new vocabulary word — №385 stays
the frozen 14; the ritual's own refusals are the loud `Err` of the
host seam, outside the gate's carrier vocabulary):

| Ritual input | Behavior | Anchor (the slot) |
|---|---|---|
| a target the store has never heard of | the loud Err — the host must see it revoked nothing | `mandate_revoke_verified()` (№1182) |
| a corrupt or unreadable store | the loud Err — never a silent pass | `mandate_revoke_verified()` (№1182) |
| an already-revoked target (the repeat call) | the quiet idempotent ok — no error, no second write | `mandate_revoke_verified()` (№1182) |
| a live verified mandate over the target | marked `revoked` atomically; the gate refuses the NEXT call | `mandate_revoke_verified()` (№1182) |

## The gate — one decision, fail-closed

The human-oversight roster is the explicit registry transaction
`HUMAN_OVERSIGHT` (`src/approval.rs:193` — today `["cron_run"]`;
extending it is the №845-form registry transaction in the PR that
lands the carrier, never a silent shelf). The gate
`authorize_overseen_call()` (`src/approval.rs:477`) is composed at the
tail of `capability::authorize_call` — every dispatch site that
authorizes the capability layer approval-gates too, ONE surface on
both backends (the ADR-0197 parity; the window flag rides the
`CapabilityPermits` wire, so TW and VM share it by construction). The
decision, in order:

1. A carrier outside the roster resolves trivially (`Ok`) — carriers
   outside the class do not change (the №861 boundary).
2. The VERIFIED store is read: a MISSING file is the normal empty
   state (no host approval yet); an UNREADABLE or CORRUPT store is the
   loud fail-closed refusal — the host's authority never degrades into
   a silent pass.
3. A live VERIFIED mandate over the gate's target digest (`actor_verified`
   && `verify(now, digest) == Allow`) allows; a program-issued mandate
   (`actor_verified: false`) NEVER counts (ADR-0211 §2.3).
4. Otherwise the refusal BEFORE the action runs, with the human remedy
   verbatim: `approval_refusal()` names the lifecycle PAIR — the exact
   host commands (`mlog approve carrier:<name> --actor <who> [--ttl S]`
   to issue; `mlog revoke carrier:<name>` to withdraw — the v0.2
   remedy pair, ADR-0249 §2.4) and the migration-window key
   `profile legacy { approval: warn }` — the №845-form honest refusal
   text.

The coverage machine counts ONLY the verified class (ADR-0211 §2.3):
APPROVAL_COVERAGE 10000 bp (the pair 1/1 — the roster `["cron_run"]`
against the Irreversible classification, the wave-75 acceptance; the
machine source is the classification, never the roster alone) with the
only-up floor in `scripts/ci/gate_036_goals.txt` and the №857 tamper
traps (placeholder, deletion, definition-substitution, floor-lowering).

## The consent ledger — the GDPR-side record

The consent ledger (`src/consent.rs`, the №335 surface) is the
SUBJECT-side record: what a data subject granted and when it was
withdrawn. The builtin verbs are `consent_grant(subject, scope, …)`
and `consent_revoke(scope?)` (`registry.rs:1242–1243`, the category
`security`), plus `consent_ledger_export(path)` — the FILE EGRESS,
classified Sink with an audit event (reading in-process is not
egress).

- **One table, two record kinds** (the №335 loud decision): a
  revocation is the same fact class as a grant, recorded in the same
  `consent_ledger` table with `kind = 'revoke'` — export/audit total.
- **The record shape** (`ConsentRecord`, `src/consent.rs:20`):
  `kind` (`grant` | `revoke`), `subject`, `scope` (a non-empty consent
  scope — an empty one refuses, `record_grant()`), `ttl_seconds` (0 =
  no expiry), `issued_at`, `expires_at`, `note`.
- **The signed-chain record (№1022):** a grant ALSO lands a
  `consent.grant` row in the action ledger (the ADR-0167 action-path
  convention, best-effort — a journaling failure is loud on stderr and
  counted, it never breaks the action). Only the FACT rides the chain
  (subject, scope, TTL) — the personal value's content and the note
  never enter the signed chain.
- **The revocation is the SSOT for the gate:** the live grant is read
  from the SQLite store (`active_grant_for()`), and the STATIC label
  rules ride the same verbs — a grant extends the consent scope, a
  revoke stamps the quarantine label, and `quarantine_write` is the
  ONLY legal egress for poisoned values (the registry's §7.2 note; the
  flat cascade via lattice absorption).

## The refusal set (violation → verdict)

No new refusal vocabulary (№385 — the frozen 14 stay the machine
vocabulary; the detail wording rides the `human` field). Every refusal
below happens BEFORE the action executes (the fail-closed posture of
№845):

| Violation | Verdict | Anchor |
|---|---|---|
| a human-oversight carrier with no live VERIFIED mandate | `IRREVERSIBLE_NO_GRANT` — the frozen class, the human remedy verbatim in the text | `authorize_overseen_call()` |
| a mandate verified against a foreign digest | Deny (the same frozen class) | `TypedApproval::verify()` |
| a mandate past its window (`now >= expires_at`) | Deny | `verify()` |
| a revoked mandate — permanent, even inside the original window | Deny | `verify()` / `revoke()` |
| the verified store unreadable or corrupt | the loud fail-closed Err — never a silent pass | `verified_store_load()` |
| the consent ledger unavailable (the store init failed) | the loud Err on every API call — never a panic | `src/consent.rs` |
| an empty consent scope at grant | the loud Err («scope must be a non-empty consent scope») | `record_grant()` |

**The replay identity.** v0.1 carries NO separate nonce field: the
binding is the target digest (the class-level `carrier:<name>`) + the
window + the persisted store row identity. The foreign-digest and
expired/revoked negative controls are part of the CONTRACT, not
tests-only (ADR-0205 §3 — the «2 negative controls» standard); the
N2 case battery (№1098, `conformance/approval/` — 20 cases against
v0.1) versions against THIS spec; the v0.2 revocation class extends
it only-up (№1183 — the registry row 8, live since its landing).

**The pins.** The regression pair rides the live tests, not this
page's prose: `tests/naryad_957_verified_mandate.rs` (the c05 flip on
both lanes — a program cannot approve itself; the migration window;
the verified path; the marking visibility; the store isolation) and
`metalogos-server/tests/naryad_957_cli_approve.rs` (the REAL binary
e2e: refuse → `mlog approve` → pass on a fresh process, with the v0.2
lifecycle riding beside it — refuse → approve → pass → revoke →
refuse on fresh processes, №1182); the mutation harness
`scripts/mutation_verify_957.sh`
(M1: counting a program-issued mandate reds the c05 pin; M2: the
same mutation drops the gate_036 machine fact and reds
`gen_metrics --check`; the v0.2 extension M3/M4 adds the
revoked-counting form — №1182).

## The surface registry (v0.2 — the fact-checked claims, №735 form)

Every row is LIVE — the №1184 flip closed the v0.2 registry (every
promised surface exists in the tree);
`tests/spec_typed_approval_check.rs` re-checks each row against the
live tree and refuses the drift (exit 1); a slot status in any row is
a loud failure (no open slots remain in v0.2 — the №1174 closed-form).

| # | Claim (the surface) | Anchor | Status |
|---|---|---|---|
| 1 | the mandate type, the fail-closed gate and the persisted verified store (the typed carrier of ADR-0205) | `src/approval.rs` | live |
| 2 | the host issuance ritual `mlog approve` — the verified class's only birth | `metalogos-server/src/bin/mlog.rs::cmd_approve` | live |
| 3 | the machine fact of the niche (APPROVAL_COVERAGE, the floor only-up) | `scripts/ci/gate_036_goals.txt` | live |
| 4 | the mutation pair of the verified class (M1 the c05 pin / M2 the machine floor) | `scripts/mutation_verify_957.sh` | live |
| 5 | the REAL binary e2e of the issuance (refuse → approve → pass on fresh processes) | `metalogos-server/tests/naryad_957_cli_approve.rs` | live |
| 6 | the spec fact-checker of v0.2 (this registry, both directions) | `tests/spec_typed_approval_check.rs` | live |
| 7 | the host revocation ritual `mlog revoke` + the library seam (the remedy pair in the refusal text) | `src/approval.rs::mandate_revoke_verified` | live |
| 8 | the battery v0.2 revocation class (only-up over the 20 v0.1 cases) | `conformance/approval/README.md` | live |
| 9 | the blocking CI drill of the lifecycle (refuse → approve → pass → revoke → refuse) | `.github/workflows/ci.yml` | live |

## Vocabulary

- **mandate (the typed approval)** — the pure typed carrier of the
  human consent/oversight decision: actor + target digest + window +
  revocation + the verified mark (`TypedApproval`).
- **the revocation ritual** — the host-side lifecycle half of the
  verified mandate (v0.2): `mlog revoke <target>` — the companion of
  the issuance, permanent, idempotent, loud on the unknown and the
  broken store (ADR-0249 §2.2–2.3); no `.mlog` surface reaches it.
- **the remedy pair** — the refusal text's lifecycle PAIR (v0.2):
  the issuance command (`mlog approve …`) AND the withdrawal command
  (`mlog revoke …`) named verbatim, so the human sees both directions
  of the consent lifecycle.
- **target digest** — the canonical SHA-256 binding of what was
  approved; verify refuses any other digest (never transferable).
- **verified class** — mandates issued OUTSIDE the program's reach
  (the host path); the only class the coverage machine counts
  (ADR-0211 §3).
- **human-oversight carrier** — a roster member of `HUMAN_OVERSIGHT`
  whose call demands a live verified mandate BEFORE the action.
- **fail-closed gate** — the composed decision point: missing store =
  empty, corrupt store = loud refusal, no live verified mandate =
  refusal BEFORE the action (№845).
- **consent ledger** — the subject-side grant/revoke store (one table,
  two record kinds; the SQLite store is the SSOT of the live grant).
- **consent scope** — the non-empty scope string a grant carries
  (e.g. `gdpr`); a revoke stamps the quarantine label on the values.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the mandate object (actor + digest + window + revocation) | the GDPR consent vocabulary (Art. 7 — freely given, specific, withdrawable; the withdrawal as easy as the giving) | the RECORD DICTIONARY: `actor`/`target_digest`/`granted_at`/`expires_at`/`revoked` carry exactly those qualities as machine fields; the revoke verb is the withdrawal, always available, permanent |
| the consent ledger (grant/revoke records, TTL, scope) | the GDPR consent vocabulary (Art. 5(2) accountability, Art. 7(1) demonstration of consent) | the one-table two-kind record is the demonstrable consent history; the export is the audit surface (audited file egress) |
| `actor_verified` / the operator attestation | WebAuthn / CTAP2 (the user-verification and authenticator-attestation dictionary) | the REFERENCE DICTIONARY only: the verified class carries the «the trust anchor is outside the machine» posture (ADR-0211 §2.2); no challenge/response, no authenticator protocol on main — ABSENT — вне спеки v0.1 |
| the refusal text with the human remedy verbatim | the human-readable refusal requirement (the regulator-facing explanation for a non-developer) | `approval_refusal()` names the exact remedy command and the frozen cause class; the non-developer explanation PAGE is the N3 line — ABSENT |
| the verify verdict | the W-C portable refusal algebra (ADR-0204) | the verdict VALUE: `Allow | Deny { code, cause }` — consumed, never extended |

## Honest limits

- **No WebAuthn, no biometrics, no authenticator protocol.** Zero
  WebAuthn surface on main (verified); the operator-attestation
  vocabulary is the external dictionary only. The N3 WebAuthn
  component rides on this spec when it appears — never before.
- **The actor is a STRING, not a human.** A program-passed actor name
  carries no identity claim and its mandate is never counted
  (`actor_verified: false`, ADR-0211 §3). The spec makes NO
  identity-verification claim of any kind.
- **The trust anchor is the host.** Whoever holds the host holds the
  approval path (ADR-0211 §2.2 honest limit); the multi-host contour
  (issued on machine A, honored on machine B) needs a transferable
  proof — the variant-(а) layer, RIDING on the verified seam when the
  contour appears, not before.
- **Not a signature under a document, not a legal act, not an audit
  mechanism.** The ADR-0205 §5 boundaries are carried verbatim: the
  digest binds the action/goal, nothing more; no legal-effect claim;
  the Ledger writes the trace, the mandate answers only the live
  question «is the consent valid NOW».
- **The consent ledger is process-local.** The in-memory SQLite store
  is the bookkeeping of the run; no cross-process sync, no network
  surface. The signed-chain record (№1022) carries the grant FACT
  only — never the personal value's content.
- **The class-level digest binding.** The gate binds to
  `carrier:<name>` (the wave-75 transaction); a per-call digest
  binding is the documented future transaction — this spec does not
  claim it.
- **The roster is closed.** `HUMAN_OVERSIGHT` grows only through an
  explicit registry transaction with the gate composition in the same
  PR (№845); the frozen 14-word refusal vocabulary never grows from
  this spec.
- **Not a replacement of the grant contour.** Where a grant answers
  «may this capability act», the mandate answers «did the human
  consent to THIS action» — where both apply, the gates demand both
  (ADR-0205 §2.2). The C2/C11 boundary: the capability token carries
  the rights decision, the mandate carries the consent condition.
