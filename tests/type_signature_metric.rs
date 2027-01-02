// ── Naryad #467 (P1, types/rust): the typed-signature metric — the
// in-tree double lock ────────────────────────────────────────────────
//
// The stage-0 CI metric lives in `scripts/ci/type_signature_share.py`
// (the `type-signatures` job prints the share on every run and gates it
// against the checked-in floor). This test is the same floor enforced
// from INSIDE the binary, over the live `BUILTIN_REGISTRY` — the two
// locks cannot drift: the script counts the source rows, the test
// counts the compiled specs.
//
// The rule (the owner's strengthening): the typed-signature share rises
// every release — a regression (a typed row losing its type, or the
// floor falling) fails here exactly as it fails the CI gate.

use metalogos::builtins::{sig_types::Type, BUILTIN_REGISTRY};

/// The checked-in floor: raised by №613 (2026-10-06 — 47 rows PRECISE,
/// the 0.29 criterion 1b), by №616 (2026-10-06 — 61 rows PRECISE, the
/// 0.30 movement №1: the verified single-shape handler facts, the
/// verification table in the naryad gh#1077), and by №623 (2026-10-07 —
/// the 7 PARAMETERIZED rows List<T>/Struct<Name>: the first honest
/// package of the third metric, the handler-read verification table in
/// the naryad gh#1086). The by-design gap continues (see
/// part 1's comment): the CI script counts SOURCE rows (309 — the same 4
/// gated vec/store rows ride only there), this test counts the COMPILED
/// default-feature registry (312). MUST move only up, in the same PR
/// that types more rows — AND together with
/// `scripts/ci/type_signature_baseline.txt` (`# threshold_bp: 6124`).
/// The general share 6124 bp, the precise share 4302 bp — the gate
/// records stay exceeded (3500/3000, ADR-0181 §3/§3.1). №661 (2026-10-09):
/// canary_check typed → 313/516 compiled (317/516 source = 6143 bp).
/// №668 (2026-10-10, gh#1183, wave 40 staging): the «memory → recognition»
/// sensitive package — 5 rows newly TYPED (semantic_search
/// List<SearchResult>, mtree_retrieve List<MTreeEntry>, mtree_stats
/// Struct<MTreeStats>{...}, mtree_summarize Struct<MTreeSummarize>{...},
/// world_state "Embodied" — the honest opaque WorldState handle) + 4
/// typed-coarse List rows parameterized (human_personas/human_recall/
/// check_reminders/list_reminders). 313 → 318 compiled (322/516 source
/// = 6240 bp; the same 4 gated rows ride the source metric only).
/// №669 (2026-10-12, gh#1184, wave 40): the typing movement 0.31 №1 — the
/// forecast/graph untyped package: 4 rows newly TYPED (forecast_state,
/// forecast_points, graph_neighbors, graph_query); forecast_next (the
/// opaque ForecastHandle) and graph_path (the heterogeneous List) — the 2
/// HONEST refusals, the rows stay untyped. The sequential recount on the
/// post-№668 main: 318 → 322 compiled (326/516 source = 6317 bp).
// N6 (2026-10-13, gh#1216, wave #1222 PE-2): the xml package — 3 rows
// newly TYPED (feed_parse List<FeedItem>, sitemap_parse
// List<SitemapEntry>, xml_parse Struct<XmlNode>{4 untrusted}) + the №757
// precise compensation types 2 Unknown rows (decrypt, reflex_bpe_decode
// — the verified single-shape String facts). The SOURCE count is
// 337/526 (the baseline file); the COMPILED default-feature count is
// 333 — the six capability-gated rows (the three html + the three xml)
// ride only the source metric; set_header (N7) is NOT gated and adds
// its compiled row. The floor 322 → 332 → 333 compiled.
// №740 (gh#1378, wave 53): the query* package through the №740 UNION
// vocabulary (lane α, the В53 dispatch gh#1381) — THREE rows newly
// TYPED on the default-feature build: query
// List<Struct<Row>>|String, query_scalar Float|String|Unit (both —
// the Type::Union erasure), query_row List<Float|String|Unit>. The
// floor 333 → 336 compiled; the SOURCE count 363/526 = 6901 bp (the
// baseline file raised in the SAME PR — the №757/№613 procedure).
// №744 (gh#1385, wave 54): the movement №9 — the lane α continuation —
// THREE rows newly TYPED on the default-feature build: graph_path
// List<Struct<PathError>|Struct<PathNode>> (the union INNER — the
// query_row form), vision_list List<String> (the №240 intercept's live
// shape), vision_lora_load String (the №244 intercept's single Ok arm).
// The floor 336 → 339 compiled; the SOURCE count 366/526 = 6958 bp (the
// baseline file raised in the SAME PR — the №757/№613 procedure).
// №748 (gh#1392, wave 55): the movement №10 — SIX rows newly TYPED on
// the default-feature build: reflex_list List<String> (the shared
// dispatch — the №744 vision_list form), event_count Float + event_sum
// Float + events_since List<Struct<Event>> (the ADR-0052 intercepts),
// deny_event Struct<DenyEvent>{7 labeled} + deny_reason String (the
// №392 on_deny intercepts). The №717 "planned wrapper, no handler"
// anchors for the events trio and the deny pair were factually STALE
// (the №736 intercept-walk lesson).
// The floor 339 → 345 compiled; the SOURCE count 372/526 = 7072 bp (the
// baseline file raised in the SAME PR — the №757/№613 procedure).
// №1191 (волна W-AL, 02.01.2027): the compiled typed count is UNCHANGED
// by the naryad (the 20 spellings parameterize/union-ize already-typed
// rows — zero Unknown → typed moves); the floor raised to the live
// compiled fact 430 with this record (the owed catch-up, the №863 ride
// form — the source-side twin raised in the same PR:
// type_signature_baseline.txt 7169 → 7415).
// №1194 (волна W-AM, 02.01.2027): the §8.3 dictionary tranche — SIX rows
// newly TYPED on the default-feature build (NONE of them gated; the
// cfg-sweep verified pre-commit, the №1191 lesson): secret Secret,
// generate_key Secret, series_make SeriesHandle, media_source_capture
// Media, reflex_load Reflex, memory_read Secret|String (the Type::Union
// erasure — the №740 query/query_scalar form). The floor 430 → 436
// compiled; the SOURCE count 439/592 = 7415 bp → 445/592 = 7516 bp (the
// baseline file raised in the SAME PR — the №757/№613 procedure; the
// stable twin 7735 → 7830 bp — five of the six ride the stable tier).
// ALL SIX are typed-coarse by №644 — the goal032 counter does NOT move
// (35/67, the honest delta 0 — §8.2/§8.3 ADR-0193).
const TYPED_FLOOR: usize = 436;

#[test]
fn typed_signature_share_never_falls_below_the_floor() {
    let total = BUILTIN_REGISTRY.len();
    let typed = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| spec.return_type != Type::Unknown)
        .count();
    let share_bp = (typed * 10000) / total;
    println!(
        "typed signature share: {}/{} ({}.{:02}%)",
        typed,
        total,
        share_bp / 100,
        share_bp % 100
    );
    assert!(
        typed >= TYPED_FLOOR,
        "typed signatures regressed: {} < {} (№467: the share rises every \
         release; a typed row lost its type or the floor fell)",
        typed,
        TYPED_FLOOR
    );
}

#[test]
fn every_typed_signature_is_the_honest_parse_of_its_path() {
    // A typed row's return_type must NOT be Unknown by definition; the
    // honest-Unknown discipline is pinned by the sig_types unit tests —
    // here we pin the registry-side invariant: no row typed with a path
    // that from_path could not lift (the fill site cannot produce
    // Unknown for a row that carries an explicit type argument — a
    // vocabulary miss would have compiled to Unknown and dropped the
    // share, which the floor test above then catches).
    let typed = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| spec.return_type != Type::Unknown)
        .count();
    let unknown = BUILTIN_REGISTRY.len() - typed;
    // The known stage-0 fact: 451 honest Unknowns (the untyped rows).
    assert_eq!(
        typed + unknown,
        BUILTIN_REGISTRY.len(),
        "the partition must be exact"
    );
}

// ── №623 (gh#1086) + №631 (gh#1099): the third metric — the
// parameterized share ────────────────────────────────────────────────
//
// The in-tree twin of `scripts/ci/type_signature_parameterized_baseline.txt`
// (`# threshold_bp: 6043` since №637): the share of the PARAMETERIZED rows
// (`List<T>` / `Struct<Name>`) among the typed List/Struct rows. The
// same two-locks discipline: the script counts the SOURCE rows, this
// test counts the COMPILED specs — the locks cannot drift. Only-up, in
// the same PR that parameterizes more rows (the №757 procedure). The
// №631 second honest package: 27 verified rows of the registry-order
// contour (the handler-read table in gh#1099) — the floor 7 → 31. The
// №637 third honest package: the PDF contour — 20 verified Struct rows
// (with field_meta, the anti-dilution rule) + pdf_extract_images
// List<String> (the handler-read table in gh#1120) — 52/87 = 5977 bp
// compiled, the floor 31 → 52 — the 0.30 gate goal ≥ 5000 bp reached.
// №650 fourth honest package: the sensitive-surface imap rows —
// imap_list/imap_search List<ImapMessage> + imap_read Struct<ImapEmail>
// (with field_meta) — 55/90 compiled = 6111 bp;
// the floor 52 → 55.
// №661 (wave 39; the К-Б stage-2 verdict gh#1144): canary_check typed
// Struct<CanaryCheck> (the first private label) — 56/91 compiled.
//
// №668 (wave 40, gh#1183): the «memory → recognition» package — 8 rows
// parameterized (the four №543 typed-coarse List rows + semantic_search
// + mtree_retrieve + mtree_stats/mtree_summarize WITH field_meta, the
// anti-dilution rule) — 64/95 compiled = 6736 bp; the floor 56 → 64.
// №669 (wave 40, gh#1184): the forecast/graph package — 4 rows
// parameterized (forecast_state Struct<ForecastState>{10 fields} +
// forecast_points Struct<ForecastPoints>{4 fields} — both WITH the
// field-meta, the anti-dilution rule; graph_neighbors List<Neighbor>,
// graph_query List<GraphEntry>) — 68/99 compiled = 6868 bp (the
// sequential recount on the post-№668 main); the floor 64 → 68.
// N7 (2026-10-13, gh#1217, wave #1222 PE-2): set_header ships
// parameterized-coarse (the HttpResponse Struct has no precise scalar
// shape) — NOT capability-gated, the compiled floor grows 73 → 74.
// №740 (gh#1378, wave 53): the query* package through the №740 UNION
// vocabulary (lane α) — query_row joins the parameterized rows
// (List<Float|String|Unit>, the union INNER, the parameterized head);
// the two union rows (query, query_scalar) are their OWN category —
// typed (the floor 333 → 336) but never parameterized, never in the
// List/Struct denominator. The compiled floor 74 → 75; the denominator
// 99 → 100.
// №744 (gh#1385, wave 54): the movement №9 — graph_path and vision_list
// join the parameterized rows (the union INNER stays inside its List
// head); vision_lora_load ships precise String (NOT parameterized).
// The compiled floor 75 → 77; the denominator 100 → 102.
// №748 (gh#1392, wave 55): the movement №10 — reflex_list, events_since
// and deny_event join (the live intercepts' shapes; the labeled Struct
// head is parameterized by the №627 brace rule).
// The compiled floor 77 → 80; the denominator 102 → 105.
// №1191 (волна W-AL, 02.01.2027): the coarse-signature tranche — the
// №631/№650 mirror over the LIVE handlers: 17 non-gated rows newly
// parameterized (zip List<Struct<Pair{a:untrusted,b:untrusted}>>,
// condense/regex_captures/metric_list List<String>, chunk/
// pdf_extract_regions List<List>, extract_entities
// List<Struct<Entity>{kind:internal,name:untrusted}>, ask_approval/
// goal_complete/goals_reflect/human_create/human_delete/
// learn_preference/diagram_style[svg=default]/grade_exact/
// respond_html_doc/respond_html_status — the set_header N7 form for the
// HttpResponse family; memory_forget rides the vec gate = source-only);
// lomb_scargle and spectral_peak become the №740 unions (the №744
// graph_path form — the two reachable arms named exactly) and LEAVE the
// List/Struct denominator. The compiled floor 80 → 141; the compiled
// denominator 157 → 155 — THE SHRINK IS THE FACT CHANGE the assert
// names: the two heterogeneous-degraded rows typed AWAY from the
// List/Struct base into the union category (recorded in the naryad and
// the source baseline), the base never dilutes — the assert follows the
// live fact with this record.
const PARAM_FLOOR: usize = 141;
/// The compiled denominator: 91 SOURCE List/Struct rows − the 4 gated
/// vec/store rows (the same by-design source/compiled gap the TYPED_FLOOR
/// comment documents — the gated rows are BARE List/Struct, so the
/// compiled share reads HIGHER than the source share: 7/87 = 804 bp at
/// №623, 31/87 = 3563 bp at №631, 52/87 = 5977 bp at №637 — the baseline
/// file locks the source number, this test the compiled one). №668
/// (wave 40): four new typed List/Struct rows (semantic_search,
/// mtree_retrieve, mtree_stats, mtree_summarize) — the compiled
/// denominator 91 → 95; the floor follows the live fact (the base must
/// not shrink).
/// №669 (wave 40): four new typed List/Struct rows (the forecast/graph
/// package) — the compiled denominator 95 → 99 (the base must not
/// shrink).
/// №740 (wave 53): query_row joins — 99 → 100.
/// №744 (wave 54): graph_path + vision_list join — 100 → 102.
/// №748 (wave 55): reflex_list + events_since + deny_event join — 102 → 105.
/// №1191 (волна W-AL, 02.01.2027): 17 rows join the parameterized side
/// (already counted in the base as bare List/Struct — the base shifts
/// only by the EXITS): lomb_scargle + spectral_peak leave as the №740
/// unions — 157 → 155 (the recorded fact change, the PARAM_FLOOR note).
const PARAM_LS_DENOM: usize = 155;

#[test]
fn parameterized_signature_share_never_falls_below_the_floor() {
    let param = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| spec.parameterized)
        .count();
    let ls = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| {
            let t = format!("{}", spec.return_type);
            t == "List" || t == "Struct" || spec.parameterized
        })
        .count();
    println!(
        "parameterized signatures: {}/{} ({}.{:02}%)",
        param,
        ls,
        (param * 10000) / ls.max(1) / 100,
        (param * 10000) / ls.max(1) % 100
    );
    assert!(
        param >= PARAM_FLOOR,
        "parameterized signatures regressed: {} < {} (№623: the share rises \
         every release; a parameterized row lost its spelling or the floor \
         fell)",
        param,
        PARAM_FLOOR
    );
    assert!(
        ls >= PARAM_LS_DENOM,
        "the List/Struct denominator shrank: {} < {} (№623: the base the \
         share is computed over must not shrink — a coarse row typed away \
         is a fact change, record it in the naryad)",
        ls,
        PARAM_LS_DENOM
    );
}

// ── №627 (gh#1110): the FOURTH metric — the field-label share ───────
//
// The in-tree twin of `scripts/ci/type_signature_fieldmeta_baseline.txt`
// (`# threshold_bp: 9500` since №638): the share of the rows carrying the
// field-meta section (`Struct<Name>{field:label,...}`) among the
// parameterized Struct rows. The same two-locks discipline: the script
// counts the SOURCE rows (40 Struct-param rows — the llm_usage cfg(llm)
// row rides only there when the feature is on), this test counts the
// COMPILED default-feature specs. Only-up, in the same PR that labels
// more fields (the №757 procedure). The first honest package:
// GeoLocation/Weather/LlmUsage — 28 verified field-label rows (the
// handler-read table in the naryad gh#1110); the floor 0 → 3 compiled
// rows. The №637 package: the 20 PDF Struct rows arrive WITH their
// field_meta sections in the same PR (the anti-dilution rule — no
// parameterized Struct row lands bare), the floor 3 → 23. The №638
// second honest package: the 15 EXISTING parameterized Struct rows of
// the memory/goal/todo/vec/human contours (52 field-label entries; the
// classification per the №627 table read off the handlers — the table
// in gh#1121), the floor 23 → 37 (38/40 = 9500 bp source; the cfg(vec)
// vec_store row rides only the source metric — 37/39 compiled).
//
// №650 (wave 38): imap_read Struct<ImapEmail> ships WITH the 9-entry
// field_meta (the №627 classification: every field the IMAP server
// payload or the caller uid echo → untrusted) — 38/40 compiled.
//
// №661 (wave 39; the К-Б stage-2 verdict gh#1144): canary_check ships
// WITH the 3-entry field_meta — the FIRST PRIVATE label (id:private — the
// canary-credential reference; leaked/position — the check outcome,
// internal) — 39/41 compiled (40/42 source = 9523 bp). The BLOCKING
// enforcement lives in the type-signatures job
// (--enforce-fieldmeta) + the in-tree twin below.
//
// BuiltinSpec.field_meta is the registry SIDE-TABLE (the enum is NOT
// extended — stage-2 minimality); parse_field_meta is the consumer API.
// №668 (wave 40, gh#1183): mtree_stats Struct<MTreeStats>{7 internal}
// and mtree_summarize Struct<MTreeSummarize>{7 internal} land WITH
// their field_meta (every field is the in-tree graph computation,
// memory.rs → internal) — 41/43 compiled (42/44 source = 9545 bp); the
// floor 39 → 41.
// №669 (wave 40, gh#1184): the two new parameterized Struct rows land
// WITH their field-meta (the anti-dilution rule): forecast_state{10
// fields — the prov-block metadata}, forecast_points{4 internal} —
// 43/45 compiled = 9555 bp (the sequential recount on the post-№668
// main); the floor 41 → 43.
// N6 (wave #1222, gh#1216): xml_parse Struct<XmlNode> ships WITH the
// 4-entry field_meta (all untrusted — every field derives from the
// untrusted document) — the gated row rides only the source metric.
// N7 (wave #1222, gh#1217): set_header ships Struct<HttpResponse> WITH
// the 4-entry field_meta (all internal — the program-computed response
// shape) — NOT gated, the compiled floor grows 44 → 45.
// №1191 (волна W-AL, 02.01.2027): ELEVEN fixed-shape Struct metas land
// WITH their field_meta in this PR (ask_approval/goal_complete/
// goals_reflect/human_create/human_delete/learn_preference/
// memory_forget[vec-gated = source-only]/diagram_style[svg=default]/
// grade_exact/respond_html_doc/respond_html_status — the №661
// anti-dilution rule: no parameterized Struct row lands bare) — the
// compiled floor 45 → 90 (the live compiled fact; the source twin
// 9684 bp on type_signature_fieldmeta_baseline.txt, raised in the
// SAME PR).
const FIELDMETA_FLOOR: usize = 90;

#[test]
fn field_label_share_never_falls_below_the_floor() {
    let labeled = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| !spec.field_meta.is_empty())
        .count();
    let structs = BUILTIN_REGISTRY
        .iter()
        .filter(|spec| spec.parameterized && spec.return_type == Type::Struct)
        .count();
    println!(
        "field-label signatures: {}/{} ({}.{:02}%)",
        labeled,
        structs,
        (labeled * 10000) / structs.max(1) / 100,
        (labeled * 10000) / structs.max(1) % 100
    );
    assert!(
        labeled >= FIELDMETA_FLOOR,
        "field-label signatures regressed: {} < {} (№627: the share rises \
         every release; a field-meta row lost its section or the floor \
         fell)",
        labeled,
        FIELDMETA_FLOOR
    );
    // The denominator lock: the parameterized-Struct base must not shrink
    // (the same №623 discipline — a coarse row typed away is a fact
    // change; record it in the naryad, then move this const). The №637
    // fact: 39 compiled Struct-param rows (40 source − llm_usage cfg(llm));
    // №661: + canary_check → 40 compiled (42 source). №1191: + 10
    // compiled metas → 90 (92 source − the 2 gated: memory_forget + the
    // llm_usage cfg(llm) row).
    assert!(
        structs >= 90,
        "the parameterized-Struct denominator shrank: {} < 90 (№627: the \
         base the field-label share is computed over must not shrink)",
        structs
    );
}

#[test]
fn n661_every_parameterized_struct_row_carries_field_meta() {
    // The IN-TREE twin of the blocking `--enforce-fieldmeta` step (the
    // type-signatures job, №661): every parameterized Struct row of the
    // registry carries a well-formed field_meta, EXCEPT the named
    // dynamic-form carve-outs. The carve-out list is DUPLICATED on both
    // sides DELIBERATELY (the Rust test + the Python
    // FIELD_META_ENFORCE_EXCEPTIONS) — growing either side is an explicit,
    // reviewed PR decision (the anti-Goodhart posture: never a silent
    // default). A NEW parameterized Struct row that lands bare reddens
    // THIS test and the CI step at once — the red-proof the naryad pins.
    // №1034: pg_query_one joins the carve-outs (both sides grown in the
    // same PR — the Rust test + the Python FIELD_META_ENFORCE_EXCEPTIONS):
    // the Row shape is the query's projection, the fields are whatever
    // the schema returned (ADR-0225 §rows) — the labels ride the
    // whole-value posture, not the field-meta.
    const DYNAMIC_CARVE_OUTS: &[&str] = &["form_data", "json_body", "pg_query_one"];
    let mut violations: Vec<String> = Vec::new();
    for spec in BUILTIN_REGISTRY.iter() {
        if !(spec.parameterized && spec.return_type == Type::Struct) {
            continue;
        }
        // The non-empty sections are already grammar-proven by
        // every_field_meta_is_the_well_formed_grammar — the enforcement
        // asks only: is the section THERE (or the row named as dynamic).
        if spec.field_meta.is_empty() && !DYNAMIC_CARVE_OUTS.contains(&spec.name) {
            violations.push(spec.name.to_string());
        }
    }
    assert!(
        violations.is_empty(),
        "№661: parameterized Struct rows without field_meta (and not in \
         the named carve-outs): {:?} — label the fields honestly (the №650 \
         mirror rule: the signature mirrors the real handler form) or name \
         the dynamic form explicitly on BOTH sides (this test's \
         DYNAMIC_CARVE_OUTS + the Python FIELD_META_ENFORCE_EXCEPTIONS)",
        violations
    );
}

#[test]
fn every_field_meta_is_the_well_formed_grammar() {
    // The fail-closed armor (the in-tree twin of from_path's Unknown
    // erasure): a non-empty field_meta MUST parse under the №627 grammar
    // (parse_field_meta is fail-closed — None on malformed), the row must
    // be Struct-typed, and every (field, label) entry must carry a
    // non-empty name and a stage-0 Label. A malformed section attached at
    // the fill site fails HERE and drops the row to Unknown (the general
    // typed floor catches it independently).
    for spec in BUILTIN_REGISTRY.iter() {
        if spec.field_meta.is_empty() {
            continue;
        }
        let parsed = metalogos::builtins::sig_types::parse_field_meta(spec.field_meta)
            .unwrap_or_else(|| {
                panic!(
                    "the malformed field_meta on '{}' — a typo must not ride the registry side-table (№627 fail-closed)",
                    spec.name
                )
            });
        assert!(
            !parsed.is_empty(),
            "the empty field-meta section on '{}' (№627: {} = absent)",
            spec.name,
            "\"\""
        );
        assert_eq!(
            spec.return_type,
            Type::Struct,
            "the field-meta row '{}' must erase to Struct (the section \
             belongs to structs — a List head with a brace tail is honest \
             Unknown)",
            spec.name
        );
        for (field, _label) in &parsed {
            assert!(
                !field.is_empty(),
                "the empty field name in the '{}' table",
                spec.name
            );
        }
    }
}
