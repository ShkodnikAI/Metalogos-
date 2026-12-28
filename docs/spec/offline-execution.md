# Offline Execution — the Network-Rung ↔ Local-Pair Registry, the METALOGOS_OFFLINE Declaration and the network_required Refusal Contract (niche 8E-1/C5)

**Status: Proposed standard — ниша 8E-1/C5, формат v0.1 (2026-12-28).**
This page is the offline-execution spec of the strategy plan (the
provider-agnostic local-first vertical, ADR-0208; the wave W-E record,
dispatch gh#2449). The machine content is live on main: the provider
contract (`src/provider_contract.rs` — №879), the closed roster
(`local | anthropic | openai | ollama | colibri` + the local pairs of
№1153: `llamacpp`, `candle`, `replay`), the offline gate
(`METALOGOS_OFFLINE` / `METALOGOS_NET=0` — №1155) and the OFFLINE_SUITE
machine fact (№881 — 10000 bp, 12/12, the floor 8000 bp in
`scripts/ci/gate_039_goals.txt`, only-up; the behavioral proof — the
network-less CI namespace — rides №1155).
The ADR record is [ADR-0244](../adr/0244-offline-execution-contract.md).

This page REFERENCES the frozen contracts, never redefines them: the
closed provider roster (№879 — a new provider is an explicit future
transaction), the refusal vocabulary (№385 — the offline refusal rides
the EXISTING `LLM_PROVIDER_UNAVAILABLE` class, no new deny word) and
the local-first posture (ADR-0208 §2.2 — the explicit local choice,
№898).

## The registry — every network rung carries a local pair

Every external rung of the closed roster has a LOCAL PAIR: the
offline-capable lane a program switches to by CONFIG (the `llm {}`
provider field or `METALOGOS_LLM_PROVIDER`), never by code. The
registry is closed with the roster — a rung enters the registry with
its pair, in the same explicit transaction.

| Network rung | Local pair | Pair form | Byte-determinism |
|---|---|---|---|
| `anthropic` | `llamacpp` | the local OpenAI-compatible engine (`METALOGOS_LLAMACPP_BASE_URL`, default `127.0.0.1:8080/v1`) | not claimed |
| `openai` | `llamacpp` | the same engine (the OpenAI-compatible shape is the pair's own protocol) | not claimed |
| `ollama` | `candle` | the in-process GGUF lane (`METALOGOS_CANDLE_GGUF`; candle off-by-default) | greedy-only (temperature 0) |
| `colibri` | `llamacpp` | both lanes are local engines — the same engine class | not claimed |
| `replay` | — (replay IS local) | the recorded session (`METALOGOS_REPLAY_FILE`) | byte-exact, proven |
| `local` | — (already local) | MockLlm (№454/№487) | byte-exact, proven |

The pairing table is a CONTRACT view, not a router: the contract
(`provider_contract.rs`) reports the pair's capabilities honestly —
`deterministic_answer` is claimed ONLY for the byte-exact lanes
(replay; the greedy-pinned candle posture; MockLlm), never for the
sampling engine (llamacpp).

## The declaration — METALOGOS_OFFLINE

`METALOGOS_OFFLINE=1` (or the operational twin `METALOGOS_NET=0`)
declares the offline execution posture for the process. Under the
declaration:

- every rung whose RESOLVED endpoint is non-loopback refuses BEFORE any
  connect — the gate sits in the dispatch path, ahead of the HTTP
  client build;
- loopback endpoints (`127.0.0.0/8`, `::1`, `localhost`) are exempt —
  offline means EXTERNAL-network-less, not engine-less: the local
  engine lanes keep serving;
- the posture is fail-closed — no fallback to an ungated path, no
  partial answers, no silent degradation (the №1134 strict-env form).

## The refusal contract — network_required

A gated rung refuses with a NAMED reason:

```
network_required: rung '<rung>' resolves to a non-loopback endpoint —
the offline declaration (METALOGOS_OFFLINE/METALOGOS_NET=0) refuses the
external network before any connect
```

- the refusal rides the EXISTING `LLM_PROVIDER_UNAVAILABLE` class
  (№385 — the frozen vocabulary stands);
- the refusal names the rung; the operator retargets the rung to a
  loopback pair or drops the declaration;
- fail-closed: the chain may continue over the remaining rungs (the
  №879 failover semantics stand) — but an UNGATED external attempt
  never happens.

## The behavioral proof — OFFLINE_SUITE (№881)

The OFFLINE_SUITE fact counts the registered LLM-surface checks that
execute without the external network (the share, basis points; the
floor 8000 bp only-up). The registry rows are DECLARATIONS backed by
files (the №862 form — a forged row is uncovered); the BEHAVIORAL leg
is the proof that the registered suite runs GREEN inside a network-less
execution environment:

- the CI job runs the suite under `unshare -n` (no network interface at
  all), with `METALOGOS_NET=0` and `METALOGOS_OFFLINE=1` set;
- the whole leak corpus (`tests/run_leak_suite.rs`) plus the provider
  and offline-contract batteries pass in that namespace;
- any accidental external connection attempt inside the namespace fails
  at the socket level AND (for the gated rungs) at the dispatch gate —
  the two layers compose.

## Honest limits (v0.1)

- **Byte-determinism is claimed ONLY where proven**: the replay pair
  and the cache hits return recorded/computed bytes; MockLlm is
  deterministic by construction (№454/№487); the candle lane is pinned
  greedy-only (temperature 0); the llamacpp engine makes NO determinism
  claim (server-side sampling) — the №237 lesson holds: nondeterminism
  of real mode is honestly fixed, never papered over.
- **The replay session is closed**: a miss refuses loudly
  (fail-closed); it never falls through to a network lane. Recording is
  the explicit opt-in (`METALOGOS_REPLAY_MODE=record`), the replay is
  the default posture.
- **The engine pairs need the engine**: llama.cpp absent → the loud
  connect refusal (the №1132 Colibri precedent); the candle lane
  without the feature or the GGUF path → the loud refusal naming the
  rebuild/env requirement. Nothing is vendored (the wave boundary).
- **The proof covers the registered suite only** — a check outside the
  OFFLINE_SUITE roster is not claimed by this spec.
- **The gate is process-scoped**: the declaration binds the process
  that carries it; a subprocess that escapes the namespace is outside
  the gate (the namespace is the outer layer — the two compose, the
  gate never substitutes the namespace).
- When a machine form lands, the spec grows through a versioned format
  bump, never silently.
