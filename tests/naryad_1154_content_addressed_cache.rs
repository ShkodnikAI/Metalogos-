#![allow(clippy::disallowed_methods)]

// ── Naryad №1154 (issue #2446, волна W-E — E3, P2, [core]) ─────────────
//
// The CONTENT-ADDRESSED cache key (ADR-0244 §2.2, spec
// offline-execution.md v0.1 §Honest limits): key = hash(prompt + input +
// model_digest + params + policy_digest). ADR-0047's prompt+input key
// let a MODEL swap serve a foreign answer — the n80 negative: the same
// prompt+input under a different model MUST NOT hit the cached entry.
// The legs:
//   - the pure key: the double-run is stable (the same tuple → the same
//     key — the ADR-0047 property), and EVERY binding axis diverges the
//     key (model / params / policy);
//   - the interpreter wiring: identical calls hit ONCE (C1 stays);
//     a different model on the same prompt+input invokes the LLM AGAIN
//     (no foreign-model hit — the n80 negative, live);
//     a different per-pattern params ceiling invokes AGAIN;
//     a cache hit returns BYTE-identical bytes (the proven replay claim).
//
// The mock counts calls (MockLlm::call_count) — the honest proof that a
// second call REACHED the LLM lane, not the cache.

use metalogos::ast::*;
use metalogos::interpreter::Interpreter;
use metalogos::llm::MockLlm;
use metalogos::llm_local::content_addressed_cache_key;
use serial_test::serial;

fn make_cached_learnable_decl(
    name: &str,
    prompt: &str,
    model: Option<&str>,
    max_tokens: Option<u32>,
) -> Declaration {
    Declaration::LearnablePattern(LearnablePatternDecl {
        span: metalogos::ast::Span::unknown(),
        name: name.to_string(),
        params: vec![Param {
            span: metalogos::ast::Span::unknown(),
            name: "text".to_string(),
            type_name: "String".to_string(),
            label: None,
        }],
        return_type: "String".to_string(),
        prompt: prompt.to_string(),
        context: None,
        context_strategy: ContextStrategy::None,
        max_context_tokens: 2000,
        max_tokens,
        cache: true,
        cache_ttl: 3600,
        cache_semantic: false,
        cache_threshold: 0.92,
        model: model.map(|m| m.to_string()),
        conversation: None,
        distill_to: None,
        distill_after: 0,
        source: String::new(),
        effects: None,
        fallback_if: None,
        distill_min_accuracy: None,
        distill_margin: None,
    })
}

fn call_pattern(interp: &mut Interpreter, name: &str, input: &str) -> Result<String, String> {
    let r = interp.eval_expr(&Expr::FnCall {
        name: name.to_string(),
        args: vec![Expr::StringLit {
            value: input.to_string(),
            span: metalogos::ast::Span::unknown(),
        }],
        span: metalogos::ast::Span::unknown(),
    });
    r.map(|v| format!("{}", v))
}

// ── The pure key: the stable double-run + the divergent axes ────────────

#[test]
#[serial]
fn n1154_the_key_is_stable_across_runs_and_diverges_per_axis() {
    // The stable double-run: the same tuple → the same key (the
    // ADR-0047 property the content address preserves).
    let a = content_addressed_cache_key("p", "i", "m1", "mt=4096;temp=0", "provider=anthropic");
    let b = content_addressed_cache_key("p", "i", "m1", "mt=4096;temp=0", "provider=anthropic");
    assert_eq!(a, b, "the same content address twice");

    // The model axis: a foreign model never shares the address (the n80
    // negative at the key level).
    let c = content_addressed_cache_key("p", "i", "m2", "mt=4096;temp=0", "provider=anthropic");
    assert_ne!(a, c, "the model swap diverges the key");

    // The params axis.
    let d = content_addressed_cache_key("p", "i", "m1", "mt=256;temp=0", "provider=anthropic");
    assert_ne!(a, d, "the params change diverges the key");

    // The policy axis: the provider word and the posture.
    let e = content_addressed_cache_key("p", "i", "m1", "mt=4096;temp=0", "provider=ollama");
    assert_ne!(a, e, "the provider word diverges the key");
    let f = content_addressed_cache_key(
        "p",
        "i",
        "m1",
        "mt=4096;temp=0",
        "sandbox=net-locked:forbidden=[\"network\"];provider=anthropic",
    );
    assert_ne!(a, f, "the sandbox posture diverges the key");

    // The prompt/input axes stay load-bearing (the ADR-0047 base).
    assert_ne!(
        a,
        content_addressed_cache_key("p2", "i", "m1", "mt=4096;temp=0", "provider=anthropic")
    );
    assert_ne!(
        a,
        content_addressed_cache_key("p", "i2", "m1", "mt=4096;temp=0", "provider=anthropic")
    );
}

// ── The interpreter wiring: the n80 negative is LIVE ────────────────────

#[test]
#[serial]
fn n1154_a_foreign_model_never_serves_the_cached_answer() {
    MockLlm::reset_call_count();
    std::env::set_var("METALOGOS_MOCK_LLM", "1");

    let mut interp = Interpreter::new();
    interp.set_base_dir(std::path::PathBuf::from("."));

    // Two cached patterns, the SAME prompt, DIFFERENT models.
    let _ = interp
        .run(vec![
            make_cached_learnable_decl("ModelA", "the shared prompt", Some("model-a"), None),
            make_cached_learnable_decl("ModelB", "the shared prompt", Some("model-b"), None),
        ])
        .unwrap();

    // Pattern A: two identical calls → ONE LLM invocation (the hit).
    let a1 = call_pattern(&mut interp, "ModelA", "hello").expect("A first call");
    assert_eq!(MockLlm::call_count(), 1, "A first call reaches the LLM");
    let a2 = call_pattern(&mut interp, "ModelA", "hello").expect("A second call");
    assert_eq!(a1, a2, "the cache hit returns the same bytes");
    assert_eq!(
        MockLlm::call_count(),
        1,
        "A second call is served from cache"
    );

    // Pattern B, the SAME prompt+input, a DIFFERENT model: the n80
    // negative — the foreign model MUST NOT hit A's entry. The LLM is
    // invoked AGAIN (the call count moves), and the answer is bound to
    // B's own identity.
    let b1 = call_pattern(&mut interp, "ModelB", "hello").expect("B first call");
    assert_eq!(
        MockLlm::call_count(),
        2,
        "n80: the foreign model invoked the LLM again — no cross-model hit"
    );
    assert_eq!(a1, b1, "the mock answers deterministically (the bytes match — the COUNT proves the lane, not the cache)");

    std::env::remove_var("METALOGOS_MOCK_LLM");
}

#[test]
#[serial]
fn n1154_a_params_change_diverges_the_content_address() {
    MockLlm::reset_call_count();
    std::env::set_var("METALOGOS_MOCK_LLM", "1");

    let mut interp = Interpreter::new();
    interp.set_base_dir(std::path::PathBuf::from("."));

    // The same prompt, the same (absent) model binding, DIFFERENT
    // per-pattern generation ceilings.
    let _ = interp
        .run(vec![
            make_cached_learnable_decl("CeilBig", "the params prompt", None, Some(4096)),
            make_cached_learnable_decl("CeilSmall", "the params prompt", None, Some(256)),
        ])
        .unwrap();

    let _ = call_pattern(&mut interp, "CeilBig", "hello").expect("big first call");
    assert_eq!(MockLlm::call_count(), 1);
    let _ = call_pattern(&mut interp, "CeilSmall", "hello").expect("small first call");
    assert_eq!(
        MockLlm::call_count(),
        2,
        "the params change is a different content address — the LLM runs again"
    );

    // The identical call to CeilSmall still hits ITS OWN entry.
    let _ = call_pattern(&mut interp, "CeilSmall", "hello").expect("small second call");
    assert_eq!(MockLlm::call_count(), 2, "the same address hits once");

    std::env::remove_var("METALOGOS_MOCK_LLM");
}

#[test]
#[serial]
fn n1154_the_cache_hit_is_byte_identical() {
    MockLlm::reset_call_count();
    std::env::set_var("METALOGOS_MOCK_LLM", "1");

    let mut interp = Interpreter::new();
    interp.set_base_dir(std::path::PathBuf::from("."));

    let _ = interp
        .run(vec![make_cached_learnable_decl(
            "Echo",
            "echo this",
            None,
            None,
        )])
        .unwrap();

    let r1 = call_pattern(&mut interp, "Echo", "payload").expect("first call");
    let r2 = call_pattern(&mut interp, "Echo", "payload").expect("second call");
    assert_eq!(
        r1.as_bytes(),
        r2.as_bytes(),
        "the proven replay claim: the hit returns the recorded bytes verbatim"
    );
    assert_eq!(MockLlm::call_count(), 1, "one LLM invocation total");

    std::env::remove_var("METALOGOS_MOCK_LLM");
}
