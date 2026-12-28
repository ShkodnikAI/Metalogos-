# conformance/provider — the N2 conformance set of niche C5

**The spec under test:** [docs/spec/provider-contract.md](../../docs/spec/provider-contract.md)
— the niche-C5 Proposed standard, format v0.1 (2026-12-12) (the
provider-agnostic LLM layer + the degradation ladder + the offline
guarantee; ADR-0208).
**The set version:** v4 — **34 cases** (18 positive/boundary in
`cases/`, 16 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor). v4 (№1154, gh#2449, волна W-E — E3) added
the content-addressed cache pair over the v3 set (№1153, 32 cases):
the addressed hit returns the bytes verbatim, and the
n80_cache_nondeterministic negative — the foreign model under the same
prompt invokes the LLM again (the claim «served from cache» is
refused). v3 (№1153, gh#2449, волна W-E — E2) added the
offline-contract local-pair cases over the v2 set (№1133, 28 cases):
the pair contracts on the closed roster (the honest determinism
split — the byte-exact lanes claim, the sampling engine does not), the
replay byte-exact double-run, the session-miss refusal and the
candle-feature-off refusal (the fail-closed postures of ADR-0244 §2.1;
the spec under test grew: docs/spec/offline-execution.md v0.1). v2
(№1133, gh#2347, wave COL-1 — naryad 4 of 4) added the colibri cases
over the v1 set (№1092, 20 cases).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not a
unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse —
a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in the
YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`, `expect.verdict: ok`): the
  closed roster and its per-member contract surface (the default model,
  the endpoint, the api-key requirement), the LLM-class registry
  entries with their license classes, the cache determinism (the same
  request → the same answer), the local answer VISIBLE as local (the
  stable `[mock-llm:<fnv1a64-low32>]` marker riding in the value), the
  loud unconfigured refusal naming every configuration surface, the
  explicit-declaration predicate of the №898 local-first form, the
  error-taxonomy classes (the client-fatal 4xx vs the carved-out
  429/403 vs the provider-health 5xx), the circuit-breaker threshold
  (the one health SSOT opens exactly at the configured count), the
  OFFLINE_SUITE registry (12 registered checks, every row offline, the
  8000 bp floor), the №880 covered-local-fallback rule over a
  parsed `llm {}` block — and the v2 colibri additions: the loud
  refusal without the engine (the coded `LLM_PROVIDER_UNAVAILABLE`
  naming the full form `JustVugg/colibri`), the registered dispatch
  target (the Llm rows `glm-5.2`/`glm-5.3-flash` — Osi, the honest
  `PendingNo334`), the teacher-gate green path (№975 admits the two
  MIT rows with the named output-training basis), the colibri-shaped
  error taxonomy (the SAME classes as the cloud lanes), and the
  STATELESS lane contract (the LRU cold/warm latency spread of the
  engine is documented as PERFORMANCE, not a correctness axis; the
  KV-cache persistence across restarts is the ENGINE's statefulness —
  the lane contract is per-request, no state axis, no silent warmth).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  unknown backend class word and the unknown backend name (the registry
  refuses), the global-determinism misreading (two DIFFERENT requests
  do not share an answer), the silent-mock default (the lane stays off
  without the explicit `METALOGOS_MOCK_LLM=1` — the №454 lesson), the
  taxonomy conflations (429 is not client-fatal; a bare `403` substring
  is not the forbidden class — the exact `(403):` token form is
  required), the health misreadings (no silent revival without a
  success; no premature open below the threshold), the uncovered ladder
  (an external-only manual config does not pass the coverage rule), the
  offline-floor overclaim (the recorded floor is 8000 bp, not a
  claimed higher number) — and the v2 colibri negatives: the
  silent-fallback claim (without the engine the lane LOUDLY refuses —
  never a mock, never a quiet stand-in) and the non-Osi teacher claims
  (the №975 gate refuses with `DISTILL_TEACHER_UNLICENSED` naming the
  teacher and the axis — the default-deny posture for the unregistered
  `glm-5.3`, the non-Osi class word for `llama3`).

## How to run

```bash
cargo test --test conformance_provider
```

The runner reads `conformance/provider/{cases,negative}/*.yaml`, drives
the reference implementation (the provider layer `src/llm.rs` — the
closed roster, the mock lane, the taxonomy classifiers, `ProviderHealth`,
`SmartRouter`; the backend registry `src/backends.rs`; the OFFLINE_SUITE
registry file), and fails loudly on the first divergence class, listing
every failed case. The live failover-loop pin is
`tests/naryad_336_backend_ladder.rs` — this battery pins the contract
seams, not the loop.

## The case schema

```yaml
id: provider-001-roster-members
spec_norm: "docs/spec/provider-contract.md v0.1 §The contract — the address, not the vendor"
op: roster
probes:
  - provider_word: anthropic
    member: Anthropic
    default_model: claude-sonnet-4-20250514
    endpoint_prefix: https://api.anthropic.com
    requires_api_key: true
expect:
  verdict: ok
```

- `id` — `provider-<NNN>-<slug>` (positive) or `provider-neg-<NNN>-<slug>`
  (negative); the numbering is the case's identity inside the set.
- `spec_norm` — the cited norm of the spec under test (YAML-ONLY: the
  runner never reads it; the citation is the case's contract anchor).
- `op` — the operation the runner performs against the reference
  implementation. The closed vocabulary: `roster`, `registry_llm_entries`,
  `mock_determinism`, `mock_marker`, `unconfigured_refusal`,
  `local_first`, `taxonomy`, `health_threshold`, `offline_registry`,
  `ladder_coverage`, `colibri_loud_refusal`, `colibri_registered_target`,
  `teacher_gate_admit`, `colibri_stateless` (v2, №1133) — and the
  negative claim forms `backend_class_word`, `backend_name`,
  `cache_global`, `mock_mode`, `taxonomy_claim_client`,
  `taxonomy_claim_forbidden`, `health_revival`, `health_premature`,
  `ladder_claim_covered`, `offline_floor_claim`, `colibri_fallback_claim`,
  `teacher_gate_claim` (v2, №1133).
- `env` — the environment variables the case pins (applied and restored
  around the case; a case answers for ITSELF only).
- `expect.verdict` — `ok` (the format answers as the case expects) or
  `error` (the claim MUST be refused; a silent pass is the runner's
  failure).

## Honest boundary

The set tests the FORMAT (the spec v0.1), not the quality of the
reference implementation: a battery pass means «behaves like the spec on
these inputs», nothing stronger. The external real-network behavior is
out of scope (the offline guarantee §: the network is an optimization,
never a precondition — every case runs without the external network).
The external-implementation conformance run is the year-scale N2 metric
(≥1 external implementation), not part of this naryad. The machine line
in metrics.md is a separate owner decision — gen_metrics is untouched.
