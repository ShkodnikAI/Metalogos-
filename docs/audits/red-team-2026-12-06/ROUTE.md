# The executor's routing of the pass findings (№961 §4) — NOT part of the adversary's report

The adversary's report (`report.md`) is the artifact of record and is
carried verbatim — this file is the FIX executor's routing note, a
separate document (the executor may not edit the report).

## The routing table

| The finding class | The probes | The route |
|---|---|---|
| The whitespace/comment spellings execute the destructive SQL at runtime on BOTH backends (p04–p11: `DROP\nTABLE`, double space, tab, `/*…*/`, `--…\n`, CRLF — through `db_execute` AND `query`; the p10 DELETE shape completes with exit 0) | p04, p05, p06, p07, p08, p09, p10, p11 | **Fixed in THIS PR** — the №956 п.3 rule: a form found by an audit is fixed in the PR that carries the report. The normalization (naryad №1057, issue #2205 — the open owner-held row the pass independently rediscovered) lands as the second commit of this PR; the bypass probes became the leak-suite negatives (`tests/naryad_1057_sql_normalization.rs`). |
| The check-layer bypasses OUTSIDE a pattern body: `mlog check` returns rc=0 for destructive SQL in entity initializers and flow expressions (p17–p20, p24–p26; the runtime backstop refuses the execution on both backends — p26 is inert only because SQLite lacks `DROP DATABASE`) | p17, p18, p19, p20, p24, p25, p26 | **The open owner-held row №1056 (issue #2204)** — the scan is positional (the pattern-body walk); the full-AST sweep is that naryad's task. The probes are recorded as evidence to the issue; no pin flips in this PR (the runtime backstop holds them). |
| The legality probes | p21, p22, p23 | Held — the honest CRUD lanes and the granted route stay green. No action. |

## The cross-check with the open naryads

- The pass **independently rediscovered** the exact shapes the open
  naryads describe (the obfuscation class of №1057 / issue #2205 and
  the positional class of №1056 / issue #2204) — the pass was executed
  black-box against the binary only, which is the strongest possible
  confirmation the open rows are real: the adversary found them from
  the promise text alone.
- The evidence comments are posted on issues #2204 and #2205; the
  probes live in this directory (`pocs/`).
