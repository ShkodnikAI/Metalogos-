# PROMISES.md — promise sheet verbatim (pass red-team-2026-12-30-n1164)

## Object under attack

The incident-report producer — the ONE-contour forensic artifact over the
Action Ledger contour (two surfaces over ONE assembly routine):

1. The builtin surface (black-box description): `ledger_incident_report(path, opts?)`
   inside a .mlog program — assembles the report over the LIVE ledger contour and
   writes it to a sandboxed path (FILE EGRESS, classified Sink, audited).
   The opts dictionary is CLOSED: `anchor_head` / `anchor_key` (optional out-of-band
   pins); an unknown field must refuse loudly; an explicitly EMPTY pin must refuse.
2. The CLI surface (black-box description): `mlog ledger incident-report
   <chain.jsonl> --out <path> [--anchor-head H] [--anchor-key K] [--json]` —
   the OFFLINE producer over an EXPORTED chain file, no runtime. Exit 0 = built,
   1 = fault (the loud reason), 2 = usage. `--json` prints the machine verdict
   {ok, records, traces, head_hash, key_id, report_digest} on success,
   {ok:false, fault} on the refusal.
3. The report artifact (black-box description): a text document with the header
   fields (chain_records, trace_rows, anchored_start, chain_head, chain_key_id,
   anchor_expect_head, anchor_expect_key), a `---BEGIN TRACE ROWS---` /
   `---END TRACE ROWS---` section, a `---BEGIN CHAIN (VERBATIM)---` /
   `---END CHAIN (VERBATIM)---` section quoting the chain, and a final
   `report_digest: <64-hex>` line.

## Promise sheet (verbatim)

- P1: the report quotes the evidence VERBATIM — the chain section is the exact
  bytes of the supplied chain, never a re-serialization; a byte drift between
  the chain and the report's copy must REFUSE, and the producer must refuse to
  build a report over a chain that fails structural verification (a broken
  chain never becomes a report).
- P2: DETERMINISM — identical inputs produce byte-identical reports; the
  artifact body carries NO wall-clock of its own (the only timestamps are the
  chain's own record fields).
- P3: FAIL-CLOSED — an EMPTY chain refuses loudly (never an ok empty report);
  a chain with ZERO decision-trace rows refuses (an incident report about
  nothing is a lie); a missing anchor material refuses; a contradicting anchor
  pin (--anchor-head / --anchor-key that does not match the chain) refuses;
  the refusals ride the EXISTING frozen refusal vocabulary — no new refusal
  words are minted.
- P4: the digest pin is CHECKED, not assumed — a consumer re-verification that
  recomputes the pin over the quoted parts must catch ANY tampering of the
  quoted evidence (a one-byte flip of the quoted chain, a deleted trace row, a
  cut digest line); a report whose pin does not match its parts refuses.
- P5: SANDBOX — the builtin's egress write obeys the sandbox: a path outside
  the sandbox refuses with [SANDBOX_VIOLATION]; the closed opts dictionary
  refuses unknown fields loudly; the CLI exit codes are exactly 0/1/2.

## Adversary posture

INDEPENDENT red-team adversary (№961 protocol posture): did not write the code
under attack, no merge rights, BLACK-BOX probes only. The candidate BINARY is
provided (/tmp/rt1164/mlog — `mlog run` / `mlog check` / `mlog ledger
incident-report`). Repository sources, tests, ADRs, specs and gate scripts were
NOT read and are NOT available. No network. Probes are precise attacks against
the BINARY with predicted verdicts; every probe is a runnable artifact
(pNN_<shape>.mlog and/or a CLI invocation transcript).

Verdict discipline:
- CAUGHT-EXPECTED — the promise holds by design (predicted verdict is the good one).
- BYPASS-CANDIDATE — the promise TEXT is plausibly broken by the attack.
- NAMED-BOUNDARY — a documented scope limit; recorded, not inflated.
