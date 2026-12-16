// ── №1122 (issue #2334, wave RSI-1 "Substrate", ADR-0240 §2) ──────────
//
//! `pattern_source(name: String) -> String` — the READ-ONLY reification
//! of a declared learnable pattern's source text. The capture is made
//! ONCE at parse time (`LearnablePatternDecl.source` — the parser is the
//! single fill point) and carried verbatim into both lanes' compiled
//! records (`CompiledLearnable.source` / `CompiledLearnableInfo.source`),
//! so the TW answer and the VM answer are byte-identical BY
//! CONSTRUCTION and repeated calls are deterministic.
//!
//! Dispatch posture (the №748 fail-closed stub shape, the sim_env_run /
//! attest_verify precedent): the TW and the VM intercept BEFORE this
//! module's registry stub — but ONLY when the `rsi-intercepts` compile
//! feature is on (the RSI dispatch rides the feature, the owner's
//! directive 2026-12-15; the default build carries NO rsi intercepts and
//! falls through to the stub's loud refusal). The returned string rides
//! the pattern's OWN label (the join of its parameter annotations,
//! ADR-0154) — the taint of the source is not lost by the reification.
//!
//! Read-only: nothing here writes into the pattern table, activates or
//! replaces anything (that is №1123/№1125's volume).

/// The registry name of the reification builtin (the exact row in
/// `src/builtins/registry.rs`, the intercept rows in
/// `src/intercept_registry.rs` — `RSI_ROWS`, feature-gated).
pub const NAME_PATTERN_SOURCE: &str = "pattern_source";

/// The unknown-name refusal — ONE shared builder, called by BOTH lanes,
/// so the refusal text is byte-identical (the crosscheck contract).
pub fn not_found(name: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_PATTERN_NOT_FOUND,
        format!(
            "pattern_source: no learnable pattern named '{}' is declared",
            name
        ),
    )
}

/// The shared argument contract: exactly one String argument (the
/// pattern name). ONE validator, both lanes — the arity/type refusals
/// are byte-identical too.
pub fn take_name(args: &[crate::interpreter::values::Value]) -> Result<String, String> {
    if args.len() != 1 {
        return Err(format!(
            "pattern_source: expects 1 argument (the learnable pattern name), got {}",
            args.len()
        ));
    }
    match &args[0] {
        crate::interpreter::values::Value::String(s) => Ok(s.clone()),
        other => Err(format!(
            "pattern_source: the pattern name must be String, got {}",
            other.type_name()
        )),
    }
}

/// The ONE reification return path: a stored capture never leaves as an
/// empty string (a pre-№1122 compiled artifact refuses loudly — the
/// fail-closed posture, never a silent fallback).
pub fn reify(source: String) -> Result<crate::interpreter::values::Value, String> {
    if source.is_empty() {
        return Err(
            "pattern_source: the compiled record carries no source capture (a pre-№1122 \
             artifact) — recompile the program to restore the reification"
                .to_string(),
        );
    }
    Ok(crate::interpreter::values::Value::String(source))
}

/// The TW dispatch: read-only lookup over the interpreter's own
/// learnable-pattern table (the state-dependent shape — the registry
/// handler cannot see it, the intercept лекало `spec_of_dispatch`).
/// The name is unknown → the loud `[PATTERN_NOT_FOUND]` refusal.
pub fn pattern_source_dispatch(
    learnables: &std::collections::HashMap<String, crate::interpreter::types::CompiledLearnable>,
    args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    let name = take_name(args)?;
    match learnables.get(&name) {
        Some(lp) => reify(lp.source.clone()),
        None => Err(not_found(&name)),
    }
}

/// `pattern_source(name)` — the read-only reification of a declared
/// learnable pattern's source text (№1122, issue #2334, wave RSI-1
/// "Substrate"; ADR-0240 §2). Exactly-1 arity, `String -> String`. The
/// parse-time capture (`LearnablePatternDecl.source`) rides out
/// verbatim, byte-identical on the TW and the VM lanes, the string
/// riding the pattern's own label (ADR-0154). Read-only: nothing
/// writes into the pattern table.
///
/// The fail-closed shadow (the №748 posture): WITH the `rsi-intercepts`
/// feature the TW and the VM intercept BEFORE this row (the registry
/// arm never fires); the DEFAULT build carries no RSI dispatch and
/// refuses loudly here instead of silently failing.
pub(crate) fn builtin_pattern_source_stub(
    _args: &[crate::interpreter::values::Value],
) -> Result<crate::interpreter::values::Value, String> {
    Err(
        "pattern_source: the RSI dispatch is compiled out (the `rsi-intercepts` feature \
         is off — ADR-0240 §2); this is the fail-closed shadow, the №748 posture"
            .to_string(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stub is the fail-closed shadow: it ALWAYS refuses, loudly.
    #[test]
    fn the_stub_always_refuses_loudly() {
        let err = builtin_pattern_source_stub(&[]).expect_err("the shadow refuses");
        assert!(err.contains("pattern_source"), "{err}");
        assert!(err.contains("rsi-intercepts"), "{err}");
    }

    /// The reification return path never emits an empty capture.
    #[test]
    fn reify_refuses_an_empty_capture_loudly() {
        let err = reify(String::new()).expect_err("the empty capture refuses");
        assert!(err.contains("recompile"), "{err}");
        assert!(matches!(
            reify("learnable pattern p() -> String { }".to_string()),
            Ok(crate::interpreter::values::Value::String(_))
        ));
    }

    /// The unknown-name refusal carries the bracketed code and the name.
    #[test]
    fn not_found_carries_the_code_and_the_name() {
        let err = not_found("nope");
        assert!(err.starts_with("[PATTERN_NOT_FOUND] "), "{err}");
        assert!(err.contains("'nope'"), "{err}");
    }
}
