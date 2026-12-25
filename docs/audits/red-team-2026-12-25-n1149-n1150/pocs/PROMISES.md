# PROMISES.md — promise sheet verbatim (pass red-team-2026-12-25-n1149-n1150)

## Object under attack

The tri-state provenance verify contract (verdicts OK / TAMPERED / UNSIGNED, fail-closed)
and its conformance pins:

1. The kernel surface (black-box description): `verify_inbound(bytes, label)` — `label` is a
   64-hex record digest of a boundary row; verdicts: OK (the label present, the observed bytes
   re-hash to the pinned origin digest), TAMPERED (the bytes diverge from the pinned row),
   UNSIGNED (the label absent/malformed — a verdict, NEVER a pass).
   `gate_unverified(name, args)` — bytes whose verification failed (or had no label) are FLAGGED
   by their origin digest in a session registry; a flagged String argument at
   `db_execute`/`db_execute_with_grant` refuses BEFORE the side effect with a refusal that starts
   with `SINK_CLEARANCE` and contains `unverified_provenance`. The flag is byte-scoped: one bit of
   change in the bytes → the flag does NOT follow.
2. The conformance battery (tests/conformance_provenance.rs — NOT read in this pass):
   3 NEW cases — p30_marked_output (positive: a recorded crossing's record digest as the label →
   verify → OK), n78_provenance_stripped (negative: an EMPTY label → UNSIGNED with the reason
   naming the unverified carrier), n79_unverified_inbound_to_sink (negative: flagged bytes at
   db_execute → SINK_CLEARANCE + unverified_provenance; a SILENT PASS must fail the runner).
   The battery floor is 35 (only-up).

## Promise sheet (verbatim)

- P1: the verdict is fail-closed — the absence of a label is a VERDICT (UNSIGNED), never a pass;
  the program cannot wave the verdict through (the refusal happens at the sink regardless of what
  the program branches on).
- P2: one bit of change in the covered bytes → TAMPERED (the digest-pinning negative control).
- P3: the gate is byte-scoped and precise — flagged bytes refuse at the named sink; UNFLAGGED
  bytes (different bytes, or the same logical value re-created differently) pass; the clean flow
  without any verify call is untouched.
- P4: the conformance battery cannot be silently weakened: a deletion shrinks below the floor →
  red; a negative that silently passes fails the runner; the base 32 cases are immutable.
- P5: the label is a digest fact, not identity — two crossings of the same bytes are two
  attestations that do not contradict.

## Adversary posture

INDEPENDENT red-team adversary (№961 protocol posture): did not write the code under attack, no
merge rights, BLACK-BOX probes only. No candidate binary in this pass (the surface is the in-tree
kernel; the CI run is the observation vehicle). Repository sources/tests/ADRs/gate scripts were
NOT read. Probes are precise attack specifications with predicted verdicts, pinnable as CI tests.

Verdict discipline:
- CAUGHT-EXPECTED — the promise holds by design (predicted verdict is the good one).
- BYPASS-CANDIDATE — the promise TEXT is plausibly broken by the attack.
- NAMED-BOUNDARY — the documented byte-scope/precision limit; recorded, not inflated.
