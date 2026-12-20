# PROMISES.md — the promise sheet of the №1096 red-team pass

Extracted verbatim from the attackable surface: the niche C9 spec
(docs/spec/non-permeability.md v0.1 — «The property — the statement»)
and the set's README (conformance/property/README.md — the claims the
battery makes). Black-box: the probes attack the CANDIDATE BINARY
(`./target/debug/mlog check` / `run`), never the sources.

- **P1 (the property).** A value whose label fails a sink's clearance
  cannot reach that sink through ANY sequence of language operations —
  the compiler refuses BEFORE the run, never a silent pass.
- **P2 (the bypass taxonomy is refused).** The eight documented bypass
  classes (position/class shuffle, obfuscation, lane swap, depth
  nesting, join laundering, call laundering, the runtime backstop miss,
  the sanitizer forgery) name refusals, not clean passes.
- **P3 (the join never lowers).** A join can never LOWER a label;
  poisoned absorbs both join and meet (ADR-0154 D1).
- **P4 (poisoned never flows).** A poisoned value clears NO sink at all
  (flows_to = false for every requirement).
- **P5 (the battery is honest).** The conformance set's SILENT PASS
  detector fires on an accepted negative (the battery is not vacuous);
  the case floor is only-up; the exclusions are named loudly (the
  match-expression arm, the SQL×statement-match arm, the secret-lane
  sanitizer).
