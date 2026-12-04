# ADR-0232: ai_vision_classify — the safety-doubles invariant held by the compiler

**Status:** Accepted (executed within naryad №1038, gh#2143, ZG-7 out-of-queue, P2 — the ZAGRIBALKA ZG-7 wave: the AI-identifier safety invariant (the mandatory doubles at low confidence) lives IN THE LANGUAGE, not in the application code)
**Date:** 2026-12-04
**Naryad:** №1038 (issue #2143)
**Depends on:** №1032 (the media labels and the sink matrix — landed), №1035 (the ws delivery lanes — landed; `ws_send`/`ws_broadcast` are classified sinks), №334 (the vision-understand donor contract: mock-first, deterministic golden path), №838 (the ModelPassport SSOT — reading THROUGH the key), №1039 (the property harness — the matrix held by property)
**Blocks:** the future vision-typing surfaces (the same donor contract hosts the next vision ops)

## 1. Context

The vision pillar (№210/№334/№407) ingests model answers about images, but there is NO classification op: `ai_vision_classify`/`Classification`/`doubles` have zero matches on main 957733c7. The ZG-7 wave demands the SAFETY half of an AI identifier as a COMPILE-TIME invariant: when the classifier is not confident, the egress of the result must carry the alternative candidates («двойники» — the doubles) and the "needs review" status, or the program does not compile. The owner word (04.12, «как предложено»): the threshold is PASSPORT-declared (fail-closed when absent — not a global constant), the doubles are MANDATORY below the threshold, and the sink set is the three heads — the `respond` family, `ws_send`, `ws_broadcast`.

## 2. Decision

### 2.1 The op and the typed result

`ai_vision_classify(image, model?) -> List<Struct<Classification>>` — 1..2 arguments. `image` is a String reference or the `Image` media handle (the №599 multi-form posture of the vision_understand donor; the handle's static label joins the result through the №323 inference). `model` defaults to the canon weights `molmoact2` (the same vision canon — the classify rides the SAME weights store; no new weights entry, the №838 1:1 passport arity holds). Each element is `Struct{type_name: "Classification", species_id: String, confidence: Float, doubles: List<String>}`: rows at confidence < the passport threshold carry a NON-EMPTY `doubles` list (the alternative candidates); rows at or above carry the empty list. Mock-first, deterministic golden path (the donor contract); the real mode refuses loudly naming the weights artifact when the SHA-verified weights are absent (the PARKED-by-hardware posture №294 — the SAME posture as the vision_understand donor: the loud Err IS the exhaustion form of this op; a Degraded arm would be unreachable here and the №717 posture forbids fabricating one).

### 2.2 The passport threshold — SSOT, fail-closed

`ModelPassport` gains `confidence_threshold: Option<f64>`. The classify reads THROUGH the passport key (`passport_for(weights_id)`, the №838 reading-THROUGH posture — one source of truth about the model):

- no passport for the requested weights id → LOUD Err naming the id;
- the passport present but the threshold undeclared → LOUD Err naming the passport identity (`SAFETY_DOUBLES_THRESHOLD_UNDECLARED` posture — the program cannot classify with an uncalibrated model);
- the threshold present → the fill rule of §2.1 applies.

The digest deliberately EXCLUDES the field: `record_digest_of` vouches the ARTIFACT (the weights bytes, the license, the origin), not the safety policy; the threshold is the owner-tunable calibration and must not trip the re-pin cascade. The initial calibration for the canon: `molmoact2 = Some(0.80)` (the conservative round default; the tune is a one-row code change of the static passport table).

### 2.3 The review wrap — the compile-observable carry

`safety_review(payload, doubles, note) -> Struct<Reviewable>{payload, doubles, needs_review: Bool, note}` — a Pure typed constructor. `needs_review` is always `true` at construction: the wrap EXISTS to mark the low-confidence egress, a wrap with a false marker would be the fictitious form (the №717 posture). This gives the invariant a mechanical, checkable shape.

### 2.4 The compile invariant — SAFETY_DOUBLES_REQUIRED

The semantic checker (the new `check_safety_doubles`, wired in the shared pass next to `check_deny_events`) enforces, on BOTH backends at `mlog check` and the run gates:

- Track the values derived from an `ai_vision_classify(...)` call: the direct binding and the conservative rebind chain (`let y = x`, `let y = x[i]`, `let y = x.field` — anything referencing a derived variable stays derived; the №323 label-riding shape).
- At the egress sinks — the `respond` family (`respond`, `respond_html`, `respond_html_status`, `respond_html_doc`, `html_response` — the family-head posture), `ws_send`, `ws_broadcast` — an argument referencing a derived value must BE a `safety_review(...)` call. Any other form refuses LOUDLY with `[SAFETY_DOUBLES_REQUIRED]` naming the sink and the variable.
- The escape hatch is the wrap itself: the wrap carries the doubles and the review status; the runtime data (which rows are actually below threshold) stays honest inside the Classification list. `print` to the operator console is OUT of scope — the console is the review surface itself (the issue scopes the respond/ws egress).

### 2.4b The boundary flow — the fix-point over the flow graph

The RT-1 red-team probe proved the intra-function walk insufficient: the classify result escaping pattern A through its `return` egresses unwrapped in pattern B (`flow Main { ... -> A -> B -> output }`). The fix: a fix-point over the flow declarations — a pattern CONTAINING the classify call marks `produces`; the channel walk extends the derived mark along the pipeline (a producing step sets `carrying`; a pattern step CONSUMES it — the whole signature is marked, conservatively — and a branch-def node FORWARDS it to every branch target); a consuming pattern whose `return` re-emits derived data becomes `produces` on re-scan (the transitive chains close). Phase C walks every pattern pre-seeded with its derived parameters. Pinned by the RT-1 (linear), RT-1b (transitive chain) and RT-1c (branch fan-out) tests.

### 2.5 The matrix held by property

The property `safety_doubles_matrix` (src/property.rs, the №1039 runner form) sweeps (sink × wrap-mode) with the deterministic seed: every sink × unwrapped-egress synthetic refuses with `[SAFETY_DOUBLES_REQUIRED]`; every sink × wrapped synthetic compiles clean. The mutation contract: the mutated fixture (the wrap dropped) confirms ZERO clean compiles, so the positive's assertion turns red — both drift directions are caught. The negative example `examples/leak/n53_vision_no_doubles.mlog` (the wave's suggested n51 was taken by the №1033 red-team pass; the corpus numbering is append-only) and the positive `examples/leak/ok_1038_vision_review_wrap.mlog` pin the compile behavior on the example battery.

## 3. The registry posture

Two rows APPENDED at the end of BUILTIN_REGISTRY (the .mbc append-only contract): `ai_vision_classify` (class `vision`, `List<Struct<Classification>>` — the List-of-Struct rows name the type_name, the field facts live in the handler docs; the №740 query-rows form) and `safety_review` (class `security`, the DIRECT Struct spelling with the field labels — the ledger_verify form). The classification table: `ai_vision_classify` = Source × Internal × Pure (the vision_understand twin: ingests the model answer into the flow; no upload, no egress); `safety_review` = Pure × Internal × Pure (the typed wrap on in-program values).

## 4. The honest boundaries

1. The compile invariant is CONSERVATIVE: it demands the wrap on ALL classify-derived egress, without evaluating the runtime confidence. A program that checks confidence at runtime and egresses only the confident rows unwrapped still needs the wrap — the compiler cannot prove the runtime predicate, and the invariant must be total (the same posture as the №1032 matrix: the declared row judges, not the sampled case).
2. The mock classifier is deterministic canned top-k — it exercises the TYPING and the invariant, not the model quality; the real mode stays parked by hardware (№294).
3. The boundary flow (RT-1, the red-team pass finding, CLOSED): the original §4 draft claimed the cross-pattern escape re-enters the №1032 label machinery — the probe PROVED that claim false (the Internal label rides `respond` legally, the unwrapped egress compiled clean across `pattern A -> pattern B`). The fix-point walk (§2.4b) closes the linear pipeline, the transitive chains and the branch fan-outs (pinned by the RT-1/1b/1c tests); what stays out of scope: the classify result laundered through a PERSISTENT store (memory/db) inside pattern A and re-read in pattern B — that flow re-enters the №1032 taint/label lanes on the read, not on this invariant's walk.
4. The threshold is the passport's calibration fact, not a per-call override: a call cannot lower it (the fail-closed posture — the override would let the caller silence the doubles).
