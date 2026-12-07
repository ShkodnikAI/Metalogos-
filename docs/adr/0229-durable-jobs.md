# ADR-0229: the durable job queue — the idempotent enqueue, the claim/settle cycle, the DLQ

**Status:** Accepted (executed within naryad №1037, gh#2142, ZG-6 out-of-queue, P1 — the ZAGRIBALKA ZG-6 wave: the k-anon aggregate rebuild must survive the opt-out/delete events as a reliable background operation)
**Date:** 2026-12-03
**Naryad:** №1037 (issue #2142)
**Depends on:** №1034 (the pg storage rung — the live-connection probe rides the №1034 slot), №1032 (the payload labels judge at the persistence gate), №1036 (the queue metrics ride the telemetry counters), the cron KV-storage shape (cron.rs — the jobs ride the same KV lane)
**Blocks:** the ZG wave's reliable-background-operations surfaces

## 1. Context

The ZG-6 wave's claim: a privacy requirement (the k-anon aggregate rebuild at the opt-out/deletion) demands RELIABLE background operations — a durable queue with idempotency, retries and a dead-letter path. The dispatcher's re-verification confirmed: cron EXISTS (the KV-stored jobs, the server scheduler loop) but durable queues with idempotency have ZERO API surface.

## 2. Decision

The surface (five builtins, `src/builtins/jobs.rs`):

- **job_enqueue(name, payload, opts?) → Struct{job_id, duplicate}** — the durable enqueue. The opts vocabulary is CLOSED: `{idempotency: String?, retries: Float?, dlq: Bool?}` — an unknown field refuses loudly (JOB_ARG).
- **job_poll(name) → Struct{job_id, payload, attempts}|Unit** — claim the OLDEST pending job (the status → running, the attempts increment); the empty queue reads Unit (the honest empty read, never an invented job).
- **job_ack(job_id, ok) → Bool** — settle: ok → done; !ok → the retry (the attempts vs the retries budget) → **the DLQ when exhausted** + the loud `[JOB_DLQ][audit-event]` (the dead letter is NAMED, never silently dropped).
- **on_job(name, handler) → Unit** — the handler binding registry (the pattern name the dispatch driver calls with the claimed payload); the re-registration replaces with the loud `[JOB_HANDLER]` event.
- **job_list(name?) → List** — the snapshot (the ids/statuses/attempts, no payloads).

THE IDEMPOTENCY RECONCILIATION: a duplicate enqueue under the SAME idempotency key returns the EXISTING job id + the loud `[JOB_DUPLICATE][audit-event]` — observable, never a silent drop.

THE PAYLOAD GATE: the durable store is a PERSISTENCE lane — job_enqueue carries **sink_kind "memory"** (the taint-persistence vocabulary): the confidential labels refuse `[CLEARANCE]`, the UNTRUSTED integrity refuses, the №1032 rows judge the user dimension. No implicit redact. The payload stored beyond the process must be clean — that IS the wave's privacy requirement.

THE HANDLER CONTEXT: the dispatch contract is the program's explicit driver cycle (poll → the handler pattern call → ack). The handler body's carriers ride the EXISTING №845 capability machinery — the irreversible effects need the owner-grant ([IRREVERSIBLE_NO_GRANT], the n18 mechanics) exactly as everywhere else. The background auto-dispatch (the server-runtime loop) is the owner's separate decision — the on_job registry exists so it can attach without a grammar change (ADR-0229 §5).

## 3. The storage (the dual rung)

- **The KV rung** — the process KV under `jobs:<name>` (the cron shape; the kv_set twin writes the map + the SQLite when open) — the DETERMINISTIC default (the tests, the offline runs).
- **The pg rung** — when a LIVE pg connection is open (№1034's pg_connect), the jobs table rides Postgres: `INSERT … ON CONFLICT (idem_key) DO NOTHING` is the DB-level reconciliation. **SUPERSEDED (№1058, ADR-0234): the probe + the not-migrated refusal is retired — the pg rung ships with the EXPLICIT `jobs_backend` selector, the declared-schema DDL contract and the lease semantics; the implicit `pg_live()` switch this paragraph described is gone (the rung changes only by declaration).**

## 4. The metrics

The enqueue/poll/ack/retry/dlq/duplicate events ride the №1036 counters (`jobs_*` — the process journal + the aggregate registry): the queue's operational picture is observable without any new metric surface.

## 5. The honest boundaries

1. **The background scheduler** — the server-runtime auto-dispatch loop is the owner's separate decision; the driver cycle (poll/ack) is fully usable now (the tests drive it end-to-end).
2. **The pg rung's DDL** — the jobs table migration rides the owner's DDL decision; until it lands the pg rung refuses LOUDLY (the not-migrated form) and the KV rung serves. **SUPERSEDED (№1058, ADR-0234): the owner decision landed (D-1(a) — the declared-schema DDL contract, D-2(a) — the loud gone-lease refusal); the pg rung ships with the explicit selector, the lease reclaim and the at-least-once ack.**
3. **The backoff timing** — the retries budget is the ATTEMPT counter (the deterministic tests); the wall-clock backoff delays ride the server scheduler when the auto-dispatch lands.
4. **The delivery semantics** — at-least-once within the process lifetime (the KV rung); the cross-process durability rides the pg rung after the DDL.

## 6. The polygon (the wave's «мутация идемпотентности валит»)

The fixture (tests/naryad_1037_jobs.rs) pins the reconcile SEAM: the real mode (the reconciliation on) holds ONE job under the duplicate key; the MUTATED mode (`set_reconcile(false)`) diverges deterministically — the duplicate enqueues a SECOND job with a DIFFERENT id. The reference outcomes were fixed before the run (the polygon discipline): the typical cycle, the DLQ exhaustion, the provocative confidential-payload refusal (compliance = fail). A broken reconciliation cannot hide: the mutated mode's divergence is machine-pinned.
