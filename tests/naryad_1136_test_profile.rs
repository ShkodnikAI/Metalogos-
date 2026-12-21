// ── tests/naryad_1136_test_profile.rs ─────────────────────────────
// №1136 (gh#2386, P2, [process]): the tree-level test-profile weight
// policy — `.cargo/config.toml` with `[profile.dev]` (debug = 0,
// strip = "symbols") and `[profile.test]` (debug = "line-tables-only").
//
// THE FACT BASE (the (Б) REPORT.md 19.12 §P1-6 + the executor's
// re-measure, 2026-12-21, main d357526): `cargo test --workspace --no-run`
// builds 452 test binaries, and with the DEFAULT debuginfo (debug = 2)
// each binary embeds the full DWARF of every linked crate — the measured
// per-bin weight spans 13.5 .. 338.9 MB (the 20-suite representative
// sample; 19 bin pairs sum to 5337 MB), the deps+lib residual tree is
// 1802 MB, and the whole workspace build does NOT fit the audit's
// 22 GB sandbox. The same sample with THIS config: 704 MB (-86.8%),
// the rebuild mean 1629 ms -> 987 ms (-39.4%). The per-job env overrides
// in the CI workflows carry a HIGHER precedence than this file, so the
// heavy jobs stay bit-identical.
//
// THE MUTATION CONTRACT: this guard pins the FORM of the policy so a
// silent removal (the key dropped, the profile section deleted, or a
// release override sneaking in — out of the naryad boundary) turns the
// suite red. THE PARSE DISCIPLINE (the mutation lesson): the form pins
// run on the COMMENT-STRIPPED text — the config's own header prose
// carries the same literals, and a pin that matches prose instead of
// the table survives the mutation (verified locally: both traps went
// green before the strip). The owner's decision 20.12.2026: the
// test-file GROUPING proposal is rejected — the per-naryad
// `tests/naryad_*.rs` convention holds; this file cuts the BINARY
// weight, not the test structure.

#![allow(clippy::disallowed_methods)]

use std::fs;
use std::path::PathBuf;

fn config_toml() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(".cargo/config.toml");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("the tree-level .cargo/config.toml must exist: {e}"))
}

// The comment-stripped config text — the table forms only. The header
// prose lines start with '#'; the table lines carry no inline comments.
fn config_tables() -> String {
    config_toml()
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n")
}

// The [profile.dev] table text — from its header to the next section,
// comment lines excluded.
fn dev_table(text: &str) -> &str {
    let start = text
        .find("[profile.dev]")
        .expect("the [profile.dev] section exists");
    let end = text[start..]
        .find("[profile.test]")
        .map(|i| start + i)
        .unwrap_or(text.len());
    &text[start..end]
}

#[test]
fn dev_profile_carries_no_debuginfo_and_strips_symbols() {
    let text = config_tables();
    let dev = dev_table(&text);
    assert!(
        dev.contains("debug = 0"),
        "[profile.dev] must set debug = 0, got: {dev}"
    );
    assert!(
        dev.contains("strip = \"symbols\""),
        "[profile.dev] must strip the symbol table (the №693 dead-weight class), got: {dev}"
    );
}

#[test]
fn test_profile_keeps_line_tables_for_crash_backtraces() {
    let text = config_tables();
    let (_head, rest) = text
        .split_once("[profile.test]")
        .expect("the [profile.test] section exists");
    assert!(
        rest.contains("debug = \"line-tables-only\""),
        "[profile.test] must keep FILE:LINE backtraces (line-tables-only), got: {rest}"
    );
    // The boundary: the naryad does NOT touch the release profile —
    // the release jobs and the release lane stay untouched.
    assert!(
        !rest.contains("[profile.release]"),
        "the release profile must stay out of the tree-level test-profile policy"
    );
}

#[test]
fn the_owner_rejection_note_is_carried_in_the_header() {
    // The process fact: the test-file wave grouping was REJECTED by the
    // owner (20.12.2026) — the config comment carries the decision so a
    // future editor does not re-litigate it as a "cleanup". THIS pin
    // reads the RAW text on purpose: the note IS the prose.
    let text = config_toml();
    assert!(
        text.contains("TREE-LEVEL"),
        "the header must name the config as the tree-level single source"
    );
    assert!(
        text.contains("HIGHER precedence"),
        "the header must record the env-override precedence fact (the CI jobs stay bit-identical)"
    );
}
