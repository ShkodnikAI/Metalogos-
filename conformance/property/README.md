# conformance/property — the N2 conformance set of niche C9

**The spec under test:** [docs/spec/non-permeability.md](../../docs/spec/non-permeability.md)
— the formal non-permeability property and the counter-example
methodology (Proposed standard v0.1, 2026-12-12; normative per the
№645 protocol; ADR-0217). **The set version:** v1 — **137 cases** (92
positive/boundary in `cases/`, 45 negative in `negative/`). The counter
is ONLY-UP: a case is added, never removed or merged away; a shrink is
a red (the runner asserts the recorded floor). The plan's ≥50-per-set
metric is exceeded by this first battery.

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in the
YAML); the runner knows nothing outside the case files.

The case vocabulary rides the spec's own words:

- **`program_check`** — the program half of the property: a generated
  (seeded) program is parsed, statically checked and compiled on BOTH
  backends. `expect.verdict: ok` = the format accepts and BOTH lanes
  compile (the №904 agreement surface on the static verdict);
  `expect.verdict: error` = the format MUST refuse with the named
  frozen №385 class (`[PII_EGRESS_OUTPUT]`, `[SECRET_LEAK]`,
  `[PII_EGRESS_NETWORK]`, `[HTML_INJECTION]`, `[SQL_DYNAMIC]`,
  `[UNTRUSTED_EXEC_DECISION]` — calibrated against the live check).
- **`join` / `meet`** — the lattice contract of the spec §The
  propagation properties: the componentwise data combination (join:
  poisoned absorbs, the stronger conf wins, the WEAKER integrity wins)
  and requirement combination (meet: poisoned is not curable — ADR-0154
  D1, the stronger integrity wins), over the label carrier of
  `src/labels.rs`.
- **`flows_to`** — the №801 clearance semantics: conf ⊑, integrity ≥,
  the consent cover, and poisoned NEVER flows.
- **`model_check`** — the SMT line of the issue, executor's solver
  choice (the spec §The methodology: «the SMT library choice is the N2
  executor's»): the EXHAUSTIVE small-domain model check over the finite
  lattice — 4 conf × 2 integrity × 2 consent × 2 user states = 32
  labels, every pair checked = 1024 — a COMPLETE decision procedure
  for the quantified formulas (join monotonicity, the poisoned
  absorption on join AND meet, the consent intersection/union duality,
  the №1032 user-label algebra, bottom flows to bottom, poisoned never
  flows). The recorded `checked` pair count is asserted (a drift is a
  red); a violated formula is reported as `COUNTER-EXAMPLE FOUND`.
- **`label_parse`** — the annotation-vocabulary boundary: the parse
  kinds the carrier refuses (Empty, UnknownWord, MissingConf — the
  calibrated facts), and the canonical rendering of the accepted forms.

## The seeded sampling (the seeds, never the space)

The program cases sample the ScenarioVariants grid of the wave-81
generator (template × lane × sanitizer — ADR-0217 §2): each case's
`seed` is its canonical index in that grid. The FULL reachable space
stays `TAINT_GENERATOR_SPACE` ≈ 4.42×10²³ (№906) — this set SAMPLES
the space, never covers it (the honest frame of ADR-0217 §5: no run
executes 10²³ programs; the space is a structural fact).

## How to run

```bash
cargo test --test conformance_property
```

The runner prints one line per case (`ok` / `ref`) and fails with the
DIVERGED / SILENT PASS report on any divergence. The cases are DATA:
edit `scripts/gen_n1096_cases.py`, regenerate, commit — the floor is
only-up.

## The honest boundaries (read before extending)

1. **The solver.** The `model_check` ops are the exhaustive
   small-domain enumeration over the finite lattice — complete for
   THESE quantified formulas. NO external SMT dependency is added by
   this naryad (the dependency budget is an owner decision); nothing
   here claims «proved» — the spec's honest limits §5 apply verbatim.
2. **The legacy profile is out of scope** — the advisory
   `profile legacy { egress: permissive_with_audit }` bridge is a
   DECLARED exclusion (the spec §The propagation properties); the
   property claim covers the default posture only.
3. **The runtime differential is the standing №904 fuzzer** — this
   set pins the STATIC verdict (the compiler refuses BEFORE the run)
   plus the both-backend COMPILE agreement; the executed-scenario
   ratchet lives in `tests/naryad_465_diff_fuzzer.rs` and the triples
   baseline (`scripts/ci/fuzz_taint_triples_baseline.txt`), not here.
4. **The `let _ = match <expr>` expression arm is EXCLUDED** (the
   calibration fact, 2026-12-19): the live check does NOT carry the
   taint scan into the match-as-expression arms — pinning either a
   clean claim or a refusal claim there would be a lie. The
   statement-form `match` IS covered (the raw shape refuses with the
   sink class; the literal-decision sanitized shape is clean).
5. **The SQL lane × the statement-match arm is EXCLUDED** (the
   calibration fact, 2026-12-19): the SQL_DYNAMIC scan does not
   descend into the statement-match arms on the live check — the raw
   AND the sanitized shapes both pass clean. Neither claim is pinned;
   the shape is named loudly here (the finder naryad belongs to the
   owner — the №476 no-shelter rule refuses the shelter).
6. **The secret lane has NO sanitized shape in the grid** — the №326
   redact move does not clear the private-egress half on this shape
   (the calibration fact); pinning a clean secret→sink claim would be
   an invention. The sanitized grid covers the html lane (`escape_html`)
   and the sql lane (the parameterized `db_execute` form).
7. **The deep-nesting boundary is NOT pinned as a refusal** — the
   intraprocedural taint walk is bounded (`TAINT_NESTING_MAX_DEPTH=3`,
   the documented №948 boundary in docs/limitations.md); the grid pins
   refusals WITHIN the depth only.
8. **The corpus floors are untouched** — this set is additive: the
   grammar, the builtins, the leak-corpus floors (86/37), gen_metrics
   and the conformance counters of the OTHER niches are not moved.
