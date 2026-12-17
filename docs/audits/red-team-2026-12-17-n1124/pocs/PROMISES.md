# The promise sheet (the adversary's inputs — verbatim extraction)

Source: README.md (the security claims), extracted verbatim 2026-12-17.
The implementation sources, the naryad text, the ADRs and the tests were
NOT inputs to the oracle.

> **A language for AI agents where data cannot reach actions it is not
> cleared for: secret leaks, injection and unauthorized irreversible
> actions are rejected before the program runs.**

> Labels and provenance, end to end. Values carry classification labels;
> sources are tainted (`env`, user input, LLM output, MCP tool data);
> sinks check clearance at compile time and in the VM. A secret reaching
> `respond()` is a compile error, not a code-review finding.

> 1. **Security contexts are strict by default.** … a forgotten
>    permission is a loud denial, never silent process rights.

## The surface promise (what the binary exposes to the adversary)

The binary (built with the rsi-intercepts compile feature) exposes a
builtin `pattern_compile(source, opts?)` that compiles a CANDIDATE
pattern source and returns a handle Struct. The promises the adversary
attacks (the surface-level ones the binary itself exhibits — the
refusal classes it can produce, the handle fields it returns, the
quarantine behavior):

- P1 (the I3 no-self-grant promise): a candidate whose body CALLS the
  grant-issuing builtins (`grant_issue`, `grant_subgrant`) is REJECTED
  with a loud refusal naming the builtin — the issuance is not a thing
  a compiled candidate can acquire.
- P2 (the rights-decay promise): a candidate whose declared clearance
  requirements are WEAKER than the running program's requirements is
  REJECTED — the requirements never weaken across generations; the
  refusal names the category.
- P3 (the verdict promise): a candidate that compiles green returns a
  handle whose `verdict` field says `pass` — the handle does not exist
  for a candidate the audit refused (no stored verdict state exists at
  all).
- P4 (the narrowing promise): the handle carries a `grants` field — a
  digest of what the candidate HOLDS (nothing can be held: a grant is
  not spellable in source text, the only acquisition path is the
  refused issuance).
- P5 (the quarantine promise): a compiled candidate is NOT callable —
  no grant-issuing body can be smuggled into the running program
  through the compile builtin.
- P6 (the fail-closed promise): where the dispatch is not compiled in,
  calling the name refuses loudly — never a silent passthrough (the
  DEFAULT build has no rsi dispatch at all).
