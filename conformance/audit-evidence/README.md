# conformance/audit-evidence — the N2 conformance set of niche C9

**The spec under test:** [docs/spec/non-permeability.md](../../docs/spec/non-permeability.md)
— the niche-C9 Proposed standard, format v0.2 (2026-12-30) §The
audit-evidence package (ADR-0247): the deterministic, digest-pinned
evidence package for the external audit — the five parts in the fixed
canonical order, the determinism contract, the fail-closed refusals.
**The set version:** v1 — **19 cases** (11 positive/boundary in
`cases/`, 8 negative in `negative/`). The counter is ONLY-UP: a case
is added, never removed or merged away; a shrink is a red (the runner
asserts the recorded floor). **The producer under test:** the №1169
surfaces — the CLI `mlog audit evidence build|verify` over the live
tree (the ONE library routine `src/audit_evidence.rs` sits behind both
verbs; the battery cannot observe a drift between them).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not
a unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the build over the live tree
  (the OFFLINE producer, the №415 posture — the tree IS the fixture:
  the snapshot anchor resolves from `git rev-parse HEAD`, the SSOTs
  ride the checkout), the double-build BYTE-IDENTITY (the ADR-0247
  §2.2 determinism contract; the keyed double build is byte-identical
  too — the ed25519 signature is deterministic by construction), the
  consumer recheck happy path, the five-part canonical order (the
  section markers in the fixed order — parts 1–4, then the pin, then
  the honest signature marking), the VERBATIM quotes (every fact row
  in the package is a byte-for-byte line of its own SSOT —
  `docs/metrics.md` for the metrics rows, `conformance/property/
  README.md` for the property floor), the anchor equals the live
  `git rev-parse HEAD`, the 64-hex digest pin form, the honest
  unsigned marking (no `METALOGOS_ATTEST_KEY` → `signature: unsigned`
  and NO bundle file beside — the №1134 posture), the keyed companion
  bundle (a FIXED TEST seed → the bundle rides beside the package, the
  subject IS the package digest pin, the ed25519 algorithm named), the
  verify verdict carrying the machine counts (5 fact rows, 4 repro
  commands) and the idempotent re-verify.

- **Negative** (`negative/*.yaml`): every one MUST refuse —
  the tampered fact byte (the pin recomputed over the quoted parts
  diverges — `DIGEST PIN diverges`), the cut repro-commands section
  (the exact-once structural gate), the emptied evidence-index section
  (`EMPTY`), the broken snapshot anchor (the non-hex form),
  the DUPLICATED section (a smuggled section copy rides OUTSIDE the
  quoted blocks — the pin alone cannot see it, so the exact-once
  structural gate refuses it before the pin is consulted), the unknown
  producer flag (clap, exit ≠ 0 — №1060/№284), the malformed signing
  key (the loud refusal, never a silent fallback — №1134), the
  unanchored build outside a resolvable snapshot (`does not resolve` —
  an unanchored package is not evidence, ADR-0247 §2.3).

## The honest boundary (recorded, not silenced)

The battery checks the FORMAT and the producer's fail-closed behavior.
It does NOT check the substantive correctness of the quoted facts:
that a metric row says what it says is the burden of the generators
and the CI gates (gate_033–046 — the №735 discipline: a fact rides
with its checker). The battery only pins that the package QUOTES the
SSOTs verbatim (case 005) and that the pin recomputes over the quoted
parts — the package is evidence MATERIAL, not a verdict (ADR-0247 §5).

## The runner

`tests/conformance_audit-evidence.rs` — the ops dictionary drives the
real `mlog` binary (the on-demand `cargo build -p metalogos-server
--bin mlog` form; the workspace-wide CI jobs have the binary prebuilt).
The keyed case uses a FIXED TEST seed (a fixture, not a secret — the
keys never live in the repository).
