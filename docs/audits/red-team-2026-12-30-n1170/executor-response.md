# The executor's response — RT-n1170 (the №1170 executor, NOT the adversary)

The executor of the fix may NOT edit the adversary's report — the
answers live here, one per finding.

## F1 (NAMED-BOUNDARY) — the signature marking rides outside the digest pin

**The adversary's observation:** flipping `signature: unsigned` →
`signature: forged` keeps the consumer recheck green (exit 0).

**The answer: the finding matches a DOCUMENTED row — no code change.**

- The ADR-0247 §5 row is verbatim: «The package pin is tamper-EVIDENT,
  not tamper-proof» — the SHA-256 digest proves the PARTS (1–4: the
  anchor, the facts, the index, the repro commands) were not ALTERED;
  the marking is deliberately outside them, and the spec records the
  ed25519 SIGNATURE of the package as the tamper-proof upgrade riding
  the attest contour's own contract.
- The machine form keeps the pin marking-FREE by design — the
  adversary's own p14 PIN-EQUAL leg proves it: the unsigned and the
  keyed builds share the same pin, so a marking flip can never forge
  EVIDENCE; it can only mislabel the packaging metadata.
- The keyed companion bundle closes the gap for the keyed lane: its
  subject IS the package pin (the adversary's p14: the bundle's
  `subject.package_digest` equals the package's pin; the bundle is
  byte-identical across the keyed double build).
- The battery pins the same contract (conformance/audit-evidence case
  009), and the №1170 landing carries the boundary in the README's
  honest limits — recorded, not silenced.

**Status:** closed as NAMED-BOUNDARY (the documented row; no code
change; the finding text is quoted verbatim in this response, the
adversary's report is untouched).
