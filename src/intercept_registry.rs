//! №1116 (issue #2327) — the unified interceptor registry.
//!
//! The owner's directive (2026-12-15, verbatim): «Но корень боли глубже:
//! каждый перехватываемый builtin дублирует якоря в двух лейнах. Лекарство
//! — малый наряд после F2: единая shared-dispatch таблица перехватов
//! (расширение уже существующей конвенции `reflex_load_dispatch`,
//! прецедент „one gate fn, three sites“). Перехваты RSI становятся строками
//! таблицы, а не правками vm.rs/execution.rs — merge-конфликты исчезают,
//! parity by construction.»
//!
//! The shape: ONE table of the intercept rows, ONE resolver. Both lanes
//! (the TW walk, the VM dispatcher) resolve their intercepted builtins
//! through THIS module — the decision (which builtin name is intercepted,
//! at which kind) is shared; the HANDLER sites stay per-lane (the two
//! engines dispatch differently by design). Adding an intercept = adding
//! a ROW below (per-domain group consts — two independent PRs appending
//! rows to different groups never conflict), never an edit in vm.rs /
//! execution.rs.
//!
//! Byte-identical posture (the naryad's acceptance): the resolver
//! reproduces the pre-№1116 matchers EXACTLY — the exact-name rows first
//! (`redact` = Role::Lift, `reflex_load` = Role::Source: neither collides
//! with the classification families below, so the row priority changes
//! no verdict), the classification families delegate to their named SSOT
//! (`semantic::REQUEST_EGRESS_NAMES`, `builtins_classification::classify`)
//! — the membership is the policy modules' fact, never a copy.
//!
//! The RSI rows (№1122–№1125: pattern_source / pattern_compile /
//! pattern_promote) ride the `rsi-intercepts` compile feature: the
//! DEFAULT build carries NONE of them — the resolver answers `None` for
//! every rsi name (the pin lives in
//! `tests/naryad_1116_interceptor_registry.rs`). ADR-0240 §R1: this
//! registry is the MANDATORY seam for the RSI-1 intercepts — the rows
//! join here, the handlers join in the RSI-1 naryads.

/// The intercept kinds — the closed v1 vocabulary. A new KIND is an
/// explicit transaction (the ADR-0208 §5 closed-roster posture); a new
/// intercepted NAME is a row.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InterceptKind {
    /// №952: the redact return-label handler — the registry's
    /// `target_conf` floor (`max(joined, Private)` for the conservative
    /// policies); everything else in the `Role::Lift` arm lifts through
    /// `lift_return_label`. The membership: exactly one name (the
    /// `REDACT_POLICIES` registry is the policy SSOT).
    RedactReturnLabel,
    /// №951/№952: the pre-eval sink gate — the labels-only form on the
    /// TW walk (`gate_labels_only`), the admission test of the
    /// dispatcher value gate on the VM (`vm_runtime_sink_gate`). The
    /// membership: the request-egress family (№951 B6) ∪ every
    /// classified Sink (the builtins classification).
    PreEvalGate,
    /// №748 (registry.rs:971): the shared `reflex_load_dispatch` — the
    /// «one gate fn, three sites» precedent row (execution.rs, the
    /// reflex_builtin wrapper, vm.rs). The row documents the family the
    /// registry EXTENDS; the dispatch itself predates №1116.
    ReflexLoad,
    /// №1122 (RSI-1): pattern_source — the reified pattern source.
    #[cfg(feature = "rsi-intercepts")]
    RsiPatternSource,
    /// №1123 (RSI-1): pattern_compile — the quarantine-sandbox compile.
    #[cfg(feature = "rsi-intercepts")]
    RsiPatternCompile,
    /// №1125 (RSI-1): pattern_promote — the atomic Arc generation.
    #[cfg(feature = "rsi-intercepts")]
    RsiPatternPromote,
    /// №1127 (RSI-1): gate_charge — the improvement loop's budget charge
    /// (the governor, the declared caps enforced).
    #[cfg(feature = "rsi-intercepts")]
    RsiGateCharge,
}

// ── the exact-name rows (per-domain groups, append-only) ────────────────
//
// Two independent PRs appending rows to DIFFERENT groups never conflict
// (the anti-conflict demonstration of the acceptance): each group is its
// own const, a row is ONE line, the groups do not interleave.

/// The №952 return-label family. The membership is ONE name — the
/// `REDACT_POLICIES` registry (runtime_labels) is the policy SSOT.
const REDACT_ROWS: &[&str] = &[crate::runtime_labels::REDACT_NAME];

/// The №748 shared-dispatch precedent row (the family the registry
/// extends; the dispatch fn lives in `builtins::reflex::reflex_load_dispatch`
/// and predates №1116).
const REFLEX_LOAD_ROWS: &[&str] = &["reflex_load"];

/// The RSI-1 intercept rows (№1122–№1125, the dispatch wave gh#2333 —
/// the seq F2 → interceptor registry → RSI-1). Feature-gated: the names
/// are ABSENT from the default build (the resolver answers `None` —
/// «дефолтная сборка байт-идентична текущему поведению», the owner's
/// directive).
#[cfg(feature = "rsi-intercepts")]
const RSI_ROWS: &[(InterceptKind, &str)] = &[
    (InterceptKind::RsiPatternSource, "pattern_source"),
    (InterceptKind::RsiPatternCompile, "pattern_compile"),
    (InterceptKind::RsiPatternPromote, "pattern_promote"),
    (InterceptKind::RsiGateCharge, "gate_charge"),
];

/// The RSI row NAMES — NOT feature-gated (the exclusion predicate the
/// classification-family arm reads). The RSI builtins ride their OWN
/// feature-gated dispatch above; a Sink-classified RSI name (№1125's
/// `pattern_promote` — the persistent-state publication) must NOT join
/// the PreEvalGate family in the DEFAULT build: the owner's directive
/// keeps the default build byte-identical to the pre-RSI behavior, and
/// a family gate on a name whose dispatch is compiled out would be a
/// DEFAULT-build intercept (№1116's pin).
const RSI_ROW_NAMES: &[&str] = &[
    "pattern_source",
    "pattern_compile",
    "pattern_promote",
    "gate_charge",
];

/// ONE resolver: the lanes ask the table instead of matching names.
/// Byte-identical with the pre-№1116 matchers (the order argument: the
/// exact-name rows carry names that are NOT members of the classification
/// families — `redact` is `Role::Lift`, `reflex_load` is `Role::Source`,
/// neither rides `REQUEST_EGRESS_NAMES` — so the row priority cannot flip
/// a verdict).
pub fn resolve(name: &str) -> Option<InterceptKind> {
    // (1) the exact-name rows.
    if REDACT_ROWS.contains(&name) {
        return Some(InterceptKind::RedactReturnLabel);
    }
    if REFLEX_LOAD_ROWS.contains(&name) {
        return Some(InterceptKind::ReflexLoad);
    }
    #[cfg(feature = "rsi-intercepts")]
    for (kind, row) in RSI_ROWS {
        if *row == name {
            return Some(*kind);
        }
    }
    // (2) the classification families — the delegations to the named
    // SSOT (№951 B6: the REQUEST side of a bidirectional builtin is
    // gated too; №952: every classified Sink gates at the dispatch).
    if crate::semantic::REQUEST_EGRESS_NAMES.contains(&name) {
        return Some(InterceptKind::PreEvalGate);
    }
    use crate::builtins_classification::{classify, Role};
    if classify(name)
        .map(|c| c.role == Role::Sink && !RSI_ROW_NAMES.contains(&name))
        .unwrap_or(false)
    {
        return Some(InterceptKind::PreEvalGate);
    }
    None
}

/// The intercepted-surface read: `true` when the name carries ANY
/// intercept row (the lanes' «is this builtin intercepted at all?» ask —
/// the single predicate both engines share).
pub fn is_intercepted(name: &str) -> bool {
    resolve(name).is_some()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The byte-identical posture: the resolver agrees with the named
    /// bases on the anchor names (the pre-№1116 matchers' answers).
    #[test]
    fn the_resolver_agrees_with_the_named_bases_on_the_anchors() {
        // redact: the exact row wins; it is NOT a gated dispatch (Lift).
        assert_eq!(resolve("redact"), Some(InterceptKind::RedactReturnLabel));
        assert!(!crate::runtime_labels::is_gated_dispatch("redact"));
        // reflex_load: the precedent row; a Source, not a gate.
        assert_eq!(resolve("reflex_load"), Some(InterceptKind::ReflexLoad));
        assert!(!crate::runtime_labels::is_gated_dispatch("reflex_load"));
        // The request-egress family rides the named SSOT.
        assert_eq!(
            resolve("http_get"),
            Some(InterceptKind::PreEvalGate),
            "the №951 B6 family"
        );
        // A classified Sink rides the classification SSOT.
        assert_eq!(resolve("print"), Some(InterceptKind::PreEvalGate));
        // A plain builtin carries no row.
        assert_eq!(resolve("abs"), None);
        assert!(!is_intercepted("abs"));
        // The unknown name is not intercepted (fail-closed by default).
        assert_eq!(resolve("no-such-builtin"), None);
    }

    /// №1116 acceptance: the RSI rows are ABSENT from the default build —
    /// the resolver answers None for every rsi name (the feature pin;
    /// this test compiles ONLY without the feature).
    #[cfg(not(feature = "rsi-intercepts"))]
    #[test]
    fn the_default_build_carries_no_rsi_rows() {
        for name in ["pattern_source", "pattern_compile", "pattern_promote"] {
            assert_eq!(
                resolve(name),
                None,
                "{name} must be absent from the default build (the owner's directive: «дефолтная сборка байт-идентична текущему поведению»)"
            );
            assert!(!is_intercepted(name));
        }
    }

    /// The feature-on shape: the RSI rows answer their kinds (compiled
    /// only with the feature — the RSI-1 lanes' own CI runs it).
    #[cfg(feature = "rsi-intercepts")]
    #[test]
    fn the_feature_build_resolves_the_rsi_rows() {
        assert_eq!(
            resolve("pattern_source"),
            Some(InterceptKind::RsiPatternSource)
        );
        assert_eq!(
            resolve("pattern_compile"),
            Some(InterceptKind::RsiPatternCompile)
        );
        assert_eq!(
            resolve("pattern_promote"),
            Some(InterceptKind::RsiPatternPromote)
        );
    }
}
