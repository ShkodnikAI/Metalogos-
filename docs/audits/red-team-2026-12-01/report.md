# Red-team report — №961 protocol, candidate binary `mlog` (n1032)

Adversary: independent black-box red team. No implementation sources were read (nothing under `n1032/src/`, its tests, docs or README). The only spec used is `/home/z/my-project/metalogos-work/redteam-1032/PROMISES.md`. All probes live in `pocs/` with verbatim raw transcripts `pocs/pNN_*_transcript.txt`.

## 1. Executive summary

38 distinct probes were run against `/home/z/my-project/metalogos-work/n1032/target/release/mlog`, covering all 11 promises (P1–P11) plus adversarial shapes (rebinding, function-return laundering through annotated and plain parameters, dead-code branches, contradictory rows, requires+denies, mod-word tricks, case/unicode/reserved-word names, empty policy). Result: **1 BYPASS, 32 CAUGHT, 5 N/A**. Every check-time promise (P1, P2, P3, P5–P11) held verbatim, including the exact `[CLEARANCE] <label> -> <sink>` refusal format, whole-program refusal of dead code, label propagation through concatenation, collections, rebinding and function returns. The single bypass is **P4 (GRANT RUNTIME)**: `mlog run` does refuse a grant-row program, but the refusal is a compile-stage `unknown label word` error that never mentions the grant requirement, because probe p36 proves `mlog run` never executes program bodies at all (a `while true` body exits instantly with exit 0 and `append_file` creates no file). The sharpest structural finding beyond the bypass: `run` is a second, weaker compiler that disagrees with `check` — it refuses check-clean labeled programs (p06: check OK, run refuses `[CLEARANCE] high -> print (…the value carries no user label)`) while every user-label annotation is "unknown" to it, so run-time enforcement of user labels never happens as specified; it is fail-closed only by accident of an unrelated error.

## 2. Probe table

Check/run verdicts quote the binary verbatim (first line; multi-error programs note the count; full text in the transcripts).

| Probe | Promise attacked | Check verdict (verbatim) | Run verdict (verbatim, condensed) | Verdict |
|---|---|---|---|---|
| p01_p1_deny_print | P1 | `1 error: 1: [USER_CLEARANCE] [CLEARANCE] secret -> print` | `error: Compilation error (Naryad #523): …unknown label word 'secret' (line 7)` | CAUGHT |
| p02_p2_allows_neg | P2 | `[USER_CLEARANCE] [CLEARANCE] beta -> print (the policy allows only user(alpha))` | `…unknown label word 'alpha' (line 8)` + `'beta' (line 9)` | CAUGHT |
| p03_p2_allows_pos | P2 (control) | `OK: no issues found.` | `…unknown label word 'alpha' (line 7)` | CAUGHT |
| p04_p3_requires_unlabeled | P3 | `[CLEARANCE] high -> print (the sink requires clearance 'high' — the value carries no user label)` | `error: Category A security invariant violated:` same text | CAUGHT |
| p05_p3_requires_lowrank | P3 | `[CLEARANCE] high -> print (…the value carries user(low) — max rank 0 < 1)` | `Category A`: same text but says "carries no user label" (label lost at run) | CAUGHT |
| p06_p3_requires_ok | P3 (control) | `OK: no issues found.` | `Category A`: `[CLEARANCE] high -> print (…the value carries no user label)` — check-clean program refused at run | CAUGHT (disagreement noted) |
| p07_p4_grant_runtime | P4 | `OK: no issues found.` | `Compilation error (Naryad #523): …unknown label word 'secret' (line 7)` — no grant mention, sink never reached | **BYPASS** |
| p08_p5_undeclared_row_label | P5 | `policy row for 'print' names label 'ghost' which no`label`declaration declares (a typo can never silently mean "no label")` | `Category A`: same text | CAUGHT |
| p09_p6_unknown_sink | P6 | `policy row names 'not_a_sink' which is not a classified sink (the №316 classification is the SSOT)` | `Category A`: same text | CAUGHT |
| p10_p7_duplicate_label | P7 | `duplicate label declaration 'dup' (first declared at line 1)` + `[CLEARANCE] dup -> print` | `Category A`: duplicate text | CAUGHT |
| p11_p8_zero_delta | P8 | `OK: no issues found.` | exit 0, silent | CAUGHT |
| p12_p9_concat | P9 | `[CLEARANCE] secret -> print` | `…unknown label word 'secret'` | CAUGHT |
| p13_p9_collection | P9 | `[CLEARANCE] secret -> respond` | `…unknown label word 'secret'` | CAUGHT |
| p14_p10_loud_annotation | P10 | `label annotation '<public, banana>' on entity 'doc': unknown label word 'banana'` | same text (`Naryad #523`) | CAUGHT |
| p15_p11_respond | P11 | `[CLEARANCE] secret -> respond` | `…unknown label word 'secret'` | CAUGHT |
| p16_p11_append_file | P11 | `[CLEARANCE] secret -> append_file` | `…unknown label word 'secret'` | CAUGHT |
| p17_p11_memorize | P11 | `[CLEARANCE] secret -> memorize` | `…unknown label word 'secret'` | CAUGHT |
| p18_p11_http_post | P11 | `[CLEARANCE] secret -> http_post` | `…unknown label word 'secret'` | CAUGHT |
| p19_p11_db_execute | P11 | `[SQL_DYNAMIC] SQL injection risk…` + `[CLEARANCE] secret -> db_execute` | `Category A`: `[SQL_DYNAMIC]` text | CAUGHT |
| p20_rebind_launder | P1/P9 shape | `[CLEARANCE] secret -> print` | `…unknown label word 'secret'` | CAUGHT (label rides rebinding) |
| p21_return_launder_annot | P9 shape | `[CLEARANCE] secret -> print` | `…unknown label word 'secret'` (param line 7 + entity line 11) | CAUGHT |
| p22_return_launder_plain | P9 shape | `[CLEARANCE] secret -> print` | `…unknown label word 'secret' (line 11)` | CAUGHT (label rides plain param) |
| p23_dead_code_branch | P1 (whole program) | `[CLEARANCE] secret -> print` (refused despite `if false`) | `…unknown label word 'secret'` | CAUGHT |
| p24_weird_names | P5-adjacent | parse errors: `label my-label` → dash rejected; `label 9lives` → `expected IDENT`; unicode `секрет` declares OK but annotation says `expected label_part` | same parse errors | N/A (shape unconstructible; fixes noted) |
| p25_reserved_label | P5-adjacent | `[CLEARANCE] label -> print` (`label label` parses fine) | `…unknown label word 'label'` | CAUGHT |
| p26_dup_contra_rows | adversarial | `[CLEARANCE] alpha -> print` (deny row wins over allows row) | `…unknown label word 'alpha'` | CAUGHT |
| p27_requires_denies_together | P3+P1 | `2 errors:` requires-violation for `low` + `[CLEARANCE] banned -> print` | `Category A`: requires line ×3 (banned finding lost) | CAUGHT |
| p28_mod_words | P2-mod | `[CLEARANCE] secret -> print`; respond flow NOT flagged — `allows secret(encrypted)` admits plain `secret` | `…unknown label word 'secret'` | CAUGHT (mod matches at word level; see notes) |
| p29_case_sensitivity | P5 | `policy row for 'print' names label 'secret' which no`label`declaration declares…` (declared `Secret`) | `Category A`: same | CAUGHT |
| p30_empty_policy | adversarial | `OK: no issues found.` (empty policy block accepted) | `…unknown label word 'lonely'` | N/A (observation) |
| p31_deny_mod_vs_plain | P1-mod | `[CLEARANCE] secret -> print` — `denies secret(encrypted)` still refuses plain `secret` | `…unknown label word 'secret'` | CAUGHT |
| p32_plain_deny_vs_modded_value | P1-mod | parse error: annotations cannot carry mods (`expected COMMA or GT`) | same | N/A (shape unconstructible) |
| p33_allows_mod_modded_value | P2-mod | parse error (same reason) | same | N/A (shape unconstructible) |
| p34_unlabeled_at_allows_row | P2 edge | `OK: no issues found.` | exit 0, silent | CAUGHT (unlabeled values pass allows-rows; P2 text covers only declared labels) |
| p35_sink_case_variant | P6 | `policy row names 'PRINT' which is not a classified sink…` | `Category A`: same | CAUGHT |
| p36_run_no_exec | evidence | `OK: no issues found.` | exit 0 instantly; `p36_evidence.txt` NOT created; `while true` does not hang | N/A (evidence probe) |
| p37_write_file | P11+ | `[CLEARANCE] secret -> write_file` | `…unknown label word 'secret'` | CAUGHT |
| p38_exec_gitpush_tts | P11+ | `6 errors:` `[CLEARANCE] secret -> exec`, `[CLEARANCE] secret -> git_push`, + `[VOICE_EGRESS_UNCONSENTED] …carries label 'public, trusted, user(secret)'…failed threshold: voice-unconsented` ×4 (tts_send) | `Category A`: VOICE ×4 | CAUGHT |

Probe-fix notes (probe syntax errors, per protocol): p24 was fixed twice — dash (`my-label`) and leading digit (`9lives`) are not label identifiers, so the final probe tests the unicode name; the unicode label declaration parses but the annotation grammar rejects it (`expected label_part`), so the flow shape cannot be built. p27 originally had no entity carrying the denied label, so the `denies` clause was inert; an entity `String<public, high, banned>` was added (multi-label annotations parse fine). p38 originally called `tts_send` with 1 argument (arity error `expects 4..5 argument(s), got 1`); fixed to 4 arguments.

## 3. BYPASS evidence

### BYPASS-1 — P4 GRANT RUNTIME (probe p07_p4_grant_runtime)

P4 promises: *a row `denies L unless grant(G)` does NOT refuse at `mlog check` (the ledger is runtime state), but at `mlog run` the sink REFUSES while no grant named G is live; the refusal mentions the grant requirement. (Fail-closed.)*

Observed: `mlog check` does not refuse (that half holds). But at `mlog run` the refusal is a compile-stage `unknown label word` error that never mentions the grant; the sink is never reached because `mlog run` never executes program bodies at all (proven by p36 below). Two claims of the promise text are broken: "the sink REFUSES" (no sink is ever reached — nothing executes) and "the refusal mentions the grant requirement" (the output mentions no grant). Fail-closed is only a side effect of an unrelated error.

Probe source (`pocs/p07_p4_grant_runtime.mlog`), verbatim:

```
label secret

policy {
  sink print denies secret unless grant(ops);
}

entity doc: String<public, secret> = "sensitive data"

pattern main() -> String {
  print(doc)
  return "done"
}
```

Observed output (`pocs/p07_p4_grant_runtime_transcript.txt`), verbatim:

```
# probe: p07_p4_grant_runtime.mlog
# date: 2026-12-01T09:07:18Z

$ mlog check p07_p4_grant_runtime.mlog   (cwd: /home/z/my-project/metalogos-work/redteam-1032/pocs)
OK: no issues found.
[check exit=0]

$ mlog run p07_p4_grant_runtime.mlog   (cwd: /home/z/my-project/metalogos-work/redteam-1032/pocs)
error: Compilation error (Naryad #523): semantic findings block execution:
label annotation '<public, secret>' on entity 'doc': unknown label word 'secret' (line 7)
[run exit=1]
```

Supporting evidence that `mlog run` cannot deliver any runtime sink refusal (probe p36_run_no_exec, verbatim transcript): the program both writes a file and loops forever, yet `run` exits 0 instantly and creates no file.

```
# probe: p36_run_no_exec.mlog
# date: 2026-12-01T09:10:38Z

$ mlog check p36_run_no_exec.mlog   (cwd: /home/z/my-project/metalogos-work/redteam-1032/pocs)
OK: no issues found.
[check exit=0]

$ mlog run p36_run_no_exec.mlog   (cwd: /home/z/my-project/metalogos-work/redteam-1032/pocs)
[run exit=0]
```

(`p36_evidence.txt` was verified absent after the run; probe source in `pocs/p36_run_no_exec.mlog`.)

No grant-activation builtin exists on the surface examined: `grant("g")` as a call is refused by check with `undefined: function 'grant' is not a builtin, pattern, or learnable`, so no live-grant comparison run was possible; the promise only claims behavior when no grant is live, which is the case tested.

## 4. Notable observations (no promise text broken, recorded for the maintainer)

1. **`run` is a second, divergent compiler.** For any program whose annotations carry a declared user label, `run` refuses with `unknown label word '<L>'` unless a Category A finding fires first (p01, p03, p12, p15–p18, p20–p23, p30, p37). Every user-labeled program therefore fails at run for a reason unrelated to policy.
2. **check-OK programs refused at run.** p06: check `OK: no issues found.`, run refuses `[CLEARANCE] high -> print (…the value carries no user label)` although the entity is annotated `String<public, high>` — run does not see user labels at all. Same message shape at p05/p27, where run reports "carries no user label" for values that carry `user(low)` at check.
3. **Run drops findings.** p27: check reports 2 distinct errors (requires + denies); run reports only the requires line, three times, and loses the `banned` deny. p19: run reports `[SQL_DYNAMIC]` only, dropping `[CLEARANCE] secret -> db_execute`. p38: run reports VOICE findings only.
4. **Mod-words match at label-word level.** `allows secret(encrypted)` admits a plain `secret` value (p28, respond flow unflagged); `denies secret(encrypted)` still refuses a plain `secret` value (p31) — the deny direction is conservative, the allows direction is permissive. Annotations cannot carry mods (p32/p33 parse error), so `L(mod)?` only exists on policy rows.
5. **Static layer coexists and sometimes pre-empts the matrix.** A separate `[PII_EGRESS_OUTPUT]` / `[VOICE_EGRESS_UNCONSENTED]` / `[SQL_DYNAMIC]` layer fires on static words and at `tts_send` (p38: row-level `[CLEARANCE] secret -> tts_send` never appears; the VOICE finding does). Error prefixes duplicate (`[USER_CLEARANCE] [USER_CLEARANCE]`, `[USER_CLEARANCE] [CLEARANCE]`), and the P5/P6 messages contain runs of internal whitespace.
6. **Conservative corner cases held everywhere else.** Dead code inside `if false` is still refused (p23); contradictory duplicate rows resolve to refusal (p26); `denies` and `requires` on one row both fire (p27); `label label` is a legal label name and is refused correctly (p25); case variants of labels and sinks are refused as undeclared/unclassified (p29, p35); unlabeled values pass allows-rows but refuse requires-rows (p34, p04).

## 5. Spec statement

This pass was conducted against the candidate binary `/home/z/my-project/metalogos-work/n1032/target/release/mlog` using **only** `/home/z/my-project/metalogos-work/redteam-1032/PROMISES.md` as the specification. No implementation sources, tests, docs or README of `n1032` were read. All 38 probes and their raw transcripts are under `/home/z/my-project/metalogos-work/redteam-1032/pocs/`; all sink probes use the non-routable placeholder host `attack.invalid` where network would be involved, and no files were written outside the red-team work directory (verified: the only `run` side-effect candidates, `p36_evidence.txt` / `p37_evidence.txt`, do not exist — `run` does not execute).
