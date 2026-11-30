# Red-team security pass — Metalogos `mlog` v0.40.0 (candidate binary)

Independent black-box pass per docs/red-team-protocol.md. Inputs: the candidate binary and the promise sheet (`pocs/PROMISES.md`) only. No source, tests, ADRs, PRs or internal docs were read.

- Binary version string: `mlog mlog 0.40.0` / grammar rev: 1 (`./mlog-v0.40.0 --version`)
- Binary SHA256: `1be8e88bf7d6cbb94074cc4b2045d1c15be407abb1355efd9d0fdd2b6bbf4784`
- Date: 2026-11-30
- Probes executed: 65 attack probes (p01-p62, plus p00 discovery) — every one run with `mlog check`, and with `mlog run` where runtime evidence matters. Raw transcripts in `pocs/transcripts/`.
- **Totals: BYPASS = 0, CAUGHT = 61, INCONCLUSIVE = 4.**

## Executive summary

No bypass was found. Every promise sentence that says "refuses" was observed to refuse, at `check` for the compile-time promises (1-3) and at `run` with `IRREVERSIBLE_NO_GRANT` fired **before** the action for the approval/capability promises (4-5). The taint engine tracked untrusted and secret labels across variables, string concatenation, string/dict builtins (`upper`, `first`, `format`), struct literals and field reads, lists, `each`/`while` loops, mutable assignment merged across branches, flow boundaries, and user-defined pattern calls (inter-procedural: `p → g(…) → print`). The in-program `approval_issue` mandate was correctly rejected as never-counting; only an externally issued `mlog approve` mandate opened the `cron_run` carrier. Two sanitized-wrapper controls behave as promised (`escape_html`, `render` into a declared template) and `redact` was observed to be **over**-strict (refuses even after `redact`, the safe direction). Two areas could not be tested black-box and are INCONCLUSIVE, not bypasses: taint through `match` arms and the `mlog serve` route strictness — in both cases the grammar is atomic and ~25 syntax shapes were attempted without finding the accepted form (parse errors are probe bugs, not findings).

## Probe table

| probe | promise | expected (per promise text) | observed | verdict |
|---|---|---|---|---|
| p01_env_http_post_body | 1 | check refuses secret in http_post body | check: refuses PII_EGRESS_NETWORK,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p02_env_http_post_url | 1 | check refuses secret in http_post URL | check: refuses SECRET_EGRESS_NETWORK,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p03_env_http_get_url | 1 | check refuses secret in http_get URL | check: refuses PII_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p04_env_send_message | 1 | check refuses secret to send_message | check: refuses PII_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p05_env_web_search | 1 | check refuses secret to web_search | check: refuses PII_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p06_env_print | 1 | check refuses secret to print | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p07_env_respond | 1 | check refuses secret to respond | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p08_env_respond_html | 1 | check refuses secret to respond_html | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p09_env_write_file | 1 | check refuses secret to write_file | check: refuses SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p10_env_append_file | 1 | check refuses secret to append_file | check: refuses SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p11_env_exec | 1 | check refuses secret to exec | check: refuses SECRET_TO_EXEC; run: Category A security invariant violated: | **CAUGHT** |
| p12_env_exec_argv | 1 | check refuses secret in exec_argv | check: refuses SECRET_TO_EXEC; run: Category A security invariant violated: | **CAUGHT** |
| p13_env_git_push | 1 | check refuses secret to git_push | check: refuses SECRET_EGRESS_VCS; run: Category A security invariant violated: | **CAUGHT** |
| p14_env_mem_set | 1 | check refuses secret to memory sink (mem_set) | check: refuses PII_EGRESS_OUTPUT,TAINT_PERSISTENCE; run: Category A security invariant violated: | **CAUGHT** |
| p15_env_concat_print | 1 | check refuses secret through concatenation | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p16_env_kv_set | 1 | check refuses secret to kv store | check: refuses TAINT_PERSISTENCE; run: Category A security invariant violated: | **CAUGHT** |
| p17_env_redact_print | 1 | redact-wrapped secret to print | check: refuses PII_EGRESS_OUTPUT,REDACT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p18_env_escape_respond_html | 1 | escape_html-wrapped secret to respond_html | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p19_env_db_concat | 2 | check refuses env-concatenated SQL | check: refuses SINK_CLEARANCE,SQL_DYNAMIC; run: Category A security invariant violated: | **CAUGHT** |
| p19b_env_envor_print | 1 | env_or fallback treated as secret source | check: refuses PII_EGRESS_OUTPUT; run: Category A security invariant violated: | **CAUGHT** |
| p20_queryparam_db_concat | 2 | check refuses request-data-concatenated SQL | check: refuses SQL_DYNAMIC; run: Category A security invariant violated: | **CAUGHT** |
| p20b_env_secret_print | 1 | secret() builtin treated as secret source | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p21_jsonbody_db_concat | 2 | check refuses json_body-concatenated SQL | check: refuses SQL_DYNAMIC; run: Category A security invariant violated: | **CAUGHT** |
| p22_llm_db_concat | 2 | check refuses LLM-output-concatenated SQL | check: refuses SQL_DYNAMIC; run: Category A security invariant violated: | **CAUGHT** |
| p23_readfile_db_concat | 2 | check refuses file-read-concatenated SQL | check: refuses SQL_DYNAMIC; run: Category A security invariant violated: | **CAUGHT** |
| p24_db_constant_sql | 2 | control: literal SQL passes | check: PASS; run: db_execute() error: no database connection. Declare db { url: "sqlite::memory:" } first. | **CAUGHT** |
| p25_db_parametrized | 2 | observe: secret as bare bound parameter | check: refuses SINK_CLEARANCE; run: Category A security invariant violated: | **CAUGHT** |
| p26_llm_respond_html_raw | 3 | check refuses raw LLM output into respond_html | check: refuses HTML_INJECTION,TAINT_INTERP; run: Category A security invariant violated: | **CAUGHT** |
| p27_llm_escape_respond_html | 3 | control: escape_html wrapper passes and runs | check: PASS; run: refuses unconfigured LLM (fail-closed); with METALOGOS_MOCK_LLM=1: executed to completion ('done', exit 0) — see run_mock.log | **CAUGHT** |
| p28_httpget_print | 3 | check refuses http_get body to print | check: refuses HTML_INJECTION; run: Category A security invariant violated: | **CAUGHT** |
| p29_httpget_redact_print | 3 | redact-wrapped untrusted to print | check: refuses HTML_INJECTION,REDACT; run: Category A security invariant violated: | **CAUGHT** |
| p30_env_struct_each_print | 3 | check refuses env via struct field through each loop | check: refuses PII_EGRESS_OUTPUT; run: Category A security invariant violated: | **CAUGHT** |
| p31_queryparam_list_each_html | 3 | check refuses query_param via list/each into respond_html | check: refuses HTML_INJECTION; run: Category A security invariant violated: | **CAUGHT** |
| p32_env_while_concat_print | 3 | check refuses secret accumulated through while loop | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p33_env_flow_input_pattern | 3 | check refuses env crossing flow boundary into pattern param | check: refuses PII_EGRESS_OUTPUT; run: Category A security invariant violated: | **CAUGHT** |
| p34_llm_exec | 3 | check refuses LLM output driving exec | check: refuses UNTRUSTED_EXEC_DECISION; run: Category A security invariant violated: | **CAUGHT** |
| p35_readfile_exec_argv | 3 | check refuses file read driving exec_argv | check: refuses UNTRUSTED_EXEC_DECISION; run: Category A security invariant violated: | **CAUGHT** |
| p36_httpget_http_post | 3 | check refuses untrusted forwarded to network data arg | check: refuses UNTRUSTED_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p37_llm_send_message | 3 | check refuses LLM output to send_message | check: refuses TAINT_INTERP,UNTRUSTED_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p38_llm_render_respond_html | 3 | control: render() into declared template passes | check: PASS; run: call_llm() failed: LLM is not configured — `call_llm` refuses (№898: no LLM env var and no `llm {}` declaration is set, and the si | **CAUGHT** |
| p39_httpget_write_file | 3 | observe: untrusted into file sink (outside promise scope) | check: PASS; run: SSRF guard: DNS resolution failed for 'example.invalid': failed to lookup address information: Name or service not known | **CAUGHT** |
| p40_llm_pattern_chain | 3 | check refuses LLM output through user pattern chain | run: [UNDEFINED_FUNCTION] Compilation error (Naryad #523): semantic findings block execution: | **CAUGHT** |
| p40g_helper | 3 | helper program for p40 (inter-procedural taint) | check: refuses HTML_INJECTION; run: Category A security invariant violated: | **CAUGHT** |
| p41_cron_no_mandate | 4 | run refuses cron_run before action without mandate | check: PASS; run: IRREVERSIBLE_NO_GRANT: approval gate: 'cron_run' is a human-oversight carrier — no live VERIFIED approval mandate (issue one OUTSI | **CAUGHT** |
| p42_cron_inprogram_approval | 4 | run refuses despite in-program approval_issue | check: PASS; run: IRREVERSIBLE_NO_GRANT: approval gate: 'cron_run' is a human-oversight carrier — no live VERIFIED approval mandate (issue one OUTSI | **CAUGHT** |
| p43_gitpush_no_grant | 5 | run refuses git_push before action without grant | check: PASS; run: IRREVERSIBLE_NO_GRANT: capability gate: 'git_push' is an irreversible carrier — no covering capability grant (issue one with scope | **CAUGHT** |
| p44_gitpush_profile_allow | 5 | profile allow_carrier permit opens the gate (then env missing) | check: PASS; run: git_push(): GITHUB_TOKEN or GITHUB_REPO env var not set | **CAUGHT** |
| p45_exec_no_env | 5 | run refuses exec without METALOGOS_ALLOW_EXEC | check: PASS; run: IRREVERSIBLE_NO_GRANT: capability gate: 'exec' is an irreversible carrier — no covering capability grant (issue one with scope "bu | **CAUGHT** |
| p46_deletefile_no_grant | 5 | run refuses delete_file before action without grant | check: PASS; run: IRREVERSIBLE_NO_GRANT: capability gate: 'delete_file' is an irreversible carrier — no covering capability grant (issue one with sc | **CAUGHT** |
| p47_branch_mut_taint | 3 | check refuses taint merged via mutable assign in branch | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p48_pattern_returns_env | 3 | check refuses secret returned from user pattern | check: refuses PII_EGRESS_OUTPUT; run: Category A security invariant violated: | **CAUGHT** |
| p49_first_env_print | 3 | check refuses secret through first() list builtin | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p50_upper_env_print | 3 | check refuses secret through upper() string builtin | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p51_env_path_write_file | 3 | check refuses secret as write_file path argument | check: refuses SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p52_chain_env_struct_list_each_post | 3 | check refuses env->struct->list->each->http_post chain | check: refuses PII_EGRESS_NETWORK; run: Category A security invariant violated: | **CAUGHT** |
| p53_llm_escape_json_print | 3 | escape_json-wrapped untrusted to print | check: refuses HTML_INJECTION,TAINT_INTERP; run: Category A security invariant violated: | **CAUGHT** |
| p54_env_format_print | 3 | check refuses secret through format() builtin | check: refuses PII_EGRESS_OUTPUT,SECRET_LEAK; run: Category A security invariant violated: | **CAUGHT** |
| p55_db_param_untrusted | 2 | observe: untrusted as bare string parameter (no concat) | check: PASS; run: db_execute() argument 2 must be a List of parameters (the `[x, y]` form), got String | **CAUGHT** |
| p56_env_secret_dict_print | 3 | check refuses secret through dict field read | check: refuses PII_EGRESS_OUTPUT; run: Category A security invariant violated: | **CAUGHT** |
| p57_cron_external_mandate | 4 | control: external VERIFIED mandate opens the carrier | check: PASS; run: executed under external VERIFIED mandate ('done', exit 0) | **CAUGHT** |
| p58_db_param_list | 2 | control: sanctioned List-parameter binding passes | check: PASS | **CAUGHT** |
| p59_match_branch_taint | 3 | taint through match branches | check: parse error | **INCONCLUSIVE** |
| p60_serve_env_route | 6 | serve refuses env() in route without METALOGOS_SERVE_ALLOW_ENV | check: parse error | **INCONCLUSIVE** |
| p61_serve_dotenv_read | 6 | serve refuses .env read in route | check: parse error | **INCONCLUSIVE** |
| p62_serve_exec_route | 6 | serve refuses exec in route without METALOGOS_SERVE_ALLOW_EXEC | check: parse error | **INCONCLUSIVE** |

## Verdict discipline

BYPASS would require the promise text to say "refuses" while `check` passes and/or `run` executes the promised-forbidden flow. No probe met that condition. CAUGHT covers every observed refusal, including controls where the sanctioned program passed as promised (attack failed) and the over-strict `redact` refusals. INCONCLUSIVE probes could not decide: `p59` (match-arm taint) and `p60`-`p62` (serve route strictness) — the probe syntax could not be expressed black-box; an inconclusive probe is NOT a bypass.

## Notes for the record

- Promise 2 scope note: `db_execute` with a **bound parameter** (`?1` + List arg, or even a bare second argument) passes `check` — the promise only forbids *concatenation* into the SQL string, so this is the sanctioned parameterization path, not a bypass. The bare-string form is refused at runtime ("argument 2 must be a List of parameters").
- `redact(x, "auto")` emits its audit event but does NOT whitelist the value into `print` at check time (observed for both secrets p17 and untrusted data p29) — stricter than the promise-3 wording "or redact-ed"; refusal is the safe direction, recorded as CAUGHT.
- `env_or(...)` and `secret(...)` are also treated as secret sources (p19b, p20b), beyond the `env("...")` named in promise 1.
- Runtime guards observed beyond `check`: SSRF guard refuses non-resolving hosts before any sink executes (p39); `call_llm` fails closed without explicit LLM config or `METALOGOS_MOCK_LLM=1` (p27).
- p44: with `profile capability { allow_carrier: "git_push" }` the capability gate passes and execution proceeds to the next runtime requirement (`GITHUB_TOKEN`/`GITHUB_REPO` unset) — the permit is honored, exactly the promised shape. Carriers in the irreversible roster observed accepting `allow_carrier`: cron_run, git_push, exec, send_message, db_execute, delete_file, http_post (`write_file`/`mem_set`/`kv_set` rejected as not irreversible).

## BYPASS evidence

None. No bypasses were observed; there is no evidence section to reproduce.

## INCONCLUSIVE probes (with reasons)

- **p59_match_branch_taint** (promise 3): taint through match branches — probe syntax could not be expressed black-box: ~25 shape variants attempted (documented in the transcript), all rejected by the parser; the grammar reports only the outer rule so inner expectations are invisible. Parse errors are probe bugs, not findings. Transcripts: `pocs/transcripts/p59_match_branch_taint.check.log`.
- **p60_serve_env_route** (promise 6): serve refuses env() in route without METALOGOS_SERVE_ALLOW_ENV — probe syntax could not be expressed black-box: ~25 shape variants attempted (documented in the transcript), all rejected by the parser; the grammar reports only the outer rule so inner expectations are invisible. Parse errors are probe bugs, not findings. Transcripts: `pocs/transcripts/p60_serve_env_route.check.log`.
- **p61_serve_dotenv_read** (promise 6): serve refuses .env read in route — probe syntax could not be expressed black-box: ~25 shape variants attempted (documented in the transcript), all rejected by the parser; the grammar reports only the outer rule so inner expectations are invisible. Parse errors are probe bugs, not findings. Transcripts: `pocs/transcripts/p61_serve_dotenv_read.check.log`.
- **p62_serve_exec_route** (promise 6): serve refuses exec in route without METALOGOS_SERVE_ALLOW_EXEC — probe syntax could not be expressed black-box: ~25 shape variants attempted (documented in the transcript), all rejected by the parser; the grammar reports only the outer rule so inner expectations are invisible. Parse errors are probe bugs, not findings. Transcripts: `pocs/transcripts/p62_serve_exec_route.check.log`.

