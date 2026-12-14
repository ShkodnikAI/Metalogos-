# ADR-0235: the wave runtime — the pure planner over the caller's ticket document

**Status:** Proposed (executed within naryad №1063, gh#2213, MX-003 out-of-queue, P1 — the naryad left two decisions to the acceptance: the ticket schema, §2.2, and the state carrier, §2.3; both are executed as this ADR proposes and the owner's verdict turns the status Accepted)
**Date:** 2026-12-08
**Naryad:** №1063 (issue #2213)
**Depends on:** ADR-0168 (the MCP server — the compiled tool policy; a tool IS an `.mlog` method), ADR-0169 (the stable `try` error codes — the origin-stamped classification), ADR-0198 (the `Result<T>` shape of `try`), ADR-0229 (the №1037 polygon-seam discipline), the №316 builtin classification (role / label / reversibility), №475/ADR-0019 (the argv trust domain of the CLI)
**Supersedes:** none
**Owner decisions:** none in the naryad — «Не содержит. На решение приёмки: формат входа tickets with requires (схема полей) и носитель состояния плана (файл/JSON/None-стейт)»

## 1. Context

Waves and naryads in Metalogos are a GOVERNANCE process (`docs/GOVERNANCE.md`, the naryad issue form, the CHANGELOG tape). The runtime had no planner: `wave_plan` and `wave_report` were 0 occurrences in the repository, a worker read the wave by eye and retried by stamina, and the wave DoD (issue #2184) counted a naryad done on a prose claim. The Стапель task pack (METALOGOS_EXTENSIONS.md, MX-003) needs two things in the runtime: the DAG of `requires` (what may be worked on, in which order, what must never run in parallel) and anti-heroism (attempt and budget limits that end in a PAUSE and an ESCALATION — the owner's decision, not another retry).

The two target surfaces existed: the `mlog` CLI (`metalogos-server/src/bin/mlog.rs`) and the MCP server (`metalogos-server/src/mcp_server.rs`). The MCP server carries NO hardcoded tools — a tool is an `.mlog` construct whose body calls the language (ADR-0168).

## 2. Decision

### 2.1 The runtime is two Pure builtins over one library module

`src/waves.rs` is the single implementation; the builtins are the thinnest of its callers:

- `wave_plan(tickets, attempt?) -> Struct<WavePlan>{verdict, ready, levels, blocked, escalations, edges, violations, tickets, counts}` — the plan, and the ONLY way an attempt moves a ticket (the optional second argument is the attempt event);
- `wave_report(tickets, name?) -> String` — the statuses, the evidence and the plan as Markdown.

Both rows are **Pure** in the №316 classification (the `topo_sort` role): the handlers write nothing — no stderr line, no ledger record, no process state. The escalation and the violations are VALUES the caller routes through the gated sinks itself; a caller-controlled string on stderr from a Pure row would be a clearance bypass by construction. The registry tier is `stable`, the category is `waves`.

The plan is built from the `requires` DAG BEFORE any execution decision:

- a **cycle** is the loud `[WAVE_CYCLE]` refusal naming the path (`a -> b -> a`), judged over the WHOLE document — a cycle among done tickets is still an order no wave can have had;
- a ticket whose `requires` are not all `done` is **blocked** (it never reaches `ready`, and an attempt on it refuses with `[WAVE_ATTEMPT]`);
- a **level** is the parallel-safe batch: `depth` = the longest chain of NOT-done `requires` behind the ticket; level 0 is what can be taken now, level N+1 opens when level N is done. Inside a level the order is the priority rank (`P0` first, the unranked tickets last), then the document order;
- `ready` = the open/doing tickets of level 0; `edges` = every remaining `requires → ticket` pair — the **no-parallel bans** (the two tickets of an edge are never in one level);
- the `verdict` is `done` (every ticket done), `paused` (at least one paused — the wave waits for the owner) or `in_progress`.

The planning is iterative (an explicit frame stack, no recursion): a long chain cannot touch the stack.

### 2.2 The ticket schema (the acceptance decision 1)

The wave document is a JSON ARRAY of ticket objects with a CLOSED schema — an unknown key refuses (`[WAVE_CONTRACT]`), because a typo in `max_attempts` must not silently remove the limit:

| field | meaning |
|---|---|
| `id` | the wave-unique key (`requires`, attempts and reports name tickets by it) |
| `title` | the human name (default `""`) |
| `status` | `open` \| `doing` \| `done` \| `paused` — CLOSED; `blocked` is not a status, the plan derives it from an unmet `requires` |
| `requires` | the ids that must be `done` before the ticket may be worked on (default `[]`; an unknown id refuses) |
| `attempts` | the attempts spent (default 0) |
| `max_attempts` | the attempt ceiling (default 3; `>= 1` — there is no unlimited ticket) |
| `budget_spent`, `budget_limit` | the budget in the caller's unit; `budget_limit` `0` or absent = no budget limit |
| `priority` | `""` (unranked) or `P0`..`P9` — the order inside one level |
| `evidence` | the fact evidence: the PR, the CI run, the merge commit |
| `pause_reason` | `ATTEMPTS_EXHAUSTED` \| `BUDGET_EXHAUSTED` (the runtime sets these) \| `MANUAL` (paused by hand); `""` otherwise — only a paused ticket carries it |

A count (`attempts`, `max_attempts`) reads a WHOLE NUMBER in either JSON spelling: Metalogos numbers are f64, so `json_encode` writes `3.0` where the library writes `3`. The schema promises a whole number of attempts, not a token for it — a fraction, a negative or an out-of-range number still refuses. (The MCP surface test found this: the plan went out as `json_encode(plan.tickets)` and did not come back.)

The attempt event is closed as well: `{ticket, outcome: ok | fail | resume, cost?, evidence?, max_attempts?, budget_limit?}`.

**The attempt's `evidence` is a STRING** (the MX-008 clarification, naryad №1107): one fact link or the joined text of one attempt's facts — `{"ticket": "t", "outcome": "ok", "evidence": "the PR link"}`. The ticket's OWN `evidence` field (the table above) stays the ACCUMULATED LIST — the asymmetry is deliberate: the ticket carries the fact list the whole wave gathered, the attempt attaches ONE fact per attempt, and `apply_attempt` appends it. The sequence form for the attempt's evidence refuses loudly — `[WAVE_CONTRACT] … the attempt is an object {ticket, outcome: …, evidence?, …}: invalid type: sequence, expected a string` — the refusal already names the type (the validator text is unchanged by this clarification; the variant (а) of №1107 is documentation only). Accepting BOTH forms (the variant (б)) is the owner's §2.2 acceptance alternative — flipping it is a contract change that lands through the acceptance decision, not through the validator in silence.

### 2.3 The state carrier (the acceptance decision 2)

**The carrier is the ticket list itself.** Every call returns the updated list (`WavePlan::tickets`); the module keeps NO process state. The two forms of the argument are ONE schema behind one parser: a JSON String (the file carrier — what `mlog wave plan <file>` reads and what an MCP tool takes) and a List of Structs (the in-language form — what a previous plan returned). Nothing else is needed to resume a wave: the document can be diffed, pinned and replayed like any other artifact, and two workers cannot race a hidden store. The alternatives are rejected for the same reason: a runtime-owned store is an island beside the pillars (a file the program cannot read), and "no state" is not an option — an attempt that is not recorded anywhere is lost.

### 2.4 The anti-heroism contract

An attempt event moves ONE ticket and the runtime re-judges the limits on the numbers, never on the status the caller may not have taken:

- `ok`: the ticket is `done`; the `evidence` is attached. An `ok` without evidence is accepted and NAMED — the plan carries it as a violation (`done without evidence`, the #2184 DoD). It is not refused: a broken wave must stay readable, the report is where the violation shows.
- `fail`: `attempts` advances, the `cost` joins `budget_spent`, the ticket stays `doing`. At `attempts >= max_attempts` (or `budget_spent >= budget_limit`, when a limit is set) the ticket is **paused** and an **escalation** is raised — `raised_now` is true on the call that paused it and false on every later re-plan.
- A paused ticket refuses every further `ok`/`fail` (`[WAVE_ATTEMPT] … the owner's decision is required`). A caller holding a STALE carrier (the document from before the pause) is refused the same way — the ceiling is judged on the numbers.
- `resume` is the owner's decision and must CHANGE something: it names a new `max_attempts` and/or `budget_limit`; a resume that leaves the ticket at its ceiling refuses (`the resume changes nothing`).

The default ceiling is three attempts; the budget limit is opt-in.

### 2.5 The three surfaces

- **The language** — the two builtins above, on both executor lanes (TW and VM read the same plan byte for byte; the crosscheck battery runs the shipped example).
- **The CLI** — `mlog wave plan <tickets.json> [--attempt <json>] [--out <file>] [--json]` and `mlog wave report <tickets.json> [--attempt <json>] [--out <file>] [--name <wave>]`. Exit 0 = planned, 1 = refusal (the loud `[WAVE_*]` reason on stderr), 2 = usage, 3 = planned, but PAUSED. An attempt recorded with `--attempt` must land in a carrier (`--out`, or the `--json` plan) — a recorded attempt that is silently lost is the defect the usage rule closes. The carrier `--out` writes is the library's own schema: the next call reads it back, in place or in a new file.
- **MCP** — no Rust change in `metalogos-server/src/mcp_server.rs`. A tool IS an `.mlog` method (ADR-0168), so the wave runtime is published by the SHIPPED tool file `examples/wave_runtime.mlog` (`wave.plan`, `wave.attempt`, `wave.report`): `mlog mcp-serve examples/wave_runtime.mlog --allowlist wave.plan,wave.attempt,wave.report`. The tools answer with a JSON envelope — `{ok: true, plan: <the plan>}` or `{ok: false, code, message}` — because a tool's runtime error reaches an MCP caller as the generic id-form (№955) unless the envelope carries the code; with the envelope the typed code (`WAVE_CYCLE`, `WAVE_CONTRACT`, `WAVE_ATTEMPT`) crosses the boundary. The allowlist stays fail-closed. A Rust-side "wave tool" would be exactly the island AGENTS.md §2 forbids: a second runtime beside the language that only wraps the same calls.

### 2.6 The polygon

`set_limits_enforced(bool)` flips the anti-heroism enforcement — the №1037 `set_reconcile` form. The production code never calls it; the mutated mode exists so the battery proves it observes the real behavior: with the limits off, the positive control (three failures → the pause) goes RED.

## 3. Honest boundaries

1. **The runtime plans; it does not execute.** Nothing here dispatches work, runs a naryad or contacts an executor — the plan is a value, the caller acts on it.
2. **The document is trusted as data, not as identity.** Two workers editing one file without a lock can lose an update — the carrier discipline (one writer, or a diff before the write) belongs to the caller; the runtime adds no lock.
3. **No background auto-pause.** A ticket at its ceiling is paused when a call sees it (an attempt or a plan); no daemon sweeps the document.
4. **`done` without evidence is a violation, not a refusal** (§2.4) — the DoD counts such a naryad as NOT done; the runtime reports it and leaves the verdict to the process.
5. **The budget unit is the caller's.** The runtime compares `budget_spent` with `budget_limit`; it does not know tokens, rubles or minutes.
6. **The MCP reach rides a shipped `.mlog` file.** A host that wants the wave tools serves `examples/wave_runtime.mlog` (or its own tool file over the same builtins); the server binary itself is unchanged.
7. **The MCP tool file is one example, not an SDK.** Its envelope shape (`ok`/`code`/`message`) is a convention of that file, pinned by the surfaces test, not a registry contract.
