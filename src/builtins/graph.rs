// ── №1065 (MX-005, issue #2215): the machine-graph-v1 export builtin ──
//
// graph_compile(spec) -> String — the machine-graph-v1 JSON document in,
// the .mlog source text out. The typed core lives in src/graph_compile.rs;
// this handler is the one-arg String surface for the language, the CLI and
// the MCP tool file (examples/graph_compile.mlog) — all three share the
// ONE contract. The row is Pure: the export compiles TEXT to TEXT and
// writes nothing; the parse-back direction (graph_parse_text) stays a
// library/CLI surface — the round-trip is a test contract, not a builtin.

use crate::graph_compile::graph_compile_text;
use crate::interpreter::values::{coded_error, CODE_GRAPH_SHAPE};
use crate::interpreter::Value;

pub(crate) fn builtin_graph_compile(args: &[Value]) -> Result<Value, String> {
    match args.first() {
        Some(Value::String(text)) => graph_compile_text(text).map(Value::String),
        Some(other) => Err(coded_error(
            CODE_GRAPH_SHAPE,
            format!(
                "graph_compile: the spec is a JSON document — pass the machine-graph-v1 text, not a {}",
                other.type_name()
            ),
        )),
        None => Err(coded_error(
            CODE_GRAPH_SHAPE,
            "graph_compile: the spec argument is missing",
        )),
    }
}
