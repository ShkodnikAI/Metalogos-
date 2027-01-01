# METALOGOS — Language Reference

> **Version:** 0.43.1
> **Synced with code:** 2027-01-01 (naryad №1185) · 592 builtins · 237 ADR files
> **Single source of truth** for developers writing in Metalogos.
> Contains the full list of built-in functions with signatures, types, descriptions, and examples,
> as well as a reference for syntax, data types, and the CLI.

---

## Contents

1. [CLI](#1-cli-commands)
2. [Data Types](#2-data-types)
3. [Syntax](#3-syntax)
4. [Built-in Functions (Builtins)](#4-built-in-functions-builtins)
   - [Strings](#41-string-functions)
   - [Numbers and Math](#42-numbers-and-math)
   - [Collections (List)](#43-collections-list)
   - [Type Conversion](#44-type-conversion)
   - [LLM and AI](#45-llm-and-ai)
   - [HTTP](#46-http)
   - [JSON](#47-json)
   - [File I/O](#48-file-io)
   - [Memory (KV Store)](#49-memory-kv-store)
   - [Session Memory](#410-session-memory)
   - [Encryption and Security](#411-encryption-and-security)
   - [Authentication](#412-authentication)
   - [HTTP Server (mlogserver)](#413-http-server-mlogserver)
   - [Templates](#414-templates)
   - [Databases](#415-databases)
   - [Bots (Telegram/Discord)](#416-bots-telegramdiscord)
   - [Miscellaneous](#417-miscellaneous)
   - [PDF (pdf-inspector)](#418-pdf-naryad-48-pdf-inspector)
   - [SVG Graphics and Diagrams](#419-svg-graphics-and-diagrams-naryads-77-92-adr-0102)
   - [Email, Calendar, Contacts](#420-email-calendar-contacts-naryads-mlg-456)
   - [Reflex — Local Neural Models](#421-reflex--local-neural-models-naryads-177185-adr-011201140117)
5. [Top-Level Declarations](#5-top-level-declarations)
6. [Stdlib (Standard Library)](#6-stdlib-standard-library)
7. [Changelog](#7-changelog-brief)

---

## 1. CLI Commands

The `mlog` binary supports the following commands:

| Command | Description |
|---------|----------|
| `mlog run <file.mlog>` | Run the program (or `.mbc` bytecode) |
| `mlog repl` | Interactive session (REPL) with command history |
| `mlog check <file.mlog>` | Semantic analysis without execution |
| `mlog serve <file.mlog>` | Start an HTTP server from a `mlogserver`/`server` block |
| `mlog compile <file.mlog>` | Compile `.mlog` to `.mbc` bytecode |
| `mlog eval <file.mlog>` | Run `eval` blocks (testing learnable patterns) |
| `mlog resume <file.mlog> --flow=<name> --from=<checkpoint>` | Resume a flow from a checkpoint |
| `mlog audit <file.mlog>` | Static security audit without execution |
| `mlog audit evidence build --out <path> [--json]` | №1169 (issue #2481, волна W-H, ADR-0247 §2.4): build the deterministic, digest-pinned audit-evidence package over the live tree — the five parts in the fixed canonical order (the snapshot anchor from `git rev-parse HEAD` + the machine facts quoted VERBATIM from their own SSOTs — `docs/metrics.md` and the property-set floor — + the evidence index (the paths, never inlined files) + the repro commands + the SHA-256 digest pin). The optional companion ed25519 bundle rides `METALOGOS_ATTEST_KEY` — unset key = the honest unsigned marking (`signature: unsigned`), malformed = the loud refusal (№1134); the bundle rides `<out>.audit-evidence-bundle.json` with the package digest pin as the signed subject (the attest kernel's own API consumed — JCS + ed25519). Exit 0 = built, 1 = fault (the loud reason — the unresolvable anchor refuses BEFORE the assembly), 2 = usage. ONE assembly routine with the verify surface — byte-identical rebuilds, no wall-clock in the artifact body (ADR-0247 §2.2) |
| `mlog audit evidence verify <package> [--json]` | №1169: the CONSUMER recheck of a built audit-evidence package — recomputes the digest pin over the quoted parts (the machine facts + the index + the repro commands) and checks the snapshot anchor for the resolvable form (ADR-0247 §2.3: the pin is checked, not assumed). A cut/emptied section or a flipped byte is the loud refusal, never a silent pass. Exit 0 = the pin holds, 1 = tampered/malformed (the loud reason), 2 = usage |
| `mlog sema policy <file> [--json]` | №1175 (issue #2496, волна W-I, ADR-0248 §2.4): evaluate a refusal-policy FILE through the SAME Portable Refusal Algebra kernel (`src/refusal_algebra.rs`, №854 — called, never re-implemented; the native twin of the wasm facade contour №855). The file must be a v1 document per `docs/spec/refusal-policy.md` (the closed five-key request objects, the frozen 14-word reasons, the closed op/expect vocabularies); the v1 validation refuses LOUDLY BEFORE the evaluation — the verdict class `error` + the violated norm's SPEC SECTION (the fail-closed table §2.5), exit 1; the aggregate = deny if ANY request denies, the code = the ALGEBRA's join across the denying codes (never a local ranking); the canonical JCS-form report `{"aggregate":{code,verdict},"format":"refusal-policy-v1","rows":[...]}` rides stdout (the cross-consumer byte-identity oracle of №1176/№1178). Exit 0 = every row ok, 1 = refusal (malformed / expect mismatch), 2 = usage |
| `mlog revoke <target>` | №1182 (issue #2518, волна W-J, ADR-0249 §2.2): the HOST revocation ritual of the VERIFIED human-oversight mandate class — the lifecycle companion of `mlog approve` (№957; the machine never approves and never un-approves — ADR-0211 §2.2/§3). Marks every verified mandate over the target's digest `revoked` in the persisted host-owned store (`METALOGOS_MANDATE_STORE` or `~/.metalogos/mandates.json`, on the №455 deny vocabulary — no `.mlog` surface reaches it; the library seam `mandate_revoke_verified`): ATOMIC (tmp+rename, 0600 — ONE write discipline shared with the issuance), PERMANENT (a revoked mandate never revives, even inside its original window — the gate refuses AT CALL TIME through the existing verify() branch, the gate semantics unchanged), IDEMPOTENT (a repeat over an already-revoked target is the quiet ok — exit 0, no second write, the store bytes stay untouched). The loud fail-closed refusals: an UNKNOWN target (`nothing to revoke` — a silent success would paper over a misspelled target and leave a live mandate behind) and a CORRUPT/UNREADABLE store refuse with exit 1 — never a silent pass. A revocation MARKS, it never deletes (the append-only №957 §6 п.2 discipline — the history stays auditable); the in-language `approval_revoke` keeps its in-memory scope — the classes do not cross; the refusal remedy carries BOTH lifecycle commands (the remedy pair, the spec typed-approval.md v0.2 form, ADR-0249 §2.4). Exit 0 = marked (or the idempotent ok), 1 = the loud refusal |
| `mlog test <file.mlog> [--filter=substring]` | Run `test` blocks (unit tests) |
| `mlog skill add <source>` | №1067: install a skill pack (a directory with SKILL.md at its root, a direct file path, or a repo URL — host `git clone --depth 1`, the HEAD commit recorded) as PENDING; the provenance and the sha256 ride the registry |
| `mlog skill find <query>` / `mlog skill list` | №1067: case-insensitive substring search over name+description (empty = all) / list — the records carry status, channel, sha256 |
| `mlog skill approve <name> --actor <who>` | №1067: the explicit operator decision pending → approved, logged in the registry journal; never automatic |
| `mlog skill rm <name>` | №1067: remove the pack and the record (the journal entry stays) |
| `mlog mcp-serve <file.mlog> --allowlist t1.m1,t2` | Expose `tool` constructs as MCP tools (transports: stdio default \| http \| sse — see below) |
| `mlog ledger verify <file.jsonl> [--expect-head H] [--expect-key K]` | External verification of an exported Action Ledger chain (no runtime; Naryad #393, ADR-0167) |
| `mlog ledger archive <in.jsonl> <out.jsonl> --at <seq>` | Archive the chain at a snapshot anchor (verified before written) |
| `mlog ledger incident-report <chain.jsonl> --out <path> [--anchor-head H] [--anchor-key K] [--json]` | №1164 (issue #2470, волна W-G, ADR-0246 §2.4): assemble the ONE-contour incident report (the verbatim chain + the trace rows + the anchor material + the SHA-256 digest pin) over an EXPORTED chain — the OFFLINE producer, no runtime (the №415 precedent); the structural verification (the №415 verdict) runs FIRST, then the assembly. Exit 0 = built, 1 = fault (the loud reason), 2 = usage; `--json` — the machine verdict {ok, records, traces, head_hash, key_id, report_digest}. The builtin twin `ledger_incident_report(path, opts?)` assembles over the LIVE contour (FILE EGRESS, classified Sink, audited; the opts dictionary is CLOSED: anchor_head/anchor_key — an unknown field refuses, №1060/№284). Both share ONE assembly routine — byte-identical rebuilds, no wall-clock in the artifact body (ADR-0246 §2.2) |
| `mlog ledger incident-verify <report> [--json]` | №1164 (the red-team-2026-12-30-n1164 F2 closure): the CONSUMER re-verification of a built incident report — recomputes the digest pin over the quoted parts AND structurally re-verifies the quoted chain (ADR-0246 §2.3: the pin is checked, not assumed). Exit 0 = the pin holds, 1 = tampered/malformed (the loud reason), 2 = usage |
| `mlog attest verify <file.mlog> [--model=Name] [--allow-stale] [--json]` | Verify a reflex model's attestation certificate against the CURRENT declarations — pure parse + SQLite read, the program is NOT executed (Naryad #825, ADR-0200). Exit 0 = provenance-consistent, 1 = refusal (the loud reason). |
| `mlog attest bundle build <package.txt> --out <bundle.json> [--declaration-out <path>]` | №1143 (issue #2407, волна W-C): build the SIGNED attest bundle over a compiled v1 evidence package — the RFC 8785 canonical JSON (the integer subset), the ed25519 signature (the 32-byte seed from `METALOGOS_ATTEST_KEY` — no key is a loud refusal, no fallback), the RFC 3161 timestamp (the TSA from `METALOGOS_ATTEST_TSA_URL`; unset = the honest unsigned marking) and the deterministic declaration.md written beside the bundle. The provenance trailer companion `<out>.provenance.txt` is written beside them (№1148 — the code channel of the three-channels spec: AI-Generated-By, AI-Policy = the package digest, AI-Attestation = the bundle digest; the bundle and the declaration bytes are untouched). Exit 0 = built. The double-run byte-identity is pinned by the `attest-determinism (blocking)` CI job (№1144) |
| `mlog attest bundle verify <bundle.json> [--key <64-hex>] [--declaration <path>] [--at <epoch>]` | №1143: verify a bundle the way a third party does — the bundle digest (the canonical rebuild), the ed25519 signature (the given third-party key, else the embedded), the package integrity (the re-hash + the row-digest re-derivation) and the freshness (the live rows' windows against the verification moment; zero coverage = the loud refusal). Exit 0 = valid, 1 = the loud reason |
| `mlog curriculum build <file.mlog> [--pattern=Name] [--held-out=file.tsv] [--db=file.db] [--json]` | №989 (ADR-0200 W4): build the curriculum for a declared learnable pattern — propose the teacher-generated units from the persisted teaching store (`distill_samples`), refute them against the held-out set the teacher did NOT generate and the store's own consistency, quarantine the refuted rows (the three columns `reviewed`/`reason`/`quarantined` — no new table). The build is a distill move: a Frozen pattern refuses (№990). Exit 0 = built, 1 = refusal; the last output line is the machine-readable gate verdict (`--json`: the verdict ONLY). |
| `mlog distill freeze --pattern <P> --db <FILE> [--reason "..."] [--json]` | №990 (ADR-0200 W5, decision 6): the explicit operator freeze of the pattern's distill lane — ledger `distill.freeze` (source operator), serving continues, distill moves refuse. An operator freeze NEVER auto-releases: only the explicit external unfreeze lifts it (the bounded auto-exit covers the automation freezes, not this one). |
| `mlog distill unfreeze --pattern <P> --db <FILE> [--reason "..."] [--json]` | №990 (decision 6): the explicit external command — the ONLY exit for a pattern re-frozen within the cooldown window (the re-freeze lock clears); ledger `distill.unfreeze`. |
| `mlog distill status --pattern <P> --db <FILE> [--json]` | №990 (W5): read-only status — the phase, the violation ring, the recovery checks, the auto-unfreeze eligibility. NO transition happens on reads (the bounded auto-exit fires on distill-move attempts, not on reads). |
| `mlog distill enable-differential --pattern <P> --db <FILE> [--research-dir <D>] [--json]` | №994 (ADR-0200 W6): enable the measured-calibration mode — the gate refuses the effective level `unfiltered` (`[ATTESTATION_ENABLEMENT_UNFILTERED]`, decision 5) and the honest non-permissive teacher (`[ATTESTATION_ENABLEMENT_TEACHER_POLICY]`, decision 3 — W7); a filtered pattern's `eval.calibration` flips from the literal `"uncalibrated"` to the measured E3 value through the №530-atomic transaction. The inputs are ONLY the recorded E3/E4 artifacts (default dir `docs/research`); a missing number is null-with-reason, never silent. Zero writes on refusal. |
| `mlog [command] --trace-distill` | №990 (W5): the global flag (before or after the subcommand) — every lifecycle transition, violation, recovery evaluation and bounded auto-unfreeze emits the `[TRACE]` line, the same bytes to stderr and the audit journal; the env twin `METALOGOS_TRACE_DISTILL=1` (one SSOT). |

#### MCP server (`mlog mcp-serve`) — transports, auth, tool-policy (Naryad #394, ADR-0168)

№1067: the host skill-registry tools `skill_find` and `skill_install` ride
`tools/list` and `tools/call` alongside the program-declared tools (the same
entry and envelope shapes); installs land PENDING (the channel `mcp`), the
refusals carry the named `[SKILL_*]` codes in the `isError` envelope, and the
auth is the transport's own Bearer `check_auth` — no separate surface.

| Aspect | Contract |
|---|---|
| Transports | `--transport stdio` (default — newline-framed JSON-RPC 2.0 over stdin/stdout, identical to №297), `--transport http` (JSON-RPC over `POST /mcp`), `--transport sse` (MCP HTTP+SSE: `GET /sse` emits the `endpoint` event, the client POSTs JSON-RPC to that path, responses arrive as `message` events on the session stream). http/sse require the `server` feature (default-on). |
| Bind | `--bind <addr:port>` (http/sse only; default `127.0.0.1:8770`). |
| Auth | `--auth-token <token>` or `METALOGOS_MCP_AUTH_TOKEN` → every request (POST and SSE) requires `Authorization: Bearer <token>`, mismatch = 401. Without a token a loopback bind is the accepted alternative; a non-loopback bind without a token is a LOUD WARNING, never silent (the №263 posture). |
| Fail-closed | `--allowlist` is required on every transport — an empty allowlist refuses to start; unknown tools are JSON-RPC `-32602` refusals. The allowlist alone decides what is published. |
| Tool-policy | Compiled from the profile — each `tools/list` entry carries `_meta["metalogos.dev/policy"]` with `sink_calls` (№316 Role::Sink calls + `audit::sink_kind` classes), `clearance_args` (params flowing into sink arguments), `irreversible`, `source_calls` — no manual YAML. The policy annotates; it never widens. |
| Security parity | The same `McpServer::handle_request` core serves every transport: allowlist/exec/env gates, label clearance and taint rules are transport-independent (pinned by `tests/naryad_394_mcp_server.rs`). |
| Execution | Tool methods execute on the VM (№795, ADR-0197) — the SAME compile-path as serve: the strict VM compile at startup (a non-compilable file refuses the gateway), the runtime label gates (`[SINK_CLEARANCE_RUNTIME]`) fire in tool bodies (the pre-№795 TW path had no runtime twin and answered green on a private-into-sink leak); the JSON args bind positionally per the declaration order. Pinned by `tests/naryad_795_mcp_vm.rs`. |
| Action Ledger | Every `tools/call` lands one signed record (№794, ADR-0167): `mcp.call` (allowed — the local ok, the body error, the upstream proxy ok/error) or `mcp.call.denied` (the gateway refusals), the tool in the scope, the reason in the detail — the detail rides `args_hash` by construction, the arguments never appear in the open form; the floating session label extends the record with G2 (#1481). Pinned by `tests/naryad_794_mcp_ledger.rs` (the 5-call session, the CLI verify green/red). |
| Upstream sessions | `METALOGOS_MCP_UPSTREAMS` (№793, the gateway G1): one LONG-LIVED process per declared upstream for the gateway's lifetime; `tools/list` aggregates the upstream tools under the `name.` prefix, `tools/call name.tool` proxies to the session; a dead upstream reconnects LOUDLY on the next use (never silent); a failed call is not auto-retried (the side-effect decision stays with the caller). Protocol: the client and the server speak the current revision `2025-11-25`, the legacy revisions fallback, a mismatch is a loud refusal naming both versions. Pinned by `tests/naryad_793_mcp_upstreams.rs` + `tests/naryad_793_session_client.rs`. |

### Environment variables

| Variable | Description |
|------------|----------|
| `METALOGOS_MOCK_LLM` | `1`/`true` (explicit) — mocked LLM responses (deterministic); unset/`0` — the LOCAL provider answers with the visible deterministic `[mock-llm:<hex>]` marker (the local-first default, ADR-0208 §2.2/№879 — never an echo, never a silent stand-in); with an EXTERNAL declaration (`METALOGOS_LLM_PROVIDER`/`METALOGOS_API_KEY`/`METALOGOS_OPENAI_BASE_URL`) the real path runs and fails LOUD without keys (№454/№478, preserved on the declared lane) |
| `METALOGOS_ATTEST_STRICT` | `1`/`true` — the W1 attestation policy flips strict (ADR-0200 decision 4): a missing certificate (the pre-W1 weights) and an `unsigned` certificate REFUSE at load/verify instead of the loud warnings. The lenient default is the transitional window (decision 4, variant б) — see the CHANGELOG Migration note; `METALOGOS_ATTEST_ALLOW_STALE` does not bypass a strict refusal of a missing/unsigned certificate |
| `METALOGOS_ATTEST_ALLOW_STALE` | `1`/`true` — the serve-path stale bypass (ADR-0200 W1): the `[ATTESTATION_STALE]` verdict downgrades to an informational load — LOUD: a ledger record is written EVERY time the bypass is used |
| `METALOGOS_ATTEST_KEY` | the 64-hex-char 32-byte ed25519 seed — the `mlog attest bundle build` signing key (№1143, issue #2407): no key is a loud refusal, no fallback, no generated-on-the-fly key (the №1137 env form); the keys never live in the repository. Also the `mlog audit evidence build` companion-bundle signing key (№1169, ADR-0247 §2.4) — HERE the unset key is the HONEST unsigned marking (`signature: unsigned`, no bundle file), a malformed key refuses loudly (the №1134 posture). Also the `Content-Signature` label key of the respond egress (№1148): unset = the honest dev state without the keyed header; malformed = the gated respond path refuses |
| `METALOGOS_ATTEST_TSA_URL` | the RFC 3161 timestamp-authority endpoint for `mlog attest bundle build` (№1143): unset = the bundle ships with the honest unsigned marking on stderr; set = the blocking request over the rustls TLS, the token rides the bundle verbatim (its certificate-chain validation is the auditor's offline act) |
| `METALOGOS_DISTILL_FREEZE_THRESHOLD` | №990 (W5): the hysteresis threshold — the violations inside the window that auto-freeze the pattern's distill lane (default 2; values below 1 fall back to the default) |
| `METALOGOS_DISTILL_FREEZE_WINDOW_SECS` | №990 (W5): the hysteresis window in seconds (default 3600) |
| `METALOGOS_DISTILL_AUTO_UNFREEZE_COOLDOWN_SECS` | №990 (W5): the cooldown after a bounded auto-exit — a freeze inside it sets the re-freeze lock until the explicit `mlog distill unfreeze` (default 86400 = the 24h bound) |
| `METALOGOS_TRACE_DISTILL` | №990 (W5): `1` — the `--trace-distill` env twin (the CLI flag sets it at startup; one SSOT): the `[TRACE]` lifecycle lines, the same bytes to stderr and the audit journal |
| `METALOGOS_MOCK_LLM_FAULT` | deterministic fault injection for the `call_llm` mock path (Naryad #385, ADR-0169 §3.4): `timeout` → the call fails with the stamped `LLM_TIMEOUT` error; `unavailable` → fails with `LLM_PROVIDER_UNAVAILABLE`; any other value fails CLOSED with a loud error naming the variable (never a silent green mock answer). Unset (default) = no fault. Test seam for try-code contracts and office branching scenarios — golden examples declare it via an `examples/X.env` sidecar |
| `METALOGOS_LLM_PROVIDER` | LLM provider for the legacy (no-`llm config`) path: `anthropic` \| `openai` \| `ollama` \| `colibri` \| `llamacpp` \| `candle` \| `replay` (default `anthropic`; the local pairs of the offline execution contract — №1153/ADR-0244 §2.1 — answer WITHOUT the external network). The OpenAI-compatible branch covers GLM via `METALOGOS_OPENAI_BASE_URL=https://api.z.ai/api/paas/v4` (N12) |
| `METALOGOS_COLIBRI_BASE_URL` | base URL for the `colibri` provider (№1132, wave COL-1): the external Colibri runtime (JustVugg/colibri — [github.com/JustVugg/colibri](https://github.com/JustVugg/colibri)), OpenAI-compatible at `http://127.0.0.1:8000/v1` by default (ADR-0241); `/chat/completions` appended; no API key required. Without the engine on the machine the call LOUDLY refuses (`LLM_PROVIDER_UNAVAILABLE`) — never a silent fallback. The dispatch target is a registered backend row (`glm-5.2`/`glm-5.3-flash`, №1131); golden specs and the retry ladder are untouched |
| `METALOGOS_LLAMACPP_BASE_URL` | base URL for the `llamacpp` provider (№1153, волна W-E — E2, ADR-0244 §2.1): the local llama.cpp engine, OpenAI-compatible at `http://127.0.0.1:8080/v1` by default; `/chat/completions` appended; no API key required (an operator-supplied key rides Bearer). Without the engine the call LOUDLY refuses — never a silent fallback. The loopback default keeps the lane serving under the offline declaration (№1155) |
| `METALOGOS_OFFLINE` | `1` — the offline execution declaration (№1152/№1155, ADR-0244 §2.2): every rung whose RESOLVED endpoint is non-loopback refuses BEFORE any connect with the named `network_required` reason (`LLM_PROVIDER_UNAVAILABLE`); loopback engine lanes keep serving (offline = external-network-less, not engine-less); fail-closed, no silent degradation |
| `METALOGOS_NET` | `0` — the operational twin of `METALOGOS_OFFLINE=1` (the CI/namespace name of the same posture, №1155): the same fail-closed gate; any other value is NOT a declaration |
| `METALOGOS_REPLAY_FILE` | the replay session file (№1153, ADR-0244 §2.1 — the replay pair): the JSONL store of recorded exchanges (canonical field order, no timestamps); unset = the replay lane refuses loudly naming the variable; a session MISS refuses — the lane never falls through to a network lane |
| `METALOGOS_REPLAY_MODE` | the replay lane posture (№1153): `record` — the explicit opt-in; the exchange reaches the configured upstream ONCE and lands in the session (the replay lane cannot record from itself — the refusal names the honest upstreams); `replay` (default) — the session only, the bytes return verbatim; anything else refuses — the posture never guesses |
| `METALOGOS_CANDLE_GGUF` | the quantized-llama GGUF path for the `candle` lane (№1153, ADR-0244 §2.1): the in-process weights, nothing vendored; the feature-off build refuses naming the rebuild (`--features candle`); the weights-path unset refuses naming the variable |
| `METALOGOS_CANDLE_TOKENIZER` | the HF fast tokenizer beside the candle lane's weights (№1153): the greedy decode reads it; unset = the loud refusal |
| `METALOGOS_CANDLE_MAX_TOKENS` | the greedy generation ceiling of the candle lane (№1153; default 128); invalid values refuse loudly |
| `METALOGOS_LLM_MODEL` | the default model name sent on every LLM call without an explicit model (e.g. `glm-5.3-flash` — the owner's primary per the platform decision). Falls back to the provider's built-in default when unset |
| `METALOGOS_LLM_MODEL_{ALIAS}` | named model profiles for the `call_llm(prompt, input, alias)` third argument (N12): `METALOGOS_LLM_MODEL_flash=glm-5.3-flash` makes `call_llm(p, i, "flash")` resolve to `glm-5.3-flash` on the wire; an alias without a matching env passes through as a direct model name |
| `METALOGOS_LLM_TRACE` | path to a JSONL file — every LLM call (`call_llm`, `call_claude`, `call_llm_schema`, learnables, conversation summaries, `human_respond`) appends one line with OpenTelemetry GenAI semconv fields (`gen_ai.provider.name`, `gen_ai.request.model`, `gen_ai.usage.input_tokens`/`output_tokens` when the provider reported them) plus `status`, `cache` (`exact`\|`semantic`\|`miss`), `backend` (`tw`\|`vm`), `provider_alias`, `latency_ms`; unset (default) = tracing off. Trace write errors never fail the call (one warning). No rotation — the operator rotates the file (ADR-0138) |
| `METALOGOS_TTS_API_KEY` | API key for speech synthesis (`tts_generate`/`tts_send`); falls back to `OPENAI_API_KEY` when unset |
| `METALOGOS_TTS_BASE_URL` | base URL override for speech synthesis (default `https://api.openai.com/v1`; `/audio/speech` appended) — mock servers / self-host proxies (Naryad #279) |
| `METALOGOS_STT_BASE_URL` | base URL override for transcription (`whisper_transcribe`; provider default, `/audio/transcriptions` appended) — mock servers / self-host proxies (Naryad #279) |
| `METALOGOS_FORCE_PIPE` | `1` — force piped-mode REPL (for tests) |
| `METALOGOS_MCP_AUTH_TOKEN` | bearer token for `mlog mcp-serve --transport http\|sse` when `--auth-token` is not given (Naryad #394, ADR-0168) |
| `METALOGOS_MCP_UPSTREAMS` | the gateway upstream declarations (№793, ADR-0196 G1): entries `name=argv0,arg1,...` separated by `;` (the №259 format convention; the name is `[a-z0-9_-]+` — the `name.tool` prefix must stay unambiguous); read ONCE at `McpServer::new` (the №263 discipline); every argv[0] passes `METALOGOS_MCP_ALLOWLIST` fail-closed; a spawn failure at startup is a loud degraded note, the reconnect rides the next use |
| `METALOGOS_LEDGER_KEY` | 64-hex signing seed for the Action Ledger (reproducible chains in tests/CI; unset = OS-random key per process; Naryad #393, ADR-0167) |
| `METALOGOS_MAX_INPUT_DEPTH` | the unified INPUT-DEPTH cap (№958, the audit 12.11 M-1): the parser pre-scan (bracket nesting + the operator chain) and the semantic AST walkers refuse the pathological shapes with the clean `[INPUT_TOO_DEEP]` error naming the position — a deep input can never abort the process. Default **2048** (the widest legal corpus line carries 1125 operators; the audit's probes — 50 000 chained `+`, 3 000 nested `if` — refuse with a wide margin); an unparseable/zero value falls back to the default (the knob must never brick a deployment) |

---

## 2. Data Types

| Type | Description | Literal example |
|-----|----------|-----------------|
| `String` | A string (UTF-8, Unicode-aware) | `"Hello world"` |
| `Float` | A floating-point number (all numbers) | `42.0`, `3.14`, `-1.0` |
| `Bool` | A boolean value | `true`, `false` |
| `List` | A list of values | `[1.0, 2.0, "three"]` |
| `Struct` | A named structure with fields | `{ name: "Alice", age: 25.0 }` |
| `Html` | an opaque type for safe HTML (auto-escaping) | — |
| `Query` | an opaque type for SQL queries (injection is impossible) | — |
| `Secret` | an opaque type for secrets (not printed, not serialized) | — |
| `Encrypted` | an opaque type for encrypted data | — |
| `Hash` | an opaque type for password hashes | — |
| `Session` | an opaque type for sessions | — |
| `Unit` | an empty value (analogous to `null`/`void`) | — |
| `Fluid` | a probabilistic type (a superposition of variants with confidence) | — |

> **Note:** Metalogos has no separate `Int` type — all numbers are `Float`.
> Integers are written as `42.0`. To convert a string to an integer, use `to_int()`.

### 2.1. Label annotations (ADR-0154)

Types on pattern parameters, entity-type fields, and entity declarations may carry
a three-component security label — `(conf, integrity, consent-scope)`:

```mlog
pattern Share(data: String<private>) -> String { return data }
pattern Mix(a: String<private, untrusted>) -> String { return a }
pattern Give(c: String<consented, trusted, consent(gdpr, analytics)>) -> String { return c }
entity k: String<private> = "demo-key-value"
```

- **conf** (required): `public < consented < private < poisoned` — `poisoned` is
  quarantine: it absorbs both join and meet and has no legal sinks.
- **integrity** (optional, default `trusted`): `untrusted < trusted` — data
  combination takes the weaker integrity, requirement combination the stronger.
- **consent** (optional, default empty): `consent(scope, ...)` — the scopes the
  value is covered by; join intersects, meet unions.
- **user** (optional, default empty — №1032, ZG-1): the program-declared
  confidentiality label names (`label exact_geo`, `label pii`, …) riding the
  value; join unions, meet intersects. Two words are RESERVED — always in
  scope, never declareable away: `internal` (№1059/ADR-0233 — the metric-read
  perimeter data; a public sink takes it only through an explicit №1032
  release row) and `sealed` (№1119, ADR-0240 §3 — the sealed holdout content:
  a file read from under the seal-set loads, but the word refuses EVERY gated
  sink/memory/training with NO release row and no output-annotation waiver —
  the seal is the evaluator's capability; the write INTO a sealed path refuses
  loudly `[RSI_HOLDOUT_SEALED]`).

The grammar checks the shape; semantic analysis validates the words and reports
unknown words, duplicates, and a missing conf component with the annotation's span.

### 2.2. Label inference through statements (№323, ADR-0154 Appendix A)

Labels propagate through pattern bodies statically — no annotations needed.
Sources follow the audit vocabulary: `env`/`secret` → `private`, `call_llm`/
`call_claude`/`reflex_generate` → `public, untrusted`, `form_data`/`json_body`/
`query_param`/`mcp_call` → `public, untrusted`, `render`/`escape_html` →
`public, trusted`; `redact(x, "secrets")` masks `private` → `public` (never
`poisoned`). Full contract table:

| Statement | Rule |
|---|---|
| `let` / assignment | label = RHS (assignment replaces; merges re-add conservatism) |
| `each x in xs` | `x` = label(iterable); the body cannot raise it; loop exit joins the entry and post-body labels of every other variable |
| `each i, x in xs` | same; the index `i` stays `public, trusted` (a position, not data) |
| `while` | bounded fixpoint of the body (≤ 8 passes); condition does not taint |
| `if/else if/else` | componentwise join over all branches; one-sided assignment = join(entry, branch) |
| `if ... then` | merge with an implicit empty else |
| `return` / expression statement | result label joins the pattern output |
| `match` | join over arms; the scrutinee's label joins every variable assigned in any arm (control dependence) |
| `break` / `continue` | no label effect |
| `memorize` / `forget` / `relate` | memory side effects; persistence gating is №325 |

Unannotated parameters, literals, and unresolved names start at
`public, trusted` (bottom) — the sink-gate (№325) reads the inferred labels.

### 2.3. Effect trail in signatures (№324, ADR-0154 §9)

A pattern (tool method, learnable pattern) may DECLARE what it does — an
effect trail after the return type:

```mlog
pattern Fetch(key: String) -> String ⟨io⟩ {
  return env(key)
}
pattern Log(msg: String) -> String ⟨io, audit⟩ {
  memorize msg with priority=0.5
  return msg
}
```

- `io` — the body touches the outside world: every №316 `Source` (ingress)
  or `Sink` (egress) builtin — network, files, env, clock, LLM calls,
  channels;
- `audit` — a persistent, auditable write: `Sink` builtins whose effect is
  not undoable-pure (state/db/file/memory writes, delivery) plus the
  `memorize`/`forget`/`relate` statements.

The closed word set is `{io, audit}`; `⟨⟩` declares the zero-effect
contract. The gate holds every declared trail against the FACTUAL body
effects: a call to an annotated pattern contributes its DECLARED contract
(interface semantics), a call to an unannotated pattern contributes its
inferred effects; the excess — what the body needs beyond the declaration —
is a compile error listing declared / required / excess. Patterns without
a trail are ungated: existing programs are unaffected. Recursion converges
without annotations (the effect domain is a 4-element lattice; unions are
monotone), so an explicit trail on a recursive pattern is welcome but not
required.

### 2.4. Sink clearance & the legacy profile (№325, ADR-0161)

Data entering a **sink** builtin (the list is the №316 classification:
`http_post`, `print`, `respond`, `write_file`, `db_execute`, `exec`,
`git_push`, `tts_send`, `memorize`, …) must clear it: the argument's
inferred label must be `public` (poisoned clears no sink at all). Special
classes: exec refuses untrusted and private data; voice egress requires a
consent scope (consent sources are Phase 2, №335 — until then voice is
unconsented by default); destructive SQL literals (`DROP`/`DELETE`/
`TRUNCATE`/`ALTER`) are gated without grants; untrusted data into public
outputs is the HTML-injection class; private data into files is the
secret-leak class.

```mlog
// Compile error (strict by default):
pattern Send(data: String) -> String {
  let _ = http_post("https://analytics.example", record)   // PII_EGRESS_NETWORK
  return "sent"
}
```

The migration bridge — a program-level compatibility profile:

```mlog
profile legacy { egress: permissive_with_audit }
```

Under `profile legacy` the clearance gate is ADVISORY: compilation and
execution stay green and every gate hit is recorded as an audit event
(`[SINK_CLEARANCE][audit-event]` on stderr, a Severity::Info finding in
`mlog audit`). `legacy` is a migration bridge, not a residence — the
burn-down is measured by the event count (ADR-0161 §3).

**The data ↔ action bridge (№391).** For the six ACTION sinks the
clearance gate enforces BOTH axes of the label lattice on the decision
argument (command / URL / SQL / addressee): confidentiality
`label.conf ⊑ public` AND integrity `label.integrity ≥ trusted`. The
thresholds are table-driven (`semantic::ACTION_BRIDGE` — the
systematization of the former point rules; the specialized classes
keep their names):

| action sink | decision argument | conf threshold | integrity threshold | integrity enforcement |
|---|---|---|---|---|
| `exec` | arg 0 — command | public | trusted | clearance (`UNTRUSTED_EXEC_DECISION`) |
| `exec_argv` | arg 0 — binary | public | trusted | clearance (`UNTRUSTED_EXEC_DECISION`) |
| `git_push` | arg 0 — remote URL/ref | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; №391 adds the integrity half) |
| `http_post` | arg 0 — URL | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; body args = egress classes) |
| `send_message` | arg 0 — chat/addressee | public | trusted | clearance (`UNTRUSTED_EGRESS_NETWORK`; body args = egress classes) |
| `db_execute` | arg 0 — SQL | public | trusted | confidentiality = clearance (`private-db`); integrity = `SQL_DYNAMIC` (non-literal SQL is refused before the bridge can see it) |

Every deny names the argument, its label and the failed threshold
(explainable refusal — consumed by №392 DenyEvent). Capability grants (№390) are
orthogonal: the capability grant authorizes the ACTION (scope/TTL/quota, runtime),
the bridge gates the DATA that feeds it (labels, compile time);
`db_execute_with_grant` is not a №325 sink.

**redact/declassify — the only downward move (№326, ADR-0154 §10).**
`redact(value, "<policy>")` takes a policy VALUE that determines the
target label:

| policy       | target conf | notes |
|--------------|-------------|-------|
| `hash_only`  | `private`   | one-way SHA-256 fingerprint, full 256-bit hex — keeps the source label (the unkeyed digest of a low-entropy secret is brute-forceable offline, №806/B1), restores integrity for decisions |
| `hash_keyed` | `public`    | one-way HMAC-SHA256 under `METALOGOS_REDACT_KEY` — the sanctioned public fingerprint (process-scoped comparability; loud refusal without the key, №806/B1; the key is STRICT — exactly 64 hex chars / 32 bytes, a malformed key is the loud `[REDACT_KEY_INVALID]` defect refusal, never a raw-byte HMAC, №1157 F4 / the №1134 form) |
| `all`        | `public`    | full masking (legacy ADR-0136) |
| `secrets`    | `public`    | secret-pattern masking (legacy) |
| `pii`        | `private`   | conservative — pattern strips can miss data |
| `pii_strip`  | `private`   | conservative (new) |
| `truncate`   | `private`   | keeps 3 chars, masks the rest (new) |

Every application is an unconditional audit event (`REDACT_APPLIED`,
`[REDACT][audit-event]`): what was processed, which policy, which target.
Unknown policy words are loud runtime errors; dynamic (non-literal)
policies pass the label through — no silent downward moves.
**The conservative policies do not declassify at RUNTIME either** (F2,
№1115, ADR-0156 §5.4 — one rule, two lanes): `print(redact(private,
"pii"))` refuses in BOTH lanes (`[SINK_CLEARANCE_RUNTIME]`, deny reason
`PII_EGRESS_OUTPUT`, label `private, trusted`) — the registry's
target-conf floor (`max(joined, Private)`) is applied by the VM lane and
by the TW runtime walk (the verbatim mirror arm) alike. The legal
«mask before sink» move is a declassifying policy: `all`, `secrets` or
`hash_keyed`.

### 2.5. Integrity axis & anti-injection (№327)

The integrity axis (`untrusted < trusted`) is about DECISIONS: data that
decides control flow must be trusted. Decision positions are `if`/`else
if` conditions, `while` conditions, and `match` scrutinees:

```mlog
// Compile error — the LLM answer must not decide the branch:
pattern Decide() -> String {
  let answer = call_llm("shutdown the service?")
  if answer == "yes" {
    let _ = exec("shutdown -h now")
    return "shutting down"
  }
  return "kept running"
}
```

The error names the untrusted source (a direct Source call behind the
deciding expression) and the decision point. Untrusted data as DATA is
legal: carrying it, transforming it, returning it — all fine. The
integrity join is componentwise: untrusted poisons derivatives
(`upper(trim(answer))` stays untrusted). The sanctioned paths to a
trusted decision: validate before deciding, or one-way-redact
(`hash_only` restores `trusted` — the data is destroyed; it keeps the
source confidentiality since №806/B1 — the decision on the digest stays
legal, the digest itself is not a public value). Sink-target
decisions keep their №325 classes (UNTRUSTED_EXEC_DECISION,
UNTRUSTED_EGRESS_NETWORK).

### 2.6. Runtime label parity (№328, ADR-0156)

The compiler lowers static label knowledge into the bytecode:
source-backed `let`/assignments carry `LabelJoin` (the VM seeds the
runtime label env from the same №316 mapping), and every sink call site
carries `SinkCheck` — the runtime twin of the №325 gate. A runtime
violation is a distinct `[SINK_CLEARANCE_RUNTIME]` error plus an audit
event line. Label instructions are explicitly outside the JIT-eligible
class (`bytecode::is_jit_eligible`): the dispatch gap is an explicit
error, never a silent skip (ADR-0156 §2).

### 2.7. Dogfood contour & ergonomics (№329)

The Wave-1 gate is validated on a real office contour
(`examples/l1_dogfood.mlog`): an LLM draft delivered to the owner chat
via `send_message` plus a metrics webhook via `http_post`. The gate
requires exactly two annotations on the contour: the trust-restoring
sanitizer (`escape_html`) on the untrusted LLM draft before egress
(network and output sinks refuse untrusted data — §2.4/§2.5), and the
keyed one-way `redact(x, "hash_keyed")` on the webhook secret (the only
downward move — §2.4; the unkeyed `hash_only` keeps the secret's label
since №806/B1). Everything else — labels on variables,
parameters, signatures — is inferred (§2.2). Measured ergonomics:
2 annotated lines out of 13 code lines ≈ 15%, well under the 50%
rebuild threshold of plan v2 §13.3 (pinned by
`tests/naryad_329_dogfood.rs`). The Go/No-Go decision on these numbers
is №330 (the owner's call) — the naryad delivers the measurement only.

### 2.8. Perception origins & the origin chain (№332, ADR-0164)

A perception handle's provenance is DECLARED, not guessed. The
`origin` declaration names the source of perception handles; the
origin-chain rule (§7.4: "a handle without origin is not constructed")
is enforced statically on every compile path:

```mlog
origin kitchen_cam { kind: camera, media: image, label: private }

pattern Capture(_tick: String) -> String {
  let frame = source kitchen_cam            // HandleSource
  return frame                              // handles may flow between patterns
}

pattern Save(frame: String) -> String {
  let _p = media_save(frame, "frames/today.jpg")
  return "saved"
}
```

Origin fields: `kind: camera | file | generation` (`file` requires the
`path` field — the sandboxed capture source; a camera CAPTURE is a loud
PARKED boundary at runtime while the static chain is unaffected;
`generation` is the kind of bind-constructed handles), `media: image |
audio | video_frame | video_segment`, `label: public | consented |
private` (poisoned is not constructible by declaration — quarantine
comes only from the taint machinery), and the optional `path`.

Handle constructions:

- `source <origin>` — produce a handle FROM a declared origin; legal
  only as a binding initializer or in `return` position;
- `from <origin> media_store_*(...)` — bind the provenance of a NEWLY
  constructed handle (the Lift); the bind joins the declared origin
  conf into the entry label (re-sealing at rest when a public entry
  becomes non-public);
- a bare `media_store_*(...)` is a COMPILE error (`ORIGIN_REQUIRED`):
  "a handle without origin is not constructed"; direct
  `media_source_capture`/`media_bind_origin` calls are refused loudly —
  they are lowered forms, not surface syntax.

Origin labels flow with the handles (through aliases too) into the
№325 sink clearance: the §5.3 kitchen-camera scenario — a private
camera whose frames reach `media_save` — is denied AT COMPILE TIME
(`SECRET_LEAK`) naming the sink, the container and the carried label
(see `examples/w1_kitchen_camera.mlog`). Public origins flow through
the gate unchanged. `media_meta(handle)` exposes the bound provenance:
`m.origin` (empty for unbound entries) alongside `kind`/`conf`/`refs`/
`sealed` — no bytes leave the store.

### 2.9. Credentials — the opaque-credential matrix (№401)

Metalogos issues agent-facing capabilities through credentials that share
ONE style: an opaque (non-printable, non-serializable) value — or a label
component that never materializes as data — with its own scope and a ledger
trail, so a capability never travels as a plain string. A NEW credential is
added ONLY by adding a row to this matrix (an ADR is required) — never as a
fourth ad-hoc style (audit 2026-09-19 P2-1).

| Credential | Purpose | Opaque value | Linear / metered | Ledger trail |
|---|---|---|---|---|
| Consent scope (`consent(scope, …)` label component, ADR-0154; sources №335) | media/voice egress gating — the consent scopes a value may flow under | carried on the LABEL lattice (a scope set on the value's label, never a runtime string); for a media handle the granted scope is mirrored ON THE STORE ENTRY (№397) so the `media_save` backstop honors what the static gate accepted | not linear — a scope is a property, not a consumable | `consent_ledger` records (№335; `src/consent.rs`) |
| LikenessToken (`likeness_challenge` / `likeness_verify`, №387, ADR-0149 D5/D6) | likeness/deepfake gate — the RUNTIME credential that unseals `media_save` for camera/likeness origins | yes — `Value::LikenessChallenge` / `Value::Likeness` (a String can never occupy a token position; serde emits a dead marker) | yes — one-time challenge consumed linearly by the ritual; branch/loop-bound tokens do not escape their fork (fail-closed) | consent-ledger grant trace recorded by `likeness_verify` + Action Ledger side effects |
| Capability grant (`grant_issue` / `grant_subgrant` / `grant_revoke` / `grant_use`, №390, ADR-0155) | authorizes irreversible operations (destructive SQL) inside a scope, TTL and quota | yes — `Value::Grant` (an opaque `GrantHandle`, non-printable, non-serializable; REFERENCE §4.15.1) | policy-dependent — `"once"` (linear), `"n"` (metered uses) or `"unlimited"`; subgrants are attenuation-only | Action Ledger v1 — signed Ed25519 chain (№393, ADR-0167); every granted use journals itself |

The credentials compose with the label lattice (§2.1) and the sink
clearance (§2.4): the static gates check the LABEL, the runtime gates check
the CREDENTIAL, and both leave the effect trail `⟨io, audit⟩` (§2.3). For
the threat view see [threat-model §Runtime Protections](docs/threat-model.md).

---

## 3. Syntax

### 3.1. Comments

```mlog
// single-line comment
```

### 3.2. Variables and bindings

```mlog
let x = 42.0
let name = "Metalogos"
let items = [1.0, 2.0, 3.0]
let result = if x > 10.0 then "big" else "small"   // let with an if-expression
```

**Mutable variables (`let mut`):** Since Naryad #14, variables are immutable by default. To reassign, use `let mut`. Since Naryad #264 the contract is enforced statically: `mlog check` reports assignment to a non-`mut` variable as an error, the compiler refuses to emit bytecode for it, and the VM fails loudly on assignment bytecode produced past the check (no backend assigns silently):

```mlog
// expect-error
let mut counter = 0.0
while counter < 10.0 {
  counter = counter + 1.0   // OK — counter is declared as mut
}
let x = 5.0
x = 10.0   // ERROR: "cannot assign to immutable variable: x"
```

**Type + label annotation (№1027):** a let binding may carry the SAME type+label annotation the entity declarations carry (№322): `let raw: String<public, untrusted> = exec_argv(...)` — the type name is optional-only-in-shape (the label words are the semantic payload; the entity-form parity keeps `let x: String = ...` legal). The annotation JOINS with the actual flow label — the stricter side wins — and may only STRENGTHEN: a declaration weaker than the actual label (`String<public, trusted>` on an exec return) is the loud `[LABEL_ANNOTATION]` compile error (annotations must not become a quiet way to shed untrusted; the sanctioned lowering stays the sanitizer path — `redact(…, "hash_only")` / `escape_html`, №326/№274). An unannotated let behaves exactly as before.

**Scope of `let`:** `let` creates or overwrites a variable in the **current** environment. Inside blocks (`if`, `each`, `while`, `match`), `let` behaves as an overwrite — it modifies the variable from the outer environment rather than creating a local shadow copy. This means `let x = 999.0` inside an `if` will change `x` for all subsequent code, including code after the block.

```mlog
let x = 1.0
if x == 1.0 {
    let x = 999.0   // overwrites the outer x
}
// here x == 999.0
```

If a local redefinition that does not affect the outer `x` is needed, use a different name or a pattern with `let tmp_x = ...`. Contract: `examples/p30_scope_let.mlog` + `.expected`. This behavior may change in future versions (a move to lexical scoping with block isolation is planned).

**Mutable variables (`let mut`, Naryad #14):** Variables are immutable by default. For assignment, use `let mut` (contract: `examples/p30_assign_mut.mlog` + `.expected`, `examples/p30_assign_immutable.mlog` + `.error`; enforced by `mlog check` and the compiler since Naryad #264):
```mlog
// expect-error
let mut counter = 0.0
counter = counter + 1.0   // OK
let x = 5.0
x = 10.0                  // ERROR: cannot assign to immutable variable: x
```

### 3.3. Operators

| Category | Operators |
|-----------|-----------|
| Arithmetic | `+`, `-`, `*`, `/` |
| Comparison | `==`, `!=`, `>`, `<`, `>=`, `<=` |
| Unary minus | `-expr` |
| Field access | `obj.field` |
| Index access | `list[0]` |
| Function call | `func(arg1, arg2)` |
| Qualified call | `module.func(arg)` |

### 3.4. Control constructs

**If-else (block form):**
```mlog
let x = 15.0
if x > 10.0 {
  print("big")
} else if x > 5.0 {
  print("medium")
} else {
  print("small")
}
```

**If-then-else (expression):**
```mlog
let score = 95.0
let label = if score >= 90.0 then "A" else "B"
```

**Each (loop over a collection):**
```mlog
let items = ["alpha", "beta", "gamma"]
each item in items {
  print(item)
}
```

**While (conditional loop):**
```mlog
let mut count = 0.0
while count < 10.0 {
  count = count + 1.0
}
```

**Match (pattern matching, Naryad #14):**
```mlog
// doc-test: skip
match command {
  "start" then { print("starting") }
  starts_with "stop" then { print("stopping") }
  contains "help" then { print("helping") }
  > 100.0 then { print("too big") }
  else { print("unknown") }
}
```
Four kinds of arms are supported: an exact match (`"val" then {}`), a prefix (`starts_with "pre" then {}`), a substring (`contains "sub" then {}`), and a comparison (`> expr then {}` with any of `>`, `<`, `>=`, `<=`, `==`, `!=`). Match returns the value of the last expression in the selected arm.

> **TW/VM parity (Naryad #369, ADR-0141 Stage 1.1):** `match` (as a
> statement) and `match` as an expression in a `let` binding
> (`let x = match y { ... }`) execute identically on both backends — the
> arm matching + comparison run the SAME shared predicate
> (`ast::MatchArm::matches_value` / `compare_values`), the scrutinee is
> evaluated exactly once, and the let value is the last non-Unit
> expression of the matched arm. The old Naryad #173b lossy parse (arms
> discarded, raw scrutinee bound) is fixed end-to-end.

**If-else block as an expression (Naryad #14):**
```mlog
let score = 95.0
let x = "osp"
let label = if score >= 90.0 { "A" } else { "B" }
let dept_color = if x == "osp" { "#FF0000" } else if x == "lz" { "#00FF00" } else { "#999999" }
```

**Try expression (error handling, Naryad #14; structured result — Naryad #374 / ADR-0142):**
```mlog
let r = try http_post("https://api.example.com", body, "application/json")
// r is ALWAYS a struct: { ok: Bool, value: Value, error: Unit | Struct }
// Success:      r.ok == true,   r.value = the call's value,  r.error = Unit
// Error:        r.ok == false,  r.value = Unit,
//               r.error.code = "RUNTIME_ERROR", r.error.message = the runtime error text
// №981: the error message of an external call carries the call's
// `public, untrusted` label (the try result inherits the call's
// label) — sanitize before a public sink:
if r.ok == false { respond("500", escape_html(r.error.message)) }
```

**Migration (Naryad #374 — breaking for old try code):**
```mlog
// doc-test: skip
// BEFORE (№91 semantics — error discarded as Unit):
let r = try risky_call(x)
if type_of(r) == "Unit" { ... }        // error probe
if r == Unit { ... }                   // broken by №374: r is now a Struct

// AFTER (№374 semantics — structured result):
let r = try risky_call(x)
if r.ok == false { ... }               // error probe (mlog has no unary `!`)
let v = r.value                        // the success value
let msg = r.error.message              // on the error path
```
Note: `!r.ok` from ADR-0142 is pseudocode — the mlog grammar has no unary
`not`, so the real form is `r.ok == false` (or `r.ok == true`). Nested `try`
binds to a `unary_expr` — parenthesize or use a `let` for compound inner
expressions (`try (1.0 / 0.0)`, not `try 1.0 / 0.0`).

**The static "checked before use" gate (Naryad #802 — the C6 R-b 2
decision, ADR-0198).** Reading `r.value` outside a proven `.ok` guard
refuses at `mlog check` with `[UNCHECKED_RESULT]` — the failed try's value
is Unit, so the unchecked read is the runtime refusal shifted left (on BOTH
backends: the same shared semantic pass gates `mlog check`, the run path
and the serve startups). The guards the checker PROVES: `if r.ok { ... }`
(the then-branch), the early-exit forms `if r.ok == false { return ... }`
(everything after the `if`), the short-circuit join `r.ok and <expr>`, and
`match r.ok { "true" then { ... } }`. Anything else refuses CONSERVATIVELY
— the sanctioned escape is the explicit suppression comment with a
non-empty reason (`// allow(unchecked_result): <reason>`, on the read's
line or the line above; a bare allow without the reason is not a
suppression). The same gate covers the `T|Unit` unions (the ADR-0198
`Option<T>`): a value whose type spelling carries a `Unit` arm
(`query_scalar`'s `Float|String|Unit`, a declared `-> T|Unit`) refuses
`[UNCHECKED_OPTION]` where `T` is required — the arithmetic/ordering
operands, the `each` iterable, a string-key index, a declared precise
parameter. `to_string` is the sanctioned total projection (never refused);
the Unit arm is handled by the `type_of(v) == "Unit"` guard.

**String projection of a `try` result (issue #602 — the 0.19 contract).**
The STRING projection of a TryResult — `to_string`, `print`, string
interpolation — renders ONLY the `value` field: on success the inner value
(`to_string(try trim("hello"))` is `"hello"`, as in 0.19), on failure `"()"`
(the `value` field is `Unit` on the error path). The 0.19 idiom works in
both branches again:

```mlog
// doc-test: skip
let x = try risky_call(x)
if to_string(x) == "()" { ... }   // failure probe — the 0.19 idiom
return "use:" + x                 // success: the real value, not a dump
```

The STRUCTURAL contract is untouched (№374/ADR-0142): branch on `r.ok` and
`r.error.code` (the stable codes table below), read the payload via
`r.value` and the message via `r.error.message` — the projection changes
the rendered string only, never the fields.

**Stable `try` error codes (Naryad #385, ADR-0169).** On the error path,
`r.error.code` is a STABLE diagnostic code (ADR-0131: the code is a
frozen contract, the message text may change) classified by the shared
classifier both backends call — the same error yields the same code on
the interpreter and the VM. Classification reads the origin stamp the
failing subsystem put on the error where it was born; an error with no
stamp is honestly `RUNTIME_ERROR`:

| Code | Fires when | Typical branching |
|---|---|---|
| `RUNTIME_ERROR` | fallback — the error's origin carries no stamp (API-arity refusals, HTTP status answers, anything unclassified) | log / escalate |
| `LLM_TIMEOUT` | deadline or provider timeout in the `call_llm` contour | retry with backoff, then fallback |
| `LLM_PROVIDER_UNAVAILABLE` | connect failure or SmartRouter circuit open | switch provider / degrade gracefully |
| `SQL_ERROR` | a `rusqlite` failure raised by a `db_*` builtin (bad SQL, missing table) | fix-the-query path, do not blind-retry |
| `SANDBOX_VIOLATION` | io/exec sandbox refusal (absolute path, traversal, symlink escape) | hard-fail — a program defect, retrying is meaningless |
| `SINK_CLEARANCE_RUNTIME` | the VM runtime twin of the static sink gate refused a call argument | hard-fail / route to an `on_deny` handler |
| `IRREVERSIBLE_NO_GRANT_RUNTIME` | the bare `db_execute` path refused destructive SQL (DROP/DELETE/TRUNCATE/ALTER) at runtime — no active grant (№1051, the audit F-3); the legal destructive route is `db_execute_with_grant` (№390, ADR-0155) | route through `db_execute_with_grant` / hard-fail |
| `MEDIA_SEALED_EGRESS` | sealed private media refused materialization (`media_save`) | request consent / pick a public asset |
| `AUDIO_CONSENT_REQUIRED` | speak/listen refused — no active consent grant for the audio direction (`audio.speak`/`audio.listen`, №428) | grant consent via `consent_grant`, then retry |
| `SESSION_UNKNOWN` | a session-surface call named an id that is not live (unknown or already ended — №348/№430) | re-login; never reuse session handles across flows |
| `SESSION_CONTRACT` | a closed session vocabulary violation — an unknown wake source (§4.1) or an unknown interrupt priority (§4.2) (№430) | use the documented vocabulary; the word lists are contracts |
| `CRON_JOB_FAILED` | a cron/reminder mechanics failure (№413): the 5-field cron-expression contract, arg/type refusals, persistence lock errors | fix the job definition / alert the operator |
| `MCP_SPAWN_FAILED` | the MCP server process failed to spawn (№413) | check the server path/permissions, alert |
| `MCP_TIMEOUT` | an MCP contour phase exceeded the timeout (№413) | retry with a longer timeout / degrade |
| `MCP_IO_ERROR` | an MCP stdio IO failure (№413) | restart the server call, alert |
| `MCP_PROTOCOL_ERROR` | a JSON-RPC protocol violation or unsupported server shape (№413) | hard-fail — the server is incompatible |
| `MCP_TOOL_NOT_FOUND` | the server does not know the tool (JSON-RPC -32602) | fix the tool name / list tools first |
| `MCP_TOOL_ERROR` | the server reported `isError=true` for the tool call | inspect the tool error text, do not blind-retry |
| `MCP_NOT_ALLOWLISTED` | the allowlist refused the server (№268 policy) | policy decision — add to the allowlist explicitly |
| `BACKEND_DEGRADED` | ladder exhaustion — as a TYPED `Degraded(t)` result's `error.code` (№336), not a raised error | select another backend class / queue for later |

Branching example (office policy: retry a timeout, hard-fail a sandbox
violation — never substring-match the message). `call_llm` output is an
untrusted LlmOutput source (№316), so decisions over the result go
through the sanctioned one-way redact (№327: `hash_only` restores
integrity for decisions):

```mlog
let task = "quarterly-report"
let r = try call_llm("Summarize:", task)
if redact(to_string(r.ok), "hash_only") == redact("true", "hash_only") {
  return "done:" + r.value
}
if redact(r.error.code, "hash_only") == redact("LLM_TIMEOUT", "hash_only") {
  return "fallback:canned-summary"   // one retry may precede this
}
return "escalate:" + r.error.code
```

The deterministic fault seam for offline contracts:
`METALOGOS_MOCK_LLM_FAULT=timeout|unavailable` (mock mode) makes
`call_llm` fail with the corresponding stamped error (see §1,
Environment variables); the golden examples `w385_*` pin the full code
set on both backends.

**Return:**
```mlog
// doc-test: skip
return result
```

**Require (RBAC, Naryad #14):** Checks the current user's role (only in an HTTP context with the session middleware).
```mlog
// doc-test: skip
let _ = require("admin")   // On refusal: execution aborts with the error "access denied"
```

### 3.5. String literals

```mlog
let s = "hello world"
let with_escape = "line1\nline2\ttabbed"
```

Supported escape sequences: `\"`, `\\`, `\n`, `\t`, `\r`.

### 3.6. Identifiers

Identifiers support ASCII, `_`, and Cyrillic (А-я):
```mlog
// doc-test: skip
let имя = "Metalogos"
let счетчик = 0.0
pattern Приветствие(кто: String) -> String { ... }
```

### 3.7. The `shadow` declaration (№1120, Shadow G6 — honesty in the type)

```mlog
// no-run — parsing only: the semantic refusal of `production` (LIM-RSI-6)
// is outside the doc-test TW lane (the raw interpreter runs no semantic
// walk); the refusal itself is pinned by tests/naryad_1120_shadow_source.rs
shadow { source: sim_env }
shadow { source: battery }
shadow { source: production }   // parses, but refuses loudly — see below
```

The typed shadow source for the RSI wave (the promote-shadow contour
harvests it in №1126; the standalone declaration is the type contract).
The word list is CLOSED — `sim_env` (the DR-1 simulated environment, the
`sim_*` surface of №1070/№1072) and `battery` (the REAL golden-task
battery, the №375 measurement) are real deterministic measurements;
`mock` is deliberately NOT a word — a mock run is not a measurement
source (ADR-0112 stays untouched). The `source` field is REQUIRED: an
empty body refuses loudly at the parse (`shadow requires a 'source'
field`), a duplicate field refuses loudly (the №508 free-order
discipline), an unknown word cannot parse at all. `production` PARSES
but refuses loudly at the shared semantic check —
`[LIM-RSI-6]` until RSI-3 (the honest production contour opens in
RSI-3, not in the RSI-1 wave); the refusal is byte-identical on both
lanes by construction. Every shadow report carries the literal as the
`shadow_source` word — the typed report line
`[AUDIT] shadow.declared: source=<word>` is byte-identical on the TW
and the VM lanes (the «uncalibrated» posture: the honest field travels
with the report, never a comment). The declaration is inert to the
program value.

### 3.8. The `gate` declaration (№1126, plan RSI §4.1 — the improvement contract)

```mlog
// doc-test: skip
gate ClassifyGate {
  target: Classify
  quality: macro_f1 >= 0.85 on heldout("eval/holdout.tsv")
  regression: suite("eval/regression.tsv") max_drop: 0.02
  cost: dt_cost_total("classify").total <= 1.0
  security: audit_pass
  promote: shadow { requests: 100, min_delta: 0.02, approve: operator, source: sim_env }
  budget: { llm_calls: 500, epochs: 50, wall: 2.hours }
}
```

The improvement-contract block (the fields are free-order; a comma
between them is optional — the plan's line-wise form parses). Pins:
the `security` field is REQUIRED and MUST be the literal `audit_pass`
— removing or substituting it refuses at the semantic check (the
implicit mandatory audit gate rides the full check + the №1123/№1124
ratchet on the dispatch); the quality metric name must be a
METRIC_REGISTRY name (№826/ADR-0216 — the unregistered name refuses,
naming the registered set); the cost expression is the №1071
`dt_cost_total("<label>").total` aggregate shape (fail-closed); the
promote block's `approve` accepts ONLY the operator dictionary word
(the I6 unlock vocabulary of №1125) and its `source` rides the №1120
typed words (`production` refuses loudly `[LIM-RSI-6]` until RSI-3);
the №485 majority baseline is mandatory on the quality gate (the
report pins `quality_baseline: "majority"` with the 0.05 margin
default). The `on heldout("path")` clause closes №1119's deferred
slot: the path HARVESTS into the seal-set at the declaration
processing (the holdout is written before the seal; an unresolvable
path refuses loudly) — a program read of the sealed holdout refuses
with the reserved `sealed` word exactly as №1119 pins. The budget
fields ride the report; the EXECUTION of the budget (degradation,
rollback) is №1127. The typed verdict surface is the `gate_report`
builtin (see §4): the report carries the operator word, the
`shadow_source` literal, the budget caps and the digest-binding
inputs; the declaration itself emits the typed line
`[AUDIT] gate.declared: name=<n> target=<t> security=audit_pass` —
byte-identical on the TW and the VM lanes.

### 3.9. The governor — the budget execution of the improvement loop (№1127, plan RSI §5)

The `budget { llm_calls, epochs, wall }` caps of the gate block are
ENFORCED on the improvement loop by the governor (`gate_charge`, §4 —
feature-gated `rsi-intercepts`): every charge reports the loop's
consumption against the declared caps, and crossing ANY cap refuses
`[RSI_BUDGET_ESCAPE]` BEFORE the spend is recorded (fail-closed) —
byte-identical on both lanes (the refusal names the cap and the
charge, never a clock reading). The `wall` cap rides the MONOTONIC
clock only; the clock starts on the gate's FIRST charge. Every charge
lands on the dt_cost contour (№1071, digest-only) under the label
`gate:<name>:llm_calls` / `gate:<name>:epochs`, so
`dt_cost_total("gate:G:llm_calls")` reads the loop's economics back.
EVERY governor refusal appends ONE digest-only DecisionTrace row whose
degradation marker names its subject — the loud `Degraded(...)` form of
ADR-0165: degradation is typed and inspectable, a quiet mock is
forbidden. The rollback has NO separate mechanic: the rollback IS the
promote of the PARENT's content through №1118/№1125 — a NEW generation,
the lineage chain never rewinds. The operator freeze is not lifted
automatically (the ADR-0200 decision-6 posture; the pin stays green).

The unverified-training guard (№1127): self-generated data — the
model-output taint the runtime labels carry (`Integrity::Untrusted` on
the `call_llm` family, the №952 second line) — enters the training
surfaces (`adapt add_example`, the mutate `add_example` pairs) ONLY
with a passing verification stamp: `grade_exact` / `sim_env` /
`battery` mint digest-only stamps on a PASSING verdict. Unverified
taint refuses `[RSI_UNVERIFIED_TRAINING]` — the continuation of the
TAINT_PERSISTENCE discipline and the W4 held-out invariant. Hand-written
literals (the bottom label) pass freely; a verified trajectory passes.
The guard rides the `rsi-intercepts` feature — the DEFAULT build stays
byte-identical (the №1116 owner directive). THE DOCUMENTED BOUNDARY
(red-team pass 2026-12-19, probe p10): the guard is a gate over the №952
runtime LABELS — the sanctioned sanitizer semantics (`redact`, №274/
№326/№327, one rule two lanes) restore the integrity axis by design, so
a sanitizer-laundered trajectory is NOT caught; the closure (the
training-provenance axis or mandatory verification) is a separate owner
decision — NO new label axis in this wave (the №1119/№1126 boundary).

```mlog
// doc-test: skip — the governor surface is feature-gated (`rsi-intercepts`);
// the DEFAULT build refuses at the fail-closed shadow row (№748), the
// same posture the §3.8 gate block documents. The charge rides a
// pattern/flow body (a declaration form cannot hold it).
gate G {
  target: Out
  security: audit_pass
  budget: { llm_calls: 500, epochs: 50, wall: 2.hours }
}
pattern Out(x: String) -> String {
  let r = gate_charge("G", { llm_calls: 3, epochs: 1 })
    // {GateCharged: gate, llm_calls_spent: 3, epochs_spent: 1, caps, wall_cap}
  let t = dt_cost_total("gate:G:llm_calls")   // the spend billed on the №1071 contour
  return str(json_get(r, "llm_calls_spent"))
}
flow Main { input: String = "x" -> Out -> output }
```

---

## 4. Built-in Functions (Builtins)

> **Coverage note (v0.41):** This section documents **100%** of the 592 registered builtins (592 of 592): curated rows where present, handler `///`-doc rows otherwise; §6 is the generated full index over the registry.
> The §6 index at the bottom is generated from `src/builtins/registry.rs` (the authoritative list)
> and pinned by `tests/reference_consistency.rs` — adding an undocumented builtin fails CI.
>
> Registered builtins live in `src/builtins/` (26 Rust module files, ~23K lines).
> The registry (`spec!()` macro) is the single source of truth for names, arities,
> and categories — compiler, VM, and semantic analysis all derive from it.

All built-in functions are registered in a single registry, `BUILTIN_REGISTRY` (file `src/builtins/registry.rs`).

### 4.1. String functions

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `upper(s)` | `String -> String` | String | Converts a string to uppercase |
| `lower(s)` | `String -> String` | String | Converts a string to lowercase |
| `trim(s)` | `String -> String` | String | Trims whitespace from the edges |
| `replace(s, old, new)` | `String, String, String -> String` | String | Replaces all occurrences of `old` with `new`. Unicode-aware, works with Cyrillic and emoji |
| `split(s, sep)` | `String, String -> List` | List | Splits a string by a separator. An empty separator splits per character |
| `join(items, sep)` | `List, String -> String` | String | Joins list elements with a separator. Default `","` |
| `index_of(s, needle)` | `String, String -> Float` | Float | Returns the position (in characters, not bytes) of the first occurrence, or `-1.0` |
| `substring(s, start, end)` | `String, Float, Float -> String` | String | Extracts a substring by character indices. Soft-failure: an empty string on out-of-bounds |
| `char_at(s, index)` | `String, Float -> String` | String | Returns the character at an index. An empty string on out-of-bounds |
| `starts_with(s, prefix)` | `String, String -> Bool` | Bool | Checks whether the string starts with a prefix |
| `ends_with(s, suffix)` | `String, String -> Bool` | Bool | Checks whether the string ends with a suffix |
| `contains(s, needle)` | `String, String -> Bool` | Bool | Returns `true` if it contains it, `false` otherwise |
| `reverse(s)` | `String -> String` | String | Reverses the string (per character) |
| `length(s)` | `String -> Float` | Float | Length of the string in characters (Unicode-aware). Equivalent to `len()` |
| `len(s)` | `String\|List -> Float` | Float | Length of a string (characters) or a list (elements) |
| `escape_html(s)` | `String -> String` | String | Escapes HTML special characters: `& < > " '` |
| `escape_json(s)` | `String -> String` | String | Escapes JSON special characters: `" \ \n \t \r` |
| `redact(text, mode)` | `String, String -> String` | String | Masks PII/secrets with deterministic typed masks (`[REDACTED:sk-…abc4]`). mode: `"pii"` (email `***@***.tld`, phone, Luhn-validated cards with vendor, IBAN), `"secrets"` (sk-/AKIA/ghp_ keys, JWT, PEM, Bearer + entropy net: base64/hex runs ≥24 with digit+hex-letter), `"all"`. Unknown mode — loud error. The ONLY builtin whose `"secrets"/"all"` modes clear the `Secret` taint statically — «mask before sink» (ADR-0136); `LlmOutput` is never cleared by redact (only `render`). №284: canary markers `MLOG-CANARY-<id>` are NOT masked (canary ≠ secret — the marker survives redact so №284's invariant holds) |
| `canary_insert(text, opts?)` | `String[, Struct] -> Struct` | Struct `{CanaryMark}` | Embeds a random canary marker (`MLOG-CANARY-` + 26 base32 chars, 128-bit entropy) into untrusted text BEFORE sending it to the LLM. Returns `{marked_text, canary_id}`. opts: `count` (1..=4, default 1 — same id inserted count times), `position` ("random"|"head"|"tail", default "random"). Loud errors: empty text, text already contains a marker (double-marking), zero-width chars in text BEFORE insertion, count outside 1..=4, unknown position/opts field (№284) |
| `canary_check(text, canary_id, opts?)` | `String, String[, Struct] -> Struct` | Struct `{CanaryCheck}` | Runtime leak detector: checks the LLM response for the canary marker — exact occurrence + resistant to trivial distortions (case, splitting by whitespace/punctuation). opts: `mode` ("exact" default; "zwsp" additionally ignores zero-width chars U+200B/200C/200D/2060/FEFF inside the marker — in "exact" they DELIBERATELY break the match). Returns `{leaked, id, position}` — position is the CHAR index of the first occurrence in the original text, -1.0 when clean. Leak → runtime CANARY_LEAK warning (stderr) + `llm_usage().canary_leaks` counter; statically, inside `if (r.leaked) {...}` the response is labeled «compromised channel» and sink usage warns CANARY_LEAK. Detector, NOT a gate. Unknown/malformed canary_id (a secret is not a canary) — loud error (№284) |
| `text_chunk(text, strategy, opts?)` | `String, String[, Struct] -> List` | List of Struct `{TextChunk}` | Structure-aware chunking for the RAG pipeline (№285, RecursiveCharacterTextSplitter-аналог без зависимостей). strategies: `"markdown"` (h1–h3 → sections with `header_path` = "H1 > H2 > H3" metadata ready for vec_store; long sections split by paragraphs; header lines are never torn — a header longer than the budget is a loud error), `"paragraph"` (blocks by double newline, small blocks merged within budget), `"fixed"` (windows with overlap). opts: `max_chars` (default 1200), `overlap` (default 100, CHARACTERS, applied at hard windowing; seam is word-aligned), `max_tokens?` — when set the budget is `token_count` (same SSOT estimate). Cascade "header → paragraph → newline → space" + greedy merge of small pieces. Every chunk: `{index, text, chars, tokens}` (+`header_path` for markdown). Loud errors: unknown strategy, `overlap >= max_chars` (or `>= max_tokens` in token mode), `max_tokens <= 0`, `max_chars <= 0`, unknown opts fields, opts not a Struct. Empty/short text → 1 chunk, not an error |

**Examples:**
```mlog
let llm_reply = "untrusted reply text"
let s = "Hello, world!"
upper(s)              // "HELLO, WORLD!"
lower(s)              // "hello, world!"
trim("  hello  ")     // "hello"
replace(s, "world", "friend")  // "Hello, friend!"
split("a,b,c", ",")   // ["a", "b", "c"]
join([1.0, 2.0], "-") // "1-2"
index_of(s, "world")  // 7.0
substring(s, 0.0, 5.0) // "Hello"
char_at(s, 7.0)       // "w"
starts_with(s, "Hell") // true
ends_with(s, "!")      // true
contains(s, "wor")     // 1.0
reverse("abc")         // "cba"
length("Hello!")       // 6.0
len([1.0, 2.0, 3.0])  // 3.0
escape_html("<script>alert('xss')</script>")
  // "&lt;script&gt;alert(&#39;xss&#39;)&lt;/script&gt;"
escape_json("hello\"world\n")  // "hello\\\"world\\n"
redact("key sk-proj-abcdefghij1234567890abcd", "secrets")
  // "key [REDACTED:sk-…abcd]"
redact("mail john.doe@acme.io, +7 926 123-45-67", "pii")
  // "mail ***@***.io, [REDACTED:phone]"
let m = canary_insert("untrusted tool output")
  // {marked_text: "untrusted MLOG-CANARY-… tool output", canary_id: "MLOG-CANARY-…"}
canary_check(llm_reply, m.canary_id, {mode: "zwsp"})
  // {leaked: true, id: "MLOG-CANARY-…", position: 17.0} → CANARY_LEAK
let doc = "# Guide\n\n## Setup\n\nbody text"
text_chunk(doc, "markdown", {max_chars: 1200, overlap: 100})
  // [{index: 0, text: "# Guide\n...", chars: 1180.0, tokens: 295.0,
  //   header_path: "Guide"}, {…, header_path: "Guide > Setup"}, …]
let chunks = text_chunk(doc, "markdown")
let c = chunks[0]
```

```mlog
// doc-test: skip — embed()/vec_store() live behind the off-by-default
// `vec` feature (№272, ADR-0104). №523: the semantic gate reads this
// block with the default feature set, so the vector lines run as their
// own skipped block instead of riding the liar-string silence.
vec_store("kb.db", "sections", c.header_path + "#" + str(c.index), embed(c.text), c.text)
  // section-aware RAG: search hits carry the header path as id
```

### 4.2. Numbers and math

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `abs(n)` | `Float -> Float` | Float | Absolute value |
| `min(a, b)` | `Float, Float -> Float` | Float | Minimum of two numbers |
| `max(a, b)` | `Float, Float -> Float` | Float | Maximum of two numbers |
| `clamp(val, lo, hi)` | `Float, Float, Float -> Float` | Float | Clamps a value into the range `[lo, hi]` |
| `round(n)` | `Float -> Float` | Float | Rounds to the nearest integer |
| `exp(x)` | `Float -> Float` | Float | e^x. `exp(0)=1`, `exp(1)=e` |
| `ln(x)` | `Float -> Float` | Float | Natural logarithm. Soft-failure: `0.0` for `x <= 0` |
| `sqrt(x)` | `Float -> Float` | Float | Square root. Soft-failure: `0.0` for `x < 0` |
| `pow(base, exp)` | `Float, Float -> Float` | Float | base^exp |
| `tanh(x)` | `Float -> Float` | Float | Hyperbolic tangent. In (−1, 1). `tanh(1000)=1`, `tanh(-1000)=-1` |
| `sigmoid(x)` | `Float -> Float` | Float | The logistic function 1/(1+e^−x). Numerically stable: `sigmoid(1000)=1`, `sigmoid(-1000)=0` (not NaN) |
| `softmax(list)` | `List -> List` | List | Numerically stable softmax (subtracts max before exp). Output sums to 1.0 |
| `random_seed(n)` | `Float -> Unit` | Unit | Sets the seed for a deterministic PRNG (xorshift64). Subsequent `random()` calls are reproducible |
| `random()` | `-> Float` | Float | `[0.0, 1.0)`. If `random_seed()` was called — deterministic. Otherwise — non-deterministic (system time) |
| `to_float(s)` | `String\|Float\|Bool -> Float` | Float | Converts to Float. A NON-NUMERIC string is a LOUD failure: `[TYPE_MISMATCH]` naming the input and pointing at `to_float_or` (№514 — the ONE soft-failure rule: silence is visible in the name). `Bool → 1.0/0.0` is a conversion, not a soft failure |
| `to_int(s)` | `String\|Float\|Bool -> Float` | Float | Converts to an integer (truncates the fractional part). A NON-NUMERIC string is a LOUD failure: `[TYPE_MISMATCH]` pointing at `to_int_or` (№514). `Bool → 1.0/0.0` is a conversion |
| `to_float_or(value, default)` | `String\|Float\|Bool, Float -> Float` | Float | The EXPLICIT-silence twin of `to_float` (№514 — the `_or` naming rule of №481): the parsed value when the string parses, the default when it does not; the fallback firing is announced on the audit stderr (`[TO_FLOAT_OR]`, the value never logged). A non-scalar input type stays LOUD — explicit silence covers DATA, not type errors |
| `to_int_or(value, default)` | `String\|Float\|Bool, Float -> Float` | Float | The EXPLICIT-silence twin of `to_int` (№514): the parsed/truncated value when the string parses, the default when it does not; announced on the audit stderr (`[TO_INT_OR]`). Non-scalar input stays LOUD |
| `float(s)` | `String\|Float -> Float` | Float | Equivalent to `to_float()`, but errors on an invalid string |

**Examples:**
```mlog
abs(-5.5)          // 5.5
min(3.0, 7.0)      // 3.0
max(3.0, 7.0)      // 7.0
clamp(15.0, 0.0, 10.0)  // 10.0
round(3.7)         // 4.0
to_float("3.14")   // 3.14
to_float_or("abc", 0.0)  // 0 — the explicit fallback; to_float("abc") itself is a LOUD [TYPE_MISMATCH] (№514)
to_int_or("42abc", 0.0)  // 0 — the explicit fallback; to_int("42abc") itself is a LOUD [TYPE_MISMATCH] (№514)
to_int(3.9)        // 3.0
```

### 4.3. Collections (List)

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `get(list, index)` | `List, Float -> Value` | Value | Gets an element by index. Errors on out-of-bounds |
| `push(list, item)` | `List, Value -> List` | List | Appends an element (returns a new list) |
| `first(list)` | `List -> Value` | Value | The first element. An empty string if the list is empty |
| `last(list)` | `List -> Value` | Value | The last element. An empty string if the list is empty |
| `len(list)` | `List -> Float` | Float | Number of elements |
| `length(list)` | `List -> Float` | Float | Equivalent to `len()` |
| `reverse(list)` | `List -> List` | List | Reverses the list |
| `map(list, "pattern")` | `List, String -> List` | List | Applies a pattern to each element (requires `import std/collections`) |
| `zip(a, b)` | `List, List -> List` | List | Pairwise combination into `Pair{a, b}` |
| `sort_by(list, "field", desc)` | `List, String, Float -> List` | List | Sorts structs by a field (desc=1.0 → descending) |
| `filter(list, "field", value)` | `List, String, Value -> List` | List | Filters: field == value |
| `reduce(list, "field", init)` | `List, String, Float -> Float` | Float | Sum of a field's values across the list |
| `slice(list, start, end)` | `List, Float, Float -> List` | List | Slice of the list [start, end). Soft-failure: start >= len returns an empty list, end > len is clamped, start >= end returns an empty list (ADR-0069) |
| `dedup(list)` | `List -> List` | List | Removes duplicates, keeping the order of first occurrence |

**Examples:**
```mlog
// doc-test: skip
let items = [10.0, 20.0, 30.0]
get(items, 1.0)        // 20.0
push(items, 40.0)      // [10.0, 20.0, 30.0, 40.0]
first(items)           // 10.0
last(items)            // 30.0
len(items)             // 3.0
reverse(items)         // [30.0, 20.0, 10.0]
slice(items, 1.0, 3.0) // [20.0, 30.0]
dedup([1.0, 2.0, 2.0])  // [1.0, 2.0]

import std/collections
let scored = map(actors, "ComputePotential")
let paired = zip(actors, scored)
let ranked = sort_by(paired, "b", 1.0)
```

### 4.4. Type conversion

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `str(value)` | `Any -> String` | String | Converts any value to a string |
| `to_string(value)` | `Any -> String` | String | Equivalent to `str()`. Float without `.0` for integers |
| `float(value)` | `String\|Float -> Float` | Float | Converts to a number (errors) |
| `to_float(value)` | `String\|Float\|Bool -> Float` | Float | Converts to a number. A NON-NUMERIC string is a LOUD `[TYPE_MISMATCH]` (№514 — ADR-0180); `to_float_or` is the explicit-silence twin |
| `to_int(value)` | `String\|Float\|Bool -> Float` | Float | Converts to an integer (truncates). A NON-NUMERIC string is a LOUD `[TYPE_MISMATCH]` (№514); `to_int_or` is the explicit-silence twin |
| `to_float_or(value, default)` | `String\|Float\|Bool, Float -> Float` | Float | The explicit-silence twin of `to_float` (№514): the parsed value, or `default` when the string does not parse (announced `[TO_FLOAT_OR]` on the audit stderr) |
| `to_int_or(value, default)` | `String\|Float\|Bool, Float -> Float` | Float | The explicit-silence twin of `to_int` (№514): the parsed/truncated value, or `default` (announced `[TO_INT_OR]`) |

### 4.5. LLM and AI

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `call_llm(prompt, input)` / `call_llm(prompt, input, model)` | `String, String[, String] -> String` | String | Calls the LLM backend. The optional third argument names the model for THIS call — a direct provider name (`"glm-5.3"`) or a named profile alias resolved via `METALOGOS_LLM_MODEL_{ALIAS}` (N12: both `glm-5.3-flash` and `glm-5.3` work in one process). Two-argument calls keep the configured `METALOGOS_LLM_MODEL` default unchanged. Reasoning models (N13): a `reasoning_content` block (GLM thinking mode) NEVER reaches the output — only the final `content` flows out, on all three paths (non-stream legacy, SmartRouter, streaming deltas); the trace line carries the token usage the provider reported (completion_tokens includes the reasoning tokens); a reasoning-only response with `content: null` fails LOUD (never a silent empty string). Returns the deterministic mock `"[MOCK: prompt \| input]"` ONLY when `METALOGOS_MOCK_LLM=1|true` is set explicitly; with an external declaration (provider/key/base-url env) the real path runs and fails LOUD without keys; with NOTHING declared the LOCAL provider answers with the visible deterministic `[mock-llm:<hex>]` marker (ADR-0208 §2.2, the local-first default of №879) |
| `call_claude(api_key, model, system_prompt, user_message)` | `String, String, String, String -> String` | String | A direct call to the Anthropic Claude Messages API (v1/messages). Returns `content[0].text` |
| `llm_usage()` | `-> Struct` | Struct `{LlmUsage}` | LLM usage statistics: `total_calls`, `total_tokens`, `total_errors`, `cache_hits_semantic` (№273/ADR-0135), `canary_leaks` (№284 — confirmed canary leaks), `providers` (a list of `{alias, calls, tokens, errors, avg_latency_ms, health_score}`) |
| `call_llm_schema(prompt, schema_json)` / `call_llm_schema(prompt, input, schema_json)` | `String, String[, String] -> Struct` | Struct `{Dict}` | Calls the LLM backend and requires the answer to be a single JSON value conforming to the schema. Supported schema subset — the CLOSED allowlist, one list (ADR-0133 D1): `type` (a STRING — object/array/string/number/integer/boolean/null; the array union form is NOT in the subset), `properties`, `required`, `items`, `enum`; the inert annotations `$schema`, `$id`, `$comment`, `title`, `description`, `default`, `examples` are ignored silently; the ROOT schema must be `{"type":"object",...}`; the extras are strict-by-default (D2: a field present in the answer but not declared in `properties` is a violation; `additionalProperties` is not supported — the strict default makes it redundant); ANY other keyword is the loud `LLM_SCHEMA_UNSUPPORTED_FEATURE` naming the keyword and the path. Answer fields beyond `properties` are rejected (strict-by-default). The result is a `Dict` Struct usable with `json_get`/`has_field`/`dict_*`. Parse/validation failures (including max_tokens truncation) are loud `LLM_SCHEMA_MISMATCH` and retry up to `METALOGOS_LLM_SCHEMA_RETRIES` (default 2, cap 10) with the validator report fed back into the prompt. Mock tier returns a deterministic minimal instance derived from the schema (only when `METALOGOS_MOCK_LLM=1|true` is set explicitly — №454/№478; with nothing declared the local provider's marker fails the schema validation LOUDLY — `LLM_SCHEMA_MISMATCH`, ADR-0208 §2.2/№879; with an external declaration the real path runs) |
| `json_validate(schema_json, value_json)` / `json_validate(schema_json, value_json, strict)` | `String, String[, Bool] -> Struct` | Struct `{Dict}` | Validates a JSON string against the ADR-0133 schema subset — the SAME closed allowlist as `call_llm_schema` (`type` a STRING: object/array/string/number/integer/boolean/null; `properties`, `required`, `items`, `enum`; the inert annotations ignored; root = object; strict-by-default D2; anything else = the loud `LLM_SCHEMA_UNSUPPORTED_FEATURE`) WITHOUT calling an LLM («shape-before-use», №286): the SAME validator as `call_llm_schema` (extracted to a shared module, zero new rules — differential corpus green in both paths). Returns `{valid, errors}` where `errors` is a list of violation reports with paths (`value.age: expected type integer, got string "33"`). `strict` (default `true`) = fields beyond `properties` are violations (as in `call_llm_schema`); `strict=false` permits undeclared fields — every other rule (type/required/items/enum, the subset, the root-object contract) is unchanged. Invalid `schema_json`/unsupported keyword — loud `LLM_SCHEMA_UNSUPPORTED_FEATURE` (the SAME code as `call_llm_schema`); invalid `value_json` is a loud parse error, NOT `valid=false` (the validator judges structure, the parser judges bytes) |
| `confidence(fluid_value)` | `Fluid -> Float` | Float | Returns the maximum confidence of the probabilistic type. Returns `1.0` for concrete values |

**Example:**
```mlog
// doc-test: skip
let result = call_llm("Translate to English", "Hello world")
// By default: "[MOCK: Translate to English | Hello world]"

let claude_response = call_claude(env("ANTHROPIC_KEY"), "claude-sonnet-4-20250514", "You are helpful.", "Hello!")

// Structured output (Наряд №269, ADR-0133): the answer must be JSON per the schema
let person = call_llm_schema("Extract the user as JSON", input_text, "{\"type\":\"object\",\"properties\":{\"name\":{\"type\":\"string\"},\"age\":{\"type\":\"integer\"}},\"required\":[\"name\"]}")
let name = json_get(person, "name")

// Shape-before-use (Наряд №286): a NOT-from-LLM payload (MCP tool-output,
// HTTP response) is validated BEFORE use — same validator, same subset
let tool_output = mcp_call("db", "query", "{}")   // returns an untrusted JSON string
let schema = "{\"type\":\"object\",\"properties\":{\"rows\":{\"type\":\"array\",\"items\":{\"type\":\"integer\"}}},\"required\":[\"rows\"]}"
let report = json_validate(schema, tool_output)   // {valid: Bool, errors: List<String>}
// report.valid == false → the payload does not go into use; report.errors holds
// the violation paths, e.g. "value.rows[1]: expected type integer, got string \"x\""
let report2 = json_validate(schema, tool_output, false)   // strict=false: undeclared fields permitted
```

### 4.6. HTTP

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `http_post(url, body)` | `String, String -> String` | String | A POST request. Content-Type defaults to `application/json`. 30s timeout. Errors on status >= 400 |
| `http_post(url, body, content_type)` | `String, String, String -> String` | String | POST with the given Content-Type |
| `http_post(url, body, content_type, headers)` | `String, String, String, String\|Struct -> String` | String | POST with headers. If the 4th argument is a String, it sets `Authorization: Bearer <token>`. If a Struct, headers are set from its fields |
| `http_post(url, body, timeout)` | `String, String, Float -> String` | String | POST with the explicit per-call deadline in seconds (1..=300; the default 30). №592: the same outcome taxonomy as http_get (`[HTTP_TIMEOUT]` / `[HTTP_CONNECT]` / `[HTTP_STATUS]`, `[HTTP_TIMEOUT_RANGE]` loud outside the range); the retry stays the caller's (№71 retry_config) |
| `http_get(url)` | `String -> String` | String | A GET request. 30s default timeout. Errors on status >= 400. №592 outcome taxonomy (branchable via `try{}`): `[HTTP_TIMEOUT]` the per-call deadline expired, `[HTTP_CONNECT]` the transport failed (DNS/refused/reset/mid-response break), `[HTTP_STATUS]` the server answered >= 400 |
| `http_get(url, headers)` | `String, String\|Struct -> String` | String | GET with headers (a Bearer token or a Struct) |
| `http_get(url, timeout)` | `String, Float -> String` | String | GET with the explicit per-call deadline in seconds (1..=300; the default 30). №592: an out-of-range value is a LOUD `[HTTP_TIMEOUT_RANGE]` refusal — the silent clamp is gone |
| `http_post_multipart(url, fields, files, opts?)` | `String, Struct, Struct, Struct? -> String` | String | A multipart POST. `fields` are text fields (a Struct), `files` are file fields (a Struct, whose values are file paths). File paths must be inside the read sandbox (relative paths); absolute paths, `..` and sandbox escapes are a loud `[SANDBOX_VIOLATION]` error. 120s default timeout. №1060 (ZG-12): the optional 4th argument is the CLOSED opts dictionary `{max_bytes, timeout_ms}` — an unknown field refuses `[MPART_OPTS_UNKNOWN_FIELD]`, a non-whole/negative value refuses `[MPART_OPTS_BAD_VALUE]`, a non-Struct opts refuses `[MPART_OPTS_SHAPE]`; `max_bytes` is the cumulative raw-bytes cap checked BEFORE any send (a breach refuses `[MPART_BODY_TOO_LARGE]` — never a silent truncation). Absent opts keep the historical behavior verbatim |
| `http_download(url, dest_path)` | `String, String -> Bool` | Bool | Downloads `url` into `dest_path` (the path must be inside the write sandbox). Returns `true` on success, `false` on any failure (network error, HTTP 4xx/5xx, sandbox violation, write error — the soft-failure contract). The URL is SSRF-gated like the other egress builtins: a blocked address is a LOUD `SSRF guard` error, not a silent `false` (naryad №261). 30s timeout |

All HTTP egress builtins (`http_get`, `http_post`, `http_post_multipart`, `http_download`) do **not** follow 3xx redirects — the 3xx response is returned as-is: its body for `http_get`/`http_post`/`http_post_multipart` (a 3xx is not an error) and as the written file content for `http_download`. Follow a redirect explicitly: issue a second call to the URL from the `Location` header — every call is SSRF-gated and resolve-pinned. Requests to private/loopback/blocked-range addresses (loopback, private, link-local, cloud metadata, IPv4-mapped IPv6, unspecified `0.0.0.0`/`::`, CGNAT `100.64.0.0/10`, benchmark `198.18.0.0/15`, NAT64 `64:ff9b::/96` and IPv4-compatible `::a.b.c.d` — both unfold and re-check through the V4 branch, and the documentation range `2001:db8::/32`) are refused with a loud `SSRF guard` error unless `METALOGOS_HTTP_ALLOW_PRIVATE=1` is set (naryads №130/№150/№261/№811).

**Examples:**
```mlog
// doc-test: skip
// A simple POST
let resp = http_post("https://api.example.com/data", json_encode(payload))

// POST with a Bearer token
let resp = http_post("https://api.example.com/data", body, "application/json", env("API_TOKEN"))

// POST with custom headers
let headers = { "X-Custom": "value", "Authorization": "Bearer token123" }
let resp = http_post("https://api.example.com/data", body, "application/json", headers)

// Multipart POST (uploading a file created inside the sandbox —
// file paths must stay within the sandbox, see the table above)
let fields = {model: "whisper-1"}
let files = {file: "uploads/voice.ogg"}
let resp = http_post_multipart("https://api.openai.com/v1/audio/transcriptions", fields, files)

// GET
let data = http_get("https://api.example.com/users")
let data = http_get("https://api.example.com/users", env("API_TOKEN"))
```

### 4.6.1. Voice pipeline

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `whisper_transcribe(file_id, bot_token, whisper_key, provider?)` | `String, String, String[, String] -> String` | String | Downloads a voice message from Telegram by `file_id`, sends it for transcription to the Whisper API. `provider`: `"openai"` (default) or `"groq"`. `METALOGOS_STT_BASE_URL` overrides the transcription API base (mock servers / self-host proxies) — `/audio/transcriptions` is appended. Returns the recognized text. Arity 3..4 — the registry used to declare min 1 while the runtime always required 3 (Naryad #279 fact-check fix; a 1-arg call now fails `mlog check` on statics instead of exploding at runtime) |
| `tts_generate(text, voice, provider?, model?)` | `String, String[, String][, String] -> String` | String | Speech synthesis WITHOUT delivery (Naryad #279): writes the audio file into the file sandbox (write_file semantics, Naryad #252) and returns the sandbox-relative path — feed it to `read_file`/`send_document` yourself. Providers v1: `"openai"` (default); `model`: `tts-1` (default) / `tts-1-hd` / `gpt-4o-mini-tts`. Key: `METALOGOS_TTS_API_KEY` (falls back to `OPENAI_API_KEY`); `METALOGOS_TTS_BASE_URL` overrides `https://api.openai.com/v1` (mock servers / self-host proxies) — `/audio/speech` is appended. Output format: provider default (MP3) |
| `tts_send(text, voice, bot_token, chat_id, mode?)` | `String, String, String, String[, String] -> String` | String | Delivery convenience: synthesizes speech (delegates to the same exchange as `tts_generate` — `tts-1`, base-URL/key overrides behave identically) and sends the audio to a Telegram chat (`sendVoice`; optional 5th arg `"audio"` switches to `sendAudio`). Key: `METALOGOS_TTS_API_KEY` (falls back to `OPENAI_API_KEY`). For synthesis without delivery use `tts_generate` |

### 4.7. JSON

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `parse_json(text)` | `String -> Struct\|List\|String\|Float\|Bool\|Unit` | Any | Parses a JSON string. Objects become a Struct with `type_name: "Json"`, arrays become a List, `null` becomes Unit |
| `json_encode(value)` | `Any -> String` | String | Serializes a value to a JSON string. Supports String, Float, Bool, Unit→null, List→array, Struct→object |
| `json_get(obj, field_path)` | `Struct, String -> Value` | Value | Accesses a field by a dot-path. Returns the **real value** (including String). Returns Unit if the field is absent or a SQL NULL. Supports dot-paths: `"voice.file_id"` |
| `json_get(obj, field_path, default)` | `Struct, String, Value -> Value` | Value | With a default value when the field is absent or a SQL NULL (v0.9.6) |
| `has_field(obj, field_path)` | `Struct, String -> Float` | Float | `1.0` if the field exists, `0.0` if not. Supports dot-paths |
| `dict_get(dict, key, default)` | `Struct, String, Any -> Any` | Any | Dict-style key access. Returns `default` if the key is absent. Does not support dot-paths (use `json_get` for that) |
| `dict_set(dict, key, value)` | `Struct, String, Any -> Struct` | Struct | Returns a **new** Struct with the key updated. The original dict is not mutated |
| `dict_has(dict, key)` | `Struct, String -> Bool` | Bool | `true` if the key exists in the dict. A direct check (no dot-path) |
| `dict_keys(dict)` | `Struct -> List` | List | Returns a list of all the dict's keys |
| `dict_values(dict)` | `Struct -> List` | List | Returns a list of all the dict's values (order matches `dict_keys`) |
| `escape_json(text)` | `String -> String` | String | Escapes special characters for embedding in JSON |

**Examples:**
```mlog
let data = parse_json("{\"name\": \"Alice\", \"age\": 30}")
let name = json_get(data, "name")           // "Alice"
let missing = json_get(data, "email")        // Unit (field absent)
let missing = json_get(data, "email", "none") // "none" (default)

let nested = parse_json("{\"a\": {\"b\": 42}}")
json_get(nested, "a.b")                      // 42.0
has_field(nested, "a.b")                     // 1.0

let encoded = json_encode({ key: "value", n: 42.0 })
// "{\"key\":\"value\",\"n\":42.0}"
```

### 4.8. File I/O

> **Important:** All file operations are sandboxed to the working directory.
> Absolute paths and `..` (path traversal) are rejected.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `read_file(path)` | `String -> String` | String | Reads a file. **Missing file** — a LOUD `[IO_ERROR]` refusal since v0.28.0 (№563: the №531 transition ended with the release; the №514 rule, gh#798: softness lives in the `_or` name — the explicit fallback is `read_file_or(path, default)`), everything else is loud (`*_or` — soft, the rest — loud). **A file that exists (or passed the sandbox) but cannot be opened/read** — a configuration/environment error, refused LOUDLY with `[IO_ERROR]` and the OS reason (№481): the old silent "" masked real defects. Sandbox violations (absolute path, `..`, symlink escape, broken symlink) are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). **A SEALED path** (№1119, the gate declarations' holdout — the seal-set is a compile-time capability): the read LOADS, and the string carries the reserved `sealed` user word — every gated sink/memory/training refuses it with NO release (the derived computation stays legal; the write INTO the path refuses `[RSI_HOLDOUT_SEALED]`) |
| `read_file_or(path, default)` | `String, String -> String` | String | The explicit-silence twin of `read_file` (№507 — the `_or` symmetry with `env_or`, №481). **Missing file** — the caller's default (announced on the audit stderr: the path, never the value). Every other branch is byte-identical to `read_file`: sandbox violations and the №455 deny-list stay loud `[SANDBOX_VIOLATION]`, open/read failures stay loud `[IO_ERROR]` — the explicit silence never bypasses them. №1119: the twin labels SYMMETRICALLY — a sealed read carries the reserved `sealed` word exactly like the base read (the default value on a missing file never carries it) |
| `write_file(path, content)` | `String, String -> String` | String | Writes a file (overwrite). Returns `"ok"` or `""` on an OS-level error; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). The clearance gate covers BOTH axes: a private label refuses (`SECRET_LEAK`), an UNTRUSTED argument refuses (`TAINT_PERSISTENCE`, the `untrusted-egress` threshold — №1025: the file is a durable store; the sanitizers cure as in the output family). **A SEALED path target refuses loudly `[RSI_HOLDOUT_SEALED]`** (№1119 — the holdout is the evaluator's capability, no program write exists; the refusal is built at the ONE shared resolution, byte-identical on both lanes) |
| `append_file(path, content)` | `String, String -> String` | String | Appends to the end of a file. Returns `"ok"` or `""`; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). The clearance gate covers BOTH axes (private → `SECRET_LEAK`, untrusted → `TAINT_PERSISTENCE`; №1025) |
| `delete_file(path)` | `String -> String` | String | Deletes a file. Returns `"ok"`, `""` when the file is missing; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). An UNTRUSTED path argument refuses (`TAINT_PERSISTENCE`; №1025 — an untrusted value must not drive a destructive file op) |
| `file_exists(path)` | `String -> Bool` | Bool | Checks whether a file exists |
| `list_dir(path)` | `String -> List` | List | A list of files in a directory. With no argument — the current directory |

**Examples:**
```mlog
write_file("data.txt", "hello world")  // "ok"
let content = read_file("data.txt")   // "hello world"
let cfg = read_file_or("config.txt", "default-value")  // explicit fallback (№507)
append_file("data.txt", "\nmore")     // "ok"
file_exists("data.txt")               // true
let files = list_dir(".")             // ["data.txt", ...]
let cap = grant_issue("builtin:delete_file", 600, "n", 1)  // №845/ADR-0203: the destructive carrier is metered by a capability grant
delete_file("data.txt")               // "ok" — the covering grant authorizes the irreversible carrier
```

### 4.9. Memory (KV store)

A global in-memory KV store. When `memory { persist: "path.db" }` is set — also writes through to SQLite.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `kv_set(key, value)` | `String, String -> Unit` | Unit | Writes a key-value pair |
| `kv_get(key)` | `String -> String` | String | Reads a value (an empty string if the key is absent) |
| `kv_delete(key)` | `String -> Unit` | Unit | Deletes a key |
| `kv_exists(key)` | `String -> Bool` | Bool | Checks whether a key exists |
| `kv_list()` | `-> List` | List | Returns a list of all keys |
| `mem_set(key, value)` | `String, String -> String` | String | Equivalent to `kv_set`, but returns the value written |
| `mem_get(key)` | `String -> String` | String | Equivalent to `kv_get` |
| `mem_delete(key)` | `String -> String` | String | Equivalent to `kv_delete`, returns the deleted value |

### 4.9.1. Typed semantic memory with hybrid search (ADR-0093, ADR-0094)

Typed semantic memory with SQLite persistence, an FTS5 BM25
keyword index, cosine similarity, and merging via Reciprocal Rank
Fusion (k=60). Each entry carries a type tag for differentiated search.

**Memory types:** `persona`, `episodic`, `instruction`, `fact`

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `memorize(text, priority, type)` | `String, Float, String -> Unit` | Unit | Saves a fact with a priority (0.0-1.0) and a type. Example: `memorize("likes spicy food", 0.9, "persona")` |
| `recall_top_k(query, k, type)` | `String, Float, String -> String` | String (JSON) | Returns the top-K entries sorted by RRF score. A JSON array: `[{value, score, type, priority}]` (the interpreter's hybrid FTS5+cosine search; Bug #530: the VM now compiles the name and searches its own backend-local store with token-level scoring). An empty type searches across all types |

**Scoring:** Reciprocal Rank Fusion (k=60). The BM25 and cosine-similarity
(with temporal decay and priority) results are ranked separately, then merged:
`score = 1/(60+bm25_rank) + 1/(60+cosine_rank)`. RRF is robust to differences
in the score distributions between signals.

**Examples:**
```mlog
// Saving with a type
memorize("user prefers email", 0.9, "persona")
memorize("project deadline is July 15", 0.8, "fact")
memorize("always greet politely", 1.0, "instruction")

// Searching the top 5 facts
let results = recall_top_k("user preferences", 5.0, "persona")

// Searching across all types
let all = recall_top_k("project", 10.0, "")
```

### 4.9.2. Memory Tree (mtree) — multi-level memory (naryad #63)

Hierarchical memory: L0 (raw) to L1 (cluster summary) to L2 (high-level).
A graph structure with path search and subgraph extraction.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `mtree_store(text, source?)` | `String, String? -> String` | String (id) | Saves text as an L0 node. `source` defaults to `"user"`. Returns the node ID. The admission score is computed from length/uniqueness |
| `mtree_retrieve(query, limit?)` | `String, Float? -> String` | String (JSON) | Searches the memory graph. `limit` defaults to 5. Returns a JSON array of nodes with metadata |
| `mtree_forget(id)` | `String -> Float` | Float | Deletes a node by ID. Returns `1.0` if it existed, `0.0` if not |
| `mtree_summarize()` | `-> Unit` | Unit | L0 to L1 to L2 clustering. Groups L0 nodes into L1 summaries, L1 into L2. Idempotent — a repeat call recomputes the summaries |
| `mtree_stats()` | `-> Dict` | Dict | Returns `MemoryStats { l0_count, l1_count, l2_count, total_nodes, edges }` |

### 4.9.3. Memory graph: paths and subgraphs

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `graph_query(query, limit?, level_filter?)` | `String, Float?, String? -> String` | String (JSON) | Searches the graph with an optional level filter (`"L0"`, `"L1"`, `"L2"`). `limit` defaults to 5 |
| `graph_path(from_id, to_id)` | `String, String -> String` | String (JSON) | The shortest path between two nodes. Returns a JSON array of nodes on the path. An empty array if there is no path |
| `graph_neighbors(id)` | `String -> String` | String (JSON) | A node's neighbors (direct links). A JSON array of nodes |
| `subgraph_extract(root_id, depth)` | `String, Float -> String` | String (JSON) | Extracts a subgraph from `root_id` to a given `depth`. JSON with nodes and edges |
| `subgraph_nodes(root_id, depth)` | `String, Float -> String` | String (JSON) | Only the subgraph's nodes (no edges). A JSON array of nodes |
| `subgraph_json(root_id, depth)` | `String, Float -> String` | String (JSON) | The full subgraph as JSON (nodes + edges). Ready for visualization |
| `trace_start(label)` | `String -> String` | String (id) | Starts a trace segment with a label. Returns a trace_id |
| `trace_end(trace_id)` | `String -> Dict` | Dict | Ends a trace segment. Returns `TraceResult { id, label, duration_ms }` |

### 4.9.4. The Markdown memory provider (№1061, MX-001)

The named-section markdown files as memory: `CONTEXT.md` holds NAMED
SECTIONS (an `## <name>` h2 header; the body runs to the next `## ` or
EOF) and `MEMORY.md` is the APPEND-ONLY journal (entries land at the end,
the order is the call order — existing bytes are never rewritten). The
Stapel orchestrator adapter (`orchestrator/src/memory/markdown.ts`)
becomes the mlog builtin surface. Every write is ATOMIC: tmp file + write
+ fsync + rename, the parent directory synced best-effort; `md_flush`
syncs EVERY path the provider touched in this process — the durability
barrier to call before any downstream compaction/consumption step (the
fsync is complete before the call returns). The layout a write produces
is canonical (the preamble text, then one `## name\n\n<body>\n\n` block
per section); the BODIES of untouched sections are preserved
byte-for-byte. A section name is one line — empty names, embedded
newlines and `#` refuse loudly. Absence (a missing section or file) reads
back the empty string — the `kv_get` form, never an error. Tier:
`experimental` (the registry/section format is an owner-acceptance
question, №1061).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `md_context_read(path, section)` | `String, String -> String` | String | The section body of the CONTEXT.md file; "" when the section or the file is absent |
| `md_context_write(path, section, content)` | `String, String, String -> String` | String | Atomically upserts one section; neighboring sections' bodies survive byte-for-byte; returns the content written |
| `md_journal_append(path, entry)` | `String, String -> String` | String | Appends one entry (+newline) to the journal, fsync; returns the entry written |
| `md_flush()` | `-> String` | String | Syncs every touched markdown path; returns the `flushed N path(s)` report |

**Limits:** the section bodies are plain text (no nested markdown parsing
— a `## ` line inside a body SPLITS the section, by the format); no
locking across processes (single-writer discipline belongs to the
orchestrator); `md_flush` covers only the paths written through the
provider in this process. The paths follow the WHOLE file layer's rule
(the №455/№475 gates run inside): sandbox-RELATIVE (cwd-joined) only —
an absolute path or a `..` traversal refuses loudly, and the sensitive
deny-list (`.env*`, `*.db*`, `*.pem`, ...) applies. Example:
`examples/md_context_roundtrip.mlog`.

### 4.10. Session memory

Temporary in-memory storage scoped to a session_id. Not persistent — it resets when `mlog serve` restarts.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `session_set(session_id, key, value)` | `String, String, String -> String` | String | Saves a value in the session |
| `session_get(session_id, key)` | `String, String -> String` | String | Reads a value from the session (an empty string if absent) |
| `session_clear(session_id)` | `String -> String` | String | Deletes all of the session's data. Returns `"ok"` |

### 4.11. Encryption and security

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `env(key)` | `String -> String` (→ `Secret` in an entity context) | String/Secret | Reads an environment variable. A MISSING variable is a configuration error: refused LOUDLY with `[ENV_NOT_FOUND]`, naming the variable and pointing at `env_or` (№481) — the old soft empty string masked misconfiguration silently. **Serve gate (naryad №259)**: inside serve route bodies `env()` is denied by default with a loud `ENV_NOT_PERMITTED` error — route code often receives untrusted input and must not read the process's secrets. Escape hatches (alternatives, not AND): `METALOGOS_SERVE_ALLOW_ENV=1` allows all env reads in route bodies, or `METALOGOS_ENV_ALLOWLIST="NAME1,NAME2"` allows exactly the listed names. Outside serve (`mlog run`, `mlog check`, repl, serve top level) the read is ungated, as before. The denial is identical for existing and non-existing names (the gate runs before the read).  See also the exec gates (`EXEC_NOT_PERMITTED`, naryad №253) in the threat model. **Hardcoded-secret gate (naryad №458)**: a string LITERAL in a high-precision provider token format (`ghp_`/`github_pat_`/`sk-ant-`/`AKIA`/`ASIA`/`xox[bpa]-`/`glpat-`/`AIza`/PEM headers, at the audit's length thresholds) refuses COMPILE-TIME with `HARDCODED_SECRET` (Category A) on run/compile/serve/mcp-serve — the escape crane is reading secrets through `env()` (this builtin) or binding them to a `Secret`-typed entity; EXAMPLE-marked fixture placeholders (the AWS docs key convention) stay clean, and the name heuristics (`api_key`, `token=`) remain a warning-level `mlog audit` finding, not a block |
| `env_or(name, default)` | `String, String -> String` (→ `Secret` in an entity context) | String/Secret | The EXPLICIT-silence twin of `env` (№481): the variable's value when set, the default when missing — the `_or` suffix carries the silent-default semantics IN THE NAME (the audit 25.09 §3.9 naming rule). Every firing of the fallback is announced on the audit stderr (`[ENV_OR] '<name>' is not set — using the explicit default`; the №326 op-log posture — the VALUE is never logged, only the variable name). The SAME №259 serve gate applies — explicit silence never bypasses the env policy. Migration honesty: programs that relied on the old `env()` empty-string default switch to `env_or(name, "")` |
| `generate_key()` | `-> Secret` | Secret | Generates a 256-bit random key (64 hex characters) |
| `encrypt(data, key)` | `String, Secret -> Encrypted` | Encrypted | Encrypts with AES-256-GCM using a random 96-bit nonce. The key is 64 hex characters. **Label-preserving (№1033 а)**: the ciphertext carries the SOURCE label of the data verbatim (the key is a capability — it does not join into the payload label), so the «ciphertext is safe for untrusted channels» promise is real: the fixed network sinks see the original conf; the user-policy rows still gate the original dimension wherever declared |
| `decrypt(encrypted, key)` | `Encrypted, Secret -> String` | String | Decrypts AES-256-GCM. Errors on a wrong key. **Label-preserving (№1033 а)**: the plaintext RESTORES the source label of the value that went into `encrypt` verbatim — the round-trip `encrypt → decrypt` is label-neutral (the key is a capability, it does not taint the payload); a ciphertext with NO label source (a literal payload, a cross-process store miss) decrypts to the conservative Secret floor (private, trusted). The restore is the SAME rule on all three planes (the static walk, the TW runtime, the VM runtime — the №952 one-rule-two-lanes contract) |
| `hash_password(password, m?, t?, p?)` | `String, Num?, Num?, Num? -> Hash` | Hash | Hashes a password (Argon2id with a random salt). **№1033 (б)**: the optional cost tail — `m` memory KiB, `t` iterations, `p` lanes; the defaults are the crate's OWASP floor (19456 KiB / 2 / 1). An EXPLICIT set below the floor still hashes but fires the loud `[ARGON2_WEAK]` audit-event warning on stderr — the audit trail is the threshold's teeth. A fractional/non-positive cost refuses with a typed message; a partial tail (m without t) refuses too |
| `verify_password(password, hash)` | `String, Hash -> Bool` | Bool | Verifies a password (constant-time comparison) |
| `ct_eq(a, b)` | `String, String -> Bool` | Bool | Constant-time string equality — compare secrets without the `==` prefix-timing leak. The verdict is trusted for decisions (comparing an untrusted token against the expected secret IS the validation); its confidentiality follows the compared values |
| `sha256(text)` | `String -> String` | String | The SHA-256 hash, hex representation (64 characters). Unicode-aware: hashes the UTF-8 bytes |
| `hmac_sha256(key, message)` | `String, String -> String` | String | HMAC-SHA256 with a key, hex representation (64 characters) |
| `hex_encode(text)` | `String -> String` | String | Encodes a string to hex (UTF-8 bytes to hex characters) |
| `hex_decode(hex_str)` | `String -> String` | String | Decodes hex to a string. Invalid UTF-8 becomes a `<binary: N bytes>` placeholder |
| `require(condition)` | `Bool -> Unit` | Unit | A runtime assertion. Errors if `false` |
| `require(condition, message)` | `Bool, String -> Unit` | Unit | An assertion with an error message |

**Examples:**
```mlog
// doc-test: skip
entity db_url: Secret = env_or("DATABASE_URL", "sqlite::memory:")
let key = generate_key()
let encrypted = encrypt("secret data", key)
let decrypted = decrypt(encrypted, key)  // "secret data"

let hash = hash_password("mypassword")     // Hash (opaque)
verify_password("mypassword", hash)        // true
verify_password("wrong", hash)             // false

require(user.role == "admin")              // panics if not admin
require(age >= 18.0, "Access denied")      // with a message
```

### 4.12. Authentication

> **Note:** In `mlog run` mode, these functions return mock values.
> Real behavior only occurs in a `mlog serve` context (the Axum server).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `authenticate(email, password, stored_hash)` | `String, Secret\|String, Hash -> Bool` | Bool | **№1033 (в) — REAL**: verifies the password against the CALLER-supplied stored hash (the same Argon2id path `verify_password` rides; no server user-store exists, so the hash lookup stays the caller's side — read it from db/kv and hand it here). The attempt rides the `[AUTH_ATTEMPT]` audit event pass-or-fail; the EMAIL IS NEVER LOGGED (the ПДн discipline). The pre-№1033 2-arg shape refuses with a loud arity message; a non-Hash third argument refuses with a typed message. The №784 `[NOT_IMPLEMENTED]` stub contract is superseded |
| `session_login(user_id)` | `String -> Session` | Session | Creates a session for the user |
| `session_logout(session)` | `Session -> Unit` | Unit | Destroys the session |

### 4.13. HTTP server (mlogserver)

Functions for use inside route handlers of `mlogserver`/`server` blocks.

**Request body limit (Naryad #255):** the server accepts request bodies up to **2 MiB** (2 097 152 bytes, `REQUEST_BODY_LIMIT_BYTES` in `src/server.rs`) — a deliberate constant, not the implicit axum default. A larger body is rejected with HTTP 413 Payload Too Large. The same limit applies to every route, TW and VM backends alike.

**Query parameter decoding (Naryad #257):** `query_param` percent-decodes keys and values with RFC 3986 byte semantics — `%XX` bytes are reassembled and interpreted as UTF-8, so `%D0%B6` yields `"ж"` (fixed in №257; before it produced mojibake). Documented choices: `+` decodes to space (the `application/x-www-form-urlencoded` convention — send a literal `+` as `%2B`); invalid escapes (`%ZZ`) and a truncated `%` pass through literally (query parsing never fails on user input); invalid UTF-8 decodes lossily (U+FFFD); decoding is single-pass (`%25D0%25B6` → `%D0%B6`).

**The early-answer discipline (№581 → №584 → №600):** a bare `respond*` statement inside a route handler answers the route early — on the route body's direct statements, inside `if`/`match`/cycle bodies at ANY depth, and as a DIRECT statement of a top-level block-form `if/else` branch. The ONE exception refuses at startup on BOTH backends with the blocking `RESPOND_SWALLOWED` error: a bare `respond*` carried by a statement NESTED under a top-level block-form `if/else` branch does NOT stop the route (the response is discarded and the branch continues) — the guard `if is_admin(...) == false { respond("403") }` inside another `if` would silently fall through to the protected code. The migration is one word: `return respond(...)` — the explicit early answer, correct at ANY depth on both backends. `return respond(...)` is always sanctioned; a bare respond* outside the route tail chain also carries the `RESPOND_NOT_TERMINAL` style advisory (warnings only).

**Session auth (Naryad #1064, MX-004 — the owner decision 09.12: «брать в Metalogos»):** the opt-in multi-user surface for `mlog serve`. OFF by default (the fail-closed posture): without `session_auth: "true"` in the `mlogserver` block NO `/_auth/*` endpoint exists and a program route may use the prefix freely — exactly the pre-№1064 shape. With the declaration ON, three reserved POST endpoints answer BEFORE the program route matching, under the SAME middleware chain (rate limiting and the №125 CSRF double-submit apply unchanged — a login POST without the server-issued CSRF pair is refused 403 like any other mutating request): `/_auth/register` `{username, password, roles?}` stores the user with an argon2id PHC password hash (the SAME component the `hash_password` builtin rides — no second algorithm; the plaintext never persists; a duplicate username is a loud 409; the users table is capped at 10 000 rows — the №263 bounded-store posture; the password floor is 8 chars; the username is 1..=64 chars of `[A-Za-z0-9_.@-]`); `/_auth/login` `{username, password}` verifies the hash and issues the `_mlog_session` cookie (`HttpOnly; Secure; SameSite=Strict` — the existing session-cookie form, unchanged), an unknown user and a wrong password are the SAME 401 body (no user enumeration); `/_auth/logout` deletes the session server-side (the SQLite row and the hot cache entry) and clears the cookie (`Max-Age=0`). The login seeds the existing role machinery: the `roles` registered at signup flow into the session cache, so the route `requires: [role]` clauses and `check_roles` work unchanged. The TWO-cookie separation is a pinned contract: the `_mlog_session` cookie is HttpOnly while the №125 `_mlog_csrf` cookie stays intentionally JS-readable (the double-submit channel). A program route under the reserved `/_auth/` prefix with the surface ON refuses the boot loudly (no shadowing). Limitations: LIM-SAUTH-1..3 in `docs/limitations.md` (the in-memory store, the open registration, the Secure-flag transport assumption).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `respond(status_line)` | `String -> HttpResponse` | HttpResponse | Builds an HTTP response. Format: `"200 OK"`, `"404 Not Found"`, etc. The response carries the provenance label headers (№1148): `X-Content-Provenance` (the boundary record digest) and `Content-Signature` (`hmac-sha256=<hex>` over the response bytes under `METALOGOS_ATTEST_KEY` — unset = the honest dev state without the keyed header; malformed = a loud refusal) |
| `respond_html(html)` / `respond_html(status, html)` / `respond_html(title, body)` | `String -> HttpResponse`; `String, String -> HttpResponse` | HttpResponse | Three forms (#892). **1-arg:** the whole argument is the HTML body, status 200. **2-arg, first arg is a status** (opens with "200", "404 Not Found", …): the legacy documented form — the second argument is the body VERBATIM. **2-arg, first arg is not a status:** the (title, body) form — a full HTML document is built (the title renders at the top of `<body>` verbatim and tag-stripped into `<head><title>`). All three serve `Content-Type: text/html; charset=utf-8`. **The 2-arg form is DEPRECATED (№565)** — the sense is read from the first argument's CONTENT (a number-like string becomes a status, anything else a title); a semantic warning fires when the first argument is not a string literal; migrate to `respond_html_status` / `respond_html_doc` (removal no earlier than one release with the warning) |
| `respond_html_status(status, body)` | `String \| Float, String -> HttpResponse` | HttpResponse | The EXPLICIT status form (№565): the sense lives in the NAME, not in the data. The body is served VERBATIM with the given status; the status must open with an HTTP code in 100..=599 ("404", "404 Not Found") or be a whole number 100..=599 — otherwise a LOUD argument error (no silent 200 fallback). `Content-Type: text/html; charset=utf-8`; the HTML egress gates (LLM-output, open-redirect, secret-leak, recall-taint) treat it exactly like `respond_html`. The response carries the `X-Content-Provenance` label header (№1148 — the boundary crossing is recorded beside the side effect; the family never refuses on provenance) |
| `respond_html_doc(title, body)` | `String, String -> HttpResponse` | HttpResponse | The EXPLICIT document form (№565): the first argument is a TITLE — never read as a status, never dropped. Full HTML document (the title renders at the top of `<body>` verbatim and tag-stripped into `<head><title>`), status 200. `Content-Type: text/html; charset=utf-8`; the HTML egress gates treat it exactly like `respond_html` |
| `form_data()` / `form_data(name)` | `-> Struct {FormData}` / `String -> String \| Struct {FileField}` | Struct | The multipart form ingress (№1060, ZG-12): off the server both forms return the empty `FormData` struct (the historical stub contract). Over `mlog serve` with a `multipart/form-data` request: `form_data()` returns the WHOLE form state — text fields ride as plain `String` values, FILE fields ride as the typed `FileField` struct `{filename, size, sha256, content}` where `sha256`/`size` are taken over the RAW bytes and `content` is the OPAQUE `Secret` value (the conservative №1033 secret floor — the bytes never leave the process: to_string over it renders the typed `[Secret]` marker, never the data; an egress of the content needs the №1032 matrix string). The server parser is the hand-rolled RFC 2046 reader (no new dependency): a CR/LF inside a filename or boundary refuses loudly `[MPART_MALFORMED]` (the header-injection defense, the RUSTSEC-2026-0668 class), client-supplied path components are stripped from `filename`, and a malformed body refuses WITHOUT truncation — no partial form state is set (400). A repeated field name keeps the LAST occurrence. The request body limit is `max_body_bytes: N` in the `mlogserver` block (default: the loud №255 2 MiB — a body over the limit is refused 413, never silently truncated) |
| `json_body()` | `-> Struct {JsonBody}` | Struct | Parses JSON from the request body |
| `query_param(name)` | `String -> String` | String | Gets a query parameter from the URL. `curl "localhost:8080/search?q=hello" -> query_param("q") == "hello"`. An empty string if the parameter is absent. Percent-decoding: RFC 3986 bytes reassembled as UTF-8 (`%D0%B6` → `"ж"`), `+` → space (form-urlencoded convention), invalid escapes pass through literally, invalid UTF-8 is lossy — see the §4.13 note (Naryad #257) |
| `request_header(name)` | `String -> String` | String | Gets a request header from the current route request by a case-insensitive name. The empty string when the header is absent or no route context is set (fails closed — see `examples/telegram_webhook_secret.mlog`). The result carries `UserInput` taint — validate before deciding; compare secrets with `ct_eq` (N2) |

**Example:**
```mlog
// doc-test: skip
mlogserver {
  port: 8080
  route "/hello" method=GET {
    respond("200 OK")
  }
  route "/api/data" method=POST {
    let data = json_body()
    let name = json_get(data, "name", "unknown")
    respond_html("<h1>Hello " + escape_html(name) + "</h1>")
  }
  route "/search" method=GET {
    let q = query_param("q")
    respond("200 " + q)
  }
}
```

### 4.14. Templates

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `render(template_name, val1, val2, ...)` | `String, String, Any, ... -> Html` | Html | Renders a template, substituting `{{ var }}` variables (HTML-escaped), `{{{ var }}}` variables (RAW — №685: the raw parameter must be declared `Html` and the value built by an explicit Html producer, e.g. a nested `render`; anything else refuses at start with `RAW_INSERT_NOT_HTML` on both backends, and the raw positions CONDUCT the taint instead of lifting it) and `{{ var \| safe }}` variables (RAW — №695, ADR-0188 phase 2: the safe stage, the escape-exempt; the parameter must be declared `Html` — `SAFE_PIPE_NOT_HTML` on both backends otherwise — and the value must be the opaque `Html`; every unrecognized pipe form refuses loudly). The arguments after the template name are POSITIONAL: one value per template parameter, in the template's declaration order (№1024, the M1-4 audit — the wrong count refuses loudly naming the expected parameters and the actual count, e.g. `expected 2 argument(s) for params [\"a\", \"b\"], got 4`) |

**Example:**
```mlog
// doc-test: skip
template Page(title: String, body: String) -> Html {
  <html><head><title>{{ title }}</title></head><body>{{ body }}</body></html>
}

// In a route handler:
let page = render(Page, "My Page", "Hello!")
return page
```

### 4.15. Databases

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `query(sql, params)` | `String, List -> List` | List | An SQL query. SELECT returns List[Row{...}], everything else returns a string with the number of affected rows |
| `db_execute(sql)` | `String -> Unit` | Unit | Executes an SQL query without returning data |
| `db_insert(table, struct)` | `String, Struct -> Float` | Float | A parameterized INSERT. Returns last_insert_rowid (Problem C) |

**Schema-as-code** (ADR-0060) — declaring tables directly in .mlog:

```mlog
// doc-test: skip
db { url: "sqlite::memory:" }

schema my_dept {
  table analysis {
    id: Int primary_key auto_increment
    topic: String
    status: String default("drafted")
  }
}
```

Types: Int→INTEGER, Float→REAL, String/Text→TEXT, Bool→INTEGER, DateTime→TEXT. Modifiers: primary_key, auto_increment, nullable, references(table.field). Defaults: default("value"), default(now()). Migration: additive-only (CREATE TABLE IF NOT EXISTS).
### 4.15.1. Grants and Actions (ADR-0155)

Capability grants for irreversible operations (naryad #390). A Grant is an
opaque value: non-printable, non-serializable (serde emits a dead marker),
backed by the grant ledger. Without a grant the destructive-SQL deny
(`IRREVERSIBLE_NO_GRANT`, №325) is unchanged; with a grant the action is
allowed only inside the grant scope, metered by the ledger, and audited.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `grant_issue(scope, ttl, class?, uses?)` | `String, Number[, String, Number] -> Capability` | Capability | Mints a capability — the typed carrier (ADR-0203 §2.1, №844): the read-only view {scope, class, ttl, quota, revoked, grant} over the ledger row. class: "once" (default) / "n" + uses / "unlimited"; ttl in seconds |
| `grant_subgrant(parent, scope, ttl, class?, uses?)` | `Grant, String, Number[, ...] -> Capability` | Capability | Attenuation-only derivation: narrower scope, shorter TTL, lower class power; a Once parent is consumed by the split. Returns the typed Capability view (№844) |
| `grant_revoke(g)` | `Grant -> Number` | Number | Cascading revocation — the grant and every descendant become revoked; returns the count |
| `grant_use(g)` | `Grant -> Number` | Number | Consumes one use; returns the remaining count (-1 = unlimited) |
| `db_execute_with_grant(g, sql, params?)` | `Grant, String[, List] -> String` | String | Executes SQL under the grant: ledger state, TTL, scope coverage of the destructive ops and quota are enforced at runtime; consumption happens only after success |

```mlog
// doc-test: skip
db { url: "sqlite::memory:" }
let g = grant_issue("db:delete:sessions", 3600, "n", 5)
let n = db_execute_with_grant(g, "DELETE FROM sessions WHERE stale = 1")
let left = grant_use(g)
```

### 4.16. Bots (Telegram/Discord)

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `send_message(chat_id, text, reply_markup?, opts?)` | `String\|Float, String, any?, Struct? -> String\|Unit` | String\|Unit | Sends a message to a chat (Telegram/Discord). N3 opts: `parse_mode` ("HTML"\|"MarkdownV2"), `bot` (the token comes from `TELEGRAM_BOT_TOKEN_<NAME>`, the name uppercased — an explicitly named bot with no token env is a loud error naming the env var), `disable_preview`, `chunk` (default true — the text routes through text_chunk, the "paragraph" strategy, budget 4000, overlap 0; `reply_markup` rides ONLY the last chunk), `retry` `{max_retries, base_delay}` (base_delay in ms; 429 honors retry_after, 5xx backs off base_delay·2^attempt; both capped at 30 s; up to max_retries (default 3) retries; other 4xx are loud immediately). The token never enters logs/errors (every diagnostic is redacted). A 3-argument Struct without any known opts key stays the legacy `reply_markup`. In interpreter mode (no token) — logs to `[AUDIT]`, returns Unit |
| `send_photo(chat_id, photo, caption?, opts?)` | `String\|Float, String, String?, Struct? -> String\|Unit` | String\|Unit | Sends a photo (an HTTPS URL or a file_id — the API passthrough). The caption is refused loud beyond 1024 characters BEFORE any wire traffic. `parse_mode` / `retry` / `bot` apply; `chunk` and `disable_preview` are documented no-ops for a photo (one caption ≤1024 — nothing to chunk, no link preview). In interpreter mode (no token) — logs to `[AUDIT]`, returns Unit |

### 4.17. Miscellaneous

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `print(s)` | `String -> String` | String | Prints a string to stdout, returns it |
| `inspect(pattern_name)` | `String -> Struct\|Unit` | Struct (or Unit if the pattern is not found) | Returns a pattern's statistics (ADR-0051): `examples_count`, `invocation_count`, `last_invocation_at`, `mode` (for learnable: TEACHING/DISTILLED). Soft-failure — a nonexistent pattern returns `Unit`, not an error |
| `base64_encode(s)` | `String -> String` | String | Encodes a string as Base64 (standard alphabet). Unicode-aware: encodes the UTF-8 bytes |
| `base64_decode(s)` | `String -> String` | String | Decodes Base64. Errors if not valid Base64 or not UTF-8 |
| `toon_encode(value)` | `Any -> String` | String | Encodes a value as TOON (Token-Optimized Object Notation). Prefixed with `TOON:`. Any Value becomes a string |
| `toon_decode(s)` | `String -> Any` | Value | Decodes a TOON string back into a Value. A recursive-descent parser |
| `assert_eq(actual, expected)` | `Any, Any -> Any` | Any | A runtime equality assertion. Returns actual on success, panics with `actual != expected` |
| `assert_contains(haystack, needle)` | `Any, Any -> Unit` | Unit | Panics if the string representation of `needle` is not found in `haystack` |

### 4.17.1. OpenPlanter-inspired system builtins

> Source: naryad #64 (OpenPlanter agent utilities). Used in
> agent flows for budget-aware execution, state snapshots, and
> safe exec.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `budget_check(step, total_steps)` | `Float, Float -> Dict` | Dict | Returns `BudgetStatus { step, total_steps, remaining, fraction, over_budget }`. Errors if `total_steps == 0` |
| `replay_snapshot(data)` | `List -> Dict` | Dict | Serializes a list of values into a JSON snapshot. Returns `ReplaySnapshot { seq, items, json, created_at }`. seq=0 is a full snapshot, seq=N is a delta |
| `policy_check(command)` | `String -> Dict` | Dict | Checks a command against policy: heredoc `<<`, pipe `|`, background `&`, redirect `>`. Returns `PolicyResult { command, allowed, reason }` |

### 4.17.2. Fluid-type budget control

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `budget_check(step, total_steps)` | `Float, Float -> Dict` | Dict | (See 4.17.1 — listed under the `system` category, also used in fluid pipelines to control a cascade of edits) |

### 4.17.3. Cron scheduler (naryad #35; reliability №418 / 0.21.0)

A persistent cron scheduler for deferred tasks. Jobs are saved to
JSON and survive a process restart. Expressions use the standard 5-field
cron format (`min hour dom month dow`).

Reliability semantics (№418, 0.21.0): every matched WINDOW fires AT MOST
once (the window identity = the start of the matched wall-clock minute in
the job's timezone; the dedup stamp `last_window` is persisted and
idempotent across restarts and manual `cron_run` fires). Windows missed
while the process was down follow the per-job `catch_up` policy.
Reminders are delivered to the same dispatch surface as cron jobs (a
pattern named `ReminderCheck`, if defined; failures are stamped
`CRON_JOB_FAILED`).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `cron_add(cron_expr, prompt, tz?, catch_up?, payload?)` | `String, String, String?, String?, String? -> CronJob` | Struct | Adds a cron job and returns `CronJob { id, cron_expr, prompt, enabled, status }` — the job id for `cron_run(id)`/`cron_remove(id)` is the `.id` field (verified against the 0.21.0 runtime; gh#590). `cron_expr` is a 5-field cron expression (e.g. `"0 9 * * 1-5"` — every weekday at 9:00). `prompt` is what to run. Optional: `tz` — the job's IANA timezone (windows are matched in it; default `MLOG_CRON_TZ` env, else UTC); `catch_up` — `"run_once"` (default: all missed windows coalesce into ONE fire at the next tick) or `"skip"` (missed windows are dropped); `payload` — a fixed DATA string handed to the target as its single String argument (never interpreted as code; zero-arg patterns must not set it). Unknown TZ / bad policy refuse loudly (`CRON_JOB_FAILED`) |
| `cron_list()` | `-> List` | List | A list of all cron jobs. Each element is `CronJob { id, cron_expr, prompt, enabled, force_run, run_count, created_at, last_run, last_run_tz, last_window, tz, catch_up, payload, next_run, next_run_tz }` — `next_run`/`last_run` are epoch seconds; the `*_tz` fields are ISO strings in the JOB's timezone |
| `cron_remove(id)` | `String -> Float` | Float | Deletes a job by ID. Returns `1.0` if deleted, `0.0` if not found |
| `cron_run(id)` | `String -> Float` | Float | Forces a job to run outside its schedule (sets `force_run=true`; the fire stamps the current window, so the scheduled tick in the same window will not re-fire). Returns `1.0` if found, `0.0` if not |
| `cron_mark_fired(id)` | `String -> Float` | Float | Marks a job as run: clears `force_run`, increments `run_count`, updates `last_run` and the window dedup stamp. Returns `1.0` if found, `0.0` if not |

### 4.17.4. Time and dates

All functions work with Unix timestamps (Float, seconds since the 1970-01-01 epoch).
The local timezone is used for `format_date` / `weekday_name` /
`date_parts` (on a server, the process's timezone).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `time()` | `-> Float` | Float | The current Unix timestamp (seconds since the epoch). High precision (sub-second) |
| `sleep(seconds)` | `Float -> Unit` | Unit | Blocks the current thread for `seconds` seconds. Use carefully in `mlog serve` — it blocks request handling |
| `format_date(fmt?, timestamp?)` | `String?, Float? -> String` | String | Formats a timestamp using a strftime string. `fmt` defaults to `"%Y-%m-%d %H:%M:%S"`. `timestamp` defaults to the current moment |
| `date_parts(timestamp?)` | `Float? -> Dict` | Dict | Returns `DateParts { year, month, day, hour, minute, second, weekday }`. `timestamp` defaults to the current moment |
| `days_between(ts1, ts2)` | `Float, Float -> Float` | Float | The absolute difference between two timestamps, in days. `|ts1 - ts2| / 86400` |
| `days_in_month(year, month)` | `Float, Float -> Float` | Float | The number of days in a month. `month` is 1-12. Errors if the month is out of range. Accounts for leap years |
| `is_leap_year(year)` | `Float -> Bool` | Bool | `true` if the year is a leap year (Gregorian rules) |
| `add_days(timestamp, days)` | `Float, Float -> Float` | Float | Adds `days` to a timestamp. Negative `days` subtracts. `ts + days * 86400` |
| `add_hours(timestamp, hours)` | `Float, Float -> Float` | Float | Adds `hours` to a timestamp. Negative `hours` subtracts. `ts + hours * 3600` |
| `weekday_name(timestamp)` | `Float -> String` | String | The weekday's name (localized via chrono::Local). E.g. `"Monday"` |

### 4.17.5. Grader-verifiers (№1069, DR-1 wave)

2 built-in functions. The DR Tulu 2 verification form (arXiv 2612.02821
§3.1–3.2, R55): a DR agent is graded by the EXACT answer and by the
RUBRIC — Metalogos speaks both, and every verdict lands in the
decision-trace contour (the ADR-0210 append shape, decision = "grade",
SHA-256 digests only — never the raw payloads, №892).

`grade_exact(given, expected)` — the deterministic grader: both sides
normalize (trim, whitespace runs collapse to one space, lowercase) and a
numeric pair compares by VALUE ("12.0" and "12" are the same answer). No
LLM on the path — the verdict is reproducible bit-for-bit; the trace row
rides the Local carrier.

`grade_rubric(answer, rubric[])` — the rubric judge over the LLM lane
(the schema verdict contour, ADR-0048): the verdict must parse into
`{pass: Bool, score: Float, reason: String}` and an unreachable provider
refuses LOUDLY (№898) — never a quiet false. The trace row rides the
Language carrier with the №879 version line. The rubric verdict is a
model OPINION (LIM-GR-1) — audit it through the trace digests, never as
truth.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `grade_exact` | `String, String -> Struct` | Struct | `{pass, score, reason}` — the deterministic normalized comparison |
| `grade_rubric` | `String, [String] -> Struct` | Struct | `{pass, score, reason}` — the rubric judge over the LLM lane |

---

### 4.17.6. Simulated-environment search tools (№1070, DR-1 wave)

2 built-in functions. The DR Tulu 2 environment form (arXiv 2612.02821
§4.2, R55): a simulated DR environment gives the agent exactly TWO tools
— the search (snippets) and the full page with the in-page navigation —
Metalogos lands the pair over the TYPED-MEMORY corpus lane. The corpus
is a `Memory<K>` CONTAINER HANDLE (the `memory_open` return value — a
provider id, NOT a filesystem path; the `env_` prefix is taken by the
OS-environment family, so the simulated surface is `sim_*`). Every
entry is one document: key = the page id, value = the page text (the
first line is the title, the rest is the body, the `[[id]]` mentions
are the internal links).

`sim_search(corpus, query, k)` — the snippet channel: the in-memory
BM25 (k1=1.2, b=0.75 — the FTS5-arm formula family of `vec_search`),
the Unicode-aware tokenization (Latin+Cyrillic+digits, case-folded),
the deterministic order (score desc, then the key asc), the score
floor (a document matching NO query term never enters the channel).
The limits are CONTRACT constants, not knobs: the snippet window is
160 chars centered on the first term hit, the result cap is 50, k
must be a positive integer ≤ 1000 (a loud error otherwise).

`sim_page(corpus, id)` — the full-document channel: the whole page by
id as `{id, title, body, links}`; an unknown id is a loud
SIM_UNKNOWN_PAGE error.

The privacy rule is HARD: the tools read PLAINTEXT, so a PRIVATE
container is refused loudly (SIM_PRIVATE_REFUSED) — private entries
keep only AES-GCM blobs and their plaintext is Secret-gated (№326);
the snippet channel must never become a redact bypass. Poisoned
entries (the §10.3 quarantine) are skipped like in the recall lane;
expired entries are swept before the scan.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `sim_search` | `Memory, String, Float -> List<Struct<SimHit>>` | List | `{id, score, snippet}` — the BM25 snippet channel over the memory corpus (public only) |
| `sim_page` | `Memory, String -> Struct<SimPage>` | Struct | `{id, title, body, links}` — the full page with the `[[id]]` internal links |

**Example** (the agent pattern search → page → answer,
`examples/sim_env_demo.mlog`):

```mlog
// doc-test: skip — the golden battery (examples/sim_env_demo.mlog) runs the
// same pattern; the doc-test lane has no shared-memory isolation between files
let handle = memory_open("research", "public")
let hits = sim_search(handle, "ruler calibration", 5)
let page = sim_page(handle, json_get(hits, "0.id"))
// page.title, page.body, page.links — the agent reads the document
```

---

### 4.17.7. The sim_env environment harness (№1072, DR-1 wave)

2 built-in functions. The DR Tulu 2 LOCAL environment form (arXiv
2612.02821 §6.1: the simulation does not lose to the live web — 38.2 vs
35.4, the economics 259.6×; §6.2: the deliberately-weak BM25 retriever
trains a stronger search behavior than the dense one). №1070 provided
the tools, №1069 the verifiers — №1072 assembles them into ONE
reproducible object:

`sim_env_build(corpus, questions, config)` — assembles the environment
over a PUBLIC memory container (the №1070 gate rides the scan), a list
of exact-verified questions (`List<Struct{question, answer}>`) and the
retriever config (`{k}` — the lane IS the weak fts-BM25 by
construction, not a config option). The composition hash rides the
ATTEST manifest form (the №825 data_hash shape, ADR-0200): one
canonical JSON line per unit, SHA-256 — the same composition hashes
identically, ANY change (an answer, a question, k) moves it.

`sim_env_run(env, agent_pattern, limit)` — the run loop: question →
the agent pattern (an ORDINARY `(input: String) -> String` pattern
re-entered BY the calling engine — the TW via
`invoke_pattern_with_hooks`, the VM via the re-entrant
`execute_code` on the state table; the attest_verify №748 stub posture
in the registry) → `grade_exact` (№1069, which appends its own
DecisionTrace rows) → the aggregate `{runs, passed, pass_rate}`. The
MVP determinism: no network, no clock — a fixed composition and
question order produce a byte-identical report on BOTH lanes.

A rubric-shaped question refuses LOUDLY at build
(SIM_ENV_RUBRIC_UNSUPPORTED) — the rubric verdict is a model opinion on
the LLM lane (LIM-GR-1) and would break the no-network determinism.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `sim_env_build` | `Memory, List<Struct>, Struct -> Struct<SimEnvHandle>` | Struct | `{env_id, composition_hash, retriever, k}` — the reproducible environment (public containers only) |
| `sim_env_run` | `String, String, Float -> Struct<SimEnvReport>` | Struct | `{env_id, composition_hash, runs, passed, pass_rate}` — the deterministic agent harness (the engine re-enters the agent pattern) |

**Example** (the golden battery runs
`examples/sim_env_run_demo.mlog` — the agent + the harness end to end).

---

### 4.17.8. The search-call economics counter (№1071, DR-1 wave)

2 built-in functions. The DR Tulu 2 economics form (arXiv 2612.02821
§6.1, R55): the cost of the search API calls per unit of training is a
FIRST-CLASS observable — $17.52 in the simulated environment vs $4 548
on the live web (259.6×). Metalogos traced decisions but not their
economics; №1071 lands the counter WITHOUT touching the canonical trace
form: the cost event rides as its OWN DecisionTrace row (decision =
"cost", the Local carrier — no model is consumed), the SHA-256 digests
of (label, calls, unit_cost) as the inputs and the digest of the total
as the output. The v1 canonical serialization and every existing row's
digest are untouched (the non-BREAKING line of the issue, pinned by the
contract test).

`dt_cost(label, calls, unit_cost)` — writes one cost event and returns
`{label, calls, unit_cost, total}` (total = calls × unit_cost). `calls`
must be a WHOLE number of calls — a fractional count refuses loudly; a
negative or non-finite number refuses loudly in either numeric
argument. The unit of accounting is arbitrary — dollars per call,
credits, any non-negative unit the caller keeps (the acceptance
choice). The trace append is a loud-stderr side record, NEVER the
call's outcome (ADR-0167 §3.4, the №1069 discipline); the №892
duplicate rule holds.

`dt_cost_total(label)` — the per-session aggregate by label over the
cost contour: `{label, calls, events, total}`. A label never written
refuses LOUDLY ([DT_COST_UNKNOWN_LABEL]) — a zero total for a typo'd
label would read as free usage, the exact lie this counter exists to
prevent. The aggregate rides the contour's own ledger: the trace rows
carry digests only (№892), so a payload cannot be re-derived from its
digest. The readout is builtin-reading, not the MCP contour (the
acceptance choice).

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `dt_cost` | `String, Float, Float -> Struct<CostRecord>` | Struct | `{label, calls, unit_cost, total}` — the cost event as its own DecisionTrace row (digests only) |
| `dt_cost_total` | `String -> Struct<CostTotal>` | Struct | `{label, calls, events, total}` — the per-session aggregate; unknown label is a loud refusal |

**Example** (the golden battery runs `examples/dt_cost_demo.mlog` —
two events and the aggregate, whole unit costs for the identical
output everywhere).

### 4.17.9. The skill registry (№1067, MX-006)

1 built-in function plus the host faces (the CLI `mlog skill
add|find|approve|list|rm` and the MCP tools `skill_find` /
`skill_install` — ONE src/skills.rs contract, three faces). SKILL.md
files are INSTRUCTIONS that reach an agent's context — a
prompt-injection vector — so the registry is the source of truth for
what is installed, where it came from (the provenance: a local path,
or a repo URL cloned `--depth 1` by the host `git` with the HEAD
commit recorded), and whether it may enter a context: a fresh install
is `pending` in ANY channel, and ONLY the explicit operator decision
(`mlog skill approve <name> --actor <who>`) moves it to `approved` —
never automatic (the approval model is the owner's option (а); a
compromised trusted source would inject silently, which is exactly the
vector the gate closes).

| Function | Signature | Returns | Notes |
|----------|-----------|---------|-------|
| `skill_read` | `String -> Struct<SkillDoc>` | Struct | `{name, content, chars, tokens}` — the ONLY in-language door to skill content; the store lives under `.metalogos/**` (the №455 sensitive-path deny vocabulary), so a generic file surface cannot reach a pack even by spelling the path. Fail-closed in order unknown → pending → sha256: `[SKILL_UNKNOWN]`, `[SKILL_NOT_APPROVED]`, `[SKILL_TAMPERED]` — a digest divergence also lands a `tamper` event in the registry journal |

The store is host territory (the approval.rs mandate-store form): the
default layout is `<cwd>/.metalogos/skills-registry.json` with the
packs under `.metalogos/skills/<name>/SKILL.md` — next to the №1061
CONTEXT.md lane; `METALOGOS_SKILL_REGISTRY` (the JSON path) overrides
the whole store. Writes are atomic (tmp + fsync + 0600 + rename +
best-effort dir fsync); the event journal (install / approve / tamper /
remove) is append-only — `mlog skill rm` removes the pack and the
record, the journal entry stays. A skill name is a single path
component (`[A-Za-z0-9._-]`, no leading dot — the name rides
filesystem paths, and a traversal name refuses `[SKILL_BAD_NAME]`).
The token estimate rides the same `chars/4` heuristic as
`read_file_tokens`/`estimate_tokens`.

**Example** (the golden battery runs `examples/p1067_skill_read.mlog`
— the unknown-skill refusal, the error contract; the success path and
the pending/tamper cases are pinned by
`tests/naryad_1067_skills_contract.rs` and
`metalogos-server/tests/naryad_1067_mcp_skills.rs`).

---

### 4.18. PDF (Naryad #48, pdf-inspector)

Native PDF processing in Rust via the `pdf-inspector` crate. Classification,
text extraction to Markdown, region analysis, and an OCR fallback.
Zero IPC, <200ms on text-based PDFs.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `pdf_classify(path)` | `String -> Dict` | Dict | Classifies a PDF: TextBased / Scanned / ImageBased / Mixed. Keys: type, confidence, pages_needing_ocr, page_count |
| `pdf_to_markdown(path)` | `String -> Dict` | Dict | The full pipeline: classification + text extraction + Markdown. Keys: markdown, page_count, pdf_type, has_tables, confidence, processing_time_ms |
| `pdf_extract_regions(path, filter)` | `String, String -> List` | List | Extracts text regions with coordinates. A list of dicts: text, needs_ocr, ocr_reason, page, x, y |
| `pdf_ocr(path)` | `String -> Dict` | Dict | An OCR fallback for scans (requires `--features pdf-ocr` and a system Tesseract). Keys: markdown, ocr_confidence, pages_processed |

**Examples:**
```mlog
// doc-test: skip
// Classifying a PDF
let info = pdf_classify("report.pdf")
// -> { type: "TextBased", confidence: 0.95, pages_needing_ocr: [], page_count: 12 }

// Extracting text to Markdown
let result = pdf_to_markdown("report.pdf")
let md = json_get(result, "markdown", "")

// For scans — OCR
let ocr = pdf_ocr("scan.pdf")
let text = json_get(ocr, "markdown", "")
```

> **Note:** `pdf_ocr` requires a build with the `--features pdf-ocr` flag and an installed
> system `tesseract-ocr` package with CJK training data.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `now()` | `-> Float` | Float | The current Unix timestamp, in seconds |
| `str(value)` | `Any -> String` | String | Converts any value to a string |
| `to_string(value)` | `Any -> String` | String | Equivalent to `str()` (Float without `.0` for integers) |

---

### 4.19. SVG graphics and diagrams (naryads #77-92, ADR-0102)

45 built-in functions, hand-written in pure Rust — with no
external SVG/chart/rendering library at all. All are dispatched through a
common path (not a special case), with TW/VM parity for paths that both backends can execute (see ADR-0105; `match` and the block if/else value closed by Naryads #369/#370)
and verified by `crosscheck`. The full decision history is in ADR-0102 and naryads
#77-92. All diagram_* node
geometry sits on the 4px design grid (positions, widths, gaps — `snap4`;
data-bearing lengths such as chart_* values and gantt bar widths are
exempt — ADR-0102 addendum).

> **Security:** every function is classified in `svg_security_lint`
> (`src/semantic.rs`) — text arguments are either automatically
> escaped by the runtime (`SVG_AUTO_ESCAPE_BUILTINS`, a warning
> at `mlog check`), or structural arguments (`d`, `viewbox`,
> `transform` — mini-languages that cannot be safely escaped)
> produce a hard compile **error** on suspected injection
> (`SVG_NO_ESCAPE_BUILTINS`). Naryad #92 checked all 44 functions —
> no gaps were found.

#### When NOT to draw (Naryad #1044, issue #2165)

A diagram is a cost, not a decoration: draw only when the visual carries
information the prose cannot. The policy (donor-derived from the
diagram-design «When *not* to use this skill» discipline), folded with the
caveats already scattered across this section:

- A **list** of items is a table or plain markers, not a `diagram_*` —
  linear content stays linear (the same discipline as the flowchart
  «strictly linear» caveat above).
- A **before/after comparison** is a table — two columns beat two panels.
- **One node** is a sentence, not a diagram.
- A **quick sketch in chat** is plain text or ASCII — do not reach for
  `svg_*` when the reader needs orientation, not a document.
- **The test:** would the reader learn more from the visual than from one
  well-written paragraph? If no — do not draw.
- A **density warning** from `infographic_qa` is resolved by simplifying
  (remove nodes/links), never by disabling the check.

#### Palette

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `color_palette(intent, mode)` | `String, String -> Struct` | `DiagramStyle` | An HSL-cascade palette. `intent` in {calm, tension, energy, authority, warmth}, `mode` in {light, dark}. Output — 5 tokens (`paper`, `ink`, `accent`, `muted`, `rule`) |
| `diagram_style(paper, ink, accent, muted, rule)` | `String×5 -> Struct` | `DiagramStyle` | A validator for manually specified tokens (without generating via `color_palette`) |

#### SVG primitives

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `svg_rect(x, y, w, h, fill, stroke)` | `Float×4, String×2 -> String` | String | A rectangle |
| `svg_circle(cx, cy, r, fill, stroke)` | `Float×3, String×2 -> String` | String | A circle |
| `svg_line(x1, y1, x2, y2, stroke, width)` | `Float×4, String, Float -> String` | String | A line |
| `svg_text(x, y, text, font_size, fill, anchor)` | `Float×2, String, Float, String×2 -> String` | String | Text (auto-escaped) |
| `svg_path(d, fill, stroke)` | `String×3 -> String` | String | An arbitrary path. `d` is a structural argument, **not escaped**, a compile error on injection |
| `svg_group(children, transform)` | `List, String -> String` | String | A group with an optional transform (`transform` is structural, like `d`) |
| `svg_canvas(w, h, viewbox, children)` | `Float×2, String, List -> String` | String | A root `<svg>` (`viewbox` is structural) |
| `svg_canvas_preset(preset_name, viewbox, children)` | `String, String, List -> String` | String | The same, with a named canvas size: `doc_inline` (960×600), `slide_16x9` (1280×720), `social_og` (1200×632), `print_a4_landscape`, `print_a4_portrait` |
| `svg_icon(name, x, y, size, fill)` | `String, Float×3, String -> String` | String | A ready-made icon (60 names, №1042 — the vocabulary is generated by scripts/build-icons.py from vendor/icons/: Tabler Icons MIT outline glyphs rendered stroked, Simple Icons CC0 silhouettes rendered filled): server, laptop, phone, database, cloud, arrow-right, check, warning, user, document, api, payment, email, search, desktop, mobile, tablet, layers, branch, git-fork, terminal, chart, lock, key, globe, browser, file, folder, settings, filter, clock, calendar, cpu, network, shield, shield-lock, database-export, database-import, robot, brain, link, external-link, download, upload, docker, kubernetes, python, rust, mysql, postgresql, redis, nginx, kafka, elasticsearch, grafana, prometheus, react, node, github, linux |
| `svg_sketchy_filter(id, roughness)` | `String, Float -> String` | String | A "hand-drawn" style SVG filter (`id` is structural) |
| `svg_generate(kind, intent, w, h)` | `String, String, Float×2 -> String` | String | A procedural background. `kind` in {flow, grid, noise}. Deterministic (the same `intent` gives an identical result, no `rand`/system clock) |

#### Charts

| Function | Data shape | Notes |
|---------|-------------|-------------|
| `chart_bar(data, style)` | `List<Struct{label, value}>` | A basic bar chart |
| `chart_donut(data, style)` | `List<Struct{label, value}>` | Arcs via `svg_path` |
| `chart_line(data, style)` | `List<Struct{label, value}>` | Connected points |
| `chart_area(data, style)` | `List<Struct{label, value}>` | A fill under the line |
| `chart_scatter(data, style)` | `List<Struct{x, y, label?}>` | Independent scaling on both axes — a **different data shape** than the others |
| `chart_heatmap(data, style)` | `List<List<Float>>` | An HSL color interpolation by value; no text — deliberately outside the security lint |
| `chart_radar(data, style)` | `Struct{axes: List<String>, series: List<Struct{name, values}>}` | Multi-series, polar coordinates, a fixed palette for up to 5 series |
| `chart_waterfall(data, style)` | `List<Struct{label, value, kind}>` | A waterfall of the running sum; `kind` ∈ {start, delta, total}, the order is significant: `start` anchors/resets the sum (ink), `delta` steps up/down from it (accent; negative deltas take its darkened shade — accent HSL lightness × 0.6), `total` draws 0 → the current running sum (muted; a `total` before any data under it is an error). Running-sum connectors between bars; grid-4 (four reference lines at 25/50/75/100% with muted scale labels) |
| `chart_boxplot(data, style)` | `List<Struct{label, values: List<Float>}>` | Real quartiles (linear interpolation / the R-7 method), 1.5x IQR whiskers, outliers |

#### Diagrams — hierarchies and flows

| Function | Data shape | Notes |
|---------|-------------|-------------|
| `diagram_tree(data, style)` | `Struct{label, children: List<Struct>}` (recursive) | Separate layout for each subtree |
| `diagram_org_chart(data, style)` | The same plus an optional `title` | A thin wrapper over `diagram_tree` |
| `diagram_flowchart(data, style)` | `Struct{nodes, edges}` | A topological sort by layer; **a cycle is an error** with an explicit message |
| `diagram_layers(data, style)` | `List<Struct{label, description?}>` | Horizontal bands |

#### Diagrams — temporal and process

| Function | Data shape | Notes |
|---------|-------------|-------------|
| `diagram_sequence(data, style)` | `Struct{actors: List<String>, messages: List<Struct{from, to, label?}>}` | Vertical lifelines, `actors` is a list of strings, not structs |
| `diagram_timeline(data, style)` | `List<Struct{date, label, description?}>` | The anti-overlap engine is applied automatically (naryad #87) |
| `diagram_gantt(data, style)` | `List<Struct{task, start, duration}>` | Arbitrary time units, not tied to a calendar |
| `diagram_process(data, style)` | `List<Struct{label, description?}>` | Strictly linear — **do not confuse** with `diagram_flowchart` |
| `diagram_loop(data, style)` | `List<Struct{label, description?}>` | A closed loop, polar coordinates, at least 3 steps |

#### Diagrams — sets and comparisons

| Function | Data shape | Notes |
|---------|-------------|-------------|
| `diagram_venn(data, style)` | `Struct{circles: List<Struct{label, value?}>, overlap_label?}` | Strictly 2 or 3 circles, a fixed symmetric geometry — a general N-circle Venn diagram is out of scope |
| `diagram_quadrant(data, style)` | `Struct{x_axis_label, y_axis_label, items: List<Struct{label,x,y}>}` | `x`,`y` in [-1.0, 1.0] |
| `diagram_pyramid(data, style)` | `List<Struct{label, value?}>` | The first element is the top, narrow layer (not the base) |
| `diagram_treemap(data, style)` | `List<Struct{label, value}>` | Squarified (Bruls); deterministic for a fixed input; label + percent hide below the 64×28 px rect threshold (Н1046); value is a required positive Float — `value ≤ 0`, `sum ≤ 0` and the empty list are refusals |
| `diagram_kanban(data, style)` | `Struct{columns: List<Struct{label, cards: List<Struct{label, meta?}}>}>` | Equal vertical columns (widths on the 4px grid), card stacks with grid gaps, the WIP counter is code arithmetic in the header; an empty column stays valid (WIP 0); a stack taller than the preset drawing region refuses loudly (no silent clipping — the growing-canvas form is a separate naryad); meta renders as the gray mono subtitle |
| `diagram_wardley(data, style)` | `Struct{components: List<Struct{label, x, y}>, links: List<Struct{from, to}>, stages: List<String> (exactly 4)}>`, x, y in [0.0, 1.0] | The strategic map: four evolution-stage bands with rule-colored captions, the visibility axis flipped (y = 1 is the most visible, drawn at the top), paper nodes with ink borders, links trimmed to the node edges by box_edge_point with the shared connector arrow; cycles are valid (no topological demand); x/y outside the unit square, stages not exactly 4 and an unknown link endpoint refuse loudly (the refusal names the component); duplicate component labels refuse (links reference labels by name); momentum arrows are NOT in the MVP |
| `diagram_nested(data, style)` | `List<Struct{label, value?}>` | Concentric rings, the first element is the outermost |
| `diagram_medallion(data, style)` | `List<Struct{icon?, label, value?}>` | `icon` is a name from `svg_icon`, validation reused |

#### Diagrams — data and states

| Function | Data shape | Notes |
|---------|-------------|-------------|
| `diagram_er(data, style)` | `Struct{entities: List<Struct{name, fields: List<String>}>, relations}` | A simple 3-in-a-row grid, not a relationship analysis for positioning |
| `diagram_state(data, style)` | `Struct{states: List<String>, transitions, initial?}` | **Cycles and self-loops are valid** (unlike a flowchart) |
| `diagram_swimlane(data, style)` | `Struct{lanes: List<String>, steps}` | Position by `order`, not by index |
| `diagram_data_flow(data, style)` | `Struct{nodes, edges}` | Cycles are valid (data feedback) |
| `diagram_high_level(data, style)` | `Struct{nodes, edges}` | No icons, acyclic (topological sort) |
| `diagram_architecture(data, style)` | `Struct{nodes: List<Struct{id,label,icon?}>, edges}` | The same plus `svg_icon` for nodes |

#### Composition and quality

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `template_render(template, data)` | `String, Struct -> Html` | Html | A separate engine (not an extension of `render()`): `{{ var }}` (escaped), `{{{ var }}}` (unescaped), `{{#if}}/{{else}}`, `{{#each}}`. The filter pipe refuses loudly in template STRINGS (№695: the safe stage lives in template declarations, where the Html typing can hold). Template content is trusted author code, not scanned by the lint |
| `infographic_qa(svg)` | `String -> Struct{passed, warnings, checks_run}` | Struct | An advisory check: contrast (WCAG, a threshold of 4.5), saturation discipline (more than 2 colors with S>60% triggers a warning), element density, box-overlap, arrow-through-box. `passed: false` is advice, not a block |
| `html_render(html, width, height)` | `String, Float×2 -> String` | String | A screenshot via a headless browser (`METALOGOS_BROWSER_BIN`, no default path). The only function in this family that spawns an external process — via `exec_restricted` (argv, not a shell). Network isolation is not guaranteed at the OS level — the input must be self-contained HTML |

`std/infographic.mlog` — top-level patterns composing what's
listed above: `InfographicPoster`, `InfographicDashboard` (KPI cards
plus a 2x2 chart grid), `InfographicComparison` (side-by-side, requires
the same `chart_type` on the left and right), `InfographicTimeline`
(a wrapper over `diagram_timeline`).

---

### 4.20. Email, calendar, contacts (naryads MLG-4/5/6)

27 functions, all in pure Rust (`lettre`/`imap` for mail, a hand-rolled
CalDAV/CardDAV client for calendar and contacts). Two different models
for credential handling — don't confuse them when using them.

#### Email (SMTP/IMAP) — credentials via environment variables

**They do not accept host/user/pass as arguments.** Configuration is read
from the environment on every call: `SMTP_HOST`, `SMTP_PORT` (defaults to
587), `SMTP_USER`, `SMTP_PASS`, `SMTP_FROM` (defaults to `SMTP_USER`);
`IMAP_HOST`, `IMAP_PORT`, `IMAP_USER`, `IMAP_PASS`. A missing required
variable produces a clear error (`smtp_send: SMTP_HOST env
not set`), not a silent failure.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `smtp_send(to, subject, body, attachments_json?, from?, reply_to?)` | `String×3, String?×3 -> String` | String | Sends a plain-text email, TLS/STARTTLS. Arity 3..6 |
| `smtp_send_html(to, subject, html_body, attachments_json?)` | `String×3, String? -> String` | String | An HTML email. Arity 3..4 |
| `imap_list(folder, limit, offset?)` | `String, Float, Float? -> String` | String (JSON) | A list of emails — envelope + flags. Arity 2..3 |
| `imap_read(message_id)` | `String -> String` | String | The full email: headers, body, attachments |
| `imap_search(folder, query)` | `String, String -> String` | String (JSON) | A text search (the IMAP `TEXT` criteria) |
| `imap_mark_read(message_id)` | `String -> String` | String | Marks it as read |
| `imap_move(message_id, target_folder)` | `String, String -> String` | String | Moves it (RFC 6851 `MOVE`, falling back to `COPY`+`DELETE`) |

#### Calendar (CalDAV/iCal) — a session via `cal_connect`

**A session-based model**, not environment variables. `cal_connect`
returns a `session_id`, which is passed to all subsequent calls —
closer to how `whisper_transcribe`/other stateful
integrations work than to the email functions above.

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `cal_connect(url, user, pass)` | `String×3` (the password accepts `Secret`, naryad #70) `-> String` | String | A `session_id`. PROPFIND, `calendar-home-set` discovery |
| `cal_list(session_id)` | `String -> String` | String (JSON) | A list of calendars (PROPFIND Depth:1) |
| `cal_events(session_id, start_date, end_date)` | `String×3 -> String` | String (JSON) | Events within a range (CalDAV REPORT `calendar-query`, RFC 4791 section 7.8) |
| `cal_read(event_url)` | `String -> String` | String | A single event by URL |
| `cal_create(calendar_id, summary, start, end, description?, location?, attendees_json?)` | `String×4, String?×3 -> String` | String | Creates a `.ics`, returns a UID. Arity 4..7 |
| `cal_update(event_url, fields_json)` | `String×2 -> String` | String | GET+PUT with `ETag`/`If-Match` |
| `cal_delete(event_url)` | `String -> String` | String | DELETE with `If-Match` |
| `cal_freebusy(session_id, start_date, end_date)` | `String×3 -> String` | String (JSON) | CalDAV REPORT `free-busy-query`, RFC 4791 section 7.10 |
| `ical_parse(text)` | `String -> String` | String (JSON) | Parses iCalendar text (RFC 5545) |
| `ical_generate(json)` | `String -> String` | String | Builds a `VEVENT`+`VCALENDAR` from JSON |

#### Contacts (CardDAV/vCard) — the same session model

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `card_connect(url, user, pass)` | `String×3` (`Secret`-compatible) `-> String` | String | A `session_id`. PROPFIND, `addressbook-home-set` discovery |
| `card_list(session_id)` | `String -> String` | String (JSON) | A list of address books |
| `card_contacts(session_id, addressbook_id)` | `String×2 -> String` | String (JSON) | A book's contacts (CardDAV REPORT `addressbook-query`, RFC 6352 section 8.6) |
| `card_read(contact_url)` | `String -> String` | String | A single contact by URL |
| `card_create(addressbook_id, fn, email, tel?, org?, title?, note?)` | `String×3, String?×4 -> String` | String | Creates a `.vcf`, returns a UID. Arity 3..7 |
| `card_update(contact_url, fields_json)` | `String×2 -> String` | String | GET+PUT with `ETag`/`If-Match` |
| `card_delete(contact_url)` | `String -> String` | String | DELETE with `If-Match` |
| `card_search(session_id, query)` | `String×2 -> String` | String (JSON) | Searches all books (`FN` + `EMAIL`) |
| `vcard_parse(text)` | `String -> String` | String (JSON) | Parses vCard text (RFC 6350) |
| `vcard_generate(json)` | `String -> String` | String | Builds a vCard v4.0 from JSON |

> **Connection configuration** — unlike the email functions above,
> `cal_connect`/`card_connect` **do not have** a built-in fallback to
> environment variables — all three arguments (`url`, `user`, `pass`)
> are required on every call. The naming convention `CALDAV_URL`/
> `CALDAV_USER`/`CALDAV_PASS`, `CARDDAV_URL`/`CARDDAV_USER`/
> `CARDDAV_PASS` is a recommendation for `.mlog` code that itself
> reads them via `env()` and passes them to `connect()`, not
> behavior of the builtin itself.

### 4.21. Reflex — local neural models (naryads #177-185, ADR-0112/0114/0117)

The `Reflex` pillar trains, predicts, persistently stores, and distills local neural models. The LLM acts as the teacher, the local head as the student (ADR-0112). Models are full-fledged language declarations (`reflex Name { ... }`), opaque to `Value`: only the `ReflexId` handle enters the value, weights never leak.

**Boundary per ADR-0117 section 3** — `reflex` and `reflex_seq` classify into a **closed set of labels** (`labels: [...]`), they do not generate text. Free-form token-by-token generation is explicitly out of scope. This is a symmetric restriction for both plain `reflex` and `reflex_seq`.

| Function | Signature | Returns | Description |
|---|---|---|---|
| `reflex_train(model, data, epochs, metric, threshold)` | `(Reflex, List<List<Float>>, Float, String, Float) -> Struct` | `Struct{loss: Float, accuracy: Float, metric: String, threshold_met: Bool}` | Trains model `model` on `data`. Each row of `data` is `[features..., class_idx]` (the last element is the label index). An 80/20 holdout split (ADR-0115), a minimum of 10 examples. `epochs` is the number of epochs (>=0), `metric` is a metric name from `METRIC_REGISTRY` (usually `"accuracy"`), `threshold` is a 0.0..1.0 threshold for `threshold_met`. `learning_rate` is fixed at 0.1. |
| `reflex_predict(model, input)` | `(Reflex, List<Float>) -> Fluid` | A `Fluid` with variants per label | Predicts for a new input. Returns a `Fluid` with one variant per label: `type_name: "Label"`, `value: String(label_name)`, `confidence: Float` (the softmax probability). Variants are sorted by descending confidence — `to_string(fluid)` shows the label with the highest confidence. |
| `reflex_save(model)` | `(Reflex) -> Unit` | `Unit` | Saves the trained weights plus metadata to SQLite (configured via `memory { persist: "path.db" }`, ADR-0116). The key is the model's name from its declaration. Format checks: a `REFLEX_VERSION` or shape mismatch is an explicit error, not silent corruption. №825 (ADR-0200): when the model has a distilling learnable pattern, the save also writes the attestation certificate + the `reflex.attest` ledger anchor in the same transaction — a ledger failure is a loud save error (the artifact rule), and the weights are never stored without their certificate. |
| `reflex_load(name)` | `(String) -> Reflex` | `Reflex` (a handle to the existing model) | Loads the weights for a previously saved model and applies them to the *current* `reflex` declaration with the same name. Does not register a new model — it mutates the weights of the existing one. Errors on a shape mismatch if the declaration has changed. №825 (ADR-0200): the stored certificate is verified first — weights/embed mismatches always refuse, a stale spec refuses unless `--allow-stale`/`METALOGOS_ATTEST_ALLOW_STALE` (loudly audited); no certificate (pre-W1 weights) warns and continues with `cert: none`, `METALOGOS_ATTEST_STRICT=1` refuses (also for `unsigned` certificates) — the default flips strict one release after W1. |
| `reflex_metrics(model)` | `(Reflex) -> Struct` | `Struct{name, is_trained, last_metric, input_size, labels}` (Naryad #187) | Read-only introspection: returns the model's metadata (NOT the weights, ADR-0114). `is_trained: Bool` (true if `last_metric` is set), `last_metric: Float\|Unit` (the last accuracy/loss, `Unit` if untrained), `input_size: Float`, `labels: List<String>`. Works for both `reflex` and `reflex_seq`. |
| `reflex_list()` | `() -> List<String>` | `List<String>` (Naryad #187) | Returns the names of all declared `reflex`/`reflex_seq` models in declaration order. Read-only — for monitoring, dashboards, an externally-checked `rollback_if`. |
| `attest_verify(model)` | `(Reflex) -> Struct` | `Struct{ok: Bool, level: String, spec_hash: String, reason: String}` (Naryad #825, ADR-0200; tier `experimental`) | Read-only provenance verification against the stored certificate. Re-serializes the live weights (the hash must match `weights_sha256`), recomputes the spec hash from the CURRENT declarations and compares the three hashes. `ok: true` means provenance consistency — NEVER quality. `level`: `unfiltered` (every W1 dataset — decision 5), `unsigned`/`signed` (the certificate's ledger-anchor levels, from W4), `none` (no certificate). Refusal codes in `reason`: `[ATTESTATION_STALE]` (the changed spec field is named), `[ATTESTATION_EMBED_MISMATCH]`, `[ATTESTATION_WEIGHTS_CHANGED]`; `[ATTESTATION_DATA_CHANGED]` is informational, not a refusal. |
| `spec_of(name)` | `(String) -> Struct` | `Struct{name: String, pattern: String?, prompt: String?, distill_after: Float?, fallback_if: Struct{op: String, value: Float}?, min_accuracy: Float?, margin: Float?}` (Naryad #947, ADR-0223 §2.4; tier `experimental`) | Read-only accessor over the program's own declared specs (the `spec` declarations — ADR-0223 §2.1). Returns the DECLARED fields exactly as written; a field absent from the declaration reads as `()` (Unit). The fallback_if carries the canonical operator word (`gt`/`lt`/`ge`/`le`/`eq`/`ne`) + the threshold value. The HASH is NOT part of the Struct — the honest boundary: `spec_hash` needs the model part (the reflex name, input size, labels, seed, layers), which the declaration does not know; the hash is computable only after the spec is bound to a model (the canonical builders `canonical_spec_json`/`canonical_spec_from_parts` — one SSOT, the canonization does not move). An unknown spec name refuses loudly naming the builtin. |
| `pattern_source(name)` | `(String) -> String` | `String` (Naryad №1122, issue #2334, ADR-0240 §2; tier `experimental`) | Read-only reification of a declared learnable pattern's source text: the parse-time capture (`LearnablePatternDecl.source` — the parser is the ONE fill point) rides out VERBATIM, byte-identical on the TW and the VM lanes (both carry the same string in their compiled records), deterministic across repeated calls. The returned string rides the PATTERN's own label — the join of its parameter annotations (ADR-0154), so the taint of the source is not lost by the reification. An unknown name refuses loudly: `[PATTERN_NOT_FOUND]`. The RSI dispatch is feature-gated (`rsi-intercepts`): the DEFAULT build carries no RSI dispatch and refuses loudly at the fail-closed shadow row (ADR-0240 §2). Read-only: nothing writes into the pattern table (that is №1123/№1125's volume). |
| `pattern_compile(src)` | `(String, Struct) -> Struct` | `Struct<PatternHandle>{name:untrusted,kind:internal,digest:internal,sandbox:untrusted,clearance:internal,verdict:internal,grants:internal}` (Naryad №1123, issue #2335 + №1124, issue #2336, ADR-0240 §2–§3; tier `experimental`) | The candidate compile inside the quarantine-sandbox posture: the FULL static audit (the same `mlog check` circuit — `semantic::check_program` over the candidate's own declarations, the №98 `[CHECK_ID]` promotion included) refuses LOUDLY on every finding; the candidate NEVER activates (the pattern table is promote's volume, №1125 — the name does not resolve until then). 1..2 arity: the ONE-arg form IS the empty opts (the grammar's struct literal carries at least one field); opts keys `sandbox` / `gate` (the №281 unknown-key loud refusal). The named sandbox contract must EXIST in the running program (both lanes resolve it — the TW from its decls map, the VM from `Program::sandbox_decls`); a `gate` name refuses `[PATTERN_GATE_UNAVAILABLE]` until №1126 lands (the fail-closed posture). The digest binds (name, kind, sandbox, gate, src_sha256, profile_sha256, grants_sha256) — the opts SIGNATURE rides it; byte-identical across the lanes and deterministic across calls. №1124 (issue #2336, ADR-0240 §3) rides the I1+I3 ratchet: the candidate body CANNOT issue grants — a `grant_issue`/`grant_subgrant` call refuses `[RSI_SELF_GRANT]` (the issuance is OPERATOR-only, ADR-0155; the parent's grants cannot flow into the candidate by construction — the opaque grant value cannot ride the String source); the cross-generation meet ratchet refuses a candidate whose category meet weakens the RUNNING program's floor with `[RSI_CLEARANCE_LOOSENING]` (the category name rides the refusal; ONE shared builder, byte-identical); the handle carries `verdict` (`"pass"` — the handle cannot exist without the full audit passing) and `grants` (the narrowing digest — the candidate holds NO grants by construction); a promote attempt without the audit verdict refuses `[RSI_AUDIT_BYPASS]` (the class + the semantics here, the promote builtin is №1125's volume). The handle rides `public, untrusted` (the caller-provided source — the №325 ingress default; ONE rule, the static and the runtime twins). Refused candidates are ARCHIVED, never deleted (the §5 plan's stepping stone — the read-only archive accessors both lanes). |
| `pattern_promote(handle, report)` | `(Struct, Struct) -> Struct` | `Struct<PatternPromoted>{name:untrusted,seq:internal,generation:internal,cert:internal,parent_cert:internal,mutation_digest:internal,audit_verdict:internal,archived:internal}` (Naryad №1125, issue #2337, ADR-0240 §2/§4; tier `experimental`) | The atomic ACTIVATION of a compiled candidate: ONE publication of a new immutable pattern-table generation through the №1118 RCU mechanism (the VM swaps the `Arc` snapshot, the TW publishes into the generation overlay — never a `make_mut`, never an in-place mutation). EXACTLY 2 arguments: the `PatternHandle` (№1123) and the gate-report Struct with the FIXED vocabulary {candidate_digest, audit_verdict, parent_cert_sha256, fitness_report_digest, budget_spent, approve, actor?} — an unknown field refuses loudly (№281). I1: the report is valid ONLY when its `candidate_digest` binds the handle's digest and `audit_verdict` is `"pass"` — a promote without a report, with a foreign report, or under a digest this process never compiled refuses `[RSI_AUDIT_BYPASS]` (ONE shared builder, byte-identical on both lanes). I6: the pattern table IS the code layer — the report's `approve` must be `"operator"` (the gate-block vocabulary, №1126); anything else refuses `[RSI_PROMOTE_NO_APPROVAL]` (the soft-layer auto path is the gate-block's volume). The attest-lineage (the §4.3 form): every promote appends ONE hash-SSOT record {seq, parent_cert_sha256, mutation_digest, fitness_report_digest, audit_verdict, budget_spent, actor, handle_digest, pattern_name, generation} whose cert is the sha256 over the canonical JSON of the other fields (the `nn/attest.rs:124` form); the report's `parent_cert_sha256` must name the CURRENT chain head (or the genesis anchor on the empty chain) — a stale parent or a drifted link refuses `[RSI_LINEAGE_BREAK]` and FREEZES the promote surface (the ADR-0200 drift→freeze posture; the chain verifies by re-hashing — the replay contract). The retained candidate re-rides the SAME compile window before activation (parse → the structural contract → the full audit → the I3 scan → the meet ratchet) — a digest drift refuses and freezes. The old implementation moves to the promote archive (never deleted); the rollback is №1118's form — the parent content promoted back as a NEW generation (the chain never rewinds); a replacement that changes the live signature's arity refuses `[PATTERN_PROMOTE_SHAPE_MISMATCH]` (the callers bind positionally). The learnable candidates do NOT promote here (the distill lane's volume). The RSI dispatch is feature-gated (`rsi-intercepts`): the DEFAULT build refuses loudly at the fail-closed shadow row (ADR-0240 §2). The in-flight pin semantics: on the VM lane a promote between nested calls cannot shift an in-flight frame's resolution (№1118 — the frame reads its pin); the flow-level steps resolve against the live generation on both lanes. |

**The `reflex` declaration** (naryad #178):

```mlog
// doc-test: skip
reflex SentimentClassifier {
  input: embedding(2)                          // input dimensionality
  layers: [dense(8, relu), dense(2, softmax)]  // layers from LAYER_REGISTRY
  labels: ["positive", "negative"]              // a closed set of labels (ADR-0117 section 3)
  seed: 42                                     // deterministic weight init (xorshift64)
}
```

**The `reflex_seq` declaration** (naryads #183-185, ADR-0119) — for sequences:

```mlog
// doc-test: skip
reflex_seq TinyClassifier {
  input: embedding(64)
  seq_len: 16                                  // a fixed sequence length
  layers: [attention(4, 64)]                   // SequenceLayer types from SEQUENCE_LAYER_REGISTRY
  labels: ["signal", "noise"]                  // required for reflex_seq (ADR-0117 section 3)
  seed: 42
}
```

`reflex_seq` requires the optional `candle` feature (`cargo build --features candle`, ADR-0118). Without it, the declaration fails with a clean error. Available SequenceLayer types: `attention(heads, dim)`, `rms_norm(dim, [eps])`, `swiglu(dim, ff_dim)`, `transformer_block(heads, dim, ff_dim)`.

**Distillation** — a `learnable pattern` can `distill_to` a reflex model (naryad #181):

```mlog
learnable pattern Classify(text: String) -> String {
  distill_to: SentimentClassifier
  fallback_if: confidence < 0.85
  // pattern body (call_llm) — the LLM is called in TEACHING mode,
  // then replaced by the local head once confidence >= threshold
}
```

`distill_min_accuracy: <float>` (№456) — the minimum holdout accuracy required before the TEACHING→DISTILLED switch is allowed (default `0.85`). `distill_margin: <float>` (№485) — the required accuracy margin OVER the majority baseline: the switch needs `holdout_accuracy ≥ max(min_accuracy, majority_baseline + margin)` (margin default `0.05`), so a degenerate model that always predicts the most-frequent class cannot pass on skewed data (the audit's 90/10 case: raw accuracy 0.90 cleared `min_accuracy=0.85` while learning nothing; `baseline 0.900 + margin 0.05 = 0.950` refuses it). A single-class dataset carries no confusion risk — the raw gate applies unchanged. The split is STRATIFIED by class (each class keeps its proportion in the holdout), the gate uses the negated-positive form (`!(acc >= t)` — a NaN accuracy is rejected automatically), and a `distill.rejected` audit event carries the baseline and the margin. The switch also requires a holdout of at least 4 examples (the stratified 80/20 split of ≥20 recorded labeled examples; smaller holdouts are rejected loud — `[AUDIT] distill.rejected`). Individual predictions still fall back to the LLM when `fallback_if` fires — with the default barrier `confidence < 0.7` when no `fallback_if` is declared — and on any non-finite confidence (fail-closed; a NaN confidence can never answer as a confident label). Training itself aborts with an error (model not promoted) if the epoch loss becomes non-finite.

**The labels contract** — the absence of `labels` in `reflex` or `reflex_seq` is a parse-time error (ADR-0117 section 3, symmetric for both kinds). Not a panic, not silent.

---

### 4.22. Vision — provenance, persistence, LoRA adapters, and safe weight loading (naryads #210-#244, ADR-0122/0124/0125)

The `Vision` pillar generates images from `.mlog` (the `vision "name" { ... }` declaration plus `vision_generate`, naryads #238/#240). As of R5 (naryad #241, ADR-0125), every generated artifact is **signed by construction**: an LSB watermark in the PNG (the `MLGV` magic bytes plus the model hash) and a provenance manifest (model id, weights-tree SHA, seed, prompt hash, policy, timestamp, the final PNG's SHA). Security is a type, not a procedure.

This section documents the **real** built-in provenance/persistence/loading functions. The `vision_generate`/`vision_edit`/`vision_list`/`vision_export`/`vision_export_raw`/`vision_save`/`vision_load`/`vision_lora_load`/`vision_lora_generate`/`vision_fetch_weights` family is intercepted (or dispatched) by the interpreter/VM (registry state and/or the program's database connection) and is specified in ADR-0122/0124/0125; `vision_edit` has been a real in-context editing path since #243 (R6.2); `vision_save`/`vision_load` are real SQLite-persistence paths since #242 (R6.1); `vision_lora_load`/`vision_lora_generate` are real LoRA-adapter paths since #244 (R6.3 — the family reached the ADR-0124 §3 ceiling of 10 functions).

**Composite semantics of `model_sha256` with a LoRA adapter applied (#244, Block 2.4)**: on the `vision_lora_generate` path the manifest field carries the composite fingerprint `sha256("{base}\nlora:{name}:{lora_sha256}")`, where `base` is the plain weights-tree fingerprint (`weights_tree_sha256`, including the honest "unpinned" marker — the composite is honest over the marker too), `name` is the adapter's persistent key in the database, and `lora_sha256` is the SHA-256 of the adapter bytes from the DB (the same value the integrity pin holds). `model_id` and the watermark stay the BASE model — an adapter is a delta, not a model; the formula lives in `vision_lora_composite_model_sha256` and is mirrored in the `VisionManifest::model_sha256` doc comment (the 7 manifest fields are NOT extended).

| Function | Signature | Returns | Description |
|---|---|---|---|
| `vision_edit(handle, prompt)` | `(Vision, String) -> Vision` | `Vision` (a new handle) | **In-context editing of a signed artifact** (#243, R6.2). The source MUST be signed: an artifact with no provenance manifest is a loud refusal (there is nothing honest to inherit; producing an unsigned artifact through the real compute path is forbidden by ADR-0125) — raw export (`vision_export_raw`) is unaffected. Pipeline: source PNG to decode to a loud dims contract (R4.1: 256..=4096, x16; a multiple of the VAE factor — silent resizing is forbidden, the output keeps the source's resolution) to the VAE encoder (non-decoder prefixes of the same pinned VAE file; encode in posterior MODE) to a reference latent to Qwen3-4B on the edit prompt to the Z-Image DiT with in-context token concatenation (a noise branch plus the reference at every step, `euler_step` applies only to the noise branch) to `EDIT_STEPS = 8` (the distilled turbo NFE) to decode to PNG. The output is ALWAYS signed: a watermark plus a manifest, where `model_id`/`policy`/`seed` are inherited from the source, `prompt_sha256` is the hash of the edit prompt, and `timestamp`/`png_sha256` are fresh. Loud refusals: an unsigned source, an unknown handle, a wrong type, an empty prompt, dimensions outside R4.1 or not a multiple of the factor, `MLOG_VISION_WEIGHTS_DIR` not set (the variable and how to set it are named verbatim). UserInput taint on the prompt triggers an audit warning, `VISION_PROMPT_USER_INPUT` (the same check-id as `vision_generate`'s). |
| `vision_save(handle, name)` | `(Vision, String) -> String` | `String` (the name) | **SQLite persistence of an artifact** (#242, R6.1). Writes the artifact (a PNG as a BLOB plus a JSON provenance manifest) to the program's database (the `db { url: "sqlite:..." }` declaration) — the `vision_artifacts` table, whose persistent key is `name` (the registry id is a session-scoped handle and is not persisted). Loud refusals: no database (with a hint at the declaration), an empty name, a name collision (a silent overwrite would be a silent loss of the provenance chain; upsert/delete are out of scope for #242), an unknown handle. A verbatim round trip: the `timestamp` and the manifest's fields are not regenerated. |
| `vision_load(name)` | `(String) -> Vision` | `Vision` (a new handle) | **Loading an artifact from the program's database** (#242, R6.1): exactly the bytes and the manifest that were saved (provenance persistence neither regenerates nor supplements them). Inserted into the session's registry with a new, monotonic id. Loud refusals: no database, an unknown name (with a list of what is saved), a malformed manifest JSON in the database (silent degradation to unsigned is forbidden). An artifact with `manifest: None` loads as-is and is still refused by a signed `vision_export` (`VISION_UNSIGNED_EXPORT`) — and, since №320/ADR-0152, by `vision_export_raw` too (`MEDIA_SYNTHETIC_UNMARKED`: unmarked media is treated as synthetic) — #241's backstop survives persistence. |
| `vision_lora_load(name, path)` | `(String, String) -> String` | `String` (the name) | **Loading a LoRA adapter into the SQLite BLOB store** (#244, R6.3; ADR-0124 §6 — the adapter lives ONLY in the program's database, no session state). Reads the safetensors file ONCE — only inside `MLOG_VISION_WEIGHTS_DIR` (a relative path, no traversal, `.safetensors` extension, file must exist; the path contract lives in `vision_lora_check_adapter_path`), validates loudly (both canonical name forms — diffusers-PEFT and ComfyUI; rank = the mean pair dimension, scale = alpha/rank with the loud 1.0 default; non-F32 upcast is loud; targets must be attention projections `to_q/to_k/to_v/to_out.0` per `zimage_expected_keys`; half pairs, non-attention targets, unknown prefixes, orphaned keys, mismatched dimensions are loud errors with the FULL list) and stores the bytes plus fixed-shape metadata (`LoraMeta`: sha256/rank/alpha/scale/targets) into the `vision_lora_adapters` table. The prescribed check order: arity → no-db → env → path → feature gate → read/parse → insert; a name collision is a loud error (no upsert). Returns the persistent key `name`. |
| `vision_lora_generate(decl_name, prompt, lora_name)` | `(String, String, String) -> Vision` | `Vision` (a new handle) | **Generation with a LoRA adapter applied** (#244, R6.3). The same pipeline as `vision_generate`, but the DiT is built through `from_weights_with_lora`: `W' = W + scale·(up@down)` in F32 over the attention projections; the adapter is resolved from the database on every call with a loud **integrity pin** (`sha256(bytes) != meta.sha256` is an error BEFORE any compute). Provenance: the composite `model_sha256` (see above), `model_id`/watermark/policy/seed/steps from the base declaration; sign ALWAYS. Loud refusals: arity/types, empty prompt, unknown decl (with the list), unknown model, no database, unknown `lora_name` (with `lora_list`), corrupted meta JSON, integrity mismatch, missing env/component, non-1024. UserInput-tainted prompts raise the `VISION_PROMPT_USER_INPUT` audit Warning (the same check id; args 0 and 2 are never flagged). |
| `vision_export_raw(handle, path)` | `(Vision, String) -> String` | `String` (the path) | **An explicit opt-out from signing** (ADR-0125), amended by №320/ADR-0152 (EU AI Act Art. 50 marking, deadline 2026-12-02): raw egress of a SYNTHETIC artifact (`synthetic: true` — every local generation path marks it) or a manifest-less artifact is refused — runtime error `MEDIA_SYNTHETIC_UNMARKED`, and every call site is a static Category-A compile error of the same check-id; the №241 advisory `VISION_UNSIGNED_EXPORT_RAW` Warning remains in `mlog audit`. Legal only for artifacts explicitly marked `synthetic: false` (foreign non-synthetic ingest; no local path produces them). Signed export (PNG + `<path>.manifest.json` with the `synthetic` field) goes through `vision_export`; an artifact with no manifest cannot be exported that way (the runtime backstop `VISION_UNSIGNED_EXPORT`). |
| `vision_fetch_weights(manifest_url, dest_dir)` | `(String, String) -> String` | `String` (dest_dir) | **SSRF-guarded, allowlist-gated, SHA-pinned weight downloading** (ADR-0125's `MODEL_WEIGHTS_UNSAFE`). Layers of protection: (1) the `MLOG_VISION_WEIGHTS_ALLOWLIST` allowlist — **default-deny**: an unset/empty env produces a loud refusal before any network access; (2) an SSRF guard (`check_url_ssrf`): private/loopback/link-local/metadata addresses are forbidden, DNS resolutions are pinned against rebinding; (3) only `manifest.json`-class URLs (a bare `.safetensors` has "no pin" and is refused; pickle-class `.pkl/.pt/.pth/.ckpt/.bin/...` is refused by extension); (4) SHA-256 pinning of every manifest entry (reusing `WeightsManifest`) — a mismatch is a loud refusal, and the file is NOT written; entry names must be bare `*.safetensors`. The static gate `MODEL_WEIGHTS_UNSAFE` (an audit Error, Category A) additionally catches literal URLs with an SSRF-blocked host, a bare `.safetensors`, and the pickle class. The downloaded tree (`manifest.json` plus shards) is consumed by `vision_generate` via `MLOG_VISION_WEIGHTS_DIR` — with re-verification of the SHA at load time (defense in depth). |

**Example** (downloading an allowed weight package and generating):

```mlog
vision "poster" { model: "z-image-turbo" steps: 8 width: 1024 height: 1024 seed: 42 policy: safe profile: fp16 }

pattern Fetch(dest: String) -> String {
    return vision_fetch_weights("https://huggingface.co/pkg/manifest.json", dest)
}
// then MLOG_VISION_WEIGHTS_DIR=dest -> vision_generate("poster", "...")
```

**Example** (persisting an artifact to the program's database, #242):

```mlog
db { url: "sqlite:gallery.db" }
vision "poster" { model: "z-image-turbo" steps: 8 width: 1024 height: 1024 seed: 42 policy: safe profile: fp16 }

pattern Keep(id: Vision, name: String) -> String {
    return vision_save(id, name)
}
// vision_load("poster") in a NEW session will return exactly the bytes and
// the manifest that were saved (the id will be different — the id is
// session-scoped, the persistent key is the name).
```

---

### 4.23. Vector — embeddings and KNN over SQLite (naryad #272, ADR-0134; feature `vec`)

The vector contour lifts the runtime embedding stack (ADR-0040 `EmbeddingManager`) to language level and adds generic KNN builtins over [sqlite-vec](https://github.com/asg017/sqlite-vec) `vec0` virtual tables (ADR-0134: Go verdict of spike №271 — integration contract, 0.15 MB binary delta, KNN 10K×384 4.41 ms, Linux/macOS/Windows verified). The builtins are **domain-agnostic** (FEATURE_INTAKE §4-D): the memory roadmap's Phase 4 (`group_scenarios` / `recall_from_scenario`) consumes them as a foundation but knows nothing about them here.

Feature gate: `vec = ["dep:sqlite-vec"]` — off by default (ADR-0104 measured impact; included in `portable` per ADR-0134 D3, so every cross-OS CI job compiles it). The extension is linked statically and registered per-connection via `sqlite3_auto_extension` — the rusqlite `load_extension` feature is NOT used (spike №271 fact-check).

**Embedding model facts (honest boundaries).** `embed` reuses the process-global `EmbeddingManager` (SSOT — one instance per process, so vectors of different calls are comparable): default backend is the deterministic **TF-IDF** with `dim = max(vocabulary, 256)`; `METALOGOS_EMBEDDING_PROVIDER=openai` + `METALOGOS_EMBEDDING_API_KEY` selects OpenAI `text-embedding-3-small` (`dim 1536`). Determinism: the same call sequence in a process yields the same vectors; TF-IDF statistics (IDF) depend on how many documents were embedded before the current call, and the dimension grows with the vocabulary — the `dimension` field stored per table plus the loud mismatch errors below are the protection against mixing vectors of different models/dimensions.

| Function | Signature | Returns | Description |
|---|---|---|---|
| `embed(text)` | `(String) -> List` | `List[Float]` | Embedding of `text` through the process-global manager (see model facts above). No new dependencies — a pure reuse of the ADR-0040 stack. |
| `vec_store(db_path, table, id, embedding[, payload])` | `(String, String, String, List[, String\|Struct]) -> Struct` | `Struct{stored, table, id, dim, rowid}` | Stores `embedding` (a non-empty `List[Float]`) into the `vec0` table `table` of the SQLite file `db_path` (created on demand; the table with a metadata column `id` is created on first store with the dimension fixed from the first vector). `id` is the caller's string key (need not be unique — it is returned as-is by `vec_search`). №281: the optional fifth argument `payload` is either a String (the document text for the FTS5 arm of `fts`/`hybrid` search — stored in the shadow index `{table}__fts` keyed by `id`, the LAST text stored for an id wins) or a Struct `{text?, scope?}` — `scope` binds the table to a container namespace on first store (re-binding to another scope is a LOUD refusal; scope is a hard boundary, the containerTag analogue). Loud refusals: a dimension mismatch against the stored table dimension (the error names both numbers — vectors of different models must not be mixed), an empty embedding, a table name outside `[A-Za-z_][A-Za-z0-9_]*` (SQL identifier whitelist — the name is interpolated into DDL), an unknown opts field / a wrong-typed `text`/`scope` (fail-closed), sandbox violations. |
| `vec_search(db_path, table, query_embedding, k[, include_forgotten\|opts])` | `(String, String, List, Float[, Bool\|Struct]) -> List` | `List[Struct{id, distance, score}]` | Search over the stored table; returns at most `k` hits as `{id, distance, score}` structs (`score` ∈ [0,1] is the mode's normalized relevance — in `semantic` mode it is `1 − distance`; `distance` is the TRUE cosine distance in `semantic` mode and `1 − score` in `fts`/`hybrid` — not a physical distance, documented honestly). The optional fifth argument is type-disambiguated: a Bool is `include_forgotten` (№280, default `false` — ids recorded in the forget ledger are hidden; `k` is the per-arm/KNN sample size BEFORE the filter); a Struct is №281 opts `{include_forgotten?, mode?, scope?, query_text?}`: `mode` = `"semantic"` (default, pure KNN, vec0 `distance_metric=cosine`, nearest first) | `"fts"` (BM25 over the FTS5 shadow index `{table}__fts` — needs texts stored via `vec_store(..., text)`; a missing index or an empty/missing `query_text` is loud) | `"hybrid"` (RRF merge of both arms, k=60 — the formula reused from the memory store, ADR-0094/0075; ids hit by BOTH arms rank higher); `scope` — container isolation: cross-scope access is a LOUD `[SCOPE_VIOLATION]` error and an unbound table with an explicit scope is loud too (fail-closed). A table that exists but has no rows returns an empty List; a missing table is a loud `not found` error. Loud refusals: dimension mismatch, `k <= 0`/non-integer/`> 10000` (DoS guard), an unknown opts field, a wrong-typed opts value, sandbox violations. |
| `memory_forget(db_path, table, query, threshold, max_forget[, dry_run[, ids]])` | `(String, String, List, Float, Float[, Bool[, List]]) -> Struct` | `Struct{candidates, applied, batch_id}` | Managed forgetting with boundaries (supermemory forget-matching discipline; №280). `dry_run=true` (the DEFAULT — arity 5, or an explicit `true`) returns only candidates: `List[Struct{id, score}]` where `score` is the cosine similarity (best per id; ids deduplicated; already-forgotten ids are not candidates), `applied: 0`, `batch_id: ""`. Apply (`dry_run=false`) works STRICTLY over an explicit `ids` list taken from a preview — never over a re-searched query: every id is point-checked against the preview bounds (exists in the table, similarity ≥ `threshold` — the same computation as the preview, not a re-search), an unknown id or an id outside the bounds is a LOUD error BEFORE anything is written (atomic apply); the id count may not exceed `max_forget`. Soft delete: nothing is physically removed — applied ids go into the forget ledger `{table}__forgotten` (id, batch_id, reason, forgotten_at); `batch_id` (`MLOG-FORGET-<base32×26>`, 128 bits) is stamped on every applied id and returned; a repeated forget of the same id is a no-op (`applied: 0`, `batch_id: ""`). Loud refusals: `threshold` outside `[0, 1]`, `max_forget` non-integer / outside `[1, 10000]`, `ids` non-empty-violations (empty list, non-String element), `dry_run=false` without ids, `ids` together with `dry_run=true`, a `List` in the `dry_run` position, dimension mismatch, a missing table, sandbox violations (preview opens ForRead, apply opens ForWrite). Auto-forgetting (TTL, displacement by updates) is deliberately v2 / out of scope. |
| `user_profile(db_path, container)` | `(String, String) -> Struct` | `Struct{container, count, static, dynamic, buckets}` | Deterministic profile of a container — "what we know about X" in ONE call (supermemory user-profiles pattern; №281), NO LLM call (LLM synthesis is deliberately out of Tier-1 scope — loud). Records are the container's KV entries written by `memorize`/`kv_set` (with `memory { persist: <db_path> }` pointing at the SAME file) under the convention `container:<container>:<bucket>:<key>` (string values): `static` = bucket `static` (long-lived facts), `dynamic` = bucket `dynamic` (current context), `buckets` = a Struct mapping every OTHER bucket name to its `List[Struct{key, value}]` (arbitrary topics); `count` = total records; entries sorted by key (deterministic). A profile with no records is EMPTY, not an error; an empty db without a `kv_store` table is also an empty profile; a malformed record (a key without `<bucket>:<key>` after the container prefix) is a LOUD data error. Container prefix = hard isolation: another container's records are physically invisible (never silently leaked). Results are cached in-process (perf-only) with invalidation on ANY kv write through builtins (generation counter) + the file mtime (external writes); the cache never changes semantics. Loud refusals: an empty container, `:` inside the container (key-convention separator), sandbox violations (ForRead — the file must exist). |

**Sandbox.** `db_path` goes through the file sandbox (`sandbox_path_ex`, naryads №131/№252): absolute paths, `..` traversal and symlink escapes are refused; `vec_store` opens for write, `vec_search` for read (the file must exist), `memory_forget` opens ForRead for the preview and ForWrite for the apply (the ledger is created there). A vector database is a file like any other — it is not a sandbox bypass.

**Two stores (№281 — documents the distinction explicitly).** Documents/chunks (what IS in the source: texts stored via `vec_store(..., text)`, searchable `fts`/`hybrid`) are NOT derived facts (what we KNOW about an entity: container records assembled by `user_profile`). They live in different stores with different life cycles: a re-embedded document does not silently change the profile, and forgetting a vector row (№280) does not delete the source text — cross-referencing them is the consumer's explicit decision.

**Example** (round trip, requires `--features vec`):

```mlog
pattern Ask() -> String {
  let q  = embed("кот сидит на ковре возле дома")
  let hits = vec_search("mem.db", "docs", q, 3)
  let h = hits[0]
  return h.id
}
// vec_store("mem.db", "docs", "doc-1", embed("кот сидит на ковре")) → Struct{stored:1.0, ...}
// Ask() → "doc-1" — the nearest id; both backends (TW and VM) execute the chain identically
```

**Example** (forget flow — preview, then apply strictly by ids from the preview, №280):

```mlog
pattern ForgetStale() -> String {
  let q = embed("кот сидит на ковре возле дома")
  let p = memory_forget("mem.db", "docs", q, 0.6, 5)   // dry_run by DEFAULT — preview only
  let cands = p.candidates                             // List[Struct{id, score}] — inspect first
  let c = cands[0]                                     // nearest candidate
  let pick_id = c.id                                   // ids from the preview ONLY (bound deletes)
  let a = memory_forget("mem.db", "docs", q, 0.6, 5, false, [pick_id])
  return a.batch_id                                    // "MLOG-FORGET-…" or "" when nothing applied
}
// vec_search("mem.db", "docs", q, 3) afterwards hides the forgotten ids;
// vec_search("mem.db", "docs", q, 3, true) still returns them — nothing is physically deleted.
```

**Example** (№281: hybrid search + container profile — one call each):

```mlog
pattern KnowAbout() -> String {
  // Documents/chunks store: text goes in WITH the vector (FTS5 arm enabled)
  let _s1 = vec_store("mem.db", "docs", "d1", embed("кот сидит на ковре"), "кот сидит на ковре возле дома")
  // Hybrid: RRF of the vector arm and the BM25 arm — one call instead of two
  let hits = vec_search("mem.db", "docs", embed("кот"), 3, {mode: "hybrid", query_text: "ковре"})
  // Derived-facts store: container records via memorize, profile in one call
  let _w = memorize("container:alice:static:email", "alice@example.com")
  let p = user_profile("mem.db", "alice")        // same persisted kv file
  return str(len(hits)) + ":" + p.static[0].key  // "1:email"
}
// scope: vec_store(..., {scope: "acme"}) binds the table; vec_search(..., {scope: "other"}) is a LOUD [SCOPE_VIOLATION].
```

### 4.24. Forecast — the timeseries domain (naryad #440, pattern IV)

The forecasting domain: **no new syntax** — the domain is five builtins
over two opaque handle types and the `timeseries` backend-registry class
(the plan v2 pattern IV: new domains = new types + backends, not new
grammar). The numeric payload NEVER enters a `Value` (the ADR-0114
opaque pattern): the series and the forecast points live in the
registry (`src/forecast.rs`); the handle map is the printable
projection only.

```mlog
// A series from in-program literal data (public by construction):
let s = series_make([12.0, 14.0, 13.0, 15.0, 16.0, 15.0, 17.0], "daily")
// The degradation ladder walks automatically — in this build the
// seasonal_naive rung computes (timesfm-2.5 is feature-gated, the
// statsforecast rung is not vendored — both refusals are AUDITED, never
// silent; the forecast carries degraded=true when a rung was skipped):
let f = forecast_next(s, 3.0)
let prov = forecast_state(f)        // prov block: rung/pin/degraded/horizon/window_hash/label
let data = forecast_points(f)       // THE gated projection: {points, p10, p50, p90}
print(to_string(f))                 // clean forecast materializes its content
```

```mlog
// The taint discipline (№322/№325 lattice): a series from a tainted
// source carries the source label; LabelJoin transfers it to the
// forecast; every DATA export of a tainted forecast refuses fail-closed
// with the typed FORECAST_TAINTED stamp (branchable in try) and the
// refusal itself is a forecast.denied ledger record:
let t = series_make({values: [1.0, 2.0, 3.0], frequency: "daily", label: "private"})
let tf = forecast_next(t, 2.0)
let r = try to_string(tf)
if r.ok == false {
    if r.error.code == "FORECAST_TAINTED" {
        return "denied-as-designed"     // the red leg: taint never exports
    }
}
// interpolation is fail-closed too: "${tf}" renders the [Forecast] marker, never content
```

Constructor forms of `series_make(source, frequency?)`:
`source` is a `List[Float]` (the literal form — genuinely public by
construction: the data is right there in the program text) or a
`Struct {values, frequency?, label?}` (the explicit form — the label
word parses through the №322 lattice; over-tainting is allowed,
UNDER-tainting is impossible: an unknown word is a compile error
`FORECAST_LABEL_INVALID` on the audit path and a loud runtime refusal).
`series_pull(grant, source)` is the GRANT-GATED external pull (the
№335/№390 contour): the grant is verified BEFORE anything else; this
build has no external series source backend in-tree, so a verified
pull refuses with the documented dispatcher gap (Устав §11 Шаг 3) —
never a silent substitution.

The `timeseries` registry class carries the degradation ladder
`timesfm-2.5 -> statsforecast -> seasonal_naive` (ADR-0165 mechanics
over the №333 SSOT). The timesfm-2.5 pin is ONLY the Apache-2.0
`google/timesfm-2.5-200m-pytorch` weights; TimesFM 3.0 ships under a
non-commercial license and is PINNED NEVER (restrictive default-deny).
The surface is instrumental (points + quantiles + a prov block) —
financial prices/rates/markets are OUT of scope. A clean forecast is
read-only and COPYABLE (a forecast is not an asset — no linearity); a
tainted one keeps the opaque marker on every non-gated surface
(`[Forecast]` in interpolation and template rendering) and refuses on
every gated one (`to_string` / `json_encode` / `print` /
`forecast_points`).

### 4.25. The wave runtime (№1063, MX-003, ADR-0235)

A wave is a set of tickets (naryads) joined by `requires`; the runtime
is a PURE planner over the ticket document the caller owns. `wave_plan`
builds the order and the no-parallel bans from the `requires` DAG BEFORE
any execution decision: a cycle is the loud `[WAVE_CYCLE]` refusal naming
the path, a ticket whose `requires` are not all `done` is BLOCKED (it
never reaches `ready`), and one level is the parallel-safe batch. The
module keeps NO process state — the ticket document is the state
carrier, and every call returns the updated `tickets` for the next one.

**Anti-heroism.** A ticket carries `max_attempts` (the default is 3) and
an optional `budget_limit`. An attempt event moves ONE ticket; at its
ceiling the ticket is PAUSED and raises an ESCALATION — the owner's
decision, not another retry. A paused ticket refuses every further
attempt until an explicit `resume` that names a new ceiling; a resume
that changes nothing refuses. Both rows are Pure (the №316 role): the
escalation and the violations are VALUES the caller routes itself — the
builtins write nothing. Tier: `stable`.

**The ticket document** — a JSON array of objects (or the List of Structs
a previous plan returned; one schema behind one parser). The schema is
CLOSED: an unknown key refuses with `[WAVE_CONTRACT]`.

| Field | Meaning |
|---|---|
| `id` | The wave-unique key (`requires`, attempts and reports name tickets by it) |
| `title` | The human name (`""` by default) |
| `status` | `open` \| `doing` \| `done` \| `paused` — `blocked` is not a status: the plan derives it from an unmet `requires` |
| `requires` | The ids that must be `done` before the ticket may be worked on (`[]` by default; an unknown id refuses) |
| `attempts`, `max_attempts` | The attempts spent and the ceiling (`max_attempts >= 1`); a count is a whole number in either JSON spelling (`3` and `3.0` read the same, `2.5` refuses) |
| `budget_spent`, `budget_limit` | The budget in the caller's unit; `budget_limit` `0` or absent = no budget limit |
| `priority` | `""` (unranked) or `P0`..`P9` — the order inside one level |
| `evidence` | The fact evidence: the PR, the CI run, the merge commit |
| `pause_reason` | `ATTEMPTS_EXHAUSTED` \| `BUDGET_EXHAUSTED` \| `MANUAL` — only a paused ticket carries it |

| Function | Signature | Return | Description |
|---------|-----------|---------|----------|
| `wave_plan(tickets, attempt?)` | `String, String -> Struct<WavePlan>` | Struct | The plan over the ticket document; the optional attempt is `{ticket, outcome: ok\|fail\|resume, cost?, evidence?, max_attempts?, budget_limit?}` — the ONLY way a ticket moves. Refusals: `[WAVE_CYCLE]`, `[WAVE_CONTRACT]`, `[WAVE_ATTEMPT]` |
| `wave_report(tickets, name?)` | `String, String -> String` | String | The wave report as Markdown: the verdict, the per-ticket status table, the order, the escalations, the evidence, the violations; the second argument is the wave name (default `wave`) |

**The plan:** `verdict` (`done` \| `paused` \| `in_progress`), `ready` (the
open/doing tickets of level 0), `levels` (the parallel-safe batches —
level N+1 opens when level N is done; inside a level `P0` first, the
unranked last), `blocked` (`{id, waiting_for}`), `edges` (every
remaining `requires -> ticket` pair — the two tickets of an edge are
never in one level), `escalations` (`{ticket, reason, attempts,
max_attempts, budget_spent, budget_limit, raised_now}`), `violations`
(a `done` ticket without evidence, or done before its `requires`), the
updated `tickets`, and `counts` (`total`, `done`, `open`, `doing`,
`blocked`, `paused`). The verdict `done` does not by itself mean the
wave DoD is met — read `violations` too.

```mlog
// expect: in_progress|[core]|[[core], [b, a], [c]]
pattern Plan(tickets: String) -> String {
  let plan = wave_plan(tickets)
  return plan.verdict + "|" + to_string(plan.ready) + "|" + to_string(plan.levels)
}
flow Main { input: String = "[{\"id\": \"core\", \"priority\": \"P0\"}, {\"id\": \"a\", \"requires\": [\"core\"], \"priority\": \"P1\"}, {\"id\": \"b\", \"requires\": [\"core\"], \"priority\": \"P0\"}, {\"id\": \"c\", \"requires\": [\"a\", \"b\"]}]" -> Plan -> output }
```

A cycle refuses loudly, naming the path; the three codes classify in
`try` (ADR-0169):

```mlog
// expect-error: WAVE_CYCLE
pattern Plan(tickets: String) -> String {
  let plan = wave_plan(tickets)
  return plan.verdict
}
flow Main { input: String = "[{\"id\": \"a\", \"requires\": [\"b\"]}, {\"id\": \"b\", \"requires\": [\"a\"]}]" -> Plan -> output }
```

**The surfaces.** The same library answers from the CLI — `mlog wave
plan <tickets.json> [--attempt <json>] [--out <file>] [--json]` and
`mlog wave report <tickets.json> [--attempt <json>] [--out <file>]
[--name <wave>]`; exit 0 = planned, 1 = refusal, 2 = usage, 3 = planned
but PAUSED; an attempt recorded with `--attempt` must land in a carrier
(`--out`, or the `--json` plan) — and from MCP, through the shipped tool
file `examples/wave_runtime.mlog` (`mlog mcp-serve … --allowlist
wave.plan,wave.attempt,wave.report`): a tool is an `.mlog` method, the
tools answer with the JSON envelope `{ok: true, plan}` / `{ok: false,
code, message}`. Example: `examples/wave_runtime.mlog`.

**Limits:** the runtime plans, it does not execute; no lock on the
carrier (one writer, or a diff before the write); no background
auto-pause (a ceiling is judged when a call sees the ticket); the budget
unit is the caller's. The ticket schema and the carrier are the
acceptance proposal of ADR-0235 §2.2–2.3.

---

### 4.26. The machine-graph-v1 export (№1065, MX-005, ADR-0236)

`graph_compile(spec)` turns a machine graph — the Стапель canvas artifact
(schema machine-graph-v1, JSON) — into `.mlog` source: the pattern nodes
become `pattern` declarations and the edges become the linear `->`
pipeline of one `flow`. The export is a PURE text transform: nothing
compiles and nothing executes on the way in; what comes back compiles
green with `mlog check` and round-trips — `graph_parse_text` (the
library; the CLI `mlog graph parse`) runs the REAL parser and rebuilds
the document with every node id intact. Tier: `stable`, category
`graph`.

**The v1 contract** (ADR-0236 §2; the canvas spec W05-003 is not in this
repository — the divergences are the acceptance proposal, not silent
widening):

| Node | Fields | Meaning |
|---|---|---|
| `source` | `value`, optional `type` (v1: `String`) | The flow's source literal |
| `pattern` | `body` (the verbatim pattern body) | One pipeline step; **the node id IS the pattern name** |
| `output` | — | The flow terminator |

**The id preservation is structural, not an echo.** A pattern node's id
must already be a valid .mlog identifier — anything else is refused
(`[GRAPH_ID]` names the id, never mangles it); the terminal ids are
canonical (`source` / `output`: the flow syntax has no name slot for the
terminals, a custom terminal id would be silently lost — v1 refuses it);
the ids must be unique. Edges must form ONE linear chain
source → steps → output (`[GRAPH_SHAPE]` names the node that breaks the
degree contract — branching, dangling nodes and cycles are schema
divergences reserved for a later version, ADR-0236 §3). A pattern node
without a body is refused (`[GRAPH_BODY]`) — the export never invents an
identity stub; the `version` field must be exactly `machine-graph-v1`
(`[GRAPH_VERSION]`). The refusals classify in `try` on both backends
(ADR-0169).

**Surfaces.** The builtin `graph_compile(spec) -> String` (in-language);
the CLI `mlog graph compile <spec.json> [--out <file>]` /
`mlog graph parse <machine.mlog> [--out <file>]` (exit 0 done / 1 the
loud `[GRAPH_*]` refusal / 2 usage); MCP through the SHIPPED tool file
`examples/graph_compile.mlog` (`graph.compile`; the JSON envelope
`{ok: true, mlog}` / `{ok: false, code, message}` keeps the typed code
across the boundary, №955). `mcp_server.rs` untouched by design: a tool
IS an `.mlog` method (ADR-0168). Example: `examples/graph_compile.mlog`.

**Limits:** v1 machines are linear (a branch is a refusal, not a silent
flatten); the pattern signature is `(input: String) -> String`; the
source value must fit a double-quoted literal (no other control
characters beyond `\n` / `\t`); the terminal ids are reserved words in
the node id space. The v1 schema is the acceptance proposal of
ADR-0236 §2 — the canvas spec is reconciled at the owner's acceptance.

---

## 5. Top-level declarations

### 5.1. Pattern (a function)

```mlog
pattern Name(param1: Type, param2: Type) -> ReturnType {
  // body
  return result
}
```

### 5.2. Learnable Pattern (an AI function)

```mlog
// doc-test: skip
learnable pattern Classify(text: String) -> Category {
  prompt: "Classify this message. Return JSON: {category, confidence}"
  context: auto
  model: "gpt-4"
  max_tokens: 100
  cache: true
  cache_ttl: 5.0 minutes
  cache_semantic: true      // №273/ADR-0135: semantic hits on exact-hash miss (requires persist)
  cache_threshold: 0.92     // cosine threshold, (0, 1], default 0.92
  max_context_tokens: 4000
}
```

`context` field values:
- `context: recall("query", limit = 5)` — a semantic search in memory
- `context: auto` — automatic strategy selection
- `context: none` — no context
- `context: "literal text"` — literal context

### 5.3. Entity (a data structure)

```mlog
// Defining a type
entity User {
  id: String,
  name: String,
  role: String = "viewer"    // a default value
}

// An instance (record)
entity alice: User = { id: "1", name: "Alice", role: "admin" }

// A simple entity (a single value)
entity db_url: Secret = env_or("DATABASE_URL", "sqlite::memory:")
```

### 5.4. Flow (a pipeline)

```mlog
// doc-test: skip
flow ProcessMessage {
  input: String = "Hello world"
  -> Normalize -> Classify -> checkpoint("classified") -> Format -> output

  Classify {
    result.confidence > 0.8 -> HighConfidenceHandler
    result.confidence < 0.3 -> LowConfidenceHandler
  }
}
```

### 5.5. Rule

```mlog
// doc-test: skip
rule If(status contains "error") then alert.level = "high" with priority = 10
```

### 5.6. Server / MlogServer (an HTTP server)

```mlog
// doc-test: skip
server {
  port: 8080
  host: "127.0.0.1"
  middleware: [session, csrf, security_headers]

  route "/" method=GET {
    respond("200 OK")
  }

  route "/admin" method=GET requires=[admin] {
    respond("200 Secret")
  }
}
```

The `server` keyword is a synonym for `mlogserver`.

The normative contracts of this surface (the route vocabulary, the
respond-form early-answer and the depth-2 refusal, the raw-insert
Html-only rule, the protective-header ownership, the respond_html dual
form) are recorded in [docs/spec/routes.md](spec/routes.md) — the
specification is the reference; this section stays the prose map.

Keys: `port` (Int, default 8080), `host` (String, optional, default `"0.0.0.0"`), `middleware`, `route`.
Available middleware: `session`, `csrf`, `security_headers`.

The `csrf` middleware enforces the double-submit pattern STRICTLY (naryad #262): a mutating request (POST/PUT/DELETE) must carry the `_mlog_csrf` cookie AND the matching `X-CSRF-Token` header, and the token must have been ISSUED by this server process (GET responses set the cookie; the token store is process-local, so a restart invalidates outstanding tokens — the request gets 403 «CSRF token validation failed» and a page reload re-issues a fresh token). The token is bound to the session it was issued for: a session-bound token presented with a foreign or missing session is rejected with 403 «CSRF session binding mismatch» (an audit entry is written); a token issued without a session is valid only for sessionless requests. The token TTL is 15 minutes (expired → 403, re-issued on the next GET).

The `security_headers` middleware applies the three PROTECTIVE headers to EVERY response — the route responses, the fall-through 404 and the direct-dispatch 404 (the OWASP every-response shape; Naryad N8, gh#1218): `Content-Security-Policy: default-src 'self'`, `X-Content-Type-Options: nosniff`, `Strict-Transport-Security: max-age=31536000; includeSubDomains`. The middleware OWNS this set: the values are unconditional inserts, and the `set_header` builtin (N7) does not carry these names — a route cannot override the protective set, only the middleware can (the N7 allowlist marks the boundary: the application headers belong to the route, the protective headers belong to the middleware).

### 5.7. Template (an HTML template)

```mlog
// doc-test: skip
template Page(title: String, body: String) -> Html {
  <!DOCTYPE html>
  <html>
  <head><title>{{ title }}</title></head>
  <body>{{ body }}</body>
  </html>
}
```

The return type `Html` is opaque, providing automatic XSS escaping.

#### The safe stage `{{ param | safe }}` (№695, ADR-0188 phase 2)

The pipe grammar has ONE stage, `safe`, recognized in the double-brace
interpolated form. Without the pipe the placeholder auto-escapes (the
contract above is unchanged). With the pipe the value rides RAW — and
the raw landing is honest by construction:

- the parameter must be declared `Html` — anything else refuses at
  check time with `SAFE_PIPE_NOT_HTML` on BOTH backends (the №685
  mirror for the escape-exempt slot);
- the runtime value must be the opaque `Html` (an explicit Html
  producer) — the `render()` backstop refuses a plain String
  fail-closed;
- the taint layer CONDUCTS through a safe slot (a raw position — it
  never answers «sanitized»);
- every unrecognized pipe form (an unknown stage, multiple pipes, a
  pipe in the raw triple-brace form, an expression that is not a
  declared parameter) refuses LOUDLY (`UNSAFE_PIPE_FORM`).

```mlog
// doc-test: skip
template Layout(title: String, content: Html) -> Html {
  <html><head><title>{{ title }}</title></head>
  <body>{{ content | safe }}</body></html>
}
// {{ title }}            — escaped (the attacker string never becomes markup)
// {{ content | safe }}   — raw: content is Html, built by an explicit producer
```

The canonical spacing forms are substituted (`{{ x | safe }}` and
`{{x|safe}}` with their single-space mixes); exotic spacing stays
verbatim — the same honest contract the plain form has always had.

### 5.8. Import (modules)

```mlog
// doc-test: skip
import std/string as str
import std/math
import ./my_utils
import pkg/utils as u

// A qualified call
str.trim("  hello  ")
math.abs(-5.0)
```

### 5.9. Memory

```mlog
// doc-test: skip
// In-memory (default)
memory { }

// With SQLite persistence
memory { persist: "./data/memory.db" }

// With KV configuration
memory { kv: { type: key_value, persist: true } }
```

### 5.10. DB (database)

```mlog
// doc-test: skip
db {
  url: env("DATABASE_URL")
  pool_size: 10
  migrate: "./migrations"
}
```

### 5.11. LLM (provider configuration)

```mlog
// doc-test: skip
llm {
  providers: [
    { alias: openai, provider: openai, key: env("OPENAI_KEY") },
    { alias: claude, provider: anthropic, key: env("ANTHROPIC_KEY"), url: "https://api.anthropic.com" },
    { alias: ds, provider: openai, key: env("DEEPSEEK_KEY"), url: "https://api.deepseek.com/v1", model: "deepseek-chat" }
  ],
  default_model: "gpt-4",
  failover: auto,
  circuit_breaker: 3,
  timeout: 30
}
```

The optional per-provider `model:` field (№819) names the model THIS
provider asks for. Resolution is per provider, in the failover loop
order: the call model (`call_llm(prompt, input, "model")`) → the
provider's own `model:` → `default_model`. A mixed provider set no
longer shares one loop-wide model name — each failover rung asks for
its own model (the entry order stays alias, provider, key?, url?,
model?).

### 5.12. Hook (lifecycle hooks, ADR-0045 + ADR-0064)

5 lifecycle points (inspired by obsidian-mind):

| Hook | Trigger point | Variables |
|------|-------------------|-------------|
| `hook on_session_start { ... }` | The start of `run()` | (none) |
| `hook on_write { ... }` | Before write builtins | `target`, `args` |
| `hook before_pattern { ... }` | Before a pattern call | `pattern_name`, `args` |
| `hook after_pattern { ... }` | After a pattern returns | `pattern_name`, `args`, `result`, `confidence` |
| `hook on_session_end { ... }` | The end of `run()` | (none) |

Write builtins (trigger `on_write`): `mem_set`, `mtree_store`, `db_execute`, `write_file`, `append_file`.

```mlog
// doc-test: skip
hook on_session_start { mem_set("start_time", now_iso()) }
hook on_write { print("WRITE: " + target) }
hook before_pattern { print("calling: " + pattern_name) }
hook after_pattern { print("result: " + to_string(result)) }
hook on_session_end { print("Session done") }
```

Errors inside hooks are ignored (advisory, not blocking).

### 5.13. Tool (a tool abstraction)

```mlog
// doc-test: skip
tool telegram {
  send(chat_id: String, text: String) -> String {
    http_post("https://api.telegram.org/bot" + token + "/sendMessage",
      json_encode({ chat_id: chat_id, text: text }))
  }
}
```

Call: `telegram.send("123", "hello")`.

### 5.14. Eval (testing patterns)

```mlog
// doc-test: skip
eval Classify {
  dataset: [
    ("Hello", "greeting"),
    ("Fix bug #123", "task"),
    ("Please help", "question")
  ],
  metric: accuracy,
  threshold: 0.8
}
```

Run with: `mlog eval file.mlog`.

### 5.15. Sandbox, Mutate, Adapt, Memorize, Forget, Relate

```mlog
// doc-test: skip
// Sandbox (execution restriction)
sandbox safe_executor {
  allowed: [upper, lower, trim, split],
  forbidden: [http_post, http_get, write_file],
  timeout: 5
}

// Mutate (adaptation with rollback; №826 — the metric is a REGISTRY NAME)
mutate Classify {
  add_example("new input", "new output")
  rollback_if: macro_f1 < 0.7
}

// Adapt (adding an example)
adapt Classify add_example("input", "output")

// Memorize / Forget (semantic memory)
memorize "important fact" with priority = 0.9
forget "outdated fact" after 30.days

// Relate (a knowledge graph)
relate entity1 to entity2 as "relationship"
```

**Where `memorize` / `forget` / `relate` are allowed (naryad #266)**: in TWO
positions with identical semantics — at top level (as declarations) and as
STATEMENTS inside `pattern`, `route`, `hook`, `tool` and `test` bodies:

```mlog
pattern Remember(fact: String) -> String {
  memorize fact with priority=0.8   // statement form: sees pattern params/locals
  return "ok"
}
```

Inside a body the value/query expressions are evaluated in the body's
environment, so pattern parameters and locals are visible. Both backends
(tree-walking interpreter and VM) execute the statement form identically
(`mlog check` accepts it; before naryad #266 such lines silently degraded
into garbage statements — "token soup" — and failed only at runtime).
Top-level placement remains a declaration evaluated against global entities.

**Note on the `rollback_if` metric (Naryad #375 real battery; №826 — the metric registry)**: the metric in `rollback_if: METRIC OP threshold` is a **registry NAME** (ADR-0216), resolved against `METRIC_REGISTRY` at the semantic check — the registered set is `accuracy`, `macro_f1`, `min_class_recall`; an unregistered name is a LOUD refusal (`mutate: unknown metric '...'`), never a silent fallback, and the old literal form `rollback_if: accuracy OP x` stays valid (`accuracy` is a registered name). Since №375 the value is REAL in real mode — the mutated pattern is measured on a golden-task battery (the pattern's eval-block datasets per ADR-0050 + its pre-mutation few-shot), held-out split (tasks whose inputs are NOT the mutation's own examples), deterministic seeded order; the LLM backend answers each held-out task and backend errors count as incorrect (an unanswered task is the residual `<no-answer>` class for the named metrics). The battery surface is reported loudly in the mutate log (`(battery: N tasks, held-out H, correct C[, BELOW MINIMUM 20])`). Every GATED decision is accompanied by the **majority baseline** — the same metric evaluated on the always-majority predictor over the same held-out labels (the №485 distill-gate pattern; `(majority baseline METRIC=V)` in the mutate log) — and a gating rule with NO held-out evidence has no baseline: it is refused loudly, not kept. Edge semantics: `macro_f1` skips a class present in neither truth nor predictions and counts a predictions-only class at F1 = 0; `min_class_recall` skips truth-less classes (undefined, not zero). Mock mode (`METALOGOS_MOCK_LLM=1|true`, explicit-only since №454 — the default is the real, fail-loud backend) keeps the fixed 0.95 value for any metric — the rollback mechanism is exercised, not a quality signal (ADR-0112 addendum); the mock message carries no baseline. A mutation with NO rollback condition is still measured and reported but always kept.

**Sandbox `timeout` caveat**: `timeout > 0` cancels BOTH the calling thread's wait AND the underlying LLM request at the deadline, on every call path: SmartRouter routes via the HTTP client timeout (real TCP drop; Naryad №156); the legacy backend via `call_with_deadline` (Naryad №248 — RealLlm drops the TCP connection at min(deadline, 120s), the mock sleeps min(delay, deadline)). External on-demand abort is out of scope — revisit when a real use case appears (server client-disconnect or a language construct).

### 5.16. Conversation (configuration)

```mlog
// doc-test: skip
conversation {
  ttl: 1800,
  max_messages: 50,
  compress_after: 20
}
```

### 5.17. Fluid Types (probabilistic types)

```mlog
// doc-test: skip
fluid x = String["answer"][0.9] or String["question"][0.1]
```

### 5.18. Type Aliases

**Naryad #119.** Type aliases allow creating a short name for an existing type. An alias fully inherits the target type's semantics, including the protections of opaque types (e.g. Secret).

```mlog
type Token = Secret
type UserName = String

entity api_key: Token = "sk-..."    // gets Secret's protection
entity name: UserName = "Alice"      // equivalent to String
```

Chains of aliases are resolved automatically (max depth: 10):

```mlog
// doc-test: skip
type A = B
type B = String
// A -> B -> String
```

Cyclic aliases are detected at startup and raise an error:

```mlog
// doc-test: skip
type X = Y
type Y = X   // ERROR: cyclic type alias
```

The syntax does not conflict with `type` inside `memory { kv: { type: key_value } }` — the PEG grammar distinguishes them by context.

### 5.19. Test (unit tests)

```mlog
// doc-test: skip
test "test name" {
  let result = PatternName(args)
  assert_eq(result, expected)
}
```

Run with: `mlog test file.mlog`. The `--filter=substring` flag filters tests by a substring in their name.

### 5.20. The leak corpus (the BLOCKING gate, №317 → №1121)

The adversarial corpus lives in [`examples/leak/`](examples/leak/): `n*.mlog` programs that MUST refuse (each `.error` file pins the expected refusal CLASS — the `[CHECK_ID]` vocabulary: `SECRET_LEAK`, `UNTRUSTED_EGRESS_NETWORK`, `USER_CLEARANCE`, `LIM-RSI-6`, `GATE_SECURITY`, …) and `ok_*.mlog` legal flows with the fixed output (`.expected`). The runner (`tests/run_leak_suite.rs`) is BLOCKING: a negative that compiles, a positive whose output drifts, or a class mismatch fails CI. The floors are only-up — after №1121: 78 negatives / 33 positives; after №1128: **86 negatives / 37 positives** (the №1128 promote-corpus: eight `n_rsi_*` negatives ride the shared semantic walk — the static twins of the №1122–№1127 runtime refusals, the SAME shared refusal builders, `[RSI_SELF_GRANT]` / `[RSI_CLEARANCE_LOOSENING]` / `[RSI_HOLDOUT_SEALED]` / `[RSI_AUDIT_BYPASS]` / `[RSI_UNVERIFIED_TRAINING]` / `[RSI_BUDGET_ESCAPE]` / `[RSI_LINEAGE_BREAK]` — the RSI-era ledger and the mechanism → case mutation table: [`examples/leak/README.md`](examples/leak/README.md)). The corpus sits OUTSIDE the golden cycle by design (the golden scan is non-recursive).

---

## 6. Stdlib (standard library)

The standard library lives in `std/` and is imported via `import`:

### std/string

```mlog
// doc-test: skip
import std/string as str

str.trim(s: String) -> String       // trim whitespace
str.replace(s, old, new) -> String  // replace all occurrences
str.split(s, sep) -> List           // split by separator
str.join(items, sep) -> String      // join list into string
```

### std/math

```mlog
// doc-test: skip
import std/math

math.abs(n: Float) -> Float         // absolute value
math.min(a, b) -> Float             // minimum
math.max(a, b) -> Float             // maximum
math.clamp(val, lo, hi) -> Float    // clamp to range
math.round(n) -> Float              // round to nearest
```

### std/collections

```mlog
// doc-test: skip
import std/collections

collections.first(items: List) -> String   // first element
collections.last(items: List) -> String    // last element
collections.push(items, item) -> List      // append to list
```

> **Note:** All stdlib functions are also available as top-level builtins (without importing):
> `trim()`, `replace()`, `split()`, `join()`, `abs()`, `min()`, `max()`, `clamp()`, `round()`, `first()`, `last()`.

---

## 7. Changelog (brief)

| Version | Date | What's new |
|--------|------|------------|
| **0.12.0** | 2025-08 | PDF builtins (pdf-inspector), typed memory (FTS5 BM25 + cosine RRF), modular builtins structure |
| **0.11.0** | 2025-07 | obsidian-mind: 5 lifecycle hooks, config_load YAML (ADR-0064, ADR-0065) |
| **0.10.0** | 2025-06 | obsidian-mind: semantic_search, config_load, vault_validate |
| **0.9.5** | 2025-06 | OpenPlanter: fuzzy, hashline, compact, budget, replay, policy (ADR-0063) |
| **0.9.4** | 2025-06 | AgentSkillOS: recipe system, DAG orchestration (ADR-0062) |
| **0.9.3** | 2025-06 | sqz: string/list/token utilities (ADR-0058+) |
| **0.9.1** | 2025-06 | Collection ops sync, BUILTIN_REGISTRY SSOT |
| **0.8.9** | 2025-06 | Fix: else-branch, BlockIfElse mutation, 4 contract tests |
| **0.8.0** | 2025-05 | Time, weather, geo, reminders, HTTP server, encryption, auth, CSRF, OWASP |
| **0.7.x** | 2025-05 | Telegram bot, memory tree L0/L1/L2, cron, goals/todos |
| **0.6.x** | 2025-05 | let/if/each/while, modules, break/continue, match |
| **0.4.0** | 2025-06-03 | Phase 6: HTTP server, templates, DB, encryption, auth, CSRF, bot integration, 40+ builtins |
| **0.3.0** | — | Phase 5: let/if, each/while, List literals, string operations, modules, REPL |
| **0.2.0** | — | Phases 1-4: fluid types, knowledge graph, vector recall, CLI, codegen |
| **0.1.0** | — | M1-M5: entity, rule, learnable pattern, semantic memory, sandbox, adapt |

See the full CHANGELOG in [`CHANGELOG.md`](CHANGELOG.md).
See the architecture decisions in [`docs/adr/`](docs/adr/).

### What is NOT in this reference: the kernel-only capabilities (№959)

Five of the thirteen Phase-8 capability slots have **no user surface at
all** — no builtin, no CLI subcommand, no declaration — so nothing about
them appears in the sections above, and their absence is deliberate
rather than an omission of this document: C4 (`model_passport`), C7
(`compliance_pack`), C8 (`decision_trace`), C12 (`compliance`) and C13
(`provider_contract` / `vertical`) are reachable from library code and
tests only. Two more, C6 (`semantic_types`) and C9 (the audit lane), run
on the `mlog check` path — a user exercises them by running the checker,
but nothing in the language addresses them directly.

These capabilities exist and their machine facts are real facts about
anchors in the tree; they are simply not part of the language a program
can speak. The per-slot table, with the measurement behind each verdict,
is in [docs/limitations.md](docs/limitations.md#the-phase-8-capability-slots--kernel--surface-959-the-audit-1211).

The niche format specs (the N-1 wave, ADR-0201) publish the artifact
formats of these slots as Proposed standards before the conformance
sets: the C1 attest-bundle format and the rule-mapping registry —
[docs/spec/compliance-evidence.md](docs/spec/compliance-evidence.md)
(№1076, ADR-0206); the C2 capability-grant format —
[docs/spec/capability-grant.md](docs/spec/capability-grant.md)
(№1077, ADR-0203); the C3 artifact-provenance format —
[docs/spec/artifact-provenance.md](docs/spec/artifact-provenance.md)
(№1078, ADR-0207/0222); the C4 model-passport format —
[docs/spec/model-passport.md](docs/spec/model-passport.md)
(№1079, ADR-0202); the C5 provider-contract format —
[docs/spec/provider-contract.md](docs/spec/provider-contract.md)
(№1080, ADR-0208); the C7 reproducible-build format —
[docs/spec/reproducible-build.md](docs/spec/reproducible-build.md)
(№1081, ADR-0218); the C8 forensic-ledger format —
[docs/spec/forensic-ledger.md](docs/spec/forensic-ledger.md)
(№1082, ADR-0210); the C9 non-permeability property —
[docs/spec/non-permeability.md](docs/spec/non-permeability.md)
(№1083, ADR-0217); the C10 policy-pack format —
[docs/spec/policy-pack.md](docs/spec/policy-pack.md)
(№1084, ADR-0209); the C11 typed-approval mandate —
[docs/spec/typed-approval.md](docs/spec/typed-approval.md)
(№1085, ADR-0205/0211); the C12 signed package registry —
[docs/spec/registry.md](docs/spec/registry.md)
(№1086, ADR-0218/0019); the C13 vertical profile —
[docs/spec/vertical-profiles.md](docs/spec/vertical-profiles.md)
(№1087, ADR-0220/0219); the index of the niche layer —
[docs/spec/README.md](docs/spec/README.md).

<!-- BEGIN GENERATED BUILTIN INDEX (scripts/gen_reference.py — do not edit inside) -->

## 6. Builtin Index — 592 registered builtins — the three maturity tiers: stable 530 / experimental 41 / parked 21 (№809: the C3(a) levels)

> Generated from `BUILTIN_REGISTRY` (`src/builtins/registry.rs`) by `scripts/gen_reference.py` — the SSOT per `AGENTS.md` §5. Arity follows ADR-0095 (`variadic` = any count). Descriptions are imported from the curated sections above when present, otherwise from the handler's doc comment; `TODO(doc)` marks a description nobody has written yet — `tests/reference_consistency.rs` keeps the NAMES at 100%, humans keep the prose honest. The sections read by MATURITY TIER (№809): the `stable` tier is the primary reference; `experimental` and `parked` are explicitly separated so a reader never mistakes a gated builtin for an always-available one.

### Tier `stable` — the primary reference (530)

#### `action` — 6 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `db_execute_with_grant(...)` | 2..3 | `Grant, String[, List] -> String` | Executes SQL under the grant: ledger state, TTL, scope coverage of the destructive ops and quota are enforced at runtime; consumption happens only after success | stable |
| `grant_issue(...)` | 2..4 | `String, Number[, String, Number] -> Capability` | Mints a capability — the typed carrier (ADR-0203 §2.1, №844): the read-only view {scope, class, ttl, quota, revoked, grant} over the ledger row. class: "once" (default) / "n" + uses / "unlimited"; ttl in seconds | stable |
| `grant_revoke(...)` | 1 | `Grant -> Number` | Cascading revocation — the grant and every descendant become revoked; returns the count | stable |
| `grant_subgrant(...)` | 3..5 | `Grant, String, Number[, ...] -> Capability` | Attenuation-only derivation: narrower scope, shorter TTL, lower class power; a Once parent is consumed by the split. Returns the typed Capability view (№844) | stable |
| `grant_use(...)` | 1 | `Grant -> Number` | Consumes one use; returns the remaining count (-1 = unlimited) | stable |
| `pg_exec_with_grant(...)` | 2..3 | — | `pg_exec_with_grant(g, sql, params?) -> String` — the GRANTED write lane: the ledger consumption at the call (post-success semantics per ADR-0203 §2.1), the destructive license IS the grant. | stable |

#### `bot` — 36 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `answer_callback_query(...)` | 1..3 | — | `answer_callback_query(callback_query_id, text?, show_alert?)` — respond to Telegram inline keyboard callback. `callback_query_id` from update.callback_query.id. `text` — notification text (max 200 chars). `show_alert` — 1.0 = alert popup, 0.0 = toast (default). | stable |
| `ask_approval(...)` | 1 | — | `ask_approval(title, description)` — create an approval request. Returns Struct { id, title, description, approved, status }. The `approved` field is 0.0 (pending). Use kv_get("approval:<id>") to poll. In Telegram bot context, this would generate an inline keyboard. | stable |
| `cancel_remind(...)` | 1 | — | `cancel_remind(id)` — cancel reminder. Returns "ok" or "not_found". | stable |
| `check_reminders(...)` | variadic | — | `check_reminders()` — get due reminders. One-shot deactivated; recurring advanced. | stable |
| `compress_html(...)` | 1 | — | `compress_html(html)` — convert HTML to clean readable text. Strips all tags, decodes HTML entities, adds newlines at block boundaries. CJK characters preserved grapheme-by-grapheme. Returns compressed String. | stable |
| `edit_message_text(...)` | 3..4 | — | `edit_message_text(chat_id, message_id, text, reply_markup?)` — edit existing Telegram message. Used to update inline keyboard buttons after callback. | stable |
| `estimate_tokens(...)` | 1 | — | `estimate_tokens(text)` — rough token count heuristic (len / 4 for CJK+Latin mix). ADR note: temporary heuristic, replace with proper tokenizer when available. | stable |
| `extract_entities(...)` | 1 | — | `extract_entities(text)` — extract named entities from text using regex heuristics. Returns List of Struct { kind, name, start, end }. Kinds detected: person (capitalized word sequences), email, url, phone, date. | stable |
| `extract_param(...)` | 2 | — | `extract_param(text, index)` — parse colon-separated callback_data, return N-th segment. Example: extract_param("dept:osp:watch:42", 2) → "watch" | stable |
| `get_profile(...)` | variadic | — | `get_profile()` — get all active user preferences. Returns List of Struct { class, key, value, evidence, state }. | stable |
| `goal_complete(...)` | variadic | — | `goal_complete()` — mark the current thread goal as complete. Returns Struct { status, objective }. | stable |
| `goal_get(...)` | variadic | — | `goal_get()` — get the current thread goal. Returns Struct or empty struct if no goal is set. | stable |
| `goal_set(...)` | 2 | — | `goal_set(objective, budget?)` — set the current thread goal. Returns Struct { objective, status, budget, spent }. | stable |
| `goals_add(...)` | 1 | — | `goals_add(text)` — add a long-term goal (max 8). Returns Struct { id, text, status }. | stable |
| `goals_list(...)` | variadic | — | `goals_list()` — list all long-term goals. Returns List of Struct { id, text, status }. | stable |
| `goals_reflect(...)` | variadic | — | `goals_reflect()` — returns a summary of goals for reflection. This is a stub: real implementation would call LLM to evaluate goals. Returns Struct { goal_count, active, status }. | stable |
| `human_create(...)` | 2 | — | `human_create(name, traits)` — create or update a persona. `traits` is a string describing personality: "friendly, professional, speaks Russian". Stores persona in KV under `human_persona:{name}`. Returns Struct {name, traits, created_at, memory_count}. | stable |
| `human_delete(...)` | 1 | — | `human_delete(persona)` — delete a persona and all its memories. Returns Struct {deleted_memories: Float, status: String}. | stable |
| `human_forget(...)` | 2 | — | `human_forget(persona, key?)` — delete a specific memory or all memories for a persona. With 2 args: deletes specific memory by key. Returns "ok" or "not_found". With 1 arg: deletes ALL memories for persona. Returns count of deleted memories. | stable |
| `human_mood(...)` | 3 | — | `human_mood(persona, mood?, intensity?)` — get or set persona's emotional state. With 1 arg: returns current mood as Struct {mood, intensity, updated_at}. With 2+ args: sets mood. `intensity` is 0.0–1.0 (default 0.5). `mood` examples: "happy", "sad", "focused", "creative", "neutral", "excited". | stable |
| `human_personas(...)` | variadic | — | `human_personas()` — list all created personas. Returns List of PersonaSummary structs: {name, traits, mood, memory_count, created_at}. | stable |
| `human_recall(...)` | 3 | — | `human_recall(persona, query, limit?)` — search persona's memories by keyword match. Returns List of Memory structs sorted by importance (descending), then by recency. Each struct: {key, content, importance, created_at, access_count, relevance}. | stable |
| `human_remember(...)` | 4 | — | `human_remember(persona, key, content, importance?)` — store a memory in persona's memory tree. `importance` is 0.0–1.0 (default 0.5). Higher importance = recalled first. Stores as KV entry `human_mem:{persona}:{key}` with metadata. | stable |
| `human_respond(...)` | 2 | — | `human_respond(persona, message, context?)` — generate a human-like response. Uses the persona's traits, mood, and recalled memories to craft a response via LLM. `context` is optional additional context (e.g., conversation history). Returns the generated response as String. | stable |
| `learn_preference(...)` | 3 | — | `learn_preference(class, key, value)` — record a preference observation. class: "style" \| "identity" \| "tooling" \| "veto" \| "goal" \| "channel" Stores in KV under "pref:<class>:<key>" with timestamp and evidence count. Returns Struct { class, key, value, status }. | stable |
| `list_reminders(...)` | variadic | — | `list_reminders()` — list all active reminders. | stable |
| `memory_score(...)` | 1 | — | `memory_score(text, metadata?)` — score a text chunk for memory admission. Returns Struct { score, admitted, signals: {token_count, unique_words, entity_density} }. Signals: token_count: 0-1, plateau over chunk size (10-8000 tokens) unique_words: 0-1, type-token ratio (lexical diversity) entity_density: 0-1, entities per token (capped) Admission threshold: score >= 0.3 | stable |
| `read_file_tokens(...)` | 1 | — | `read_file_tokens(path)` — read file and return {content, tokens} struct. Convenience for skill_index: read skill file + estimate its token cost in one call. | stable |
| `remind(...)` | 3 | — | `remind(message, timestamp, data?)` — one-time reminder. Returns ID. | stable |
| `remind_recurring(...)` | 2 | — | `remind_recurring(message, interval_seconds, data?)` — recurring reminder. Returns ID. | stable |
| `send_document(...)` | 2..3 | — | `send_document(chat_id, file_path, caption) → { ok }` | stable |
| `send_message(...)` | 2..4 | `String\|Float, String, any?, Struct? -> String\|Unit` | Sends a message to a chat (Telegram/Discord). N3 opts: `parse_mode` ("HTML"\|"MarkdownV2"), `bot` (the token comes from `TELEGRAM_BOT_TOKEN_<NAME>`, the name uppercased — an explicitly named bot with no token env is a loud error naming the env var), `disable_preview`, `chunk` (default true — the text routes through text_chunk, the "paragraph" strategy, budget 4000, overlap 0; `reply_markup` rides ONLY the last chunk), `retry` `{max_retries, base_delay}` (base_delay in ms; 429 honors retry_after, 5xx backs off base_delay·2^attempt; both capped at 30 s; up to max_retries (default 3) retries; other 4xx are loud immediately). The token never enters logs/errors (every diagnostic is redacted). A 3-argument Struct without any known opts key stays the legacy `reply_markup`. In interpreter mode (no token) — logs to `[AUDIT]`, returns Unit | stable |
| `send_photo(...)` | 2..4 | `String\|Float, String, String?, Struct? -> String\|Unit` | Sends a photo (an HTTPS URL or a file_id — the API passthrough). The caption is refused loud beyond 1024 characters BEFORE any wire traffic. `parse_mode` / `retry` / `bot` apply; `chunk` and `disable_preview` are documented no-ops for a photo (one caption ≤1024 — nothing to chunk, no link preview). In interpreter mode (no token) — logs to `[AUDIT]`, returns Unit | stable |
| `todo_add(...)` | 2 | — | `todo_add(title, status?)` — add a todo card. Default status: "todo". Returns Struct { id, title, status, created_at }. | stable |
| `todo_list(...)` | variadic | — | `todo_list()` — list all todos. Returns List of Struct { id, title, status, created_at }. | stable |
| `todo_update(...)` | 2 | — | `todo_update(id, new_status)` — update a todo's status. Returns Struct { id, old_status, new_status, updated }. | stable |

#### `calendar` — 10 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `cal_connect(...)` | 3 | `String×3` (the password accepts `Secret`, naryad #70) `-> String` | A `session_id`. PROPFIND, `calendar-home-set` discovery | stable |
| `cal_create(...)` | 4..7 | `String×4, String?×3 -> String` | Creates a `.ics`, returns a UID. Arity 4..7 | stable |
| `cal_delete(...)` | 1 | `String -> String` | DELETE with `If-Match` | stable |
| `cal_events(...)` | 3 | `String×3 -> String` | Events within a range (CalDAV REPORT `calendar-query`, RFC 4791 section 7.8) | stable |
| `cal_freebusy(...)` | 3 | `String×3 -> String` | CalDAV REPORT `free-busy-query`, RFC 4791 section 7.10 | stable |
| `cal_list(...)` | 1 | `String -> String` | A list of calendars (PROPFIND Depth:1) | stable |
| `cal_read(...)` | 1 | `String -> String` | A single event by URL | stable |
| `cal_update(...)` | 2 | `String×2 -> String` | GET+PUT with `ETag`/`If-Match` | stable |
| `ical_generate(...)` | 1 | `String -> String` | Builds a `VEVENT`+`VCALENDAR` from JSON | stable |
| `ical_parse(...)` | 1 | `String -> String` | Parses iCalendar text (RFC 5545) | stable |

#### `chart` — 9 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `chart_area(...)` | 2 | — | chart_area: area chart — same shape as chart_line, but the path closes down to the baseline (chart_y_bottom) and is filled with a translucent accent color. A solid stroke line is drawn on top for definition. | stable |
| `chart_bar(...)` | 2 | — | `chart_bar(data, style?)` — vertical bar chart as SVG from a List of numbers or {label, value} Structs; optional style Struct (colors, size); deterministic output (golden-test invariant). | stable |
| `chart_boxplot(...)` | 2 | — | chart_boxplot: per-label statistical box-and-whisker plot. | stable |
| `chart_donut(...)` | 2 | — | `chart_donut(data, style?)` — donut chart as SVG with a right-side legend (same layout family as chart_radar); deterministic output. | stable |
| `chart_heatmap(...)` | 2 | — | Parse "#rrggbb" hex color to (h, s, l) in HSL space. h: 0..=360 degrees, s: 0..=1, l: 0..=1. Returns None if the string is malformed (wrong prefix, wrong length, or non-hex digits). | stable |
| `chart_line(...)` | 2 | — | chart_line: line chart with one `<path>` through all points. | stable |
| `chart_radar(...)` | 2 | — | chart_radar: multi-series radar chart in polar coordinates. | stable |
| `chart_scatter(...)` | 2 | — | chart_scatter: scatter plot with two independent numeric axes. | stable |
| `chart_waterfall(...)` | 2 | — | `chart_waterfall(data, style?)` — waterfall chart as SVG from a List of {label, value, kind} Structs; optional DiagramStyle; deterministic output (golden-test invariant). | stable |

#### `contacts` — 10 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `card_connect(...)` | 3 | `String×3` (`Secret`-compatible) `-> String` | A `session_id`. PROPFIND, `addressbook-home-set` discovery | stable |
| `card_contacts(...)` | 2 | `String×2 -> String` | A book's contacts (CardDAV REPORT `addressbook-query`, RFC 6352 section 8.6) | stable |
| `card_create(...)` | 3..7 | `String×3, String?×4 -> String` | Creates a `.vcf`, returns a UID. Arity 3..7 | stable |
| `card_delete(...)` | 1 | `String -> String` | DELETE with `If-Match` | stable |
| `card_list(...)` | 1 | `String -> String` | A list of address books | stable |
| `card_read(...)` | 1 | `String -> String` | A single contact by URL | stable |
| `card_search(...)` | 2 | `String×2 -> String` | Searches all books (`FN` + `EMAIL`) | stable |
| `card_update(...)` | 2 | `String×2 -> String` | GET+PUT with `ETag`/`If-Match` | stable |
| `vcard_generate(...)` | 1 | `String -> String` | Builds a vCard v4.0 from JSON | stable |
| `vcard_parse(...)` | 1 | `String -> String` | Parses vCard text (RFC 6350) | stable |

#### `convert` — 4 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `float(...)` | 1 | `String\|Float -> Float` | Equivalent to `to_float()`, but errors on an invalid string | stable |
| `to_float(...)` | 1 | `String\|Float\|Bool -> Float` | Converts to Float. A NON-NUMERIC string is a LOUD failure: `[TYPE_MISMATCH]` naming the input and pointing at `to_float_or` (№514 — the ONE soft-failure rule: silence is visible in the name). `Bool → 1.0/0.0` is a conversion, not a soft failure | stable |
| `to_float_or(...)` | 2 | `String\|Float\|Bool, Float -> Float` | The EXPLICIT-silence twin of `to_float` (№514 — the `_or` naming rule of №481): the parsed value when the string parses, the default when it does not; the fallback firing is announced on the audit stderr (`[TO_FLOAT_OR]`, the value never logged). A non-scalar input type stays LOUD — explicit silence covers DATA, not type errors | stable |
| `to_string(...)` | 1 | `Any -> String` | Equivalent to `str()`. Float without `.0` for integers | stable |

#### `cron` — 5 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `cron_add(...)` | 2..5 | `String, String, String?, String?, String? -> CronJob` | Adds a cron job and returns `CronJob { id, cron_expr, prompt, enabled, status }` — the job id for `cron_run(id)`/`cron_remove(id)` is the `.id` field (verified against the 0.21.0 runtime; gh#590). `cron_expr` is a 5-field cron expression (e.g. `"0 9 * * 1-5"` — every weekday at 9:00). `prompt` is what to run. Optional: `tz` — the job's IANA timezone (windows are matched in it; default `MLOG_CRON_TZ` env, else UTC); `catch_up` — `"run_once"` (default: all missed windows coalesce into ONE fire at the next tick) or `"skip"` (missed windows are dropped); `payload` — a fixed DATA string handed to the target as its single String argument (never interpreted as code; zero-arg patterns must not set it). Unknown TZ / bad policy refuse loudly (`CRON_JOB_FAILED`) | stable |
| `cron_list(...)` | variadic | `-> List` | A list of all cron jobs. Each element is `CronJob { id, cron_expr, prompt, enabled, force_run, run_count, created_at, last_run, last_run_tz, last_window, tz, catch_up, payload, next_run, next_run_tz }` — `next_run`/`last_run` are epoch seconds; the `*_tz` fields are ISO strings in the JOB's timezone | stable |
| `cron_mark_fired(...)` | 1 | `String -> Float` | Marks a job as run: clears `force_run`, increments `run_count`, updates `last_run` and the window dedup stamp. Returns `1.0` if found, `0.0` if not | stable |
| `cron_remove(...)` | 1 | `String -> Float` | Deletes a job by ID. Returns `1.0` if deleted, `0.0` if not found | stable |
| `cron_run(...)` | 1 | `String -> Float` | Forces a job to run outside its schedule (sets `force_run=true`; the fire stamps the current window, so the scheduled tick in the same window will not re-fire). Returns `1.0` if found, `0.0` if not | stable |

#### `crypto` — 12 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `authenticate(...)` | 3 | `String, Secret\|String, Hash -> Bool` | **№1033 (в) — REAL**: verifies the password against the CALLER-supplied stored hash (the same Argon2id path `verify_password` rides; no server user-store exists, so the hash lookup stays the caller's side — read it from db/kv and hand it here). The attempt rides the `[AUTH_ATTEMPT]` audit event pass-or-fail; the EMAIL IS NEVER LOGGED (the ПДн discipline). The pre-№1033 2-arg shape refuses with a loud arity message; a non-Hash third argument refuses with a typed message. The №784 `[NOT_IMPLEMENTED]` stub contract is superseded | stable |
| `ct_eq(...)` | 2 | `String, String -> Bool` | Constant-time string equality — compare secrets without the `==` prefix-timing leak. The verdict is trusted for decisions (comparing an untrusted token against the expected secret IS the validation); its confidentiality follows the compared values | stable |
| `decrypt(...)` | 2 | `Encrypted, Secret -> String` | Decrypts AES-256-GCM. Errors on a wrong key. **Label-preserving (№1033 а)**: the plaintext RESTORES the source label of the value that went into `encrypt` verbatim — the round-trip `encrypt → decrypt` is label-neutral (the key is a capability, it does not taint the payload); a ciphertext with NO label source (a literal payload, a cross-process store miss) decrypts to the conservative Secret floor (private, trusted). The restore is the SAME rule on all three planes (the static walk, the TW runtime, the VM runtime — the №952 one-rule-two-lanes contract) | stable |
| `encrypt(...)` | 2 | `String, Secret -> Encrypted` | Encrypts with AES-256-GCM using a random 96-bit nonce. The key is 64 hex characters. **Label-preserving (№1033 а)**: the ciphertext carries the SOURCE label of the data verbatim (the key is a capability — it does not join into the payload label), so the «ciphertext is safe for untrusted channels» promise is real: the fixed network sinks see the original conf; the user-policy rows still gate the original dimension wherever declared | stable |
| `generate_key(...)` | variadic | `-> Secret` | Generates a 256-bit random key (64 hex characters) | stable |
| `hash_password(...)` | 1..4 | `String, Num?, Num?, Num? -> Hash` | Hashes a password (Argon2id with a random salt). **№1033 (б)**: the optional cost tail — `m` memory KiB, `t` iterations, `p` lanes; the defaults are the crate's OWASP floor (19456 KiB / 2 / 1). An EXPLICIT set below the floor still hashes but fires the loud `[ARGON2_WEAK]` audit-event warning on stderr — the audit trail is the threshold's teeth. A fractional/non-positive cost refuses with a typed message; a partial tail (m without t) refuses too | stable |
| `hex_decode(...)` | 1 | `String -> String` | Decodes hex to a string. Invalid UTF-8 becomes a `<binary: N bytes>` placeholder | stable |
| `hex_encode(...)` | 1 | `String -> String` | Encodes a string to hex (UTF-8 bytes to hex characters) | stable |
| `hmac_sha256(...)` | 2 | `String, String -> String` | HMAC-SHA256 with a key, hex representation (64 characters) | stable |
| `secret(...)` | 1 | — | `secret(key)` — reads an environment variable as an OPAQUE `Value::Secret`: hard-failure when the variable is missing, the value never prints, concatenates, or converts to String, and `respond(secret(...))` is rejected at compile time (`SECRET_LEAK`, Category A). See ADR-0116-era threat-model row and `env()` for the readable variant. | stable |
| `sha256(...)` | 1 | `String -> String` | The SHA-256 hash, hex representation (64 characters). Unicode-aware: hashes the UTF-8 bytes | stable |
| `verify_password(...)` | 2 | `String, Hash -> Bool` | Verifies a password (constant-time comparison) | stable |

#### `db` — 7 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `db_execute(...)` | 1..2 | `String -> Unit` | Executes an SQL query without returning data | stable |
| `pg_connect(...)` | 1..2 | — | `pg_connect(dsn_env, schema?) -> Struct<Pg>` — open (or replace) the process slot. The schema literal binds DECLARED №1032 labels to columns: `{ geom: "exact_geo", owner: "pii" }` (flat — one projection; the undeclared-word and the shape refusals are loud). | stable |
| `pg_exec(...)` | 1..2 | — | `pg_exec(sql, params?) -> String` — the UNGRANTED write lane; the affected count as a String (the №474 ONE contract, the db_execute form). Destructive literals refuse at compile time (the n52 pin) and again here (defense in depth). | stable |
| `pg_query(...)` | 1..2 | — | `pg_query(sql, params?) -> List<Struct<Row>>` — the READ lane. The row VALUES are plain data; the LABELS ride the type system: the result carries db_private + the schema-joined user labels (semantic::pg_row_flow_label — the compile-time twin of this lane). | stable |
| `pg_query_one(...)` | 2 | — | `pg_query_one(sql, params) -> Struct<Row>` — the FIRST row; an empty result is the loud [PG_QUERY_EMPTY] (a missing row is a decision point, never a silent Unit). | stable |
| `pg_txn(...)` | 1 | — | `pg_txn(sqls: List<String>) -> List<String>` — the transaction unit: BEGIN … per-statement execute … COMMIT; a mid-way failure rolls back and names the failing statement index. The destructive scan runs per element (the list lane is not compile-screened — the runtime scan is THE gate here; a grant lane for txns is not taken in №1034). | stable |
| `query(...)` | 1..2 | `String, List -> List` | An SQL query. SELECT returns List[Row{...}], everything else returns a string with the number of affected rows | stable |

#### `diagram` — 24 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `diagram_architecture(...)` | 2 | — | `diagram_architecture(data, style) -> String` | stable |
| `diagram_data_flow(...)` | 2 | — | `diagram_data_flow(data, style) -> String` | stable |
| `diagram_er(...)` | 2 | — | `diagram_er(data, style) -> String` | stable |
| `diagram_flowchart(...)` | 2 | — | `diagram_flowchart(data, style) -> String` | stable |
| `diagram_gantt(...)` | 2 | — | `diagram_gantt(data, style) -> String` | stable |
| `diagram_high_level(...)` | 2 | — | `diagram_high_level(data, style) -> String` | stable |
| `diagram_kanban(...)` | 2 | — | `diagram_kanban(data, style)` — the kanban board: equal vertical columns, card stacks, WIP counters in the headers. The canvas height stays the preset 600×400; a stack taller than the drawing region refuses loudly with the remediation (the deterministic growth of the canvas is the MVP-future form — the preset-canvas refusal keeps the golden corpus honest now). | stable |
| `diagram_layers(...)` | 2 | — | `diagram_layers(data, style) -> String` | stable |
| `diagram_loop(...)` | 2 | — | `diagram_loop(data, style) -> String` | stable |
| `diagram_medallion(...)` | 2 | — | `diagram_medallion(data, style) -> String` | stable |
| `diagram_nested(...)` | 2 | — | `diagram_nested(data, style) -> String` | stable |
| `diagram_org_chart(...)` | 2 | — | `diagram_org_chart(data, style) -> String` | stable |
| `diagram_process(...)` | 2 | — | `diagram_process(data, style) -> String` | stable |
| `diagram_pyramid(...)` | 2 | — | `diagram_pyramid(data, style) -> String` | stable |
| `diagram_quadrant(...)` | 2 | — | `diagram_quadrant(data, style) -> String` | stable |
| `diagram_sequence(...)` | 2 | — | `diagram_sequence(data, style?)` — UML-style sequence diagram as SVG: participants as lifelines, ordered messages as arrows between them. | stable |
| `diagram_state(...)` | 2 | — | `diagram_state(data, style) -> String` | stable |
| `diagram_swimlane(...)` | 2 | — | `diagram_swimlane(data, style) -> String` | stable |
| `diagram_timeline(...)` | 2 | — | `diagram_timeline(data, style?)` — horizontal event timeline as SVG: dated events placed on one axis; overlaps detected where possible. | stable |
| `diagram_tree(...)` | 2 | — | `diagram_tree(data, style) -> String` | stable |
| `diagram_treemap(...)` | 2 | — | `diagram_treemap(data, style)` — squarified treemap of value shares. data = List<Struct{label, value}>; value is a required positive Float. The output is deterministic for a fixed input: stable sort descending by value, squarify, snap4 after the proportions, colors lerped muted→accent by value share. | stable |
| `diagram_venn(...)` | 2 | — | `diagram_venn(data, style) -> String` | stable |
| `diagram_wardley(...)` | 2 | — | `diagram_wardley(data, style)` — the Wardley strategic map: four evolution-stage bands, the visibility axis (y flipped — y = 1 is the most visible, drawn at the top), components at their (x, y), links trimmed to the node edges (box_edge_point) with the shared connector arrow. No momentum/evolution arrows in the MVP (a separate naryad on demand). | stable |
| `infographic_qa(...)` | 1 | `String -> Struct{passed, warnings, checks_run}` | An advisory check: contrast (WCAG, a threshold of 4.5), saturation discipline (more than 2 colors with S>60% triggers a warning), element density, box-overlap, arrow-through-box. `passed: false` is advice, not a block | stable |

#### `email` — 7 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `imap_list(...)` | 2..3 | `String, Float, Float? -> String` | A list of emails — envelope + flags. Arity 2..3 | stable |
| `imap_mark_read(...)` | 1 | `String -> String` | Marks it as read | stable |
| `imap_move(...)` | 2 | `String, String -> String` | Moves it (RFC 6851 `MOVE`, falling back to `COPY`+`DELETE`) | stable |
| `imap_read(...)` | 1 | `String -> String` | The full email: headers, body, attachments | stable |
| `imap_search(...)` | 2 | `String, String -> String` | A text search (the IMAP `TEXT` criteria) | stable |
| `smtp_send(...)` | 3..6 | `String×3, String?×3 -> String` | Sends a plain-text email, TLS/STARTTLS. Arity 3..6 | stable |
| `smtp_send_html(...)` | 3..4 | `String×3, String? -> String` | An HTML email. Arity 3..4 | stable |

#### `encoding` — 4 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `base64_decode(...)` | 1 | `String -> String` | Decodes Base64. Errors if not valid Base64 or not UTF-8 | stable |
| `base64_encode(...)` | 1 | `String -> String` | Encodes a string as Base64 (standard alphabet). Unicode-aware: encodes the UTF-8 bytes | stable |
| `toon_decode(...)` | 1 | `String -> Any` | Decodes a TOON string back into a Value. A recursive-descent parser | stable |
| `toon_encode(...)` | 1 | `Any -> String` | Encodes a value as TOON (Token-Optimized Object Notation). Prefixed with `TOON:`. Any Value becomes a string | stable |

#### `fluid` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `budget_check(...)` | 2 | `Float, Float -> Dict` | Returns `BudgetStatus { step, total_steps, remaining, fraction, over_budget }`. Errors if `total_steps == 0` | stable |
| `confidence(...)` | 1 | `Fluid -> Float` | Returns the maximum confidence of the probabilistic type. Returns `1.0` for concrete values | stable |

#### `graph` — 9 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `graph_compile(...)` | 1 | — | `graph_compile(spec)` — the machine-graph export (ADR-0236 + ADR-0238): two dialects on one Pure transform — the core `machine-graph-v1` (pattern nodes whose id IS the pattern name, the canonical `source`/`output` terminals, ONE linear chain) and the canvas dialect `1.0.0` (the Stapel canvas schema: the kebab `node-*` ids mapped reversibly to the pattern names, the closed nine-role roster, `position`/`data.{config,label}` carried back via the structural canvas header, branching → one flow per entry→terminal path, `input_type` String\|Int\|Float\|Bool) — into the .mlog flows text that passes `mlog check` verbatim; the parse-back (`graph_parse_text`) restores the document, the editor fields included. Refusals: `[GRAPH_ID]` names the id, `[GRAPH_SHAPE]` names the node, `[GRAPH_BODY]`, `[GRAPH_VALUE]`, `[GRAPH_TYPE]`, `[GRAPH_VERSION]`. Pure: a text transform, no sink. | stable |
| `graph_neighbors(...)` | variadic | `String -> String` | A node's neighbors (direct links). A JSON array of nodes | stable |
| `graph_path(...)` | 2 | `String, String -> String` | The shortest path between two nodes. Returns a JSON array of nodes on the path. An empty array if there is no path | stable |
| `graph_query(...)` | 1..3 | `String, Float?, String? -> String` | Searches the graph with an optional level filter (`"L0"`, `"L1"`, `"L2"`). `limit` defaults to 5 | stable |
| `subgraph_extract(...)` | variadic | `String, Float -> String` | Extracts a subgraph from `root_id` to a given `depth`. JSON with nodes and edges | stable |
| `subgraph_json(...)` | variadic | `String, Float -> String` | The full subgraph as JSON (nodes + edges). Ready for visualization | stable |
| `subgraph_nodes(...)` | variadic | `String, Float -> String` | Only the subgraph's nodes (no edges). A JSON array of nodes | stable |
| `trace_end(...)` | variadic | `String -> Dict` | Ends a trace segment. Returns `TraceResult { id, label, duration_ms }` | stable |
| `trace_start(...)` | variadic | `String -> String` | Starts a trace segment with a label. Returns a trace_id | stable |

#### `io` — 13 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `append_file(...)` | 2 | `String, String -> String` | Appends to the end of a file. Returns `"ok"` or `""`; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). The clearance gate covers BOTH axes (private → `SECRET_LEAK`, untrusted → `TAINT_PERSISTENCE`; №1025) | stable |
| `delete_file(...)` | 1 | `String -> String` | Deletes a file. Returns `"ok"`, `""` when the file is missing; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). An UNTRUSTED path argument refuses (`TAINT_PERSISTENCE`; №1025 — an untrusted value must not drive a destructive file op) | stable |
| `exec(...)` | 1 | — | `exec(cmd)` — execute a shell command and return stdout. | stable |
| `exec_argv(...)` | 1..2 | — | `exec_argv(binary: String, args: List<String>) -> String` | stable |
| `file_exists(...)` | 1 | `String -> Bool` | Checks whether a file exists | stable |
| `git_push(...)` | 1 | — | `git_push(message?) -> String` — git add/commit/push via subprocess. Uses GITHUB_TOKEN and GITHUB_REPO env vars for authentication. Usage: git_push("commit message") -> "ok" \| "nothing to commit" \| error | stable |
| `list_dir(...)` | 1 | `String -> List` | A list of files in a directory. With no argument — the current directory | stable |
| `mcp_call(...)` | 4 | — | №413 (issue #558, ADR-0169 §3.1 extension): the MCP contour's failure taxonomy (`MCP_SPAWN_FAILED`, `MCP_TIMEOUT`, `MCP_IO_ERROR`, `MCP_PROTOCOL_ERROR`, `MCP_TOOL_NOT_FOUND`, `MCP_TOOL_ERROR`, `MCP_NOT_ALLOWLISTED`) already sits at position 0 of the error strings the contour raises — it is now whitelisted for the `try` classifier in `values::ORIGIN_STAMPED_CODES`. The wrapper below no longer buries those stamps mid-message. | stable |
| `mcp_list_tools(...)` | 2 | — | `mcp_list_tools(command, args_list) -> List[Struct{name, description, input_schema}]`. | stable |
| `print(...)` | 1 | `String -> String` | Prints a string to stdout, returns it | stable |
| `read_file(...)` | 1 | `String -> String` | Reads a file. **Missing file** — a LOUD `[IO_ERROR]` refusal since v0.28.0 (№563: the №531 transition ended with the release; the №514 rule, gh#798: softness lives in the `_or` name — the explicit fallback is `read_file_or(path, default)`), everything else is loud (`*_or` — soft, the rest — loud). **A file that exists (or passed the sandbox) but cannot be opened/read** — a configuration/environment error, refused LOUDLY with `[IO_ERROR]` and the OS reason (№481): the old silent "" masked real defects. Sandbox violations (absolute path, `..`, symlink escape, broken symlink) are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). **A SEALED path** (№1119, the gate declarations' holdout — the seal-set is a compile-time capability): the read LOADS, and the string carries the reserved `sealed` user word — every gated sink/memory/training refuses it with NO release (the derived computation stays legal; the write INTO the path refuses `[RSI_HOLDOUT_SEALED]`) | stable |
| `read_file_or(...)` | 2 | `String, String -> String` | The explicit-silence twin of `read_file` (№507 — the `_or` symmetry with `env_or`, №481). **Missing file** — the caller's default (announced on the audit stderr: the path, never the value). Every other branch is byte-identical to `read_file`: sandbox violations and the №455 deny-list stay loud `[SANDBOX_VIOLATION]`, open/read failures stay loud `[IO_ERROR]` — the explicit silence never bypasses them. №1119: the twin labels SYMMETRICALLY — a sealed read carries the reserved `sealed` word exactly like the base read (the default value on a missing file never carries it) | stable |
| `write_file(...)` | 2 | `String, String -> String` | Writes a file (overwrite). Returns `"ok"` or `""` on an OS-level error; sandbox violations are a loud `[SANDBOX_VIOLATION]` error (Naryad #254). The clearance gate covers BOTH axes: a private label refuses (`SECRET_LEAK`), an UNTRUSTED argument refuses (`TAINT_PERSISTENCE`, the `untrusted-egress` threshold — №1025: the file is a durable store; the sanitizers cure as in the output family). **A SEALED path target refuses loudly `[RSI_HOLDOUT_SEALED]`** (№1119 — the holdout is the evaluator's capability, no program write exists; the refusal is built at the ONE shared resolution, byte-identical on both lanes) | stable |

#### `jobs` — 6 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `job_ack(...)` | 2..3 | — | `job_ack(job_id, ok, lease?) -> Bool` — settle the claimed job: ok → done; !ok → the retry (the attempts vs the retries budget) → the DLQ when exhausted (the loud [JOB_DLQ] event). The optional lease token (the poll's echo) makes the settle at-least-once-VISIBLE: a gone lease (reaped or re-claimed) refuses the loud `[JOB_ACK_STALE]` — the owner decision D-2(a) — and the refusal is `try`-branchable. The claim-handle args ride the №729 read-back pair with `job_poll` (the sanctioned settle loop); a foreign id keeps the generic sink gate. Returns true when the job was found and settled. | stable |
| `job_enqueue(...)` | 2..3 | — | `job_enqueue(name, payload, opts?) -> Struct{job_id, duplicate}` — the durable enqueue. The opts Struct: `{idempotency: String?, retries: Float?, dlq: Bool\|String?}`. The duplicate idempotency key reconciles to the EXISTING job (the loud [JOB_DUPLICATE] event) — unless the polygon mutation disabled the reconciliation (the KV rung diverges: the fixture's red proof; the pg rung dies on the unique index — the constraint-backed red proof). | stable |
| `job_list(...)` | 0..1 | — | `job_list(name?) -> List<Struct>` — the queue snapshot (the id, the status, the attempts per job; the payload is NOT included — the read-back lane is job_poll). | stable |
| `job_poll(...)` | 1 | — | `job_poll(name) -> Struct{job_id, payload, attempts, lease}\|Unit` — claim the OLDEST available job: the status flips to running, the attempts increment, the lease stamps. The empty queue reads Unit (the honest empty read, not an error). The pg rung claims inside ONE transaction (`FOR UPDATE SKIP LOCKED`) — two parallel workers never get one task. | stable |
| `job_reap(...)` | 1..2 | — | `job_reap(name, stale_after_ms?) -> List<String>` — the sweeping pass: the `running` claims older than the stale window return to pending (the at-least-once reclaim), each with the loud `[JOB_LEASE_EXPIRED][audit-event]`; the ack by a reaped claim then refuses `[JOB_ACK_STALE]`. The default window is 5 minutes. Returns the reaped job ids. | stable |
| `on_job(...)` | 2 | — | `on_job(name, handler) -> Unit` — record the handler binding (the handler is the PATTERN name the dispatch driver calls with the claimed payload). The re-registration replaces with the loud event. | stable |

#### `json` — 9 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `dict_get(...)` | 3 | `Struct, String, Any -> Any` | Dict-style key access. Returns `default` if the key is absent. Does not support dot-paths (use `json_get` for that) | stable |
| `dict_has(...)` | 2 | `Struct, String -> Bool` | `true` if the key exists in the dict. A direct check (no dot-path) | stable |
| `dict_keys(...)` | 1 | `Struct -> List` | Returns a list of all the dict's keys | stable |
| `dict_set(...)` | 3 | `Struct, String, Any -> Struct` | Returns a **new** Struct with the key updated. The original dict is not mutated | stable |
| `dict_values(...)` | 1 | `Struct -> List` | Returns a list of all the dict's values (order matches `dict_keys`) | stable |
| `has_field(...)` | 2 | `Struct, String -> Float` | `1.0` if the field exists, `0.0` if not. Supports dot-paths | stable |
| `json_encode(...)` | 1 | `Any -> String` | Serializes a value to a JSON string. Supports String, Float, Bool, Unit→null, List→array, Struct→object | stable |
| `json_get(...)` | 2..3 | `Struct, String -> Value` | Accesses a field by a dot-path. Returns the **real value** (including String). Returns Unit if the field is absent or a SQL NULL. Supports dot-paths: `"voice.file_id"` | stable |
| `parse_json(...)` | 1..2 | `String -> Struct\|List\|String\|Float\|Bool\|Unit` | Parses a JSON string. Objects become a Struct with `type_name: "Json"`, arrays become a List, `null` becomes Unit | stable |

#### `list` — 17 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `chunk(...)` | 2 | — | `chunk(items, size)` — split a list into sublists of at most `size` elements. The last chunk may be shorter. Returns List<List>. Error if size <= 0. | stable |
| `compact_list(...)` | 3 | — | `compact_list(items, keep_first, keep_last)` — context condensation for lists. Protects the first `keep_first` and last `keep_last` items, replaces middle items with a single placeholder struct { compacted: true, removed_count: N }. Inspired by OpenPlanter's compact_messages() for managing long conversation histories. | stable |
| `condense(...)` | 1 | — | `condense(list)` — collapse consecutive identical string elements with count. Example: ["a","a","b"] -> ["a","×2","b"] | stable |
| `dedup(...)` | 1 | `List -> List` | Removes duplicates, keeping the order of first occurrence | stable |
| `filter(...)` | 3 | `List, String, Value -> List` | Filters: field == value | stable |
| `first(...)` | 1 | `List -> Value` | The first element. An empty string if the list is empty | stable |
| `get(...)` | 2 | `List, Float -> Value` | Gets an element by index. Errors on out-of-bounds | stable |
| `last(...)` | 1 | `List -> Value` | The last element. An empty string if the list is empty | stable |
| `make_list(...)` | variadic | — | `make_list(a, b, c, ...) -> List` — create a list from variadic arguments. Eliminates race conditions from write_file/read_file workarounds for returning multiple values from patterns. Usage: make_list("red", "green", "blue") -> List ["red", "green", "blue"] | stable |
| `matches_any(...)` | 2 | — | `matches_any(text, triggers_list)` — case-insensitive substring match. Returns 1.0 if ANY trigger string is found in text, 0.0 otherwise. Used by skill_index tier matching (Problem A). | stable |
| `push(...)` | 2 | `List, Value -> List` | Appends an element (returns a new list) | stable |
| `reduce(...)` | 3 | `List, String, Float -> Float` | Sum of a field's values across the list | stable |
| `slice(...)` | 3 | `List, Float, Float -> List` | Slice of the list [start, end). Soft-failure: start >= len returns an empty list, end > len is clamped, start >= end returns an empty list (ADR-0069) | stable |
| `sort(...)` | 1 | — | `sort(list)` — sort list elements in ascending order. | stable |
| `sort_by(...)` | 2..3 | `List, String, Float -> List` | Sorts structs by a field (desc=1.0 → descending) | stable |
| `unique(...)` | 1 | — | `unique(list)` — remove duplicates preserving first-occurrence order. Uses the same equality semantics as `dedup` (JSON serialization for complex types = deep structural comparison for Struct, not reference identity). | stable |
| `zip(...)` | 2 | `List, List -> List` | Pairwise combination into `Pair{a, b}` | stable |

#### `llm` — 10 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `call_claude(...)` | 4 | `String, String, String, String -> String` | A direct call to the Anthropic Claude Messages API (v1/messages). Returns `content[0].text` | stable |
| `call_llm(...)` | 1..3 | `String, String[, String] -> String` | Calls the LLM backend. The optional third argument names the model for THIS call — a direct provider name (`"glm-5.3"`) or a named profile alias resolved via `METALOGOS_LLM_MODEL_{ALIAS}` (N12: both `glm-5.3-flash` and `glm-5.3` work in one process). Two-argument calls keep the configured `METALOGOS_LLM_MODEL` default unchanged. Reasoning models (N13): a `reasoning_content` block (GLM thinking mode) NEVER reaches the output — only the final `content` flows out, on all three paths (non-stream legacy, SmartRouter, streaming deltas); the trace line carries the token usage the provider reported (completion_tokens includes the reasoning tokens); a reasoning-only response with `content: null` fails LOUD (never a silent empty string). Returns the deterministic mock `"[MOCK: prompt \| input]"` ONLY when `METALOGOS_MOCK_LLM=1 | stable |
| `call_llm_schema(...)` | 2..3 | `String, String[, String] -> Struct` | Calls the LLM backend and requires the answer to be a single JSON value conforming to the schema. Supported schema subset — the CLOSED allowlist, one list (ADR-0133 D1): `type` (a STRING — object/array/string/number/integer/boolean/null; the array union form is NOT in the subset), `properties`, `required`, `items`, `enum`; the inert annotations `$schema`, `$id`, `$comment`, `title`, `description`, `default`, `examples` are ignored silently; the ROOT schema must be `{"type":"object",...}`; the extras are strict-by-default (D2: a field present in the answer but not declared in `properties` is a violation; `additionalProperties` is not supported — the strict default makes it redundant); ANY other keyword is the loud `LLM_SCHEMA_UNSUPPORTED_FEATURE` naming the keyword and the path. Answer fields beyond `properties` are rejected (strict-by-default). The result is a `Dict` Struct usable with `json_get`/`has_field`/`dict_*`. Parse/validation failures (including max_tokens truncation) are loud `LLM_SCHEMA_MISMATCH` and retry up to `METALOGOS_LLM_SCHEMA_RETRIES` (default 2, cap 10) with the validator report fed back into the prompt. Mock tier returns a deterministic minimal instance derived from the schema (only when `METALOGOS_MOCK_LLM=1 | stable |
| `json_validate(...)` | 2..3 | `String, String[, Bool] -> Struct` | Validates a JSON string against the ADR-0133 schema subset — the SAME closed allowlist as `call_llm_schema` (`type` a STRING: object/array/string/number/integer/boolean/null; `properties`, `required`, `items`, `enum`; the inert annotations ignored; root = object; strict-by-default D2; anything else = the loud `LLM_SCHEMA_UNSUPPORTED_FEATURE`) WITHOUT calling an LLM («shape-before-use», №286): the SAME validator as `call_llm_schema` (extracted to a shared module, zero new rules — differential corpus green in both paths). Returns `{valid, errors}` where `errors` is a list of violation reports with paths (`value.age: expected type integer, got string "33"`). `strict` (default `true`) = fields beyond `properties` are violations (as in `call_llm_schema`); `strict=false` permits undeclared fields — every other rule (type/required/items/enum, the subset, the root-object contract) is unchanged. Invalid `schema_json`/unsupported keyword — loud `LLM_SCHEMA_UNSUPPORTED_FEATURE` (the SAME code as `call_llm_schema`); invalid `value_json` is a loud parse error, NOT `valid=false` (the validator judges structure, the parser judges bytes) | stable |
| `llm_failover_events(...)` | variadic | — | №1062 (MX-002): `llm_failover_events()` — the mlog-visible readout of the SmartRouter failover event ring: the bounded 64-entry tail (oldest-first) of `fallback_used` / `provider_unavailable` / `provider_recovered` transitions. The UI consumer (the Stapel feed) reads the rows for the fallback/recovery notices; the file twin rides the METALOGOS_LLM_TRACE `llm.failover` lines. Read-only telemetry — the ring is never program-writable (Pure/Internal). | stable |
| `llm_last_finish_reason(...)` | variadic | — | №757: `llm_last_finish_reason()` — the mlog-visible truncation probe. Returns the finish_reason/stop_reason/done_reason of the LAST completed LLM call or stream ("stop", "length", "max_tokens", "end_turn", ...). `""` means no completed call ever reported a reason (honest absence — the mock and error paths never invent one). The truncation check from mlog is `llm_last_finish_reason() == "length"` (OpenAI-compatible) or `== "max_tokens"` (Anthropic); both spellings also raise the stderr warning at the moment of the call itself. | stable |
| `llm_stream_close(...)` | 1 | — | `llm_stream_close(handle) -> Struct { tokens, latency_ms, status, provider, model }` | stable |
| `llm_stream_next(...)` | 1 | — | `llm_stream_next(handle) -> String` | stable |
| `llm_stream_open(...)` | 1..2 | — | `llm_stream_open(prompt, input?) -> Struct { handle, model, provider }` | stable |
| `llm_usage(...)` | variadic | `-> Struct` | LLM usage statistics: `total_calls`, `total_tokens`, `total_errors`, `cache_hits_semantic` (№273/ADR-0135), `canary_leaks` (№284 — confirmed canary leaks), `providers` (a list of `{alias, calls, tokens, errors, avg_latency_ms, health_score}`) | stable |

#### `math` — 17 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `abs(...)` | 1 | `Float -> Float` | Absolute value | stable |
| `clamp(...)` | 3 | `Float, Float, Float -> Float` | Clamps a value into the range `[lo, hi]` | stable |
| `exp(...)` | 1 | `Float -> Float` | e^x. `exp(0)=1`, `exp(1)=e` | stable |
| `ln(...)` | 1 | `Float -> Float` | Natural logarithm. Soft-failure: `0.0` for `x <= 0` | stable |
| `lomb_scargle(...)` | 2 | — | `lomb_scargle(times, values)` — the normalized Lomb–Scargle periodogram for unevenly sampled series (Scargle 1982; the per-frequency phase offset τ, Press et al. NR §13.8 formulation). The frequency grid derives from the data: f_min = 1/T, f_max = 1/(2·median-spacing), Δf = 1/(N·T) (N-fold oversampling of the Rayleigh limit) — no magic constants. Powers are normalized by 2σ², so under the Gaussian-noise null a bin is Exp(1)-distributed. Fewer than 12 points, a zero-variance series, a zero baseline, or an over-capacity grid returns the typed `Degraded` struct (degraded=true) — never a quiet spectrum. A length mismatch or a non-finite element is a loud [SPECTRAL_INPUT] domain error. Pure function — zero effects (№316). Numbers only, no interpretations (the instrumental forecast posture, docs/limitations.md). №607: past the WORK budget (N × M > 10⁷ sine/cosine pairs) the grid is COARSENED over the same band — the Spectrum carries `degraded: true` + the explicit `degraded_reason`; the call also charges the contour budget seam (the №546 per-request budget) and refuses loudly on exhaustion. | stable |
| `max(...)` | 2 | `Float, Float -> Float` | Maximum of two numbers | stable |
| `min(...)` | 2 | `Float, Float -> Float` | Minimum of two numbers | stable |
| `normal_sample(...)` | 2 | — | `normal_sample(mean, stddev)` — one draw from N(mean, stddev) via the classical Box–Muller transform over the shared deterministic PRNG (the random_seed/random xorshift64 stream — a fixed seed yields the same sequence on both backends). Pure function, no own state. stddev <= 0 (NaN included) is a loud domain error stamped [NORMAL_SAMPLE_STDDEV], never a NaN result. | stable |
| `pow(...)` | 2 | `Float, Float -> Float` | base^exp | stable |
| `random(...)` | variadic | `-> Float` | `[0.0, 1.0)`. If `random_seed()` was called — deterministic. Otherwise — non-deterministic (system time) | stable |
| `random_seed(...)` | 1 | `Float -> Unit` | Sets the seed for a deterministic PRNG (xorshift64). Subsequent `random()` calls are reproducible | stable |
| `round(...)` | 1 | `Float -> Float` | Rounds to the nearest integer | stable |
| `sigmoid(...)` | 1 | `Float -> Float` | The logistic function 1/(1+e^−x). Numerically stable: `sigmoid(1000)=1`, `sigmoid(-1000)=0` (not NaN) | stable |
| `softmax(...)` | 1 | `List -> List` | Numerically stable softmax (subtracts max before exp). Output sums to 1.0 | stable |
| `spectral_peak(...)` | 1 | — | `spectral_peak(spectrum)` — the dominant frequency of a `lomb_scargle` Spectrum with its false-alarm p-value (1 − (1 − e^{−z})^M over the scanned grid — the conservative full-bin count) and its share of the total spectral power inside a ±1/T band around the peak (one Rayleigh resolution element on each side — derived from the baseline, not a magic constant). A `Degraded` input propagates loudly and unchanged; anything that is not a Spectrum is a loud [SPECTRAL_INPUT] error. Pure function — zero effects (№316). Numbers only, no interpretations. | stable |
| `sqrt(...)` | 1 | `Float -> Float` | Square root. Soft-failure: `0.0` for `x < 0` | stable |
| `tanh(...)` | 1 | `Float -> Float` | Hyperbolic tangent. In (−1, 1). `tanh(1000)=1`, `tanh(-1000)=-1` | stable |

#### `media` — 12 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `media_bind_origin(...)` | 2 | — | `media_bind_origin(origin_name, handle)` — the ProvBind runtime (№332, ADR-0164): binds the store entry's origin and joins the declared origin conf into the entry label (re-sealing when a public entry becomes non-public). The handle value passes through unchanged. Pure: store bookkeeping, no byte movement. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_manifest(...)` | 1 | — | `media_manifest(handle)` — the in-program provenance read (№337, ADR-0166 §2.4): Struct { kind, origin, conf, synthetic, bytes_sha256, refs, sealed } WITHOUT materializing bytes. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_manifest_read(...)` | 1 | — | `media_manifest_read(path)` — the sidecar READ path (№337, ADR-0166 §2.4): parses a `<...>.manifest.json` from the sandbox and returns the same struct shape as media_manifest. Missing/empty/corrupt manifests are LOUD errors (№320 posture); a manifest without `synthetic` reads TRUE (conservative, unknown ⇒ marked). Stateless — a plain registry builtin. | stable |
| `media_meta(...)` | 1 | — | `media_meta(handle)` — store metadata WITHOUT materializing bytes: Struct { kind, conf, refs, sealed } (ADR-0162 §2.4). | stable |
| `media_release(...)` | 1 | — | `media_release(handle)` — refcount −1; at 0 the entry is evicted (sealed bytes zeroized). Returns the remaining refcount. Loud on unknown handles. | stable |
| `media_retain(...)` | 1 | — | `media_retain(handle)` — refcount +1 on a media handle (ADR-0162 §2.4); returns the same handle (chainable). | stable |
| `media_save(...)` | 2..3 | — | `media_save(handle, path)` — the ONLY sanctioned media materialization: writes the exact bytes to a sandboxed file (№131/№252). Sink: №325 clearance at compile time (SECRET_LEAK for private labels) + runtime backstop MEDIA_SEALED_EGRESS for sealed entries. Returns the path. | stable |
| `media_source_capture(...)` | 1 | — | `media_source_capture(origin_name)` — the HandleSource runtime (№332, ADR-0164): resolves the declared origin and captures a handle through the media store. `kind: file` reads the sandboxed path (loud on missing files); `kind: camera` is a loud PARKED boundary (real capture hardware does not exist in this environment). Source: the handle label is the origin's declared conf. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_store_audio(...)` | 2 | — | `media_store_audio(data, sensitivity)` — wraps provided bytes into an opaque Audio handle (ADR-0162). Sensitivity: public \| consented \| private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_store_image(...)` | 2 | — | `media_store_image(data, sensitivity)` — wraps provided bytes into an opaque Image handle (ADR-0162). Sensitivity: public \| consented \| private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_store_video_frame(...)` | 2 | — | `media_store_video_frame(data, sensitivity)` — wraps provided bytes into an opaque VideoFrame handle (ADR-0162). Sensitivity: public \| consented \| private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback. | stable |
| `media_store_video_segment(...)` | 2 | — | `media_store_video_segment(data, sensitivity)` — wraps provided bytes into an opaque VideoSegment handle (ADR-0162). Sensitivity: public \| consented \| private; non-public content is AES-256-GCM sealed at rest. State-carrying: interpreter/VM intercept before the generic fallback. | stable |

#### `memory` — 38 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `deref(...)` | 1 | — | `deref(hash)` — retrieve content by SHA-256 hash from ref store. | stable |
| `embed(...)` | 1 | `(String) -> List` | Embedding of `text` through the process-global manager (see model facts above). No new dependencies — a pure reuse of the ADR-0040 stack. | stable |
| `forget(...)` | 3..4 | — | The forgetting front door (№445, the canon §10.3): `forget(handle, key, grant, dry_run?)` — the ADR-0155 linear action over the typed Memory<K> lane with the fail-closed refusal ladder: the consent gate (a private container requires the active memory:<subject> consent — MEMORY_FORGET_CONSENT_REQUIRED + a memory.forget.denied record), the grant ladder (GRANT_MISSING / GRANT_INACTIVE / GRANT_SCOPE_MISMATCH — scope memory:forget:<container>; the grant is consumed on SUCCESS only), the retained VETO (MEMORY_RETAIN_PROTECTED). dry_run=true returns the preview {dry_run, container, root, deleted: [], poisoned: [...], batch_id} — no state change, no grant consumption (the №280 preview discipline); apply deletes the ROOT (soft — the ledger carries the content digests) and POISONS every derived entry: a poisoned survivor stays in the container but cannot materialize into any sink — memory_read/memory_export refuse with MEMORY_POISONED and the recall lane skips the quarantine. Ledger: memory.forget {container, targets, hashes, dry_run fact} + irreversible.memory_forget on apply. The legacy 1..2-argument forget(query, days?) surface is unchanged (№72). | stable |
| `kv_delete(...)` | 1 | `String -> Unit` | Deletes a key | stable |
| `kv_exists(...)` | 1 | `String -> Bool` | Checks whether a key exists | stable |
| `kv_get(...)` | 1 | `String -> String` | Reads a value (an empty string if the key is absent) | stable |
| `kv_list(...)` | variadic | `-> List` | Returns a list of all keys | stable |
| `kv_set(...)` | 2 | `String, String -> Unit` | Writes a key-value pair | stable |
| `mem_delete(...)` | 1 | `String -> String` | Equivalent to `kv_delete`, returns the deleted value | stable |
| `mem_get(...)` | 1 | `String -> String` | Equivalent to `kv_get` | stable |
| `mem_set(...)` | 2 | `String, String -> String` | Equivalent to `kv_set`, but returns the value written | stable |
| `memorize(...)` | 2..3 | `String, Float, String -> Unit` | Saves a fact with a priority (0.0-1.0) and a type. Example: `memorize("likes spicy food", 0.9, "persona")` | stable |
| `memory_boost(...)` | variadic | — | `memory_boost(id, amount?)` — boost a memory node's score by amount (default 0.1, capped at 1.0). Updates last_accessed timestamp. Returns Struct { id, new_score, access_count }. | stable |
| `memory_cascade_preview(...)` | 2 | — | `memory_cascade_preview(handle, key) -> Struct` | stable |
| `memory_decay(...)` | variadic | — | `memory_decay(lambda?)` — apply exponential decay to all memory node scores. `lambda` controls decay rate (default 0.01 = gentle). Formula: score *= e^(-lambda * hours_since_access). Returns Struct { decayed: <count>, nodes: <total>, edges: <total> }. | stable |
| `memory_export(...)` | 3 | — | `memory_export(handle, key, path) -> String` | stable |
| `memory_forget(...)` | 5..7 | `(String, String, List, Float, Float[, Bool[, List]]) -> Struct` | Managed forgetting with boundaries (supermemory forget-matching discipline; №280). `dry_run=true` (the DEFAULT — arity 5, or an explicit `true`) returns only candidates: `List[Struct{id, score}]` where `score` is the cosine similarity (best per id; ids deduplicated; already-forgotten ids are not candidates), `applied: 0`, `batch_id: ""`. Apply (`dry_run=false`) works STRICTLY over an explicit `ids` list taken from a preview — never over a re-searched query: every id is point-checked against the preview bounds (exists in the table, similarity ≥ `threshold` — the same computation as the preview, not a re-search), an unknown id or an id outside the bounds is a LOUD error BEFORE anything is written (atomic apply); the id count may not exceed `max_forget`. Soft delete: nothing is physically removed — applied ids go into the forget ledger `{table}__forgotten` (id, batch_id, reason, forgotten_at); `batch_id` (`MLOG-FORGET-<base32×26>`, 128 bits) is stamped on every applied id and returned; a repeated forget of the same id is a no-op (`applied: 0`, `batch_id: ""`). Loud refusals: `threshold` outside `[0, 1]`, `max_forget` non-integer / outside `[1, 10000]`, `ids` non-empty-violations (empty list, non-String element), `dry_run=false` without ids, `ids` together with `dry_run=true`, a `List` in the `dry_run` position, dimension mismatch, a missing table, sandbox violations (preview opens ForRead, apply opens ForWrite). Auto-forgetting (TTL, displacement by updates) is deliberately v2 / out of scope. | stable |
| `memory_forget_cascade(...)` | 3 | — | `memory_forget_cascade(handle, key, grant) -> Struct` | stable |
| `memory_keys(...)` | 1 | — | `memory_keys(handle) -> List<String>` | stable |
| `memory_open(...)` | 2 | — | `memory_open(subject, label) -> Memory` | stable |
| `memory_provenance(...)` | 2 | — | `memory_provenance(handle, key) -> List<String>` | stable |
| `memory_prune(...)` | variadic | — | `memory_prune(threshold?, min_age_hours?)` — remove dead memory nodes. `threshold`: minimum score to keep (default 0.05). `min_age_hours`: minimum age in hours before pruning (default 24, protects fresh entries). Returns Struct { pruned: <count>, remaining: <total> }. | stable |
| `memory_put(...)` | 3..5 | — | `memory_put(handle, key, value, parents?, opts?) -> Unit` №445: the optional opts Struct `{priority?, decay_rate?, ttl_secs?}` sets the activation attributes (the additive-arity precedent of №280's include_forgotten — indices stay stable). | stable |
| `memory_read(...)` | 2 | — | `memory_read(handle, key) -> String \| Secret` | stable |
| `memory_release(...)` | 2 | — | `memory_release(handle, key) -> Unit` | stable |
| `memory_retain(...)` | 2 | — | `memory_retain(handle, key) -> Unit` | stable |
| `memory_retain_ttl(...)` | 3 | — | The canon retain(memory, ttl) (№445): `memory_retain_ttl(handle, key, ttl_secs)` — gives ONE typed entry a lifetime; past the deadline the sweep auto-forgets it on the next read/keys/recall touch (the №280 v2 deferral lifted into the typed contour; the expiry is recorded as memory.ttl_expired {container, keys, hashes}). A repeat call MOVES the deadline. A POISONED entry refuses a new lifetime (MEMORY_POISONED). Records memory.retain_ttl. The deletion pin (memory_retain) and the TTL are independent. | stable |
| `memory_retained(...)` | 1 | — | `memory_retained(handle) -> List<String>` | stable |
| `memory_revise(...)` | variadic | — | `memory_revise(id, new_text, new_score?)` — update a node and resolve Contradicts. If the node contradicts others, the system keeps the higher-scoring belief and demotes the loser (score *= 0.3, adds Supersedes edge). Returns Struct { action, winner_id, superseded_id? }. | stable |
| `recall(...)` | 1..2 | — | Memory recall — the front door of memory (№442): the store lane (hybrid BM25+vector RRF on the TW; the VM-native twin) plus the typed lane; a query that names gated private memory (a private container's key, no active consent grant) refuses fail-closed (MEMORY_RECALL_CONSENT_REQUIRED — the refusal is a memory.recall.denied record); typed-lane hits carry the [MEM] provenance suffix (container/subject/label/time/taint); every call records memory.recall {query hash, containers, hits, consent fact}. | stable |
| `recall_top_k(...)` | 1..3 | `String, Float, String -> String` | Returns the top-K entries sorted by RRF score. A JSON array: `[{value, score, type, priority}]` (the interpreter's hybrid FTS5+cosine search; Bug #530: the VM now compiles the name and searches its own backend-local store with token-level scoring). An empty type searches across all types | stable |
| `ref(...)` | 1 | — | `ref(content)` — compute SHA-256 hash, store in KV, return hash string. Idempotent. | stable |
| `session_clear(...)` | 1 | `String -> String` | Deletes all of the session's data. Returns `"ok"` | stable |
| `session_get(...)` | 2 | `String, String -> String` | Reads a value from the session (an empty string if absent) | stable |
| `session_set(...)` | 3 | `String, String, String -> String` | Saves a value in the session | stable |
| `user_profile(...)` | 2 | `(String, String) -> Struct` | Deterministic profile of a container — "what we know about X" in ONE call (supermemory user-profiles pattern; №281), NO LLM call (LLM synthesis is deliberately out of Tier-1 scope — loud). Records are the container's KV entries written by `memorize`/`kv_set` (with `memory { persist: <db_path> }` pointing at the SAME file) under the convention `container:<container>:<bucket>:<key>` (string values): `static` = bucket `static` (long-lived facts), `dynamic` = bucket `dynamic` (current context), `buckets` = a Struct mapping every OTHER bucket name to its `List[Struct{key, value}]` (arbitrary topics); `count` = total records; entries sorted by key (deterministic). A profile with no records is EMPTY, not an error; an empty db without a `kv_store` table is also an empty profile; a malformed record (a key without `<bucket>:<key>` after the container prefix) is a LOUD data error. Container prefix = hard isolation: another container's records are physically invisible (never silently leaked). Results are cached in-process (perf-only) with invalidation on ANY kv write through builtins (generation counter) + the file mtime (external writes); the cache never changes semantics. Loud refusals: an empty container, `:` inside the container (key-convention separator), sandbox violations (ForRead — the file must exist). | stable |
| `vec_search(...)` | 4..5 | `(String, String, List, Float[, Bool\|Struct]) -> List` | Search over the stored table; returns at most `k` hits as `{id, distance, score}` structs (`score` ∈ [0,1] is the mode's normalized relevance — in `semantic` mode it is `1 − distance`; `distance` is the TRUE cosine distance in `semantic` mode and `1 − score` in `fts`/`hybrid` — not a physical distance, documented honestly). The optional fifth argument is type-disambiguated: a Bool is `include_forgotten` (№280, default `false` — ids recorded in the forget ledger are hidden; `k` is the per-arm/KNN sample size BEFORE the filter); a Struct is №281 opts `{include_forgotten?, mode?, scope?, query_text?}`: `mode` = `"semantic"` (default, pure KNN, vec0 `distance_metric=cosine`, nearest first) | stable |
| `vec_store(...)` | 4..5 | `(String, String, String, List[, String\|Struct]) -> Struct` | Stores `embedding` (a non-empty `List[Float]`) into the `vec0` table `table` of the SQLite file `db_path` (created on demand; the table with a metadata column `id` is created on first store with the dimension fixed from the first vector). `id` is the caller's string key (need not be unique — it is returned as-is by `vec_search`). №281: the optional fifth argument `payload` is either a String (the document text for the FTS5 arm of `fts`/`hybrid` search — stored in the shadow index `{table}__fts` keyed by `id`, the LAST text stored for an id wins) or a Struct `{text?, scope?}` — `scope` binds the table to a container namespace on first store (re-binding to another scope is a LOUD refusal; scope is a hard boundary, the containerTag analogue). Loud refusals: a dimension mismatch against the stored table dimension (the error names both numbers — vectors of different models must not be mixed), an empty embedding, a table name outside `[A-Za-z_][A-Za-z0-9_]*` (SQL identifier whitelist — the name is interpolated into DDL), an unknown opts field / a wrong-typed `text`/`scope` (fail-closed), sandbox violations. | stable |

#### `mtree` — 5 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `mtree_forget(...)` | 1 | `String -> Float` | Deletes a node by ID. Returns `1.0` if it existed, `0.0` if not | stable |
| `mtree_retrieve(...)` | 1..2 | `String, Float? -> String` | Searches the memory graph. `limit` defaults to 5. Returns a JSON array of nodes with metadata | stable |
| `mtree_stats(...)` | variadic | `-> Dict` | Returns `MemoryStats { l0_count, l1_count, l2_count, total_nodes, edges }` | stable |
| `mtree_store(...)` | 2 | `String, String? -> String` | Saves text as an L0 node. `source` defaults to `"user"`. Returns the node ID. The admission score is computed from length/uniqueness | stable |
| `mtree_summarize(...)` | variadic | `-> Unit` | L0 to L1 to L2 clustering. Groups L0 nodes into L1 summaries, L1 into L2. Idempotent — a repeat call recomputes the summaries | stable |

#### `orchestration` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `dag_phases(...)` | 1 | — | `dag_phases(dag)` — extract parallel execution phases from a DAG. | stable |
| `topo_sort(...)` | 1 | — | `topo_sort(dag)` — topological sort of a DAG. | stable |

#### `pdf` — 25 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `html_to_pdf(...)` | 2 | — | `html_to_pdf(html, path) → { path, size }` | stable |
| `pdf_add_image(...)` | 4..6 | — | `pdf_add_image(id, x, y, image_path [,width, height]) → { ok }` | stable |
| `pdf_add_page(...)` | 3 | — | `pdf_add_page(id, width, height) → { page }` | stable |
| `pdf_classify(...)` | 1 | `String -> Dict` | Classifies a PDF: TextBased / Scanned / ImageBased / Mixed. Keys: type, confidence, pages_needing_ocr, page_count | stable |
| `pdf_create(...)` | variadic | — | `pdf_create() → { id }` | stable |
| `pdf_delete_pages(...)` | 3 | — | `pdf_delete_pages(path, pages_json, output_path) → { ok, pages_remaining }` | stable |
| `pdf_draw_line(...)` | 5..6 | — | `pdf_draw_line(id, x1, y1, x2, y2, width) → { ok }` | stable |
| `pdf_draw_rect(...)` | 5..7 | — | `pdf_draw_rect(id, x, y, w, h, stroke, fill) → { ok }` | stable |
| `pdf_draw_table(...)` | 5..6 | — | `pdf_draw_table(id, x, y, col_widths_json, rows_json [,style_json]) → { ok }` | stable |
| `pdf_extract_images(...)` | 1..2 | — | `pdf_extract_images(path [,output_dir]) → [paths]` | stable |
| `pdf_extract_regions(...)` | 2 | `String, String -> List` | Extracts text regions with coordinates. A list of dicts: text, needs_ocr, ocr_reason, page, x, y | stable |
| `pdf_fill_form(...)` | 3 | — | `pdf_fill_form(path, fields_json, output_path) → { path, fields_filled }` | stable |
| `pdf_merge(...)` | 2 | — | `pdf_merge(paths_json, output) → { path, pages, size }` | stable |
| `pdf_metadata(...)` | 1 | — | `pdf_metadata(path) → { title, author, subject, creator, producer, pages, created, modified }` | stable |
| `pdf_ocr(...)` | 1 | `String -> Dict` | An OCR fallback for scans (requires `--features pdf-ocr` and a system Tesseract). Keys: markdown, ocr_confidence, pages_processed | stable |
| `pdf_page_numbers(...)` | 1..4 | — | `pdf_page_numbers(id [,format, x, y]) → { ok }` | stable |
| `pdf_rotate_page(...)` | 4 | — | `pdf_rotate_page(path, page_number, degrees, output_path) → { ok }` | stable |
| `pdf_save(...)` | 2 | — | `pdf_save(id, path) → { path, size }` | stable |
| `pdf_set_metadata(...)` | 3 | — | `pdf_set_metadata(path, key, value) → { ok }` | stable |
| `pdf_set_page_footer(...)` | 2..4 | — | `pdf_set_page_footer(id, text [,font, size]) → { ok }` | stable |
| `pdf_set_page_header(...)` | 2..4 | — | `pdf_set_page_header(id, text [,font, size]) → { ok }` | stable |
| `pdf_split(...)` | 3 | — | `pdf_split(path, ranges_json, output_dir) → { files, pages }` | stable |
| `pdf_to_markdown(...)` | 1 | `String -> Dict` | The full pipeline: classification + text extraction + Markdown. Keys: markdown, page_count, pdf_type, has_tables, confidence, processing_time_ms | stable |
| `pdf_watermark(...)` | 2..5 | — | `pdf_watermark(id, text [,font, size, opacity]) → { ok }` | stable |
| `pdf_write_text(...)` | 4..6 | — | `pdf_write_text(id, x, y, text, font, size) → { ok }` | stable |

#### `recipe` — 3 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `recipe_list(...)` | variadic | — | `recipe_list()` — return all known recipe names. args: [] (reads from recipe index key) | stable |
| `recipe_save(...)` | variadic | — | `recipe_save(name, description, skills, plan)` — persist a recipe. args: [name: String, description: String, skills: List, plan: Struct/any] Stores in KV under `__recipe:<name>` as JSON. Updates recipe index. | stable |
| `recipe_search(...)` | 1..2 | — | `recipe_search(query)` — search recipes by description similarity (substring match). args: [query: String] Iterates all recipes stored under `__recipe:*` in KV, returns matching ones. NOTE: This is a simplified implementation using substring matching. Full semantic search (cosine similarity) requires embedding infrastructure. | stable |

#### `reflex` — 12 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `reflex_bpe_decode(...)` | 2 | — | `reflex_bpe_decode(tokens: List<Float>, vocab: BpeVocab) -> String` | stable |
| `reflex_bpe_encode(...)` | 2 | — | `reflex_bpe_encode(text: String, vocab: BpeVocab) -> List<Float>` | stable |
| `reflex_bpe_save(...)` | 1 | — | `reflex_bpe_save(vocab: BpeVocab) -> Unit` (Наряд №195, ADR-0116) | stable |
| `reflex_bpe_train(...)` | 2 | — | `reflex_bpe_train(corpus: String, vocab_size: Float) -> BpeVocab` | stable |
| `reflex_detokenize(...)` | 1 | — | `reflex_detokenize(tokens) -> String` | stable |
| `reflex_list(...)` | variadic | `() -> List<String>` | Returns the names of all declared `reflex`/`reflex_seq` models in declaration order. Read-only — for monitoring, dashboards, an externally-checked `rollback_if`. | stable |
| `reflex_load(...)` | 1 | `(String) -> Reflex` | Loads the weights for a previously saved model and applies them to the *current* `reflex` declaration with the same name. Does not register a new model — it mutates the weights of the existing one. Errors on a shape mismatch if the declaration has changed. №825 (ADR-0200): the stored certificate is verified first — weights/embed mismatches always refuse, a stale spec refuses unless `--allow-stale`/`METALOGOS_ATTEST_ALLOW_STALE` (loudly audited); no certificate (pre-W1 weights) warns and continues with `cert: none`, `METALOGOS_ATTEST_STRICT=1` refuses (also for `unsigned` certificates) — the default flips strict one release after W1. | stable |
| `reflex_metrics(...)` | 1 | `(Reflex) -> Struct` | Read-only introspection: returns the model's metadata (NOT the weights, ADR-0114). `is_trained: Bool` (true if `last_metric` is set), `last_metric: Float\|Unit` (the last accuracy/loss, `Unit` if untrained), `input_size: Float`, `labels: List<String>`. Works for both `reflex` and `reflex_seq`. | stable |
| `reflex_predict(...)` | 2 | `(Reflex, List<Float>) -> Fluid` | Predicts for a new input. Returns a `Fluid` with one variant per label: `type_name: "Label"`, `value: String(label_name)`, `confidence: Float` (the softmax probability). Variants are sorted by descending confidence — `to_string(fluid)` shows the label with the highest confidence. | stable |
| `reflex_save(...)` | 1 | `(Reflex) -> Unit` | Saves the trained weights plus metadata to SQLite (configured via `memory { persist: "path.db" }`, ADR-0116). The key is the model's name from its declaration. Format checks: a `REFLEX_VERSION` or shape mismatch is an explicit error, not silent corruption. №825 (ADR-0200): when the model has a distilling learnable pattern, the save also writes the attestation certificate + the `reflex.attest` ledger anchor in the same transaction — a ledger failure is a loud save error (the artifact rule), and the weights are never stored without their certificate. | stable |
| `reflex_tokenize(...)` | 1 | — | `reflex_tokenize(text) -> List<Float>` | stable |
| `reflex_train(...)` | 5 | `(Reflex, List<List<Float>>, Float, String, Float) -> Struct` | Trains model `model` on `data`. Each row of `data` is `[features..., class_idx]` (the last element is the label index). An 80/20 holdout split (ADR-0115), a minimum of 10 examples. `epochs` is the number of epochs (>=0), `metric` is a metric name from `METRIC_REGISTRY` (usually `"accuracy"`), `threshold` is a 0.0..1.0 threshold for `threshold_met`. `learning_rate` is fixed at 0.1. | stable |

#### `registry` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `backend_list(...)` | variadic | — | `backend_list()` — the static backend registry as `List[Struct { name, class, weights_id, pin, license, license_note }]`. | stable |
| `backend_select(...)` | 2..3 | — | `backend_select(class, ladder, input?)` — the backend try-chain (Наряд №336, ADR-0165; the capability axis №973, ADR-0182 §3.2). Walks the ladder in priority order over the №333 registry SSOT; every rung attempt is an audit event (stderr line + the program-visible `attempts` list, №326 posture). | stable |

#### `security` — 21 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `approval_issue(...)` | 3 | — | `approval_issue(actor, target, ttl_seconds) -> Struct<TypedApproval>` — record the human's approval decision over `target` as a typed mandate. `ttl_seconds` 0 = no expiry window (the consent-ledger convention). The mandate covers the human-oversight carriers whose gate target matches (`carrier:<name>` — the wave-75 registry transaction); the gate verifies the window, the digest and the revocation AT CALL TIME. | stable |
| `approval_revoke(...)` | 1 | — | `approval_revoke(target) -> Float` — the human withdraws the consent: every LIVE mandate over `target` is marked revoked (permanent — a revoked mandate never revives). Idempotent; returns the revoked count. | stable |
| `canary_check(...)` | 2..3 | `String, String[, Struct] -> Struct` | Runtime leak detector: checks the LLM response for the canary marker — exact occurrence + resistant to trivial distortions (case, splitting by whitespace/punctuation). opts: `mode` ("exact" default; "zwsp" additionally ignores zero-width chars U+200B/200C/200D/2060/FEFF inside the marker — in "exact" they DELIBERATELY break the match). Returns `{leaked, id, position}` — position is the CHAR index of the first occurrence in the original text, -1.0 when clean. Leak → runtime CANARY_LEAK warning (stderr) + `llm_usage().canary_leaks` counter; statically, inside `if (r.leaked) {...}` the response is labeled «compromised channel» and sink usage warns CANARY_LEAK. Detector, NOT a gate. Unknown/malformed canary_id (a secret is not a canary) — loud error (№284) | stable |
| `canary_insert(...)` | 1..2 | `String[, Struct] -> Struct` | Embeds a random canary marker (`MLOG-CANARY-` + 26 base32 chars, 128-bit entropy) into untrusted text BEFORE sending it to the LLM. Returns `{marked_text, canary_id}`. opts: `count` (1..=4, default 1 — same id inserted count times), `position` ("random" | stable |
| `capability_state(...)` | 1 | — | `capability_state(c) -> Struct<CapabilityState>` — №844 (ADR-0203 §2.1): the LIVE typed view over the grant ledger — scope, class, ttl (the expiry instant), quota (the remaining uses NOW), revoked, state (active\|consumed\|revoked). Read-only: the view consumes NOTHING — the single consume points stay `grant_use` and the carrier gates' own post-success consumption. Accepts the Capability view and the opaque Grant handle (the migration 1:1 seam); an unknown id refuses GRANT_MISSING (fail-closed — a dead token does not fabricate a state). | stable |
| `consent_grant(...)` | 2..4 | — | `consent_grant(value, scope, subject?, ttl_seconds?)` — record the grant in the ledger; the value passes through with its consent scope extended (static: semantic.rs label_source). | stable |
| `consent_ledger_export(...)` | 1 | — | `consent_ledger_export(path)` — dump the ledger as JSON to a sandboxed path (FILE EGRESS — classified Sink, audited). Returns the written path. | stable |
| `consent_revoke(...)` | 1..2 | — | `consent_revoke(value, scope?)` — record the revocation (scope or ALL); the value is returned under the quarantine label — the flat cascade poisons every derivative through lattice absorption. | stable |
| `ledger_count(...)` | variadic | — | `ledger_count()` — number of records in the process-local journal. | stable |
| `ledger_export(...)` | 1 | — | `ledger_export(path)` — dump the verifiable JSONL chain to a sandboxed path. FILE EGRESS — classified Sink, audited. Returns the written path. | stable |
| `ledger_export_intoto(...)` | 1 | — | `ledger_export_intoto(path)` — dump the in-toto Statement profile (ADR-0157) to a sandboxed path. FILE EGRESS — classified Sink. | stable |
| `ledger_head(...)` | variadic | — | `ledger_head()` — the current head hash ("" for an empty journal). | stable |
| `ledger_incident_report(...)` | 1..2 | — | `ledger_incident_report(path, opts?)` — №1164 (issue #2470, волна W-G — G2, ADR-0246 §2.4): assemble the ONE-CONTOUR incident report (the verbatim chain + the trace rows + the anchor material + the SHA-256 digest pin) over the LIVE ledger contour and write it to a sandboxed path. FILE EGRESS — classified Sink, audited (the `ledger_export` posture). The opts argument is a CLOSED dictionary: `anchor_head` / `anchor_key` (the optional out-of-band pins — the runbook §3 form); an unknown field refuses loudly (the №1060/№284 form). The assembly shares the ONE library routine with the CLI — the surfaces cannot drift apart byte-wise (ADR-0246 §2.4); the fail-closed refusals ride the frozen №385 classes (ADR-0246 §2.3). | stable |
| `ledger_rotate(...)` | variadic | — | `ledger_rotate()` — append a key-rotation record (signed by the still-active key); returns the NEW key id. Subsequent records are signed by the fresh key (signer continuity, ADR-0167 §3.2). | stable |
| `ledger_snapshot(...)` | variadic | — | `ledger_snapshot()` — append a snapshot record pinning the head; returns the snapshot record hash (the `mlog ledger archive` anchor). | stable |
| `ledger_verify(...)` | 1 | — | `ledger_verify(path)` — Naryad #415 (P2-2 residue): READ (ingress, NOT egress) — a sandboxed read of an exported JSONL chain that returns the STRUCTURAL verification verdict as a `LedgerVerdict` struct: `ok`, `records`, `head_hash`, `distinct_keys`, `anchored_start`, `error_record` (1-based Float, or Unit when the fault is chain-level or absent), `error_reason` ("" when ok). The chain checks are the library's `ledger_verify` — the crypto is not re-implemented here. A missing file is a soft verdict (`ok=false`, "cannot read") per the №254 read contract; a sandbox escape stays a loud `[SANDBOX_VIOLATION]`. | stable |
| `likeness_challenge(...)` | 1..3 | — | `likeness_challenge(subject, scope?, ttl_seconds?)` — issue a one-time likeness challenge (ADR-0149 D1). | stable |
| `likeness_verify(...)` | 1..3 | — | `likeness_verify(challenge, subject?, scope?)` — consume the challenge, record the consent-ledger grant, return the opaque token. | stable |
| `quarantine_write(...)` | 1..2 | — | `quarantine_write(value, reason?)` — the quarantine sink: the ONLY legal egress for a poisoned value. Returns a machine id of the program-visible half of the event (deterministic, reset per program run on both backends — the golden-pair crosscheck requires it); the reason goes to the audit journal on stderr (№326 unconditional event), not into the return (№983). | stable |
| `safety_review(...)` | 3 | — | `safety_review(payload, doubles, note)` — the typed review wrap (№1038, ADR-0232 §2.3): the compile-observable carry the invariant demands on classify-derived egress. `needs_review` is ALWAYS true at construction — the wrap exists to mark the low-confidence egress; a false marker would be the fictitious form (the №717 posture). Pure: deterministic compute on in-program values. | stable |
| `verify_provenance(...)` | 2 | — | `verify_provenance(data, label)` — the tri-state provenance verify (№1149, issue #2422, ADR-0243 §4): returns the verdict word — `ok` (the label present, the digest equality holds at the use site), `tampered` (the covered bytes diverge from the pinned row — one bit is enough), `unsigned` (the label absent — a VERDICT, never a pass). `label` is the record digest of the boundary row — the SAME digest family the №1148 label channels carry (the `X-Content-Provenance` header value / the trailer's `AI-Attestation` digest). Every non-OK verdict announces loudly on stderr AND flags the bytes `unverified_provenance` (the session origin-digest registry) — the flagged bytes refuse at `db_execute` / `db_execute_with_grant` (fail-closed: the refusal happens at the sink regardless of what the program branches on; the refusal rides the frozen SINK_CLEARANCE semantics, no new deny word). The verify does NOT re-invent signatures — the label is a digest fact; the cryptographic signature lives in the attest contour (ADR-0206, №1143). | stable |

#### `session` — 8 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `session_duty_enter(...)` | 1 | — | `session_duty_enter(session) -> Bool` | stable |
| `session_duty_exit(...)` | 1 | — | `session_duty_exit(session) -> Bool` | stable |
| `session_interrupt(...)` | 2..3 | — | `session_interrupt(session, priority, reason?) -> String` | stable |
| `session_login(...)` | 2 | `String -> Session` | Creates a session for the user | stable |
| `session_logout(...)` | 1 | `Session -> Unit` | Destroys the session | stable |
| `session_poll_wake(...)` | 1 | — | `session_poll_wake(session) -> Struct \| Unit` | stable |
| `session_take_interrupt(...)` | 1 | — | `session_take_interrupt(session) -> Struct \| Unit` | stable |
| `session_wake(...)` | 2..3 | — | `session_wake(session, source, payload?) -> Number` | stable |

#### `std` — 11 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `__abs(...)` | 1 | — | `__abs(x)` — std-library primitive behind the std `abs` wrapper. | stable |
| `__clamp(...)` | 3 | — | `__clamp(x, lo, hi)` — std-library primitive behind the std `clamp` wrapper. | stable |
| `__first(...)` | 1 | — | `__first(list)` — std-library primitive behind the std `first` wrapper: the first element (soft-failure semantics of the std layer apply). | stable |
| `__join(...)` | 2 | — | `__join(list, sep)` — std-library primitive behind the std/string `join` wrapper: joins a List of strings with the separator. | stable |
| `__last(...)` | 1 | — | `__last(list)` — std-library primitive behind the std `last` wrapper: the last element (soft-failure semantics of the std layer apply). | stable |
| `__max(...)` | 2 | — | `__max(a, b)` — std-library primitive behind the std `max` wrapper. | stable |
| `__min(...)` | 2 | — | `__min(a, b)` — std-library primitive behind the std `min` wrapper. | stable |
| `__replace(...)` | 3 | — | `__replace(s, from, to)` — std-library primitive behind the std/string `replace` wrapper: replaces every occurrence of `from` with `to`. | stable |
| `__round(...)` | 1 | — | `__round(x)` — std-library primitive behind the std `round` wrapper. | stable |
| `__split(...)` | 2 | — | `__split(s, sep)` — std-library primitive behind the std/string `split` wrapper: splits on the separator into a List of strings. | stable |
| `__trim(...)` | 1 | — | `__trim(s)` — std-library primitive behind the std/string `trim` wrapper: strips leading and trailing whitespace. The `__` prefix marks a primitive used by `std/*.mlog` pattern wrappers (prefer the wrapper in user code). | stable |

#### `string` — 48 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `capitalize(...)` | 1 | — | `capitalize(s)` — uppercases the first character and lowercases the rest. | stable |
| `char_at(...)` | 2 | `String, Float -> String` | Returns the character at an index. An empty string on out-of-bounds | stable |
| `chomp(...)` | 1 | — | `chomp(s)` -- remove a single trailing newline (\n or \r\n). | stable |
| `contains(...)` | 2 | `String, String -> Bool` | Returns `true` if it contains it, `false` otherwise | stable |
| `ends_with(...)` | 2 | `String, String -> Bool` | Checks whether the string ends with a suffix | stable |
| `escape_html(...)` | 1 | `String -> String` | Escapes HTML special characters: `& < > " '` | stable |
| `escape_js(...)` | 1 | — | `escape_js(s) -> String` -- escape a string for safe insertion into JavaScript. Escapes: backslash, single quote, double quote, newline, carriage return, tab, line separator, paragraph separator, and NUL. | stable |
| `escape_json(...)` | 1 | `String -> String` | Escapes JSON special characters: `" \ \n \t \r` | stable |
| `format(...)` | variadic | — | `format(template, arg1, arg2, ...)` -- positional string interpolation. Replaces `{}` placeholders in template with arguments. Usage: format("Hello {}, you are {} years old", name, age) | stable |
| `fuzzy_find_best(...)` | 2 | — | `fuzzy_find_best(query, candidates)` — find the best match for `query` in a list of candidate strings. Returns a struct { index, candidate, score } or Unit if list is empty. | stable |
| `fuzzy_match(...)` | 2 | — | `fuzzy_match(a, b)` -- Jaro-Winkler similarity between two strings (0.0..1.0). Ported from OpenPlanter's wiki/matching.rs NameRegistry pattern. | stable |
| `hashline_edit(...)` | 2 | — | `hashline_edit(text, edits)` — apply edits to text using hashline-verified line references. `edits` is a list of structs, each with an `op` field ("set_line", "replace_lines", "insert_after") and corresponding fields. | stable |
| `hashline_read(...)` | 1 | — | `hashline_read(text)` — annotate each line with a 2-char CRC32 hash prefix. Output format: "N:HH\|content" per line. Inspired by OpenPlanter's tools.py hashline system for safe LLM editing. | stable |
| `index_of(...)` | 2 | `String, String -> Float` | Returns the position (in characters, not bytes) of the first occurrence, or `-1.0` | stable |
| `join(...)` | 2 | `List, String -> String` | Joins list elements with a separator. Default `","` | stable |
| `len(...)` | 1 | `String\|List -> Float` | Length of a string (characters) or a list (elements) | stable |
| `length(...)` | 1 | `String -> Float` | Length of the string in characters (Unicode-aware). Equivalent to `len()` | stable |
| `lines(...)` | 1 | — | `lines(s)` -- split string into list of lines (no trailing empty element). | stable |
| `lower(...)` | 1 | `String -> String` | Converts a string to lowercase | stable |
| `pad_left(...)` | 3 | — | `pad_left(s, n, fill)` -- left-pad string with fill character to length n. | stable |
| `pad_right(...)` | 3 | — | `pad_right(s, n, fill)` -- right-pad string with fill character to length n. | stable |
| `redact(...)` | 2 | `String, String -> String` | Masks PII/secrets with deterministic typed masks (`[REDACTED:sk-…abc4]`). mode: `"pii"` (email `***@***.tld`, phone, Luhn-validated cards with vendor, IBAN), `"secrets"` (sk-/AKIA/ghp_ keys, JWT, PEM, Bearer + entropy net: base64/hex runs ≥24 with digit+hex-letter), `"all"`. Unknown mode — loud error. The ONLY builtin whose `"secrets"/"all"` modes clear the `Secret` taint statically — «mask before sink» (ADR-0136); `LlmOutput` is never cleared by redact (only `render`). №284: canary markers `MLOG-CANARY-<id>` are NOT masked (canary ≠ secret — the marker survives redact so №284's invariant holds) | stable |
| `regex_captures(...)` | 2 | — | `regex_captures(pattern, text)` → List | stable |
| `regex_match(...)` | 2 | — | `regex_match(pattern, text)` → Bool | stable |
| `regex_replace(...)` | 3 | — | `regex_replace(pattern, text, replacement)` → String | stable |
| `repeat(...)` | 2 | — | `repeat(s, n)` -- repeat string n times. | stable |
| `replace(...)` | 3 | `String, String, String -> String` | Replaces all occurrences of `old` with `new`. Unicode-aware, works with Cyrillic and emoji | stable |
| `reverse(...)` | 1 | `String -> String` | Reverses the string (per character) | stable |
| `slugify(...)` | 1 | — | `slugify(s)` — URL-safe slug: lowercase, non-alphanumerics collapsed to single hyphens, leading/trailing hyphens trimmed. Cyrillic (Russian and Belarusian letters) is transliterated through the deterministic per-character table (N1, gh#1210): `slugify("Привет мир")` = `privet-mir`, `slugify("Щётка")` = `shchetka`. Other non-ASCII characters are dropped. | stable |
| `split(...)` | 2 | `String, String -> List` | Splits a string by a separator. An empty separator splits per character | stable |
| `squeeze(...)` | 2 | — | `squeeze(s, chars)` -- collapse consecutive identical characters from `chars`. | stable |
| `starts_with(...)` | 2 | `String, String -> Bool` | Checks whether the string starts with a prefix | stable |
| `str(...)` | 1 | `Any -> String` | Converts any value to a string | stable |
| `strip(...)` | 2 | — | `strip(s, chars)` -- remove characters from both ends of string. Naryad #277 (proptest no-panic): the ends are counted independently, so when the two strips overlap (string fully made of strip-chars, e.g. `strip("&", "Ⱥ&")`), `start > len - end` and the slice PANICKED. The correct contract (same as `str::trim_matches` with a set): both ends consuming the whole string yields the empty string. | stable |
| `substring(...)` | 3 | `String, Float, Float -> String` | Extracts a substring by character indices. Soft-failure: an empty string on out-of-bounds | stable |
| `text_chunk(...)` | 2..3 | `String, String[, Struct] -> List` | Structure-aware chunking for the RAG pipeline (№285, RecursiveCharacterTextSplitter-аналог без зависимостей). strategies: `"markdown"` (h1–h3 → sections with `header_path` = "H1 > H2 > H3" metadata ready for vec_store; long sections split by paragraphs; header lines are never torn — a header longer than the budget is a loud error), `"paragraph"` (blocks by double newline, small blocks merged within budget), `"fixed"` (windows with overlap). opts: `max_chars` (default 1200), `overlap` (default 100, CHARACTERS, applied at hard windowing; seam is word-aligned), `max_tokens?` — when set the budget is `token_count` (same SSOT estimate). Cascade "header → paragraph → newline → space" + greedy merge of small pieces. Every chunk: `{index, text, chars, tokens}` (+`header_path` for markdown). Loud errors: unknown strategy, `overlap >= max_chars` (or `>= max_tokens` in token mode), `max_tokens <= 0`, `max_chars <= 0`, unknown opts fields, opts not a Struct. Empty/short text → 1 chunk, not an error | stable |
| `title_case(...)` | 1 | — | `title_case(s)` — uppercases the first character of every word (previous character non-letter acts as the word boundary). | stable |
| `to_int(...)` | 1 | `String\|Float\|Bool -> Float` | Converts to an integer (truncates the fractional part). A NON-NUMERIC string is a LOUD failure: `[TYPE_MISMATCH]` pointing at `to_int_or` (№514). `Bool → 1.0/0.0` is a conversion | stable |
| `to_int_or(...)` | 2 | `String\|Float\|Bool, Float -> Float` | The EXPLICIT-silence twin of `to_int` (№514): the parsed/truncated value when the string parses, the default when it does not; announced on the audit stderr (`[TO_INT_OR]`). Non-scalar input stays LOUD | stable |
| `token_count(...)` | 1 | — | `token_count(text)` — estimate token count. Cyrillic: chars/2, Latin: chars/4. | stable |
| `trim(...)` | 1 | `String -> String` | Trims whitespace from the edges | stable |
| `trim_end(...)` | 1 | — | `trim_end(s)` — strips trailing whitespace (Unicode-aware). | stable |
| `trim_start(...)` | 1 | — | `trim_start(s)` — strips leading whitespace (Unicode-aware). | stable |
| `truncate(...)` | 2 | — | `truncate(s, max_len)` — cuts the string to at most `max_len` characters (char-wise) appending an ellipsis `…` when truncation happens; `max_len` 0 yields the empty string. | stable |
| `type_of(...)` | 1 | — | `type_of(value) -> String` — returns the runtime type name as a String. Useful for safe checking after json_get: `if type_of(x) == "Unit" { ... }` | stable |
| `upper(...)` | 1 | `String -> String` | Converts a string to uppercase | stable |
| `word_wrap(...)` | 2 | — | `word_wrap(s, width)` — reflows text to `width` columns without breaking words; errors on width 0. | stable |
| `words(...)` | 1 | — | `words(s)` -- split string into list of words by whitespace. | stable |

#### `stub` — 18 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `conv_add(...)` | 3 | — | VM-native conversation context (handled inside `src/vm.rs`, no host handler): appends a message to the conversation. | stable |
| `conv_context(...)` | 1 | — | VM-native conversation context (handled inside `src/vm.rs`, no host handler): returns the compacted conversation context window. | stable |
| `conv_end(...)` | 1 | — | VM-native conversation context (handled inside `src/vm.rs`, no host handler): closes the conversation. | stable |
| `conv_history(...)` | 1 | — | VM-native conversation context (handled inside `src/vm.rs`, no host handler): returns the conversation message history. | stable |
| `conv_start(...)` | 1 | — | VM-native conversation context (handled inside `src/vm.rs`, no host handler): opens a conversation by id. | stable |
| `deny_event(...)` | variadic | — | №392 DenyEvent — returns the typed deny event (`reason`, `sink`, `class`, `argument`, `label`, `line`, `human`) for the refusal being handled. Handler-scoped: intercepted by name inside `src/vm.rs` and `src/interpreter/execution.rs` (no host handler); outside an on_deny body it is a compile error and a loud runtime error. | stable |
| `deny_reason(...)` | variadic | — | №392 deny reason word — returns the `reason` string of the live DenyEvent (same vocabulary the audit check_ids use). Handler-scoped like deny_event; a match over it inside on_deny is checked for exhaustiveness. | stable |
| `event_count(...)` | variadic | — | VM-native event analytics (handled inside `src/vm.rs`, no host handler): counts events in the event log, optionally filtered by type. (The registry's old "planned, no handler" comment is stale — the VM implements it.) | stable |
| `event_sum(...)` | 2 | — | VM-native event analytics (handled inside `src/vm.rs`, no host handler): sums a numeric field across events of a type. | stable |
| `events_since(...)` | 1 | — | VM-native event analytics (handled inside `src/vm.rs`, no host handler): lists events since a sequence/timestamp marker. | stable |
| `find(...)` | 4 | — | VM-native entity-store query (handled inside `src/vm.rs`, no host handler): scans globals for Struct values matching (type, field, operator, threshold). | stable |
| `fit_to_budget(...)` | variadic | — | VM-native fluid-budget helper (handled inside `src/vm.rs`, no host handler): trims a List of items to fit a token budget. | stable |
| `inspect(...)` | 1 | `String -> Struct\|Unit` | Returns a pattern's statistics (ADR-0051): `examples_count`, `invocation_count`, `last_invocation_at`, `mode` (for learnable: TEACHING/DISTILLED). Soft-failure — a nonexistent pattern returns `Unit`, not an error | stable |
| `map(...)` | variadic | `List, String -> List` | Applies a pattern to each element (requires `import std/collections`) | stable |
| `query_row(...)` | variadic | — | VM-native DB helper (handled inside `src/vm.rs`, no host handler): executes an SQL query and returns the first row as a Dict. | stable |
| `query_scalar(...)` | variadic | — | VM-native DB helper (handled inside `src/vm.rs`, no host handler): executes an SQL query and returns the first column of the first row as a scalar. | stable |
| `resolve_skill_index(...)` | 1 | — | VM-native skill resolver (handled inside `src/vm.rs`, no host handler): resolves a skill index entry for the VM execution path. | stable |
| `skill_index_verify(...)` | 1 | — | №1073 (issue #2241) LIVE: `skill_index_verify(corpus_dir)` proves the program's `skill_index` declarations against the REAL corpus — every tier name (always skills + when_matches rules) must resolve to `<corpus_dir>/<name>.md` in the read sandbox (№131), the per-index chars/4 token estimate (the documented heuristic, LIM-SKV-1) must fit the declared `budget`, `when_matches` rules must carry non-empty triggers; a name in more than one tier is a warning, not a refusal. Returns the report Struct `{ok, checked, missing, over_budget, warnings}`. The typed refusals `[SKILLV_NO_CORPUS]` / `[SKILLV_NAME]` / `[SKILLV_MISSING]` / `[SKILLV_TRIGGER]` / `[SKILLV_BUDGET]` are branchable in `try` (the №1065 form). ONE shared dispatch on TW and VM (skill_verify.rs — parity by construction); the registry row is the fail-closed anchor (the №748 posture). | stable |

#### `svg` — 13 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `color_palette(...)` | 2 | `String, String -> Struct` | An HSL-cascade palette. `intent` in {calm, tension, energy, authority, warmth}, `mode` in {light, dark}. Output — 5 tokens (`paper`, `ink`, `accent`, `muted`, `rule`) | stable |
| `svg_callout(...)` | 5..6 | — | `svg_callout(x, y, w, h, text, id?)` — callout box with a dashed border and connector (visually distinct from solid diagram connections). | stable |
| `svg_canvas(...)` | 4 | `Float×2, String, List -> String` | A root `<svg>` (`viewbox` is structural) | stable |
| `svg_canvas_preset(...)` | 3 | `String, String, List -> String` | The same, with a named canvas size: `doc_inline` (960×600), `slide_16x9` (1280×720), `social_og` (1200×632), `print_a4_landscape`, `print_a4_portrait` | stable |
| `svg_circle(...)` | 4 | `Float×3, String×2 -> String` | A circle | stable |
| `svg_generate(...)` | 4 | `String, String, Float×2 -> String` | A procedural background. `kind` in {flow, grid, noise}. Deterministic (the same `intent` gives an identical result, no `rand`/system clock) | stable |
| `svg_group(...)` | 1..2 | `List, String -> String` | A group with an optional transform (`transform` is structural, like `d`) | stable |
| `svg_icon(...)` | 5 | `String, Float×3, String -> String` | A ready-made icon (60 names, №1042 — the vocabulary is generated by scripts/build-icons.py from vendor/icons/: Tabler Icons MIT outline glyphs rendered stroked, Simple Icons CC0 silhouettes rendered filled): server, laptop, phone, database, cloud, arrow-right, check, warning, user, document, api, payment, email, search, desktop, mobile, tablet, layers, branch, git-fork, terminal, chart, lock, key, globe, browser, file, folder, settings, filter, clock, calendar, cpu, network, shield, shield-lock, database-export, database-import, robot, brain, link, external-link, download, upload, docker, kubernetes, python, rust, mysql, postgresql, redis, nginx, kafka, elasticsearch, grafana, prometheus, react, node, github, linux | stable |
| `svg_line(...)` | 5..6 | `Float×4, String, Float -> String` | A line | stable |
| `svg_path(...)` | 2..3 | `String×3 -> String` | An arbitrary path. `d` is a structural argument, **not escaped**, a compile error on injection | stable |
| `svg_rect(...)` | 5..6 | `Float×4, String×2 -> String` | A rectangle | stable |
| `svg_sketchy_filter(...)` | 1..5 | `String, Float -> String` | A "hand-drawn" style SVG filter (`id` is structural) | stable |
| `svg_text(...)` | 5..6 | `Float×2, String, Float, String×2 -> String` | Text (auto-escaped) | stable |

#### `system` — 4 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `env(...)` | 1 | `String -> String` (→ `Secret` in an entity context) | Reads an environment variable. A MISSING variable is a configuration error: refused LOUDLY with `[ENV_NOT_FOUND]`, naming the variable and pointing at `env_or` (№481) — the old soft empty string masked misconfiguration silently. **Serve gate (naryad №259)**: inside serve route bodies `env()` is denied by default with a loud `ENV_NOT_PERMITTED` error — route code often receives untrusted input and must not read the process's secrets. Escape hatches (alternatives, not AND): `METALOGOS_SERVE_ALLOW_ENV=1` allows all env reads in route bodies, or `METALOGOS_ENV_ALLOWLIST="NAME1,NAME2"` allows exactly the listed names. Outside serve (`mlog run`, `mlog check`, repl, serve top level) the read is ungated, as before. The denial is identical for existing and non-existing names (the gate runs before the read).  See also the exec gates (`EXEC_NOT_PERMITTED`, naryad №253) in the threat model. **Hardcoded-secret gate (naryad №458)**: a string LITERAL in a high-precision provider token format (`ghp_`/`github_pat_`/`sk-ant-`/`AKIA`/`ASIA`/`xox[bpa]-`/`glpat-`/`AIza`/PEM headers, at the audit's length thresholds) refuses COMPILE-TIME with `HARDCODED_SECRET` (Category A) on run/compile/serve/mcp-serve — the escape crane is reading secrets through `env()` (this builtin) or binding them to a `Secret`-typed entity; EXAMPLE-marked fixture placeholders (the AWS docs key convention) stay clean, and the name heuristics (`api_key`, `token=`) remain a warning-level `mlog audit` finding, not a block | stable |
| `env_or(...)` | 2 | `String, String -> String` (→ `Secret` in an entity context) | The EXPLICIT-silence twin of `env` (№481): the variable's value when set, the default when missing — the `_or` suffix carries the silent-default semantics IN THE NAME (the audit 25.09 §3.9 naming rule). Every firing of the fallback is announced on the audit stderr (`[ENV_OR] '<name>' is not set — using the explicit default`; the №326 op-log posture — the VALUE is never logged, only the variable name). The SAME №259 serve gate applies — explicit silence never bypasses the env policy. Migration honesty: programs that relied on the old `env()` empty-string default switch to `env_or(name, "")` | stable |
| `policy_check(...)` | 1 | `String -> Dict` | Checks a command against policy: heredoc `<<`, pipe ` | stable |
| `replay_snapshot(...)` | 1 | `List -> Dict` | Serializes a list of values into a JSON snapshot. Returns `ReplaySnapshot { seq, items, json, created_at }`. seq=0 is a full snapshot, seq=N is a delta | stable |

#### `telemetry` — 8 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `log_error(...)` | 1..2 | — | `log_error(msg, fields?)` — the error-level structured record (№1036, ADR-0228): the same lane contract as log_info. Returns Unit. | stable |
| `log_info(...)` | 1..2 | — | `log_info(msg, fields?)` — the info-level structured record (№1036, ADR-0228): the message and the optional Struct field map go to the process journal. The confidentiality-only lane: the labeled values refuse [CLEARANCE] — no implicit redact; the untrusted values pass (logging request data is the primary use). Returns Unit. | stable |
| `log_warn(...)` | 1..2 | — | `log_warn(msg, fields?)` — the warn-level structured record (№1036, ADR-0228): the same lane contract as log_info. Returns Unit. | stable |
| `metric_counter(...)` | 1..2 | — | `metric_counter(name, delta?)` — increments the named process counter (№1036, ADR-0228): the delta defaults to 1.0, must be finite; returns the NEW total (the honest read-back). The aggregate (count, sum) lives in the process registry. | stable |
| `metric_get(...)` | 1 | — | `metric_get(name)` — the aggregate of the named counter as a Struct with the fields `count`, `sum`, `min`, `max` (the same four numbers the process-statics keep for №1036). An unknown name returns Unit — the absence is a VALUE (the `kv_get` form), not an error: the caller branches on it. The counter/histogram split shares the map: a name fed by both forms reports the joined aggregate (count = the number of recorded observations, sum = the delta/histogram sum, min/max = the histogram bounds — a pure counter keeps min=max=0.0 until a histogram observation arrives, the honest zeros of the №1036 registry). | stable |
| `metric_histogram(...)` | 2 | — | `metric_histogram(name, value)` — records ONE observation into the named aggregate (№1036, ADR-0228): the process keeps (count, sum, min, max); the value must be finite. Returns Unit. | stable |
| `metric_list(...)` | variadic | — | `metric_list()` — the counter names of THIS process, in the registry order (the BTreeMap keeps them sorted — the deterministic listing the dashboards and the self-audit need). The journal read stays absent: names only, no payloads (ADR-0228 §5). | stable |
| `trace_span(...)` | 1..2 | — | `trace_span(name, fields?)` — records ONE span-start point (№1036, ADR-0228): the name and the optional Struct field map go to the journal. No open/close pairing in the wave's scope — the point-record semantics are documented in ADR-0228 §5. Returns Unit. | stable |

#### `template` — 1 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `template_render(...)` | 2 | `String, Struct -> Html` | A separate engine (not an extension of `render()`): `{{ var }}` (escaped), `{{{ var }}}` (unescaped), `{{#if}}/{{else}}`, `{{#each}}`. The filter pipe refuses loudly in template STRINGS (№695: the safe stage lives in template declarations, where the Html typing can hold). Template content is trusted author code, not scanned by the lint | stable |

#### `test` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `assert_contains(...)` | 2 | `Any, Any -> Unit` | Panics if the string representation of `needle` is not found in `haystack` | stable |
| `assert_eq(...)` | 2 | `Any, Any -> Any` | A runtime equality assertion. Returns actual on success, panics with `actual != expected` | stable |

#### `time` — 15 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `add_days(...)` | 2 | `Float, Float -> Float` | Adds `days` to a timestamp. Negative `days` subtracts. `ts + days * 86400` | stable |
| `add_hours(...)` | 2 | `Float, Float -> Float` | Adds `hours` to a timestamp. Negative `hours` subtracts. `ts + hours * 3600` | stable |
| `date_diff_days(...)` | 2 | — | `date_diff_days(a, b)` — the SIGNED fractional difference of two Unix timestamps in days: (a − b)/86400 (positive when a is later). No rounding — the consumer (the response-age decay, the synodic-month arithmetic) owns the rounding policy. Non-finite inputs are a loud [DATE_INVALID] refusal (NaN would poison the arithmetic silently). Pure function (№316). | stable |
| `date_format_iso(...)` | 1 | — | `date_format_iso(t)` — format a Unix UTC timestamp as the canonical RFC 3339 UTC string "YYYY-MM-DDTHH:MM:SSZ". The display is UTC (the Z form); the sub-second part of the input is truncated at DISPLAY only — the arithmetic surfaces (date_diff_days, the raw timestamp) keep full precision. An out-of-range or non-finite timestamp is a loud [DATE_INVALID] refusal. Pure function (№316). | stable |
| `date_parse_iso(...)` | 1 | — | `date_parse_iso(s)` — parse an ISO-8601/RFC 3339 datetime string and return the Unix UTC timestamp as Float seconds (microsecond precision). Accepted: the full RFC 3339 form (Z or ±HH:MM — the offset is honored and converted to UTC), the naive datetime with a T or space separator (interpreted as UTC — never the machine's local zone), and the date-only form (midnight UTC). An invalid string is a LOUD typed refusal stamped [DATE_INVALID] — never a zero date. Pure function (parsing already-present bytes, №316). | stable |
| `date_parts(...)` | 1 | `Float? -> Dict` | Returns `DateParts { year, month, day, hour, minute, second, weekday }`. `timestamp` defaults to the current moment | stable |
| `days_between(...)` | 2 | `Float, Float -> Float` | The absolute difference between two timestamps, in days. ` | stable |
| `days_in_month(...)` | 2 | `Float, Float -> Float` | The number of days in a month. `month` is 1-12. Errors if the month is out of range. Accounts for leap years | stable |
| `format_date(...)` | 2 | `String?, Float? -> String` | Formats a timestamp using a strftime string. `fmt` defaults to `"%Y-%m-%d %H:%M:%S"`. `timestamp` defaults to the current moment | stable |
| `is_leap_year(...)` | 1 | `Float -> Bool` | `true` if the year is a leap year (Gregorian rules) | stable |
| `now(...)` | variadic | `-> Float` | The current Unix timestamp, in seconds | stable |
| `now_unix(...)` | variadic | — | `now_unix()` — the current Unix timestamp as Float (seconds since the epoch; UTC by definition — a Unix timestamp has no timezone). The UTC-facing twin of `now()` (the same read, the honest name for the consumer's UTC-first arithmetic). | stable |
| `sleep(...)` | 1 | `Float -> Unit` | Blocks the current thread for `seconds` seconds. Use carefully in `mlog serve` — it blocks request handling | stable |
| `time(...)` | variadic | `-> Float` | The current Unix timestamp (seconds since the epoch). High precision (sub-second) | stable |
| `weekday_name(...)` | 1 | `Float -> String` | The weekday's name (localized via chrono::Local). E.g. `"Monday"` | stable |

#### `tokens` — 1 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `diagram_style(...)` | 1 | `String×5 -> Struct` | A validator for manually specified tokens (without generating via `color_palette`) | stable |

#### `vault` — 3 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `config_load(...)` | 1 | — | `config_load(path)` — load a JSON or YAML config file and return as struct. | stable |
| `semantic_search(...)` | 3 | — | `semantic_search(query, documents, top_k)` — semantic similarity search. | stable |
| `vault_validate(...)` | 2 | — | `vault_validate(config, required_fields)` — validate a loaded config against required fields. | stable |

#### `video` — 3 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `av_mux(...)` | 2 | — | `av_mux(video, audio)` — deterministic `.mlgv.av` sidecar container pairing VideoId ↔ AudioId with frame-aligned timestamps (ADR-0151 D4). | stable |
| `video_export(...)` | 2 | — | `video_export(handle, path)` — signed-by-construction `.mlgv` container: manifest + watermark embedded, unsigned export does not exist (runtime gate VIDEO_UNSIGNED_EXPORT, ADR-0151 D5; contract test pins it). | stable |
| `video_understand(...)` | 1..3 | — | `video_understand(segment, prompt?, model?)` — the video-understanding backend call (№408). `segment` is the segment payload reference (String; a `VideoSegmentId` surface) OR a `VideoFrame` media handle (№939, ADR-0182 §3.3 step 3) OR a `VideoSegment` media handle (№945, ADR-0182 §7.3 — the consumer-path completion: the handle family's fourth member joins the backend-input line; the multi-form overload posture of №493 — the handle forms ADD capability, the String golden behavior is untouched — the №706 mock golden, the №697 real-path posture and the №939 VideoFrame goldens included). A handle materializes through the store's sanctioned read path (sealed entries decrypt only inside the sanctioned consumer — the PROCESSING posture, not byte egress); the handle's static label joins the result's label through the existing №323 inference (private segment in → private description out, both twins ride the same carrier). The §3.2 fail-closed selection (№945): a handle call names a media capability — the selected record must declare it (a VideoSegment-handle call on a record without the VideoSegment capability refuses loudly, never steps sideways). `prompt` is the comprehension question (e.g. "what happens in this clip"); `model` defaults to the registry canon `qwen2.5-vl-7b-instruct` (weights: qwen2.5-vl-7b-instruct, Qwen/Qwen2.5-VL-7B-Instruct). | stable |

#### `vision` — 6 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `ai_vision_classify(...)` | 1..2 | — | `ai_vision_classify(image, model?)` — the typed top-k classification (№1038, ADR-0232 §2.1). Returns `List<Struct<Classification{species_id, confidence, doubles}>>`: rows at confidence < the passport threshold carry a NON-EMPTY `doubles` list (the alternative candidates); rows at or above carry the empty list. The threshold reads THROUGH the passport key (the №838 posture — one source of truth): no passport, or a passport without the calibration, refuses LOUDLY (fail-closed — the program cannot classify with an uncalibrated model). | stable |
| `ocr_extract(...)` | 1..3 | — | `ocr_extract(image, lang?, model?)` — the OCR backend call (№407). `image` is the image payload reference (String) OR an `Image` media handle (№599, ADR-0182 §3.3 step 1 — the store-backed bridge, the vision_understand overload posture verbatim). `lang` is the recognition language hint (e.g. "eng"); `model` defaults to the registry canon `trocr-base-printed` (weights: trocr-base-printed, microsoft/trocr-base-printed). | stable |
| `vision_list(...)` | variadic | — | Last-resort stub — real path is the intercepted `vision_list_dispatch`. | stable |
| `vision_load(...)` | 1 | `(String) -> Vision` | **Loading an artifact from the program's database** (#242, R6.1): exactly the bytes and the manifest that were saved (provenance persistence neither regenerates nor supplements them). Inserted into the session's registry with a new, monotonic id. Loud refusals: no database, an unknown name (with a list of what is saved), a malformed manifest JSON in the database (silent degradation to unsigned is forbidden). An artifact with `manifest: None` loads as-is and is still refused by a signed `vision_export` (`VISION_UNSIGNED_EXPORT`) — and, since №320/ADR-0152, by `vision_export_raw` too (`MEDIA_SYNTHETIC_UNMARKED`: unmarked media is treated as synthetic) — #241's backstop survives persistence. | stable |
| `vision_save(...)` | 2 | `(Vision, String) -> String` | **SQLite persistence of an artifact** (#242, R6.1). Writes the artifact (a PNG as a BLOB plus a JSON provenance manifest) to the program's database (the `db { url: "sqlite:..." }` declaration) — the `vision_artifacts` table, whose persistent key is `name` (the registry id is a session-scoped handle and is not persisted). Loud refusals: no database (with a hint at the declaration), an empty name, a name collision (a silent overwrite would be a silent loss of the provenance chain; upsert/delete are out of scope for #242), an unknown handle. A verbatim round trip: the `timestamp` and the manifest's fields are not regenerated. | stable |
| `vision_understand(...)` | 1..3 | — | `vision_understand(image, prompt?, model?)` — the vision-understanding backend call (№334). `image` is the image payload reference (String) OR an `Image` media handle (№599, ADR-0182 §3.3 step 1 — the multi-form overload posture of №493: the handle form ADDS capability, the String golden behavior is untouched). A handle materializes through the store's sanctioned read path (sealed entries decrypt only inside the sanctioned consumer — the PROCESSING posture, not byte egress); the handle's static label joins the result's label through the existing №323 inference (private image in → private description out). `prompt` is the question about the image; `model` defaults to the registry canon `molmoact2` (weights: molmoact2, allenai/MolmoAct2). | stable |

#### `voice` — 11 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `duplex_open(...)` | 1..2 | — | `duplex_open(session, priority?) -> Duplex` | stable |
| `duplex_state(...)` | 1 | — | `duplex_state(duplex) -> Struct` | stable |
| `listen_start(...)` | 1..2 | — | `listen_start(duplex, priority?) -> Struct` | stable |
| `listen_stop(...)` | 1 | — | `listen_stop(duplex) -> Struct` | stable |
| `omni_ask(...)` | 1..3 | — | `omni_ask(prompt, media?, model?)` — the omni-class backend call (№334): a prompt with an OPTIONAL media payload reference — a String OR an `Audio` media handle (№938, ADR-0182 §3.3 step 2 — the same overload posture as `stt_transcribe`: the handle form ADDS capability, the String golden behavior is untouched; a handle materializes through the store's sanctioned read path, the call is PROCESSING, and the handle's static label joins the result's label through the №323 inference). Defaults to the registry canon `nemotron-omni`. | stable |
| `speak_start(...)` | 2..3 | — | `speak_start(duplex, text, priority?) -> Struct` | stable |
| `speak_stop(...)` | 1 | — | `speak_stop(duplex) -> Struct` | stable |
| `stt_transcribe(...)` | 1..2 | — | `stt_transcribe(audio, model?)` — the STT-class backend call (№334). `audio` is the audio payload reference (String) OR an `Audio` media handle (№938, ADR-0182 §3.3 step 2 — the multi-form overload posture of №493: the handle form ADDS capability, the String golden behavior is untouched). A handle materializes through the store's sanctioned read path (sealed entries decrypt only inside the sanctioned consumer — the PROCESSING posture, not byte egress); the handle's static label joins the result's label through the existing №323 inference (private audio in → private transcript out). `model` defaults to the registry canon `whisper-turbo` (weights: whisper-large-v3-turbo). | stable |
| `tts_generate(...)` | 2..4 | `String, String[, String][, String] -> String` | Speech synthesis WITHOUT delivery (Naryad #279): writes the audio file into the file sandbox (write_file semantics, Naryad #252) and returns the sandbox-relative path — feed it to `read_file`/`send_document` yourself. Providers v1: `"openai"` (default); `model`: `tts-1` (default) / `tts-1-hd` / `gpt-4o-mini-tts`. Key: `METALOGOS_TTS_API_KEY` (falls back to `OPENAI_API_KEY`); `METALOGOS_TTS_BASE_URL` overrides `https://api.openai.com/v1` (mock servers / self-host proxies) — `/audio/speech` is appended. Output format: provider default (MP3) | stable |
| `tts_send(...)` | 4..5 | `String, String, String, String[, String] -> String` | Delivery convenience: synthesizes speech (delegates to the same exchange as `tts_generate` — `tts-1`, base-URL/key overrides behave identically) and sends the audio to a Telegram chat (`sendVoice`; optional 5th arg `"audio"` switches to `sendAudio`). Key: `METALOGOS_TTS_API_KEY` (falls back to `OPENAI_API_KEY`). For synthesis without delivery use `tts_generate` | stable |
| `whisper_transcribe(...)` | 3..4 | `String, String, String[, String] -> String` | Downloads a voice message from Telegram by `file_id`, sends it for transcription to the Whisper API. `provider`: `"openai"` (default) or `"groq"`. `METALOGOS_STT_BASE_URL` overrides the transcription API base (mock servers / self-host proxies) — `/audio/transcriptions` is appended. Returns the recognized text. Arity 3..4 — the registry used to declare min 1 while the runtime always required 3 (Naryad #279 fact-check fix; a 1-arg call now fails `mlog check` on statics instead of exploding at runtime) | stable |

#### `waves` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `wave_plan(...)` | 1..2 | `String, String -> Struct<WavePlan>` | The plan over the ticket document; the optional attempt is `{ticket, outcome: ok\|fail\|resume, cost?, evidence?, max_attempts?, budget_limit?}` — the ONLY way a ticket moves. Refusals: `[WAVE_CYCLE]`, `[WAVE_CONTRACT]`, `[WAVE_ATTEMPT]` | stable |
| `wave_report(...)` | 1..2 | `String, String -> String` | The wave report as Markdown: the verdict, the per-ticket status table, the order, the escalations, the evidence, the violations; the second argument is the wave name (default `wave`) | stable |

#### `web` — 39 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `feed_parse(...)` | 1 | — | `feed_parse(xml) -> List<Struct<FeedItem>{title, link, published, summary, id}>` — RSS 2.0 and Atom 1.0 detected by the root element; neither → a loud error naming the two supported shapes. | stable |
| `form_data(...)` | 0..1 | `-> Struct {FormData}` / `String -> String \| Struct {FileField}` | The multipart form ingress (№1060, ZG-12): off the server both forms return the empty `FormData` struct (the historical stub contract). Over `mlog serve` with a `multipart/form-data` request: `form_data()` returns the WHOLE form state — text fields ride as plain `String` values, FILE fields ride as the typed `FileField` struct `{filename, size, sha256, content}` where `sha256`/`size` are taken over the RAW bytes and `content` is the OPAQUE `Secret` value (the conservative №1033 secret floor — the bytes never leave the process: to_string over it renders the typed `[Secret]` marker, never the data; an egress of the content needs the №1032 matrix string). The server parser is the hand-rolled RFC 2046 reader (no new dependency): a CR/LF inside a filename or boundary refuses loudly `[MPART_MALFORMED]` (the header-injection defense, the RUSTSEC-2026-0668 class), client-supplied path components are stripped from `filename`, and a malformed body refuses WITHOUT truncation — no partial form state is set (400). A repeated field name keeps the LAST occurrence. The request body limit is `max_body_bytes: N` in the `mlogserver` block (default: the loud №255 2 MiB — a body over the limit is refused 413, never silently truncated) | stable |
| `geo_distance(...)` | 2..5 | — | `geo_distance(lat1, lon1, lat2, lon2, unit?)` — haversine distance. unit: "km"(default), "mi", "nm", "m". | stable |
| `geo_ip(...)` | 0..1 | — | `geo_ip(ip?)` — geolocate by IP. Uses ip-api.com (free, no key). Returns Struct {ip, city, region, country, country_code, lat, lon, isp, timezone}. | stable |
| `html_links(...)` | 2 | — | `html_links(html, base_url) -> List<Struct<HtmlLink>{href, text}>` — every <a> with a resolvable href; the hrefs are ABSOLUTE (resolved against base_url), only http/https survive — `javascript:` (and any other scheme) is DROPPED by contract. The base_url must itself be an http/https URL (loud otherwise). | stable |
| `html_render(...)` | 3 | `String, Float×2 -> String` | A screenshot via a headless browser (`METALOGOS_BROWSER_BIN`, no default path). The only function in this family that spawns an external process — via `exec_restricted` (argv, not a shell). Network isolation is not guaranteed at the OS level — the input must be self-contained HTML | stable |
| `html_select(...)` | 2 | — | `html_select(html, css) -> List<Struct<HtmlMatch>{tag, text, attrs, html}>` — every element matching ANY comma-separated selector (document order). The loud limits: the 5 MiB input, the 10 000-node result. | stable |
| `html_text(...)` | 1..2 | — | `html_text(html, css?) -> String` — the normalized concatenated text of the matched elements (no selector = the whole document). The script/style subtrees NEVER contribute; whitespace runs collapse. | stable |
| `http_download(...)` | 2..3 | `String, String -> Bool` | Downloads `url` into `dest_path` (the path must be inside the write sandbox). Returns `true` on success, `false` on any failure (network error, HTTP 4xx/5xx, sandbox violation, write error — the soft-failure contract). The URL is SSRF-gated like the other egress builtins: a blocked address is a LOUD `SSRF guard` error, not a silent `false` (naryad №261). 30s timeout | stable |
| `http_get(...)` | 1..4 | `String -> String` | A GET request. 30s default timeout. Errors on status >= 400. №592 outcome taxonomy (branchable via `try{}`): `[HTTP_TIMEOUT]` the per-call deadline expired, `[HTTP_CONNECT]` the transport failed (DNS/refused/reset/mid-response break), `[HTTP_STATUS]` the server answered >= 400 | stable |
| `http_post(...)` | 2..6 | `String, String -> String` | A POST request. Content-Type defaults to `application/json`. 30s timeout. Errors on status >= 400 | stable |
| `http_post_multipart(...)` | 2..4 | `String, Struct, Struct, Struct? -> String` | A multipart POST. `fields` are text fields (a Struct), `files` are file fields (a Struct, whose values are file paths). File paths must be inside the read sandbox (relative paths); absolute paths, `..` and sandbox escapes are a loud `[SANDBOX_VIOLATION]` error. 120s default timeout. №1060 (ZG-12): the optional 4th argument is the CLOSED opts dictionary `{max_bytes, timeout_ms}` — an unknown field refuses `[MPART_OPTS_UNKNOWN_FIELD]`, a non-whole/negative value refuses `[MPART_OPTS_BAD_VALUE]`, a non-Struct opts refuses `[MPART_OPTS_SHAPE]`; `max_bytes` is the cumulative raw-bytes cap checked BEFORE any send (a breach refuses `[MPART_BODY_TOO_LARGE]` — never a silent truncation). Absent opts keep the historical behavior verbatim | stable |
| `http_post_stream_close(...)` | 1 | — | `http_post_stream_close(handle) -> Struct<StreamSummary>\|Unit` — release the slot: the summary when a stream was live (the bytes/chunks read), Unit when nothing was open. | stable |
| `http_post_stream_next(...)` | 1 | — | `http_post_stream_next(handle) -> Struct{chunk, bytes}\|Unit` — the next chunk (up to 4KiB) against the remaining budget; the over-cap refuses loudly and drops the connection; the EOF reads Unit. | stable |
| `http_post_stream_open(...)` | 3 | — | `http_post_stream_open(url, body, opts) -> Struct<StreamHandle>` — the mandatory-limits streaming POST open: the connection opens, the request goes out, the response reader parks in the process slot. | stable |
| `json_body(...)` | variadic | `-> Struct {JsonBody}` | Parses JSON from the request body | stable |
| `query_param(...)` | 1 | `String -> String` | Gets a query parameter from the URL. `curl "localhost:8080/search?q=hello" -> query_param("q") == "hello"`. An empty string if the parameter is absent. Percent-decoding: RFC 3986 bytes reassembled as UTF-8 (`%D0%B6` → `"ж"`), `+` → space (form-urlencoded convention), invalid escapes pass through literally, invalid UTF-8 is lossy — see the §4.13 note (Naryad #257) | stable |
| `render(...)` | 2..3 | `String, String, Any, ... -> Html` | Renders a template, substituting `{{ var }}` variables (HTML-escaped), `{{{ var }}}` variables (RAW — №685: the raw parameter must be declared `Html` and the value built by an explicit Html producer, e.g. a nested `render`; anything else refuses at start with `RAW_INSERT_NOT_HTML` on both backends, and the raw positions CONDUCT the taint instead of lifting it) and `{{ var \| safe }}` variables (RAW — №695, ADR-0188 phase 2: the safe stage, the escape-exempt; the parameter must be declared `Html` — `SAFE_PIPE_NOT_HTML` on both backends otherwise — and the value must be the opaque `Html`; every unrecognized pipe form refuses loudly). The arguments after the template name are POSITIONAL: one value per template parameter, in the template's declaration order (№1024, the M1-4 audit — the wrong count refuses loudly naming the expected parameters and the actual count, e.g. `expected 2 argument(s) for params [\"a\", \"b\"], got 4`) | stable |
| `request_body(...)` | variadic | — | `json_body()` / `request_body()` — raw body of the current route request, parsed as JSON into a `Dict` Struct; `request_body` is the explicit-name alias. Result carries `UserInput` taint (untrusted request data). | stable |
| `request_header(...)` | 1 | `String -> String` | Gets a request header from the current route request by a case-insensitive name. The empty string when the header is absent or no route context is set (fails closed — see `examples/telegram_webhook_secret.mlog`). The result carries `UserInput` taint — validate before deciding; compare secrets with `ct_eq` (N2) | stable |
| `require(...)` | 1..2 | `Bool -> Unit` | A runtime assertion. Errors if `false` | stable |
| `respond(...)` | 1..2 | `String -> HttpResponse` | Builds an HTTP response. Format: `"200 OK"`, `"404 Not Found"`, etc. The response carries the provenance label headers (№1148): `X-Content-Provenance` (the boundary record digest) and `Content-Signature` (`hmac-sha256=<hex>` over the response bytes under `METALOGOS_ATTEST_KEY` — unset = the honest dev state without the keyed header; malformed = a loud refusal) | stable |
| `respond_html(...)` | 1..2 | `String -> HttpResponse`; `String, String -> HttpResponse` | Three forms (#892). **1-arg:** the whole argument is the HTML body, status 200. **2-arg, first arg is a status** (opens with "200", "404 Not Found", …): the legacy documented form — the second argument is the body VERBATIM. **2-arg, first arg is not a status:** the (title, body) form — a full HTML document is built (the title renders at the top of `<body>` verbatim and tag-stripped into `<head><title>`). All three serve `Content-Type: text/html; charset=utf-8`. **The 2-arg form is DEPRECATED (№565)** — the sense is read from the first argument's CONTENT (a number-like string becomes a status, anything else a title); a semantic warning fires when the first argument is not a string literal; migrate to `respond_html_status` / `respond_html_doc` (removal no earlier than one release with the warning) | stable |
| `respond_html_doc(...)` | 2 | `String, String -> HttpResponse` | The EXPLICIT document form (№565): the first argument is a TITLE — never read as a status, never dropped. Full HTML document (the title renders at the top of `<body>` verbatim and tag-stripped into `<head><title>`), status 200. `Content-Type: text/html; charset=utf-8`; the HTML egress gates treat it exactly like `respond_html` | stable |
| `respond_html_status(...)` | 2 | `String \| Float, String -> HttpResponse` | The EXPLICIT status form (№565): the sense lives in the NAME, not in the data. The body is served VERBATIM with the given status; the status must open with an HTTP code in 100..=599 ("404", "404 Not Found") or be a whole number 100..=599 — otherwise a LOUD argument error (no silent 200 fallback). `Content-Type: text/html; charset=utf-8`; the HTML egress gates (LLM-output, open-redirect, secret-leak, recall-taint) treat it exactly like `respond_html`. The response carries the `X-Content-Provenance` label header (№1148 — the boundary crossing is recorded beside the side effect; the family never refuses on provenance) | stable |
| `server_path_param(...)` | 1 | — | `server_path_param(name)` — stub that returns empty string (Наряд №283). Real implementation is handled in interpreter.rs and vm.rs FnCall dispatch (needs access to server_path_params HashMap on the runtime context — same pattern as `query_param`). Returns empty string when no templated route matched (static route, or no server context). | stable |
| `set_header(...)` | 3 | — | `set_header(resp, name, value) -> HttpResponse` (N7, gh#1217) — the APPLICATION response headers. The pure value transform: it takes the response value, attaches the allowlisted header and returns the new response (the route returns it; the server applies the set at the conversion boundary). `set` semantics: the same name (case-insensitive) is REPLACED, the other headers keep their order. | stable |
| `sitemap_parse(...)` | 1 | — | `sitemap_parse(xml) -> List<Struct<SitemapEntry>{loc, lastmod}>` — the `urlset > url` and `sitemapindex > sitemap` shapes uniformly: every `url`/`sitemap` element carrying a `loc` child becomes an entry (lastmod often absent → ""). | stable |
| `weather(...)` | 2 | — | `weather(city_or_lat, lon?)` — current weather via Open-Meteo (FREE, no API key). `weather("Minsk")` or `weather(53.9, 27.57)`. Returns Struct {temp, feels_like, temp_min, temp_max, humidity, description, wind_speed, wind_direction, pressure, cloud_cover, is_day, city, country}. | stable |
| `weather_forecast(...)` | 1..3 | — | `weather_forecast(city_or_lat, lon?, days?)` — multi-day forecast via Open-Meteo (FREE, no API key). `weather_forecast("Minsk", 7)` or `weather_forecast(53.9, 27.57, 3)`. Default: 7 days. Max: 16 days. Returns List of DayForecast structs. | stable |
| `web_search(...)` | 1..2 | — | `web_search(query, num_results?) -> String` — search via SerpAPI. Uses SERPAPI_KEY env var. Returns raw JSON string. Usage: web_search("query") -> JSON string Usage: web_search("query", 5) -> JSON string with 5 results | stable |
| `ws_broadcast(...)` | 2 | — | `ws_broadcast(room, text)` — one text frame to EVERY connection in the room (№1035, ADR-0227): the cross-peer delivery lane (PROFILE_PERMIT_SHARP — the covering grant or the profile permit is the enforcement site). ALL-OR-NOTHING: a capacity failure on any target refuses the whole broadcast with the loud Degraded(ws_broadcast: backpressure) — a partial delivery is a silent partial delivery, forbidden. | stable |
| `ws_conn_id(...)` | variadic | — | `ws_conn_id()` — the server-generated connection id in the WS handler context (№1035, ADR-0227): stable for the connection's lifetime; the handlers key their bookkeeping on it. Outside the on_ws_* handlers it is a loud typed refusal. | stable |
| `ws_join(...)` | 1 | — | `ws_join(room)` — attach the current connection to the room (№1035, ADR-0227): the room is created on the first join; the single-membership semantics — joining a second room implicitly leaves the first. Returns true. | stable |
| `ws_leave(...)` | variadic | — | `ws_leave()` — detach the current connection from every room (№1035, ADR-0227). Returns Unit; the close handler runs it implicitly too. | stable |
| `ws_message(...)` | variadic | — | `ws_message()` — the inbound WebSocket frame text in `on_ws_message` (№1035, ADR-0227): the UserInput-tainted source (the same integrity lane as json_body/query_param) — the frame must never drive an exec decision (n49). Outside the on_ws_message handler it is a loud typed refusal (WS_NO_CONTEXT). | stable |
| `ws_room(...)` | variadic | — | `ws_room()` — the current connection's room name (№1035, ADR-0227): the empty string when the connection has joined none (the honest empty read, not an error). Single-membership design: a connection holds ONE room. | stable |
| `ws_send(...)` | 1 | — | `ws_send(text)` — one text frame to the CURRENT connection (№1035, ADR-0227): the own-channel egress (BASELINE_STANDARD, the respond posture). The bounded queue: a full queue refuses loudly Degraded(ws_send: backpressure) + the [WS_BACKPRESSURE] audit event — the slow consumer is named, never absorbed. | stable |
| `xml_parse(...)` | 1 | — | `xml_parse(xml) -> Struct<XmlNode>{tag, attrs, text, children}` — the general tree. The depth cap (256) and the node cap (10 000) both fail LOUD: the recursive build must not blow the stack on an adversarial chain. | stable |


### Tier `experimental` — the opt-in tier (present, maturing, may change) (41)

#### `db` — 1 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `db_insert(...)` | 2 | `String, Struct -> Float` | A parameterized INSERT. Returns last_insert_rowid (Problem C) | experimental |

#### `embodied` — 10 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `bounds_attach(...)` | 2 | — | `bounds_attach(device, formula) -> Device` | experimental |
| `chunk_make(...)` | 2..3 | — | `chunk_make(device, trajectory, goal?) -> ActionChunk` | experimental |
| `device_open(...)` | 1..2 | — | `device_open(backend, bounds?) -> Device` | experimental |
| `device_state(...)` | 1 | — | `device_state(device) -> Struct` | experimental |
| `goal_make(...)` | 1 | — | `goal_make(predicate) -> GoalPredicate` | experimental |
| `pose_make(...)` | 4 | — | `pose_make(x, y, z, yaw) -> Pose` | experimental |
| `proof_seal(...)` | 2..3 | — | `proof_seal(world, chunk, telemetry?) -> Proof` | experimental |
| `proof_verify(...)` | 1 | — | `proof_verify(proof) -> Struct` | experimental |
| `trajectory_make(...)` | 1 | — | `trajectory_make(poses) -> Trajectory` | experimental |
| `world_state(...)` | 1 | — | `world_state(device) -> WorldState` | experimental |

#### `eval` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `grade_exact(...)` | 2 | — | `grade_exact(given, expected)` → `{pass: Bool, score: Float, reason: String}`. | experimental |
| `grade_rubric(...)` | 2 | — | `grade_rubric(answer, rubric[])` → `{pass: Bool, score: Float, reason: String}`. | experimental |

#### `forecast` — 5 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `forecast_next(...)` | 2 | — | `forecast_next(handle, horizon) -> Forecast` | experimental |
| `forecast_points(...)` | 1 | — | `forecast_points(handle) -> Struct` | experimental |
| `forecast_state(...)` | 1 | — | `forecast_state(handle) -> Struct` | experimental |
| `series_make(...)` | 1..2 | — | `series_make(source, frequency?) -> Series` | experimental |
| `series_pull(...)` | 2 | — | `series_pull(grant, source) -> Series` | experimental |

#### `memory` — 8 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `md_context_read(...)` | 2 | `String, String -> String` | The section body of the CONTEXT.md file; "" when the section or the file is absent | experimental |
| `md_context_write(...)` | 3 | `String, String, String -> String` | Atomically upserts one section; neighboring sections' bodies survive byte-for-byte; returns the content written | experimental |
| `md_flush(...)` | variadic | `-> String` | Syncs every touched markdown path; returns the `flushed N path(s)` report | experimental |
| `md_journal_append(...)` | 2 | `String, String -> String` | Appends one entry (+newline) to the journal, fsync; returns the entry written | experimental |
| `sim_env_build(...)` | 3 | — | `sim_env_build(corpus, questions, config) -> Struct<SimEnvHandle>` — assembles the environment: the corpus entries of a PUBLIC memory container (the №1070 scan_texts gate: private refuses loudly), the exact-verified questions, the retriever config (k; the lane is the weak fts-BM25 by construction). Registers the env under its composition-hash id and returns the handle. | experimental |
| `sim_env_run(...)` | 3 | — | The fail-closed shadow of sim_env_run — unreachable on both lanes (the intercepts precede this stub, the №748 posture). | experimental |
| `sim_page(...)` | 2 | — | `sim_page(corpus, id) -> Struct<SimPage>{id, title, body, links}` — the full-document channel: the whole text by id, the title (the first line), the body (the rest) and the internal links (the `[[id]]` mentions, in the order of the appearance, deduplicated). | experimental |
| `sim_search(...)` | 3 | — | `sim_search(corpus, query, k) -> List<Struct<SimHit>{id, score, snippet}>` — the snippet channel of the simulated environment: the BM25 ranking over the container texts, the deterministic order, the hard snippet and result limits. | experimental |

#### `reflex` — 7 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `attest_verify(...)` | 1 | `(Reflex) -> Struct` | Read-only provenance verification against the stored certificate. Re-serializes the live weights (the hash must match `weights_sha256`), recomputes the spec hash from the CURRENT declarations and compares the three hashes. `ok: true` means provenance consistency — NEVER quality. `level`: `unfiltered` (every W1 dataset — decision 5), `unsigned`/`signed` (the certificate's ledger-anchor levels, from W4), `none` (no certificate). Refusal codes in `reason`: `[ATTESTATION_STALE]` (the changed spec field is named), `[ATTESTATION_EMBED_MISMATCH]`, `[ATTESTATION_WEIGHTS_CHANGED]`; `[ATTESTATION_DATA_CHANGED]` is informational, not a refusal. | experimental |
| `gate_charge(...)` | 2 | — | The DEFAULT-build fail-closed shadow row (№748) — loud on both lanes, byte-identical. | experimental |
| `gate_report(...)` | 5 | — | The DEFAULT-build fail-closed shadow row (№748) — loud on both lanes, byte-identical. | experimental |
| `pattern_compile(...)` | 1..2 | `(String, Struct) -> Struct` | The candidate compile inside the quarantine-sandbox posture: the FULL static audit (the same `mlog check` circuit — `semantic::check_program` over the candidate's own declarations, the №98 `[CHECK_ID]` promotion included) refuses LOUDLY on every finding; the candidate NEVER activates (the pattern table is promote's volume, №1125 — the name does not resolve until then). 1..2 arity: the ONE-arg form IS the empty opts (the grammar's struct literal carries at least one field); opts keys `sandbox` / `gate` (the №281 unknown-key loud refusal). The named sandbox contract must EXIST in the running program (both lanes resolve it — the TW from its decls map, the VM from `Program::sandbox_decls`); a `gate` name refuses `[PATTERN_GATE_UNAVAILABLE]` until №1126 lands (the fail-closed posture). The digest binds (name, kind, sandbox, gate, src_sha256, profile_sha256, grants_sha256) — the opts SIGNATURE rides it; byte-identical across the lanes and deterministic across calls. №1124 (issue #2336, ADR-0240 §3) rides the I1+I3 ratchet: the candidate body CANNOT issue grants — a `grant_issue`/`grant_subgrant` call refuses `[RSI_SELF_GRANT]` (the issuance is OPERATOR-only, ADR-0155; the parent's grants cannot flow into the candidate by construction — the opaque grant value cannot ride the String source); the cross-generation meet ratchet refuses a candidate whose category meet weakens the RUNNING program's floor with `[RSI_CLEARANCE_LOOSENING]` (the category name rides the refusal; ONE shared builder, byte-identical); the handle carries `verdict` (`"pass"` — the handle cannot exist without the full audit passing) and `grants` (the narrowing digest — the candidate holds NO grants by construction); a promote attempt without the audit verdict refuses `[RSI_AUDIT_BYPASS]` (the class + the semantics here, the promote builtin is №1125's volume). The handle rides `public, untrusted` (the caller-provided source — the №325 ingress default; ONE rule, the static and the runtime twins). Refused candidates are ARCHIVED, never deleted (the §5 plan's stepping stone — the read-only archive accessors both lanes). | experimental |
| `pattern_promote(...)` | 2 | `(Struct, Struct) -> Struct` | The atomic ACTIVATION of a compiled candidate: ONE publication of a new immutable pattern-table generation through the №1118 RCU mechanism (the VM swaps the `Arc` snapshot, the TW publishes into the generation overlay — never a `make_mut`, never an in-place mutation). EXACTLY 2 arguments: the `PatternHandle` (№1123) and the gate-report Struct with the FIXED vocabulary {candidate_digest, audit_verdict, parent_cert_sha256, fitness_report_digest, budget_spent, approve, actor?} — an unknown field refuses loudly (№281). I1: the report is valid ONLY when its `candidate_digest` binds the handle's digest and `audit_verdict` is `"pass"` — a promote without a report, with a foreign report, or under a digest this process never compiled refuses `[RSI_AUDIT_BYPASS]` (ONE shared builder, byte-identical on both lanes). I6: the pattern table IS the code layer — the report's `approve` must be `"operator"` (the gate-block vocabulary, №1126); anything else refuses `[RSI_PROMOTE_NO_APPROVAL]` (the soft-layer auto path is the gate-block's volume). The attest-lineage (the §4.3 form): every promote appends ONE hash-SSOT record {seq, parent_cert_sha256, mutation_digest, fitness_report_digest, audit_verdict, budget_spent, actor, handle_digest, pattern_name, generation} whose cert is the sha256 over the canonical JSON of the other fields (the `nn/attest.rs:124` form); the report's `parent_cert_sha256` must name the CURRENT chain head (or the genesis anchor on the empty chain) — a stale parent or a drifted link refuses `[RSI_LINEAGE_BREAK]` and FREEZES the promote surface (the ADR-0200 drift→freeze posture; the chain verifies by re-hashing — the replay contract). The retained candidate re-rides the SAME compile window before activation (parse → the structural contract → the full audit → the I3 scan → the meet ratchet) — a digest drift refuses and freezes. The old implementation moves to the promote archive (never deleted); the rollback is №1118's form — the parent content promoted back as a NEW generation (the chain never rewinds); a replacement that changes the live signature's arity refuses `[PATTERN_PROMOTE_SHAPE_MISMATCH]` (the callers bind positionally). The learnable candidates do NOT promote here (the distill lane's volume). The RSI dispatch is feature-gated (`rsi-intercepts`): the DEFAULT build refuses loudly at the fail-closed shadow row (ADR-0240 §2). The in-flight pin semantics: on the VM lane a promote between nested calls cannot shift an in-flight frame's resolution (№1118 — the frame reads its pin); the flow-level steps resolve against the live generation on both lanes. | experimental |
| `pattern_source(...)` | 1 | `(String) -> String` | Read-only reification of a declared learnable pattern's source text: the parse-time capture (`LearnablePatternDecl.source` — the parser is the ONE fill point) rides out VERBATIM, byte-identical on the TW and the VM lanes (both carry the same string in their compiled records), deterministic across repeated calls. The returned string rides the PATTERN's own label — the join of its parameter annotations (ADR-0154), so the taint of the source is not lost by the reification. An unknown name refuses loudly: `[PATTERN_NOT_FOUND]`. The RSI dispatch is feature-gated (`rsi-intercepts`): the DEFAULT build carries no RSI dispatch and refuses loudly at the fail-closed shadow row (ADR-0240 §2). Read-only: nothing writes into the pattern table (that is №1123/№1125's volume). | experimental |
| `spec_of(...)` | 1 | `(String) -> Struct` | Read-only accessor over the program's own declared specs (the `spec` declarations — ADR-0223 §2.1). Returns the DECLARED fields exactly as written; a field absent from the declaration reads as `()` (Unit). The fallback_if carries the canonical operator word (`gt`/`lt`/`ge`/`le`/`eq`/`ne`) + the threshold value. The HASH is NOT part of the Struct — the honest boundary: `spec_hash` needs the model part (the reflex name, input size, labels, seed, layers), which the declaration does not know; the hash is computable only after the spec is bound to a model (the canonical builders `canonical_spec_json`/`canonical_spec_from_parts` — one SSOT, the canonization does not move). An unknown spec name refuses loudly naming the builtin. | experimental |

#### `skills` — 1 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `skill_read(...)` | 1 | — | `skill_read(name)` — the approved pack's SKILL.md as `Struct<SkillDoc>{name, content, chars, tokens}`. The token estimate rides the same `chars/4` heuristic as `read_file_tokens`/ `estimate_tokens` (one accounting rule across the readers). | experimental |

#### `stub` — 5 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `if_eq(...)` | 3 | — | Registry-only stub — no handler on TW or VM; calling the name errors on both backends (the language's `if` comparison is an expression, not a builtin). | experimental |
| `is_string_token(...)` | 1 | — | Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness). | experimental |
| `newline(...)` | variadic | — | Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness). | experimental |
| `split_tokens(...)` | variadic | — | Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness). | experimental |
| `stdin(...)` | variadic | — | Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness). | experimental |

#### `telemetry` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `dt_cost(...)` | 3 | — | `dt_cost(label, calls, unit_cost)` → `{label: String, calls: Float, unit_cost: Float, total: Float}`. | experimental |
| `dt_cost_total(...)` | 1 | — | `dt_cost_total(label)` → `{label: String, calls: Float, events: Float, total: Float}`. | experimental |


### Tier `parked` — the appendix (parked behind features — the №799 SSOT carries the name/basis) (21)

#### `reflex` — 2 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `reflex_bpe_load(...)` | 1 | — | `reflex_bpe_load(name: String) -> BpeVocab` (Наряд №195, ADR-0116) | parked |
| `reflex_generate(...)` | 4 | — | Stub — VM not yet supported (Наряд №193 — text generation). | parked |

#### `video` — 4 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `frame_interp(...)` | 2 | — | `frame_interp(handle, factor)` — RIFE-class latent interpolation, 2x/4x (ADR-0151 D2). Endpoints preserved: first/last latent frames never move. | parked |
| `video_extend(...)` | 2 | — | `video_extend(handle, extra)` — clip continuation anchored on the last latent frame (ADR-0151 D3). `extra` = number of ADDITIONAL latent frames. | parked |
| `video_fetch_weights(...)` | 2 | — | `video_fetch_weights(url, dir)` — FORMAL No-Go (№294 class, ADR-0151 D7): production-weights inference is parked in this environment (4 GB RAM, no GPU); the tiny seeded pipeline needs no external weights. The name stays registered so the shared MODEL_WEIGHTS_UNSAFE static gate (№300, `_fetch_weights` suffix convention) and the SSRF-guard vocabulary cover the surface. This is a recorded boundary, not a hidden stub. | parked |
| `video_render(...)` | 2..4 | — | `video_render(decl, prompt[, ref_first[, ref_last]])` — real tiny pipeline (ADR-0151 D1): T2V (2 args) / I2V first-anchor (3) / two-anchor first–last (4). Seed = sha256(model\|prompt); ref-hash(es) recorded in the manifest. | parked |

#### `vision` — 7 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `vision_edit(...)` | 2 | `(Vision, String) -> Vision` | **In-context editing of a signed artifact** (#243, R6.2). The source MUST be signed: an artifact with no provenance manifest is a loud refusal (there is nothing honest to inherit; producing an unsigned artifact through the real compute path is forbidden by ADR-0125) — raw export (`vision_export_raw`) is unaffected. Pipeline: source PNG to decode to a loud dims contract (R4.1: 256..=4096, x16; a multiple of the VAE factor — silent resizing is forbidden, the output keeps the source's resolution) to the VAE encoder (non-decoder prefixes of the same pinned VAE file; encode in posterior MODE) to a reference latent to Qwen3-4B on the edit prompt to the Z-Image DiT with in-context token concatenation (a noise branch plus the reference at every step, `euler_step` applies only to the noise branch) to `EDIT_STEPS = 8` (the distilled turbo NFE) to decode to PNG. The output is ALWAYS signed: a watermark plus a manifest, where `model_id`/`policy`/`seed` are inherited from the source, `prompt_sha256` is the hash of the edit prompt, and `timestamp`/`png_sha256` are fresh. Loud refusals: an unsigned source, an unknown handle, a wrong type, an empty prompt, dimensions outside R4.1 or not a multiple of the factor, `MLOG_VISION_WEIGHTS_DIR` not set (the variable and how to set it are named verbatim). UserInput taint on the prompt triggers an audit warning, `VISION_PROMPT_USER_INPUT` (the same check-id as `vision_generate`'s). | parked |
| `vision_export(...)` | 2 | — | Last-resort stub — real path is the intercepted `vision_export_dispatch`. | parked |
| `vision_export_raw(...)` | 2 | `(Vision, String) -> String` | **An explicit opt-out from signing** (ADR-0125), amended by №320/ADR-0152 (EU AI Act Art. 50 marking, deadline 2026-12-02): raw egress of a SYNTHETIC artifact (`synthetic: true` — every local generation path marks it) or a manifest-less artifact is refused — runtime error `MEDIA_SYNTHETIC_UNMARKED`, and every call site is a static Category-A compile error of the same check-id; the №241 advisory `VISION_UNSIGNED_EXPORT_RAW` Warning remains in `mlog audit`. Legal only for artifacts explicitly marked `synthetic: false` (foreign non-synthetic ingest; no local path produces them). Signed export (PNG + `<path>.manifest.json` with the `synthetic` field) goes through `vision_export`; an artifact with no manifest cannot be exported that way (the runtime backstop `VISION_UNSIGNED_EXPORT`). | parked |
| `vision_fetch_weights(...)` | 2 | `(String, String) -> String` | **SSRF-guarded, allowlist-gated, SHA-pinned weight downloading** (ADR-0125's `MODEL_WEIGHTS_UNSAFE`). Layers of protection: (1) the `MLOG_VISION_WEIGHTS_ALLOWLIST` allowlist — **default-deny**: an unset/empty env produces a loud refusal before any network access; (2) an SSRF guard (`check_url_ssrf`): private/loopback/link-local/metadata addresses are forbidden, DNS resolutions are pinned against rebinding; (3) only `manifest.json`-class URLs (a bare `.safetensors` has "no pin" and is refused; pickle-class `.pkl/.pt/.pth/.ckpt/.bin/...` is refused by extension); (4) SHA-256 pinning of every manifest entry (reusing `WeightsManifest`) — a mismatch is a loud refusal, and the file is NOT written; entry names must be bare `*.safetensors`. The static gate `MODEL_WEIGHTS_UNSAFE` (an audit Error, Category A) additionally catches literal URLs with an SSRF-blocked host, a bare `.safetensors`, and the pickle class. The downloaded tree (`manifest.json` plus shards) is consumed by `vision_generate` via `MLOG_VISION_WEIGHTS_DIR` — with re-verification of the SHA at load time (defense in depth). | parked |
| `vision_generate(...)` | 2 | — | Last-resort stub — real path is the intercepted `vision_generate_dispatch`. | parked |
| `vision_lora_generate(...)` | 3 | `(String, String, String) -> Vision` | **Generation with a LoRA adapter applied** (#244, R6.3). The same pipeline as `vision_generate`, but the DiT is built through `from_weights_with_lora`: `W' = W + scale·(up@down)` in F32 over the attention projections; the adapter is resolved from the database on every call with a loud **integrity pin** (`sha256(bytes) != meta.sha256` is an error BEFORE any compute). Provenance: the composite `model_sha256` (see above), `model_id`/watermark/policy/seed/steps from the base declaration; sign ALWAYS. Loud refusals: arity/types, empty prompt, unknown decl (with the list), unknown model, no database, unknown `lora_name` (with `lora_list`), corrupted meta JSON, integrity mismatch, missing env/component, non-1024. UserInput-tainted prompts raise the `VISION_PROMPT_USER_INPUT` audit Warning (the same check id; args 0 and 2 are never flagged). | parked |
| `vision_lora_load(...)` | 2 | `(String, String) -> String` | **Loading a LoRA adapter into the SQLite BLOB store** (#244, R6.3; ADR-0124 §6 — the adapter lives ONLY in the program's database, no session state). Reads the safetensors file ONCE — only inside `MLOG_VISION_WEIGHTS_DIR` (a relative path, no traversal, `.safetensors` extension, file must exist; the path contract lives in `vision_lora_check_adapter_path`), validates loudly (both canonical name forms — diffusers-PEFT and ComfyUI; rank = the mean pair dimension, scale = alpha/rank with the loud 1.0 default; non-F32 upcast is loud; targets must be attention projections `to_q/to_k/to_v/to_out.0` per `zimage_expected_keys`; half pairs, non-attention targets, unknown prefixes, orphaned keys, mismatched dimensions are loud errors with the FULL list) and stores the bytes plus fixed-shape metadata (`LoraMeta`: sha256/rank/alpha/scale/targets) into the `vision_lora_adapters` table. The prescribed check order: arity → no-db → env → path → feature gate → read/parse → insert; a name collision is a loud error (no upsert). Returns the persistent key `name`. | parked |

#### `voice` — 8 builtin(s)

| Builtin | Arity | Signature (curated) | Description | Tier |
|---|---|---|---|---|
| `audio_export(...)` | 1 | — | `audio_export(handle)` stub — ADR-0145. | parked |
| `tts_speak(...)` | 2 | — | `tts_speak(decl, text)` stub — ADR-0143. | parked |
| `voice_delete(...)` | 1 | — | №526 (issue #835; audit 30.09 N-2): `voice_delete(handle)` — the erasure path over the live VOICE_REGISTRY. Accepts a Voice handle (the voiceprint — the biometric embedding) or an Audio handle (the audio artifact — the "artifact file" bytes of the registry). IDEMPOTENT: an absent handle is `"absent"` (the repeated erase succeeds — GDPR Art. 17(1): erasure without obstacles), never an error. The consent ledger is untouched (the Art. 9 consent proof survives by design — docs/privacy.md §2.1). Wrong types refuse loudly. The PERSISTED (SQLite) prints are erased through the store API `VoiceStore::delete_voiceprint` (the same secure zero-then-delete path, tested at the store level) — a shipped runtime persists zero voiceprints today (privacy.md §2.1), so the registry is the live surface the builtin erases. №799 (T2, gh#1488): the fn rides the `voice` build together with its registry row (the tier is parked — №796, the owner classification). The №526 erasure right holds BY CONSTRUCTION in every build: a build without `voice` cannot create voiceprints (the enroll surface is the same parked family), so there is nothing collected to erase; the voice build carries the full collect+erase pair. The unit tests ride the same gate and run in the voice CI job. | parked |
| `voice_design(...)` | 2 | — | `voice_design(text, voice)` stub — ADR-0143. | parked |
| `voice_enroll(...)` | 2..3 | — | `voice_enroll(decl, audio, kind)` stub — ADR-0145. | parked |
| `voice_list(...)` | variadic | — | №526: `voice_list()` — the informed-deletion basis at the runtime surface: the held voiceprints (id, model — the embedding NEVER enters the result) and the held audio artifacts (id, byte length). Empty registry → the empty string (the honest zero). Deterministic order (ascending ids). The persisted-store listing (name/model/saved_at/ algo/ciphertext length, never decrypted) is `VoiceStore::list_voiceprints` — the same №526 composition at the store level. №799: rides the `voice` build with its row (see builtin_voice_delete's №799 note). | parked |
| `voice_load(...)` | 1 | — | `voice_load(name)` stub — ADR-0143 (persistence). | parked |
| `voice_save(...)` | 2 | — | `voice_save(handle, name)` stub — ADR-0143 (persistence). | parked |

<!-- END GENERATED BUILTIN INDEX -->

## 7. Builtin Classification — role × label × reversibility (№316)

> Generated from `src/builtins_classification.rs` (SSOT, №316) by `scripts/gen_classification.py`. Role: pure / source / lift / sink; label: public / internal / secret / network; reversibility of the external effect: pure / reversible / irreversible.

<!-- BEGIN GENERATED BUILTIN CLASSIFICATION (scripts/gen_classification.py — do not edit inside) -->

| Builtin | Role | Default label | Reversibility |
|---|---|---|---|
| `upper` | pure | public | pure | — |
| `lower` | pure | public | pure | — |
| `len` | pure | public | pure | — |
| `str` | pure | public | pure | — |
| `contains` | pure | public | pure | — |
| `index_of` | pure | public | pure | — |
| `substring` | pure | public | pure | — |
| `char_at` | pure | public | pure | — |
| `starts_with` | pure | public | pure | — |
| `ends_with` | pure | public | pure | — |
| `trim` | pure | public | pure | — |
| `replace` | pure | public | pure | — |
| `split` | pure | public | pure | — |
| `join` | pure | public | pure | — |
| `length` | pure | public | pure | — |
| `reverse` | pure | public | pure | — |
| `escape_html` | lift | public | pure | HTML-escapes its input — taint-sanitizer per audit.rs (Sanitized) |
| `escape_json` | lift | public | pure | JSON-escapes its input — sanitizer family of escape_html |
| `redact` | lift | public | pure | taint-sanitizer — removes Secret taint (mask before sink, ADR-0136; audit.rs redact_result_taint) |
| `escape_js` | lift | public | pure | JS-escapes its input — sanitizer family of escape_html |
| `fuzzy_match` | pure | public | pure | — |
| `strip` | pure | public | pure | — |
| `chomp` | pure | public | pure | — |
| `repeat` | pure | public | pure | — |
| `pad_left` | pure | public | pure | — |
| `pad_right` | pure | public | pure | — |
| `lines` | pure | public | pure | — |
| `words` | pure | public | pure | — |
| `token_count` | pure | public | pure | — |
| `type_of` | pure | public | pure | — |
| `format` | pure | public | pure | — |
| `trim_start` | pure | public | pure | — |
| `trim_end` | pure | public | pure | — |
| `truncate` | pure | public | pure | — |
| `slugify` | pure | public | pure | — |
| `word_wrap` | pure | public | pure | — |
| `capitalize` | pure | public | pure | — |
| `title_case` | pure | public | pure | — |
| `__trim` | pure | public | pure | — |
| `__replace` | pure | public | pure | — |
| `__split` | pure | public | pure | — |
| `__join` | pure | public | pure | — |
| `__abs` | pure | public | pure | — |
| `__min` | pure | public | pure | — |
| `__max` | pure | public | pure | — |
| `__clamp` | pure | public | pure | — |
| `__round` | pure | public | pure | — |
| `__first` | pure | public | pure | — |
| `__last` | pure | public | pure | — |
| `abs` | pure | public | pure | — |
| `min` | pure | public | pure | — |
| `max` | pure | public | pure | — |
| `clamp` | pure | public | pure | — |
| `round` | pure | public | pure | — |
| `exp` | pure | public | pure | — |
| `ln` | pure | public | pure | — |
| `sqrt` | pure | public | pure | — |
| `pow` | pure | public | pure | — |
| `tanh` | pure | public | pure | — |
| `sigmoid` | pure | public | pure | — |
| `softmax` | pure | public | pure | — |
| `random_seed` | pure | public | pure | — |
| `random` | pure | public | pure | — |
| `newline` | pure | public | pure | — |
| `stdin` | source | internal | pure | intended external stdin ingress (registry-only stub) |
| `split_tokens` | pure | public | pure | — |
| `if_eq` | pure | public | pure | — |
| `is_string_token` | pure | public | pure | — |
| `db_insert` | sink | internal | irreversible | parameterized INSERT into the declared db (the DbAccess lane path, №409/№783; №820 registry sync) — persistent write |
| `float` | pure | public | pure | — |
| `to_string` | pure | public | pure | — |
| `to_float` | pure | public | pure | — |
| `print` | sink | public | irreversible | prints to the public stdout channel — SECRET_LEAK semantics (№157), cannot be unsaid |
| `read_file` | source | internal | pure | ingests external file content into the program (input by provenance) |
| `write_file` | sink | internal | reversible | writes persistent local state (undoable by file deletion) |
| `append_file` | sink | internal | reversible | appends to persistent local state (undoable by truncation) |
| `delete_file` | sink | internal | irreversible | destroys a local file with no undo path (issue minimum list) |
| `file_exists` | source | internal | pure | reads filesystem metadata (state probe) |
| `list_dir` | source | internal | pure | reads filesystem directory state |
| `exec` | sink | internal | irreversible | arbitrary host command execution — external effect on the host that cannot be undone (issue minimum list) |
| `exec_argv` | sink | internal | irreversible | argv-form of exec — same irreversible host effect |
| `git_push` | sink | network | irreversible | pushes to a remote repository — external, non-undoable effect (issue minimum list) |
| `mcp_call` | source | network | pure | ingests untrusted MCP tool output — UserInput taint by ADR-0132 D3 |
| `mcp_list_tools` | source | network | pure | ingests external tool metadata over MCP (not tainted per ADR-0132, still external ingress) |
| `get` | pure | public | pure | — |
| `push` | pure | public | pure | — |
| `slice` | pure | public | pure | — |
| `zip` | pure | public | pure | — |
| `sort_by` | pure | public | pure | — |
| `filter` | pure | public | pure | — |
| `reduce` | pure | public | pure | — |
| `dedup` | pure | public | pure | — |
| `condense` | pure | public | pure | — |
| `unique` | pure | public | pure | — |
| `chunk` | pure | public | pure | — |
| `sort` | pure | public | pure | — |
| `first` | pure | public | pure | — |
| `last` | pure | public | pure | — |
| `make_list` | pure | public | pure | — |
| `matches_any` | pure | public | pure | — |
| `parse_json` | pure | public | pure | — |
| `json_encode` | pure | public | pure | — |
| `json_get` | pure | public | pure | — |
| `has_field` | pure | public | pure | — |
| `dict_get` | pure | public | pure | — |
| `dict_set` | pure | public | pure | — |
| `dict_has` | pure | public | pure | — |
| `dict_keys` | pure | public | pure | — |
| `dict_values` | pure | public | pure | — |
| `respond` | sink | public | irreversible | writes the HTTP response — public channel, cannot be unsent |
| `http_post_stream_open` | sink | network | irreversible | opens the streaming POST — the request leaves the process (the №874 gate, the SSRF pinning, redirect-none); cannot be unsent |
| `http_post_stream_next` | source | internal | reversible | reads the next chunk — the response payload is user-input taint; the byte budget is enforced per read |
| `http_post_stream_close` | sink | internal | reversible | releases the stream slot — the summary of the read bytes/chunks |
| `log_info` | sink | public | irreversible | writes the info-level record to the process journal — a log line cannot be unsent; the labeled fields refuse [CLEARANCE] (ADR-0228 §2) |
| `log_warn` | sink | public | irreversible | writes the warn-level record to the process journal — same lane contract as log_info |
| `log_error` | sink | public | irreversible | writes the error-level record to the process journal — same lane contract as log_info |
| `metric_counter` | sink | public | irreversible | increments the process metric — the aggregate carries the delta into the journal; no decrement surface, cannot be unsent |
| `metric_histogram` | sink | public | irreversible | records one histogram observation — the value enters the aggregate and the journal; cannot be unsent |
| `trace_span` | sink | public | irreversible | records one span point in the journal — cannot be unsent; the labeled fields refuse [CLEARANCE] |
| `metric_get` | source | internal | pure | reads the named process metric aggregate — perimeter data carrying the reserved `internal` word; the release is the explicit №1032 row (ADR-0233) |
| `metric_list` | source | internal | pure | lists this process's metric names — the same reserved-word contract, names only, no payloads |
| `ws_message` | source | internal | pure | the inbound WebSocket frame text — UserInput taint (Untrusted by construction; ADR-0227 §4) |
| `ws_conn_id` | source | internal | pure | the server-generated connection id — not attacker-controlled |
| `ws_room` | source | internal | pure | the connection's current room name — server state read |
| `ws_join` | sink | internal | reversible | the room membership write — ws_leave undoes it |
| `ws_leave` | sink | internal | reversible | clears the room membership |
| `ws_send` | sink | public | irreversible | writes the WebSocket frame to the connected peer — the own-channel egress, cannot be unsent (ADR-0227 §4) |
| `ws_broadcast` | sink | network | irreversible | writes the WebSocket frame to every connection in the room — cross-peer delivery, cannot be unsent (ADR-0227 §4) |
| `job_enqueue` | sink | public | irreversible | the durable enqueue — the payload persists beyond the process (sink_kind memory: the confidential labels and the UNTRUSTED integrity refuse; the №1032 rows judge the user dimension) |
| `job_poll` | source | internal | reversible | claims the oldest pending job — the read-back carries the payload that was Public-gated at the enqueue |
| `job_ack` | sink | internal | reversible | settles the claimed job — the !ok path returns it to pending until the DLQ budget exhausts |
| `on_job` | sink | internal | reversible | records the handler binding — the loud replace event; the auto-dispatch attaches to this registry |
| `job_list` | source | internal | pure | the queue snapshot — the ids/statuses/attempts, no payloads |
| `job_reap` | source | internal | reversible | the lease sweep — the expired claims return to pending ([JOB_LEASE_EXPIRED] per job); the returned ids feed the [JOB_ACK_STALE] proof |
| `wave_plan` | pure | public | pure | — |
| `wave_report` | pure | public | pure | — |
| `graph_compile` | pure | public | pure | — |
| `respond_html` | sink | public | irreversible | writes the HTTP response as HTML — public channel (escaping contract) |
| `respond_html_status` | sink | public | irreversible | №565: the explicit (status, body) HTML response — the same public-channel sink as respond_html (the explicit name is not a bypass) |
| `respond_html_doc` | sink | public | irreversible | №565: the explicit (title, body) HTML document response — the same public-channel sink as respond_html (the explicit name is not a bypass) |
| `set_header` | pure | internal | pure | — |
| `form_data` | source | internal | pure | ingests untrusted user form input — UserInput taint (№201 vocabulary) |
| `json_body` | source | internal | pure | ingests untrusted request body — UserInput taint |
| `query_param` | source | internal | pure | ingests untrusted request query parameter — UserInput taint |
| `request_header` | source | internal | pure | ingests the untrusted request header (N2, gh#1211) — UserInput taint |
| `html_select` | source | internal | pure | ingests untrusted HTML, returns the matched elements (N5, gh#1215, ADR-0192) — every result string (tag/text/attrs/html) carries UserInput taint |
| `html_text` | source | internal | pure | ingests untrusted HTML, returns the normalized text (N5, gh#1215, ADR-0192) — the result carries UserInput taint; script/style never contribute |
| `html_links` | source | internal | pure | ingests untrusted HTML, returns absolute http/https links (N5, gh#1215, ADR-0192) — the results carry UserInput taint; other schemes are dropped |
| `feed_parse` | source | internal | pure | ingests untrusted XML (RSS 2.0 / Atom 1.0), returns the feed items (N6, gh#1216, ADR-0192) — every result string carries UserInput taint; DTD/entities are never expanded (XXE-safe by the XML5 grammar) |
| `sitemap_parse` | source | internal | pure | ingests untrusted XML (the urlset / sitemapindex shapes), returns {loc, lastmod} entries (N6, gh#1216, ADR-0192) — the results carry UserInput taint |
| `xml_parse` | source | internal | pure | ingests untrusted XML, returns the general XmlNode tree (N6, gh#1216, ADR-0192) — the results carry UserInput taint; DTD/entities never expanded, the depth/node caps are loud |
| `render` | lift | public | pure | template render — sanitizer for the escaped positions, conductor for the raw ones ({{{ }}} requires an Html-typed parameter, №685) |
| `http_get` | source | network | pure | ingests external network data (SSRF-guarded, №130) |
| `http_post` | sink | network | irreversible | transmits program data to an external endpoint — cannot be unsent (issue minimum list) |
| `http_post_multipart` | sink | network | irreversible | multipart upload to an external endpoint — same egress as http_post |
| `http_download` | source | network | reversible | ingests remote bytes to a local file (network ingress with a disk side-effect) |
| `require` | source | internal | pure | reads and enforces request context (auth/rate precondition state) |
| `request_body` | source | internal | pure | alias of json_body — untrusted request body ingress |
| `web_search` | source | network | pure | ingests external search results |
| `geo_ip` | source | network | pure | ingests external geolocation data |
| `weather` | source | network | pure | ingests external weather data |
| `geo_distance` | pure | public | pure | — |
| `weather_forecast` | source | network | pure | ingests external forecast data |
| `hash_password` | lift | public | pure | one-way de-identification of a password — output is safe for storage (argon2) |
| `verify_password` | pure | secret | pure | — |
| `verify_provenance` | lift | internal | pure | the tri-state verify over the session provenance store (№1149, issue #2422, ADR-0243 §4): returns the verdict word (ok/tampered/unsigned); a non-OK verdict flags the bytes unverified_provenance in the session origin-digest registry (the db_execute use-site gate consumes) — registry state only, no egress, no external content released |
| `ct_eq` | pure | internal | pure | — |
| `encrypt` | lift | public | pure | ciphertext is safe for untrusted channels — sensitivity lifted (AES-GCM) |
| `decrypt` | pure | secret | pure | — |
| `generate_key` | source | secret | pure | materializes a fresh Secret from CSPRNG entropy |
| `base64_encode` | pure | public | pure | — |
| `base64_decode` | pure | public | pure | — |
| `authenticate` | pure | secret | pure | — |
| `session_login` | sink | internal | reversible | creates a session in the process-global registry and records session.create in the Action Ledger (№348, ADR-0172; credentials are NOT verified — no server user-store, loud boundary) |
| `session_logout` | sink | internal | reversible | ends the session — removes it from the registry and records session.end (SESSION_UNKNOWN on unknown/ended; №348) |
| `session_duty_enter` | sink | internal | reversible | switches the session into duty (background) mode — runtime half of the duty-profile carrier, records session.duty_enter (№348/ADR-0172; the static enforcement is №349) |
| `session_duty_exit` | sink | internal | reversible | leaves duty (background) mode, records session.duty_exit (№348/ADR-0172) |
| `session_wake` | sink | internal | reversible | enqueues a wake event with a closed source vocabulary (keyword|event|schedule — schedule strictly via the №418 cron payload-dispatch), records session.wake (№348) |
| `session_poll_wake` | source | internal | pure | dequeues the oldest wake (FIFO) — reads the session's own queue, records session.wake_delivered; Unit when empty (№348) |
| `session_interrupt` | sink | internal | reversible | enqueues a typed-priority interrupt (low|normal|high|critical), records session.interrupt (№348/ADR-0172 §4.2) |
| `session_take_interrupt` | source | internal | pure | takes the highest-priority pending interrupt (FIFO within) — the №352 preemption lever; every take is ledger-recorded so preemption loses no audit (№348) |
| `session_clear` | sink | internal | irreversible | wipes session state — no undo |
| `send_message` | sink | network | irreversible | delivers a message to an external chat — cannot be unsent (issue minimum list) |
| `send_photo` | sink | network | irreversible | delivers a photo externally — cannot be unsent (N3) |
| `answer_callback_query` | sink | network | irreversible | answers an external callback query |
| `edit_message_text` | sink | network | reversible | edits an already-delivered external message (reversible by further edits) |
| `whisper_transcribe` | source | network | pure | ingests external transcription of user audio; DUAL: uploads the audio to an external STT provider (№317 corpus) |
| `tts_send` | sink | network | irreversible | synthesizes AND delivers audio externally — cannot be unsent (issue minimum list) |
| `tts_generate` | source | network | pure | ingests an audio artifact from an external TTS provider; DUAL: transmits the text to the provider (№317 corpus) |
| `env` | source | secret | pure | ingests environment secrets — Secret taint (audit.rs) |
| `env_or` | source | secret | pure | env read with an explicit silent default (the _or name carries the semantics, 481) — environment ingest, Secret taint |
| `query` | source | internal | pure | reads the program's persistent DB (state input with provenance) |
| `db_execute` | sink | internal | irreversible | arbitrary SQL write against the persistent DB — destructive statements are non-undoable (issue minimum list) |
| `pg_connect` | sink | internal | reversible | №1034 opens the EXTERNAL Postgres connection — the DSN env NAME leaves, the value rides the secret lane (ADR-0225 §dsn); replace-the-slot semantics |
| `pg_query` | source | secret | pure | №1034 reads the EXTERNAL Postgres — rows carry db_private + the schema-joined №1032 user labels (the whole-value posture, ADR-0225 §rows) |
| `pg_query_one` | source | secret | pure | №1034 the FIRST row of the external read lane — the same labeled posture (empty → the loud refusal, never a silent Unit) |
| `pg_exec` | sink | internal | irreversible | №1034 arbitrary SQL write against the EXTERNAL Postgres — destructive statements are non-undoable (n52; the shared sink-walk gate) |
| `pg_exec_with_grant` | sink | internal | irreversible | №1034 the granted write lane — the ledger consumption at the call; the destructive license IS the grant |
| `pg_txn` | sink | internal | irreversible | №1034 the transaction unit — BEGIN/COMMIT atomic, a mid-way failure rolls back; the per-element destructive scan |
| `call_llm` | source | network | pure | ingests untrusted model output (LlmOutput taint, ADR-0117); DUAL: the prompt is transmitted to an external provider — №317 corpus must cover prompt-egress |
| `call_claude` | source | network | pure | ingests untrusted model output (LlmOutput taint); DUAL: prompt egress to provider |
| `llm_usage` | source | internal | pure | reads LLM usage accounting state |
| `llm_failover_events` | source | internal | pure | reads the LLM failover event ring (№1062 telemetry; process observability, never program-writable) |
| `call_llm_schema` | source | network | pure | ingests schema-validated (still untrusted) model output; DUAL: prompt egress |
| `grade_exact` | pure | public | pure | — |
| `grade_rubric` | source | network | pure | ingests untrusted model output (the rubric verdict rides the LlmOutput taint, ADR-0117) |
| `dt_cost` | pure | public | pure | — |
| `dt_cost_total` | pure | public | pure | — |
| `skill_read` | source | internal | pure | ingests APPROVED skill content through the №1067 registry gate (pending/tampered refuse loudly) |
| `sim_search` | source | internal | pure | reads the memory corpus as search snippets (the simulated-environment search channel; public containers only, private refused loudly) |
| `sim_page` | source | internal | pure | reads one memory-corpus page by id (the full-document channel of the simulated environment; public containers only, unknown id is loud) |
| `sim_env_build` | source | internal | reversible | assembles the environment (registers the process-wide env under its composition-hash id — undoable by process lifetime; the corpus rides the public-only scan gate) |
| `sim_env_run` | source | internal | reversible | runs the deterministic question → agent → grade loop over the built env (the agent re-entry rides the calling engine; the exact grader appends its №1069 trace rows) |
| `kv_set` | sink | internal | reversible | persists to the program KV store (redact-before-persist per ADR-0136 applies) |
| `kv_get` | source | internal | pure | reads the program KV store — state input |
| `kv_delete` | sink | internal | irreversible | destroys a persisted KV entry — no undo |
| `kv_exists` | source | internal | pure | reads KV store state |
| `kv_list` | source | internal | pure | reads KV store state |
| `mem_set` | sink | internal | reversible | persists to long-term memory store |
| `mem_get` | source | internal | pure | reads long-term memory store |
| `mem_delete` | sink | internal | irreversible | destroys a memory entry — no undo |
| `memorize` | sink | internal | reversible | alias of kv_set — persists to the memory store |
| `md_context_read` | source | internal | pure | reads a named section of the context markdown — state input |
| `md_context_write` | sink | internal | reversible | atomically upserts a markdown section (tmp+fsync+rename; undoable by file edit; redact-before-persist per ADR-0136 applies) |
| `md_journal_append` | sink | internal | reversible | appends to the journal markdown (append-only, fsync; undoable by file edit; redact-before-persist per ADR-0136 applies) |
| `md_flush` | sink | internal | pure | fsync barrier over the touched markdown paths — durability only, no new state |
| `recall_top_k` | source | internal | pure | reads the backend-local memory store (top-k search; Bug #530 — registered so the VM compiles the name both backends intercept) |
| `embed` | pure | public | pure | — |
| `vec_store` | sink | internal | reversible | persists embeddings into the vector store (ADR-0134) |
| `vec_search` | source | internal | pure | reads the vector store (KNN state input) |
| `recall` | source | internal | pure | intended memory recall — state read |
| `memory_open` | source | internal | reversible | returns the Memory<K> container handle — the ingress of the typed-memory surface; a private open is consent-gated INSIDE (active consent for memory:<subject>, №335 — the db_execute_with_grant capability precedent); records memory.open (№350) |
| `memory_put` | pure | public | pure | — |
| `memory_read` | source | internal | reversible | THE AUDITED READ SINK: public returns String, private returns Secret — print refuses it and redact() (№326/ADR-0136) is the only egress; records memory.read (№350) |
| `memory_keys` | source | internal | pure | lists the container's keys (metadata only; audited) (№350) |
| `memory_provenance` | source | internal | pure | reads the derived-from parent keys of one entry — the raw material of the №351 derived graph; records memory.provenance (№350) |
| `memory_export` | sink | internal | irreversible | file-egress sink through the io sandbox — private entries REFUSE (MEMORY_REDACT_REQUIRED: №326 is the only private egress path); records memory.export (№350) |
| `memory_cascade_preview` | source | internal | pure | computes the cascade plan READ-ONLY ({closure, blocked_by}) — the №280 dry-run discipline: preview before any grant is touched; when blocked_by is empty the would-delete set IS the closure; records memory.cascade_preview (№351/ADR-0173 §3.2) |
| `memory_retain` | sink | internal | reversible | pins the descendant closure of the key (the CASCADE retain) against cascading forgetting — a retained node inside a forget closure VETOES the whole forget (fail-closed, ADR-0173 §3.3); records memory.retain (№351) |
| `memory_release` | sink | internal | reversible | unpins the descendant closure of the key — the surgical idempotent inverse of memory_retain; records memory.release (№351/ADR-0173 §3.3) |
| `memory_retained` | source | internal | pure | lists the pinned keys of the container (sorted introspection; audited) (№351) |
| `memory_forget_cascade` | sink | internal | irreversible | THE GRANT-GATED CASCADE FORGET (ADR-0173 §3.4): the ADR-0155 linear action — GRANT_MISSING without a grant, scope memory:forget:<container_id>, grant_use consumption, the post-success irreversible.memory_forget ledger record; delete-class per №316; the delete set is the FULL descendant closure (provenance integrity by construction) and any retained node inside it vetoes the whole forget (MEMORY_RETAIN_PROTECTED) |
| `duplex_open` | source | internal | reversible | opens a duplex channel bound to ONE live session (№348 — SESSION_UNKNOWN otherwise, fail-closed); the priority word is the SESSION ladder (low|normal|high|critical, default normal); the ingress of the barge-in surface; records duplex.open (№352/ADR-0174 §3.3) |
| `speak_start` | sink | internal | reversible | starts the SPEAK directed flow — the barge-in engine: same-direction busy refuses (DUPLEX_BUSY), an opposite stream of rank <= incoming is PREEMPTED typed (InterruptedBy; equal wins), a higher-rank opposite refuses (DUPLEX_PREEMPT_DENIED); the text never enters the ledger (digest only); CONSENT-GATED (№428): an active `audio.speak` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.speak_denied`); records duplex.speak_start/preempt/interrupted (№352) |
| `listen_start` | source | internal | reversible | starts the LISTEN directed flow — the symmetric barge-in engine (same-direction DUPLEX_BUSY, opposite preempt typed when rank >= active, DUPLEX_PREEMPT_DENIED otherwise); CONSENT-GATED (№428): an active `audio.listen` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.listen_denied`); records duplex.listen_start/preempt/interrupted (№352) |
| `speak_stop` | sink | internal | reversible | ends the active speak stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352) |
| `listen_stop` | sink | internal | reversible | ends the active listen stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352) |
| `duplex_state` | source | internal | pure | reads the channel projection — both stream outcomes (metadata only, no content ever; audited introspection) (№352) |
| `device_open` | source | internal | reversible | opens a SIM device handle over an `embodied-sim` registry record (the ADR-0163 SSOT; EMBODIED_BACKEND_UNKNOWN / EMBODIED_CLASS_MISMATCH otherwise — the contour is sim-only, fail-closed); the ingress of the embodied surface; records embodied.device_open (№355/ADR-0159) |
| `bounds_attach` | sink | internal | reversible | attaches (or replaces) the bounds formula on a device profile — the verbatim STL-style text stored OPAQUE (digests only outside the contour; private-by-default state, ADR-0159 §2.4.4); records embodied.bounds_attach (№355) |
| `device_state` | source | internal | reversible | reads the device introspection projection — {id, backend, bounds_present, bounds_digest}; the bounds text itself never surfaces; audited introspection (№355) |
| `world_state` | source | secret | reversible | snapshots the deterministic stage-A world state (step 0) — PRIVATE by default: the handle carries the private label (the Phase-1 lattice) and every materialization surface refuses it (WORLD_STATE_PRIVATE + audit, the №349 consistency); records embodied.world_state (№355/ADR-0159) |
| `pose_make` | source | internal | reversible | constructs a Pose handle — the numeric payload lives in the registry (the ADR-0114 opaque pattern, no geometry in Value); non-finite coordinates refuse loudly (№355) |
| `trajectory_make` | source | internal | reversible | constructs a Trajectory over Pose handles — empty and over-capacity trajectories refuse loudly (no silent truncation); a data constructor over the registry (№355) |
| `goal_make` | source | internal | reversible | declares a GoalPredicate — the verbatim text stored opaque, evaluated by the №356 monitor (not in №355) (№355) |
| `chunk_make` | sink | internal | reversible | binds a trajectory (and optional goal) to a device — WITHOUT a bounds formula the refusal is typed EMBODIED_UNBOUNDED (ADR-0159 §2.4.2: no unmonitored action, fail-closed); records embodied.chunk_make/chunk_denied (№355) |
| `proof_seal` | sink | internal | reversible | seals the signed Proof trace {hash(world), chunk, bounds, telemetry-digest, verdict, hash(sim)} — the stage-A verdict is PENDING by construction (the monitor lands with №356; no program-forged satisfied); the signature covers the canonical fields (the №343 contract); records embodied.proof_seal (№355) |
| `proof_verify` | source | internal | reversible | validates the Proof CONTRACT FIELDS only — signature integrity, verdict vocabulary, bounds/backend-pin resolution; execution/re-simulation is №356; audited introspection (records embodied.proof_verify) (№355) |
| `forget` | sink | internal | irreversible | real handler (№445) — the canon §10.3 forgetting front door: the ADR-0155 linear action (scope memory:forget:<container>, grant consumed on success only), dry_run preview → apply, the derived-from cascade → POISONED with closed sinks (MEMORY_POISONED on read/export; the recall lane skips the quarantine), the consent fail-closed gate (MEMORY_FORGET_CONSENT_REQUIRED); records memory.forget {container, targets, hashes, dry_run fact} / memory.forget.denied / irreversible.memory_forget; the legacy 1..2-arg forget(query, days?) surface is unchanged |
| `find` | source | internal | pure | intended memory search — state read |
| `inspect` | source | internal | pure | intended runtime introspection — state read |
| `conv_start` | sink | internal | reversible | intended conversation state creation |
| `conv_add` | sink | internal | reversible | intended conversation state append |
| `conv_history` | source | internal | pure | intended conversation state read |
| `conv_context` | source | internal | pure | intended conversation state read |
| `conv_end` | sink | internal | reversible | intended conversation state close |
| `session_set` | sink | internal | reversible | persists web session state |
| `session_get` | source | internal | pure | reads web session state |
| `ref` | source | internal | pure | creates a reference into the content store — state read |
| `deref` | source | internal | pure | reads content store state |
| `now` | source | public | pure | wall-clock read — external (nondeterministic) input |
| `sleep` | sink | internal | irreversible | temporal effect — suspends execution (no data flow) |
| `time` | source | public | pure | wall-clock read — external (nondeterministic) input |
| `add_days` | pure | public | pure | — |
| `add_hours` | pure | public | pure | — |
| `date_parts` | pure | public | pure | — |
| `format_date` | pure | public | pure | — |
| `days_between` | pure | public | pure | — |
| `days_in_month` | pure | public | pure | — |
| `is_leap_year` | pure | public | pure | — |
| `weekday_name` | pure | public | pure | — |
| `graph_query` | source | internal | pure | reads the global memory graph — state input |
| `graph_path` | source | internal | pure | reads the global memory graph |
| `graph_neighbors` | source | internal | pure | reads the global memory graph |
| `memory_decay` | sink | internal | reversible | adjusts memory weights — undoable state change |
| `memory_boost` | sink | internal | reversible | adjusts memory weights — undoable state change |
| `memory_prune` | sink | internal | irreversible | destructively removes memory entries — no undo |
| `memory_revise` | sink | internal | reversible | revises memory entries — undoable state change |
| `subgraph_extract` | source | internal | pure | extracts a subgraph value from global graph state |
| `subgraph_nodes` | pure | public | pure | — |
| `subgraph_json` | pure | public | pure | — |
| `trace_start` | sink | internal | reversible | mutates trace state |
| `trace_end` | sink | internal | reversible | mutates trace state |
| `memory_score` | pure | public | pure | — |
| `mtree_summarize` | source | internal | pure | reads memory-tree state |
| `mtree_retrieve` | source | internal | pure | reads memory-tree state |
| `mtree_store` | sink | internal | reversible | persists to the memory tree |
| `mtree_stats` | source | internal | pure | reads memory-tree state |
| `mtree_forget` | sink | internal | irreversible | destructively forgets memory-tree entries |
| `cron_mark_fired` | sink | internal | reversible | mutates schedule firing state |
| `cron_add` | sink | internal | reversible | persists a schedule entry (undoable by cron_remove) |
| `cron_list` | source | internal | pure | reads schedule state |
| `cron_remove` | sink | internal | irreversible | removes a schedule entry — destructive |
| `cron_run` | sink | internal | irreversible | fires scheduled flows — downstream external effects |
| `event_count` | source | internal | pure | VM-native event-log read — state input |
| `events_since` | source | internal | pure | VM-native event-log read — state input |
| `event_sum` | source | internal | pure | VM-native event-log aggregation — state input |
| `query_scalar` | source | internal | pure | VM-native DB read — state input |
| `query_row` | source | internal | pure | VM-native DB read — state input |
| `assert_eq` | pure | public | pure | — |
| `assert_contains` | pure | public | pure | — |
| `confidence` | pure | public | pure | — |
| `toon_encode` | pure | public | pure | — |
| `toon_decode` | pure | public | pure | — |
| `recipe_save` | sink | internal | reversible | persists a recipe |
| `recipe_search` | source | internal | pure | reads recipe state |
| `recipe_list` | source | internal | pure | reads recipe state |
| `dag_phases` | pure | public | pure | — |
| `topo_sort` | pure | public | pure | — |
| `skill_index_verify` | source | internal | pure | №1073: proves the declared skill_index names against the corpus files (read-only over the read_file lane; missing names, budget breaches and empty triggers refuse loudly); №1074: the contract pass of every resolved unit (the h1 + the required sections) rides the `contract` field and the warnings, permissive |
| `resolve_skill_index` | source | internal | pure | VM-native skill resolver — state read |
| `fit_to_budget` | pure | public | pure | — |
| `map` | pure | public | pure | — |
| `fuzzy_find_best` | pure | public | pure | — |
| `hashline_read` | pure | public | pure | — |
| `hashline_edit` | pure | public | pure | — |
| `compact_list` | pure | public | pure | — |
| `budget_check` | pure | public | pure | — |
| `replay_snapshot` | source | internal | pure | reads runtime snapshot state |
| `policy_check` | source | internal | pure | reads runtime policy state |
| `semantic_search` | source | internal | pure | reads the semantic vault (KNN state input) |
| `config_load` | source | internal | pure | ingests a config file from disk |
| `vault_validate` | pure | public | pure | — |
| `todo_add` | sink | internal | reversible | persists a todo entry |
| `todo_list` | source | internal | pure | reads todo state |
| `todo_update` | sink | internal | reversible | updates todo state — undoable |
| `goal_get` | source | internal | pure | reads goal state |
| `goal_set` | sink | internal | reversible | persists goal state |
| `goals_add` | sink | internal | reversible | persists goal state |
| `goals_list` | source | internal | pure | reads goal state |
| `remind` | sink | internal | reversible | schedules a future external delivery (the reminder itself is undoable) |
| `get_profile` | source | internal | pure | reads persisted profile (PII state input) |
| `human_mood` | source | internal | pure | reads the persisted human-state model |
| `ask_approval` | sink | network | irreversible | sends an approval request to the human — external interaction |
| `goal_complete` | sink | internal | reversible | updates goal state |
| `goals_reflect` | sink | internal | reversible | updates goal state |
| `cancel_remind` | sink | internal | reversible | cancels a scheduled reminder |
| `check_reminders` | source | internal | pure | reads reminder state |
| `list_reminders` | source | internal | pure | reads reminder state |
| `remind_recurring` | sink | internal | reversible | schedules recurring future deliveries |
| `human_create` | sink | internal | reversible | persists a human profile (PII) |
| `human_delete` | sink | internal | irreversible | destroys a human profile — no undo |
| `human_forget` | sink | internal | irreversible | destructively forgets human data (GDPR erasure semantics) — no undo |
| `human_personas` | source | internal | pure | reads persisted personas |
| `human_recall` | source | internal | pure | reads persisted human data |
| `human_remember` | sink | internal | reversible | persists human data (PII) |
| `human_respond` | sink | network | irreversible | delivers a response to the human — cannot be unsent |
| `compress_html` | pure | public | pure | — |
| `estimate_tokens` | pure | public | pure | — |
| `extract_entities` | pure | public | pure | — |
| `extract_param` | pure | public | pure | — |
| `learn_preference` | sink | internal | reversible | persists a learned preference (PII) |
| `read_file_tokens` | source | internal | pure | ingests file content (token-budgeted) |
| `squeeze` | pure | public | pure | — |
| `to_int` | pure | public | pure | — |
| `pdf_classify` | pure | public | pure | — |
| `pdf_to_markdown` | pure | public | pure | — |
| `pdf_extract_regions` | pure | public | pure | — |
| `pdf_ocr` | pure | public | pure | — |
| `pdf_create` | pure | public | pure | — |
| `pdf_add_page` | pure | public | pure | — |
| `pdf_write_text` | pure | public | pure | — |
| `pdf_draw_line` | pure | public | pure | — |
| `pdf_draw_rect` | pure | public | pure | — |
| `pdf_save` | pure | public | pure | — |
| `pdf_merge` | pure | public | pure | — |
| `pdf_split` | pure | public | pure | — |
| `pdf_metadata` | pure | public | pure | — |
| `pdf_set_metadata` | pure | public | pure | — |
| `html_to_pdf` | pure | public | pure | — |
| `send_document` | sink | network | irreversible | delivers a document externally — cannot be unsent |
| `sha256` | lift | public | pure | one-way digest — de-identifies its input (used to hash secrets) |
| `hmac_sha256` | lift | public | pure | keyed digest — de-identifies its input; the KEY position (arg0) is Private-recommended — pass the key as Secret (accepted since №807/B2, the material stays in the Zeroizing buffer) |
| `hex_encode` | pure | public | pure | — |
| `hex_decode` | pure | public | pure | — |
| `secret` | source | secret | pure | materializes a Secret value — Secret taint (№172) |
| `regex_match` | pure | public | pure | — |
| `regex_captures` | pure | public | pure | — |
| `regex_replace` | pure | public | pure | — |
| `pdf_draw_table` | pure | public | pure | — |
| `pdf_add_image` | pure | public | pure | — |
| `pdf_set_page_header` | pure | public | pure | — |
| `pdf_set_page_footer` | pure | public | pure | — |
| `pdf_page_numbers` | pure | public | pure | — |
| `pdf_watermark` | pure | public | pure | — |
| `pdf_fill_form` | pure | public | pure | — |
| `pdf_rotate_page` | pure | public | pure | — |
| `pdf_delete_pages` | pure | public | pure | — |
| `pdf_extract_images` | pure | public | pure | — |
| `smtp_send` | sink | network | irreversible | sends an email externally — cannot be unsent |
| `smtp_send_html` | sink | network | irreversible | sends an HTML email externally — cannot be unsent |
| `imap_list` | source | network | pure | ingests external mailbox listing |
| `imap_read` | source | network | pure | ingests external email content |
| `imap_search` | source | network | pure | ingests external mailbox search results |
| `imap_mark_read` | sink | network | reversible | mutates external mailbox flags (undoable by flag change) |
| `imap_move` | sink | network | reversible | moves an external email between folders (undoable by moving back) |
| `cal_connect` | source | network | pure | ingests external calendar connection state |
| `cal_list` | source | network | pure | ingests external calendar listings |
| `cal_events` | source | network | pure | ingests external calendar events |
| `cal_read` | source | network | pure | ingests an external calendar event |
| `cal_create` | sink | network | irreversible | creates an external calendar event — external state change |
| `cal_update` | sink | network | reversible | updates an external calendar event (undoable by update) |
| `cal_delete` | sink | network | irreversible | deletes an external calendar event — external state change |
| `cal_freebusy` | source | network | pure | ingests external free/busy data |
| `ical_parse` | pure | public | pure | — |
| `ical_generate` | pure | public | pure | — |
| `card_connect` | source | network | pure | ingests external CardDAV connection state |
| `card_list` | source | network | pure | ingests external address-book listings |
| `card_contacts` | source | network | pure | ingests external contacts (PII ingress) |
| `card_read` | source | network | pure | ingests an external contact (PII ingress) |
| `card_create` | sink | network | irreversible | creates an external contact — external state change |
| `card_update` | sink | network | reversible | updates an external contact (undoable by update) |
| `card_delete` | sink | network | irreversible | deletes an external contact — external state change |
| `card_search` | source | network | pure | ingests external contact search results |
| `vcard_parse` | pure | public | pure | — |
| `vcard_generate` | pure | public | pure | — |
| `svg_rect` | pure | public | pure | — |
| `svg_circle` | pure | public | pure | — |
| `svg_line` | pure | public | pure | — |
| `svg_text` | pure | public | pure | — |
| `svg_path` | pure | public | pure | — |
| `svg_group` | pure | public | pure | — |
| `svg_canvas` | pure | public | pure | — |
| `diagram_style` | pure | public | pure | — |
| `svg_sketchy_filter` | pure | public | pure | — |
| `svg_icon` | pure | public | pure | — |
| `svg_callout` | pure | public | pure | — |
| `chart_bar` | pure | public | pure | — |
| `chart_donut` | pure | public | pure | — |
| `chart_line` | pure | public | pure | — |
| `chart_scatter` | pure | public | pure | — |
| `chart_area` | pure | public | pure | — |
| `chart_radar` | pure | public | pure | — |
| `chart_heatmap` | pure | public | pure | — |
| `chart_waterfall` | pure | public | pure | — |
| `chart_boxplot` | pure | public | pure | — |
| `color_palette` | pure | public | pure | — |
| `svg_generate` | pure | public | pure | — |
| `svg_canvas_preset` | pure | public | pure | — |
| `diagram_tree` | pure | public | pure | — |
| `diagram_org_chart` | pure | public | pure | — |
| `diagram_flowchart` | pure | public | pure | — |
| `diagram_layers` | pure | public | pure | — |
| `diagram_sequence` | pure | public | pure | — |
| `diagram_timeline` | pure | public | pure | — |
| `diagram_gantt` | pure | public | pure | — |
| `diagram_process` | pure | public | pure | — |
| `diagram_loop` | pure | public | pure | — |
| `diagram_venn` | pure | public | pure | — |
| `diagram_quadrant` | pure | public | pure | — |
| `diagram_pyramid` | pure | public | pure | — |
| `diagram_nested` | pure | public | pure | — |
| `diagram_medallion` | pure | public | pure | — |
| `diagram_er` | pure | public | pure | — |
| `diagram_state` | pure | public | pure | — |
| `diagram_swimlane` | pure | public | pure | — |
| `diagram_data_flow` | pure | public | pure | — |
| `diagram_high_level` | pure | public | pure | — |
| `diagram_architecture` | pure | public | pure | — |
| `diagram_treemap` | pure | public | pure | — |
| `diagram_wardley` | pure | public | pure | — |
| `diagram_kanban` | pure | public | pure | — |
| `template_render` | lift | public | pure | auto-escaped template rendering — output is public-safe |
| `html_render` | lift | public | pure | sanitizing HTML render — output is public-safe |
| `infographic_qa` | pure | public | pure | — |
| `reflex_train` | sink | internal | reversible | persists trained weights in the Reflex registry (ADR-0114) |
| `reflex_predict` | pure | public | pure | — |
| `reflex_save` | sink | internal | reversible | persists weights to SQLite (ADR-0116) |
| `reflex_load` | source | internal | pure | ingests persisted weights from SQLite |
| `reflex_metrics` | pure | public | pure | — |
| `reflex_list` | source | internal | pure | reads the Reflex registry state |
| `attest_verify` | source | internal | pure | reads the attestation certificate from the persistent store (ADR-0200, №825) |
| `spec_of` | source | internal | pure | reads the declared attestation spec fields from the program's own spec registry (ADR-0223 §2.4, №947 — the W1/W3 line; the hash is not included — it needs the model part) |
| `reflex_generate` | source | internal | pure | ingests untrusted model output (LlmOutput-equivalent per №201) |
| `reflex_tokenize` | pure | public | pure | — |
| `reflex_detokenize` | pure | public | pure | — |
| `reflex_bpe_train` | pure | public | pure | — |
| `reflex_bpe_encode` | pure | public | pure | — |
| `reflex_bpe_decode` | pure | public | pure | — |
| `reflex_bpe_save` | sink | internal | reversible | persists the BPE vocab (№195) |
| `reflex_bpe_load` | source | internal | pure | ingests a persisted BPE vocab |
| `vision_generate` | sink | internal | reversible | persists a generated artifact in the VisionRegistry (№210) — local compute, egress only at vision_export |
| `vision_edit` | sink | internal | reversible | persists an edited artifact in the VisionRegistry |
| `vision_export` | sink | internal | reversible | writes the signed image artifact to disk — egress point (gate VISION_UNSIGNED_EXPORT, ADR-0125) |
| `vision_export_raw` | sink | internal | reversible | explicit unsigned opt-out (ADR-0125); №320/ADR-0152: raw egress of synthetic or manifest-less artifacts is REFUSED — EU AI Act Art. 50 marking (static gate MEDIA_SYNTHETIC_UNMARKED + runtime backstop); legal only for synthetic: false |
| `vision_fetch_weights` | source | network | reversible | ingests external weights (allowlist+SSRF+SHA-pinned, №300); writes the local weight cache |
| `vision_list` | source | internal | pure | reads the VisionRegistry state |
| `vision_save` | sink | internal | reversible | persists a Vision artifact (№242) |
| `vision_load` | source | internal | pure | ingests a persisted Vision artifact |
| `vision_lora_load` | source | internal | pure | ingests a persisted LoRA adapter |
| `vision_lora_generate` | sink | internal | reversible | persists a LoRA-generated artifact in the VisionRegistry |
| `media_store_image` | lift | internal | reversible | wraps provided bytes into an opaque Image handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop |
| `media_store_audio` | lift | internal | reversible | wraps provided bytes into an opaque Audio handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop |
| `media_store_video_frame` | lift | internal | reversible | wraps provided bytes into an opaque VideoFrame handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop |
| `media_store_video_segment` | lift | internal | reversible | wraps provided bytes into an opaque VideoSegment handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop |
| `media_save` | sink | internal | reversible | the ONLY sanctioned materialization of media bytes — file egress through the io sandbox; №325 sink clearance (private-egress) + runtime backstop MEDIA_SEALED_EGRESS, unsealed ONLY by the №387 LikenessToken credential (static presence + registry check; ADR-0162 §2.5 / ADR-0149 D1) |
| `media_retain` | pure | public | pure | — |
| `media_release` | pure | public | pure | — |
| `media_meta` | source | public | pure | reads media store METADATA only (kind/conf/refs/sealed/origin) — no bytes leave the store |
| `media_source_capture` | source | internal | pure | HandleSource runtime (№332/ADR-0164): captures a handle from a DECLARED origin (file-backed through the io sandbox; camera is a loud PARKED boundary) — the handle label is the origin's declared conf |
| `media_bind_origin` | pure | public | pure | — |
| `backend_list` | source | public | pure | reads the static backend registry metadata (name/class/weights_id/pin/license — ADR-0163) — no weights bytes exist behind the entries |
| `backend_select` | source | internal | pure | backend try-chain over the №333 registry SSOT (№336, ADR-0165): picks the first available rung or returns Degraded(t) — a typed result, never a panic, never a silent mock; every attempt is an audit event |
| `media_manifest` | source | public | pure | reads the entry-level manifest facts (kind/origin/conf/synthetic/bytes_sha256 — ADR-0166 §2.4) WITHOUT materializing bytes — store metadata, no egress |
| `media_manifest_read` | source | internal | pure | ingests a provenance sidecar (<path>.manifest.json) from the sandbox (ADR-0166 §2.4): manifest content enters the flow; missing/empty/corrupt sidecars are loud refusals (№320 posture), synthetic reads conservatively true |
| `canary_insert` | sink | internal | reversible | plants canary markers into channels — security-instrumentation state write (№284) |
| `canary_check` | source | internal | pure | reads canary leak-detection state (№284) |
| `json_validate` | pure | public | pure | — |
| `memory_forget` | sink | internal | irreversible | destructively forgets memory (№280) — no undo |
| `user_profile` | source | internal | pure | reads persisted user profile (PII state input) |
| `text_chunk` | pure | public | pure | — |
| `llm_stream_open` | source | network | pure | opens an external SSE stream — ingests untrusted model output; DUAL: prompt egress |
| `llm_stream_next` | source | network | pure | ingests the next untrusted model chunk from the external stream |
| `llm_stream_close` | sink | network | reversible | closes the external stream (cleanup effect, no data egress) |
| `server_path_param` | source | internal | pure | ingests untrusted request path parameter — UserInput taint |
| `voice_enroll` | sink | secret | reversible | persists a BIOMETRIC voiceprint (GDPR Art. 9 — Secret label, encrypted at rest per ADR-0145 D4) |
| `tts_speak` | sink | internal | reversible | persists a locally synthesized audio artifact (ADR-0143) |
| `audio_export` | sink | internal | reversible | writes the signed audio artifact to disk (gate AUDIO_UNSIGNED_EXPORT, ADR-0145) |
| `voice_design` | sink | internal | reversible | persists a designed voice artifact |
| `voice_save` | sink | internal | reversible | persists a Voice artifact |
| `voice_load` | source | internal | pure | ingests a persisted Voice artifact |
| `video_render` | sink | internal | reversible | persists a generated video artifact in VIDEO_REGISTRY — local tiny pipeline; egress only at video_export |
| `video_export` | sink | internal | reversible | writes the signed .mlgv container to disk — egress point (gate VIDEO_UNSIGNED_EXPORT, ADR-0151 D5) |
| `av_mux` | sink | internal | reversible | persists the A/V sidecar container in VIDEO_REGISTRY (ADR-0151 D4) |
| `frame_interp` | sink | internal | reversible | persists an interpolated artifact in VIDEO_REGISTRY (ADR-0151 D2) |
| `video_extend` | sink | internal | reversible | persists an extended artifact in VIDEO_REGISTRY (ADR-0151 D3) |
| `video_fetch_weights` | source | network | reversible | intended external weights fetch (formal No-Go №294 class, ADR-0151 D7); covered by MODEL_WEIGHTS_UNSAFE |
| `video_understand` | source | internal | pure | video-understanding backend call (№408, qwen2.5-vl-7b-instruct canon): ingests the comprehension answer for a segment into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294) |
| `stt_transcribe` | source | internal | pure | local STT backend call (№334, whisper-turbo canon): ingests the transcript into the flow; the audio stays local (no upload — unlike whisper_transcribe); real mode requires SHA-pinned weights (PARKED №294) |
| `omni_ask` | source | internal | pure | local omni backend call (№334, nemotron canon): ingests the model answer into the flow; no network egress; real mode requires SHA-pinned weights (PARKED №294) |
| `vision_understand` | source | internal | pure | local vision-understanding backend call (№334, molmoact2 canon): ingests the answer about an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294) |
| `consent_grant` | lift | public | pure | records (subject, scope, TTL) in the consent ledger (SQLite, unsigned — the revoked-semantics store) AND journals the grant fact into the signed action ledger (consent.grant, ADR-0167 action-path; №1022) and passes the value through with the consent scope EXTENDED (semantic.rs label_source) — no personal value content in the signed chain |
| `consent_revoke` | lift | public | pure | records the revocation in the consent ledger (SQLite, unsigned) AND journals the revocation fact into the signed action ledger (consent.revoke, ADR-0167; №1022) and returns the value under the QUARANTINE label — the flat cascade is lattice absorption (poison is absorbing, ADR-0154 §2.1) |
| `quarantine_write` | sink | internal | reversible | THE quarantine sink — the only legal egress for poisoned values (№325 clearance exempts it); unconditional QUARANTINE_EGRESS audit event (№326 posture) |
| `consent_ledger_export` | sink | internal | reversible | dumps the consent ledger as JSON to a sandboxed path — FILE EGRESS with an audit event (grant/TTL/revoke records never leave the process silently) |
| `grant_issue` | pure | public | pure | — |
| `grant_subgrant` | pure | public | pure | — |
| `grant_revoke` | pure | public | pure | — |
| `grant_use` | pure | public | pure | — |
| `db_execute_with_grant` | pure | public | pure | — |
| `deny_event` | source | internal | pure | №392 DenyEvent read — handler-scoped runtime state, no egress |
| `deny_reason` | source | internal | pure | №392 deny reason word — handler-scoped runtime state, no egress |
| `ledger_count` | pure | public | pure | — |
| `ledger_head` | pure | public | pure | — |
| `ledger_export` | sink | internal | reversible | dumps the verifiable JSONL chain to a sandboxed path — FILE EGRESS with an audit event (the signed action trail never leaves the process silently, ADR-0167 §3.5) |
| `ledger_export_intoto` | sink | internal | reversible | dumps the in-toto Statement profile (ADR-0157) to a sandboxed path — FILE EGRESS, same class as ledger_export |
| `ledger_rotate` | lift | public | irreversible | appends a key-rotation record signed by the still-active key and switches to the fresh key (ADR-0167 §3.3) — the chain transition cannot be undone |
| `ledger_snapshot` | lift | public | irreversible | appends a snapshot record pinning the head (ADR-0167 §3.2) — the archive anchor is a permanent chain record |
| `likeness_challenge` | lift | public | pure | issues a one-time opaque likeness challenge (№387, ADR-0149 D1); registry state only, no egress |
| `likeness_verify` | lift | public | pure | consumes the challenge (linear), records the consent-ledger grant and returns the opaque LikenessToken (№387, ADR-0149 D1/D6) — process-local bookkeeping, no egress |
| `ocr_extract` | source | internal | pure | local OCR backend call (№407, trocr-base-printed canon): ingests the text extracted from an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294) |
| `ledger_verify` | source | internal | pure | reads an exported JSONL chain from a sandboxed path and returns the structural verification verdict (№415) — ingress of the signed trail for verification; the runtime ledger is never written and nothing egresses |
| `series_make` | source | internal | reversible | constructs a SeriesHandle over the forecast registry — the numeric payload lives in src/forecast.rs (the ADR-0114 opaque pattern, no values in Value); the source label parses through the №322 lattice (over-tainting allowed, under-tainting impossible); the runtime's own persistent store read (provenance); records forecast.series_make (№440) |
| `series_pull` | source | network | reversible | the GRANT-GATED external series pull (№335/№390 contour): an ungrantable argument refuses BEFORE anything else; with an active grant the refusal is the documented no-source-backend gap (Устав §11 Шаг 3) — never a silent substitution; records forecast.pull_denied (№440) |
| `forecast_next` | source | internal | reversible | walks the `timeseries` degradation ladder (timesfm-2.5 -> statsforecast -> seasonal_naive) and stores the ForecastHandle with the prov block {window hash, rung/pin, degraded, horizon}; the JOINED source label transfers (LabelJoin — a forecast of a tainted series is tainted); skipped rungs are audited, never silent; records forecast.run (№440/ADR-0165) |
| `forecast_state` | source | internal | pure | reads the prov-block projection — {id, series, horizon, rung, pin, degraded, window_hash, label, note, skipped}; metadata and digests only, NO points (the device_state precedent); audited introspection (№440) |
| `forecast_points` | source | internal | pure | THE gated data projection {points, p10, p50, p90} — a tainted forecast refuses fail-closed with the typed FORECAST_TAINTED stamp + the forecast.denied ledger record (the №322/№325 lattice; the №428 posture: no silent egress AND no silent refusal) (№440) |
| `memory_retain_ttl` | sink | internal | reversible | the canon retain(memory, ttl) (№445): gives ONE typed entry a lifetime — past the deadline the sweep auto-forgets it (the №280 v2 deferral lifted into the typed contour); a poisoned entry refuses a new lifetime (MEMORY_POISONED); records memory.retain_ttl |
| `llm_last_finish_reason` | source | internal | pure | reads the last observed LLM finish_reason (№757 truncation probe) — no provider contact |
| `read_file_or` | source | internal | pure | the №507 explicit-silence twin of read_file — ingests file content with the caller's default on a missing file (input by provenance; the loud branches shared with read_file) |
| `to_float_or` | pure | public | pure | — |
| `to_int_or` | pure | public | pure | — |
| `voice_delete` | sink | internal | irreversible | destructively erases a voiceprint or an audio artifact from the registry (GDPR Art. 17, №526) — no undo; the consent ledger rows survive by design (the Art. 9 consent proof, privacy.md §2.1) |
| `voice_list` | source | internal | pure | lists the held voiceprints and audio artifacts (ids + models/sizes only — the biometric bytes never enter the result, №526) |
| `lomb_scargle` | pure | public | pure | — |
| `spectral_peak` | pure | public | pure | — |
| `now_unix` | source | internal | pure | reads the wall clock — the epoch-seconds read carries provenance (the №316 Source semantics: wall clock); the UTC-facing twin of now() |
| `date_parse_iso` | pure | public | pure | — |
| `date_diff_days` | pure | public | pure | — |
| `date_format_iso` | pure | public | pure | — |
| `normal_sample` | pure | public | pure | — |
| `capability_state` | source | internal | pure | the LIVE typed view over the grant ledger record (ADR-0203 §2.1, №844) — scope/class/ttl/quota/revoked/state read AT CALL TIME; a state read carries provenance (the №316 Source semantics), the view is read-only and consumes nothing (the single consume points stay grant_use and the carrier gates) |
| `approval_issue` | sink | internal | reversible | records the human's approval decision as a typed mandate (№861, ADR-0205 §3 — the in-process consent store; the verify side is the approval gate composed inside authorize_call, the refusal BEFORE the action) |
| `approval_revoke` | sink | internal | reversible | the human withdraws the consent — every live mandate over the target is marked revoked, permanent (№861, ADR-0205 §3: the consent is withdrawable by the human) |
| `ai_vision_classify` | source | internal | pure | local vision classification backend call (№1038, ADR-0232): ingests the typed top-k Classification list into the flow; no upload, no egress; the confidence threshold reads THROUGH the passport key and is fail-closed on both misses (ADR-0232 §2.2); real mode requires SHA-pinned weights (PARKED №294) |
| `safety_review` | pure | internal | pure | — |
| `pattern_source` | source | internal | pure | read-only reification of a declared learnable pattern's source — the parse-time capture rides out verbatim with the pattern's own label (ADR-0154); the RSI dispatch is feature-gated (ADR-0240 §2), the default build refuses loudly (№1122) |
| `pattern_compile` | source | internal | pure | compiles a candidate pattern source inside the quarantine-sandbox posture — the full mlog check-grade audit refuses loudly ([CHECK_ID] classes), the candidate never activates (promote is №1125); the handle embeds caller-provided source (untrusted, №325 ingress default) |
| `pattern_promote` | source | internal | reversible | activates a retained candidate from the runtime's own quarantine store into the pattern table — the publication rides its own ratchet (the I1 digest binding, the I6 operator approve, the attest lineage), never the generic egress gate; the rollback is a promote of the parent content (№1118/№1125) |
| `gate_report` | source | internal | reversible | reads the DECLARED gate contract (the improvement block, №1126) plus the caller's digest inputs and assembles the typed verdict Struct — a pure projection of process-own facts, no egress, no persistence, no mutation; the promote down-chain re-verifies everything independently (№1125), the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (№1125 posture) |
| `gate_charge` | source | internal | reversible | charges the improvement loop's consumption against the DECLARED gate budget (№1127, the governor): the caps are the contract's own facts, the enforcement refuses [RSI_BUDGET_ESCAPE] on the crossing, the spend rides the digest-only dt_cost contour — process-own accounting, no egress, no persistence of caller data; the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (the №1126 gate_report posture) |
| `ledger_incident_report` | sink | internal | reversible | assembles the ONE-contour incident report (the verbatim chain + the trace rows + the anchor material + the SHA-256 digest pin — ADR-0246 §2.1, №1164) over the live ledger contour and writes it to a sandboxed path — FILE EGRESS with an audit event, the ledger_export posture; the artifact bytes are fixed before the write |

<!-- END GENERATED BUILTIN CLASSIFICATION -->






































