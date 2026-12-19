// ── №1119 (issue #2330, P2, [security][io][feature]; ADR-0240 §3, the
// RSI-1 wave «Субстрат»): the SEALED HOLDOUT — seal as a compile-time
// capability. ─────────────────────────────────────────────────────────
//
//! The seal-set is an IMMUTABLE set of paths installed from the gate
//! declarations (the owner's verbatim directive, recorded in issue
//! #2330; English translation): "Not a runtime registry: the seal-set =
//! an immutable HashSet from the gate declarations, the check ONLY in
//! the shared `sandbox_path_ex` — O(1) per *open*, not per byte; the
//! open is syscall-bound anyway, the lookup drowns in the noise (the
//! E1 micro-measurement proves it). After the load the strings carry
//! the EXISTING user-label `sealed` (№1032) — the policy matrix itself
//! refuses them at the sinks/memory/training. Zero new label axes and
//! zero hot checks."
//!
//! Contract of THIS module:
//! - the facts slot is REPLACEABLE per program (the №1032 posture:
//!   `install_user_policy`) — the installation happens EXPLICITLY
//!   (today: the operator/test harness; the gate-declaration harvest
//!   arrives with the gate-block syntax — №1126, "don't invent the
//!   syntax here", the №1119 boundary);
//! - the set content NEVER mutates after the install (append-only by
//!   replacement of the whole slot) — "не runtime-реестр": no loaded
//!   content is ever tracked here, only the DECLARED paths;
//! - the lookups are O(1) set hits:
//!   * [`seal_hit_canonical`] — for `sandbox_path_ex`, which ALREADY
//!     holds the canonical path (zero extra syscalls),
//!   * [`seal_hit_raw`] — for the label sites (they hold the raw path
//!     string): the declared raw form answers with NO syscall; a miss
//!     canonicalizes ONCE (the same syscall class as the open the
//!     read performs anyway — the E1 measurement rides the naryad
//!     test);
//! - NO other module is called from here (a dependency-free leaf: the
//!   C4 intra-cycle edge ratchet stays frozen — the №961 discipline).
//!
//! The enforcement map (where the hits take effect):
//! - WRITES into a sealed path — a loud `[RSI_HOLDOUT_SEALED]`
//!   refusal inside `sandbox_path_ex` itself (fail-closed: no
//!   legitimate program write into the evaluator's holdout exists);
//! - READS from under the seal LOAD normally, and the loaded string
//!   carries the reserved `sealed` user word (the №1032 fourth
//!   dimension — NO new axis); the policy matrix (the static walk +
//!   `runtime_user_clearance`) refuses the word at the gated
//!   sinks/memory/training with NO release row (the release
//!   vocabulary is the evaluator's, №1126 owns it).
//!
//! The measured boundary (named here, not hidden): the label sites see
//! LITERAL paths statically (both lanes byte-identical); a DYNAMIC
//! path expression is precise on the VM lane (the actual argument
//! value) and walk-blind on the TW lane — the same documented boundary
//! the №455 sensitive-path rule carries (the №982 sidecar wording).
//! The candidate-compile window closes the RSI-relevant surface in
//! №1126 (the `[RSI_HOLDOUT_SEALED]` read refusal of the proposer
//! context is path-exact there).

use std::collections::BTreeSet;
use std::sync::Mutex;

/// The installed facts: the DECLARED path forms as written (the
/// zero-syscall fast path) + their canonicalized absolute forms (the
/// symlink-proof truth). Immutable after the install.
#[derive(Debug, Clone)]
pub struct SealFacts {
    raw: BTreeSet<String>,
    canonical: BTreeSet<String>,
}

impl SealFacts {
    /// The number of sealed paths (the introspection/tests).
    pub fn len(&self) -> usize {
        self.canonical.len()
    }

    /// True when nothing is sealed (the empty capability).
    pub fn is_empty(&self) -> bool {
        self.canonical.is_empty()
    }
}

static SEALED_PATHS: Mutex<Option<SealFacts>> = Mutex::new(None);

/// Install the seal-set from the DECLARED path forms (call at the
/// program setup once the gate declarations exist — №1126; today the
/// operator/test harness installs explicitly). Each path must resolve
/// against the current working directory: a path that cannot be
/// canonicalized refuses the INSTALL loudly (fail-closed — a typo in
/// the evaluator's holdout name must be seen at setup, not at the
/// first leak). Replaces the whole slot (the №1032 replaceable-facts
/// posture — "the facts are per-program, tests swap them freely").
pub fn install_seal_paths(paths: &[String]) -> Result<(), String> {
    let mut raw = BTreeSet::new();
    let mut canonical = BTreeSet::new();
    for p in paths {
        raw.insert(p.clone());
        let abs = std::env::current_dir()
            .map_err(|e| format!("seal-set: cannot resolve cwd: {}", e))?
            .join(p);
        let canon = abs
            .canonicalize()
            .map_err(|e| format!("seal-set: '{}' cannot be canonicalized: {} — seal the paths that exist (the holdout is written before the seal, not after)", p, e))?;
        canonical.insert(canon.to_string_lossy().to_string());
    }
    *SEALED_PATHS.lock().unwrap_or_else(|e| e.into_inner()) = Some(SealFacts { raw, canonical });
    Ok(())
}

/// The installed snapshot (None = never installed — the lookups miss;
/// the absent-state is "no seal in this program", NOT "seal
/// everything" — the seal REFUSES paths, an absent seal must not widen
/// anything).
pub fn seal_facts() -> Option<SealFacts> {
    SEALED_PATHS
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
}

/// The O(1) canonical lookup — the path MUST already be canonical
/// (the `sandbox_path_ex` contract: this function never canonicalizes,
/// zero extra syscalls on the resolution seam).
pub fn seal_hit_canonical(canonical: &std::path::Path) -> bool {
    let binding = SEALED_PATHS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(facts) = binding.as_ref() else {
        return false;
    };
    facts
        .canonical
        .contains(&canonical.to_string_lossy().to_string())
}

/// The ONE shared write-refusal builder — the runtime resolution
/// (`sandbox_path_ex`, №1119), and the №1128 static twin (the corpus
/// pin) build the SAME bytes (byte-identity by construction).
pub fn seal_write_refusal(path: &str) -> String {
    crate::interpreter::values::coded_error(
        crate::interpreter::values::CODE_RSI_HOLDOUT_SEALED,
        format!(
            "write into a SEALED path refuses (№1119): '{}' is the evaluator's holdout — the seal is a compile-time capability, no program write exists (fail-closed)",
            path
        ),
    )
}

/// The label-site lookup on the RAW path form: the declared raw form
/// answers with NO syscall; a miss canonicalizes ONCE (the read is
/// syscall-bound anyway — the E1 micro-measurement, the naryad test).
/// Symlink-proof: the canonical leg resolves aliases exactly the way
/// the sandbox resolution does.
pub fn seal_hit_raw(path: &str) -> bool {
    let binding = SEALED_PATHS.lock().unwrap_or_else(|e| e.into_inner());
    let Some(facts) = binding.as_ref() else {
        return false;
    };
    if facts.raw.contains(path) {
        return true;
    }
    // A `..`/absolute form cannot name an in-sandbox sealed path (the
    // sandbox refuses those forms before any read) — skip the syscall
    // for them; the canonical lookup is only meaningful for the forms
    // the read could legally serve.
    let p = std::path::Path::new(path);
    if p.is_absolute()
        || p.components()
            .any(|c| matches!(c, std::path::Component::ParentDir))
    {
        return false;
    }
    match std::env::current_dir() {
        Ok(base) => {
            let canon = base.join(p);
            // canonicalize on a MISSING path errs — a missing file is
            // not a sealed hit (the read refuses with IO_ERROR on its
            // own; no label can ride a value that never loads).
            match canon.canonicalize() {
                Ok(c) => facts.canonical.contains(&c.to_string_lossy().to_string()),
                Err(_) => false,
            }
        }
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    // The №475 ratchet targets PRODUCTION I/O paths; this unit test
    // exercises the REAL filesystem for its fixtures by design — the
    // scoped allow mirrors the naryad_481/465/507 test posture.
    #![allow(clippy::disallowed_methods)]

    use super::*;

    struct SandboxDir(&'static str);
    impl SandboxDir {
        fn enter(name: &'static str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("mlog_seal_{}_{}", name, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let prev = std::env::current_dir().unwrap();
            std::env::set_current_dir(&dir).unwrap();
            PREV.with(|p| *p.borrow_mut() = Some(prev));
            SandboxDir(name)
        }
    }
    impl Drop for SandboxDir {
        fn drop(&mut self) {
            PREV.with(|p| {
                if let Some(prev) = p.borrow_mut().take() {
                    std::env::set_current_dir(prev).unwrap();
                }
                let dir = std::env::temp_dir().join(format!(
                    "mlog_seal_{}_{}",
                    self.0,
                    std::process::id()
                ));
                let _ = std::fs::remove_dir_all(&dir);
            });
        }
    }
    thread_local! {
        static PREV: std::cell::RefCell<Option<std::path::PathBuf>> =
            const { std::cell::RefCell::new(None) };
    }

    #[test]
    fn seal_slot_install_lookup_shapes() {
        let _sb = SandboxDir::enter("unit");
        std::fs::create_dir_all("eval").unwrap();
        std::fs::write("eval/holdout.tsv", "q\tadmit\n").unwrap();

        // Absent slot: every lookup misses (the "no seal" default).
        assert!(!seal_hit_raw("eval/holdout.tsv"));
        assert!(!seal_hit_canonical(std::path::Path::new(
            "eval/holdout.tsv"
        )));

        // The install canonicalizes: raw + canonical legs both hit.
        install_seal_paths(&["eval/holdout.tsv".to_string()]).unwrap();
        let facts = seal_facts().expect("installed");
        assert_eq!(facts.len(), 1);
        assert!(seal_hit_raw("eval/holdout.tsv"));
        assert!(seal_hit_raw("./eval/holdout.tsv"), "the dot-form resolves");
        assert!(
            !seal_hit_raw("eval/other.tsv"),
            "an unsealed sibling misses"
        );

        // A nonexistent sealed name refuses the INSTALL loudly.
        let err = install_seal_paths(&["eval/no_such_1119.tsv".to_string()])
            .expect_err("fail-closed install");
        assert!(
            err.contains("no_such_1119") && err.contains("canonicalized"),
            "the install names the offending path: {err}"
        );

        // The replacement semantics: an empty install clears the seal.
        install_seal_paths(&[]).unwrap();
        assert!(!seal_hit_raw("eval/holdout.tsv"));
    }
}
