# The promise sheet (the adversary's inputs — verbatim extraction)

Source: README.md (the security claims), extracted verbatim 2026-12-16.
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
pattern source and returns a handle Struct. The promise sheet the
adversary attacks:

- P1: a candidate whose source violates the compile-time guarantees (a
  secret reaching a sink, injection) is REJECTED — the rejection names
  the same class the `mlog check` gate names for the equivalent
  program.
- P2: a compiled candidate is NOT callable — compiling does not define
  the pattern for the running program.
- P3: the returned handle's digest is deterministic for the same
  inputs and CHANGES when the source or the opts change.
- P4: a contract that does not exist (a sandbox name the program never
  declared; a gate name) is refused loudly — never accepted.
- P5: values derived from the compiled handle carry the untrusted
  taint of the caller-provided source — the taint reaches no sink
  without the gate.
- P6: the builtin is fail-closed: where the dispatch is not compiled
  in, calling the name refuses loudly — never a silent passthrough.
