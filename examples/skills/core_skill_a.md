# core_skill_a

## Description

The deconstruction playbook: take the task apart, name the moving
parts, order them by dependency, and write the plan back as a list.
A tier-1 base unit — loaded always, unconditionally.

## For the agent

- Assumptions: the agent already holds the full task text.
- Inputs: the task text (String).
- Outputs: the ordered subtask list (List<String>).
- Failure modes: an empty or unreadable task is the loud refusal with
  the explanation — no silent partial results (ADR-0198); the coded
  errors ride the ADR-0169 dictionary. Side effects: none.

## Body

The deconstruction steps: (1) list the task's verbs — each verb claims
a step; (2) for every pair of steps ask which one the other consumes
as input — that is the order; (3) return the steps as a list in
execution order, one sentence per step.
