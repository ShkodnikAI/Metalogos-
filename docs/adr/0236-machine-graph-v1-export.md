# ADR-0236: the machine-graph-v1 export — the canvas graph to .mlog flows

**Status:** Proposed (executed within naryad №1065, gh#2215, MX-005 out-of-queue, P1 — the status flips to Accepted at the owner's acceptance, as with ADR-0235)
**Date:** 2026-12-09
**Naryad:** №1065 (issue #2215)
**Depends on:** ADR-0168 (the MCP server — a tool IS an `.mlog` method; the shipped tool file carries the MCP surface), ADR-0169 (the loud coded refusals classify in `try`), the flow grammar (`Declaration::Flow`, `Instruction::FlowPipeline`)
**Supersedes:** none
**Owner decisions:** none in the naryad — «Не содержит» per the issue; the SCHEMA (§2) is the acceptance proposal because the canvas spec artifact (W05-003) is not in this repository: the divergences reconcile at the acceptance, silently widening the schema is forbidden by the task.

## 1. Context

The Стапель canvas builds a machine as a graph and asks Metalogos to export it into the language (the METALOGOS_EXTENSIONS.md task MX-005): «узлы → patterns/flows, рёбра → поток данных», the result compiles green with `mlog check`. Flows are native to the compiler (`Declaration::Flow`, `Instruction::FlowPipeline`/`FlowExec`), but nothing spoke machine-graph-v1 — 0 occurrences on main before №1065.

The v1 flow pipeline is ONE linear chain of `->` steps (`input: T = <literal> -> Step1 -> … -> output`); the flow syntax has no name slot for the source and the output terminals, and a pattern is addressed by its declaration name. The export must therefore decide where the graph's identity LIVES in the generated text — the task's round-trip contract («graph→mlog→graph сохраняет id узлов») turns that decision into a correctness requirement, not a formatting choice.

## 2. Decision (the acceptance proposal)

### 2.1 The export is a Pure text transform over one library module

`src/graph_compile.rs` is the single implementation; the builtin `graph_compile(spec) -> String` (category `graph`, tier `stable`, Pure per №316), the CLI `mlog graph compile|parse` and the MCP tool file `examples/graph_compile.mlog` are the three surfaces over the ONE contract. Nothing compiles and nothing executes on the way in; the export writes nothing.

### 2.2 The v1 schema

```json
{
  "version": "machine-graph-v1",
  "name": "Main",
  "input_type": "String",
  "nodes": [
    {"id": "source", "kind": "source", "value": "text", "type": "String"},
    {"id": "step1", "kind": "pattern", "body": "return upper(input)"},
    {"id": "output", "kind": "output"}
  ],
  "edges": [
    {"from": "source", "to": "step1"},
    {"from": "step1", "to": "output"}
  ]
}
```

- The node kinds: `source` (the flow's source literal), `pattern` (one pipeline step; `body` is the verbatim pattern body — REQUIRED, the export never invents an identity stub), `output` (the flow terminator).
- The v1 machines pass `String` through; the generated pattern signature is fixed `(input: String) -> String`.
- `version` is EXACT (`[GRAPH_VERSION]`); `name`/`input_type` default to `Main`/`String`.

### 2.3 The identity mapping (the round-trip guarantee)

The round-trip graph → mlog → graph preserves EVERY node id **structurally, not by an echo comment**:

1. **A pattern node's id IS its pattern name.** The id must already be a valid .mlog identifier — anything else is refused (`[GRAPH_ID]` names the id), never mangled; ids are unique.
2. **The terminals are canonical** (`source` / `output`): the flow syntax has no name slot for them, so a custom terminal id would be silently LOST — v1 refuses it instead.
3. **The parse-back runs the REAL parser** (`graph_parse_text`): it reads the `FlowDecl` + the pattern declarations, slices each body verbatim from the source spans and rebuilds the document — graph → mlog → graph is the identity on the library types (the negative test pins it: an orphan pattern, a multi-flow file, a wrong signature, an undeclared step each refuse `[GRAPH_PARSE]`).

### 2.4 The v1 topology: one linear chain

The edges must form ONE linear chain source → steps… → output. The degree contract (source 0-in/1-out, pattern 1-in/1-out, output 1-in/0-out) plus the chain walk refuse branching fan-out, dangling islands and cycles with the loud `[GRAPH_SHAPE]` naming the node — a branch is a refusal, never a silent flatten into a wrong pipeline.

## 3. What is explicitly deferred (the divergences for the acceptance)

- **Branching machines** (fan-out/fan-in): the v1 flow grammar is linear; a canvas machine with branches needs either multiple flows, branch_defs or a dataflow extension — a schema divergence to reconcile with W05-003, not something the export guesses at.
- **Non-identifier / non-ASCII ids**, custom terminal ids, multi-typed machines (`input_type ≠ String`), non-literal sources: all refuse today; each is one acceptance decision.
- **The pattern body vocabulary**: the body is the verbatim .mlog text — the canvas owns its editor; the export does not translate a canvas DSL.

## 4. Consequences

- The registry grows by ONE Pure row (574 → 575); the typed-share records and the metrics move with it (the machine sources re-run).
- The export path is reversible and label-inert: no sink, no clearance change, no new source — the risk-review item 10 before/after is the one added Pure row.
- `mcp_server.rs` stays untouched: the MCP surface is the shipped tool file (ADR-0168; the №1062/№1063 precedent) — a server-native graph tool would be an island beside the language.
- If the canvas schema (W05-003) diverges from §2.2, the acceptance widens THIS ADR first (the owner's verdict), then the code — the export refuses what it does not understand.
