# Provider Contract — the Provider-Agnostic LLM Layer and the Degradation Ladder (niche C5)

**Status: Proposed standard — ниша C5, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
contract of the LLM provider layer — the address a call uses, the
implementations that may answer, the error/timeout semantics, the
cache determinism and the degradation ladder — plus the offline
guarantee. The machine content is live on main: the provider layer
(`src/llm.rs` — `Provider` (the roster), `RealLlm`, `MockLlm`,
`ProviderHealth`, `SmartRouter`), the backend registry
(`src/backends.rs`, 1099 lines — `BACKEND_REGISTRY` with the five
LLM-class entries registered with their license classes — the №1131
colibri rows `glm-5.2`/`glm-5.3-flash` (JustVugg/colibri, ADR-0241)
joined 2026-12-16), the
degradation-ladder pin `tests/naryad_336_backend_ladder.rs`, the
example `examples/w1_degrade.mlog`, and the grammar surface
(`llm{ providers / default_model / failover / circuit_breaker }` +
the №757 `max_tokens`/`temperature`). The ADR record is
[ADR-0208](../adr/0208-provider-agnostic-local-first.md); the
acceptance machine fact is `OFFLINE_SUITE` 10000 bp (12/12 — every
registered LLM-surface check executes without the external network;
№881, the floor 8000 bp in `scripts/ci/gate_039_goals.txt`, only-up).

## The contract — the address, not the vendor

A call addresses the CONTRACT, never a vendor (ADR-0208 §2.1):

- **The capabilities** — what the answering side can do: the
  deterministic answer (the local provider), the per-call model
  override (`model:` — the №819 resolution chain), the deadline
  cancellation.
- **The limits** — the ceilings a call is bound by: the timeout, the
  token ceiling (`max_tokens`, №757), the retry count.
- **The health semantics** — the circuit-breaker posture the grammar's
  `circuit_breaker` field configures; `ProviderHealth` is the one
  health SSOT (the threshold, the availability rule — no second
  health state machine).

A provider (OpenAI-compatible, Anthropic, Ollama, a future one) is a
REPLACEABLE implementation of the contract, never the address. The
roster `enum Provider` is CLOSED — a new provider is an explicit
future transaction. The local provider (`MockLlm` — the deterministic
non-echo backend of №454/№487) is a FULL-RIGHT member of the
implementation roster, not a test stub.

## Local-first — the explicit selection rule (the №898 amendment)

The local provider is a first-class, EXPLICITLY selectable member of
the roster (ADR-0208 §2.2, amended by №898 — the owner decision of
04.11, BREAKING; the original «the absence of configuration is the
normal mode» wording is REVERSED):

- A program with NO `llm { providers: … }` block and no explicit
  external declaration gets a LOUD REFUSAL at the first `call_llm`
  naming every configuration surface (`METALOGOS_LLM_PROVIDER` /
  `METALOGOS_API_KEY` / `METALOGOS_OPENAI_BASE_URL` / the `llm{}`
  block) — never a silent mock stand-in (the №454 lesson at full
  strength).
- The local provider answers when EXPLICITLY chosen:
  `METALOGOS_MOCK_LLM=1` (the loud `[serve] LLM MOCK MODE ACTIVE`
  startup line; the `x-llm-mode: mock` /health header) or the
  in-program local rung (`llm { providers: [{alias: mock, provider:
  local}] }`).
- The local answer is VISIBLE as local: the deterministic marker
  (`mock_response`) rides in the value itself.

## The degradation ladder — the contract behavior

The failover chain is a CONTRACT behavior, not a provider behavior
(ADR-0208 §2.3): the `failover: auto` cycle and the
`circuit_breaker` threshold bind EVERY implementation — the same loop
(the `SmartRouter` is the loop's SSOT), the same health accounting,
the same exhaustion refusal classes. The coverage rule of №880: every
external call has a COVERED local fallback path or an honest refusal
(the fail-closed posture of №874 applied to the LLM layer). The
live ladder pin: `tests/naryad_336_backend_ladder.rs`; the runnable
form: `examples/w1_degrade.mlog`.

### The error/timeout taxonomy

The vocabulary is the frozen №385/ADR-0169 set — no new deny words:

| Situation | Verdict | Anchor |
|---|---|---|
| a provider unreachable / no implementation answers | `LLM_PROVIDER_UNAVAILABLE` | the №385 stamps at the origin |
| a call past its deadline | `LLM_TIMEOUT` | the №385 stamps |
| the whole chain exhausted | the exhaustion classification of the SmartRouter (the №385 stamps at the origin) | `SmartRouter` |
| no configuration, no explicit local choice | the LOUD configuration refusal naming every surface | ADR-0208 §2.2 (the №898 form) |

**The taxonomy rule** («ошибка провайдера ≠ исчерпание квоты» — the
W13 clean-room card №2, the наряд's reference): a PROVIDER error (a
5xx, an unavailable endpoint) is a rung's health event — the ladder
degrades to the next rung; the QUOTA exhaustion (the token/limit
ceiling of the CALL) is a call verdict — the ladder does not retry it
on the same rung's dime. The two ride distinct live classes and are
never conflated.

### The cache determinism

The LLM cache is contract-level: the same request on the same
covered configuration returns the same answer (the deterministic
local rung makes the contract testable offline); the cache contract
pins (`llm_cache_contract` — ADR-0047/ADR-0048, the mock counter and
the per-call model override seams) are consumed by this spec, not
redefined.

## The offline guarantee

`OFFLINE_SUITE` (№881): the share, in basis points, of the REGISTERED
LLM-surface checks that execute WITHOUT the external network — the
local provider, the deterministic mock fault seam, the loopback stub
servers all count as offline; only checks that require reaching a
host outside the process/loopback count as online. The registry is an
explicit file (`scripts/ci/gate_039_goals.txt` — the offline field
per registered check); the counter reads the registry (the roster is
the machine source, the count is checked, not declared). Live:
10000 bp (12/12) — the network is an OPTIMIZATION layered on top by
explicit declaration, never a precondition of the surface working.

## Vocabulary

- **provider contract** — the addressable surface: capabilities +
  limits + health semantics (the type of №879).
- **provider** — a replaceable implementation of the contract (the
  closed roster).
- **the local provider** — the deterministic full-right member
  (`MockLlm`), explicitly selectable.
- **the degradation ladder** — the failover chain (the contract
  behavior every implementation is bound by).
- **the covered local fallback** — the rung that answers when the
  external rungs refuse/fail (the №880 coverage rule).
- **the offline suite** — the registered LLM checks executing without
  the external network (the machine fact, bp).

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the error/timeout/limit vocabulary | the soft contract of LLM provider APIs (the error/timeout/quota-limiter practice) | the engineering dictionary — the distinct refusal classes implement it |
| the offline-first posture | the OFFLINE_SUITE machine fact (the local-first practice) | the measurable guarantee: the registered checks, the bp counter, the floor |
| the provider-error vs quota-exhaustion split | the W13 clean-room card №2 (the наряд's reference) | the taxonomy rule: a health event ≠ a call verdict |
| the circuit-breaker/failover semantics | the circuit-breaker practice (the threshold/availability dictionary) | the grammar's `circuit_breaker`/`failover` fields configured over the contract semantics |

## Honest limits

- **No vendor names in the contract.** Specific providers and their
  tariffs are OUTSIDE this spec — the roster is config-in-code
  (the №975 posture: a declaration with named bases); the registry
  entries state their license classes, nothing more.
- **The adapter crates (N3) — ABSENT — вне спеки v0.1.** The
  contract is in-repo; the standalone Rust adapter crates for
  arbitrary projects are a separate naryad after N1+N2.
- **No new network surface.** The egress-gate contour of №874/
  ADR-0207 is consumed, not duplicated; a provider declaration never
  grants a network right by itself (the capability contour ADR-0203
  stays the rights SSOT).
- **The denial vocabulary stays frozen** (№385) — the exhaustion and
  unavailable refusals ride the existing classes.
- **The media/perception backends** are their own domains (their own
  backends, their own lines) — not in this contract.
