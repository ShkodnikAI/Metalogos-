# conformance/provenance — the N2 conformance set of niche C3

**The spec under test:** [docs/spec/artifact-provenance.md](../../docs/spec/artifact-provenance.md)
— the niche-C3 Proposed standard, format v0.1 (2026-12-12) (the
provenance record for artifacts: the I/O boundary manifest, the
sidecar C2PA profile, the loud-refusal write order; ADR-0207 /
ADR-0222; the set v0.2 extension №1150 adds the tri-state verify
cases — the spec §The tri-state verify contract, №1149). **The set
version:** v1.1 — **35 cases** (21
positive/boundary in `cases/`, 14 negative in `negative/`). The
counter is ONLY-UP: a case is added, never removed or merged away; a
shrink is a red (the runner asserts the recorded floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the boundary record (the
  typed fact about one crossing — the pinned channel/direction per
  carrier, the deterministic record digest over the canonical row),
  the origin digest as the byte identity (the G5 pin), the closed
  carrier registry (the 7 shared-boundary carriers with their pinned
  channels/directions — and the media/vision surfaces that must stay
  OUT, ADR-0207 §5), the append-only map (two records of the same
  bytes are two attestations that never contradict), the monotone
  revision sequence across the ingest/emit seam, the use-site rule
  (`require` finds the recorded crossing; `verify_origin` agrees),
  the generation-event sidecar golden (the №706 base + the ADR-0222
  `provider`/`model`/`voice` event fields, the honest markers
  `origin: ""` / `conf: "unspecified"`, `synthetic: true` by
  construction, the pretty №241 JSON), the read path (the 6-field
  base with the additive fields ignored by the serde posture; the
  conservative `synthetic` default for a pre-№337 manifest), the
  media-store agreement (the №337 insert-time `bytes_sha256` fact IS
  the shared SHA-256 vocabulary; the №873 consistency posture — the
  record over the media digest vouches for the materialized bytes;
  the generation bind FORCES the Art. 50 marking), the fixed write
  order (the hash computed in memory BEFORE any write → the data →
  the sidecar `<path>.manifest.json` that pins the bytes ACTUALLY ON
  DISK) and the Ledger export profile (the ADR-0157 in-toto Statement
  layout: the fixed `_type`/`predicateType` URIs, the subject digest
  = the `args_hash` content-binding, the native fields surviving).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  forged carrier name (the registry is the closed vocabulary — a
  non-carrier is a forgery, not a crossing), the malformed origin
  digest forms (the G5 pin), the substituted bytes at the use site
  (`digest mismatch`), the unrecorded digest at the use site
  (`SINK_CLEARANCE: provenance missing` — fail-closed, a silent pass
  is forbidden), the `verify_origin` substitution over a recorded
  row, the №874 fail-closed egress gate (no live record → the side
  effect refuses, the frozen `SINK_CLEARANCE` class), the exact
  duplicate row (append-only, no duplicates), the EMPTY sidecar, the
  corrupt sidecar JSON, the incomplete sidecar (the №706 fixed form
  refuses a missing field), the swapped `bytes_sha256` (the sidecar
  digest disagrees with the store's insert-time fact) and the broken
  write order (the sidecar does not pin the bytes on disk).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «метка снята/изменена → отказ». The spec's honest
limit fixes the mapping: this layer records ORIGIN, not
CONFIDENTIALITY — the label lattice is the other axis (ADR-0207 §5,
«not a taint rewrite»). The honest contour of a changed marker is the
BYTE IDENTITY refusing: the substituted digest at the use site
(`verify_bytes` / `verify_origin` — cases 023/025) and the sidecar
digest that no longer agrees with the store's insert-time fact
(case 031). The «неполный sidecar» cases are the empty/corrupt/missing
field refusals (028/029/030); «подмена bytes_sha256» is the digest
swap (031); «порядок записи hash→данные→sidecar» is the write-order
pair (019/032); «громкий отказ при неудавшемся манифесте» is the
loud-refusal family (024/026/028/029/030 — every one rides the frozen
`SINK_CLEARANCE` class or the constructor error, no new deny word).

## How to run

```bash
cargo test --test conformance_provenance
```

The runner reads `conformance/provenance/{cases,negative}/*.yaml`,
drives the reference implementation (the provenance kernel
`src/provenance.rs`, the media sidecar contour `src/media/`, the
ADR-0157 export mapping), and fails loudly on the first divergence
class, listing every failed case.

## The case schema

```yaml
id: prov-001-boundary-record               # the stable case id
spec_norm: "docs/spec/artifact-provenance.md v0.1 §The boundary record"
op: boundary_record                        # the scenario the runner performs
carrier: read_file                         # the registry carrier name
bytes: "the crossing bytes"                # the value bytes (UTF-8)
revision: 0                                # the record sequence
recorded_at: 100                           # the epoch moment (the host passes it in)
expect:
  verdict: ok | error                      # error = the refusal is the contract
  channel: file                            # the pinned channel class
  direction: ingress                       # the pinned crossing direction
  code: "SINK_CLEARANCE"                   # a substring the refusal must carry
  contains: "provenance missing"           # the typed detail substring
  digest_hex: "…"                          # the pinned SHA-256 (byte identity)
  attestations: 2                          # the map lookup asserts
  registry_size: 7                         # the closed-registry width
  synthetic: true                          # the Art. 50 marking asserts
  kind / origin / conf / provider / model / voice   # the sidecar field asserts
  pretty: true                             # the №241 pretty-JSON form
  statement_type / predicate_type          # the in-toto export URIs
  native_fields: [seq, ts, …]              # the export field survival
```

Ops: `boundary_record`, `digest_form`, `registry_closed`,
`record_digest`, `verify_fresh`, `map_two_attestations`,
`revision_monotone`, `ingress_records`, `egress_records`,
`require_recorded`, `verify_origin_ok`, `require_unrecorded`,
`gate_emit`, `map_duplicate`, `malformed_digest`, `sidecar_golden`,
`sidecar_read_base`, `sidecar_conservative_default`, `store_entry_sha`,
`consistency_agree`, `write_order`, `write_order_hash_mismatch`,
`sidecar_digest_swap`, `sidecar_parse`, `export_intoto`.

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of the
  implementation — the kernel's own suite lives in
  `tests/naryad_873_provenance_kernel.rs` and the real-carrier
  fail-closed wiring in `tests/naryad_874_provenance_gate.rs`.
- The reference implementation is the LIVE contour the spec names:
  the provenance kernel, the media sidecar contour and the export
  mapping. The code-trailer and HTTP-header record forms are ABSENT —
  вне спеки v0.1 — so the set versions the three LIVE forms only.
- The media carriers (media_save, vision_export) are NOT in the
  shared registry (ADR-0207 §5 — the media domain is consumed, never
  rewritten): the set pins that closedness as the negative 021 and
  drives the media sidecar through the `src/media/` SSOT, not the
  registry.
- The process-global provenance store is reset at the battery start
  (the test-harness seam — a serve process never calls it); the
  revision asserts are relative (monotonicity), never absolute, so
  the battery is order-independent.
- The plan's ≥50-cases-per-set metric: this battery records 35
  (above the issue's own 30 target); the counter grows with the
  niche, never shrinks. An external implementation passing this
  battery is the plan's year-scale N2 metric (≥1 per year) — outside
  this naryad. The machine row in metrics.md is a separate owner
  decision (untouched).
