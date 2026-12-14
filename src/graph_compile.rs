// ── №1065 (MX-005, issue #2215): machine-graph-v1 → .mlog export ──
//
// The Стапель canvas builds a machine as a graph and asks for the export
// into .mlog flows (the METALOGOS_EXTENSIONS.md task MX-005). The canvas
// schema artifact itself (W05-003) is not in this repository, so the v1
// schema accepted here is the honest minimal reading of "узлы →
// patterns/flows, рёбра → поток данных" — a PURE text transform, nothing
// compiles and nothing executes. Every divergence from the canvas spec is
// a decision for the owner's acceptance (ADR-0236, Proposed); silently
// widening the schema is forbidden by the task.
//
// The v1 contract:
//
//   {
//     "version": "machine-graph-v1",
//     "name": "Main",            // the flow name (identifier; default "Main")
//     "input_type": "String",    // v1 machines pass String through
//     "nodes": [
//       {"id": "source", "kind": "source", "value": "text", "type": "String"},
//       {"id": "step1", "kind": "pattern", "body": "return input"},
//       {"id": "output", "kind": "output"}
//     ],
//     "edges": [
//       {"from": "source", "to": "step1"},
//       {"from": "step1", "to": "output"}
//     ]
//   }
//
// The round-trip guarantee — graph → mlog → graph preserves EVERY node
// id — is earned structurally, not by an echo comment:
//
//   1. A pattern node's id IS its pattern name (the id must already be a
//      valid .mlog identifier — anything else is refused, never mangled).
//   2. The terminal ids are canonical (`source` / `output`): the flow
//      syntax has no name slot for the terminals, so a custom terminal
//      id would be silently lost — v1 refuses it instead ([GRAPH_ID]).
//   3. Edges must form ONE linear chain source → steps… → output: the
//      v1 flow pipeline is a single line of `->` steps ([GRAPH_SHAPE]
//      names the node that breaks the degree contract).
//
// The parse-back direction (`graph_parse_text`) runs the REAL parser and
// rebuilds the graph from the FlowDecl + the pattern declarations — the
// round-trip test drives the language, not a comment.

use std::collections::BTreeMap;

use serde_json::Value as Json;

use crate::interpreter::values::{
    coded_error, CODE_GRAPH_BODY, CODE_GRAPH_ID, CODE_GRAPH_PARSE, CODE_GRAPH_SHAPE,
    CODE_GRAPH_TYPE, CODE_GRAPH_VALUE, CODE_GRAPH_VERSION,
};

/// The exact `version` string the export accepts — anything else is a
/// loud refusal, never a best-effort guess.
pub const GRAPH_VERSION: &str = "machine-graph-v1";

/// The canonical terminal ids (decision 2 above — ADR-0236 §3).
pub const SOURCE_ID: &str = "source";
pub const OUTPUT_ID: &str = "output";

/// The one v1 input type: the flow source literal is a String and the
/// pattern signature is `(input: String) -> String`.
const STRING_TYPE: &str = "String";

/// The v1 machine: the linear chain between the canonical terminals.
#[derive(Debug, Clone, PartialEq)]
pub struct MachineGraph {
    /// The flow name (an .mlog identifier; default "Main").
    pub name: String,
    /// The flow input type (v1: "String" only).
    pub input_type: String,
    /// The source node's literal value.
    pub source_value: String,
    /// The pattern steps, in chain order; `id` is the pattern name.
    pub steps: Vec<Step>,
}

/// One pattern node: the id IS the pattern name, the body is the verbatim
/// pattern body text (what sits between the braces).
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub id: String,
    pub body: String,
}

/// An .mlog identifier: ASCII `[_A-Za-z][_0-9A-Za-z]*`. The v1 alphabet
/// is deliberately narrow — a wider one is a schema divergence for the
/// owner's acceptance, not something to mangle ids with.
fn is_identifier(s: &str) -> bool {
    !s.is_empty()
        && s.chars()
            .next()
            .map(|c| c == '_' || c.is_ascii_alphabetic())
            .unwrap_or(false)
        && s.chars().all(|c| c == '_' || c.is_ascii_alphanumeric())
}

/// Escape a string for the .mlog double-quoted literal — the exact
/// inverse of the parser's `unescape_string` set (\", \\, \n, \t).
fn escape_mlog_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
    out
}

fn expect_object<'a>(v: &'a Json, what: &str) -> Result<&'a serde_json::Map<String, Json>, String> {
    v.as_object().ok_or_else(|| {
        coded_error(
            CODE_GRAPH_SHAPE,
            format!("machine-graph-v1: {} must be a JSON object", what),
        )
    })
}

fn str_field<'a>(obj: &'a serde_json::Map<String, Json>, key: &str) -> Option<&'a str> {
    obj.get(key).and_then(|v| v.as_str())
}

/// Parse and validate the machine-graph-v1 document. Every violation is a
/// loud coded refusal naming the offending node/edge — the caller decides
/// what to do with it (the export never silently repairs a graph).
impl MachineGraph {
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        let root: Json = serde_json::from_str(text).map_err(|e| {
            coded_error(
                CODE_GRAPH_SHAPE,
                format!("machine-graph-v1: the document is not valid JSON: {}", e),
            )
        })?;
        let obj = expect_object(&root, "the document")?;

        // 1. Version — exact.
        match str_field(obj, "version") {
            Some(v) if v == GRAPH_VERSION => {}
            Some(other) => {
                return Err(coded_error(
                    CODE_GRAPH_VERSION,
                    format!(
                    "machine-graph-v1: the document declares version {:?}, this export speaks {:?}",
                    other, GRAPH_VERSION
                ),
                ))
            }
            None => {
                return Err(coded_error(
                    CODE_GRAPH_VERSION,
                    "machine-graph-v1: the document carries no version field",
                ))
            }
        }

        // 2. The flow name + input type.
        let name = match str_field(obj, "name") {
            Some(n) if is_identifier(n) => n.to_string(),
            Some(other) => {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-v1: the flow name {:?} is not a valid .mlog identifier",
                        other
                    ),
                ))
            }
            None => "Main".to_string(),
        };
        let input_type = match str_field(obj, "input_type") {
            Some(t) if t == STRING_TYPE => t.to_string(),
            Some(other) => {
                return Err(coded_error(
                    CODE_GRAPH_TYPE,
                    format!(
                        "machine-graph-v1: input_type {:?} — the v1 machines pass {:?} through",
                        other, STRING_TYPE
                    ),
                ))
            }
            None => STRING_TYPE.to_string(),
        };

        // 3. Nodes: kind table + id contract.
        let nodes = obj.get("nodes").and_then(|v| v.as_array()).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-v1: nodes must be a JSON array",
            )
        })?;
        if nodes.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-v1: the node list is empty",
            ));
        }
        #[derive(Debug, Clone, Copy, PartialEq)]
        enum Kind {
            Source,
            Pattern,
            Output,
        }
        let mut kinds: BTreeMap<&str, (Kind, &serde_json::Map<String, Json>)> = BTreeMap::new();
        for node in nodes {
            let nobj = expect_object(node, "a node")?;
            let id = str_field(nobj, "id").ok_or_else(|| {
                coded_error(CODE_GRAPH_ID, "machine-graph-v1: a node carries no id")
            })?;
            if !is_identifier(id) {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!("machine-graph-v1: node id {:?} is not a valid .mlog identifier — a mangled id would be a lost id", id),
                ));
            }
            if kinds.contains_key(id) {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!("machine-graph-v1: the node id {:?} is declared twice — an ambiguous id is a lost id", id),
                ));
            }
            let kind = match str_field(nobj, "kind") {
                Some("source") => Kind::Source,
                Some("pattern") => Kind::Pattern,
                Some("output") => Kind::Output,
                Some(other) => {
                    return Err(coded_error(
                        CODE_GRAPH_SHAPE,
                        format!("machine-graph-v1: node {:?} has kind {:?} — v1 knows source/pattern/output", id, other),
                    ))
                }
                None => {
                    return Err(coded_error(
                        CODE_GRAPH_SHAPE,
                        format!("machine-graph-v1: node {:?} carries no kind", id),
                    ))
                }
            };
            kinds.insert(id, (kind, nobj));
        }

        // 4. Terminals: exactly one of each, canonically named.
        for (want, label) in [(Kind::Source, "source"), (Kind::Output, "output")] {
            let found: Vec<&&str> = kinds
                .iter()
                .filter(|(_, (k, _))| *k == want)
                .map(|(id, _)| id)
                .collect();
            if found.len() != 1 {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-v1: the graph must have exactly one {} node, found {}",
                        label,
                        found.len()
                    ),
                ));
            }
        }
        let (source_kind, source_obj) = kinds.get(SOURCE_ID).copied().ok_or_else(|| {
            let found: Vec<&str> =
                kinds.iter().filter(|(_, (k, _))| *k == Kind::Source).map(|(id, _)| id).copied().collect();
            coded_error(
                CODE_GRAPH_ID,
                format!(
                    "machine-graph-v1: the source node must carry the canonical id {:?} — the source-kind node is {:?}",
                    SOURCE_ID, found
                ),
            )
        })?;
        if source_kind != Kind::Source {
            return Err(coded_error(
                CODE_GRAPH_ID,
                format!(
                    "machine-graph-v1: the id {:?} is reserved for the canonical source terminal",
                    SOURCE_ID
                ),
            ));
        }
        let (output_kind, _) = kinds.get(OUTPUT_ID).copied().ok_or_else(|| {
            let found: Vec<&str> =
                kinds.iter().filter(|(_, (k, _))| *k == Kind::Output).map(|(id, _)| id).copied().collect();
            coded_error(
                CODE_GRAPH_ID,
                format!(
                    "machine-graph-v1: the output node must carry the canonical id {:?} — the output-kind node is {:?}",
                    OUTPUT_ID, found
                ),
            )
        })?;
        if output_kind != Kind::Output {
            return Err(coded_error(
                CODE_GRAPH_ID,
                format!(
                    "machine-graph-v1: the id {:?} is reserved for the canonical output terminal",
                    OUTPUT_ID
                ),
            ));
        }

        // 5. The source value: the flow source literal.
        let source_value = match str_field(source_obj, "value") {
            Some(v) => {
                if v.chars()
                    .any(|c| c == '\r' || (c.is_control() && c != '\n' && c != '\t'))
                {
                    return Err(coded_error(
                        CODE_GRAPH_VALUE,
                        "machine-graph-v1: the source value carries control characters the double-quoted literal cannot hold",
                    ));
                }
                v.to_string()
            }
            None => {
                return Err(coded_error(
                    CODE_GRAPH_VALUE,
                    "machine-graph-v1: the source node carries no value",
                ))
            }
        };

        // 6. Pattern nodes: the body is required — an identity stub would
        // be a silent invention.
        let mut steps: Vec<Step> = Vec::new();
        for (id, (kind, nobj)) in kinds.iter() {
            if *kind != Kind::Pattern {
                continue;
            }
            if let Some(name) = str_field(nobj, "name") {
                if name != *id {
                    return Err(coded_error(
                        CODE_GRAPH_ID,
                        format!(
                            "machine-graph-v1: node {:?} names itself {:?} — in v1 the pattern name IS the node id",
                            id, name
                        ),
                    ));
                }
            }
            let body = match str_field(nobj, "body") {
                Some(b) if !b.trim().is_empty() => b.to_string(),
                Some(_) => {
                    return Err(coded_error(
                        CODE_GRAPH_BODY,
                        format!("machine-graph-v1: pattern node {:?} carries an empty body — a stub would be invented", id),
                    ))
                }
                None => {
                    return Err(coded_error(
                        CODE_GRAPH_BODY,
                        format!("machine-graph-v1: pattern node {:?} carries no body", id),
                    ))
                }
            };
            steps.push(Step {
                id: id.to_string(),
                body,
            });
        }
        if steps.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-v1: the chain has no pattern steps — a source wired straight to output is not a machine",
            ));
        }

        // 7. Edges: the ONE linear chain. Degrees: source 0-in/1-out,
        // output 1-in/0-out, pattern 1-in/1-out; nothing dangling.
        let edges = obj.get("edges").and_then(|v| v.as_array()).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-v1: edges must be a JSON array",
            )
        })?;
        let mut out_edges: BTreeMap<&str, &str> = BTreeMap::new();
        let mut in_deg: BTreeMap<&str, usize> = BTreeMap::new();
        for e in edges.iter() {
            let eobj = expect_object(e, "an edge")?;
            let from = str_field(eobj, "from").ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_SHAPE,
                    "machine-graph-v1: an edge carries no from",
                )
            })?;
            let to = str_field(eobj, "to").ok_or_else(|| {
                coded_error(CODE_GRAPH_SHAPE, "machine-graph-v1: an edge carries no to")
            })?;
            if !kinds.contains_key(from) || !kinds.contains_key(to) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!("machine-graph-v1: the edge {} -> {} names a node the graph does not declare", from, to),
                ));
            }
            if out_edges.contains_key(from) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!("machine-graph-v1: node {:?} has more than one outgoing edge — the v1 flow is a linear chain, branching is a schema divergence for the acceptance (ADR-0236 §3)", from),
                ));
            }
            out_edges.insert(from, to);
            *in_deg.entry(to).or_insert(0) += 1;
        }
        for (id, (kind, _)) in kinds.iter() {
            let inn = *in_deg.get(id).unwrap_or(&0);
            let out = usize::from(out_edges.contains_key(id));
            let (want_in, want_out) = match kind {
                Kind::Source => (0, 1),
                Kind::Pattern => (1, 1),
                Kind::Output => (1, 0),
            };
            if inn != want_in || out != want_out {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-v1: node {:?} has {} incoming / {} outgoing edges, the v1 chain wants {} / {} — the graph is not one linear source → steps → output chain",
                        id, inn, out, want_in, want_out
                    ),
                ));
            }
        }
        // Walk the chain: source → … → output must visit every pattern
        // exactly once (cycles and side chains break the degree contract,
        // this walk catches the disconnected rest).
        let mut order: Vec<Step> = Vec::new();
        let mut cursor = SOURCE_ID;
        loop {
            match out_edges.get(cursor) {
                Some(&next) => {
                    if next == OUTPUT_ID {
                        break;
                    }
                    let (kind, _) = kinds.get(next).copied().ok_or_else(|| {
                        coded_error(
                            CODE_GRAPH_SHAPE,
                            format!(
                                "machine-graph-v1: the chain reaches undeclared node {:?}",
                                next
                            ),
                        )
                    })?;
                    if kind != Kind::Pattern {
                        return Err(coded_error(
                            CODE_GRAPH_SHAPE,
                            format!("machine-graph-v1: the chain routes through {:?} which is not a pattern node", next),
                        ));
                    }
                    if let Some(pos) = order.iter().position(|s| s.id == next) {
                        return Err(coded_error(
                            CODE_GRAPH_SHAPE,
                            format!("machine-graph-v1: the chain revisits {:?} at position {} — a cycle, not a machine", next, pos),
                        ));
                    }
                    let step = steps
                        .iter()
                        .find(|s| s.id == next)
                        .cloned()
                        .ok_or_else(|| {
                            coded_error(
                                CODE_GRAPH_BODY,
                                format!(
                                    "machine-graph-v1: the chain step {:?} lost its body",
                                    next
                                ),
                            )
                        })?;
                    order.push(step);
                    cursor = next;
                }
                None => {
                    return Err(coded_error(
                        CODE_GRAPH_SHAPE,
                        format!(
                            "machine-graph-v1: the chain stops at {:?} without reaching {:?}",
                            cursor, OUTPUT_ID
                        ),
                    ))
                }
            }
        }
        if order.len() != steps.len() {
            let visited: Vec<&str> = order.iter().map(|s| s.id.as_str()).collect();
            let unreached: Vec<&str> = steps
                .iter()
                .map(|s| s.id.as_str())
                .filter(|id| !visited.contains(id))
                .collect();
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                format!(
                    "machine-graph-v1: {} pattern nodes declared but the source → output chain visits {} — disconnected: {:?}",
                    steps.len(),
                    order.len(),
                    unreached
                ),
            ));
        }

        Ok(MachineGraph {
            name,
            input_type,
            source_value,
            steps: order,
        })
    }
}

/// Emit the .mlog source: one `pattern` per step (the id IS the pattern
/// name, the body verbatim) + one `flow` wiring the linear pipeline.
pub fn emit(graph: &MachineGraph) -> String {
    let mut out = String::new();
    out.push_str(&format!(
        "// machine-graph-v1 export (graph_compile): flow {}, {} pattern steps\n",
        graph.name,
        graph.steps.len()
    ));
    for step in &graph.steps {
        out.push_str(&format!(
            "\npattern {}(input: String) -> String {{\n",
            step.id
        ));
        for line in step.body.lines() {
            if line.trim().is_empty() {
                out.push('\n');
            } else {
                out.push_str("  ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str("}\n");
    }
    out.push_str(&format!("\nflow {} {{\n", graph.name));
    out.push_str(&format!(
        "  input: String = \"{}\"",
        escape_mlog_string(&graph.source_value)
    ));
    for step in &graph.steps {
        out.push_str(&format!(" -> {}", step.id));
    }
    out.push_str(" -> output\n}\n");
    out
}

/// The export entry: the machine-graph JSON text → the .mlog source
/// text. The dialect dispatch (№1106, MX-007, ADR-0238) reads the
/// version field: `1.0.0` routes to the canvas path, everything else
/// goes through the core path (whose own version check stays the loud
/// `[GRAPH_VERSION]` — the №1065 pins unchanged).
pub fn graph_compile_text(spec_json: &str) -> Result<String, String> {
    let is_canvas = serde_json::from_str::<Json>(spec_json)
        .ok()
        .and_then(|root| {
            root.get("version")
                .and_then(Json::as_str)
                .map(|v| v == CANVAS_VERSION)
        })
        .unwrap_or(false);
    if is_canvas {
        CanvasGraph::from_json_str(spec_json).map(|graph| canvas_emit(&graph))
    } else {
        MachineGraph::from_json_str(spec_json).map(|graph| emit(&graph))
    }
}

/// Slice the span text out of the source. pest's `line_col` end position
/// is 1-based and EXCLUSIVE (it points past the last consumed char), so
/// the text is lines[end_line-1][..end_col-1] on the end line. Defensive
/// clamps everywhere — a span that overruns the source yields what is
/// there instead of panicking.
fn span_text(source: &str, span: &crate::ast::Span) -> String {
    let lines: Vec<&str> = source.split('\n').collect();
    let start_line = (span.start_line as usize).clamp(1, lines.len());
    let end_line = (span.end_line as usize).clamp(1, lines.len());
    let start_col = (span.start_col as usize).clamp(0, lines[start_line - 1].len());
    let end_col_excl = (span.end_col as usize)
        .saturating_sub(1)
        .clamp(0, lines[end_line - 1].len());
    if start_line == end_line {
        return lines[start_line - 1][start_col..end_col_excl].to_string();
    }
    let mut out = lines[start_line - 1][start_col..].to_string();
    for line in &lines[start_line..end_line - 1] {
        out.push('\n');
        out.push_str(line);
    }
    out.push('\n');
    out.push_str(&lines[end_line - 1][..end_col_excl]);
    out
}

/// Recover a pattern's verbatim body: the text between the decl's first
/// `{` and its last `}` (struct literals inside cannot out-brace the
/// declaration itself), dedented by the COMMON leading indent — the emit
/// indents the body lines to sit inside the declaration, and the
/// round-trip must return exactly what the graph carried. Empty-ish
/// bodies come back as "".
fn pattern_body_text(source: &str, decl: &crate::ast::PatternDecl) -> String {
    let text = span_text(source, &decl.span);
    let (open, close) = match (text.find('{'), text.rfind('}')) {
        (Some(o), Some(c)) if c > o => (o, c),
        _ => return String::new(),
    };
    let inner = &text[open + 1..close];
    let lines: Vec<&str> = inner.trim_matches('\n').split('\n').collect();
    let min_indent = lines
        .iter()
        .filter(|l| !l.trim().is_empty())
        .map(|l| l.len() - l.trim_start().len())
        .min()
        .unwrap_or(0);
    let dedented: Vec<String> = lines
        .iter()
        .map(|l| {
            if l.trim().is_empty() {
                String::new()
            } else {
                l[min_indent..].to_string()
            }
        })
        .collect();
    dedented.join("\n").trim().to_string()
}

/// The parse-back direction: .mlog source → machine-graph-v1 JSON. Runs
/// the REAL parser and rebuilds the graph from the declarations — the
/// round-trip test drives the language, not a comment echo.
pub fn graph_parse_text(mlog_source: &str) -> Result<String, String> {
    // The canvas dialect (№1106, ADR-0238) is marked by the emit header —
    // the dialect dispatch is loud and deterministic: a canvas file
    // without the header is a core-dialect file and follows the §2.2
    // rules unchanged.
    if mlog_source
        .lines()
        .next()
        .map(|l| l.contains(CANVAS_MARKER))
        .unwrap_or(false)
    {
        return canvas_parse_text(mlog_source);
    }
    let decls = crate::parser::parse(mlog_source)
        .map_err(|e| coded_error(CODE_GRAPH_PARSE, format!("the file does not parse: {}", e)))?;

    let mut flows: Vec<&crate::ast::FlowDecl> = Vec::new();
    let mut patterns: BTreeMap<&str, &crate::ast::PatternDecl> = BTreeMap::new();
    for d in &decls {
        match d {
            crate::ast::Declaration::Flow(f) => flows.push(f),
            crate::ast::Declaration::Pattern(p) if patterns.contains_key(p.name.as_str()) => {
                return Err(coded_error(
                    CODE_GRAPH_PARSE,
                    format!("the file declares the pattern {:?} twice", p.name),
                ));
            }
            crate::ast::Declaration::Pattern(p) => {
                patterns.insert(p.name.as_str(), p);
            }
            _ => {}
        }
    }
    if flows.len() != 1 {
        return Err(coded_error(
            CODE_GRAPH_PARSE,
            format!(
                "the file must carry exactly one flow, found {}",
                flows.len()
            ),
        ));
    }
    let flow = flows[0];

    // v1: String through, string-literal source.
    if flow.input_type != STRING_TYPE {
        return Err(coded_error(
            CODE_GRAPH_PARSE,
            format!(
                "the flow input type is {:?} — v1 machines pass {:?} through",
                flow.input_type, STRING_TYPE
            ),
        ));
    }
    let source_value = match &flow.source {
        crate::ast::Expr::StringLit { value, .. } => value.clone(),
        _ => {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                "the flow source is not a string literal — the v1 machine starts from one literal value",
            ))
        }
    };

    // Every pipeline step must be a declared pattern with the v1
    // signature; every declared pattern must ride the pipeline (an
    // orphan is a node the export would lose).
    let mut steps: Vec<Step> = Vec::new();
    for name in &flow.pipeline {
        let pat = patterns.get(name.as_str()).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "the flow step {:?} has no pattern declaration in the file",
                    name
                ),
            )
        })?;
        let params: Vec<(&str, &str)> = pat
            .params
            .iter()
            .map(|p| (p.name.as_str(), p.type_name.as_str()))
            .collect();
        if params != vec![("input", STRING_TYPE)] || pat.return_type != STRING_TYPE {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "the pattern {:?} has signature ({:?}) -> {:?} — the v1 machine pattern is (input: String) -> String",
                    name,
                    params.iter().map(|(n, t)| format!("{}: {}", n, t)).collect::<Vec<_>>(),
                    pat.return_type
                ),
            ));
        }
        let body = pattern_body_text(mlog_source, pat);
        if body.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_BODY,
                format!(
                    "the pattern {:?} recovered an empty body — the round-trip would lose the node",
                    name
                ),
            ));
        }
        steps.push(Step {
            id: name.clone(),
            body,
        });
    }
    for name in patterns.keys() {
        if !flow.pipeline.iter().any(|s| s == name) {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                format!("the pattern {:?} is declared but the flow never routes through it — an orphan node would be lost", name),
            ));
        }
    }
    if steps.is_empty() {
        return Err(coded_error(
            CODE_GRAPH_SHAPE,
            "the flow routes straight from source to output — not a v1 machine",
        ));
    }

    // Rebuild the document.
    let mut nodes = Vec::new();
    nodes.push(serde_json::json!({"id": SOURCE_ID, "kind": "source", "value": source_value, "type": STRING_TYPE}));
    let mut edges = Vec::new();
    let mut prev = SOURCE_ID.to_string();
    for step in &steps {
        nodes.push(serde_json::json!({"id": step.id, "kind": "pattern", "body": step.body}));
        edges.push(serde_json::json!({"from": prev, "to": step.id}));
        prev = step.id.clone();
    }
    nodes.push(serde_json::json!({"id": OUTPUT_ID, "kind": "output"}));
    edges.push(serde_json::json!({"from": prev, "to": OUTPUT_ID}));
    let doc = serde_json::json!({
        "version": GRAPH_VERSION,
        "name": flow.name,
        "input_type": flow.input_type,
        "nodes": nodes,
        "edges": edges,
    });
    serde_json::to_string(&doc).map_err(|e| {
        coded_error(
            CODE_GRAPH_PARSE,
            format!("the rebuilt graph does not serialize: {}", e),
        )
    })
}

// ── №1106 (MX-007, issue #2310): the canvas dialect of the machine-graph ──
//
// The owner's decision B («Металогос расширен», verbatim 2026-12-13,
// fixed by Стапель W17-004): Metalogos EXTENDS to the Stapel canvas
// schema — the canvas does not migrate. ADR-0238 extends ADR-0236 §2.2
// with the second dialect: the canvas machine (version "1.0.0") exports
// into the SAME pattern+flow .mlog forms, and the parse-back rebuilds
// the canvas document. Silently widening the core schema stays
// forbidden — the dialects are LOUDLY distinct (the version field on
// the way in, the emit header on the way back).
//
// The dialect contract (the naryad's acceptance points, decided here):
//
//   {
//     "version": "1.0.0",          // the canvas dialect tag
//     "id": "stapel-main",         // optional, editor-local (restored via the emit header)
//     "metadata": {...},           // optional, editor-local (restored via the emit header)
//     "name": "Main",              // the primary flow name (identifier; default "Main")
//     "input_type": "String",      // String | Int | Float | Bool (default String)
//     "input_value": "",           // the flow source literal (the typed default)
//     "nodes": [
//       {"id": "node-initializer", "type": "project_initializer",
//        "position": {"x": 120, "y": 240},
//        "data": {"config": {...}, "label": "...", "body": "return input"}}
//     ],
//     "edges": [
//       {"id": "edge-init-router", "source": "node-initializer", "target": "node-router"}
//     ]
//   }
//
// 1. THE ID RULE (the round-trip is structural, never an echo comment):
//    a canvas id is kebab-case `node-*` —
//    `^node-([a-z0-9]+(-[a-z0-9]+)*)$` — and the .mlog pattern name is
//    the SAME id with `-` → `_`. The mapping is reversible BECAUSE the
//    id alphabet forbids `_` and uppercase ([GRAPH_ID] names any other
//    id — a mangled id would be a lost id).
// 2. THE ROLE vocabulary is the closed W02-001 roster of nine roles; an
//    unknown role refuses ([GRAPH_SHAPE]) — the export refuses what it
//    does not understand (ADR-0236 §4). A new role lands through the
//    explicit registry transaction, never by a silent string.
// 3. THE BODY: a node carries `data.body` (the verbatim .mlog pattern
//    body) or exports as the DOCUMENTED pass-through (`return input`) —
//    never a silent invention. Either way the emitted body's first line
//    is the structural carrier of the editor-local fields:
//    `// canvas: {"config":…,"label":…,"position":…,"type":…}` — the
//    parse-back reads it back, so NOTHING the canvas document carries
//    is silently lost; the only honest loss is the edge id when the
//    emit header does not carry it (the header carries the original
//    map, so the round-trip restores even those).
// 4. THE TOPOLOGY: one entry (0 in-edges), one terminal (0 out-edges);
//    branching is legal — EVERY distinct entry→terminal path becomes
//    one flow (`<name>`, `<name>_2`, …) over the shared patterns
//    (fan-in nodes ride several flows); cycles, dangling islands and
//    multi-entry/multi-terminal machines refuse ([GRAPH_SHAPE]). The
//    path count is bounded (1024) — a bound is a named refusal, not a
//    hang.
// 5. `input_type ≠ String`: String | Int | Float | Bool — the flow
//    grammar is typed (`input: T = <literal>`), the pattern signature
//    is `(input: T) -> T`.

/// The canvas dialect tag (the Stapel canvas schema, W02-001 — the
/// owner's decision B, ADR-0238).
pub const CANVAS_VERSION: &str = "1.0.0";

/// The emit-header fragment that marks the canvas dialect on the way
/// back — the deterministic dialect dispatch for `graph_parse_text`.
pub const CANVAS_MARKER: &str = "machine-graph-canvas export (graph_compile)";

/// The closed canvas role roster (W02-001): the nine agent roles the
/// canvas schema declares.
pub const CANVAS_ROLES: &[&str] = &[
    "model_router",
    "memory_provider",
    "sandbox",
    "design_orchestrator",
    "pathologist",
    "tech_writer",
    "monetization_gate",
    "gtm_agent",
    "project_initializer",
];

/// The canvas input types: the flow grammar is typed, the pattern
/// signature is `(input: T) -> T`.
pub const CANVAS_INPUT_TYPES: &[&str] = &["String", "Int", "Float", "Bool"];

/// The named bound on the path count: a dense DAG branches into more
/// flows than the form can carry — a loud refusal, never a hang.
const CANVAS_PATH_CAP: usize = 1024;

/// One canvas node: the kebab id, the roster role, the editor-local
/// fields (position/config/label) and the optional machine body.
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasNode {
    pub id: String,
    pub role: String,
    pub position: Option<Json>,
    pub config: Option<Json>,
    pub label: Option<String>,
    /// `None` = the documented pass-through (`return input`); the
    /// parse-back omits the field in the rebuilt document when the body
    /// is exactly the pass-through — the round-trip does not fabricate
    /// a body that was not there.
    pub body: Option<String>,
}

/// The canvas machine: the typed entry, the nodes, the edge roster and
/// the enumerated entry→terminal paths (one flow per path).
#[derive(Debug, Clone, PartialEq)]
pub struct CanvasGraph {
    pub name: String,
    pub input_type: String,
    pub input_value: String,
    pub doc_id: Option<Json>,
    pub metadata: Option<Json>,
    /// The nodes in document order.
    pub nodes: Vec<CanvasNode>,
    /// The edge roster: (id, source, target) in document order.
    pub edges: Vec<(String, String, String)>,
    /// The entry→terminal paths, one flow each.
    pub flows: Vec<Vec<String>>,
}

/// The canvas id alphabet: kebab-case `node-*`, no `_`, no uppercase —
/// the property that makes the `-`↔`_` name mapping reversible.
fn is_canvas_id(s: &str) -> bool {
    match s.strip_prefix("node-") {
        Some(tail) if !tail.is_empty() => tail.split('-').all(|part| {
            !part.is_empty()
                && part
                    .chars()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
        }),
        _ => false,
    }
}

/// The reversible id mapping: the .mlog pattern name of a canvas node.
fn canvas_id_to_name(id: &str) -> String {
    id.replace('-', "_")
}

/// The inverse mapping (parse-back): the canvas id of a pattern name —
/// `None` when the name is not the canvas form (a loud refusal, never a
/// guess).
fn canvas_name_to_id(name: &str) -> Option<String> {
    let tail = name.strip_prefix("node_")?;
    if tail.is_empty() {
        return None;
    }
    let ok = tail.split('_').all(|part| {
        !part.is_empty()
            && part
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
    });
    if ok {
        Some(format!("node-{}", tail.replace('_', "-")))
    } else {
        None
    }
}

/// The typed default of the flow source literal.
fn canvas_default_value(input_type: &str) -> &'static str {
    match input_type {
        "Int" => "0",
        "Float" => "0.0",
        "Bool" => "false",
        _ => "",
    }
}

/// The flow source literal text: the quoted+escaped string form for
/// String, the validated raw text for the scalar types.
fn canvas_source_literal(input_type: &str, input_value: &str) -> String {
    match input_type {
        "String" => format!("\"{}\"", escape_mlog_string(input_value)),
        _ => input_value.to_string(),
    }
}

/// The structural carrier of the editor-local fields: the FIRST LINE of
/// every emitted canvas pattern body (compact JSON, sorted keys).
fn canvas_meta_json(node: &CanvasNode) -> String {
    let mut meta = serde_json::Map::new();
    meta.insert("type".to_string(), Json::String(node.role.clone()));
    if let Some(p) = &node.position {
        meta.insert("position".to_string(), p.clone());
    }
    if let Some(c) = &node.config {
        meta.insert("config".to_string(), c.clone());
    }
    if let Some(l) = &node.label {
        meta.insert("label".to_string(), Json::String(l.clone()));
    }
    Json::Object(meta).to_string()
}

/// Guard: the metadata that cannot ride the single-line header (control
/// characters would break the body line structure) refuses loudly.
fn canvas_json_line_guard(v: &Json, what: &str) -> Result<(), String> {
    let text = v.to_string();
    if text.chars().any(|c| c == '\n' || c == '\r') {
        return Err(coded_error(
            CODE_GRAPH_VALUE,
            format!(
                "machine-graph-canvas: {} carries a newline the single-line canvas header cannot hold — flatten it in the canvas editor",
                what
            ),
        ));
    }
    Ok(())
}

impl CanvasGraph {
    /// Parse the canvas document text — the canvas entry point behind
    /// the `graph_compile_text` dialect dispatch.
    pub fn from_json_str(text: &str) -> Result<Self, String> {
        let root: Json = serde_json::from_str(text).map_err(|e| {
            coded_error(
                CODE_GRAPH_SHAPE,
                format!(
                    "machine-graph-canvas: the document is not valid JSON: {}",
                    e
                ),
            )
        })?;
        let obj = expect_object(&root, "the document")?;
        CanvasGraph::from_json(obj)
    }

    /// Parse and validate the canvas document (version "1.0.0"). Every
    /// violation is a loud coded refusal naming the offending node/edge.
    pub fn from_json(obj: &serde_json::Map<String, Json>) -> Result<Self, String> {
        // 1. The machine name + the typed entry.
        let name = match str_field(obj, "name") {
            Some(n) if is_identifier(n) => n.to_string(),
            Some(other) => {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-canvas: the flow name {:?} is not a valid .mlog identifier",
                        other
                    ),
                ))
            }
            None => "Main".to_string(),
        };
        let input_type = match str_field(obj, "input_type") {
            Some(t) if CANVAS_INPUT_TYPES.contains(&t) => t.to_string(),
            Some(other) => {
                return Err(coded_error(
                    CODE_GRAPH_TYPE,
                    format!(
                        "machine-graph-canvas: input_type {:?} — the canvas machines pass String, Int, Float or Bool",
                        other
                    ),
                ))
            }
            None => STRING_TYPE.to_string(),
        };
        let input_value = match str_field(obj, "input_value") {
            Some(v) => {
                match input_type.as_str() {
                    "String" => {
                        if v.chars()
                            .any(|c| c == '\r' || (c.is_control() && c != '\n' && c != '\t'))
                        {
                            return Err(coded_error(
                                CODE_GRAPH_VALUE,
                                "machine-graph-canvas: the source value carries control characters the double-quoted literal cannot hold",
                            ));
                        }
                    }
                    "Int" => {
                        if v.parse::<i64>().is_err() {
                            return Err(coded_error(
                                CODE_GRAPH_VALUE,
                                format!(
                                    "machine-graph-canvas: input_value {:?} is not an Int literal",
                                    v
                                ),
                            ));
                        }
                    }
                    "Float" => {
                        if v.parse::<f64>().is_err() {
                            return Err(coded_error(
                                CODE_GRAPH_VALUE,
                                format!(
                                    "machine-graph-canvas: input_value {:?} is not a Float literal",
                                    v
                                ),
                            ));
                        }
                    }
                    _ => {
                        if v != "true" && v != "false" {
                            return Err(coded_error(
                                CODE_GRAPH_VALUE,
                                format!(
                                    "machine-graph-canvas: input_value {:?} is not a Bool literal",
                                    v
                                ),
                            ));
                        }
                    }
                }
                v.to_string()
            }
            None => canvas_default_value(&input_type).to_string(),
        };

        // 2. The editor-local document fields (restored via the emit
        // header — the round-trip loses nothing silently).
        let doc_id = obj.get("id").cloned().filter(|v| !v.is_null());
        let metadata = obj.get("metadata").cloned().filter(|v| !v.is_null());
        if let Some(m) = &metadata {
            canvas_json_line_guard(m, "metadata")?;
        }

        // 3. The nodes: the kebab id contract + the closed role roster.
        let nodes_json = obj.get("nodes").and_then(|v| v.as_array()).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-canvas: nodes must be a JSON array",
            )
        })?;
        if nodes_json.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-canvas: the node list is empty",
            ));
        }
        let mut nodes: Vec<CanvasNode> = Vec::new();
        let mut seen: BTreeMap<&str, ()> = BTreeMap::new();
        for node in nodes_json {
            let nobj = expect_object(node, "a node")?;
            let id = str_field(nobj, "id").ok_or_else(|| {
                coded_error(CODE_GRAPH_ID, "machine-graph-canvas: a node carries no id")
            })?;
            if !is_canvas_id(id) {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-canvas: node id {:?} is not the canvas form node-* (kebab-case, lowercase, no underscores) — the id → pattern-name mapping must stay reversible",
                        id
                    ),
                ));
            }
            if seen.contains_key(id) {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-canvas: the node id {:?} is declared twice — an ambiguous id is a lost id",
                        id
                    ),
                ));
            }
            seen.insert(id, ());
            let role = str_field(nobj, "type").ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-canvas: node {:?} carries no type (the canvas role)",
                        id
                    ),
                )
            })?;
            if !CANVAS_ROLES.contains(&role) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-canvas: node {:?} has type {:?} — the canvas roster is closed (W02-001): {:?}; a new role lands through the registry transaction",
                        id, role, CANVAS_ROLES
                    ),
                ));
            }
            let position = nobj.get("position").cloned().filter(|v| !v.is_null());
            if let Some(p) = &position {
                canvas_json_line_guard(p, "the position")?;
            }
            let data = nobj.get("data").and_then(|v| v.as_object());
            let config = data
                .and_then(|d| d.get("config"))
                .cloned()
                .filter(|v| !v.is_null());
            if let Some(c) = &config {
                canvas_json_line_guard(c, "the config")?;
            }
            let label = data
                .and_then(|d| str_field(d, "label"))
                .map(|l| l.to_string());
            let body = match data.and_then(|d| str_field(d, "body")) {
                Some(b) if !b.trim().is_empty() => Some(b.to_string()),
                Some(_) => {
                    return Err(coded_error(
                        CODE_GRAPH_BODY,
                        format!(
                            "machine-graph-canvas: node {:?} carries an empty body — a stub would be invented",
                            id
                        ),
                    ))
                }
                None => None,
            };
            nodes.push(CanvasNode {
                id: id.to_string(),
                role: role.to_string(),
                position,
                config,
                label,
                body,
            });
        }

        // 4. The edges: the id/source/target contract.
        let edges_json = obj.get("edges").and_then(|v| v.as_array()).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-canvas: edges must be a JSON array",
            )
        })?;
        let mut edges: Vec<(String, String, String)> = Vec::new();
        let mut edge_ids: BTreeMap<&str, ()> = BTreeMap::new();
        let mut pairs: BTreeMap<(&str, &str), ()> = BTreeMap::new();
        for e in edges_json {
            let eobj = expect_object(e, "an edge")?;
            let id = str_field(eobj, "id").ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_SHAPE,
                    "machine-graph-canvas: an edge carries no id",
                )
            })?;
            if edge_ids.contains_key(id) {
                return Err(coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-canvas: the edge id {:?} is declared twice",
                        id
                    ),
                ));
            }
            edge_ids.insert(id, ());
            let source = str_field(eobj, "source").ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_SHAPE,
                    "machine-graph-canvas: an edge carries no source",
                )
            })?;
            let target = str_field(eobj, "target").ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_SHAPE,
                    "machine-graph-canvas: an edge carries no target",
                )
            })?;
            if !seen.contains_key(source) || !seen.contains_key(target) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-canvas: the edge {} -> {} names a node the graph does not declare",
                        source, target
                    ),
                ));
            }
            if pairs.contains_key(&(source, target)) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-canvas: the edge {} -> {} is declared twice — a parallel edge is the same wire",
                        source, target
                    ),
                ));
            }
            pairs.insert((source, target), ());
            edges.push((id.to_string(), source.to_string(), target.to_string()));
        }

        // 5. The topology: one entry; every terminal (a node with no
        // outgoing edges) ends one path; no islands, no cycles; every
        // distinct entry→terminal path becomes a flow.
        let ids: Vec<&str> = nodes.iter().map(|n| n.id.as_str()).collect();
        let mut out_adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        let mut in_deg: BTreeMap<&str, usize> = BTreeMap::new();
        for (_, source, target) in &edges {
            out_adj
                .entry(source.as_str())
                .or_default()
                .push(target.as_str());
            *in_deg.entry(target.as_str()).or_insert(0) += 1;
        }
        let entries: Vec<&str> = ids
            .iter()
            .copied()
            .filter(|id| in_deg.get(*id).copied().unwrap_or(0) == 0)
            .collect();
        if entries.len() != 1 {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                format!(
                    "machine-graph-canvas: the machine must have exactly one entry node (0 incoming edges), found {:?}",
                    entries
                ),
            ));
        }
        let terminals: Vec<&str> = ids
            .iter()
            .copied()
            .filter(|id| out_adj.get(*id).is_none_or(|v| v.is_empty()))
            .collect();
        if terminals.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-canvas: the machine has no terminal node (every node carries an outgoing edge) — a cycle, not a machine",
            ));
        }
        let entry = entries[0];
        // forward + backward reachability: no dangling islands.
        let mut forward: BTreeMap<&str, ()> = BTreeMap::new();
        let mut stack = vec![entry];
        while let Some(cur) = stack.pop() {
            if forward.insert(cur, ()).is_some() {
                continue;
            }
            if let Some(nexts) = out_adj.get(cur) {
                for n in nexts {
                    stack.push(n);
                }
            }
        }
        let mut backward: BTreeMap<&str, ()> = BTreeMap::new();
        let mut rev_adj: BTreeMap<&str, Vec<&str>> = BTreeMap::new();
        for (_, source, target) in &edges {
            rev_adj
                .entry(target.as_str())
                .or_default()
                .push(source.as_str());
        }
        stack = terminals.clone();
        while let Some(cur) = stack.pop() {
            if backward.insert(cur, ()).is_some() {
                continue;
            }
            if let Some(prevs) = rev_adj.get(cur) {
                for p in prevs {
                    stack.push(p);
                }
            }
        }
        for id in &ids {
            if !forward.contains_key(id) || !backward.contains_key(id) {
                return Err(coded_error(
                    CODE_GRAPH_SHAPE,
                    format!(
                        "machine-graph-canvas: node {:?} is a dangling island — it does not lie on any entry → terminal path",
                        id
                    ),
                ));
            }
        }
        // the path enumeration: DFS with the path-local revisit as the
        // cycle detector; a path COMPLETES at any terminal (a node with
        // no outgoing edges — the canvas fan-out is legal).
        let mut flows: Vec<Vec<String>> = Vec::new();
        let mut path: Vec<&str> = vec![entry];
        let mut stack: Vec<(&str, usize)> = vec![(entry, 0)];
        let mut next_index: BTreeMap<&str, usize> = BTreeMap::new();
        while let Some((cur, _)) = stack.last().copied() {
            let nexts = out_adj.get(cur).cloned().unwrap_or_default();
            if nexts.is_empty() {
                flows.push(path.iter().map(|s| s.to_string()).collect());
                if flows.len() > CANVAS_PATH_CAP {
                    return Err(coded_error(
                        CODE_GRAPH_SHAPE,
                        format!(
                            "machine-graph-canvas: the graph branches into more than {} entry → terminal paths — the flow form cannot carry it; simplify the canvas",
                            CANVAS_PATH_CAP
                        ),
                    ));
                }
                path.pop();
                stack.pop();
                continue;
            }
            let i = next_index.entry(cur).or_insert(0);
            if *i < nexts.len() {
                let next = nexts[*i];
                *i += 1;
                if path.contains(&next) {
                    return Err(coded_error(
                        CODE_GRAPH_SHAPE,
                        format!(
                            "machine-graph-canvas: the path revisits {:?} — a cycle, not a machine",
                            next
                        ),
                    ));
                }
                path.push(next);
                stack.push((next, 0));
            } else {
                next_index.remove(cur);
                path.pop();
                stack.pop();
            }
        }
        // the canonical path order: the flow names (Main, Main_2, …)
        // must not depend on the document's edge order — the round-trip
        // is stable (compile(parse(compile(doc))) == compile(doc)).
        flows.sort();
        if flows.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                format!(
                    "machine-graph-canvas: no entry → terminal path exists from {:?}",
                    entry
                ),
            ));
        }

        Ok(CanvasGraph {
            name,
            input_type,
            input_value,
            doc_id,
            metadata,
            nodes,
            edges,
            flows,
        })
    }
}

/// Emit the canvas machine: one `pattern` per node (the kebab id as the
/// snake pattern name, the body = the canvas header line + the machine
/// body or the documented pass-through) + one `flow` per path. The
/// FIRST LINE carries the dialect marker and the editor-local document
/// fields (id/metadata/edge ids) — the parse-back restores them.
pub fn canvas_emit(graph: &CanvasGraph) -> String {
    let mut header = serde_json::Map::new();
    header.insert("paths".to_string(), Json::Number(graph.flows.len().into()));
    let mut edge_map = serde_json::Map::new();
    for (id, source, target) in &graph.edges {
        edge_map.insert(id.clone(), serde_json::json!([source, target]));
    }
    header.insert("edges".to_string(), Json::Object(edge_map));
    if let Some(id) = &graph.doc_id {
        header.insert("id".to_string(), id.clone());
    }
    if let Some(m) = &graph.metadata {
        header.insert("metadata".to_string(), m.clone());
    }
    let mut out = format!("// {} doc={}\n", CANVAS_MARKER, Json::Object(header));
    // the canonical pattern order (sorted by id): the emitted text must
    // not depend on the document's node order — the round-trip is stable
    let mut ordered: Vec<&CanvasNode> = graph.nodes.iter().collect();
    ordered.sort_by(|a, b| a.id.cmp(&b.id));
    for node in ordered {
        out.push_str(&format!(
            "\npattern {}(input: {}) -> {} {{\n",
            canvas_id_to_name(&node.id),
            graph.input_type,
            graph.input_type
        ));
        let body = format!(
            "// canvas: {}\n{}",
            canvas_meta_json(node),
            node.body.as_deref().unwrap_or("return input")
        );
        for line in body.lines() {
            if line.trim().is_empty() {
                out.push('\n');
            } else {
                out.push_str("  ");
                out.push_str(line);
                out.push('\n');
            }
        }
        out.push_str("}\n");
    }
    for (i, path) in graph.flows.iter().enumerate() {
        let flow_name = if i == 0 {
            graph.name.clone()
        } else {
            format!("{}_{}", graph.name, i + 1)
        };
        out.push_str(&format!("\nflow {} {{\n", flow_name));
        out.push_str(&format!(
            "  input: {} = {}",
            graph.input_type,
            canvas_source_literal(&graph.input_type, &graph.input_value)
        ));
        for step in path {
            out.push_str(&format!(" -> {}", canvas_id_to_name(step)));
        }
        out.push_str(" -> output\n}\n");
    }
    out
}

/// The canvas parse-back: the marked .mlog source → the canvas document.
/// Runs the REAL parser; the pattern names invert to the canvas ids; the
/// bodies carry the editor-local fields back.
fn canvas_parse_text(mlog_source: &str) -> Result<String, String> {
    // 1. The emit header: the document extras.
    let first = mlog_source.lines().next().unwrap_or("");
    let prefix = format!("// {} doc=", CANVAS_MARKER);
    let header_json = first.strip_prefix(&prefix).ok_or_else(|| {
        coded_error(
            CODE_GRAPH_PARSE,
            "machine-graph-canvas: the export header is missing or malformed",
        )
    })?;
    let header: Json = serde_json::from_str(header_json).map_err(|e| {
        coded_error(
            CODE_GRAPH_PARSE,
            format!(
                "machine-graph-canvas: the export header does not parse: {}",
                e
            ),
        )
    })?;
    let mut header_edge_ids: BTreeMap<(String, String), String> = BTreeMap::new();
    if let Some(map) = header.get("edges").and_then(|v| v.as_object()) {
        for (id, pair) in map {
            if let Some(pair) = pair.as_array() {
                if pair.len() == 2 {
                    if let (Some(s), Some(t)) = (pair[0].as_str(), pair[1].as_str()) {
                        header_edge_ids.insert((s.to_string(), t.to_string()), id.clone());
                    }
                }
            }
        }
    }
    let doc_id = header.get("id").cloned().filter(|v| !v.is_null());
    let metadata = header.get("metadata").cloned().filter(|v| !v.is_null());

    // 2. The REAL parser.
    let decls = crate::parser::parse(mlog_source)
        .map_err(|e| coded_error(CODE_GRAPH_PARSE, format!("the file does not parse: {}", e)))?;
    let mut flows: Vec<&crate::ast::FlowDecl> = Vec::new();
    let mut patterns: BTreeMap<&str, &crate::ast::PatternDecl> = BTreeMap::new();
    for d in &decls {
        match d {
            crate::ast::Declaration::Flow(f) => flows.push(f),
            crate::ast::Declaration::Pattern(p) if patterns.contains_key(p.name.as_str()) => {
                return Err(coded_error(
                    CODE_GRAPH_PARSE,
                    format!("the file declares the pattern {:?} twice", p.name),
                ));
            }
            crate::ast::Declaration::Pattern(p) => {
                patterns.insert(p.name.as_str(), p);
            }
            _ => {}
        }
    }
    if flows.is_empty() {
        return Err(coded_error(
            CODE_GRAPH_PARSE,
            "machine-graph-canvas: the file carries no flow — the export always wires at least one path",
        ));
    }
    let input_type = flows[0].input_type.clone();
    if !CANVAS_INPUT_TYPES.contains(&input_type.as_str()) {
        return Err(coded_error(
            CODE_GRAPH_PARSE,
            format!(
                "machine-graph-canvas: the flow input type is {:?} — the canvas machines pass String, Int, Float or Bool",
                input_type
            ),
        ));
    }
    for f in &flows {
        if f.input_type != input_type {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the flows disagree on the input type ({:?} vs {:?}) — one machine, one entry type",
                    input_type, f.input_type
                ),
            ));
        }
    }
    let input_value = match &flows[0].source {
        crate::ast::Expr::StringLit { value, .. } => value.clone(),
        // the scalar literals reconstruct from the VALUE, not the span —
        // the Int literal carries no reliable span in the flow source
        // rule (the №1106 battery pinned the empty round-trip)
        crate::ast::Expr::FloatLit { value, .. } => format!("{}", value),
        crate::ast::Expr::BoolLit { value, .. } => value.to_string(),
        // the non-literal sources are outside the dialect (a loud refusal,
        // never a guess — the exhaustive tail, no wildcard)
        crate::ast::Expr::Ident { .. }
        | crate::ast::Expr::FieldAccess { .. }
        | crate::ast::Expr::FnCall { .. }
        | crate::ast::Expr::QualifiedCall { .. }
        | crate::ast::Expr::BinaryOp { .. }
        | crate::ast::Expr::IfElse { .. }
        | crate::ast::Expr::List { .. }
        | crate::ast::Expr::IndexAccess { .. }
        | crate::ast::Expr::StructLit { .. }
        | crate::ast::Expr::BlockIfElse { .. }
        | crate::ast::Expr::MatchExpr { .. }
        | crate::ast::Expr::Try { .. }
        | crate::ast::Expr::HandleSource { .. }
        | crate::ast::Expr::ProvBind { .. } => {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                "machine-graph-canvas: the flow source is not a literal — the canvas machine starts from one literal value",
            ))
        }
    };

    // 3. The patterns: the reversible names, the signature, the canvas
    // header + the machine body.
    let mut nodes: Vec<CanvasNode> = Vec::new();
    for (name, pat) in &patterns {
        let id = canvas_name_to_id(name).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_ID,
                format!(
                    "machine-graph-canvas: the pattern name {:?} is not the canvas form node_* — the id mapping is only the kebab ↔ snake pair",
                    name
                ),
            )
        })?;
        let params: Vec<(&str, &str)> = pat
            .params
            .iter()
            .map(|p| (p.name.as_str(), p.type_name.as_str()))
            .collect();
        if params != vec![("input", input_type.as_str())] || pat.return_type != input_type {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the pattern {:?} has signature ({:?}) -> {:?} — the canvas pattern is (input: {}) -> {}",
                    name,
                    params.iter().map(|(n, t)| format!("{}: {}", n, t)).collect::<Vec<_>>(),
                    pat.return_type,
                    input_type,
                    input_type
                ),
            ));
        }
        let body = pattern_body_text(mlog_source, pat);
        let mut lines = body.lines();
        let header_line = lines.next().unwrap_or("");
        let meta_json = header_line.strip_prefix("// canvas: ").ok_or_else(|| {
            coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the pattern {:?} lost its canvas header — the round-trip cannot restore the editor fields",
                    name
                ),
            )
        })?;
        let meta: Json = serde_json::from_str(meta_json).map_err(|e| {
            coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the canvas header of {:?} does not parse: {}",
                    name, e
                ),
            )
        })?;
        let role = meta.get("type").and_then(Json::as_str).ok_or_else(|| {
            coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the canvas header of {:?} carries no type",
                    name
                ),
            )
        })?;
        if !CANVAS_ROLES.contains(&role) {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                format!(
                    "machine-graph-canvas: the pattern {:?} carries role {:?} — the canvas roster is closed (W02-001)",
                    name, role
                ),
            ));
        }
        let machine_body = lines.collect::<Vec<&str>>().join("\n").trim().to_string();
        let node_body = if machine_body == "return input" {
            None
        } else if machine_body.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_BODY,
                format!(
                    "machine-graph-canvas: the pattern {:?} recovered an empty body — the round-trip would lose the node",
                    name
                ),
            ));
        } else {
            Some(machine_body)
        };
        nodes.push(CanvasNode {
            id,
            role: role.to_string(),
            position: meta.get("position").cloned().filter(|v| !v.is_null()),
            config: meta.get("config").cloned().filter(|v| !v.is_null()),
            label: meta
                .get("label")
                .and_then(Json::as_str)
                .map(|s| s.to_string()),
            body: node_body,
        });
    }

    // 4. The flows → the edge roster (the union over the paths).
    let mut edges: Vec<(String, String, String)> = Vec::new();
    let mut seen_pairs: BTreeMap<(String, String), ()> = BTreeMap::new();
    for f in &flows {
        if f.pipeline.is_empty() {
            return Err(coded_error(
                CODE_GRAPH_SHAPE,
                "machine-graph-canvas: the flow routes straight from source to output — not a machine",
            ));
        }
        let mut prev: Option<String> = None;
        for step in &f.pipeline {
            let id = canvas_name_to_id(step).ok_or_else(|| {
                coded_error(
                    CODE_GRAPH_ID,
                    format!(
                        "machine-graph-canvas: the flow step {:?} is not the canvas form node_*",
                        step
                    ),
                )
            })?;
            if !patterns.contains_key(step.as_str()) {
                return Err(coded_error(
                    CODE_GRAPH_PARSE,
                    format!(
                        "machine-graph-canvas: the flow step {:?} has no pattern declaration in the file",
                        step
                    ),
                ));
            }
            if let Some(p) = &prev {
                if seen_pairs.insert((p.clone(), id.clone()), ()).is_none() {
                    let edge_id = header_edge_ids
                        .get(&(p.clone(), id.clone()))
                        .cloned()
                        .unwrap_or_else(|| format!("edge-{}-{}", p, id));
                    edges.push((edge_id, p.clone(), id.clone()));
                }
            }
            prev = Some(id);
        }
    }
    // every declared pattern must ride some flow (an orphan is a node
    // the rebuild would lose).
    for name in patterns.keys() {
        let rides = flows.iter().any(|f| f.pipeline.iter().any(|s| s == name));
        if !rides {
            return Err(coded_error(
                CODE_GRAPH_PARSE,
                format!(
                    "machine-graph-canvas: the pattern {:?} is declared but no flow routes through it — an orphan node would be lost",
                    name
                ),
            ));
        }
    }

    // 5. The rebuilt document (the same sorted-key shape the canvas
    // editor writes).
    let mut doc = serde_json::Map::new();
    doc.insert(
        "version".to_string(),
        Json::String(CANVAS_VERSION.to_string()),
    );
    if let Some(id) = &doc_id {
        doc.insert("id".to_string(), id.clone());
    }
    if let Some(m) = &metadata {
        doc.insert("metadata".to_string(), m.clone());
    }
    doc.insert("name".to_string(), Json::String(flows[0].name.clone()));
    doc.insert("input_type".to_string(), Json::String(input_type));
    doc.insert("input_value".to_string(), Json::String(input_value));
    let nodes_json: Vec<Json> = nodes
        .iter()
        .map(|n| {
            let mut nobj = serde_json::Map::new();
            nobj.insert("id".to_string(), Json::String(n.id.clone()));
            nobj.insert("type".to_string(), Json::String(n.role.clone()));
            if let Some(p) = &n.position {
                nobj.insert("position".to_string(), p.clone());
            }
            let mut data = serde_json::Map::new();
            if let Some(c) = &n.config {
                data.insert("config".to_string(), c.clone());
            }
            if let Some(l) = &n.label {
                data.insert("label".to_string(), Json::String(l.clone()));
            }
            if let Some(b) = &n.body {
                data.insert("body".to_string(), Json::String(b.clone()));
            }
            nobj.insert("data".to_string(), Json::Object(data));
            Json::Object(nobj)
        })
        .collect();
    doc.insert("nodes".to_string(), Json::Array(nodes_json));
    let edges_json: Vec<Json> = edges
        .iter()
        .map(|(id, source, target)| {
            serde_json::json!({"id": id, "source": source, "target": target})
        })
        .collect();
    doc.insert("edges".to_string(), Json::Array(edges_json));
    serde_json::to_string(&Json::Object(doc)).map_err(|e| {
        coded_error(
            CODE_GRAPH_PARSE,
            format!("the rebuilt graph does not serialize: {}", e),
        )
    })
}
