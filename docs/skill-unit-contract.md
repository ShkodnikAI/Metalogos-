# The Skill-Unit Contract (naryad №1074, wave AN-1, issue #2242)

A **skill unit** is the LLM-consumable document the host loads into the
model context by the decision of a `skill_index` (ADR-0058). The unit
is ONE markdown file, `<name>.md`, where `<name>` is EXACTLY the
identifier the `skill_index` declaration uses (the tier lists and the
`when_matches` rules both resolve through that name — №1073's
`skill_index_verify` joins `<corpus_dir>/<name>.md` in the read
sandbox, the №131/№252/№455 posture).

The contract exists so that BOTH consumers of a unit can rely on its
shape:

- the **host** — which resolves the unit by name and needs a stable
  identity (the h1) and a machine-checkable structure (the sections);
- the **agent** — which reads the unit as context and needs the
  "For the agent" section: the assumptions, the inputs, the outputs
  and the failure modes spelled out in the project's own vocabulary
  (the loud-refusal form of ADR-0198, the coded errors of ADR-0169),
  not as goodwill prose.

This is the project's counterpart of the external R57 reference (the
CLI-Anything SKILL.md format: frontmatter + command groups + a
mandatory "For AI Agents" section): the contract for the agent is a
REQUIRED part of the documentation, checked by the verifier — not a
stylistic suggestion.

## 1. The file

- Path: `<corpus_dir>/<name>.md`. The name MUST satisfy the
  verifier's safe-name alphabet (alphanumeric, `_`, `-`; no path
  separators, no `..`, no leading dot — the `[SKILLV_NAME]` refusal).
- The h1 header (the first line of the form `# ...`) MUST be the
  skill name, exactly. The h1 is the unit's identity: a name that
  diverges from the file name is a warning in the verifier report
  (the host resolves by the FILE name, the agent sees the H1 — a
  mismatch is how drift starts).
- No machine frontmatter in the MVP. YAML frontmatter is an owner
  decision for a future revision (the decision is recorded in the
  issue #2242 acceptance list); until then a unit is pure markdown.

## 2. The required sections

Two sections are REQUIRED. The verifier looks for an h2 header (a
line of the form `## ...`) whose title matches one of the accepted
forms below, case-insensitively, surrounding whitespace ignored.

| Section | Canonical header (ru) | Accepted alias (en) | Content |
| --- | --- | --- | --- |
| Description | Описание | `Description` | 2–3 sentences: what the unit gives the agent, when to load it. |
| For the agent | Для агента | `For the agent` | Assumptions, inputs, outputs, failure modes — the ADR-0198/ADR-0169 vocabulary: the loud refusals, the coded errors, the side-effect statement. |

The language of the BODY of a unit is the unit author's choice; the
HEADER forms above are the contract (both the Russian canonical and
the English alias are accepted — the bilingual header list is the
recorded owner-acceptance default of №1074). The repository units
below use the English aliases: the docs-language gate of the repo
(tests/docs_language_lint.rs, the owner directive of 2026-09-17)
is EN-only for the committed .md files, and growing its allowlist
requires an owner decision (AGENTS.md §3). A unit that lives OUTSIDE
the repository tree (a Stapel corpus, a future MX-006 registry
entry) is free to use the Russian canonical headers — the verifier
accepts both forms by construction.

Everything else in the file is the unit's body — the actual context
the agent is loaded with (the playbook, the commands, the examples).
The body is unconstrained.

## 3. The template

```markdown
# <skill_name>

## Description

<2-3 sentences: what the unit gives the agent and when to load it.>

## For the agent

- Assumptions: <what the agent may take as given>.
- Inputs: <what the agent passes in>.
- Outputs: <what the agent gets back; the types ride the REFERENCE.md
  vocabulary>.
- Failure modes: <the loud refusal and the codes — ADR-0198/ADR-0169>;
  side effects: <yes/no and which>.

<The unit body: the context itself — the playbook, the commands,
the examples.>
```

## 4. The verifier integration (№1073 + №1074)

`skill_index_verify(corpus_dir)` checks the contract of every
RESOLVED unit (a unit that fails to resolve is already the
`[SKILLV_MISSING]` refusal — the contract check sees only files it
actually read):

- the report field `contract` carries ONE line per resolved unit —
  `"<name>: ok"` or `"<name>: missing [description, for-the-agent]"`
  (the missing list is ordered: description, for-the-agent, h1; the
  verifier SPELLS the missing items with the Russian canonical names
  — the report wording is stable, not a unit requirement);
- every contract violation is ALSO a warning in the `warnings` list
  (the permissive MVP form): a missing section, an h1/name mismatch;
- the check NEVER refuses in the MVP: an existing corpus that
  predates the contract degrades to warnings, not to a broken
  program. A strict mode (the `[SKILLV_CONTRACT]` typed refusal) is
  the recorded owner-acceptance question of issue #2242 — introduce
  it only with an owner decision, the same way the №1073 strict form
  was introduced.

The examples in `examples/skills/` follow this contract and pass
`skill_index_verify` with `contract` all-ok (see
`tests/naryad_1074_skill_contract.rs` — both lanes).

## 5. Scope and honesty

- The contract is a DOCUMENT contract: it binds the units in this
  repository (the examples, the test fixtures) from №1074 on. Units
  of the Stapel host and the future MX-006 registry adopt it when
  their owners decide (issue #2242, the acceptance list).
- The verifier's contract check is textual (h2 headers): it proves
  the SHAPE, not the QUALITY of the sections. An empty section
  header line still passes — the honest boundary, named here and not
  hidden.
- LIM-SKU-1: the header matching is case-insensitive on the accepted
  forms only; a unit written in another language's headers degrades
  to warnings, never to a silent skip of the contract.
