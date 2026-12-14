# ADR-0241: the local inference lane — Colibri as an external runtime engine

**Status:** Proposed (executed within naryad №1130, волна COL-1 «Локальный учитель», P1 — the status flips to Accepted at the owner's acceptance)
**Date:** 2026-12-15
**Naryad:** №1130 (issue #2344)
**Depends on:** ADR-0163 (the backend registry — the license classes, the claims-with-named-bases discipline), ADR-0208 (provider-agnostic local-first — the LLM layer contract), №975 (the teacher registry, ADR-0200 W3b, decision 3), №334 (the SHA-pin contract — the PendingNo334 discipline), №493 (the golden specs), №879 (the retry ladder), №940 (ADR-0182 §7.5 — the Llm class registrations, the Ollama precedent)
**Extends:** the provider lane — the external-runtime shape of the `llama3` registration («the weights are managed by the Ollama runtime, not vendored in-tree»). Supersedes nothing.
**Owner decisions:** the owner's word of 2026-12-15, VERBATIM: «Берём,заводи наряды и диспатч» — the wave COL-1 «Локальный учитель» (4 naryads №1130–№1133, the dispatch gh#2348) is opened by this word. The technical decision recorded HERE: Colibri joins as an EXTERNAL runtime engine — nothing vendored, no Cargo dependency, no fabricated pins.
**ADR numbering note:** 0240 is booked by the RSI-1 wave «Субстрат» (gh#2326–#2341, the R1 line — «сверка ADR-0240» in №1129); this ADR takes the next free number per the index's duplicate check (empty as of 2026-12-15).

## 1. Context

The owner's check of 2026-12-15 (the «годнота» verdict): JustVugg/colibri — a hierarchical inference engine for frontier MoE models (hot experts on GPU → warm in RAM → cold streamed from NVMe), pure C, ~56.2k stars, serving OpenAI-compatible `127.0.0.1:8000/v1` and Anthropic-compatible `127.0.0.1:8000` endpoints, running GLM-5.2/5.3, GLM-5.3-Flash, Qwen3.x, DeepSeek V4 Flash, Kimi K3 from GGUF weights.

The value seam for Metalogos is ONE: the local teacher/provider lane of the RSI loop. The teacher gate (`distill_teacher_gate_for`, №975) passes today only the in-tree mock for text — a locally served, permissively licensed GLM model is the first REAL candidate, and the governor budgets (№1127) gain a lane whose `llm_calls` cost nothing and whose prompts never leave the machine. The language core (F2, interceptors, ratchets, the RSI substrate) gains NOTHING — this ADR records the boundary, not a core change.

## 2. The decision

Colibri is an EXTERNAL runtime engine, exactly the shape of the `llama3` registration (backends.rs, №940):

- nothing is vendored — no code, no weights, no Cargo dependency; the lane lives and LOUDLY refuses when the engine is absent from the machine (no silent fallback);
- the engine serves the weights; Metalogos registers models in the ADR-0163 tables with `ShaPin::PendingNo334` — API/locally-served weights NEVER get a fabricated hash (the №334 discipline);
- the wave fills the three seams: №1131 (the registry rows), №1132 (the provider dispatch), №1133 (the conformance cases + the teacher-gate green path).

## 3. The license fact-base (the actual declarations, checked 2026-12-15)

| Artifact | Declaration | Source (checked 2026-12-15) | ADR-0163 class |
|---|---|---|---|
| Colibri engine | Apache-2.0 — «Copyright 2026 Vincenzo Fornaro» | `LICENSE` @ JustVugg/colibri (main) | Osi |
| GLM-5.2 weights | MIT — the card states «Pure Open: An MIT open-source license — no regional limits» | HF card `zai-org/GLM-5.2` | Osi |
| GLM-5.3-Flash weights | MIT — the HF metadata field reads `License: mit` | HF card `zai-org/GLM-5.3-Flash` | Osi |
| GLM-5.3 weights | `glm-5.3` — a CUSTOM license, NOT OSI (the >$10B-revenue-provider security-review clause) | HF card `zai-org/GLM-5.3`; the release coverage (thenewstack.io, «dropped the MIT license») | NonOsi (the nemotron-omni MDL-3 precedent) |

The discipline held: the declarations come from the ACTUAL cards and LICENSE text, never from secondary reviews — and the GLM-5.3 row proves the InternVL3 failure mode (№408: the naryad's «MIT» assumption was stale, the card declared otherwise) is REAL inside one model family: GLM-5.2 and GLM-5.3-Flash stay MIT while GLM-5.3 dropped it. The MIT rows carry the teacher basis in the №975 note form (MIT grants using the model's outputs, including as training data — the qwen25-vl-7b precedent); the `glm-5.3` row is NOT a teacher candidate — the №975 gate stays default-deny for it (decision 3: teachers are open models with a permissive license).

## 4. The disambiguation rule (the name is contaminated)

A bare «Colibri» is FORBIDDEN in the docs — the name collides with, at least:

- Extend Themes Colibri WP (the WordPress builder) — **CVE-2026-137986** (XSS);
- c4milo/colibri (a Zig HTTP/1.1–3 library with TLA+/Lean models);
- sebc-dev/colibri-cms and further namesakes.

Every reference carries the full form `JustVugg/colibri` + the repository URL. A security project citing «Colibri» bare points its readers at a CVE-carrying WordPress plugin — the reference discipline is part of the security posture (the SECURITY.md adjacency).

## 5. The declared boundaries (the honest scope)

- No vendoring (code or weights), no Cargo dependency, no new builtin surface in THIS naryad — №1131/№1132 own the registry rows and the provider lane;
- No weights pins for API/locally-served artifacts — `PendingNo334` stands (a №334-grade fetch path does not exist for served weights; a fabricated hash never happens);
- Legal fine-reading stays out of scope (ADR-0163 §2.1: classes only, claims with named bases);
- The cloud lane, the golden specs №493 and the retry ladder №879 change zero bits;
- The ADR stays Proposed — the Accepted flip is the owner's acceptance, the ADR-0235/0236/0237/0238/0239 precedent.

## 6. Consequences

- №1131 fills BACKEND_REGISTRY (glm-5.2, glm-5.3-flash — the Llm class, Osi, `PendingNo334`) and TEACHER_REGISTRY (the two MIT rows with the named basis; `glm-5.3` stays OUT — default-deny);
- №1132 wires the provider dispatch (the Ollama form; the loud refusal without the engine);
- №1133 pins the conformance cases (the LRU cold/warm latency spread documented as performance, NOT correctness; the KV-cache persistence pinned as statefulness) and the teacher-gate green path;
- The RSI loop (the №1127 governor budgets `llm_calls/epochs/wall`) gains a lane whose calls are local and free — the perimetral posture holds.
