# Use of Generative AI in Metalogos Development

This document describes, in general terms, how generative AI (GenAI) tools have
been used in the development of Metalogos, in accordance with our commitment to
transparency.

## Summary

Metalogos has been developed using a structured, contract-first workflow in
which an AI coding assistant (Claude, by Anthropic) is used substantively for
writing implementation code, tests, and documentation, under the direction and
review of the project owner (Siarhei Lakhanski). The owner defines scope,
architecture decisions, and acceptance criteria; the AI assistant implements
against those criteria; every change is verified against real compiled code
and a continuous integration pipeline before being merged, not accepted on
the AI's own claim of correctness.

## How GenAI is used

- **Code generation**: a substantial portion of the Rust implementation,
  `.mlog` example programs, and test suites has been written by the AI
  assistant, working from written task specifications ("naryads") that
  define the contract (a minimal example program plus its expected output),
  the scope of what should and should not be touched, and any relevant
  architectural precedent to follow.
- **Architecture decisions**: significant design decisions (type system
  choices, security model, module boundaries) are documented as Architecture
  Decision Records (ADRs) in `docs/adr/`, including decisions the project
  chose not to pursue and why. Semantic decisions require this documented
  prior-art-and-alternatives process before implementation; purely mechanical
  extensions of existing patterns do not.
- **Verification**: every change is independently checked against the actual
  compiled code, the real continuous integration results, and the stated
  task contract before being merged — not accepted based on the AI's own
  report of what it did. This verification step has caught and required
  correction of real defects (see the project's `CHANGELOG.md` and the
  naryad history in `docs/adr/` for concrete examples where AI-produced work
  was found incomplete or incorrect and was fixed before being accepted).
- **Documentation and translation**: project documentation, including this
  file, has been drafted with AI assistance and reviewed by the project
  owner.

## What is not done

- Generated code, documentation, or other artifacts are not merged into the
  project without human review and without passing the project's automated
  test suite and security audit checks.
- The AI assistant does not have unsupervised write access to the public
  repository; changes are proposed, tested, and merged by the project owner
  or under the owner's explicit direction.

## Going forward

For work carried out after this disclosure is published, commits that
substantially consist of AI-generated code will identify the model used in
the commit message.

The operational rule (№1054, АУД-6 — the external audit F-6; "substantially"
is defined here, not left to taste):

- **The threshold.** A change is *substantially AI* when the AI executor
  authored ≥ 50% of its substantive lines (non-blank, non-punctuation
  content lines of the diff — code, docs, fixtures alike). In this
  repository's process the executor writes the whole naryad change, so in
  practice every naryad commit is substantially AI.
- **The format.** The commit subject carries the model tag
  `[model:<id>]` — the identifier the executor names for itself, e.g.
  `Naryad №1054 (…) [model:glm-5.3-flash]`. The tag rides the SUBJECT, not
  the body, so `git log --format=%s` surfaces it.
- **The enforcement.** The `ai-model-subject-gate` blocking CI job
  (`scripts/ci/ai_model_subject_gate.py`) refuses any naryad-form commit
  subject in the PR range without the tag; the `--self-test` inverted case
  (a naked naryad subject on a throwaway repo must fail) is the canary —
  the gate can go red, else the gate is dead (the №976 form).
- **The start of the rule.** The first substantially-AI commit after this
  naryad's landing carries the tag; this naryad's own commit does already.

## Licensing

The project owner takes responsibility for ensuring that AI-assisted output
does not reproduce copyrighted or license-incompatible material, and that all
project code remains correctly licensed under Metalogos's stated open source
licenses (MIT/Apache-2.0).
