// ── tests/naryad_1116_interceptor_registry.rs ───────────────────────────
// №1116 (issue #2327, the owner's directive 2026-12-15): the unified
// interceptor registry — ONE shared-dispatch table, ONE resolver; both
// lanes resolve their intercepted builtins through it (parity by
// construction — the `reflex_load_dispatch` precedent, №748).
//
// The acceptance pins:
//   * byte-identical behavior — the resolver agrees with the NAMED
//     BASES (the policy SSOTs) for EVERY classified builtin name: the
//     table is a re-index of the policy facts, never a copy that can
//     drift (the parity RED/GREEN: a table row drifting from its named
//     basis turns this totality red on BOTH lanes at once — they share
//     the one resolver);
//   * the RSI rows are ABSENT from the default build (the feature pin;
//     the resolver answers None for every rsi name — «дефолтная сборка
//     байт-идентична текущему поведению»);
//   * the lane wrappers delegate to the registry (the TW/VM matchers'
//     bodies are the table — no per-lane membership left);
//   * the anti-conflict shape: the row groups are per-domain consts
//     (the structural fact the resolver compiles; the demonstration of
//     two independent row-adding PRs without merge conflicts rides the
//     group layout in src/intercept_registry.rs).

#![allow(clippy::disallowed_methods)]

use metalogos::builtins_classification::{classify, BUILTIN_CLASSES};
use metalogos::intercept_registry::{resolve, InterceptKind};
use metalogos::runtime_labels::{is_gated_dispatch, is_redact_call, REDACT_NAME};
use metalogos::semantic::REQUEST_EGRESS_NAMES;

/// The totality parity: for EVERY classified builtin name (the whole
/// BUILTIN_CLASSES table) the resolver's answer equals the answer the
/// pre-№1116 matchers produced from the NAMED BASES. Both lanes call
/// this ONE resolver — a row drifting from its basis is red for both at
/// once (the parity-by-construction machine form).
#[test]
fn the_resolver_matches_the_named_bases_for_every_classified_builtin() {
    let mut checked = 0usize;
    for entry in BUILTIN_CLASSES {
        let name = entry.name;
        // the named bases (the pre-№1116 facts, read verbatim)
        let want_redact = name == REDACT_NAME;
        let want_gated = REQUEST_EGRESS_NAMES.contains(&name)
            || classify(name)
                .map(|c| c.role == metalogos::builtins_classification::Role::Sink)
                .unwrap_or(false);
        // the resolver (the table)
        let got = resolve(name);
        assert_eq!(
            got == Some(InterceptKind::RedactReturnLabel),
            want_redact,
            "{name}: the redact row diverged from the named basis"
        );
        assert_eq!(
            got == Some(InterceptKind::PreEvalGate),
            want_gated,
            "{name}: the pre-eval gate row diverged from the named basis"
        );
        // the row priority cannot flip a verdict: an exact-row name that
        // is ALSO a classification member would be a drift — the bases
        // and the rows must agree here (redact is Lift, reflex_load is
        // Source: neither collides).
        if got.is_some() && want_gated {
            assert_eq!(
                got,
                Some(InterceptKind::PreEvalGate),
                "{name}: an exact row shadows a gated builtin — the row priority drifted"
            );
        }
        checked += 1;
    }
    assert!(
        checked >= 500,
        "the classification table is the sweep's floor (got {})",
        checked
    );
    // the precedent row (the family the registry extends).
    assert_eq!(resolve("reflex_load"), Some(InterceptKind::ReflexLoad));
    assert!(!is_gated_dispatch("reflex_load"));
    assert!(!is_gated_dispatch("redact"));
}

/// The lane wrappers delegate to the registry: the TW/VM matchers' bodies
/// ARE the table — no per-lane membership left (the byte-identical shape:
/// the wrappers answer exactly what the resolver answers).
#[test]
fn the_lane_wrappers_delegate_to_the_registry() {
    // the redact wrapper: the row, verbatim.
    assert!(is_redact_call(REDACT_NAME));
    assert!(!is_redact_call("redact_"));
    assert!(!is_redact_call("redact_pii"));
    // the gate wrapper: the PreEvalGate kind, verbatim.
    assert!(is_gated_dispatch("http_get"), "the №951 B6 family");
    assert!(is_gated_dispatch("print"), "a classified Sink");
    assert!(!is_gated_dispatch("abs"));
    assert!(!is_gated_dispatch("no-such-builtin"));
    // the wrapper and the resolver cannot diverge: the same kinds.
    for name in ["redact", "reflex_load", "http_get", "print", "abs"] {
        let redact_path = is_redact_call(name);
        let resolver_redact = resolve(name) == Some(InterceptKind::RedactReturnLabel);
        assert_eq!(redact_path, resolver_redact, "{name}: the wrapper drifted");
        let gate_path = is_gated_dispatch(name);
        let resolver_gate = resolve(name) == Some(InterceptKind::PreEvalGate);
        assert_eq!(gate_path, resolver_gate, "{name}: the wrapper drifted");
    }
}

/// №1116 acceptance: the RSI rows are ABSENT from the default build (the
/// compile-feature pin). This test compiles ONLY without the feature —
/// the default CI run proves the absence; the feature-on shape lives in
/// the registry's own #[cfg(feature)] test.
#[cfg(not(feature = "rsi-intercepts"))]
#[test]
fn the_default_build_carries_no_rsi_rows() {
    for name in ["pattern_source", "pattern_compile", "pattern_promote"] {
        assert_eq!(
            resolve(name),
            None,
            "{name} must be absent from the default build — «дефолтная сборка байт-идентична текущему поведению» (the owner's directive)"
        );
        assert!(!is_redact_call(name));
        assert!(!is_gated_dispatch(name));
    }
}
