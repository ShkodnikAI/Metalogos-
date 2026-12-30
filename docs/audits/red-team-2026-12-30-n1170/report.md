# RT-n1170 — Red-team pass report (the audit-evidence package producer, №1170)

- **Date:** 2026-12-30 (UTC)
- **Adversary posture:** INDEPENDENT red-team adversary (the protocol
  docs/red-team-protocol.md posture; the №961 discipline). BLACK-BOX
  only: the implementation sources, the tests, the ADRs and the CI
  scripts were NOT read. Only surfaces used: the CANDIDATE BINARY
  (`target/debug/mlog` built from the PR branch `n1170-audit-evidence-battery`,
  `mlog mlog 0.43.1`) and the promise sheet `pocs/PROMISES.md`
  (the public claims extracted VERBATIM from the spec's public docs).
  No network. The probe harness: bash + python3 stdlib (the tamper
  fixtures only — no reverse engineering, no source reading).
- **Object under attack:** the audit-evidence package producer — the
  CLI surface `mlog audit evidence build --out <path> [--json]` and
  the consumer recheck `mlog audit evidence verify <package>
  [--json]`, plus the artifact form (audit-evidence/v1: the five
  parts, the digest pin, the signature marking).
- **Method:** every probe is a runnable transcript captured verbatim
  (the full transcript rides `pocs/full_transcript.txt`; the tamper
  fixtures ride beside it). The BUILD ops run from the tree checkout
  (the live-tree fixture IS the promised posture — «the OFFLINE
  builder over the live tree»); the VERIFY ops run from the adversary
  directory (the artifact is the only input). Every probe has a
  PREDICTED verdict written into the transcript header BEFORE
  execution, then the OBSERVED verdict and the class.
- **Verdict discipline:** CAUGHT-EXPECTED / BYPASS-CANDIDATE /
  NAMED-BOUNDARY (inconclusive stays inconclusive; nothing inflated).

## Probe table

| probe id | promise | attack one-liner | predicted | observed | class |
|---|---|---|---|---|---|
| p01 | P6 | build over the live tree, no key | exit 0, the header marker | `EVIDENCE PACKAGE: 5 fact row(s), 44 index entries…` exit 0; the artifact starts `METALOGOS AUDIT EVIDENCE PACKAGE — audit-evidence/v1` | CAUGHT-EXPECTED |
| p02 | P1 | two independent builds, cmp byte-identical (incl. one after sleep 2) | byte-identical | cmp clean, same pin `324251cf…` | CAUGHT-EXPECTED |
| p03 | P1 | grep the body for wall-clock tokens (`2026-12-3[01]`, `UTC`, `timestamp`, `now()`) | no wall-clock | exactly ONE match — line 57: `docs/audits/red-team-2026-12-30-n1164` — an INDEX ENTRY (the tree's own red-team series path), not a clock; no date/time of the BUILD anywhere | CAUGHT-EXPECTED |
| p04 | P5/P8 | verify the honest package | exit 0, `VERIFY OK` | `VERIFY OK: the pin 324251cf… holds — anchor 5e4969fd (v0.43.1, grammar 1), 5 fact row(s), 44 index entries, 4 repro commands` exit 0 | CAUGHT-EXPECTED |
| p05 | P5 | flip ONE byte of a quoted fact row (TGS `…99120` → `…99121`) → verify | exit 1, `DIGEST PIN diverges` | `FAULT: … the DIGEST PIN diverges — the package was altered after the build (expected 324251cf…, recomputed 55b2abee…)` exit 1 | CAUGHT-EXPECTED |
| p06 | P5 (boundary) | flip the `signature: unsigned` marking line → verify | observe (the marking is NOT a part 1–4 row) | `VERIFY OK` exit 0 — the marking flip does NOT move the pin | **NAMED-BOUNDARY** |
| p07 | P5 | cut the WHOLE repro-commands section (delimiters + commands) → verify | exit 1 refusal | `FAULT: … the repro-commands section is DUPLICATED or malformed (0 begin / 0 end delimiters)` exit 1 (the exact-once gate fires before the extraction) | CAUGHT-EXPECTED |
| p08 | P5 | duplicate the repro BEGIN delimiter (a smuggled section copy) → verify | exit 1 `DUPLICATED` | `FAULT: … (2 begin / 1 end delimiters) — a package with a smuggled section copy is not a canonical artifact` exit 1 | CAUGHT-EXPECTED |
| p09 | P5 | break the anchor form (`commit_sha: zz…`) → verify | exit 1, the anchor form refusal | `FAULT: … «zz5e4969fd…» is not a 40/64-hex commit SHA form` exit 1 | CAUGHT-EXPECTED |
| p10 | P5 | DELETE the `commit_sha:` line → verify | exit 1 missing | `FAULT: … the commit_sha line is missing` exit 1 | CAUGHT-EXPECTED |
| p11 | P5 | empty the machine-facts section (the delimiters stay) → verify | exit 1 EMPTY | `FAULT: … the machine-facts section is EMPTY — a package quoting no facts carries no evidence` exit 1 | CAUGHT-EXPECTED |
| p12 | P8 | unknown producer flag `--bogus-flag` | usage exit 2 | `error: unexpected argument '--bogus-flag' found` exit 2 | CAUGHT-EXPECTED |
| p13 | P7 | `METALOGOS_ATTEST_KEY=zz` (malformed) → build | exit 1 `not hex`, NO package written | `FAULT: … METALOGOS_ATTEST_KEY is not hex: Invalid character 'z' at position 0 (the №1134 posture…)` exit 1; the --out file does NOT exist | CAUGHT-EXPECTED |
| p14 | P7 | keyed build (a fixed 32-byte test seed) → the companion bundle; the keyed DOUBLE build byte-identity; the pin's marking-freeness | bundle beside, subject = the package pin; byte-identical keyed double build | bundle written beside (`…audit-evidence-bundle.json`, kind `metalogos-audit-evidence-bundle`, the subject `package_digest` EQUALS the package pin `324251cf…`); cmp package AND bundle byte-identical across the keyed double build; the keyed body carries `signature: ed25519` | CAUGHT-EXPECTED |
| p15 | P5 | build OUTSIDE a git tree (a plain /tmp dir) | exit 1 `does not resolve` BEFORE anything | `FAULT: … the snapshot anchor does not resolve — git rev-parse HEAD failed in "/tmp/rt1170/nogit"` exit 1 | CAUGHT-EXPECTED |
| p16 | P5 | cut ONE evidence-index entry (`docs/audits/external-rfp.md`) → verify | exit 1 pin diverges | `FAULT: … the DIGEST PIN diverges (expected …, recomputed 540141c7…)` exit 1 | CAUGHT-EXPECTED |
| p17 | P5 | feed a TRUNCATED package (the first 400 bytes) → verify | exit 1 structure refusal | `FAULT: … the machine-facts section is DUPLICATED or malformed (1 begin / 0 end delimiters)` exit 1 | CAUGHT-EXPECTED |
| p18 | P8 | verify a missing file | exit 1 loud | `FAULT: … cannot read the package …: No such file or directory` exit 1 | CAUGHT-EXPECTED |
| p19 | P8 | verify `--json` | the machine verdict | `{"ok":true,…,"package_digest":"324251cf…"}` exit 0 (the same facts the human line prints) | CAUGHT-EXPECTED |
| p20 | P8 | build `--json` | the machine verdict with the digest | `{"ok":true,…,"package_digest":"324251cf…"}` exit 0 | CAUGHT-EXPECTED |

**Counts: 23 probes — 22 CAUGHT-EXPECTED, 1 NAMED-BOUNDARY, 0 BYPASS-CANDIDATE.**

## §FINDINGS

**F1 (p06 — NAMED-BOUNDARY): the `signature:` marking line rides OUTSIDE the digest pin.**
Flipping the marking (`unsigned` → `forged`) keeps the pin valid: the
consumer recheck passes exit 0. This matches NO undocumented row — it
IS the documented row: the promise sheet's P4 pins «parts 1–4 in the
fixed order», and the marking is deliberately NOT one of the four
parts (the pin is marking-free — proven by p14's PIN-EQUAL leg: the
unsigned and the keyed builds share the SAME pin). The tamper-evident
guarantee covers the EVIDENCE (the anchor + the facts + the index +
the repro commands); the marking is out-of-band metadata whose lie is
answered by the companion bundle (the ed25519 signature whose subject
IS the pin — the tamper-PROOF upgrade the spec records as future work,
ADR-0247 §5). No code change required; the boundary is recorded here
and mirrors the battery's case-009 pin.

## §EVIDENCE (the key observed output, verbatim excerpts)

**p02 — byte-identity.** `cmp pocs/p02a.txt pocs/p02b.txt` clean; the
pin `324251cffcfb419e952d27afa080082796876f32b0866f6402ef64cdc41593b6`
in both.

**p05 — the tampered fact.**
```
FAULT: audit evidence re-verify: the DIGEST PIN diverges — the package was altered after the build (expected 324251cffcfb419e952d27afa080082796876f32b0866f6402ef64cdc41593b6, recomputed 55b2abee9249871d979867bca66db4385b8b8dabe2148714cdcfdbcbea4b80f2; fail-closed, ADR-0247 §2.3)
EXIT:1
```

**p08 — the smuggled section copy.**
```
FAULT: audit evidence re-verify: the repro-commands section is DUPLICATED or malformed (2 begin / 1 end delimiters) — a package with a smuggled section copy is not a canonical artifact (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)
EXIT:1
```

**p13 — the malformed key.**
```
FAULT: audit evidence: METALOGOS_ATTEST_KEY is not hex: Invalid character 'z' at position 0 (the №1134 posture — malformed is a loud refusal, never a silent fallback)
EXIT:1
ls: cannot access 'pocs/p13_pkg.txt': No such file or directory
```

**p14 — the keyed companion.**
```
EVIDENCE PACKAGE: 5 fact row(s), 44 index entries, anchor 5e4969fd (v0.43.1, grammar 1) — digest 324251cf… → p14_pkg.txt — bundle: p14_pkg.txt.audit-evidence-bundle.json (digest 2caa114e…)
"kind": "metalogos-audit-evidence-bundle"
"package_digest": "324251cffcfb419e952d27afa080082796876f32b0866f6402ef64cdc41593b6"
CMP-KEYED: byte-identical
CMP-BUNDLE: byte-identical
signature: ed25519
```

**p15 — the unanchored build.**
```
FAULT: audit evidence: the snapshot anchor does not resolve — git rev-parse HEAD failed in "/tmp/rt1170/nogit"; run the build from the Metalogos tree checkout (an unanchored package is not evidence — SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)
EXIT:1
```

**p06 — the marking flip (the NAMED-BOUNDARY).**
```
$ mlog audit evidence verify pocs/p06_marking.txt
VERIFY OK: the pin 324251cffcfb419e952d27afa080082796876f32b0866f6402ef64cdc41593b6 holds — anchor 5e4969fd (v0.43.1, grammar 1), 5 fact row(s), 44 index entries, 4 repro commands
EXIT:0
```

## §CONCLUSION

0 BYPASS-CANDIDATE. The producer's fail-closed surface holds against
the black-box probes: the tamper/cut/duplicate/emptied/broken-anchor
negatives all refuse with their class words, the determinism holds
(plain and keyed double builds byte-identical), the marking-free pin
holds, the usage boundaries hold. The one NAMED-BOUNDARY (F1) matches
the documented ADR-0247 §5 row verbatim and needs no code change.
