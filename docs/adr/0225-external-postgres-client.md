# ADR-0225: the external Postgres/PostGIS client — the constant-SQL lane, the server-side $n parameters, the column labels

- Date: 2026-12-01
- Status: Accepted (naryad №1034, issue #2139, ZG-3 «ЗАГРИБАЛКА», P0 — the owner word 01.12: «make all the unplanned naryads»; the ordering: №1032 → №1034 → №1033, №1035–№1040 → M1 №1021–№1028)
- Scope: src/builtins/pg.rs (new), src/builtins/mod.rs, src/builtins/registry.rs, src/builtins_classification.rs, src/semantic.rs, src/audit.rs, src/capability.rs, Cargo.toml, examples/leak/n49–n52, examples/p_pg_spot (+ .env sidecar), tests/n1034_pg_integration.rs, .github/workflows/ci.yml

## Context

The language's db surface (№484/№736) is the EMBEDDED lane — `db { url: ... }` + the query/db_execute family over an in-process store. The office corpus (the №559 boundary) carries real workloads that need the EXTERNAL relational world: Postgres 14+ with PostGIS geometry (the geo half of ZG-3 «ЗАГРИБАЛКА» — parcels, geofences, exact-geo labels from №1032). Two gaps make the embedded lane not enough: the data lives OUTSIDE the process (multi-writer, postgis indexes), and the label story needs the OTHER direction — data coming IN from a foreign schema must arrive already labeled, or every consumer re-decides (and someone eventually forgets).

Constraints that shaped the decision:

- №278: the root crate pulls no async runtime for any lane — the db lane included.
- №758: every refusal names its remedy; №898: the offline rung is an EXPLICIT flag, never a silent default.
- №831: the SQL-template gate is the SSOT position table (SQL_ARG_POSITIONS) — a new SQL carrier that does not classify itself is the H-2 gap shape.
- №1032: the user-declarable labels + the per-sink clearance matrix — a foreign column's label must JOIN the same matrix, not invent a parallel one.
- The capability algebra (ADR-0203 §2.4): destructive carriers decide BEFORE the action.

## Decision

Six builtins over the sync `postgres` stack (pure Rust, no libpq, no tokio — №278 holds):

- `pg_connect(dsn_env, schema?) -> Struct<Pg>` — the DSN comes from the allowlisted env lane ONLY (`PG_DSN` | `METALOGOS_PG_DSN`; `[PG_DSN_ENV]` elsewhere, `[PG_DSN_MISSING]` on an unset var). The source text carries the env NAME, never the value. The optional schema literal is FLAT — `{ column: "label" }` — binding DECLARED №1032 words to columns (`[PG_SCHEMA_LABEL]` on an undeclared word; `[PG_SCHEMA_SHAPE]` on a non-flat literal). One slot per process; pg_connect replaces.
- `pg_query(sql, params?) -> List<Struct<Row>` and `pg_query_one(sql, params) -> Struct<Row>` — the READ lane. The SQL rides the typed literal gate (SQL_ARG_POSITIONS entries — a derived template refuses SQL_DYNAMIC at compile time). The $n parameters bind server-side; the values never interpolate into the text. Empty result on pg_query_one is the loud `[PG_QUERY_EMPTY]` — a missing row is a decision point.
- `pg_exec(sql, params?) -> String` — the UNGRANTED write lane; the affected count as a String (the №474 ONE contract). Classified Sink/Irreversible: the destructive literals (DROP/TRUNCATE/DELETE/ALTER — the shared vocabulary) refuse at compile time (the sink-walk CONTENT gate → IRREVERSIBLE_NO_GRANT, the n52 pin) and again at run.
- `pg_exec_with_grant(g, sql, params?) -> String` — the GRANTED write lane: the ledger consumption at the call (ADR-0203 §2.1); the destructive license IS the grant.
- `pg_txn(sqls: List<String>) -> List<String>` — the transaction unit: BEGIN/…/COMMIT atomic, a mid-way failure rolls back naming the statement index (`[PG_TXN_FAILED]`). Not in SQL_ARG_POSITIONS (the argument is a LIST, which is_literal_sql would refuse wholesale): its own arm in check_sql_dynamic screens every element as a literal, and the destructive scan runs per element at run time (`[PG_DESTRUCTIVE_SQL]`).

The LABEL story — the decision's core: the row VALUES are plain data, the row LABELS ride the type system. The compile-time twin (`semantic::install_pg_schemas`, a thread-local installed per invocation — the seed_render_raw contract) collects the program's schema bindings; `pg_row_flow_label` labels every pg_query/pg_query_one result `conf: Private + user: ⋃(schema words)` — the WHOLE-VALUE fail-closed posture (a row is at least as labeled as its most-labeled column; no per-cell precision in №1034 — Phase 3's grant algebra owns the finer cut). The №1032 matrix enforces on both lanes: `respond(rows[0].geom)` with the schema binding `exact_geo` refuses (the n51 pin; the fixed private-egress gate names PII_EGRESS_OUTPUT first — one finding per site).

The cell ladder (row → Struct<Row>): BOOL → Bool; INT2/4/8, FLOAT4/8 → Float; TEXT/VARCHAR/NAME → String; NULL → Unit; EVERYTHING ELSE (NUMERIC, JSON, arrays, geometry) refuses loudly (`[PG_ROW_CELL]` — cast in SQL: `::float8`, `::text`). Fail-closed: no silent stringification of an untyped blob.

The capability rosters: pg_exec/pg_txn join BASELINE_STANDARD (the standard permit posture, db_execute's shape); pg_exec_with_grant mirrors db_execute_with_grant (no roster — the typed grant argument contract); pg_query/pg_query_one/pg_connect are not carriers (Source/Reversible). sink_kind names pg_exec/pg_exec_with_grant/pg_txn "db" — the class mapping and the runtime deny path reuse the SSOT.

The offline rung: `METALOGOS_MOCK_PG=1` (EXPLICIT, №898) installs a client-less slot — the schema still binds, every read returns the deterministic fixture row, every write returns `1`. The golden example p_pg_spot rides it via the .env sidecar; the battery drives every mock verdict; the LIVE road is the CI service container (postgis/postgis:16-3.4, METALOGOS_PG_TEST_DSN). A slot whose flag was torn down mid-process is NO live connection — the mock arm re-checks the flag (fail-closed; the fixture rows never masquerade as real).

## Alternatives

- **Async (tokio-postgres/sqlx)**: rejected — №278; the call sites are synchronous, the interpreter lanes are sync; a runtime thread-pool per builtin is the complexity the dep-graph decision forbids.
- **libpq binding**: rejected — the C dependency breaks the pure-Rust build matrix (the MSRV floor 1.93.1, the cross targets) for nothing the pure stack lacks.
- **Per-cell labels (the column-typed projection struct)**: rejected for №1034 — the whole-value posture needs no schema discovery at analysis time and cannot under-approximate; the finer cut belongs to the Phase-3 grant algebra where the owner decides per projection.
- **pg_query not destructively screened (SELECT-only contract by naming)**: rejected — the Postgres wire protocol executes DDL through the extended query path happily; the runtime scan closes the read lane.
- **The DSN as a program literal**: rejected outright — the value rides the secret lane; a literal DSN would be the first-secret-in-source-text precedent.

## Consequences

- The external lane inherits the full gate stack by construction: the SSOT tables (SQL_ARG_POSITIONS, sink_kind, the classification) cover the pg names, the №1032 matrix reads pg rows like any labeled value, the capability algebra meters the destructive forms.
- The label precision on rows is coarse (whole-value); consumers cure with redact (bottom) or hash_keyed (the №806 comparability) — the same moves the internal lane uses. Phase 3 owns the finer cut.
- NUMERIC/JSON/geometry cells refuse until cast in SQL — the loud-gap posture: an office corpus that hits the ladder writes `::text` once and the contract is visible at the site.
- One slot per process: multi-database programs are out of scope for №1034 (the naryad names the seam; the slot struct carries dsn_env, so a named-slot extension is additive).
- The battery's live road runs in CI only; locally the mock verdicts are the contract (the honest SKIP line names it).

## Verification

- negatives n49 (SQL_DYNAMIC), n50 (SECRET_LEAK), n51 (PII_EGRESS_OUTPUT — the exact_geo row at the respond body), n52 (IRREVERSIBLE_NO_GRANT — the ungranted DROP); golden p_pg_spot (the mock rung, TW + the golden cycle); the battery tests/n1034_pg_integration.rs (the mock verdicts + the compile pins + the live CI road); the leak suite 63 negatives stay closed (the №831 SSOT re-check caught — and the rebuild fixed — a dropped db_execute_with_grant position during development).
