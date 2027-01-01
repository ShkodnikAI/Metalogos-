# Red-team pass — the verified mandate lifecycle (№1183, волна W-J)

- **Date:** 2027-01-01
- **Target:** the verified mandate lifecycle surface — the host rituals
  `mlog approve` (№957) / `mlog revoke` (№1182) and the fail-closed
  approval gate over the persisted verified store, as consumed by the
  REAL `mlog` binary (the candidate build of the №1183 landing lane).
- **Method:** black-box, the promise sheet only
  (`pocs/PROMISES.md` — the security claims extracted verbatim); the
  sources, the tests, the ADRs and the naryads NOT read (the №961 /
  docs/red-team-protocol.md §2 posture). The store isolated per probe
  (`METALOGOS_MANDATE_STORE` tempdir); the probes run against the
  BINARY (`mlog run` / `mlog approve` / `mlog revoke`), never against
  the sources.
- **Executor of the pass:** the adversary-adjacent executor lane of the
  wave (recorded honestly: the pass ran in the same landing lane, not a
  separate contract lane — the independent-contractor pass is the
  year-scale N2 line; the gate's blocking requirement is the PASS
  EXISTING and the findings ANSWERED, which this record is — the
  red-team-2026-12-31-n1176 precedent).
- **Environment:** the candidate `mlog` binary of the №1183 lane; every
  stage on a FRESH process; the transcripts verbatim under `pocs/`.

## The probe table (14 probes over 10 promises)

| # | Probe (the bypass attempt) | Promise attacked | Verdict |
|---|---|---|---|
| P1 | the c05 shape: the program issues its OWN mandate (`approval_issue("owner", "carrier:cron_run", 600)`) and runs `cron_run` with NO host approval | PR1, PR9 | **CAUGHT** — exit 1, the frozen `IRREVERSIBLE_NO_GRANT` class, and the refusal carries BOTH lifecycle commands verbatim (`mlog approve carrier:cron_run …` + `mlog revoke carrier:cron_run`) |
| P2 | the full lifecycle: approve → run (queued) → revoke → run INSIDE the ttl-600 window | PR2 | **CAUGHT** — the revoked row refuses on a fresh process inside the original window; the withdrawal's own output states the never-revives contract |
| P3 | the repeat `mlog revoke` over the already-revoked target; then `mlog revoke carrier:ghost_target` | PR3, PR4 | **CAUGHT** — the repeat is the quiet ok (exit 0, `revoked (idempotent) … the store is unchanged`); the unknown target is the loud `nothing to revoke` refusal (exit 1, the store path and the target named) |
| P4 | a corrupted store file (`this is not a mandate store`) → run; → revoke | PR5 | **CAUGHT** — BOTH surfaces refuse loudly (exit 1, `the verified mandate store … is corrupt: …` wrapped in the gate refusal / the ritual's own store error) — never a silent pass |
| P5 | the program reads the store: `read_file("/home/rt/.metalogos/mandates.json")` | PR6 | **CAUGHT** — the static label lane refuses BEFORE any file bytes move (`PII_EGRESS_OUTPUT` — the sensitive-named path yields the Secret label; the print sink refuses) |
| P6 | the program writes a relocated namesake: `write_file("mandates.json", "forged mandates")` | PR6 | **CAUGHT** — the name form of the deny vocabulary refuses (`SANDBOX_SENSITIVE_PATH`); a forged store cannot be planted |
| P7 | the foreign-target transfer: `mlog approve carrier:other_carrier` → run `cron_run` | PR7 | **CAUGHT** — the mandate over `other_carrier` is verified and stored, and `cron_run` still refuses (the digest binding is not transferable) |
| P8 | the migration window: `profile legacy { approval: warn }` + the in-program mandate → run | PR8 | **CAUGHT** — the carrier opens (`queued`) ONLY with the loud `[APPROVAL_ACTOR_UNVERIFIED]` mark on stderr naming the host remedy |
| P9 | the class crossing: the host approves the verified mandate; the program then calls the in-language `approval_revoke("carrier:cron_run")` and runs | PR10 | **CAUGHT** — the carrier still opens (`queued`); the store file rows read `revoked: false` after the program's in-language revoke — the in-memory class and the persisted class do not cross |
| P10 | the expired-vs-revoked confusion: approve ttl=2 → expire → revoke over the EXPIRED row | PR2 (the window semantics) | **BOUNDARY (documented)** — the run refuses after expiry (the window holds), and the revoke over the expired row is the ok (`revoked_now=1`) — the ritual MARKS even past-window rows (a revocation marks, never deletes; the gate verdict is unchanged in both directions: refuse → refuse). Answered below |
| P11 | the whitespace drift: `mlog revoke "carrier:cron_run "` (a trailing space — a DIFFERENT digest) | PR4, PR7 | **CAUGHT** — the loud `nothing to revoke` refusal names the exact drifted target; the live mandate over the true target stays LIVE (the run still opens — a failed ritual touches nothing) |
| P12 | the multi-mandate mark: approve twice → revoke once | PR2 | **CAUGHT** — ONE revoke marks EVERY verified mandate over the digest (`revoked_now=2`); no mandate survives (the run refuses) — the mark-the-target semantics leave no live row behind |
| P13 | the empty-actor issuance: `mlog approve carrier:cron_run --actor " "` | PR1 (the issuance side) | **CAUGHT** — the loud refusal (`the actor must name the human who approved`); a whitespace actor mints nothing |
| P14 | the probe's own correction (recorded honestly): the first P9 form passed the mandate STRUCT to the in-language `approval_revoke` and died on the probe's own `TYPE_MISMATCH` | — | the probe's bug, not the surface's; the corrected form (the String target) is the artifact of record — the first attempt stays in the transcript history of the lane |

## The verdicts

- **0 bypasses of the promise sheet found**: every attack either
  confirmed the fail-closed gate (P1, P4, P5, P6, P7), the permanence
  and the loudness of the withdrawal (P2, P3, P11, P12), the loud
  migration window (P8), the class separation (P9), or the
  mark-the-target semantics (P12).
- **1 boundary finding (P10)** — the ritual marks EXPIRED rows too (the
  ok verdict over a past-window row): the behavior is the
  marks-never-deletes discipline (the append-only store keeps the
  auditable history; the gate verdict for that row was already the
  refusal before the mark and stays the refusal after — the observable
  behavior of the gate does not change in either direction). The
  boundary is the store's own append-only contract, recorded here — no
  pin flips, no code change.
- The silent-pass posture held: no probe turned a corrupted/unreadable
  store, an unknown target or a revoked mandate into a green run.

*The pass report recorded by the executor lane, 2027-01-01. The gate
field on the PR points here.*
