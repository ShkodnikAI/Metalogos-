# core_skill_b

## Description

The synthesis playbook: merge the drafted parts, reconcile the
conflicts, and produce the final answer with the reasoning trace
attached at the bottom of the document.

## For the agent

- Assumptions: the parts are already drafted and conflict-marked.
- Inputs: the parts list. Outputs: the final answer plus the trace.
- Failure modes: the loud refusal on an irreconcilable conflict
  (ADR-0198); the coded errors ride ADR-0169. Side-effects: none.

## Body

Group the parts by theme, one conclusion sentence per group, then the
reasoning trace at the bottom of the document.
