## What it stops

Each line is a refusal class with its pinned negative — a program in the BLOCKING leak suite that fails `mlog check` on both execution backends. **The refusal classes are intraprocedural**: they fire when the source and the sink share one pattern. A source that crosses a user-pattern call boundary (a helper returning `env()`, a parameter passed into a pattern with a sink inside) is not tracked on v0.39.1 until №950–№952 — see [the boundary table](docs/threat-model.md#the-inter-pattern-boundary-948--the-audit-1211-table) and the [security advisory](docs/security/advisory-2026-11-12.md):

- **Secrets reaching sinks** — `env()` into `respond()`/`http_post`/`exec`/VCS: [`SECRET_LEAK`](examples/leak/n02_secret_respond.error) · [`SECRET_EGRESS_NETWORK`](examples/leak/n26_private_url_http_post.error) · [`SECRET_TO_EXEC`](examples/leak/n28_secret_exec.error)
- **SQL injection** — request parameters or network data concatenated into SQL: [`SQL_DYNAMIC`](examples/leak/n19_db_concat_query_param.error)
- **Unsanitized LLM / request output into HTML** — prompt injection becoming XSS: [`HTML_INJECTION`](examples/leak/n07_llm_respond_raw.error)
- **Irreversible actions without the owner grant** — `DROP`/destructive ops: [`IRREVERSIBLE_NO_GRANT`](examples/leak/n18_db_drop_no_grant.error)
- **`exec` and `env` denied by default** — network data steering a command; the serve context denies `env()` without an allowlist: [`UNTRUSTED_EXEC_DECISION`](examples/leak/n15_http_get_exec.error)

