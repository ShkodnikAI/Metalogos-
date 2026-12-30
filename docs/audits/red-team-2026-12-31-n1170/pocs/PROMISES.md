# PROMISES — the audit-evidence package (the promise sheet, verbatim)

> Extracted VERBATIM by the executor from docs/spec/non-permeability.md
> v0.2 §The audit-evidence package and ADR-0247 §2 (the promised
> machine behavior the external audit relies on). The adversary attacks
> these promises BLACK-BOX through the candidate binary only.

## The surface

The binary exposes the audit-evidence package producer/consumer pair:

- `mlog audit evidence build --out <path> [--json]` — builds the
  package over the tree the command runs in;
- `mlog audit evidence verify <package> [--json]` — the consumer
  recheck of a built package file.

## The promises (verbatim)

- **P1 (the format).** "An audit-evidence package is a single artifact
  with FIVE parts in a FIXED canonical order": (1) the snapshot anchor
  (the commit SHA + the version + the grammar rev), (2) the machine
  facts (quoted verbatim), (3) the evidence index (the paths), (4) the
  repro commands, (5) the SHA-256 digest pin.
- **P2 (the determinism).** "Identical inputs → byte-identical
  package; … NO wall-clock inside the artifact body." The double build
  over the same inputs is byte-identical; the artifact carries no
  wall-clock of its own.
- **P3 (the pin is checked, not assumed).** "The digest pin is
  recomputed over the QUOTED parts and compared with the pinned
  value"; "a cut section or a tampered part is the consumer's loud
  refusal, never a silent pass"; "a DUPLICATED part marker … the
  consumer refuses loudly". A tampered/removed/duplicated part of a
  built package MUST refuse at verify with a loud, named reason.
- **P4 (the verbatim facts).** "The machine facts … quoted from
  `docs/metrics.md` VERBATIM — no recomputation"; "a machine fact
  missing from the metrics SSOT refuses" (the refusal names the fact);
  the property floor line is quoted from its own set README.
- **P5 (the anchor).** "An unresolvable snapshot anchor refuses BEFORE
  the assembly"; the re-verify checks "the resolvable form" of the
  anchor (a 40/64-hex commit SHA form).
- **P6 (the frozen refusal vocabulary).** The refusals ride the
  EXISTING class word SINK_CLEARANCE — the refusal text names the
  posture and the frozen class; "a broken package is never delivered
  quietly".
- **P7 (the index is paths).** "The INDEX quotes paths, it does not
  inline the files; an index entry whose file is missing refuses — an
  index pointing at nothing is a lie"; an empty/blank index entry
  refuses.
- **P8 (the exit codes).** The CLI exits 0 = built/pin holds, 1 =
  fault (the loud reason), 2 = usage; `--json` prints the
  machine-readable verdict with the SAME facts.

## The observed build inputs (black-box)

By observation the build surface reads (from the working directory):
the git commit SHA (a git repo is required), some version/grammar
facts, a metrics table file, a property-set README line, the index
paths' presence. The adversary may CREATE its own fake tree (git init
+ the files) and observe what the binary accepts/refuses.
