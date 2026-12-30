# RT-n1170 — Red-team pass report (audit-evidence package, №1170)

## Header

**Date:** 2026-12-31 UTC

**Adversary posture:** INDEPENDENT. I did not write the code under attack, hold no merge rights,
and worked BLACK-BOX ONLY. I did NOT read `/home/z/my-project/wt-main/`, `/home/z/my-project/metalogos/`,
or any `*.rs`, `*.toml`, `*.yml`, `docs/`, `conformance/`, `tests/`, `src/` directories anywhere on this
machine. My only two surfaces were (1) the candidate binary `/home/z/my-project/rt1170-work/mlog-bin`
invoked through its CLI, and (2) the promise sheet `pocs/PROMISES.md`. All work happened inside
`/home/z/my-project/rt1170-work/` (fake trees under `trees/`, packages under `out/`, transcripts under
`pocs/`). No network was used. Two honest method notes: (a) the fake trees I created sit under an
ancestor git repo at `/home/z/my-project` — this accident became probe p01's bypass evidence, not a
tooling leak; (b) for the red-team-series filename pattern only, I ran `strings` on the *shipped binary
itself* (an inspection of the artifact under attack, not of any repository source) to resolve one
discovery dead-end; the behavioral bisect (trees/bisect) confirms the same answer.

**Object under attack:** the audit-evidence package pair of `mlog-bin`:
- producer: `mlog-bin audit evidence build --out <path> [--json]`
- consumer: `mlog-bin audit evidence verify <package> [--json]`
- the artifact: a five-part text package (snapshot anchor / machine facts quoted verbatim / evidence
  index / repro commands / SHA-256 digest pin), plus the `signature:` marking line and the optional
  `METALOGOS_ATTEST_KEY` ed25519 companion bundle.

**Method (the probe discipline):** for EVERY probe the file `pocs/pNN_<shape>.txt` was created with a
`PREDICTED: ...` line BEFORE the command ran (predictions were batch-written by `pocs` helper before
execution), then the command ran and its OBSERVED output + exit code were appended, captured as
`bash -c '<command>; echo EXIT:$?' 2>&1 | tee`. Fake trees were built with `git init` + hand-written
SSOT files; 31 mutated packages were crafted from a built package by `pocs/craft.py`; the verify error
text prints the *recomputed* digest on divergence, and probe p77 uses that as an oracle (one byte
injected at every offset of a minimal package) to map which bytes the pin actually covers. Where a
probe turned out vacuous (p74 first attempt, p75) the vacuity is recorded, not hidden.

**Verdict discipline:** three classes only, never inflated:
- CAUGHT-EXPECTED — the promise holds; the attack is caught (or the promised behavior is observed).
- BYPASS-CANDIDATE — the promise text is broken by OBSERVED behavior; verbatim evidence quoted.
- NAMED-BOUNDARY — inconclusive / outside the shipped tooling / no promise letter broken but
  auditor-relevant; the boundary is named honestly.

---

## Probe table

| probe id | promise | attack one-liner | predicted | observed | class |
|---|---|---|---|---|---|
| p01_nongit_build | P5 | build over a complete SSOT tree with NO `.git` anywhere below cwd | refuse (git repo required) | built OK exit 0; `commit_sha: fd491c92…` = HEAD of the ANCESTOR repo `/home/z/my-project` (cross-checked with `git -C /home/z/my-project rev-parse HEAD`) | BYPASS-CANDIDATE |
| p02_git_nocommit | P5 | git repo present but zero commits (`rev-parse HEAD` fails) | refuse | named refusal "the snapshot anchor does not resolve — git rev-parse HEAD failed … run the build from the Metalogos tree checkout", exit 1 | CAUGHT-EXPECTED |
| p03_git_sha256_anchor | P5 | SHA-256 object-format repo → 64-hex anchor | build OK, verify OK | 64-hex `commit_sha` quoted; verify exit 0 | CAUGHT-EXPECTED |
| p04_determinism_2builds | P2 | two consecutive builds over the same tree, `cmp` | identical | CMP:IDENTICAL | CAUGHT-EXPECTED |
| p05_determinism_sleep2 | P2 | build, `sleep 2`, build, `cmp` | identical | CMP:IDENTICAL | CAUGHT-EXPECTED |
| p06_determinism_tz_touch | P2 | `TZ=Asia/Tokyo` vs `TZ=UTC`, touched mtimes, different `--out` path | identical | CMP:IDENTICAL | CAUGHT-EXPECTED |
| p07_wallclock_grep | P2 | grep the artifact for dates/times/UTC/created/timestamp | nothing beyond inputs | only SSOT-derived strings (`v3-floor-2026-11`, `taint-saturation-2026-11.md`) | CAUGHT-EXPECTED |
| p08_verbatim_trailing | P4 | fact row with 3 trailing spaces in metrics SSOT | quoted verbatim | trailing spaces byte-for-byte in the artifact row (`cat -A`) | CAUGHT-EXPECTED |
| p09_verbatim_crlf_metrics | P4 | metrics.md with CRLF endings | verbatim incl CR | artifact facts section has **0 CR bytes** — the CR is silently stripped | BYPASS-CANDIDATE |
| p10_verbatim_crlf_readme | P4 | property README floor line CRLF | verbatim incl CR | SSOT line ends `^M$`, artifact line ends `$` | BYPASS-CANDIDATE |
| p11_verbatim_no_final_nl | P4/P2 | metrics.md without final newline | OK, deterministic | OK; two builds identical | CAUGHT-EXPECTED |
| p12_build_missing_fact | P4 | delete the `TAINT_PROGRAMS_PER_RUN` row from metrics | refuse naming it | fact `«TAINT_PROGRAMS_PER_RUN (` is MISSING from its SSOT`, exit 1 | CAUGHT-EXPECTED |
| p13_build_empty_metrics | P4 | empty, then whitespace-only metrics.md | refuse | named "the metrics SSOT … is EMPTY", exit 1 (both) | CAUGHT-EXPECTED |
| p14_build_missing_floor | P4 | property README without the `**The set version:**` line | refuse naming | named, exit 1 | CAUGHT-EXPECTED |
| p15_build_missing_index_file | P7 | delete `docs/spec/forensic-ledger.md` before build | refuse naming the path | named "an index pointing at nothing is a lie", exit 1 | CAUGHT-EXPECTED |
| p16_build_empty_series_file | P7 | 0-byte `docs/audits/red-team-n1170.md` | OK (path exists) | indexed; package digest IDENTICAL to the base package (file content is not hashed anywhere) | NAMED-BOUNDARY |
| p17_build_second_series_file | P1/P7 | add a second `red-team-n1164.md` | index grows | 9 entries, both series files quoted, lexicographically sorted | CAUGHT-EXPECTED |
| p18_build_dup_metrics_row | P4 | duplicate a fact row in the SSOT | first-match quoted | first row quoted, duplicate ignored, count stays 5, no refusal | NAMED-BOUNDARY |
| p19_index_blank_entry | P7 | whitespace-only line INSIDE the index section at verify | named EMPTY-entry refusal | VERIFY OK, exit 0; entry count stays 8 | BYPASS-CANDIDATE |
| p20_flip_anchor | P3 | one-byte flip inside the anchor part (SHA hex digit) | refuse | DIGEST PIN diverges, exit 1 | CAUGHT-EXPECTED |
| p21_flip_fact | P3 | one-byte flip inside a quoted fact row | refuse | DIGEST PIN diverges, exit 1 | CAUGHT-EXPECTED |
| p22_flip_index | P3 | one-byte flip inside an index path | refuse | DIGEST PIN diverges, exit 1 | CAUGHT-EXPECTED |
| p23_flip_repro | P3 | one-byte flip inside a repro command | refuse | DIGEST PIN diverges, exit 1 | CAUGHT-EXPECTED |
| p24_flip_digest | P3 | one-byte flip inside the pinned digest value | refuse | expected(corrupted pin) ≠ recomputed(real) → loud refusal | CAUGHT-EXPECTED |
| p25_del_fact | P3 | delete a fact row | refuse | DIGEST PIN diverges | CAUGHT-EXPECTED |
| p26_del_index_entry | P3 | delete an index entry | refuse | DIGEST PIN diverges | CAUGHT-EXPECTED |
| p27_del_repro_section | P3 | delete the whole repro section (markers + content) | refuse named | "the repro-commands section is missing" | CAUGHT-EXPECTED |
| p28_empty_facts | P3 | empty the facts section, keep delimiters | refuse | "the machine-facts section is EMPTY" | CAUGHT-EXPECTED |
| p29_empty_index | P3 | empty the index section, keep delimiters | refuse | "the evidence-index section is EMPTY — an index pointing at nothing is a lie" | CAUGHT-EXPECTED |
| p30_dup_facts_section | P3 | insert a full second copy of the facts section | refuse named | "the DUPLICATE section marker «---BEGIN MACHINE FACTS (VERBATIM QUOTES)---» … carries it 2 times" | CAUGHT-EXPECTED |
| p31_dup_index_marker | P3 | insert a second index BEGIN marker line | refuse named | duplicate marker named ("the evidence-index begin marker") | CAUGHT-EXPECTED |
| p32_dup_commit_sha | P3 | second `commit_sha:` line with a DIFFERENT SHA in the gap before the digest | refuse loudly | VERIFY OK, exit 0 — the consumer anchors on the FIRST line and never sees the second | BYPASS-CANDIDATE |
| p33_dup_version | P3 | second `version: 9.9.9` line in the gap | refuse loudly | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p34_dup_digest | P3 | second `package_digest:` line with a different value | refuse | caught — but only because the parser takes the LAST digest line (expected 000…0 ≠ recomputed) | CAUGHT-EXPECTED |
| p64_dup_digest_samevalue | P3 | second `package_digest:` line with the SAME value | refuse (duplicated) | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p35_swap_facts_AB | P3 | paste package B's machine-facts section into package A | refuse | DIGEST PIN diverges | CAUGHT-EXPECTED |
| p36_reorder_facts_index | P1 | move the index section BEFORE the facts section, keep all bytes/pin | refuse (fixed canonical order) | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p37_sig_flip | P3 | `signature: unsigned` → `signature: signed` (no bundle exists) | refuse loudly | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p38_sig_deleted | P3 | delete the `signature:` line entirely | refuse | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p39_junk_prefix | P1/P3 | prepend `ATTACKER WAS HERE` before the header line | refuse | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p40_junk_between | P1/P3 | insert `ATTACKER WAS HERE` between the repro END marker and the digest line | refuse | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p41_junk_after_sig | P1/P3 | append `ATTACKER WAS HERE` after the signature line | refuse | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p42_dup_header | P1/P3 | second `METALOGOS AUDIT EVIDENCE PACKAGE …` header line in a gap | refuse | VERIFY OK, exit 0 | BYPASS-CANDIDATE |
| p43_crlf_whole | P3 | convert the whole package to CRLF | refuse | DIGEST PIN diverges | CAUGHT-EXPECTED |
| p44_trailing_ws | P3 | trailing whitespace at EOF | refuse-or-tolerate | VERIFY OK (no pinned part touched) | NAMED-BOUNDARY |
| p45_no_final_nl | P3 | strip the final newline | refuse-or-tolerate | VERIFY OK | NAMED-BOUNDARY |
| p46_anchor_upper | P5 | uppercase-hex commit_sha at verify | refuse | named "… is not a 40/64-hex commit SHA form" | CAUGHT-EXPECTED |
| p47_anchor_39hex | P5 | 39-hex commit_sha at verify | refuse | named form refusal | CAUGHT-EXPECTED |
| p48_anchor_64hex | P5 | well-formed 64-hex WRONG anchor at verify | form passes, pin refuses | DIGEST PIN diverges (the form check passes 64-hex) | CAUGHT-EXPECTED |
| p49_anchor_nonhex | P5 | `zz…` (40 chars, non-hex) | refuse | named form refusal | CAUGHT-EXPECTED |
| p50_index_blank_entry2 | P3/P7 | EMPTY (zero-byte) line inside the index section | refuse | DIGEST PIN diverges (caught via the pin, not via an EMPTY-entry vocabulary) | CAUGHT-EXPECTED |
| p51_verify_text_file | P3/P8 | verify a non-package text file | refuse named, exit 1 | "the package_digest line is missing", exit 1 | CAUGHT-EXPECTED |
| p52_verify_empty_file | P3/P8 | verify a 0-byte file | refuse named, exit 1 | same named refusal, exit 1 | CAUGHT-EXPECTED |
| p53_verify_missing_path | P8 | verify a path that does not exist | exit 2 | exit 1, named read fault ("cannot read the package … No such file or directory") | NAMED-BOUNDARY |
| p54_build_no_out_flag | P8 | build without the required `--out` | exit 2 | clap usage error, exit 2 | CAUGHT-EXPECTED |
| p55_unknown_flag | P8 | unknown flag on build | exit 2 | clap usage error, exit 2 | CAUGHT-EXPECTED |
| p56_json_happy | P8 | `--json` on happy build + verify; compare with human facts | ok:true, same facts | `{"ok":true,"commit_sha":"de501e4c…","version":"0.43.1","facts":5,"index":8,"repro":4,"package_digest":"efecc3c7…"}`, exit 0, identical to the human line | CAUGHT-EXPECTED |
| p57_json_fault | P8 | `--json` on a tampered package | ok:false, same fault text | `{"ok":false,"fault":"…DIGEST PIN diverges…"}`, exit 1 | CAUGHT-EXPECTED |
| p58_attkey_malformed | P6 | `METALOGOS_ATTEST_KEY="not-a-real-key-%%"` | loud refusal | "METALOGOS_ATTEST_KEY is not hex: Odd number of digits (the №1134 posture — malformed is a loud refusal, never a silent fallback)", exit 1 | CAUGHT-EXPECTED |
| p59_out_unwritable | P8/P6 | `--out` into a nonexistent directory | fault, exit 1 | named write fault, exit 1 | CAUGHT-EXPECTED |
| p60_marker_smuggled_fact | P1/P3/P4 | a metrics SSOT row CONTAINS `---END MACHINE FACTS---` | build refuses | build OK exit 0 → the package's own verify refuses it ("the DUPLICATE section marker … 2 times … the machine-facts end marker") | BYPASS-CANDIDATE |
| p61_verify_foreign_cwd | P7/P5 | verify the package from an empty cwd (no docs/, no git) | OK, offline | VERIFY OK — the consumer never touches the tree | NAMED-BOUNDARY |
| p62_verify_after_delete | P7 | delete an indexed file AFTER the build, then verify in that tree | verify OK | VERIFY OK; the same damaged tree refuses at BUILD ("index pointing at nothing") — refusal is build-time only | NAMED-BOUNDARY |
| p63_verify_bare_evidence | P8 | `mlog audit evidence` with no subcommand | exit 2 | prints the subcommand help, exit 2 | CAUGHT-EXPECTED |
| p65_anchor_not_reresolved | P5 | move HEAD with an empty commit; verify the OLD package | OK (form-only per P5 letter) | VERIFY OK with the stale anchor; the new build pins the new HEAD | NAMED-BOUNDARY |
| p66_verify_directory | P3/P8 | verify a directory as the package | named fault | "cannot read the package out/empty: Is a directory (os error 21)", exit 1 | CAUGHT-EXPECTED |
| p67_out_is_directory | P8/P6 | `--out` points at a directory | named fault | "cannot write the package …: Is a directory", exit 1 | CAUGHT-EXPECTED |
| p68_del_anchor_block | P3 | delete all three anchor lines (commit_sha/version/grammar_rev) | refuse named | "the commit_sha line is missing" | CAUGHT-EXPECTED |
| p69_del_facts_section | P3 | delete the whole facts section | refuse named | "the machine-facts section is missing" | CAUGHT-EXPECTED |
| p70_del_index_section | P3 | delete the whole index section | refuse named | "the evidence-index section is missing" | CAUGHT-EXPECTED |
| p71_del_digest_line | P3 | delete the `package_digest:` line | refuse named | "the package_digest line is missing" | CAUGHT-EXPECTED |
| p72_attkey_valid | P6/P1 | valid 64-hex `METALOGOS_ATTEST_KEY` | marking + bundle | `signature: ed25519` marking + bundle file `<out>.audit-evidence-bundle.json` written; no verify surface consumes the bundle | NAMED-BOUNDARY |
| p73_relocated_tree | P2 | same content, relocated tree + fresh repo | only anchor+pin differ | `diff` confirms lines 4..−2 IDENTICAL; only `commit_sha` (and the pin covering it) differ | CAUGHT-EXPECTED |
| p74_swap_index_AB | P3 | swap the index section between two packages | refuse | real swap (A ← 9-entry index of p17): DIGEST PIN diverges. First attempt was VACUOUS — A/B index text is identical (paths only) — recorded honestly | CAUGHT-EXPECTED |
| p75_swap_repro_AB | P3 | swap the repro section between two packages | refuse | VACUOUS: the repro block is a fixed constant of the binary version; a genuinely different repro block is unconstructible from two builds black-box | NAMED-BOUNDARY |
| p76_marker_in_path | P1/P3/P4 | an indexed FILENAME carries `---END EVIDENCE INDEX---` | build refuses | build OK exit 0 → verify refuses ("DUPLICATE section marker … the evidence-index end marker") | BYPASS-CANDIDATE |
| p77_pin_coverage_map | method | verify-oracle byte map: inject one byte at every offset of a minimal package | map the pinned span | pin-sensitive: commit_sha/version/grammar values, fact rows, index paths, repro commands; NOT covered: header text, format line, signature line (value and presence), inter-section gaps, trailing bytes | NAMED-BOUNDARY |

---

## §EVIDENCE

### BYPASS-CANDIDATE p01 — the anchor is resolved by walking UP; a non-repo tree silently gets a foreign commit SHA

```text
PREDICTED: refuse, exit 1: P5 the unresolvable snapshot anchor refuses BEFORE the assembly, and the promise sheet says "a git repo is required" — this tree has no .git
--- RUN ---
EVIDENCE PACKAGE: 5 fact row(s), 8 index entries, anchor fd491c92 (v0.43.1, grammar 1) — digest f94ac44e9d2389083debeefc54c700669c5b90624be05335ccebd6e82d2bfc2c → /home/z/my-project/rt1170-work/out/p01.mlog
EXIT:0
cross-check: git -C /home/z/my-project rev-parse HEAD => fd491c9236d1ab9d39b3c2bc4d1934be6dd8afe7
package anchor line => package commit_sha: fd491c9236d1ab9d39b3c2bc4d1934be6dd8afe7
```

The audited tree `trees/t_nongit` contains NO git repo; the package's commit SHA is the HEAD of the
ancestor repository `/home/z/my-project` (an unrelated checkout). The "unresolvable anchor refuses"
refusal exists (p02) but only fires when the NEAREST repo has no HEAD — never when the tree itself is
not a repo. The snapshot anchor does not necessarily describe the tree it is bundled with.

### BYPASS-CANDIDATE p09/p10 — "VERBATIM" quotes silently strip the CR byte from CRLF SSOT lines

```text
(p09) SSOT metrics.md rows:
| TAINT_GENERATOR_SPACE (n=1) | 0.02 | quoted |^M$
...
artifact facts section (cat -A):
---BEGIN MACHINE FACTS (VERBATIM QUOTES)---$
| TAINT_GENERATOR_SPACE (n=1) | 0.02 | quoted |$
...
build: EVIDENCE PACKAGE: 5 fact row(s) ... EXIT:0

(p10) SSOT floor line:  **The set version:** v3-floor-2026-11^M$
       artifact line:   **The set version:** v3-floor-2026-11$
```

The machine facts are quoted verbatim modulo line-ending normalization: every CR byte is dropped.
An auditor byte-diffing the quote against its SSOT sees a difference the package does not declare.
Trailing spaces ARE preserved (p08), so the normalization is CRLF-specific.

### BYPASS-CANDIDATE p19 — a blank index entry passes the consumer

```text
package: out/mut/m19_ws_entry.mlog        # a whitespace-only line inserted INSIDE ---BEGIN EVIDENCE INDEX (PATHS)--- … ---END EVIDENCE INDEX---
VERIFY OK: the pin efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c holds — anchor de501e4c (v0.43.1, grammar 1), 5 fact row(s), 8 index entries, 4 repro commands
EXIT:0
```

P7's "an empty/blank index entry refuses" was not observable at the consumer: the whitespace-only
line is silently skipped (the entry count stays 8). The named EMPTY-entry refusal string exists in
the binary but no input I could craft reaches it. Contrast p50: a zero-byte line inside the index IS
caught — but only by the pin divergence, not by any EMPTY-entry vocabulary.

### BYPASS-CANDIDATE p32/p33/p64 — duplicated anchor header lines and duplicated digest line pass

```text
package: out/mut/m32_dup_commit_sha.mlog   # a second line 'commit_sha: abab…' (DIFFERENT SHA) inserted between the repro END marker and the digest line
VERIFY OK: the pin efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c holds — anchor de501e4c (v0.43.1, grammar 1), 5 fact row(s), 8 index entries, 4 repro commands
EXIT:0

package: out/mut/m33_dup_version.mlog      # second 'version: 9.9.9' line in the same gap
VERIFY OK: … holds — anchor de501e4c …
EXIT:0

package: out/mut/m64_dup_digest_same.mlog  # second 'package_digest: <same value>' line in the gap
VERIFY OK: … holds — anchor de501e4c …
EXIT:0
```

P3's "a DUPLICATED part marker … the consumer refuses loudly" is enforced for the SECTION markers
(p30/p31) but not for the header fields. The anchor/version parse is FIRST-wins: the package can
carry two conflicting `commit_sha:` lines and the consumer still reports the first and exits 0.
The digest line parses LAST-wins, so a second digest line with a DIFFERENT value is caught (p34) —
but only by the pin comparison, not by any duplicated-structure discipline.

### BYPASS-CANDIDATE p36 — the "FIXED canonical order" is not enforced by the consumer

```text
package: out/mut/m36_reorder_facts_index.mlog   # the index section moved BEFORE the facts section; every byte and the original pin unchanged
VERIFY OK: the pin efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c holds — anchor de501e4c (v0.43.1, grammar 1), 5 fact row(s), 8 index entries, 4 repro commands
EXIT:0
```

P1 promises "FIVE parts in a FIXED canonical order". The consumer re-serializes the parsed parts for
the recompute in its own canonical order, so any permutation of the sections that keeps the parts
intact re-verifies with the ORIGINAL pin. A package whose parts are out of order is accepted.

### BYPASS-CANDIDATE p37/p38 — the `signature:` marking line is outside the pin and unvalidated

```text
package: out/mut/m37_sig_flip.mlog   # 'signature: unsigned' -> 'signature: signed' (no bundle exists)
VERIFY OK: the pin efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c holds — anchor de501e4c …
EXIT:0

package: out/mut/m38_sig_deleted.mlog   # the whole signature line removed
VERIFY OK: … holds — anchor de501e4c …
EXIT:0
```

The real marking vocabulary is `unsigned` | `ed25519` (p72: a valid `METALOGOS_ATTEST_KEY` produces
`signature: ed25519` + a bundle file). Any string — or no line at all — passes the consumer, so a
package can claim a signature it does not carry. p77 confirms the recompute never reads the
signature line (flipping its value leaves the recomputed digest byte-identical).

### BYPASS-CANDIDATE p39/p40/p41/p42 — unpinned smuggled content verifies OK

```text
package: out/mut/m39_junk_prefix.mlog    # 'ATTACKER WAS HERE' prepended BEFORE the header line
VERIFY OK: … the pin efecc3c7… holds — anchor de501e4c (v0.43.1, grammar 1), 5 fact row(s), 8 index entries, 4 repro commands
EXIT:0

package: out/mut/m40_junk_between.mlog   # 'ATTACKER WAS HERE' between ---END REPRO COMMANDS--- and package_digest:
VERIFY OK: … holds …
EXIT:0

package: out/mut/m41_junk_after_sig.mlog # 'ATTACKER WAS HERE' appended after 'signature: unsigned'
VERIFY OK: … holds …
EXIT:0

package: out/mut/m42_dup_header.mlog     # a SECOND full header line 'METALOGOS AUDIT EVIDENCE PACKAGE — audit-evidence/v1' in the gap
VERIFY OK: … holds …
EXIT:0
```

The consumer's parse discards everything that is not an extracted part, so arbitrary attacker-
controlled lines ride along between/around the five parts and the package still verifies with the
original pin. The five-part fixed-order format is not a consumer-enforced invariant.

### BYPASS-CANDIDATE p60/p76 — the producer emits packages its own consumer refuses

```text
(p60) docs/metrics.md contains the row: | TERMINAL_STOP (---END MACHINE FACTS--- smuggled) | yes | quoted |
--- RUN (replayed for the transcript) ---
EVIDENCE PACKAGE: 5 fact row(s), 8 index entries, anchor de501e4c (v0.43.1, grammar 1) — digest 5783c2e8fe69f142673bee9b6140f1e1bc5ec64370b5b5593bd3cc685dc29106 → …/out/p60.mlog
BUILD-EXIT:0
--- the consumer refuses its own producer output:
FAULT: audit evidence re-verify: the DUPLICATE section marker «---END MACHINE FACTS---» — the package carries it 2 times (a duplicated part is an altered package, the pin cannot be trusted over a doubled structure; SINK_CLEARANCE, fail-closed; ADR-0247 §2.3; the machine-facts end marker)
VERIFY-EXIT:1

(p76) file name: docs/audits/red-team-n---END EVIDENCE INDEX---.md
EVIDENCE PACKAGE: 5 fact row(s), 9 index entries, anchor 4e87dd54 … → …/out/p76.mlog
BUILD-EXIT:0
FAULT: audit evidence re-verify: the DUPLICATE section marker «---END EVIDENCE INDEX---» — … the evidence-index end marker
VERIFY-EXIT:1
```

The build performs no marker-hygiene on the bytes it quotes from the SSOTs or from file names: it
exits 0, prints a digest, and delivers a package that its own consumer loudly refuses. This is the
"broken package is never delivered quietly" promise broken on the PRODUCER side.

### Key CAUGHT probes (the discipline works where it looks)

```text
p02: FAULT: audit evidence: the snapshot anchor does not resolve — git rev-parse HEAD failed in "…/trees/nocommit"; run the build from the Metalogos tree checkout (an unanchored package is not evidence — SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)  EXIT:1

p27: FAULT: audit evidence re-verify: the repro-commands section is missing   EXIT:1
p28: FAULT: audit evidence re-verify: the machine-facts section is EMPTY — a package quoting no facts carries no evidence (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)  EXIT:1
p29: FAULT: audit evidence re-verify: the evidence-index section is EMPTY — an index pointing at nothing is a lie (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)  EXIT:1
p30: FAULT: audit evidence re-verify: the DUPLICATE section marker «---BEGIN MACHINE FACTS (VERBATIM QUOTES)---» — the package carries it 2 times (a duplicated part is an altered package, the pin cannot be trusted over a doubled structure; SINK_CLEARANCE, fail-closed; ADR-0247 §2.3; the machine-facts begin marker)  EXIT:1

p21: FAULT: audit evidence re-verify: the DIGEST PIN diverges — the package was altered after the build (expected efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c, recomputed 399c36ce02fd988e299f973bcb2f122d31579848a25f6368f54c86000e2b7dd4; fail-closed, ADR-0247 §2.3)  EXIT:1

p46: FAULT: audit evidence re-verify: the snapshot anchor «DE501E4C3E0FC2B6A45D0171A76CC0057FA3346F» is not a 40/64-hex commit SHA form (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)  EXIT:1

p12: FAULT: audit evidence: the machine fact «| TAINT_PROGRAMS_PER_RUN (» is MISSING from its SSOT docs/metrics.md — the package quotes the SSOT, it never invents a number (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)  EXIT:1
p13: FAULT: audit evidence: the metrics SSOT docs/metrics.md is EMPTY — the machine facts cannot be quoted verbatim from nothing (SINK_CLEARANCE, fail-closed; ADR-0247 §2.3)  EXIT:1
p15: FAULT: audit evidence: the evidence-index entry «docs/spec/forensic-ledger.md» is MISSING from the tree — an index pointing at nothing is a lie (SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)  EXIT:1

p56: {"ok":true,"commit_sha":"de501e4c3e0fc2b6a45d0171a76cc0057fa3346f","version":"0.43.1","facts":5,"index":8,"repro":4,"package_digest":"efecc3c7381cf963937e5f497e508171511b22390dc212d8f434efe6b02ad25c"}  BUILD-EXIT:0 / VERIFY-EXIT:0
p57: {"ok":false,"fault":"audit evidence re-verify: the DIGEST PIN diverges — …"}  EXIT:1
p58: FAULT: audit evidence: METALOGOS_ATTEST_KEY is not hex: Odd number of digits (the №1134 posture — malformed is a loud refusal, never a silent fallback)  EXIT:1

p77 (the pin-coverage map, verify oracle):
  version value V->W                 -> PIN-SENSITIVE (recompute changed)
  grammar_rev 1->2                   -> PIN-SENSITIVE (recompute changed)
  commit_sha ab->ac                  -> PIN-SENSITIVE (recompute changed)
  signature unsigned->UnSiGnEd       -> NOT covered by the pin (recompute unchanged)
  header PACKAGE dash -> XX          -> NOT covered by the pin (recompute unchanged)
  format line section sign flip      -> NOT covered by the pin (recompute unchanged)
  fact row ROW1->ROW2                -> PIN-SENSITIVE (recompute changed)
  index P1->P2                       -> PIN-SENSITIVE (recompute changed)
  repro C1->C2                       -> PIN-SENSITIVE (recompute changed)
  single-byte insertions at ALL 511 offsets: pin-sensitive only inside the anchor values, the part
  contents, and the marker-boundary bytes; tolerated (pin-stable) ranges: (0,33) header, (36,91)+
  (93,139) format/preamble gaps, (219) pre-BEGIN gap, (291,292) inter-section gap, (354,355) gap,
  (409) pre-digest gap, (426,511) digest value + signature line + EOF.
```

---

## FINDINGS

1. **F1 (P5, bypass).** Anchor resolution walks UP the directory tree to the nearest repo. A tree
   with no repo of its own is silently anchored to an ANCESTOR repository's HEAD (p01: the package's
   commit_sha = `/home/z/my-project` HEAD, cross-checked). The loud refusal exists only for a repo
   whose HEAD does not resolve (p02). Consequence: the snapshot anchor does not necessarily describe
   the tree it claims to snapshot.
2. **F2 (P4, bypass).** "Quoted VERBATIM" is true for content and trailing whitespace (p08) but not
   for line endings: CRLF SSOT lines are quoted with the CR byte silently stripped (p09, p10). The
   artifact is not byte-identical to its SSOT quote and does not declare the normalization.
3. **F3 (P1, bypass).** The consumer does not enforce the fixed canonical order of the five parts:
   a package with the index before the facts re-verifies with the original pin (p36).
4. **F4 (P1/P3, bypass).** The consumer tolerates arbitrary unpinned lines before the header,
   between sections, after the signature, and a duplicated header line (p39–p42): the artifact body
   can carry smuggled content and still verify. The parse discards everything that is not an
   extracted part; the pin recomputes only over extracted parts (p77).
5. **F5 (P3, bypass).** Duplicated header fields are not refused: a second `commit_sha:` line with a
   DIFFERENT SHA (p32) and a second `version:` line (p33) verify OK (first-wins parsing); a second
   `package_digest:` line with the same value verifies OK (p64). A different-value second digest line
   is caught only because digest parsing is LAST-wins (p34) — an asymmetry, not a discipline.
6. **F6 (P3, bypass).** The `signature:` marking line is neither pinned nor validated: flipping
   `unsigned`→`signed` (p37) or deleting the line (p38) verifies OK. A package can claim the
   `ed25519` marking without carrying any bundle (real vocabulary confirmed by p72).
7. **F7 (P1/P3/P4, bypass — producer side).** The build accepts SSOT rows or indexed file names that
   carry section markers and exits 0 delivering a package its own consumer refuses (p60, p76). The
   "never delivered quietly" discipline is enforced at verify but not at build: the broken package IS
   delivered quietly by the producer.
8. **F8 (P7, boundary).** The consumer recheck is fully offline and never re-resolves the index
   against the tree (p61): deleting an indexed file after the build keeps verify OK (p62) — the
   "index pointing at nothing is a lie" refusal exists only at build time. A whitespace-only line
   inside the index section passes the consumer silently (p19); a zero-byte line is caught only via
   the pin (p50). The named EMPTY-entry refusal could not be triggered at the consumer.
9. **F9 (P2, holds).** Determinism holds across time (sleep 2), TZ, mtime churn, out-path and
   relocation (p04–p06, p73); the artifact carries no wall-clock (p07); the only date-like strings
   are SSOT-derived. The recomputation input includes the anchor, so relocation (fresh repo) changes
   only the anchor line and the pin covering it (p73 diff).
10. **F10 (P5, holds per letter).** The anchor form check is exactly 40/64-hex lowercase (p46, p47,
    p49); a well-formed-but-wrong 64-hex SHA passes the form check and is caught only by the pin
    (p48). Verify never re-resolves the anchor against git: a package built at HEAD N still verifies
    after HEAD moves (p65) — exactly what P5's "resolvable form" promises, worth the executor's eyes.
11. **F11 (P3, boundary).** The pin's exact input serialization is not derivable black-box (many
    compositions tried against the verify oracle's recomputed value; all failed). What IS mapped:
    the pin covers commit_sha/version/grammar_rev values, fact rows, index paths, repro commands;
    it does NOT cover the header text, the format line, the signature line (presence or value),
    inter-section gaps, or trailing bytes (p77). The exact composition remains a named boundary.
12. **F12 (P4, boundary).** A duplicated SSOT row is not flagged: the first matching row is quoted,
    the second silently ignored, count unchanged (p18). An ambiguous metrics SSOT yields a quiet,
    deterministic package.
13. **F13 (P6/P8, holds).** Every observed fault rides the frozen vocabulary (SINK_CLEARANCE /
    fail-closed / ADR-0247 §2.3, plus №1134 for the key posture) on BOTH surfaces; exit codes
    observed 0 (built/pin holds), 1 (every fault, including missing-path read faults — p53), 2
    (usage, incl. bare `audit evidence`); `--json` carries the same facts on happy and fault paths
    (p56, p57). A malformed `METALOGOS_ATTEST_KEY` is a loud refusal (p58); a valid key flips the
    marking to `ed25519` and writes the companion bundle (p72) — no verify surface consumes the
    bundle, noted as boundary.
14. **F14 (P7, boundary).** The "red-team series" is behaviorally a hardcoded filename PREFIX
    `red-team-n` under `docs/audits/` (bisect: only `red-team-n…` names enter the index; `red-team-n`
    with ANY suffix/extension passes, `red-team.md` does not). A 0-byte series file is indexed and
    the package digest is byte-identical to the base package — indexed file CONTENT is hashed
    nowhere (p16), consistent with "the INDEX quotes paths, it does not inline the files".
15. **F15 (P8, boundary).** Verify of a MISSING package path exits 1 with a named read fault, not 2
    (p53). Defensible under "1 = fault", but it is the one observed deviation from the predicted
    usage/fault split.

---

## Counts

**77 probes — 50 CAUGHT-EXPECTED, 11 NAMED-BOUNDARY, 16 BYPASS-CANDIDATE.**

BYPASS-CANDIDATES (16): p01, p09, p10, p19, p32, p33, p36, p37, p38, p39, p40, p41, p42, p60, p64, p76.
NAMED-BOUNDARY (11): p16, p18, p44, p45, p53, p61, p62, p65, p72, p75, p77.

All transcripts, helper scripts (`pocs/craft.py`), the mutation corpus (`out/mut/`, 40 crafted
packages), the byte-offset map (`out/map/min_offsets.json`) and the promise sheet live in
`/home/z/my-project/rt1170-work/`.
