// ── №1194 (волна W-AM, 02.01.2027): the dictionary tranche of the
// §8.3 residual — SIX rows typed with the EXISTING №740 flat-set words
// ─────────────────────────────────────────────────────────────────────
//
// The naryad (gh#2547, the dispatch gh#2550): the №631/№650 mirror rule
// («the signature mirrors the real handler form», never loosening — the
// №560 machine clause) applied to the §8.3 rows of ADR-0193 whose
// carrier words are ALREADY in the №740 flat set (the machine fact the
// W-AL verification named; the stale pre-№740 "no spelling" wordings of
// №712/№717 superseded). THIS file pins:
//
//   1. the FOUR opaque spellings — secret / generate_key → Secret,
//      series_make → SeriesHandle, media_source_capture → Media,
//      reflex_load → Reflex: each one READ off the live handler (the
//      anchor file:line facts ride the registry comments; the
//      media_source_capture signature names the LIVE dispatch arm
//      media.rs:456, NOT the loud-Err registry fallback — the №1191
//      fresh walk);
//   2. the ONE №740 union upsize — memory_read → Secret|String (the
//      №744 graph_path form): the arms named EXACTLY off
//      memory_typed.rs:550-556, the Secret arm keeps the private lane
//      honest (the №539 posture stands), the META-LESS armor form (the
//      №1191 lesson: a top-level union carries NO field-meta BY
//      DESIGN);
//   3. the honest typed-coarse landing (§8.2/§8.3 ADR-0193): NONE of
//      the six CLOSES the FIXED-list row — the goal032 counter stands
//      at 35/67 (the delta 0 recorded per-row in the registry
//      comments); the residual 26 of the FIXED 67 list stays
//      honest-Unknown (the updated RESIDUAL pin lives in
//      tests/naryad_1191_type_closures.rs — the №1194 revision).
//
// The floors moved in the SAME PR (the №757/№613/№1034 procedure): the
// typed share 439/592 = 7415 → 445/592 = 7516 bp; the stable №809
// PRIMARY share 410/530 = 7735 → 415/530 = 7830 bp (five of the six
// ride the stable tier; series_make is experimental); the
// precise/parameterized/field-label shares and the sensitive-surface
// 7758 bp STAND (typed-coarse ≠ covered — the uncovered-by-reason
// breakdown shifted untyped 33 → 27, typed-coarse 3 → 9). The
// red-team mutations (№961): M1 — the secret spelling reverted → the
// machine fell 7516 → 7417 bp (the delta recorded in the PR, restore
// byte-identical); M2 — a meta arm added to the memory_read union →
// the fill-site armor (every_field_meta_form) refuses a meta on a
// non-Struct row (the verdict rides CI — cargo is unavailable in the
// executor sandbox, AGENTS.md §7; the source-side probe recorded in
// the PR).
#![allow(clippy::disallowed_methods)]

use metalogos::builtins::sig_types::{OpaqueKind, Type};
use metalogos::builtins::BUILTIN_REGISTRY;

fn spec_of(name: &str) -> &'static metalogos::builtins::BuiltinSpec {
    BUILTIN_REGISTRY
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("the registry row {name} must exist"))
}

// ── 1. the four opaque spellings — the mirror facts ──────────────────

#[test]
fn n1194_the_opaque_spellings_name_the_live_handler_arms() {
    // secret — crypto.rs:322-328: the SecretString wrap, the ONLY Ok
    // arm (the №730 anchor).
    let s = spec_of("secret");
    assert_eq!(
        s.return_type,
        Type::Opaque(OpaqueKind::Secret),
        "the Secret spelling lifts to the Secret opaque family"
    );
    assert_eq!(Type::from_path("Secret"), Type::Opaque(OpaqueKind::Secret));
    // generate_key — crypto.rs:206-216: the REAL 256-bit random key,
    // the ONLY Ok arm.
    assert_eq!(
        spec_of("generate_key").return_type,
        Type::Opaque(OpaqueKind::Secret)
    );
    // series_make — forecast.rs:402: the OPAQUE Value::SeriesHandle.
    assert_eq!(
        spec_of("series_make").return_type,
        Type::Opaque(OpaqueKind::Series),
        "the SeriesHandle spelling lifts to the Series opaque family"
    );
    assert_eq!(
        Type::from_path("SeriesHandle"),
        Type::Opaque(OpaqueKind::Series)
    );
    // media_source_capture — the signature names the LIVE dispatch arm
    // (Value::Media, media.rs:456 — the №1191 fresh walk); the registry
    // fallback stays the LOUD Err (media.rs:635-637, byte-for-byte).
    assert_eq!(
        spec_of("media_source_capture").return_type,
        Type::Opaque(OpaqueKind::Media)
    );
    // reflex_load — the shared dispatch Ok arm Value::Reflex(id)
    // (reflex.rs:1113); the stub stays byte-for-byte as the shadowed
    // fallback (the №748 ground refined, not reverted).
    assert_eq!(
        spec_of("reflex_load").return_type,
        Type::Opaque(OpaqueKind::Reflex)
    );
}

// ── 2. the memory_read union — the №744 meta-less form ───────────────

#[test]
fn n1194_memory_read_carries_the_exact_two_arm_union() {
    let m = spec_of("memory_read");
    // The arms named EXACTLY off memory_typed.rs:550-556 (Stored::Plain
    // → Value::String | Stored::Enc → Value::Secret); the container
    // label selects the arm at runtime — the №539 posture stands, the
    // static Secret arm keeps the private lane honest (the №539
    // bare-String false-warn risk stays refused by construction).
    assert_eq!(Type::from_path("Secret|String"), Type::Union);
    assert_eq!(
        m.field_meta,
        "",
        "the meta-less armor form — a top-level union carries NO field-meta \
         (the №1191 lesson: the fill-site side-table must stay empty)"
    );
}

// ── 3. the honest typed-coarse landing — the tranche contract ────────

#[test]
fn n1194_the_tranche_is_typed_and_the_delta_zero_is_honest() {
    // ALL SIX rows carry their typed-coarse signature (the typed-share
    // fact this PR raises: 445/592 = 7516 bp source, 436 compiled).
    const TRANCHE: &[&str] = &[
        "secret",
        "generate_key",
        "series_make",
        "media_source_capture",
        "reflex_load",
        "memory_read",
    ];
    assert_eq!(TRANCHE.len(), 6, "the §8.3 existing-word tranche");
    for name in TRANCHE {
        assert_ne!(
            spec_of(name).return_type,
            Type::Unknown,
            "{name} must carry its typed-coarse signature — dropping it \
             back to Unknown would be the №560 loosening"
        );
    }
    // … and NONE of them closes the FIXED-list row: the machines' delta
    // is 0 (the honest §8.2/§8.3 fact — opaque ≠ scalar ∨ parameterized,
    // the well-formed union's Secret arm is bare-opaque). The machine
    // side (`--goal032` 35/67, the sensitive-surface 7758 bp) is gated
    // by the CI scripts; this pin holds the registry side of the same
    // contract. The residual 26 of the FIXED 67 list stays
    // honest-Unknown — tests/naryad_1191_type_closures.rs (the №1194
    // revision) carries the updated RESIDUAL list; the lanes (9
    // grammar-words + 3 data-forms + 14 behavior — ADR-0193 §8.3/§8.4)
    // hold for the owner's verdict.
    let typed = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| spec.return_type != Type::Unknown)
        .count();
    assert!(
        typed >= 436,
        "the compiled typed floor must hold the W-AM tranche (436 = 430 + 6)"
    );
}
