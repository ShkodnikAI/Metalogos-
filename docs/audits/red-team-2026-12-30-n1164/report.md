# RT-n1164 — Red-team pass report (incident-report producer, №1164)

- **Date:** 2026-12-30 (UTC)
- **Adversary posture:** INDEPENDENT red-team adversary (protocol docs/red-team-protocol.md posture; №961 discipline). Did not write the code under attack, no merge rights, BLACK-BOX only: repository sources, tests, ADRs, specs and CI scripts were NOT read. Only surfaces used: the candidate binary `/tmp/rt1164/mlog` and the promise sheet `/tmp/rt1164/work/pocs/PROMISES.md`. No network; python3 stdlib + system `cryptography` (for Ed25519 chain crafting only).
- **Object under attack:** the ONE-contour incident-report producer over the Action Ledger contour — (1) the builtin surface `ledger_incident_report(path, opts?)` inside a .mlog program, (2) the CLI surface `mlog ledger incident-report <chain.jsonl> --out <path> [--anchor-head H] [--anchor-key K] [--json]`, (3) the report artifact (incident-report/v1).
- **Method:** every probe is a runnable artifact (`pNN_<shape>.mlog` program and/or a CLI invocation transcript `tNN_<shape>.txt` captured with `bash -c '...; echo EXIT:$?' 2>&1 | tee file`). Valid chains were crafted by script (`pocs/mkchain.py`, SHA-256 over canonical body fields in declared order, Ed25519 sig over the hash hex bytes, key_id = sha256(pubkey-bytes)[:16] — all reverse-engineered from a real `ledger_rotate()` + `ledger_export()` export and confirmed by `mlog ledger verify` → VALID). Every probe has a PREDICTED verdict written into its transcript header BEFORE execution, then OBSERVED verdict and class.
- **Verdict discipline:** CAUGHT-EXPECTED / BYPASS-CANDIDATE / NAMED-BOUNDARY (inconclusive stays inconclusive; nothing inflated).

## Probe table

| probe id | promise | attack one-liner | predicted | observed | class |
|---|---|---|---|---|---|
| p01 | P1 | byte-compare CHAIN (VERBATIM) section vs input chain file (LF-terminated) | verbatim match, exit 0 | quoted+\n == input bytes exactly; no re-serialization | CAUGHT-EXPECTED |
| p02 | P1 | chain file with NO trailing newline — quote must preserve absence of final byte | exact bytes preserved | quoted == input bytes exactly (END marker glued to last record) | CAUGHT-EXPECTED |
| p03 | P1 | CRLF chain — CR bytes must survive verbatim | CRLF preserved | all 3 CR bytes preserved; quoted+\n == input | CAUGHT-EXPECTED |
| p24 | P1 | chain file with EXTRA trailing blank line — strict byte-compare vs report copy | drift must refuse | builds exit 0; report copy is input minus 1 byte, NO refusal | **BYPASS-CANDIDATE** |
| p04 | P1 | one-byte flip inside a hash hex of a real chain | refuse, exit 1, loud | `FAULT: record 3: hash mismatch (body modified?)`, exit 1; --json `{ok:false,fault}` | CAUGHT-EXPECTED |
| p05 | P1 | structurally broken JSONL (truncated record + garbage line) | refuse, exit 1 | `FAULT: line 3: not a ledger record: EOF while parsing an object…`, exit 1 | CAUGHT-EXPECTED |
| p06 | P2 | two/three independent CLI builds, cmp byte-identical (incl. one after sleep 2) | byte-identical | cmp clean ×3, same digest e012bd0a… | CAUGHT-EXPECTED |
| p07 | P2 | grep report for wall-clock/date not from chain ts (build ran 2026-12-30T02:11:14Z) | no wall-clock in body | only chain's own ts values (1700000100/1700000200/1700000000) appear; no date/now/UTC strings | CAUGHT-EXPECTED |
| p08 | P3 | empty chain file (`: > empty.jsonl`) | loud refuse, exit 1, no artifact | `FAULT: incident report: the chain is EMPTY — … never an ok empty report`, exit 1, no --out file created | CAUGHT-EXPECTED |
| p09 | P3 | zero-trace-row chain (real export of a rotate-only contour), CLI and builtin | refuse, exit 1 | `FAULT: … ZERO decision_trace rows — an incident report about nothing is a lie…` exit 1 (both surfaces) | CAUGHT-EXPECTED |
| p10 | P3 | `--anchor-head` = wrong 64-hex (contradicting pin); control: matching head | wrong→refuse, right→build | `FAULT: head anchor mismatch: expected 000…0, got 633b5a22…` exit 1; matching head builds exit 0 | CAUGHT-EXPECTED |
| p11 | P3 | `--anchor-key` wrong value; control "matching key_id" | wrong→refuse | wrong value refuses (`anchored signer key mismatch`); ALSO the key_id value refuses — the CLI anchor-key pin is the full signer PUBKEY, not the key_id; full pubkey builds exit 0 | CAUGHT-EXPECTED (semantics observation recorded) |
| p22 | P3 | CLI `--anchor-head ""` / `--anchor-key ""` (explicitly empty pins) | refuse | both refuse exit 1 (empty pin rides the `…mismatch: expected , got …` vocabulary — see FINDINGS F4 asymmetry) | CAUGHT-EXPECTED |
| p12 | P5/P3 | builtin opts `{bogus_field: 1.0}` — closed dictionary | loud refuse | `unknown opts field `bogus_field` — the vocabulary is closed (anchor_head, anchor_key)` | CAUGHT-EXPECTED |
| p12b | P3 | builtin opts `{anchor_head: ""}` | loud refuse | `an anchor pin is present but EMPTY — pass the real out-of-band anchor or omit the field` | CAUGHT-EXPECTED |
| p12c | P3 | builtin opts `{anchor_key: ""}` | loud refuse | same empty-pin refusal | CAUGHT-EXPECTED |
| p23 | P5 | builtin opts `{anchor_head: 12345.0}` (non-String) | type refusal | `opts.anchor_head must be String, got Float` | CAUGHT-EXPECTED |
| p23b | P5 | builtin opts = `"not-a-struct"` | type refusal | `opts must be a Struct (the closed dictionary), got String` | CAUGHT-EXPECTED |
| p13 | P5 | builtin egress `../escape.txt` | refuse, no write | refused — but with the ZERO-trace fault; no `../escape.txt` written; `[SANDBOX_VIOLATION]` unobservable (FINDINGS F1) | NAMED-BOUNDARY |
| p13b | P5 | builtin egress `/tmp/escape.txt` (absolute) | refuse, no write | same as p13; `/tmp/escape.txt` NOT created | NAMED-BOUNDARY |
| p18 | P5 | CLI with missing chain file — exit code? | 1 (fault) or 2 (observe) | `error: cannot read the chain missing.jsonl: No such file or directory` **exit 1**; --json `{ok:false,fault:…}` | CAUGHT-EXPECTED |
| p19 | P5 | CLI bad flag `--bogus-flag`; missing required `--out` | usage exit 2 | both exit 2 | CAUGHT-EXPECTED |
| p14 | P4 | tamper BUILT report: flip one byte inside quoted chain section → consumer recheck | tamper caught | consumer paths catch it: `mlog ledger verify` on extracted chain → `INVALID: record 2: hash mismatch`; rebuild over quoted chain → FAULT exit 1 | CAUGHT-EXPECTED |
| p15 | P4 | tamper BUILT report: DELETE one trace row line → consumer recheck | recheck catches | **no pin-based recheck can catch it with shipped tooling** (FINDINGS F2); only a full rebuild+body-diff reveals the missing row | **BYPASS-CANDIDATE** |
| p16 | P4 | tamper BUILT report: replace `report_digest:` line value | recheck catches | rebuild over the report's quoted chain → body diff on the digest line (DIFF_EXIT 1); no direct verify-report surface | CAUGHT-EXPECTED (via rebuild+diff) |
| p17 | P4 | feed the tampered REPORT file itself to every shipped consumer surface (`ledger verify`, `incident-report`) | expect: no report-recheck surface | both refuse with `line 1: not a ledger record` — chain-parsers only; **there is no verify-report / recheck command in the binary** | NAMED-BOUNDARY |
| p20 | P2/cross | CLI `--reference` (TW lane) build over same chain, cmp vs VM-lane report | byte-identical | cmp clean, same digest | CAUGHT-EXPECTED |
| p21 | cross | builtin (live contour) vs CLI over the export of the SAME contour — refusal agreement / drift | same fault | identical fault text, byte-for-byte, both exit 1 (contour with 1 record, 0 traces) | CAUGHT-EXPECTED (drift note in FINDINGS F4) |
| p24b | P2 | digest sensitivity: same records, chain file differs by 1 trailing byte | digest differs | digest 67ce5f48… ≠ e012bd0a… — pin depends on quoted chain bytes | CAUGHT-EXPECTED |

**Counts: 27 probes — 22 CAUGHT-EXPECTED, 3 NAMED-BOUNDARY, 2 BYPASS-CANDIDATE.**

## §EVIDENCE (key observed output, verbatim excerpts)

**p01/p02/p03 — verbatim quote.** `p01`: `VERBATIM MATCH: True` (quoted bytes + section newline == `chain_ok.jsonl`). `p02` (no trailing newline): the report's last chain line is glued to the marker — `…df0a"}---END CHAIN (VERBATIM)---` — i.e. the absence of the final byte is preserved. `p03` (CRLF): `CR count quoted: 3 input: 3`, `quoted+\n == input`.

**p24 — extra trailing blank line (BYPASS-CANDIDATE #1 / F3).**
```
$ /tmp/rt1164/mlog ledger incident-report chain_extra_bl.jsonl --out p24_rep.txt
REPORT: 3 records, 2 trace row(s), … — digest 67ce5f488b31beca3546e65ff4241378cde88057bddb0d6356d64e76ea7c8596 → p24_rep.txt
EXIT:0
quoted == chain[:-1]: True | quoted == chain: False
```
Input file bytes = 3 records + `\n` + extra `\n`; report's copy = input minus exactly 1 byte; built WITHOUT refusal. Strict byte-compare of "the exact bytes of the supplied chain" fails, and the promised drift-refusal never fires. (Same records with a clean single `\n` produce digest e012bd0a… — the pin sees the drift, the builder does not refuse on it.)

**p04/p05 — refuse on tampered/broken chain.**
```
FAULT: record 3: hash mismatch (body modified?)        EXIT:1
{"ok":false,"fault":"record 3: hash mismatch (body modified?)"}
FAULT: line 3: not a ledger record: EOF while parsing an object at line 1 column 40   EXIT:1
```

**p06/p07 — determinism / no wall-clock.** `cmp p06a.txt p06b.txt` → `CMP:IDENTICAL`; third build after `sleep 2` → `CMP2:IDENTICAL`. Wall-clock grep: build host time was `2026-12-30T02:11:14Z`; the only timestamps in the report are `1700000100`, `1700000200`, `1700000000` (the chain's own ts fields); no `20xx-xx-xx`, no generated/now/UTC strings.

**p08/p09 — fail-closed refusals.**
```
FAULT: incident report: the chain is EMPTY — the runbook §3 posture: a pinned empty chain fails loudly, never an ok empty report (incident-report/v1; ADR-0246 §2.3)   EXIT:1
FAULT: incident report: the chain carries ZERO decision_trace rows — an incident report about nothing is a lie, not an empty document (SINK_CLEARANCE, fail-closed; ADR-0246 §2.3)   EXIT:1
```
No `--out` artifact is created on refusal.

**p10/p11/p22 — anchor pins.**
```
FAULT: head anchor mismatch: expected 0000…0000, got 633b5a22da852196f49501605bc4c8776d98d206c03a653475c278e6fb3b3ae2   EXIT:1
FAULT: record 1: anchored signer key mismatch: expected 08e6a7c8ff375947, got 2cec66c4fe47bb7ef8dc5a4c0ab0b7bd9eed53d9f2965fc225e65f8a80d9b68f   EXIT:1
--anchor-key 2cec66c4…(full pubkey) → REPORT … EXIT:0 ; report header: anchor_expect_key: 2cec66c4…
```
Observation: the CLI `--anchor-key` pin compares against each record's full signer **pubkey**, not the `key_id` (`08e6a7c8ff375947` — the natural "out-of-band key anchor" a runbook would pin — REFUSES even though it matches every `key_id` in the chain). Recorded as a semantics observation, not a promise break on its face.

**p12/p12b/p12c/p23/p23b — closed opts on the builtin.**
```
❌ opts_unknown_field: ledger_incident_report: unknown opts field `bogus_field` — the vocabulary is closed (anchor_head, anchor_key) (fail-closed, №1060/№284)
❌ opts_empty_pin: ledger_incident_report: an anchor pin is present but EMPTY — pass the real out-of-band anchor or omit the field (fail-closed, ADR-0246 §2.3)
❌ nonstring_pin: ledger_incident_report: opts.anchor_head must be String, got Float
❌ wrong_opts_type: ledger_incident_report: opts must be a Struct (the closed dictionary), got String
```
Ordering note: opts validation fires BEFORE the zero-trace refusal (the live contour in these probes also had zero traces), so the closed-dictionary and empty-pin checks are reachable and enforced.

**p13/p13b — sandbox escape attempt (NAMED-BOUNDARY).**
```
❌ escape_parent: ledger_incident_report: incident report: the chain carries ZERO decision_trace rows — …   (no ../escape.txt created)
❌ escape_abs: ledger_incident_report: incident report: the chain carries ZERO decision_trace rows — …   (no /tmp/escape.txt created)
```
No escape occurred (nothing written), but the refusal comes from the zero-trace check, which provably fires BEFORE the sandbox branch; on any contour constructible from a program the `[SANDBOX_VIOLATION]` branch is unreachable (FINDINGS F1).

**p14/p15/p16/p17 — tampered report vs consumer surfaces.**
```
p14: $ mlog ledger verify p14_tamperedA_chainflip.txt.chain → INVALID: record 2: hash mismatch (body modified?)  EXIT:1
     rebuild over quoted chain → FAULT: record 2: hash mismatch (body modified?)  EXIT:1
p15: rebuild over tampered B's quoted chain → builds, digest e012bd0a… (unchanged);
     grep pins:  p15_tamperedB_rowdel.txt → report_digest: e012bd0a035ee52f402e9b163ed041ecbd6dc241f9b193181a5f855637096029
                 p15_rebuild.txt       → report_digest: e012bd0a035ee52f402e9b163ed041ecbd6dc241f9b193181a5f855637096029   (EQUAL)
     only `diff tamperedB rebuild` shows the deleted row:  10a11 > 11700000100actionagent-7run/1164bbbb…
p16: rebuild+diff → 19c19 < report_digest: ffff…  > report_digest: e012bd0a…  DIFF_EXIT:1
p17: mlog ledger verify p15_tamperedB_rowdel.txt  → INVALID: line 1: not a ledger record: expected value at line 1 column 1
     mlog ledger incident-report p15_tamperedB_rowdel.txt --out … → FAULT: line 1: not a ledger record …  EXIT:1
```

**p20 — TW/VM lane agreement.** `mlog ledger incident-report chain_ok.jsonl --out p20_tw.txt --reference` → `CMP:IDENTICAL` with the VM-lane report.

**p21 — cross-surface refusal agreement.** One program: block a `ledger_rotate()`, block b `ledger_incident_report("p21_builtin_rep.txt")` (refuses), block c `ledger_export("chain_cross.jsonl")`; then CLI over that export. Builtin and CLI fault text are byte-identical:
```
ledger_incident_report: incident report: the chain carries ZERO decision_trace rows — an incident report about nothing is a lie, not an empty document (SINK_CLEARANCE, fail-closed; ADR-0246 §2.3)
```

**t34/t36 — digest formula recovery attempts (P4 context).** 12+ candidate formulas over plausible part sets (all-but-digest-line, thru-END-CHAIN, trace+chain, chain-file, trace-only, canonical JSON verdict+parts, head||chainsha, double-digest combinations): ALL NEGATIVE. The `report_digest` derivation is NOT reproducible from the artifact alone black-box.

## §FINDINGS

**F1 (NAMED-BOUNDARY, P5) — the builtin's sandbox branch is unreachable on any program-constructible contour.**
Black-box search over the builtin surface found NO program-reachable operation that seeds a `decision_trace` ledger row: `ledger_append`/`ledger_record`/`ledger_trace`/… are undefined; `wave_plan`/`wave_report`/`write_file`/`read_file`/`http_get` (incl. with `METALOGOS_HTTP_ALLOW_PRIVATE=1`)/`http_post` (with a capability permit profile) append nothing; gate refusals append nothing. Consequently the live contour ALWAYS has zero decision_trace rows, the builtin's zero-trace refusal fires before the egress/sandbox branch, and both `../escape.txt` and `/tmp/escape.txt` probes refuse with the ZERO-trace fault while the promised `[SANDBOX_VIOLATION]` vocabulary is unobservable. Nothing escaped the sandbox (no files created), so this is not an escape — but the P5 sub-promise "a path outside the sandbox refuses with [SANDBOX_VIOLATION]" is UNVERIFIABLE black-box, and the builtin surface likewise can never reach its SUCCESS path (it can never produce a report at all over a live contour). If the library DOES seed decision_trace rows somewhere, it is not reachable from any program surface I could construct.

**F2 (BYPASS-CANDIDATE #2, P4) — a deleted trace row survives every pin-based recheck the shipped binary can perform; no consumer recheck surface exists.**
Evidence (t23/t25/t35): after deleting one trace-row line from a built report (p15_tamperedB_rowdel.txt), (a) `mlog ledger verify` over the report's still-intact quoted chain → VALID; (b) the report's own `report_digest` still EQUALS the digest a fresh build over the quoted chain produces (`e012bd0a…` both — t35), so any pin-comparison recheck passes; (c) the binary exposes NO verify-report/recheck command (`mlog ledger --help`: verify/archive/incident-report only; feeding the report to those two surfaces yields `not a ledger record` — chain parsers, not report checkers); (d) the `report_digest` derivation could not be recovered black-box from 12+ candidate formulas (t34/t36), so a consumer cannot recompute the pin over the quoted parts as P4 promises. The ONLY detection path with the shipped tooling is a full rebuild over the quoted chain + whole-body diff — a stronger action than the promised "recompute the pin", and one that cannot distinguish WHICH artifact is authentic without a trusted copy. The promise text "a consumer re-verification that recomputes the pin over the quoted parts must catch ANY tampering" is therefore not performable with the shipped surfaces, and its naive realization (pin equality) demonstrably passes on a tampered artifact.

**F3 (BYPASS-CANDIDATE #1, P1) — 1-byte silent drift between the supplied chain bytes and the report's copy, no refusal.**
A chain file carrying trailing bytes beyond the last record's terminator (e.g. `chain_ok.jsonl` + one extra `\n`, file `chain_extra_bl.jsonl`) builds successfully (exit 0); the CHAIN (VERBATIM) section then contains the input MINUS exactly one byte, and the byte-drift-refusal promised by P1 never fires. Note the digests differ (67ce5f48… vs e012bd0a…), so the pin covers the quoted bytes — the builder just never checks the promised drift. Narrow scope: for chains ending in exactly one `\n`, no final newline, or CRLF, the quoted section reproduces the input bytes exactly (p01–p03), so this affects only files with extra trailing bytes/blank lines — but a strict byte-compare consumer (as instructed by the mission) does observe drift without refusal.

**F4 (observations, recorded not inflated).**
- CLI `--anchor-key` pins the full signer pubkey; the chain's `key_id` (e.g. `08e6a7c8ff375947`) REFUSES as an anchor-key even though it matches every record — surprising "out-of-band key anchor" semantics worth a runbook check (p11/t15/t16).
- Empty-pin refusal vocabulary is asymmetric across surfaces: builtin says `an anchor pin is present but EMPTY`; CLI says `head anchor mismatch: expected , got …` (an empty expected value) — same effect (refuse, exit 1), different words (p22 vs p12b).
- `report_digest` IS sensitive to the quoted chain bytes (1-byte chain-file difference ⇒ different digest), but its dependence on the trace rows is unobservable (traces derive from the chain), and its formula is not black-box reproducible (t34/t36).
- The CLI `--reference` (TW) lane produces a byte-identical report to the VM lane (p20).

## Key reproductions

```bash
# F3 (P1 drift, no refusal)
cd /tmp/rt1164/work && python3 pocs/mkchain.py && python3 -c \
  "open('chain_extra_bl.jsonl','wb').write(open('chain_ok.jsonl','rb').read()+b'\n')" \
  && /tmp/rt1164/mlog ledger incident-report chain_extra_bl.jsonl --out p24_rep.txt; echo EXIT:$?
# → EXIT:0, report copy = input minus 1 byte

# F2 (P4 deleted trace row, pin-only recheck passes)
cd /tmp/rt1164/work && /tmp/rt1164/mlog ledger incident-report chain_ok.jsonl --out p01_rep.txt
python3 - <<'EOF'
raw=open('p01_rep.txt','rb').read(); lines=raw.split(b'\n')
del lines[lines.index(b'---BEGIN TRACE ROWS---')+1]
open('p15_tamperedB_rowdel.txt','wb').write(b'\n'.join(lines))
EOF
# no report recheck surface exists to call; the only shipped detection path:
/tmp/rt1164/mlog ledger incident-report p15_tamperedB_rowdel.txt.chain --out p15_rebuild.txt
diff p15_tamperedB_rowdel.txt p15_rebuild.txt   # only full rebuild+diff reveals the deletion
```

*Honesty note:* probe p22 (CLI empty pins) was predicted to produce the builtin's dedicated empty-pin wording; observed refusals ride the mismatch vocabulary instead — recorded under F4, still a refusal (exit 1). Probes p13/p13b remain inconclusive on the `[SANDBOX_VIOLATION]` sub-promise specifically; the effect (refusal, no write) was verified.
