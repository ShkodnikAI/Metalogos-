# core_skill_a

## Description

The deconstruction playbook: take the task apart, name the moving
parts, order them by dependency, and write the plan back as a list.

## For the agent

- Assumptions: the agent already holds the full task text.
- Inputs: the task text (String). Outputs: the ordered subtask list.
- Failure modes: the loud refusal on an unreadable task — no silent
  partial results (ADR-0198); the coded errors ride ADR-0169.
  Side-effects: none.

## Body

Roughly two hundred characters so the chars/4 token estimate lands
near the fifty-token mark for the budget battery: name the verbs,
order the dependencies, write the plan back.
