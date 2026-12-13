# Typed Approval — the Human Mandate as the Typed Carrier of Consent (niche C11)

**Status: Proposed standard — ниша C11, формат v0.1 (2026-12-12).**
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
(`metalogos-server/src/bin/mlog.rs` — №957), and the machine fact
APPROVAL_COVERAGE 10000 bp (the floor `goal_approval_coverage_bp` in
`scripts/ci/gate_036_goals.txt`, only-up, the tamper traps live —
№862/ADR-0205 §4). The ADR records are
[ADR-0205](../adr/0205-typed-approval.md) over the actor-seam record
[ADR-0211](../adr/0211-verifiable-mandate-actor.md).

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
- **`ask_approval(x)`** — the request surface (№543; the category
  `bot`): sends an approval request to the human — the mandate is the
  record of the ANSWER, not the channel (ADR-0205 §5: no interaction
  channel is added by this spec).
- **`awaiting_approval`** — the office goal status
  (`src/builtins/office/goals.rs:229`): the workflow face of the same
  consent contour; it keeps its semantics, the wave builds OVER it
  (ADR-0205 §6).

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
   verbatim: `approval_refusal()` names the exact host command
   (`mlog approve carrier:<name> --actor <who> [--ttl S]`) and the
   migration-window key `profile legacy { approval: warn }` — the
   №845-form honest refusal text.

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
N2 case battery (№1098, `conformance/approval/` — 20 cases) versions
against THIS spec.

**The pins.** The regression pair rides the live tests, not this
page's prose: `tests/naryad_957_verified_mandate.rs` (the c05 flip on
both lanes — a program cannot approve itself; the migration window;
the verified path; the marking visibility; the store isolation) and
`metalogos-server/tests/naryad_957_cli_approve.rs` (the REAL binary
e2e: refuse → `mlog approve` → pass on a fresh process); the mutation
harness `scripts/mutation_verify_957.sh` (M1: counting a
program-issued mandate reds the c05 pin; M2: the same mutation drops
the gate_036 machine fact and reds `gen_metrics --check`).

## Vocabulary

- **mandate (the typed approval)** — the pure typed carrier of the
  human consent/oversight decision: actor + target digest + window +
  revocation + the verified mark (`TypedApproval`).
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
