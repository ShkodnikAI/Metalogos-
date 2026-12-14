// ── Naryad №1106 (MX-007, issue #2310): the canvas dialect of the ──
// ── machine-graph (the owner's decision B, ADR-0238)                ──
//
// The Stapel canvas schema (version "1.0.0") exports into the SAME
// pattern+flow .mlog forms as the core machine-graph-v1 dialect
// (ADR-0236 §2.2, unchanged — the №1065 tests stay green without
// edits), and the parse-back rebuilds the canvas document.
//
// MUTATION CONTRACTS (each pin names the change that turns it red):
//  - break the kebab↔snake id mapping → the round-trip ids go red;
//  - open the role roster (drop the CANVAS_ROLES check) → the unknown
//    role test goes red (a silent string would enter the machine);
//  - drop the canvas-header requirement in the parse-back → the
//    hand-edited-file test goes red (editor fields lost silently);
//  - drop the entry/terminal degree contract → the multi-entry/cycle
//    tests go red;
//  - drop the typed-entry validation → the input_type tests go red.
//
// The intake fixture is the LIVE Stapel document
// (ShkodnikAI/STAPEL- docs/machine-graph.json @ sha 6110989f900b,
// fetched 2026-12-14) — the criterion's «round-trip на
// docs/machine-graph.json Стапеля без изменений холста».

use metalogos::graph_compile::{graph_compile_text, graph_parse_text};

const STAPEL_MACHINE_GRAPH: &str = r#"{
  "id": "stapel-mvp",
  "version": "1.0.0",
  "metadata": {
    "project_name": "Stapel",
    "rigor_profile": "production",
    "default_fallback_model": "ollama/qwen2.5-coder:7b"
  },
  "nodes": [
    {
      "id": "node-initializer",
      "type": "project_initializer",
      "position": {
        "x": 0,
        "y": 0
      },
      "data": {
        "label": "Инициализатор среды",
        "config": {
          "repo": "github",
          "sandbox": "docker"
        }
      }
    },
    {
      "id": "node-router",
      "type": "model_router",
      "position": {
        "x": 240,
        "y": 0
      },
      "data": {
        "label": "Model Router",
        "config": {
          "mode": "priority"
        }
      }
    },
    {
      "id": "node-memory",
      "type": "memory_provider",
      "position": {
        "x": 480,
        "y": 0
      },
      "data": {
        "label": "Память Markdown",
        "config": {
          "provider": "markdown"
        }
      }
    },
    {
      "id": "node-sandbox",
      "type": "sandbox",
      "position": {
        "x": 720,
        "y": 0
      },
      "data": {
        "label": "Песочница",
        "config": {
          "engine": "docker"
        }
      }
    },
    {
      "id": "node-techwriter",
      "type": "tech_writer",
      "position": {
        "x": 960,
        "y": 0
      },
      "data": {
        "label": "Tech Writer",
        "config": {
          "role": "documenter"
        }
      }
    }
  ],
  "edges": [
    {
      "id": "edge-init-router",
      "source": "node-initializer",
      "target": "node-router"
    },
    {
      "id": "edge-router-memory",
      "source": "node-router",
      "target": "node-memory"
    },
    {
      "id": "edge-memory-sandbox",
      "source": "node-memory",
      "target": "node-sandbox"
    },
    {
      "id": "edge-sandbox-writer",
      "source": "node-sandbox",
      "target": "node-techwriter"
    }
  ]
}"#;

fn canvas_doc(nodes: serde_json::Value, edges: serde_json::Value) -> String {
    serde_json::json!({
        "version": "1.0.0",
        "name": "Demo",
        "nodes": nodes,
        "edges": edges,
    })
    .to_string()
}

#[test]
fn n1106_stapel_instance_exports_and_round_trips_without_canvas_changes() {
    // The intake criterion: the LIVE canvas document compiles AS IS.
    let mlog = graph_compile_text(STAPEL_MACHINE_GRAPH).expect("the Stapel instance exports");
    // five patterns, snake names, the canvas header line inside
    for (id, role) in [
        ("node_initializer", "project_initializer"),
        ("node_router", "model_router"),
        ("node_memory", "memory_provider"),
        ("node_sandbox", "sandbox"),
        ("node_techwriter", "tech_writer"),
    ] {
        assert!(
            mlog.contains(&format!("pattern {}(input: String) -> String", id)),
            "the pattern {} must be emitted:\n{}",
            id,
            mlog
        );
        assert!(
            mlog.contains(role),
            "the role {} rides the canvas header",
            role
        );
    }
    assert!(
        mlog.contains("flow Main {"),
        "one linear path → one flow:\n{}",
        mlog
    );
    assert!(
        mlog.contains("machine-graph-canvas export"),
        "the dialect marker"
    );
    // the parse-back rebuilds the canvas document
    let back = graph_parse_text(&mlog).expect("the parse-back rebuilds the canvas doc");
    let doc: serde_json::Value = serde_json::from_str(&back).expect("valid JSON");
    assert_eq!(doc["version"], "1.0.0");
    assert_eq!(doc["id"], "stapel-mvp", "the editor doc id is restored");
    assert_eq!(
        doc["metadata"]["project_name"], "Stapel",
        "the editor metadata is restored"
    );
    assert_eq!(doc["input_type"], "String");
    let nodes = doc["nodes"].as_array().expect("the nodes array");
    assert_eq!(nodes.len(), 5, "every node is restored");
    let mut ids: Vec<&str> = Vec::new();
    for n in nodes {
        let id = n["id"].as_str().expect("the node id");
        ids.push(id);
        // the editor-local fields ride the structural header back
        assert!(n["type"].is_string(), "{}: the role is restored", id);
        assert!(
            n.get("position").is_some(),
            "{}: the position is restored",
            id
        );
        assert!(
            n["data"]["config"].is_object(),
            "{}: the config is restored",
            id
        );
        assert!(
            n["data"]["label"].is_string(),
            "{}: the label is restored",
            id
        );
        // no body was declared → the rebuilt doc fabricates none
        assert!(
            n["data"].get("body").is_none(),
            "{}: the pass-through is not fabricated back as data.body",
            id
        );
    }
    ids.sort();
    assert_eq!(
        ids,
        vec![
            "node-initializer",
            "node-memory",
            "node-router",
            "node-sandbox",
            "node-techwriter"
        ],
        "the node ids round-trip structurally"
    );
    let edges = doc["edges"].as_array().expect("the edges array");
    assert_eq!(edges.len(), 4, "the edges round-trip");
    let edge_ids: Vec<&str> = edges
        .iter()
        .map(|e| e["id"].as_str().expect("the edge id"))
        .collect();
    assert_eq!(
        edge_ids,
        vec![
            "edge-init-router",
            "edge-router-memory",
            "edge-memory-sandbox",
            "edge-sandbox-writer"
        ],
        "the ORIGINAL edge ids are restored via the emit header (the chain order)"
    );
    // the stable form: re-compiling the rebuilt document is the identity
    let mlog2 = graph_compile_text(&back).expect("the rebuilt doc re-compiles");
    assert_eq!(mlog, mlog2, "compile(parse(compile(doc))) == compile(doc)");
}

#[test]
fn n1106_branching_exports_validly_one_flow_per_path() {
    // router fans out to two writers; both paths share the router
    // pattern — two flows, valid pipelines, the union edges round-trip
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-router", "type": "model_router", "data": {"config": {"mode": "priority"}}},
            {"id": "node-writer", "type": "tech_writer", "data": {"config": {"role": "documenter"}}},
            {"id": "node-reviewer", "type": "pathologist", "data": {"config": {"role": "review"}}}
        ]),
        serde_json::json!([
            {"id": "edge-r-w", "source": "node-router", "target": "node-writer"},
            {"id": "edge-r-rev", "source": "node-router", "target": "node-reviewer"}
        ]),
    );
    let mlog = graph_compile_text(&doc).expect("the branching machine exports VALIDLY");
    assert!(
        mlog.contains("flow Demo {") && mlog.contains("flow Demo_2 {"),
        "two paths → two flows:\n{}",
        mlog
    );
    assert_eq!(
        mlog.matches("pattern node_").count(),
        3,
        "patterns declared once"
    );
    let back = graph_parse_text(&mlog).expect("the branching parse-back");
    let doc: serde_json::Value = serde_json::from_str(&back).expect("valid JSON");
    let edges = doc["edges"].as_array().expect("the edges");
    assert_eq!(
        edges.len(),
        2,
        "the union of the paths is the branch structure"
    );
    let pairs: Vec<(String, String)> = edges
        .iter()
        .map(|e| {
            (
                e["source"].as_str().unwrap().to_string(),
                e["target"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    assert!(
        pairs.contains(&("node-router".to_string(), "node-writer".to_string()))
            && pairs.contains(&("node-router".to_string(), "node-reviewer".to_string())),
        "the fan-out edges survive the round-trip: {:?}",
        pairs
    );
}

#[test]
fn n1106_input_type_int_flows_through_the_typed_signature() {
    let doc = serde_json::json!({
        "version": "1.0.0",
        "name": "Counter",
        "input_type": "Int",
        "input_value": "42",
        "nodes": [
            {"id": "node-sandbox", "type": "sandbox", "data": {"config": {"engine": "docker"}}}
        ],
        "edges": []
    })
    .to_string();
    let mlog = graph_compile_text(&doc).expect("the Int machine exports");
    assert!(
        mlog.contains("pattern node_sandbox(input: Int) -> Int"),
        "the typed pattern signature:\n{}",
        mlog
    );
    assert!(
        mlog.contains("input: Int = 42"),
        "the typed source literal:\n{}",
        mlog
    );
    let back = graph_parse_text(&mlog).expect("the parse-back");
    let doc: serde_json::Value = serde_json::from_str(&back).expect("valid JSON");
    assert_eq!(doc["input_type"], "Int", "the input type round-trips");
    assert_eq!(doc["input_value"], "42", "the source literal round-trips");
}

#[test]
fn n1106_explicit_body_rides_the_machine_verbatim() {
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-writer", "type": "tech_writer",
             "data": {"config": {"role": "documenter"}, "body": "return upper(input)"}}
        ]),
        serde_json::json!([]),
    );
    let mlog = graph_compile_text(&doc).expect("the body-carrying node exports");
    assert!(
        mlog.contains("return upper(input)"),
        "the body is verbatim:\n{}",
        mlog
    );
    let back = graph_parse_text(&mlog).expect("the parse-back");
    let doc: serde_json::Value = serde_json::from_str(&back).expect("valid JSON");
    assert_eq!(
        doc["nodes"][0]["data"]["body"], "return upper(input)",
        "the machine body round-trips verbatim"
    );
}

#[test]
fn n1106_unknown_role_refuses_by_name() {
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-router", "type": "marketing_wizard", "data": {}}
        ]),
        serde_json::json!([]),
    );
    let err = graph_compile_text(&doc).expect_err("the roster is closed");
    assert!(err.starts_with("[GRAPH_SHAPE]"), "{}", err);
    assert!(err.contains("marketing_wizard"), "names the role: {}", err);
    assert!(
        err.contains("registry transaction"),
        "names the extension path: {}",
        err
    );
}

#[test]
fn n1106_non_canvas_id_refuses() {
    // underscores in the id would make the kebab ↔ snake mapping
    // ambiguous — a mangled id is a lost id
    for bad in ["node_Initializer", "initializer", "node--x", "node-x-"] {
        let doc = canvas_doc(
            serde_json::json!([
                {"id": bad, "type": "sandbox", "data": {}}
            ]),
            serde_json::json!([]),
        );
        let err = graph_compile_text(&doc).expect_err(bad);
        assert!(err.starts_with("[GRAPH_ID]"), "{}: {}", bad, err);
        assert!(err.contains(bad), "names the id: {}", err);
    }
}

#[test]
fn n1106_unknown_version_refuses() {
    let spec = STAPEL_MACHINE_GRAPH.replace("\"1.0.0\"", "\"2.0.0\"");
    let err = graph_compile_text(&spec).expect_err("the dialect tag is exact");
    assert!(err.starts_with("[GRAPH_VERSION]"), "{}", err);
    assert!(err.contains("2.0.0"), "names what it saw: {}", err);
}

#[test]
fn n1106_multi_entry_and_cycle_refuse() {
    // two entries: two independent nodes, no edges
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-router", "type": "model_router", "data": {}},
            {"id": "node-sandbox", "type": "sandbox", "data": {}}
        ]),
        serde_json::json!([]),
    );
    let err = graph_compile_text(&doc).expect_err("exactly one entry");
    assert!(
        err.starts_with("[GRAPH_SHAPE]") && err.contains("entry"),
        "{}",
        err
    );
    // a cycle: router → writer → router (the terminal is missing too)
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-router", "type": "model_router", "data": {}},
            {"id": "node-writer", "type": "tech_writer", "data": {}}
        ]),
        serde_json::json!([
            {"id": "edge-1", "source": "node-router", "target": "node-writer"},
            {"id": "edge-2", "source": "node-writer", "target": "node-router"}
        ]),
    );
    let err = graph_compile_text(&doc).expect_err("a cycle is not a machine");
    assert!(err.starts_with("[GRAPH_SHAPE]"), "{}", err);
}

#[test]
fn n1106_dangling_island_refuses() {
    // the main path router → writer plus a disconnected cycle: the
    // cycle's nodes lie on no entry → terminal path (an island; the
    // reachability check fires before the cycle walk)
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-router", "type": "model_router", "data": {}},
            {"id": "node-writer", "type": "tech_writer", "data": {}},
            {"id": "node-loopa", "type": "pathologist", "data": {}},
            {"id": "node-loopb", "type": "monetization_gate", "data": {}}
        ]),
        serde_json::json!([
            {"id": "edge-1", "source": "node-router", "target": "node-writer"},
            {"id": "edge-2", "source": "node-loopa", "target": "node-loopb"},
            {"id": "edge-3", "source": "node-loopb", "target": "node-loopa"}
        ]),
    );
    let err = graph_compile_text(&doc).expect_err("no dangling islands");
    assert!(
        err.starts_with("[GRAPH_SHAPE]") && err.contains("island"),
        "{}",
        err
    );
}

#[test]
fn n1106_empty_body_refuses_loudly() {
    let doc = canvas_doc(
        serde_json::json!([
            {"id": "node-writer", "type": "tech_writer", "data": {"body": "   "}}
        ]),
        serde_json::json!([]),
    );
    let err = graph_compile_text(&doc).expect_err("an empty body invents nothing");
    assert!(err.starts_with("[GRAPH_BODY]"), "{}", err);
}

#[test]
fn n1106_hand_edited_canvas_file_without_headers_refuses() {
    // a canvas-marked file whose pattern lost the canvas header: the
    // parse-back cannot restore the editor fields — loud, never silent
    let mlog = graph_compile_text(STAPEL_MACHINE_GRAPH).expect("the export");
    let tampered = mlog
        .lines()
        .map(|l| {
            if l.trim_start().starts_with("// canvas:") {
                ""
            } else {
                l
            }
        })
        .collect::<Vec<&str>>()
        .join("\n");
    let err = graph_parse_text(&tampered).expect_err("the header is the contract");
    assert!(err.starts_with("[GRAPH_PARSE]"), "{}", err);
    assert!(err.contains("canvas header"), "{}", err);
}

#[test]
fn n1106_v1_documents_stay_verbatim() {
    // the core dialect (ADR-0236 §2.2) is untouched: the №1065 demo
    // machine round-trips exactly as before
    let spec = serde_json::json!({
        "version": "machine-graph-v1",
        "name": "Demo",
        "input_type": "String",
        "nodes": [
            {"id": "source", "kind": "source", "value": "hello machine graph", "type": "String"},
            {"id": "shout", "kind": "pattern", "body": "return upper(input)"},
            {"id": "output", "kind": "output"}
        ],
        "edges": [
            {"from": "source", "to": "shout"},
            {"from": "shout", "to": "output"}
        ]
    })
    .to_string();
    let mlog = graph_compile_text(&spec).expect("the core dialect exports");
    assert!(
        mlog.contains("machine-graph-v1 export"),
        "the core marker is unchanged:\n{}",
        mlog
    );
    let back = graph_parse_text(&mlog).expect("the core parse-back");
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&spec).unwrap(),
        serde_json::from_str::<serde_json::Value>(&back).unwrap(),
        "graph → mlog → graph is the identity on the core dialect"
    );
}
