# ADR-0244: the offline execution contract — the network-rung ↔ local-pair registry, the METALOGOS_OFFLINE declaration, the network_required refusal contract

**Status:** Proposed (executed within naryad №1152, волна W-E «Provider-Agnostic Local-First: оффлайн-контракт», P1 — the status flips to Accepted at the owner's acceptance)
**Date:** 2026-12-28
**Naryad:** №1152 (issue #2444, the dispatch gh#2449 — the owner's verbatim word of 2026-12-27/28 recorded in the dispatch issue)
**Depends on:** ADR-0208 (provider-agnostic local-first — the local-first posture and the §2.5 OFFLINE_SUITE definition), №879 (`src/provider_contract.rs` — the provider-agnostic contract the wave consumes, never rewrites), №881 (the OFFLINE_SUITE machine fact — 10000 bp, 12/12, the floor 8000 bp in `scripts/ci/gate_039_goals.txt`, only-up), №383 (the docs language lint), №385 (the frozen refusal vocabulary — the refusal below rides the EXISTING `LLM_PROVIDER_UNAVAILABLE` class, no new deny word)
**Extends:** the 8E-1/C5 line (the plan §V.7 W-E) — the offline-contract layer ON TOP of the live provider surface (`src/llm.rs`, `src/provider_contract.rs` consumed, never rewritten). Supersedes nothing: ADR-0208 §2.5 already defines the OFFLINE_SUITE metric; this record defines the EXECUTION contract that makes the metric behavioral (the CI proof is №1155).
**Owner decisions:** the ADR files Proposed — the Acceptance is the separate owner word (the ADR-0242/0243 precedent; the plan's C5 `owner_decision: true` line).

## 1. Context

The provider surface is live, the offline EXECUTION contract is not. The fact-base, recounted from the tree (main `a8451f85`, verified 2026-12-28):

- **The provider contract lives** (№879/ADR-0208 §2.1): `src/provider_contract.rs` (454 lines — the capabilities/limits/health view), the CLOSED roster (`local | anthropic | openai | ollama | colibri` — `contract_for_name`; a new provider is an explicit future transaction), the local-first default (the empty `llm {}` roster reads Local, §2.2), the covered-fallback rule (№880: the chain ends in a local rung or a loud refusal).
- **The HTTP rungs live**: `enum Provider` (Anthropic/OpenAI/Ollama/Colibri — `src/llm.rs:258`), the OpenAI-compatible dispatch (the router's `_` arm), the retry ladder (№879 — MAX_RETRIES 3, the 120s legacy ceiling).
- **The OFFLINE_SUITE fact is STRUCTURAL** (№881): 10000 bp (12/12 registered checks, every row `offline=yes` with a live file) — the SHARE of registered LLM-surface checks that execute without the external network. There is NO behavioral proof: `offline_suite.sh`, `METALOGOS_NET`, `METALOGOS_OFFLINE` — 0 occurrences on main (grepped 2026-12-28); no CI job runs the suite inside a network-less namespace. A forged/unwired registry row is caught by the №881 traps, but NOTHING proves the SUITE ITSELF survives a dead network interface.
- **The gap, named honestly**: a check marked `offline=yes` passes today on the runner's TRUST — the runner HAS a network interface, and nothing in the execution environment would catch an accidental external connection. The metric counts declarations backed by files; the contract below gives the execution environment teeth.
- **The local pairs are not uniform**: `local` (MockLlm) is deterministic and offline BY CONSTRUCTION (№454/№487); an engine pair (llama.cpp, candle-GGUF) is offline but NOT byte-deterministic in general (the server may sample; only temperature-0/greedy pinning is deterministic); the replay pair is byte-exact BY CONSTRUCTION (it returns recorded bytes). The contract must NOT claim byte-determinism where it is not proven (the №237 lesson).

## 2. The decision — the three contract objects

### 2.1 The registry: network rung ↔ local pair

Every EXTERNAL rung of the closed roster carries a LOCAL PAIR — the offline replacement a program executes when the external network is not available (absent, forbidden, or declared off). The registry is CLOSED with the roster (a new rung enters with its pair, the same explicit transaction):

| Network rung | Local pair | Pair form | Byte-determinism |
|---|---|---|---|
| `anthropic` | `llamacpp` | the local OpenAI-compatible engine (`METALOGOS_LLAMACPP_BASE_URL`, default `127.0.0.1:8080/v1`) | not claimed (server-side sampling) |
| `openai` | `llamacpp` | the same engine — the OpenAI-compatible shape is the pair's own protocol | not claimed |
| `ollama` | `candle` | the in-process GGUF lane (`METALOGOS_CANDLE_GGUF`; candle stays off-by-default) | greedy-only (temperature 0, pinned) |
| `colibri` | `llamacpp` | both are local engine lanes — the same engine class serves the pair | not claimed |
| `replay` | — (replay IS local) | the recorded session file (`METALOGOS_REPLAY_FILE`) — byte-exact return of the recorded bytes | **byte-exact, proven** |
| `local` | — (already local) | MockLlm, the №454/№487 marker | **byte-exact, proven** |

The pair is a CONFIG choice, never a code change: `llm { providers: [{ alias: off, provider: llamacpp }] }` or `METALOGOS_LLM_PROVIDER=llamacpp` switches the lane — zero lines of program code (the №879 contract consumes the same `ProviderSlot`).

### 2.2 The declaration: METALOGOS_OFFLINE

`METALOGOS_OFFLINE=1` (and its operational twin `METALOGOS_NET=0` — the same posture, named for the CI/namespace context) declares the offline execution posture for the PROCESS:

- every external (non-loopback) rung refuses BEFORE any connect — the refusal fires in the dispatch path, before the HTTP client touches a socket;
- loopback endpoints (`127.0.0.0/8`, `::1`, `localhost`) are EXEMPT — the local engine lanes (llamacpp, colibri's default, ollama-on-localhost) keep working: offline does not mean engine-less, it means EXTERNAL-network-less;
- the declaration never degrades silently: it is not a preference, it is a fail-closed gate (the same posture №1134 gave the strict key surfaces).

### 2.3 The refusal contract: network_required

The refusal of a gated rung is NAMED, not silent:

```
network_required: rung '<rung>' resolves to a non-loopback endpoint —
the offline declaration (METALOGOS_OFFLINE/METALOGOS_NET=0) refuses the
external network before any connect
```

- the refusal rides the EXISTING `LLM_PROVIDER_UNAVAILABLE` class (№385 — the vocabulary does not grow; the provider surface is genuinely unavailable under the declared posture);
- the refusal names the rung and the resolved endpoint class — the operator can retarget the rung to a loopback pair or drop the declaration;
- fail-closed: no fallback to an ungated path, no partial answers.

## 3. What this ADR does NOT decide

- The BYTE-determinism of the engine pairs (llamacpp, candle): claimed only where proven (temperature-0/greedy pinning for candle is pinned in №1153; llama.cpp server-side sampling is honestly unclaimed — the №237 lesson).
- The enforcement mechanics (the CI namespace, the leak-suite run) — №1155 lands the behavioral proof; this record defines the contract the proof demonstrates.
- The C2PA/media offline surface — the media contour is untouched (the W-D boundary stands).

## 4. Consequences

- The OFFLINE_SUITE fact gains a BEHAVIORAL leg: the registered suite runs green inside a network-less namespace with the declaration set (№1155) — the metric stops being declaration-only.
- The local pairs join the closed roster as first-class contract members (№1153): `llamacpp`, `candle`, `replay` — each with an honest capabilities view (`deterministic_answer` claimed ONLY for replay; candle greedy-pinned).
- The cache becomes content-addressed (№1154): the cached response binds to the model/params/policy identity — the offline replay does not serve a foreign model's answer.
- The ADR/Spec/conformance/doc layers stay versioned (the spec v0.1 Honest-limits wording names the growth path — the versioned bump, never silently).

## 5. Honest limits

- The replay pair's byte-exactness holds over the RECORDED session — a session miss refuses loudly (fail-closed), it never falls through to a network lane.
- The engine pairs require the ENGINE on the machine: llama.cpp absent → the loud connect-failure refusal (the Colibri precedent, №1132); the candle lane without the feature or the GGUF path → the loud refusal naming the rebuild/env requirement.
- The behavioral proof (№1155) covers the registered suite — the whole leak corpus + the provider/conformance batteries; a check outside the registered roster is not claimed.
- This record introduces no cryptography, no new refusal words, no grammar changes.

## 6. References

- The plan: METALOGOS-2027-MASTER-PLAN §V.7 (W-E = 8E-1 · C5, 5 нарядов, релиз 0.41 — поезд R38, OFFLINE_SUITE ≥ 8000 bp).
- The letter drift (honest, the W-D precedent): the plan's registry slot letters drift against the December letters (W-A=C4 → W-B=C2 → W-C=C1 → W-D=C3 → W-E=C5) — recorded, not silently reassigned.
- ADR-0208 §2.5 (the OFFLINE_SUITE definition), №881 (the machine), №879 (the contract), №1132 (the Colibri engine-lane precedent), №1134 (the strict-env posture), №385 (the frozen vocabulary).
