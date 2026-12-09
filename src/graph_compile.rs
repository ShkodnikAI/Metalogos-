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

/// The export entry: machine-graph-v1 JSON text → .mlog source text.
pub fn graph_compile_text(spec_json: &str) -> Result<String, String> {
    MachineGraph::from_json_str(spec_json).map(|graph| emit(&graph))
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
