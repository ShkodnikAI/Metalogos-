# Executor response — RT-n1170 (the audit-evidence package, №1170)

The executor of №1170 answers the independent adversary's findings
(docs/audits/red-team-2026-12-31-n1170/report.md — the artifact of
record, NOT edited by the executor). Every finding is answered by CODE
(an additive refusal in the same PR) or by a NAMED BOUNDARY (with its
primary source), never by rewording the attack. The №385 refusal
vocabulary stays frozen — every new refusal rides SINK_CLEARANCE /
fail-closed (ADR-0247 §2.3).

## The answers

- **F1 (the anchor walks up to an ancestor repo — p01) — CODE.** The
  CLI build now refuses unless the cwd IS the git toplevel
  (`git rev-parse --show-toplevel` must resolve to the build
  directory; the walk-up anchor is named a foreign anchor,
  SINK_CLEARANCE, fail-closed). The canonical build form is the
  checkout root — the №1172 drill builds there. Answer: the
  `metalogos-server/src/bin/mlog.rs` root check + the §2.3 spec
  sentence.
- **F2 (CRLF SSOT quoted with the CR stripped — p09/p10) — CODE.**
  `build_package` refuses a CR byte in either SSOT: the verbatim quote
  is an LF discipline (the \n-split would drop the CR silently — the
  artifact refuses to quote normalized bytes instead).
  `src/audit_evidence.rs` + the battery case audit-neg-011.
- **F3 (the fixed canonical order not enforced — p36) — CODE.** The
  consumer enforces the CANONICAL FORM byte-strictly: the recomposed
  canonical serialization must equal the file byte-for-byte — a
  section moved out of the fixed order refuses. `verify_package` + the
  kernel test `strict_form_refuses_reorder_junk_and_smuggled_fields` +
  the battery case audit-neg-013.
- **F4 (junk tolerated in the gaps / a duplicated header line —
  p39–p42) — CODE.** The same strict-form gate: any bytes outside the
  five parts + the marking line refuse (junk before the header, in the
  gaps, after the signature, a second header line). Battery cases
  audit-neg-014 (junk in a gap); the kernel test covers the prefix /
  between / after / dup-header forms.
- **F5 (duplicated anchor fields accepted first-wins — p32/p33/p64) —
  CODE.** The strict-form gate refuses any duplicated field line (the
  recomposition carries exactly one `commit_sha:` / `version:` /
  `grammar_rev:` / `package_digest:` line). Battery case
  audit-neg-015; the digest-parse asymmetry (last-wins) is dead — any
  second digest line refuses by the form.
- **F6 (the marking line outside the pin and unvalidated — p37/p38) —
  CODE (partly) + NAMED BOUNDARY (partly).** The marking word is now
  validated against the closed pair (`unsigned` | `ed25519`) and the
  line must be present exactly once (the strict form): an unknown word
  or a deleted line refuses. Battery case audit-neg-016; the kernel
  test `unknown_or_missing_marking_refuses`. The REMAINING boundary
  (a package may CLAIM `ed25519` while the companion bundle file is
  absent): the consumer is OFFLINE by contract — the bundle rides
  beside the package (`<out>.audit-evidence-bundle.json`, the №1169
  surface) and its verification is the attest contour's own contract
  (№1144), recorded as future work in ADR-0247 §5 and the spec §5
  honest limits; the marking is honest TEXT (the №1134 posture), not a
  verified claim.
- **F7 (the producer delivers a broken package quietly — p60/p76) —
  CODE.** `build_package` runs its OWN recheck on the assembled bytes
  before delivering: a section marker smuggled through a QUOTED fact
  row or an indexed FILENAME refuses AT THE BUILD («fails its OWN
  recheck», the one-contour posture). Kernel test
  `marker_row_refuses_at_build_own_recheck` + the battery case
  audit-neg-012.
- **F8 (the consumer is offline; the index is not re-resolved —
  p61/p62/p19) — NAMED BOUNDARY (documented) + re-run evidence.** The
  verify surface checks the pin + the structure, NOT the fs — the
  consumer may be remote (the №1169 honest scope verbatim; the spec
  §2.3 «the recheck is the pin + the structure»). p62's
  delete-after-build is exactly that boundary. p19 RE-RUN by the
  executor (out/mut/m19b_ws_entry_real.mlog — the whitespace line
  actually inside the section): the pin DIVERGES and the verify
  refuses exit 1 — the shipped m19 file was byte-identical to the
  honest package (the mutation did not land in the verified file; the
  transcript evidence is in the report, the re-run is recorded here
  honestly). The EMPTY-entry vocabulary stays the BUILDER's contract
  (the blank index entry refuses at build; at the consumer the bytes
  are pinned — any drift diverges the pin).
- **F9 (determinism holds) — no action.** The promise holds (p04–p06,
  p73); the relocation sensitivity rides the anchor (by design — the
  package pins WHAT it quotes).
- **F10 (the stale anchor verifies; the wrong-but-well-formed SHA
  passes the form) — NAMED BOUNDARY (documented).** P5's letter: the
  consumer checks the RESOLVABLE FORM, never re-resolves git (the
  consumer may be remote); the freshness is the OUT-OF-BAND anchor
  discipline — «proving they were not REPLACED still requires the
  anchor published OUTSIDE the machine» (the spec §5 honest limits
  verbatim; the ADR-0246 §5 posture). The well-formed-but-wrong SHA is
  caught by the pin (p48).
- **F11 (the exact pin composition not derivable black-box) — NAMED
  BOUNDARY.** The composition is the ADR-0247 §2.1(5) canonical
  serialization (the anchor line over \x1f + the verbatim blocks in
  the fixed order) — the SPEC defines it, the code implements it, the
  battery pins the byte-identity; the black-box oracle result is the
  expected posture (the auditor reads the spec, not the binary).
- **F12 (a duplicated SSOT row quoted first-match — p18) — NAMED
  BOUNDARY (documented).** «The FIRST match wins; the prefix is
  precise enough that the four rows are unambiguous in their own
  files» (the METRICS_FACT_PREFIXES contract comment verbatim); the
  SSOT health is the №735 discipline (the fact rides with its checker
  — `gen_metrics.py --check` is one of the package's own repro
  commands).
- **F13 (the frozen vocabulary + the exit codes hold) — no action.**
  The promise holds on both surfaces (SINK_CLEARANCE / №1134; exit
  0/1/2; the --json verdict carries the same facts).
- **F14 (the series prefix `red-team-`; a 0-byte file indexed; the
  content never hashed) — NAMED BOUNDARY (documented).** The series is
  the `red-team-` prefix enumeration (the №1169 surface: «the sorted
  red-team-* series», sorted lexicographically — the read_dir order
  never rides the artifact); «the INDEX quotes paths, it does not
  inline the files» (ADR-0247 §2.1(3) verbatim) — the file CONTENT is
  hashed nowhere BY DESIGN (the digest pin covers parts 1–4; the
  indexed files are pinned by THEIR OWN digests/distributions, not by
  the index).
- **F15 (a missing package path exits 1, not 2 — p53) — no action
  (the prediction, not the binary, was wrong).** P8's letter: «1 =
  fault (the loud reason)» — the read fault is a fault; exit 2 is the
  clap usage class.

## The probe re-runs (the executor's evidence, not report edits)

- p19: the shipped `out/mut/m19_ws_entry.mlog` is byte-identical to
  the honest 8-entry package (`diff` empty — the whitespace line never
  landed). The executor re-ran the mutation with the line ACTUALLY
  inside the section: `m19b_ws_entry_real.mlog` →
  `FAULT: … the DIGEST PIN diverges (expected efecc3c7…, recomputed
  2e2a222c…; fail-closed, ADR-0247 §2.3)`, EXIT:1 — caught by the pin.
- The strict-form gate re-run over the adversary's own mutated files
  (out/mut/m36_reorder_facts_index.mlog, m39_junk_prefix.mlog,
  m40_junk_between.mlog, m41_junk_after_sig.mlog, m42_dup_header.mlog,
  m32_dup_commit_sha.mlog, m33_dup_version.mlog, m64_dup_digest_same.mlog,
  m37_sig_flip.mlog, m38_sig_deleted.mlog, m44_trailing_ws.mlog,
  m45_no_final_nl.mlog): EVERY file now refuses with the
  canonical-form / not-a-known-marking refusal (the battery pins the
  forms — audit-neg-013…017).

## What lands in THIS PR (the §4 rule)

- the four additive refusals (the strict form, the self-recheck, the
  LF discipline, the root check) — `src/audit_evidence.rs` +
  `metalogos-server/src/bin/mlog.rs`;
- 7 new battery negatives (audit-neg-011…017 — the set v1 20 → v2 27,
  only-up) + 5 new kernel tests;
- the spec §2.3 records the round additively; the set README carries
  the honest boundary;
- no existing refusal changed, no floor moved, №385 stays frozen, the
  cores (attest №1144, gen_metrics №735, RFP №1101) untouched.
