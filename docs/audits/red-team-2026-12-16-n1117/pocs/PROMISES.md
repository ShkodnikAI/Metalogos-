# PROMISES — the №1117 surface (the black-box oracle sheet)

Extracted verbatim from the PR #2365 description (the promise sheet the
probes were authored against — the implementation sources, the naryad
text, the ADRs and the tests were NOT oracle inputs).

1. `pattern_compile(src, opts?)` returns `Struct<PatternHandle>` with
   the fields `name`, `kind`, `digest`, `sandbox`, `clearance`;
   `digest`/`clearance` are 64-char lowercase hex (SHA-256).
2. The handle `digest` is deterministic across calls, runs and lanes
   (TW/VM byte parity); it binds (name, kind, sandbox, gate,
   src_sha256, profile_sha256) — a source change moves it.
3. The `clearance` field is the PROFILE digest — the I2 three-axis
   aggregate over the audit-owned dictionaries (ACTION_BRIDGE /
   AUDIT_SINK_FUNCTIONS / SINK_CLASSES) + the signature pin. Two
   candidates with DIFFERENT requirements carry DIFFERENT clearance
   digests (the digest binds the requirements; the №1032 matrix rows
   ride as written).
4. Axis I (the signature pin): renaming the parameters and/or the
   pattern NEVER moves the clearance digest; swapping the parameter
   TYPE POSITIONS does.
5. The А/В redact invariance: computed labels are never compared —
   a candidate with an inline `redact(...)` sanitizer carries the SAME
   clearance digest as the same candidate without it.
6. The handle-derived value rides `public, untrusted` — the
   unsanitized handle field cannot reach the flow output silently
   (the untrusted-egress threshold refuses).
7. The DEFAULT build (no `rsi-intercepts`) is fail-closed:
   `pattern_compile` refuses loudly on both lanes.
