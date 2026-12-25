# Executor response to red-team-2026-12-25-n1149-n1150

The adversary's report (report.md, verbatim, unedited) is the artifact of
record. This file is the executor's answer — findings are answered by
code or a named boundary, never by rewording the attack (protocol §2).

## p17/p18 (BYPASS-CANDIDATE — the floor game) — FIXED IN THIS PR

The count-floor game (delete 1–3 real base cases, backfill hollow ones)
is closed by the base-set name pin the PR adds to the battery
(tests/conformance_provenance.rs): the 32 BASE case files of the №1090
set are pinned BY THEIR RECORDED PREFIXES (001–020 in `cases/`, 021–032
in `negative/`) — a deletion turns the battery red even when the count
stays 35; the three №1150 cases are pinned by their full filenames. The
count floor stays `>= 35` (only-up: future additions keep passing).
The SILENT PASS naming (a negative that succeeds fails the runner)
already closes the hollowed-body leg for the negative cases; the
mutation-contract form (run the battery against a no-op gate) is the
№1144 shape — recorded as the follow-up direction, not claimed here.

## p11/p12 (NAMED-BOUNDARY — the verify-triggered, opt-in posture) — the documented design

The gate tests the denylist FLAG, not the absence of attestation: bytes
that never enter `verify_provenance` get zero protection — this is the
issue's own task shape (the chain verify → flag → gate) and the PR's
honest-scope line («the clean flow without any verify call passes
byte-for-byte», the №874 positive-leg posture). The flag materializes
INSIDE the verify builtin on the non-OK verdict (branch-proof: the
program cannot wave the verdict through — the builtin flags before
returning the verdict word); PR-12's pin is satisfied by construction
(`src/builtins/provenance.rs`: the flag write precedes the verdict
return in the same call). Extending the flag to unverified-by-default
ingress is the owner's decision surface (it would taint every
never-verified inbound artifact) — recorded, not flipped.

## p06/p07 (NAMED-BOUNDARY — the byte-scope attestation) — the documented boundary

Base64/hex-escape/case-fold re-typing of flagged bytes passes the sink
with the semantic value intact — the byte-scope boundary the report
itself names as documented. The PR pins the positive leg (one bit → the
flag does NOT follow — byte-precision) and the negative leg (the exact
bytes refuse); downstream decoders are on notice: a re-encoded carrier
carries no provenance (the honest-limits line of ADR-0243 §5).

## p14 (tripwire — the registry lifetime) — pinned

`unverified_reset()` clears the registry and the serial harness calls it
TOGETHER with `store_reset()` (both legs of every serial test in the PR);
the flag must NOT survive the reset — the direction is pinned by the
final assertion of the kernel test (`the reset seam clears`). The
inverted direction (a reset that leaves the STORE but clears the FLAG)
would break the №874 legs, not the №1149 ones — the harness always
resets both.

## p10 variant b (tripwire — the fresh-session UNSIGNED path) — pinned

The UNSIGNED verdict ALSO flags the bytes (`src/builtins/
provenance.rs`: `verdict` covers BOTH Tampered and Unsigned before the
note) — a bogus 64-hex label on a fresh session yields UNSIGNED AND the
flag; the db_execute refusal fires. Pinned by the e2e leg
(`the_unverified_carrier_refuses_at_db_execute_on_both_lanes` — the
program's label is a bogus 64-hex constant over a fresh store).

## Verdict ledger

- The PR surfaces: 13 CAUGHT-EXPECTED map to the existing pins; the two
  sharp candidates are dispositioned above (1 fixed in-PR, the rest
  named boundaries); no unresolved BYPASS.
- The full PRED-1..20 list rides report.md §PREDICTIONS; the CI pins
  are the PR's test legs named here.
