# ADR-0234: the jobs pg rung — the explicit selector, the lease-based reclaim, the at-least-once ack

**Status:** Accepted (executed within naryad №1058, gh#2206, ZG-10 out-of-queue, P1 — the ZAGRIBALKA ZG-2 wave remainder)
**Date:** 2026-12-07
**Naryad:** №1058 (issue #2206)
**Depends on:** №1034/ADR-0225 (the pg primitives, the DSN allowlist, the row-label twin), №1036/ADR-0228 (the queue counters), №1037/ADR-0229 (the KV rung, the ack/DLQ semantics, the polygon seam), №1032 (the payload clearance matrix), ADR-0060 (schema-as-code)
**Supersedes:** ADR-0229 §3 (the pg-rung probe shape) and §5 boundary 2 (the DDL deferral) — the pg rung ships now, per the owner's directive to finish the ZG-2 wave
**Owner decisions (2026-12-07, issue #2206, the owner comment):** **D-1(a)** — the language owns the jobs DDL: the schema is declared in the program per ADR-0060 and the language creates it, additive-only; **D-2(a)** — `job_ack` by a reaped claim refuses the loud `[JOB_ACK_STALE]`: the at-least-once is visible, never silent

## 1. Context

ADR-0229 shipped the durable queue with the KV rung only: the process store does not survive a restart and several workers do not coordinate — no lease, no concurrent claim, no cross-process durability. The pg rung shipped as the probe + the loud not-migrated refusal, with two owner decisions explicitly deferred (ADR-0229 §3, §5 boundary 2). The ZG-2 wave (the owner's directive of 05.12) ordered the rung finished; the dispatcher's re-verification pinned the gaps: `SKIP LOCKED` — 0 occurrences in src/, no lease/reap, no `JOB_ACK_STALE`, and the rung switch was IMPLICIT (by the live-connection probe — a divergence from the deterministic-default posture).

## 2. Decision

### 2.1 The explicit rung selector

The storage rung is the closed `mlogserver { jobs_backend: "kv" | "pg" }` declaration. Anything else is the parse-time `[JOBS_BACKEND_ARG]` refusal naming the allowed values. The default stays the deterministic KV rung; the ADR-0229 §3 implicit `pg_live()` switch is RETIRED — the rung changes ONLY by declaration. The rung state is installed from the parsed declarations at every program entry (both executor lanes: TW and VM), and resets at the entry — the rung never leaks across programs. With `jobs_backend: "pg"` and no live connection the ops refuse the loud `[PG_NOT_CONNECTED]` — the №1034 semantics, no new DSN code (the allowlist and the secret lane are untouched).

### 2.2 The DDL contract (D-1(a))

The pg rung rides the DECLARED `schema jobs { table job { … } }` (ADR-0060 schema-as-code). The declaration IS the DDL contract:

- the required columns are validated on every rung op (loud `[JOBS_SCHEMA]` naming the missing/wrong column): `id: String, name: String, idempotency_key: String, state: String, attempts: Int, max_attempts: Int, available_at: Int, claimed_at: Int, lease: String, payload: Text, dlq_name: String nullable`;
- the canonical program shape declares `db { url }` alongside (the issue's example form — the ADR-0060 declaration shape): the schema DDL replays into the declared lane additively, and the RUNG's own creation rides the pg connection at the first rung op. A schema-bearing program without the db declaration keeps the historical ADR-0060 direct-run refusal (unchanged);
- the language creates the table itself, ADDITIVELY only: `CREATE SCHEMA IF NOT EXISTS jobs`, the table from the PG-dialect SSOT twin (`ast::schema_table_ddl_pg` — the same AST the SQLite SSOT renders, №611 discipline), and the `(name, idempotency_key)` unique index the DB-level reconcile requires. Never ALTER/DROP — a manual drift is not accepted (D-1(a)); column names are grammar IDENT tokens, so the DDL render has no quote-injection surface by construction;
- the external-DDL alternative (D-1(b)) is rejected: it recreates the dual-source schema drift ADR-0060 was written against, breaks the one-battery rung-parity verifiability, and needs a new label source outside the naryad surface.

### 2.3 The claim/ack/lease contract (D-2(a))

- **Enqueue**: `INSERT … ON CONFLICT (name, idempotency_key) DO NOTHING RETURNING id`; the conflict returns the EXISTING id with the loud `[JOB_DUPLICATE]` — the same observable reconciliation the KV rung keeps. The polygon mutation (`set_reconcile(false)`) drops the clause: the LIVE rung dies on the unique index (the constraint-backed red proof — a broken reconcile cannot hide), the offline mock rung diverges like the KV rung (two rows).
- **Poll/claim**: one transaction — `SELECT … FOR UPDATE SKIP LOCKED` (the oldest available pending job, `available_at ASC, id ASC`) → `UPDATE state='running', attempts=attempts+1, claimed_at=$now, lease=$token`. Two parallel workers never get one task; the empty queue reads Unit. The KV rung runs the SAME state machine over its storage under one RMW lock hold (`memory::kv_update` — the parse-mutate-serialize inside one store-lock hold; the №1058 fix that makes the two-thread contract hold on the deterministic rung too).
- **Ack**: `job_ack(job_id, ok, lease?)` — the third argument is the poll's lease ECHO. A token-carrying ack of a GONE lease (reaped, or re-claimed under a new token) refuses the loud `[JOB_ACK_STALE]` (an audit-event + the `try`-branchable code in `ORIGIN_STAMPED_CODES`): the double execution is VISIBLE. The token-less ack keeps the legacy best-effort receipt (the KV behavior does not change — the naryad is NOT breaking). The settle: ok → done; !ok → retry while `attempts ≤ max_retries`, else the `dlq` status + the loud `[JOB_DLQ]` (the DLQ NAME rides `opts.dlq` as a String — additive over the legacy Bool).
- **Lease reclaim**: `job_reap(name, stale_after_ms?)` (the default window 5 min) and the boot sweep (one call at the server boot, the №522 one-constructor rule) return the expired `running` claims to pending, each with the loud `[JOB_LEASE_EXPIRED]` event; the new `jobs_reaped` counter rides the №1036 journal. The cutoff is inclusive (`claimed_at ≤ now − stale`), so the deterministic tests pin the window exactly.

### 2.4 The rung-parity and the retry timing

One battery drives both rungs: the offline pg rung (the EXPLICIT `METALOGOS_MOCK_PG=1`, №898) runs the SAME state machine over an in-process store, so the deterministic battery asserts the identical outcomes without a socket; the live road (`METALOGOS_PG_TEST_DSN`, the CI container) proves the SQL. The retry timing is the ONE honest rung difference: the KV lane retries immediately (`available_at = 0` — the naryad is NOT breaking, the process-local lane has no wall-clock coordination need), the pg lane spaces retries with the deterministic doubling backoff (`available_at = now + 1000·2^(attempts−1)` ms, no jitter). The ATTEMPT BUDGET (`attempts > max_retries` → DLQ) is the same contract on both rungs (ADR-0229 §5.3).

### 2.5 The labels

The pg read-back rows (`job_poll`/`job_list`/`job_reap`) carry the db_private whole-value compile posture through the `pg_row_flow_label` twin (№1034) — gated on the EXPLICIT pg rung declaration; the KV rung keeps the historical bottom-through (no program breaks). The payload VALUE survives the full round trip unchanged — what the enqueue gate admitted (persistence lane, sink_kind "memory", the №1032 rows) comes back, never weakened; the compile-time posture only STRENGTHENS the direction (db_private), which is fail-closed, not laundering. The job_enqueue handle stays a write receipt (not a row read) — typed alike on both rungs.

The settle loop rides the №729 read-back pair table: `job_poll → job_ack` (key_arg 0 — the job_id lookup key; key_arg 2 — the lease echo; the `jobs` domain). The claim handles return to the queue that issued them, nothing persists from the args (the lease must match the held claim or the loud `[JOB_ACK_STALE]` refuses), and job_ack returns a Bool receipt — no data channel through the args. Poisoned clears nothing anywhere (the №729 site guard); a foreign (non-pair-provenance) id keeps the generic sink gate — the exemption never widens past the pair's own provenance.

## 3. The polygon (the reconcile seam)

The real mode holds ONE job under the duplicate key on both rungs (the KV lookup; the pg `ON CONFLICT`). The mutated mode diverges deterministically on the KV rung and the mock store (a SECOND job); on the LIVE pg rung it dies on the unique index — the red proof is stronger: the constraint makes the broken reconcile LOUD. The reference outcomes were fixed before the run (the polygon discipline).

## 4. Honest boundaries

1. **At-least-once, not exactly-once.** The handler must be idempotent: the lease returns the task if the worker dies after a side effect; the token-carrying ack refuses only when the claim is provably gone.
2. **The token-less ack stays legacy.** A worker that drops the token keeps the best-effort receipt — the visibility contract rides the token-carrying form (the ratified D-2 boundary: the refusal fires only for a provably gone lease).
3. **The sweep is not a daemon.** The reclaim happens at the boot sweep and at the explicit `job_reap` calls; a periodic sweeping loop would brush the ADR-0229 §5 background auto-dispatch boundary — it stays the owner's separate decision.
4. **The DDL is additive-only.** Column drop/rename on the jobs table is not supported (ADR-0060); the table belongs to the language.
5. **The KV rung has no wall-clock backoff** (the retry timing difference, §2.4) — documented, tested, not hidden.
6. **The mock rung proves the state machine, the live road proves the SQL.** The mock store cannot emulate the unique index (the mutated mode diverges there); the live road is the constraint's proof.
7. **The ids**: the KV rung keeps the historical `job-N`; the pg rung uses `job-<pid>-N` — the process prefix keeps the ids unique across the servers sharing the declared table.
