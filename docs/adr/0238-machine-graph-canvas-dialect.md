# ADR-0238: the machine-graph canvas dialect — the Stapel schema extension

**Status:** Proposed (executed within naryad №1106, MX-007 out-of-queue, P1 — the status flips to Accepted at the owner's acceptance, as with ADR-0235/ADR-0236)
**Date:** 2026-12-14
**Naryad:** №1106 (issue #2310)
**Depends on:** ADR-0236 (the machine-graph-v1 export), ADR-0201 (the strategy plan), the Stapel METALOGOS_EXTENSIONS.md task MX-007 (W16-004, fixed W17-004)
**Extends:** ADR-0236 — §2.2 stays verbatim; this ADR adds the second dialect. Supersedes nothing.
**Owner decisions:** the owner's decision **B «Металогос расширен»** (verbatim 2026-12-13, fixed by Стапель W17-004): Metalogos EXTENDS to the Stapel canvas schema (branching, non-linear flows, `input_type ≠ String`) — the canvas does not migrate. The §5 acceptance points of the extension were decided on the naryad's execution (the issue's «точки приёмки на исполнении»); each is recorded here and pinned by the contract tests (`tests/naryad_1106_machine_graph_canvas.rs`).

## 1. Context

The core dialect (ADR-0236 §2.2, `machine-graph-v1`) speaks the minimal
reading of «узлы → patterns/flows, рёбра → поток данных»: canonical
terminals, identifier node ids, ONE linear chain. The REAL Stapel
canvas documents speak a different dialect (the fact-base of №1106,
verified against the live instance `docs/machine-graph.json`, Stapel
sha `6110989f900b`): `version: "1.0.0"`, node ids `node-*` (kebab —
not .mlog identifiers), nodes typed by the NINE agent roles with
`position`/`data.{config,label}` and NO machine bodies, edges
`id`/`source`/`target` (id-carrying), branching allowed, the top-level
`id`/`metadata` document fields. The instance rejects on the core
path with `[GRAPH_VERSION]` + `[GRAPH_ID]` — and per ADR-0236 §4 the
export refuses what it does not understand, silently widening the
schema is forbidden: the divergence could only be reconciled by the
owner's decision. The decision landed (B): Metalogos extends.

## 2. Decision — the dialect dispatch is loud on both directions

- **On the way in**, the SAME entry points
  (`graph_compile_text` / the `graph_compile` builtin / the CLI
  `mlog graph compile`) dispatch on the `version` field:
  `machine-graph-v1` → the core path (§2.2 of ADR-0236, unchanged
  byte-for-byte), `1.0.0` → the canvas path (this ADR), anything else →
  `[GRAPH_VERSION]` (the message names both dialects it speaks).
- **On the way back**, `graph_parse_text` dispatches on the emit
  header: the canvas emit's FIRST line is
  `// machine-graph-canvas export (graph_compile): doc={…}` — the
  structural carrier of the editor-local document fields (`id`,
  `metadata`, the original edge-id map, the path count). A canvas file
  without the header is a core-dialect file and follows the §2.2
  rules; a hand-edited canvas-marked file whose patterns lost their
  canvas headers refuses (`[GRAPH_PARSE]`).

No new builtin: the registry, the grammar, the goldens and the №1065
surfaces (the CLI subcommands, the MCP tool file) are untouched — the
same three surfaces speak two dialects.

## 3. The dialect contract

```json
{
  "version": "1.0.0",
  "id": "stapel-mvp",
  "metadata": {"project_name": "Stapel", …},
  "name": "Main",                // optional; the primary flow name (an .mlog identifier)
  "input_type": "String",        // optional; String | Int | Float | Bool
  "input_value": "",             // optional; the flow source literal (the typed default)
  "nodes": [
    {"id": "node-initializer", "type": "project_initializer",
     "position": {"x": 0, "y": 0},
     "data": {"label": "Инициализатор среды", "config": {"repo": "github", "sandbox": "docker"},
              "body": "return input"}}
  ],
  "edges": [
    {"id": "edge-init-router", "source": "node-initializer", "target": "node-router"}
  ]
}
```

The five numbered rules (each is §5 acceptance point):

1. **The id rule** — §5.1.
2. **The role roster** — §5.2.
3. **The body and the structural carrier** — §5.3.
4. **The topology** — §4.
5. **The typed entry** — §5.5.

## 4. The canvas topology: one entry, one terminal, every path is a flow

The machine must have exactly one ENTRY node (0 incoming edges) and
one TERMINAL node (0 outgoing edges); every node must lie on some
entry→terminal path (forward + backward reachability — a dangling
island refuses, `[GRAPH_SHAPE]`); cycles refuse (`[GRAPH_SHAPE]`
naming the revisited node). **Branching is legal**: every DISTINCT
entry→terminal path becomes one flow — `<name>` for the first,
`<name>_2`, `<name>_3`, … for the rest — over the shared patterns
(a fan-in node rides several flows; patterns are declared once).
The path count is bounded at 1024 — exceeding it is the loud
`[GRAPH_SHAPE]` «simplify the canvas», never a hang. The flow grammar
stays linear — the branch structure lives in the flow SET, which the
parse-back reconstructs as the union of the flows' chains.

## 5. The acceptance points (decided on the execution)

### 5.1 The id rule: the reversible kebab ↔ snake pair

A canvas id is kebab-case `node-*` — `^node-([a-z0-9]+(-[a-z0-9]+)*)$`
— and the .mlog pattern name is the SAME id with `-` → `_`
(`node-initializer` → `node_initializer`). The mapping is reversible
BECAUSE the id alphabet forbids `_` and uppercase: any other id
refuses (`[GRAPH_ID]` names it) — a mangled id would be a lost id.
The round-trip preserves EVERY node id structurally, not by an echo
comment.

### 5.2 The role roster: the closed W02-001 vocabulary

The node `type` is one of the NINE canvas roles (`model_router`,
`memory_provider`, `sandbox`, `design_orchestrator`, `pathologist`,
`tech_writer`, `monetization_gate`, `gtm_agent`,
`project_initializer`); an unknown role refuses (`[GRAPH_SHAPE]`
naming it and the roster) — the export refuses what it does not
understand (ADR-0236 §4). A new role lands through the explicit
registry transaction (the roster is a named constant, `CANVAS_ROLES`),
never by a silent string.

### 5.3 The body: `data.body` or the documented pass-through — never a silent invention

A canvas node carries `data.body` (the verbatim .mlog pattern body —
the canvas owns its editor; the export does not translate a canvas
DSL) or exports as the DOCUMENTED pass-through `return input`. The
choice is deterministic and VISIBLE: every emitted canvas pattern
body's first line is the structural carrier of the editor-local node
fields — `// canvas: {"config":…,"label":…,"position":…,"type":…}`
(compact JSON, sorted keys) — and the parse-back reads it back. The
rebuilt document restores `type`, `position`, `data.config`,
`data.label` exactly, and carries `data.body` ONLY when the machine
body is not exactly the pass-through (the round-trip does not
fabricate a field that was not there). The metadata that cannot ride
the single-line header (a newline in the JSON) refuses loudly
(`[GRAPH_VALUE]`).

### 5.4 The edge ids: carried by the emit header

The edge id has no .mlog slot (the flow syntax carries no edge
identity), so the emit header carries the original edge-id map and the
parse-back restores it. An edge id missing from the header (a
hand-edited file) rebuilds with the deterministic derived id
`edge-<source>-<target>` — the loss is deterministic and visible, not
a silent corruption. Duplicate edge ids and parallel duplicate edges
refuse (`[GRAPH_ID]` / `[GRAPH_SHAPE]`).

### 5.5 The typed entry: String | Int | Float | Bool

The flow grammar is typed (`input: T = <literal>` — `type_name` is an
IDENT), so the canvas machines pass `String`, `Int`, `Float` or `Bool`
through: the pattern signature is `(input: T) -> T` and the flow
source literal is the typed default (`""`, `0`, `0.0`, `false`) or the
document's `input_value` (validated per type; a mismatch refuses
`[GRAPH_VALUE]`). The parse-back pins the same set on every flow (the
flows disagreeing on the input type refuse `[GRAPH_PARSE]`).

## 6. Consequences

- **No new registry row, no grammar change, no golden change** — the
  same Pure transform speaks two dialects; the №1065 tests stay green
  without changes (the core path is untouched; a v1 golden round-trip
  is pinned again in the №1106 battery).
- The round-trip contract of the canvas dialect is FULL on the
  machine + editor fields: version, id, metadata, name, input_type,
  input_value, node ids, roles, positions, configs, labels, bodies
  (or their documented absence), edges WITH their original ids. The
  rebuilt node order is the sorted-id order (BTreeMap) — deterministic
  and documented; the editor's display order is presentation, not
  machine state.
- The stable-form check (`compile(parse(compile(doc))) ==
  compile(doc)`) is the pinned round-trip identity: the rebuilt
  document re-compiles to the SAME .mlog text.
- The Stapel W16-005 intake (the release intake by SHA256, the canvas
  unchanged) closes at the release that carries this naryad — the
  battery pins the LIVE instance document (sha `6110989f900b`) as the
  intake fixture.
- The risk-review posture: no new builtin, no sink, no source, no
  clearance change — the export path stays reversible and
  label-inert (the №1065 posture, unchanged).
