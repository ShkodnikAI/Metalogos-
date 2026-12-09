// ── tests/naryad_1065_machine_graph.rs ─────────────────────────────────
// Naryad №1065 (MX-005, issue #2215): the machine-graph-v1 export —
// `graph_compile` (the Стапель canvas graph → .mlog flows).
//
// THE CONTRACTS (the «сделано, когда» pins of the naryad):
//  (a) The 5-node contract: source + 3 patterns + output compiles to .mlog
//      whose pattern/flow declarations PARSE (the real parser) — the same
//      text is driven through `mlog check` over the REAL binary by
//      metalogos-server/tests/naryad_1065_graph_surfaces.rs.
//  (b) The round-trip: graph → mlog → graph through the REAL parser
//      preserves EVERY node id — the id IS the pattern name, the
//      terminals are canonical (`source` / `output`), the bodies come
//      back verbatim.
//  (c) A lost id is impossible BY REFUSAL: a non-identifier id, a
//      duplicate id, a non-canonical terminal id — each is the loud
//      `[GRAPH_ID]` naming the id, never a mangle.
//  (d) The v1 shape: one linear source → steps → output chain — branching
//      fan-out, dangling nodes and cycles are the loud `[GRAPH_SHAPE]`.
//  (e) A pattern node without a body is refused ([GRAPH_BODY]) — the
//      export never invents an identity stub.
//  (f) The wrong version is refused ([GRAPH_VERSION]) — exact match.
//
// MUTATION CONTRACTS (each pin names the change that turns it red):
//  - drop the `is_identifier` check in from_json_str → the id-shape tests
//    go red (a mangled id reaches the emitted file or the parse-back);
//  - drop the terminal-canonical check → the terminal tests go red (a
//    custom terminal id survives the export and is lost on the way back);
//  - drop the degree contract (the out-edge/in-degree checks) → the
//    fan-out and the disconnected tests go red (a branching graph emits
//    a silently wrong pipeline);
//  - drop the `body` requirement → the body tests go red (a bodyless
//    node emits an empty pattern);
//  - make `graph_parse_text` skip the orphan-pattern check → the orphan
//    test goes red (a declared-but-unrouted pattern silently disappears
//    from the rebuilt document).

use metalogos::graph_compile::{graph_compile_text, graph_parse_text, MachineGraph, GRAPH_VERSION};

fn doc(nodes: serde_json::Value, edges: serde_json::Value) -> String {
    serde_json::json!({
        "version": GRAPH_VERSION,
        "name": "Demo",
        "nodes": nodes,
        "edges": edges,
    })
    .to_string()
}

/// The contract machine: source + three patterns + output.
fn contract_machine() -> String {
    doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "hello machine graph"},
            {"id": "shout", "kind": "pattern", "body": "return upper(input)"},
            {"id": "tail", "kind": "pattern", "body": "let t = upper(input)\nreturn \"[\" + t + \"]\""},
            {"id": "mark", "kind": "pattern", "body": "return \"<<\" + input + \">>\""},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([
            {"from": "source", "to": "shout"},
            {"from": "shout", "to": "tail"},
            {"from": "tail", "to": "mark"},
            {"from": "mark", "to": "output"}
        ]),
    )
}

// ── (a) the 5-node contract ────────────────────────────────────────────

#[test]
fn n1065_contract_machine_parses_back_through_the_real_parser() {
    let mlog = graph_compile_text(&contract_machine()).expect("the contract machine exports");
    // The generated text parses: exactly one flow, three patterns, the
    // pattern names ARE the node ids, the pipeline IS the chain.
    let decls = metalogos::parser::parse(&mlog).expect("the export parses");
    let flows: Vec<_> = decls
        .iter()
        .filter(|d| matches!(d, metalogos::ast::Declaration::Flow(_)))
        .collect();
    assert_eq!(flows.len(), 1, "exactly one flow");
    let names: Vec<&str> = decls
        .iter()
        .filter_map(|d| match d {
            metalogos::ast::Declaration::Pattern(p) => Some(p.name.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        names,
        vec!["shout", "tail", "mark"],
        "the ids are the pattern names"
    );
    // The flow routes the chain in order.
    if let Some(metalogos::ast::Declaration::Flow(f)) = decls
        .iter()
        .find(|d| matches!(d, metalogos::ast::Declaration::Flow(_)))
    {
        assert_eq!(
            f.pipeline,
            vec!["shout".to_string(), "tail".to_string(), "mark".to_string()]
        );
        assert_eq!(f.name, "Demo");
        assert_eq!(f.input_type, "String");
        match &f.source {
            metalogos::ast::Expr::StringLit { value, .. } => {
                assert_eq!(value, "hello machine graph");
            }
            other => panic!("the flow source is a string literal, got {:?}", other),
        }
    } else {
        panic!("unreachable");
    }
}

// ── (b) the round-trip ────────────────────────────────────────────────

#[test]
fn n1065_round_trip_preserves_every_node_id() {
    let mlog = graph_compile_text(&contract_machine()).expect("export");
    let rebuilt = graph_parse_text(&mlog).expect("parse-back");
    let original = MachineGraph::from_json_str(&contract_machine()).expect("original");
    let back = MachineGraph::from_json_str(&rebuilt).expect("rebuilt");
    assert_eq!(original, back, "graph → mlog → graph is the identity");
    // The ids, explicitly: the terminals + every step.
    assert_eq!(
        back.steps.iter().map(|s| s.id.as_str()).collect::<Vec<_>>(),
        vec!["shout", "tail", "mark"]
    );
    // And the bodies came back verbatim (the multi-line body included).
    assert_eq!(
        back.steps[1].body,
        "let t = upper(input)\nreturn \"[\" + t + \"]\""
    );
}

// ── (c) a lost id is impossible by refusal ────────────────────────────

#[test]
fn n1065_non_identifier_id_is_refused_by_name() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "2fast", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "2fast"}, {"from": "2fast", "to": "output"}]),
    );
    let err = graph_compile_text(&spec).expect_err("a digit-leading id cannot survive");
    assert!(err.starts_with("[GRAPH_ID]"), "loud: {}", err);
    assert!(err.contains("2fast"), "names the id: {}", err);
}

#[test]
fn n1065_duplicate_id_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern", "body": "return input"},
            {"id": "step", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "step"}, {"from": "step", "to": "output"}]),
    );
    let err = graph_compile_text(&spec).expect_err("an ambiguous id is a lost id");
    assert!(
        err.starts_with("[GRAPH_ID]") && err.contains("step"),
        "{}",
        err
    );
}

#[test]
fn n1065_non_canonical_terminal_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "start_node", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "start_node", "to": "step"}, {"from": "step", "to": "output"}]),
    );
    let err = graph_compile_text(&spec).expect_err("a custom terminal id would be lost");
    assert!(
        err.starts_with("[GRAPH_ID]") && err.contains("start_node"),
        "{}",
        err
    );
    assert!(err.contains("canonical"), "{}", err);
}

#[test]
fn n1065_wrong_kind_on_the_source_id_is_refused() {
    // A REAL source-kind node exists (so the exactly-one terminal check
    // passes), but the CANONICAL id "source" is occupied by a PATTERN
    // node: the kind-vs-id contract must refuse — the reserved id never
    // doubles as a step, and the verdict is [GRAPH_ID], not a shape note.
    let spec = doc(
        serde_json::json!([
            {"id": "real_src", "kind": "source", "value": "x"},
            {"id": "source", "kind": "pattern", "body": "return input", "value": "y"},
            {"id": "step1", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([
            {"from": "real_src", "to": "source"},
            {"from": "source", "to": "step1"},
            {"from": "step1", "to": "output"}
        ]),
    );
    let err = graph_compile_text(&spec).expect_err("the reserved id never doubles as a step");
    assert!(
        err.starts_with("[GRAPH_ID]") && err.contains("reserved"),
        "{}",
        err
    );
}

// ── (d) the v1 shape ──────────────────────────────────────────────────

#[test]
fn n1065_fan_out_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "a", "kind": "pattern", "body": "return input"},
            {"id": "b", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([
            {"from": "source", "to": "a"},
            {"from": "source", "to": "b"},
            {"from": "a", "to": "output"},
            {"from": "b", "to": "output"}
        ]),
    );
    let err = graph_compile_text(&spec).expect_err("the v1 flow is a linear chain");
    assert!(err.starts_with("[GRAPH_SHAPE]"), "{}", err);
    assert!(err.contains("more than one outgoing edge"), "{}", err);
}

#[test]
fn n1065_disconnected_node_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "a", "kind": "pattern", "body": "return input"},
            {"id": "island", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([
            {"from": "source", "to": "a"},
            {"from": "a", "to": "output"},
            {"from": "island", "to": "island"}
        ]),
    );
    let err = graph_compile_text(&spec).expect_err("an island node is a lost node");
    assert!(err.starts_with("[GRAPH_SHAPE]"), "{}", err);
    assert!(err.contains("island"), "{}", err);
}

#[test]
fn n1065_cycle_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "a", "kind": "pattern", "body": "return input"},
            {"id": "b", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([
            {"from": "source", "to": "a"},
            {"from": "a", "to": "b"},
            {"from": "b", "to": "a"},
            {"from": "b", "to": "output"}
        ]),
    );
    let err = graph_compile_text(&spec).expect_err("a cycle is not a machine");
    assert!(err.starts_with("[GRAPH_SHAPE]"), "{}", err);
}

// ── (e) the body is required ──────────────────────────────────────────

#[test]
fn n1065_bodyless_pattern_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "step"}, {"from": "step", "to": "output"}]),
    );
    let err = graph_compile_text(&spec).expect_err("no invented stubs");
    assert!(
        err.starts_with("[GRAPH_BODY]") && err.contains("step"),
        "{}",
        err
    );
}

#[test]
fn n1065_empty_body_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern", "body": "   "},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "step"}, {"from": "step", "to": "output"}]),
    );
    let err = graph_compile_text(&spec).expect_err("a whitespace body is no body");
    assert!(err.starts_with("[GRAPH_BODY]"), "{}", err);
}

// ── (f) the version is exact ──────────────────────────────────────────

#[test]
fn n1065_wrong_version_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "step"}, {"from": "step", "to": "output"}]),
    )
    .replace("machine-graph-v1", "machine-graph-v2");
    let err = graph_compile_text(&spec).expect_err("exact version match");
    assert!(err.starts_with("[GRAPH_VERSION]"), "{}", err);
}

#[test]
fn n1065_missing_version_is_refused() {
    let spec = doc(
        serde_json::json!([
            {"id": "source", "kind": "source", "value": "x"},
            {"id": "step", "kind": "pattern", "body": "return input"},
            {"id": "output", "kind": "output"}
        ]),
        serde_json::json!([{"from": "source", "to": "step"}, {"from": "step", "to": "output"}]),
    )
    .replace(",\"version\":\"machine-graph-v1\"}", "}");
    let err = graph_compile_text(&spec).expect_err("no version, no export");
    assert!(err.starts_with("[GRAPH_VERSION]"), "{}", err);
}

// ── the parse-back verdicts ───────────────────────────────────────────

#[test]
fn n1065_parse_back_refuses_an_orphan_pattern() {
    let mlog = graph_compile_text(&contract_machine()).expect("export");
    let orphany = mlog.replace(
        "pattern mark(input: String) -> String {",
        "pattern orphan(input: String) -> String {\n  return input\n}\n\npattern mark(input: String) -> String {",
    );
    let err = graph_parse_text(&orphany).expect_err("an orphan is a lost node");
    assert!(
        err.starts_with("[GRAPH_PARSE]") && err.contains("orphan"),
        "{}",
        err
    );
}

#[test]
fn n1065_parse_back_refuses_a_multi_flow_file() {
    let mlog = graph_compile_text(&contract_machine()).expect("export");
    let two = mlog + "\nflow Another { input: String = \"x\" -> shout -> output }\n";
    let err = graph_parse_text(&two).expect_err("one machine per file");
    assert!(err.starts_with("[GRAPH_PARSE]"), "{}", err);
}

#[test]
fn n1065_parse_back_refuses_a_wrong_signature() {
    let mlog = graph_compile_text(&contract_machine()).expect("export");
    let wrong = mlog.replace(
        "pattern shout(input: String) -> String {",
        "pattern shout(input: Float) -> String {",
    );
    let err = graph_parse_text(&wrong).expect_err("v1 machines pass String through");
    assert!(
        err.starts_with("[GRAPH_PARSE]") && err.contains("shout"),
        "{}",
        err
    );
}

#[test]
fn n1065_parse_back_refuses_an_undeclared_step() {
    let mlog = graph_compile_text(&contract_machine()).expect("export");
    let undeclared = mlog.replace("-> shout", "-> ghost");
    let err = graph_parse_text(&undeclared).expect_err("the step has no pattern");
    assert!(
        err.starts_with("[GRAPH_PARSE]") && err.contains("ghost"),
        "{}",
        err
    );
}

// ── the in-language route classifies in `try` ─────────────────────────

#[test]
fn n1065_the_code_is_the_program_facing_stamp() {
    // The refusal text carries the [CODE] stamp the ORIGIN_STAMPED_CODES
    // whitelist knows — `try` on either backend classifies it.
    let err = graph_compile_text("{\"version\": \"machine-graph-v0\"}").expect_err("wrong version");
    assert!(err.starts_with("[GRAPH_VERSION]"), "{}", err);
}
