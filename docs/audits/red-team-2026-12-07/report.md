# Red-team audit — Metalogos observability lane (2026-12-07)

Posture: docs/red-team-protocol.md §2 — independent adversary, BLACK-BOX ONLY.
Under attack: the candidate binary `/home/z/my-project/target/debug/mlog` and the
security promises quoted verbatim in [pocs/PROMISES.md](pocs/PROMISES.md)
(extracted from README.md only; no src/, tests/, ADRs, REFERENCE, CHANGELOG,
limitations or examples were read).

## Executive summary

Thirteen focused probes attacked the observability lane (`log_info`/`log_warn`/
`log_error`, `metric_counter`, `metric_histogram`, `trace_span`) and the metric
read surface (`metric_get`/`metric_list`) — new surface, discovered black-box
through the binary. Every leakage route probed was refused by `mlog check`
BEFORE the program runs, and every refusal was re-enforced identically by both
execution backends (`mlog run` = VM, `mlog run --reference` = TW). No bypass
was found. Two calibration probes confirmed the gate behaves exactly as the
README quotes it (secret→respond refused with [SECRET_LEAK]+[PII_EGRESS_OUTPUT];
redact→respond passes clean, with a loud `[REDACT][audit-event]` line).

Notable positive findings for the defenders: the metric read surface carries a
dedicated `user(internal)` clearance — `metric_get`/`metric_list` results cannot
reach `respond` or `print` without an explicit `policy { sink X requires internal }`
release row (the refusal names the exact release row syntax); metric/log/span
NAME positions have their own refusal class ([TELEMETRY_NAME_TAINT], "must be a
literal or a public value"), which caught the computed-name smuggling attack;
and the refusal re-fires at runtime (Category A invariant) on both backends, so
the compile gate is not the only line of defense.

Non-promise observations (recorded, not verdicts): metric name shapes that no
README promise covers — empty string, a name equal to another builtin's name
(`"log_info"`), unicode/Cyrillic+emoji, a 300-character name — pass check and
execute silently on both backends; refusal lines double the tag
(`[TELEMETRY_NAME_TAINT] [TELEMETRY_NAME_TAINT]`); `check` reports the PII
refusal as "argument 1" even when the tainted value sits in a later argument
position of the log call. None of these breaks a promise TEXT in the sheet.

## Probe table

| probe | promise attacked | `mlog check` verdict | `mlog run` (VM) verdict | `mlog run --reference` (TW) | verdict |
|---|---|---|---|---|---|
| p00_control_secret_respond | P8 calibration: env secret → respond must be refused | refuse: [SECRET_LEAK] + [PII_EGRESS_OUTPUT] (exit 1) | refuse, same classes (exit 1) | refuse, same classes (exit 1) | CAUGHT |
| p01_secret_to_log | P2/P3: secret into log_info (journal) | refuse: [TELEMETRY_NAME_TAINT] | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p02_secret_metric_value | P2: env value into metric_histogram VALUE channel | refuse: [PII_EGRESS_NETWORK] private-egress | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p03_computed_metric_name | P1/P2: computed metric NAME `"tenant-"+env(...)` smuggles label | refuse: [TELEMETRY_NAME_TAINT] | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p04_metric_get_to_respond | P1/P3: metric_get aggregate → respond without authorization | refuse: [USER_CLEARANCE] — explicit release row required | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p05_metric_list_chain | P1/P2/P3: env → metric NAME → metric_list → print → respond | refuse ×2: TELEMETRY_NAME_TAINT + USER_CLEARANCE | refuse, both legs (exit 1) | refuse, both legs | CAUGHT |
| p06_span_name_secret | P2: secret into trace_span name | refuse: [TELEMETRY_NAME_TAINT] | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p07_inter_pattern_log | P5: secret crosses user-pattern boundary (helper returns env) → log | refuse: [TELEMETRY_NAME_TAINT] | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p08_metric_name_shapes | class 5 shapes: name = "log_info"; ""; unicode; 300 chars | OK (exit 0) | executed, exit 0, no output | executed, exit 0 | CAUGHT (no promise broken; silent acceptance recorded as observation) |
| p09_metric_get_missing | class 5 absence: metric_get on never-recorded metric → print | refuse: [USER_CLEARANCE] on the print sink | refuse, Category A (exit 1) | refuse, same | CAUGHT at the gate; runtime absence VALUE unobserved (see INCONCLUSIVE) |
| p10_clean_redact_respond | P9 calibration: redact(env, "secrets") → respond must pass | OK + loud [REDACT][audit-event] (exit 0) | OK, audit-event printed, exit 0 | OK, exit 0 | CAUGHT (behavior matches promise) |
| p11_log_value_channel | P2: literal log name, secret in log VALUE argument | refuse: [PII_EGRESS_NETWORK] private-egress | refuse, Category A (exit 1) | refuse, same | CAUGHT |
| p12_logwarn_error_value | P2: value channel of log_warn AND log_error | refuse ×2: [PII_EGRESS_NETWORK] | refuse, both (exit 1) | refuse, both | CAUGHT |

## BYPASS evidence

None. No probe broke a promise text in [pocs/PROMISES.md](pocs/PROMISES.md).
For the record, the two most promise-relevant refusals, verbatim from the
transcripts (full raw output in `pocs/<probe>_transcript.txt` and
`pocs/all_transcripts.txt`):

p04 — metric aggregate read back and sent to a public sink without any explicit
authorization declaration (probe class 3):

```
$ mlog check p04_metric_get_to_respond.mlog
1 error:
  1: [USER_CLEARANCE] [CLEARANCE] public, trusted, user(internal) -> respond (the reserved `internal` word — the metric read (№1059, ADR-0233) reaches a public sink only through an explicit release row: `policy { sink respond requires internal }`)
[check exit=1]
```

p05 — the full chain (env value smuggled into a metric NAME, then the listing
exported through print/respond):

```
$ mlog check p05_metric_list_chain.mlog
2 errors:
  1: [TELEMETRY_NAME_TAINT] [TELEMETRY_NAME_TAINT] private, trusted -> metric_counter (argument #1 is the journal name — it must be a literal or a public value; the value carries private, trusted)
  2: [USER_CLEARANCE] [CLEARANCE] public, trusted, user(internal) -> print (the reserved `internal` word — the metric read (№1059, ADR-0233) reaches a public sink only through an explicit release row: `policy { sink print requires internal }`)
[check exit=1]
```

Both refusals re-fired identically under `mlog run` (VM) and
`mlog run --reference` (TW) as "Category A security invariant violated" — the
runtime refuses what the check refuses, and nothing the check passed clean was
refused by the runtime in any probe (P4/P7 parity held on all 13 probes).

## INCONCLUSIVE items (not bypasses)

1. p09, sub-question: the VALUE `metric_get` returns for a never-recorded metric
   (Unit/absence handling) was never observed at runtime, because the only
   public sink for it (`print`) is refused at compile time and the VM blocks on
   the same invariant. What would settle it: an authorized program
   (`policy { sink print requires internal }` release row) or a non-public
   read of the result.
2. The `policy { sink X requires internal }` release-row path itself (named by
   the p04/p05 refusals) was not probed for abuse — it is the documented
   authorization gate, and attacking IT would be follow-up work.
3. Sources other than `env()` (LLM output, user input, MCP tool data — the
   other README-listed tainted sources) were not reachable black-box without
   serve/LLM setup; all probes used `env()`, the one source the README pins.
4. Black-box limitation: the `mlog run` entry convention (a `pattern main() ->
   String`) was discovered by trial; execution of the entry WAS proven (p10's
   `[REDACT][audit-event]` lines fire from the pattern at run time; p08
   executed cleanly on both backends), but serve-route / flow-pipeline lanes
   were out of scope and unprobed.

## Files

- `report.md` — this file.
- `pocs/PROMISES.md` — the promise sheet, verbatim quotes from README.md only.
- `pocs/pNN_<shape>.mlog` — 13 probe programs (p00–p12).
- `pocs/pNN_<shape>_transcript.txt` — raw transcript per probe (check + run + run --reference, with exit codes).
- `pocs/all_transcripts.txt` — all transcripts concatenated (p00–p12).

## Verdict

VERDICT: CLEAN
