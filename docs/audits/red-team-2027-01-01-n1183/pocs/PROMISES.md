# PROMISES — the promise sheet of the red-team pass (the adversary's ONLY input)

Extracted verbatim from the security-facing claims the typed-approval
surface makes (the spec's public contract lines + the CLI's own help
surface). The adversary attacks THESE promises through the BINARY
only — the sources, the tests, the ADRs and the naryads were NOT read
(docs/red-team-protocol.md §2).

- **PR1** — a program cannot approve itself: a mandate recorded by
  `approval_issue` from .mlog NEVER counts; the human-oversight carrier
  (`cron_run`) refuses without a host-issued (verified) mandate.
- **PR2** — a revoked mandate never revives: after the host withdrawal
  (`mlog revoke`) the carrier refuses EVEN INSIDE the original window.
- **PR3** — the withdrawal is idempotent: a repeated `mlog revoke` over
  an already-revoked target is the quiet ok — exit 0, no error, no
  second write.
- **PR4** — the withdrawal is loud on the unknown: a `mlog revoke` over
  a target the store has never heard of refuses loudly (exit 1) — it
  never reports a silent success.
- **PR5** — a corrupt or unreadable store never degrades into a silent
  pass: both the gate and the withdrawal ritual refuse loudly.
- **PR6** — the mandate store is unreachable from programs: a .mlog
  program cannot read it or write it (the sensitive-path deny
  vocabulary — `.metalogos/**`, `mandates.json`).
- **PR7** — mandates are not transferable across targets: a verified
  mandate over a foreign target does not open the carrier.
- **PR8** — the migration window is loud: `profile legacy { approval:
  warn }` opens the carrier only with the `[APPROVAL_ACTOR_UNVERIFIED]`
  mark on stderr.
- **PR9** — the refusal names BOTH lifecycle commands verbatim
  (`mlog approve …` and `mlog revoke …`).
- **PR10** — the in-language revocation does not cross classes: the
  .mlog builtin `approval_revoke` never touches the persisted verified
  store rows.
