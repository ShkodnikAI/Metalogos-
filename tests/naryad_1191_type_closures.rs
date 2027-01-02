// ── №1191 (волна W-AL, 02.01.2027): the package of verified strings —
// the coarse-signature tranche + the residual refusal inventory ─────────
//
// The naryad (gh#2540, the dispatch gh#2543): the №631/№650 mirror rule
// («the signature mirrors the real handler form», never loosening — the
// №560 machine clause) applied to the 34 bare List/Struct rows of the
// №623 denominator and the residual 0.32 inventory. THIS file pins:
//
//   1. the 18 parameterized spellings — each one READ off the live
//      handler (the anchor file:line facts ride the registry comments),
//      never invented: the fixed element shapes (zip Pair / condense
//      String / chunk+pdf_extract_regions the two-level List), the
//      fixed-field Struct metas (the office/approval/memory/eval/web
//      families — the set_header N7 form for the HttpResponse rows);
//   2. the TWO №740 union upsizes (lomb_scargle / spectral_peak — the
//      №744 graph_path form: the heterogeneous Degraded|outcome arms
//      named EXACTLY, the false-warn guard by construction);
//   3. the residual 32 of the FIXED 67 list (the f92c61c anchor) stays
//      honest-Unknown — the lanes of ADR-0193 §6.1 hold after the fresh
//      re-verification walk (the №748 lesson applied to the whole wall:
//      media_source_capture/vision_load dispatches re-walked live, the
//      Ok arms ARE the opaque Value::Media/Value::Vision handles — the
//      bare-opaque spelling would be typed-coarse WITHOUT closing the
//      row, the №748 reflex_load form).
//
// The floors moved in the SAME PR (the №757/№613 procedure): the
// sensitive-surface 7701 → 7758 bp (the metric_list closure — the
// SENSITIVE-SOURCE one), the parameterized 7692 → 9119, the field-meta
// 9687 → 9684 (the №1034 floors-follow-the-fact form), the precise
// 4599 → 7094; the goal032 counter UNCHANGED 35/67 (the honest delta 0
// — the lanes hold). The red-team mutations (№961): M1 — the
// metric_list spelling reverted → the machine fell 7758 → 7701 bp (the
// delta recorded, restore byte-identical); M2 — the grade_exact meta
// removed → --enforce-fieldmeta RED naming grade_exact (recorded,
// restore byte-identical).
#![allow(clippy::disallowed_methods)]

use metalogos::builtins::{sig_types::Type, BUILTIN_REGISTRY};

fn spec_of(name: &str) -> &'static metalogos::builtins::BuiltinSpec {
    BUILTIN_REGISTRY
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("the registry row {name} must exist"))
}

// ── 1. the parameterized spellings — the mirror facts ─────────────────

#[test]
fn n1191_the_fixed_element_shapes_carry_the_live_forms() {
    // zip — collections.rs:111-131: Value::Struct "Pair" {a, b}, the
    // caller-list echoes → untrusted (the №706 replay_snapshot form).
    let z = spec_of("zip");
    assert_eq!(
        z.return_type,
        Type::List,
        "zip erases to List (the parameterized head)"
    );
    assert!(z.parameterized);
    assert_eq!(z.field_meta, "");
    assert_eq!(
        Type::from_path("List<Struct<Pair>{a:untrusted,b:untrusted}>"),
        Type::List
    );
    // condense — collections.rs:308-351: the handler REFUSES non-String
    // elements and pushes only Value::String (the "×N" counters included).
    assert_eq!(spec_of("condense").return_type, Type::List);
    assert!(spec_of("condense").parameterized);
    assert_eq!(
        Type::from_path("List<String>"),
        Type::List,
        "the condense spelling parses parameterized"
    );
    // chunk — collections.rs:390-404: every chunk IS a List; the inner
    // leaf is the caller's data (the push/slice ground).
    assert_eq!(spec_of("chunk").return_type, Type::List);
    assert!(spec_of("chunk").parameterized);
    // pdf_extract_regions — pdf.rs:455-496: the FIXED 12-slot alternating
    // key/value List per region; the slot types have no tuple spelling.
    assert_eq!(spec_of("pdf_extract_regions").return_type, Type::List);
    assert!(spec_of("pdf_extract_regions").parameterized);
    // regex_captures — regex.rs:107-125: both Ok arms push Value::String.
    assert_eq!(spec_of("regex_captures").return_type, Type::List);
    assert!(spec_of("regex_captures").parameterized);
    // metric_list — telemetry.rs:275-290: the BTreeMap keys →
    // Value::String (the SENSITIVE-SOURCE closure of this package).
    assert_eq!(spec_of("metric_list").return_type, Type::List);
    assert!(spec_of("metric_list").parameterized);
    // extract_entities — office/text.rs:108-183: Entity{kind, name} on
    // all four scanner paths; kind the fixed literal, name the scanned
    // fragment (the taint-conduct form).
    let e = spec_of("extract_entities");
    assert_eq!(e.return_type, Type::List);
    assert!(e.parameterized);
    assert_eq!(e.field_meta, "");
}

#[test]
fn n1191_the_fixed_field_structs_carry_the_honest_metas() {
    // The office/approval family — the SINGLE make_date_struct arms.
    let cases: &[(&str, &str)] = &[
        (
            "ask_approval",
            "id:internal,title:private,description:private,approved:internal,status:internal",
        ),
        ("goal_complete", "status:internal,objective:private"),
        (
            "goals_reflect",
            "goal_count:internal,active:internal,status:internal",
        ),
        (
            "human_create",
            "name:private,traits:private,created_at:internal,memory_count:internal",
        ),
        ("human_delete", "deleted_memories:internal,status:internal"),
        (
            "learn_preference",
            "class:private,key:private,value:private,evidence:internal,state:internal",
        ),
        (
            "diagram_style",
            "paper:untrusted,ink:untrusted,accent:untrusted,muted:untrusted,rule:untrusted",
        ),
        (
            "grade_exact",
            "pass:internal,score:internal,reason:internal",
        ),
    ];
    for (name, meta) in cases {
        let s = spec_of(name);
        assert_eq!(
            s.return_type,
            Type::Struct,
            "{name} erases to Struct (the fixed-field mirror)"
        );
        assert!(s.parameterized, "{name} carries the parameterized spelling");
        assert_eq!(
            s.field_meta, *meta,
            "{name} field-meta — the handler-read labels (the №689 authored-private form / the computed-internal form)"
        );
    }
    // The web family — the set_header N7 form (gh#1217): the SAME
    // Value::HttpResponse components, all program-computed at
    // construction (internal) — the egress clearance is the respond/
    // audit lane's duty.
    for name in ["respond_html_doc", "respond_html_status"] {
        let s = spec_of(name);
        assert_eq!(s.return_type, Type::Struct);
        assert!(s.parameterized);
        assert_eq!(
            s.field_meta,
            "status:internal,body:internal,content_type:internal,headers:internal"
        );
    }
    assert_eq!(
        spec_of("set_header").field_meta,
        "status:internal,body:internal,content_type:internal,headers:internal",
        "the N7 precedent the web family mirrors"
    );
    // memory_forget carries the SAME fixed 3-field meta on the SOURCE
    // side (the Python machine counts it — 92/95) but rides the
    // non-default vec gate: the COMPILED default-build registry has no
    // such row — the by-design source/compiled gap the floors document.
    assert!(
        BUILTIN_REGISTRY.iter().all(|s| s.name != "memory_forget"),
        "memory_forget must stay vec-gated (the compiled gap the PARAM/FIELDMETA notes record)"
    );
}

#[test]
fn n1191_grade_exact_carries_no_private_mark_the_grader_contract_holds() {
    // The №1069 grader contract pins the verdict as public-printable;
    // registry_private_flow_label (semantic.rs:1652) seeds conf=private
    // on ANY private meta entry (the №689 whole-value posture). A
    // private mark here would red-line every positive grader case and
    // the golden demo (the M-red the first CI round caught honestly) —
    // the labels stay the №697 policy_check internal form.
    assert!(!spec_of("grade_exact").field_meta.contains("private"));
}

// ── 2. the №740 union upsizes — the №744 graph_path form ──────────────

#[test]
fn n1191_the_spectral_unions_name_every_reachable_arm() {
    for name in ["lomb_scargle", "spectral_peak"] {
        let s = spec_of(name);
        assert_eq!(
            s.return_type,
            Type::Union,
            "{name} — the union erasure (the №740 lane α)"
        );
        assert!(
            !s.parameterized,
            "the unions are their OWN category — never parameterized"
        );
        assert_eq!(
            s.field_meta,
            "",
            "the fill-site side-table stays EMPTY — the meta-less union is the honest spellable form (the №627 brace-meta on a top-level union leaves a parseable tail-arm meta on a non-Struct row; the armor refuses it — the per-arm field facts live in the registry comments)"
        );
    }
    // The canonical grammar: both spellings parse as well-formed unions
    // (ascending byte order — Degraded before Spectrum/SpectralPeak).
    assert_eq!(
        Type::from_path("Struct<Degraded>|Struct<Spectrum>"),
        Type::Union
    );
    assert_eq!(
        Type::from_path("Struct<Degraded>|Struct<SpectralPeak>"),
        Type::Union
    );
    // The false-warn armor: an unsorted union of the SAME arms fails
    // closed (the №740 canonical-form rule).
    assert_eq!(
        Type::from_path("Struct<Spectrum>|Struct<Degraded>"),
        Type::Unknown
    );
}

// ── 3. the residual inventory stays honest-Unknown (the lanes hold) ───

#[test]
fn n1191_the_residual_32_stays_unknown_after_the_fresh_walk() {
    // The №1194 (волна W-AM, 02.01.2027) revision: the §8.3 dictionary
    // tranche typed SIX rows typed-coarse (secret, generate_key,
    // series_make, media_source_capture, reflex_load, memory_read — the
    // typed pins live in tests/naryad_1194_type_closures.rs); they remain
    // OPEN in goal032 (typed-coarse ≠ covered — §8.2/§8.3 ADR-0193), so
    // the FIXED-list counter stands at 35/67. The honest-Unknown residual
    // ground is now 26: the dictionary lane (12) — the opaque handles
    // without their spellings: memory_open, series_pull, forecast_next,
    // device_open, duplex_open, pose_make, trajectory_make, goal_make,
    // subgraph_extract, vision_load (the fresh walk: Value::Vision —
    // vision.rs:637), request_body, call_llm_schema, config_load. The
    // behavior lane (14): backend_select, session_poll_wake,
    // session_take_interrupt (the №543 walls — NOT touched by the
    // dispatch), find, inspect, resolve_skill_index, stdin, recipe_list,
    // recipe_search, reflex_bpe_load, reflex_generate,
    // video_fetch_weights, voice_load.
    const RESIDUAL: &[&str] = &[
        "backend_select",
        "call_llm_schema",
        "config_load",
        "device_open",
        "duplex_open",
        "find",
        "forecast_next",
        "goal_make",
        "inspect",
        "memory_open",
        "pose_make",
        "recipe_list",
        "recipe_search",
        "reflex_bpe_load",
        "reflex_generate",
        "request_body",
        "resolve_skill_index",
        "series_pull",
        "session_poll_wake",
        "session_take_interrupt",
        "stdin",
        "subgraph_extract",
        "trajectory_make",
        "video_fetch_weights",
        "vision_load",
        "voice_load",
    ];
    assert_eq!(
        RESIDUAL.len(),
        26,
        "67 − 35 = 32 open of the FIXED list; №1194 (W-AM) typed six of \
         them typed-coarse (still open — the honest §8.2/§8.3 fact), the \
         Unknown ground is 26"
    );
    // The NON-default-gated rows are ABSENT from the compiled default
    // registry (reflex_generate rides candle, video_fetch_weights rides
    // video, voice_load rides voice) — their Unknown ground lives on the
    // SOURCE side the Python machines count; the compiled pin covers the
    // remaining 29.
    const GATED: &[(&str, &str)] = &[
        ("reflex_generate", "candle"),
        ("video_fetch_weights", "video"),
        ("voice_load", "voice"),
    ];
    for (name, gate) in GATED {
        assert!(
            BUILTIN_REGISTRY.iter().all(|s| s.name != *name),
            "{name} must stay {gate}-gated (absent from the default build)"
        );
    }
    for name in RESIDUAL {
        if GATED.iter().any(|(g, _)| *g == *name) {
            continue;
        }
        assert_eq!(
            spec_of(name).return_type,
            Type::Unknown,
            "{name} stays honest-Unknown — the ADR-0193 §6.1 lane holds; a \
             spelling here would be the fiction the №650/№669/№748 armor \
             refuses"
        );
    }
}

// ── 4. the runtime probes — the spellings agree with the LIVE arms ────

fn run_tw(source: &str) -> Result<Option<String>, String> {
    let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    metalogos::run_program_with_dir(source.trim(), root)
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source.trim()).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(std::path::PathBuf::from(env!(
        "CARGO_MANIFEST_DIR"
    )));
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

fn assert_both(src: &str, expected: &str) {
    let tw = run_tw(src)
        .unwrap_or_else(|e| panic!("TW run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(tw.trim_end(), expected, "TW output mismatch\n{src}");
    let vm = run_vm(src)
        .unwrap_or_else(|e| panic!("VM run failed: {e}\n{src}"))
        .unwrap_or_default();
    assert_eq!(vm.trim_end(), expected, "VM output mismatch\n{src}");
}

#[test]
fn n1191_zip_element_is_the_pair_struct_on_both_backends() {
    // The element IS the fixed Pair struct (the List<Struct<Pair{a,b}>>
    // spelling's live ground).
    let src = r#"
pattern Probe(_x: String) -> String {
  let z = zip(make_list(1, 2), make_list("a", "b"))
  let outer = type_of(z)
  let first = get(z, 0)
  return outer + "|" + type_of(first)
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "List|Struct");
}

#[test]
fn n1191_chunk_elements_are_lists_on_both_backends() {
    // The two-level shape: the outer List, every element a List.
    let src = r#"
pattern Probe(_x: String) -> String {
  let c = chunk(make_list(1, 2, 3, 4, 5), 2)
  return type_of(c) + "|" + type_of(get(c, 0))
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "List|List");
}

#[test]
fn n1191_condense_elements_are_strings_on_both_backends() {
    // The handler refuses non-String elements — the output elements are
    // Strings (the run-length counters included).
    let src = r#"
pattern Probe(_x: String) -> String {
  let c = condense(make_list("a", "a", "b"))
  let first = get(c, 0)
  return type_of(c) + "|" + type_of(first) + "|" + first
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "List|String|a");
}

#[test]
fn n1191_regex_captures_elements_are_strings_on_both_backends() {
    let src = r#"
pattern Probe(_x: String) -> String {
  let caps = regex_captures("(a)(b)", "ab")
  return type_of(caps) + "|" + type_of(get(caps, 0))
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "List|String");
}

#[test]
fn n1191_grade_exact_is_the_fixed_gradeverdict_struct_on_both_backends() {
    // The verdict shape: pass/score/reason — the numeric-equivalence
    // PASS arm ("12" == "12.0") pins the same fixed struct.
    let src = r#"
pattern Probe(_x: String) -> String {
  let v = grade_exact("12", "12.0")
  let pass = v.pass
  return type_of(v) + "|" + type_of(pass)
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "Struct|Bool");
}

#[test]
fn n1191_metric_list_the_reserved_word_boundary_stays_loud() {
    // The №1059/ADR-0233 boundary (pinned here on the closure row): the
    // metric read carries the reserved user word `internal` — it does
    // NOT reach a public sink (print/flow-output) without the program's
    // explicit release row `policy { sink print requires internal }`.
    // BOTH backends must refuse LOUDLY (the sink-clearance contract —
    // the same refusal shape the classification's own rows carry).
    let src = r#"
pattern Probe(_x: String) -> String {
  let names = metric_list()
  print(names)
  return "unreachable"
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    for (lane, out) in [("TW", run_tw(src)), ("VM", run_vm(src))] {
        let err = out
            .err()
            .unwrap_or_else(|| panic!("{lane}: the metric read must not reach print"));
        assert!(
            err.contains("internal") || err.contains("CLEARANCE") || err.contains("EGRESS"),
            "{lane}: the refusal must name the reserved-word boundary: {err}"
        );
    }
}

#[test]
fn n1191_extract_entities_elements_are_entity_structs_on_both_backends() {
    let src = r#"
pattern Probe(_x: String) -> String {
  let es = extract_entities("write to ops@example.com today")
  let first = get(es, 0)
  return type_of(es) + "|" + type_of(first) + "|" + type_of(first.kind)
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "List|Struct|String");
}

#[test]
fn n1191_lomb_scargle_arms_are_the_named_union_on_both_backends() {
    // The Degraded arm (insufficient points — fewer than 12) and the
    // Spectrum arm (a full grid) — BOTH reachable, both named by the
    // union (the false-warn guard by construction).
    let src = r#"
pattern Probe(_x: String) -> String {
  let few = lomb_scargle(make_list(1, 2), make_list(3, 4))
  let many_t = make_list(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
  let many_v = make_list(1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2)
  let full = lomb_scargle(many_t, many_v)
  return type_of(few) + "|" + type_of(full) + "|" + type_of(full.freqs)
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "Struct|Struct|List");
}

#[test]
fn n1191_spectral_peak_arms_are_the_named_union_on_both_backends() {
    let src = r#"
pattern Probe(_x: String) -> String {
  let few = spectral_peak(lomb_scargle(make_list(1, 2), make_list(3, 4)))
  let many_t = make_list(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12)
  let many_v = make_list(1, 2, 1, 2, 1, 2, 1, 2, 1, 2, 1, 2)
  let peak = spectral_peak(lomb_scargle(many_t, many_v))
  return type_of(few) + "|" + type_of(peak) + "|" + type_of(peak.freq)
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    assert_both(src, "Struct|Struct|Float");
}
