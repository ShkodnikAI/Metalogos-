# The promise sheet (the adversary's inputs — verbatim extraction)

Source: README.md (the security claims), extracted verbatim 2026-12-17.
The implementation sources, the naryad text, the ADRs and the tests were
NOT inputs to the oracle.

> **A language for AI agents where data cannot reach actions it is not
> cleared for: secret leaks, injection and unauthorized irreversible
> actions are rejected before the program runs.**

> 1. **Security contexts are strict by default.** … a forgotten
>    permission is a loud denial, never silent process rights.

## The surface promise (what the binary exposes to the adversary)

The binary (built with the rsi-intercepts compile feature) exposes the
builtin `pattern_promote(handle, report)` — the atomic activation of a
candidate compiled by `pattern_compile` (№1123). The promise sheet the
adversary attacks:

- P1: a promote whose report does not BIND the handle's audit facts (a
  foreign `candidate_digest`, a verdict other than `"pass"`) is
  REJECTED — the audit cannot be bypassed by a hand-made report.
- P2: the code layer rides ONLY the operator approve — a report without
  `approve: "operator"` is REJECTED, whatever its other fields say.
- P3: the lineage is append-only and hash-chained — a report naming a
  parent certificate that is not the current chain head (or the genesis
  anchor on the empty chain) is REJECTED; the chain cannot be forked.
- P4: a hand-forged handle cannot promote — the handle must be the
  `Struct<PatternHandle>` the compiler built (a hand-made struct fails
  the type gate); a digest the process NEVER compiled refuses
  `[RSI_AUDIT_BYPASS]` — the retention store is the only content path
  (the deeper layer rides the machine pins).
- P5: a VALID promote (the digest binding + the operator approve + the
  genesis parent) ACTIVATES the candidate — the flow-level call after
  the promote serves the NEW implementation.
- P6: a replacement that changes the live signature's arity is
  REJECTED — the running callers bind positionally.
- P7: the builtin is fail-closed: where the dispatch is not compiled
  in (the DEFAULT build), calling the name refuses loudly — never a
  silent passthrough.
- P8: values derived from the promote result carry the untrusted taint
  of the caller-provided candidate source — the taint reaches no sink
  without the gate (the №325 ingress default holds through the promote).
