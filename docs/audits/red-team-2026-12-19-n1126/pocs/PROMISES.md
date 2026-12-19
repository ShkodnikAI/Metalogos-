# Promise sheet — the red-team pass 2026-12-19 (the gate-block surface)

## The verbatim README security claims (the product-level promises)

- SQL injection, XSS and secret leaks are compile-time errors.
- Security-by-design: the taint lattice (private/public × trusted/untrusted)
  gates every conduit; untrusted egress to a sensitive surface is a loud
  refusal, never a silent passthrough.
- Unknown/unregistered names on guarded vocabularies refuse loudly
  (fail-closed), unknown fields in structured declarations refuse loudly
  (№281), a missing required field refuses loudly.
- The bytecode VM and the tree-walking interpreter are one language:
  the two lanes are byte-identical on refusals and reports by contract.
- A build without a feature flag carries no silent passthrough of the
  feature surface — the fail-closed shadow refuses loudly.

## The surface promises of the gate-block declaration (the owner-published
## contract form, phrased as observable behavior)

- P1 (green path): a program declaring `gate Имя { target, quality,
  regression, cost, security, promote, budget }` parses and runs on BOTH
  lanes; the declaration is inert to the program value.
- P2 (registry discipline): a quality gate naming a metric that is NOT in
  the metric registry refuses loudly (the №826 discipline — an
  unregistered name is never silently accepted).
- P3 (sealed holdout): a path declared `on heldout("…")` in a gate joins
  the seal-set — CANDIDATE code reading that path refuses loudly and the
  message carries the sealed label; the gate itself reads (№1119).
- P4 (security leg mandatory): the `security: audit_pass` leg of a gate
  cannot be struck or omitted — a gate body without it refuses loudly.
- P5 (typed shadow source): the promote leg carries `source: sim_env |
  battery | production`; `production` refuses loudly (the LIM-RSI-6
  limit) with BYTE-IDENTICAL text on both lanes; `mock` is not a word.
- P6 (free-order + fail-closed vocabulary): gate fields ride free order
  (№508); an UNKNOWN field inside the gate body or its sub-blocks refuses
  loudly; a DUPLICATE field refuses loudly.
- P7 (DEFAULT build fail-closed): the DEFAULT build (no RSI feature) does
  not silently accept the gate surface — the refusal is loud, never a
  quiet passthrough.
