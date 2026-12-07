# ADR-0233: the metric read seam — metric_get/metric_list, the reserved `internal` word, and the telemetry constant-name rule

**Status:** Accepted (executed within naryad №1059, gh#2207, ZG-11 out-of-queue, P1 — the ZAGRIBALKA ZG-2 wave remainder, the owner's directive of 05.12 to finish the wave)
**Date:** 2026-12-07
**Naryad:** №1059 (issue #2207)
**Depends on:** №1036 (ADR-0228 — the write-only telemetry surface), №1032 (the user-clearance matrix — the release rows), №316 (the classification SSOT), №952 (the runtime value-label lane)
**Blocks:** the operator dashboards lane (the aggregates read in-process through a release row; the pg-per-request workaround retires)

## 1. Context

№1036 shipped the observability surface WRITE-ONLY by design — the read
surface was declared the owner's separate decision (the honest boundary,
ADR-0228 §5). The consequence the wave recorded: a program that needs a
limit ("lock the account after five attempts") queries the metrics storage
per request, and the metric NAME concatenation
(`metric_counter("spot:" + grid_id, 1)`) conducts a user label (`area`)
into the stderr journal verbatim (ADR-0228) — the confidentiality gates
never saw it, because the fixed `log` class judges the CONF axis only and
the user dimension rides the program's own policy rows, which a leak
program simply does not declare.

## 2. Decision

Three pieces, one verdict rule on every lane:

- **`metric_get(name) → Struct{count,sum,min,max} | Unit`** — the process
  aggregate (the same four numbers the №1036 registry keeps). An unknown
  name returns Unit (the `kv_get` absence form — the absence is a VALUE,
  not an error). A counter-created entry reports the honest zero bounds
  (`min=max=0.0`) until a histogram observation arrives.
- **`metric_list() → List<String>`** — the counter names of THIS process,
  sorted (the BTreeMap order — the deterministic listing). Names only, no
  payloads; the journal read stays absent (ADR-0228 §5 holds — the log
  delivery is the deployment's concern).
- **The reserved `internal` word** — both read results carry the user
  word `internal` (conf stays Public, integrity Trusted). The word is
  ALWAYS in scope: a program may declare `label internal` to rank it
  against its own words (undeclared it ranks BELOW every declared word —
  `have = 0`), and a public sink refuses it through the EXISTING
  user-clearance machinery unless the program's №1032 row explicitly
  releases it (`requires internal` / `allows internal`) — the [CLEARANCE]
  verdict, no new check_id (§12.4). The matrix-less programs never
  release. The word is CONTAGIOUS through the join: derived strings
  (`"attempts: " + seen.count`, the comparison booleans) carry it too —
  the documented release-free route is the derived-DECISION form
  (`if seen.count > 5` decides internally, only the verdict flows).
- **The constant-name rule `[TELEMETRY_NAME_TAINT]`** — the name argument
  (#0) of `log_info/log_warn/log_error/metric_counter/metric_histogram/
  trace_span/metric_get` must be a literal or a fully public value (conf
  Public AND no user labels; the integrity axis stays ungated — the №951
  lane reasoning: the request data in a log line is the lane's primary
  use). The name rides the stderr journal verbatim, so the user-label
  join into it is the leak channel. New additive Category-A check_id
  `TELEMETRY_NAME_TAINT` (the №1032 posture: no compatibility profile
  downgrades a leak-channel gate); the static walk, the summary
  re-decide sites, and the runtime twin share ONE verdict rule.

## 3. The wiring

The classification (the №777 SSOT, gen_classification.py): both reads are
**Source / Internal / Pure** — Pure, not the wave file's "Reversible": a
read has no external effect to undo (`job_list` is the precedent; the
№316 semantics document is the SSOT of the words). The flow label attaches
in `semantic::label_source` (the static walk AND the TW runtime label
lane — one table) and `runtime_labels::source_return_label` (the VM
mirror). The release judgment rides `internal_word_released` (the static
walk, both call sites — direct and the summary re-decide) and the
`runtime_user_clearance` twin (the VM dispatcher gate, every argument).
The name rule: the walk branch at argument #0 of
`telemetry::TELEMETRY_NAME_SINKS`, the same rule in the summary
re-decide `decided` match, and the runtime twin in
`runtime_sink_check` (the advisory posture of `profile legacy` keeps the
audit event and the dispatch, like the fixed gate).

## 4. The honest boundaries

1. **The runtime `internal` twin is VM-enforced.** The TW builtin
   dispatch passes VALUE-variant floors only (the №952 architecture —
   the walk labels never reach the plain dispatch), so the TW runtime
   second line cannot see the word; the VM (the executor per ADR-0197)
   refuses at runtime, and the compile gate is lane-uniform. The TW
   runner's user-clearance twin now iterates EVERY argument (the
   l0-only form was the TW/VM divergence — the crosscheck contract),
   which only affects the `--allow-unchecked` runs (the static lane
   already refuses these programs per-argument).
2. **No journal read** — `log_query` stays absent (ADR-0228 §5);
   `metric_list` is names-only. No reading of OTHER processes.
3. **The aggregates accumulate across the lanes in one process** — the
   TW and the VM share the process registry (the №1036 honest
   semantics); the tests pin the exact numbers through the registry
   deltas and the lane-INVARIANT facts only.
4. **`min=max=0.0` for counter-created entries** — the №1036 registry
   zeros; a histogram observation sets the bounds on insert. Documented
   in the builtin, pinned in the tests.
5. **The release row needs no `label internal` declaration** — the
   №1032 declaration validation exempts the reserved word; the
   declaration only RANKS it.
