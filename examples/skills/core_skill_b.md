# core_skill_b

## Description

The synthesis playbook: merge the drafted parts into one answer,
reconcile the conflicts between them, and attach the reasoning trace
at the end. A tier-1 base unit — loaded always, unconditionally.

## For the agent

- Assumptions: the parts are already prepared (for example by the
  core_skill_a unit) and the conflict spots are marked.
- Inputs: the parts list (List<String>).
- Outputs: the final answer with the reasoning trace (String, the
  trace as a separate block at the bottom).
- Failure modes: an irreconcilable conflict is the loud refusal with
  the conflicting pairs listed — no selective silencing (ADR-0198);
  the codes ride the ADR-0169 dictionary. Side effects: none.

## Body

The synthesis steps: (1) group the parts by theme; (2) formulate one
conclusion sentence per group; (3) check the conclusions against each
other — a conflicting pair goes into the refusal in full; (4) assemble
the result: the conclusions in group order, then the "Trace" heading
and the step-by-step reasoning.
