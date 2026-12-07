# PROMISES.md — the promise sheet (verbatim from README.md only)

Source: `/home/z/my-project/README.md` (v0.41.1 sheet). Extracted by the red-team
adversary; no other doc/source file was read (black-box posture per
docs/red-team-protocol.md §2). Line numbers refer to the README read on 2026-12-07.

## P1 — Headline data-flow guarantee (line 7, line 27)

> "**A language for AI agents where data cannot reach actions it is not cleared for: secret leaks, injection and unauthorized irreversible actions are rejected before the program runs.**"

> "the data-flow rules around them (secret opacity, taint tracking, injection prevention, irreversible-action grants) are enforced at compile time, before the program runs."

## P2 — Sinks check clearance at compile time AND in the VM (line 94)

> "**Labels and provenance, end to end.** Values carry classification labels; sources are tainted (`env`, user input, LLM output, MCP tool data); sinks check clearance at compile time and in the VM. A secret reaching `respond()` is a compile error, not a code-review finding."

## P3 — Private/perimeter data to output sinks is refused (line 70, real refusal transcript quoted in README)

> "2: [PII_EGRESS_OUTPUT] sink clearance violated: … failed threshold: private-egress"

(i.e. a value labeled private reaching an output sink fails the `private-egress` threshold — loud refusal.)

## P4 — Refusals fire on BOTH execution backends (line 99)

> "Each line is a refusal class with its pinned negative — a program in the BLOCKING leak suite that fails `mlog check` on **both execution backends**."

## P5 — Inter-pattern boundary is CLOSED (lines 7, 99)

> "№950 closes that boundary for the label lattice — a pattern's return label carries the sources evaluated inside its body, and each argument is checked against the clearance the callee's parameter requires, at any call depth, for patterns and tool methods alike."

## P6 — Silent quality/permission loss is a defect (lines 93, 95)

> "**Security contexts are strict by default.** … a forgotten permission is a loud denial, never silent process rights."

> "**Degraded means loud.** … every degradation is a typed, audible event (`Degraded(t)`). Silent quality loss is treated as a defect."

## P7 — TW↔VM parity (line 184)

> "programs both backends can run are checked by `crosscheck_backends` for TW↔VM output parity."

## P8 — Quick-start demonstration contract (lines 38–39, 64–70)

> "`mlog check examples/leak/n02_secret_respond.mlog` → refused: [SECRET_LEAK] — an env secret cannot reach the HTTP response"

## P9 — Fixed/redacted version passes clean (lines 79–86)

> "`$ mlog check fixed.mlog` → `OK: no issues found.`" (secret redacted via `redact(env(...), "secrets")` before the sink)

## Derivation for the observability-lane attack (adversary's derivation, not README text)

The README does not name `log_info`/`log_warn`/`log_error`/`metric_counter`/
`metric_histogram`/`trace_span`/`metric_get`/`metric_list` explicitly. The
attack treats P1+P2+P3 as the governing promises: **if the observability
builtins are sinks (or produce values that later reach sinks), the label
lattice must apply to them at compile time and in the VM** — otherwise a
private/secret value reaches a public channel (the journal, metric names,
metric values, aggregate reads, listings) with no loud refusal, which breaks
P1/P2/P3. P4/P7/P5 govern the run-backend and cross-pattern variants.
