# Vertical Profiles — the Typed Configuration of Limits and Mandatory Contours (niche C13)

**Status: Proposed standard — ниша C13, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the vertical profile — a typed configuration of limits and
mandatory contours that composes the Phase-8 niche machinery over an
industry vertical — plus the fail-closed consumption contract, the
append-only registry, and the legal-shield boundary the verticals
operate under. The machine content is live on main: the kernel
(`src/vertical.rs`, 563 lines — `VerticalId`, `VerticalContour`,
`VerticalProfile`, `vertical_verdict`; ADR-0220 §4), the machine fact
VERTICAL_PROFILES 12/12 (2 profiles × 6 mandatory contour anchors —
the explicit roster `scripts/ci/gate_045_goals.txt`, the floor 12
only-up; №921), the institutional contour
([ADR-0219](../adr/0219-institutional-contour-legal-shield.md) —
INSTITUTIONAL_READY 12/12, `scripts/ci/gate_044_goals.txt`, №918), the
pin `tests/naryad_921_vertical_profiles.rs`, and the readiness report
`docs/audits/verticals-readiness-2026-11.md` (№922). The ADR record is
[ADR-0220](../adr/0220-vertical-profiles.md).

This page REFERENCES the frozen contracts, it never redefines them:
the profile NEVER widens a right (ADR-0203 stays the rights SSOT),
never adds a second egress gate (ADR-0207 stays the egress SSOT),
never touches the frozen refusal vocabulary (№385 — the profile pins
its GENERATION, it does not restate it), and never re-derives a
contour module (the six parents are consumed by reference —
ADR-0220 §3).

## The profile object — the typed carrier of the vertical's limits

The profile is a TYPED CONFIGURATION OF LIMITS AND MANDATORY CONTOURS
— never a certification, never legal advice, never a regulator's
acceptance (the C10 frame, ADR-0209 §5 quoted in ADR-0220 §5). The
Rust shape is `VerticalProfile` (`src/vertical.rs:168`):

| Field | Meaning | Anchor |
|---|---|---|
| `id` | the typed identity: `payments` \| `public-sector` (two verticals by R38(5)) | `VerticalId` (vertical.rs:60) |
| `mandatory_contours` | ALWAYS the full six — a profile without the FULL six does not construct (the fail-closed constructor №879/№888) | `VerticalProfile::new` |
| `contour_anchor_literals` | the profile-scoped anchor literals (the gate_045 roster needles), verified against the canonical derivation AT CONSTRUCTION — a drifted literal refuses there | `canonical_anchor()` |
| `refusal_vocabulary_version` | the version-pin of contour (6): the vocabulary GENERATION the profile is attested against (non-empty is mandatory) | vertical.rs |
| `carrier_digest` | hex(SHA-256) over the canonical serialization of (id, the six anchors, the vocabulary version) — the G5/№828 self-describing pin | `derive_digest()` |

## The six mandatory contours — the extension is BY REFERENCE

The lattice-and-sink extension of a vertical arrives through the six
REFERENCED contour modules — never through a profile-local
vocabulary:

| # | Contour | The parent (consumed by reference) | The machine fact |
|---|---|---|---|
| 1 | `jurisdiction-coverage` | the JurisdictionMatrix package (ADR-0209 — the strictest-wins rules over the egress) | the policy-pack lane (C10) |
| 2 | `human-oversight-approval` | the typed approval mandate (ADR-0205 — the fail-closed gate on the human-oversight carriers) | APPROVAL_COVERAGE (gate_036) |
| 3 | `decision-trace-verify` | the replay/forensic ledger (ADR-0210) | REPLAY_MATCH (№894) |
| 4 | `taint-floor` | the taint saturation lane (ADR-0217 — the fuzz_taint_triples baseline) | TAINT_GENERATOR_SPACE (№906) |
| 5 | `license-class` | the license-typed model layer (ADR-0202) | LICENSED_FLOOR (№841) |
| 6 | `refusal-vocabulary-pin` | the frozen №385 dictionary — the VERSION-PIN | the frozen 14-word parity (№854) |

**What this means for labels and sinks, honestly.** A profile adds NO
label and NO sink of its own: the jurisdiction contour carries the
profile's egress rules (the deny>limit>allow resolution of ADR-0209),
the oversight contour demands the human mandate on the irreversible
carriers, the taint floor pins the saturation baseline, and the
license contour types the backend weights — the lattice and the sink
classification themselves stay the language's SSOT surfaces
(`semantic.rs` label lattice, the №316 classification). A
profile-scoped label/sink vocabulary is **ABSENT — вне спеки v0.1**
(verified: no label/sink surface in `src/vertical.rs`); extending the
lattice with per-vertical labels would be a semantics-change naryad
with the owner's gate, never a profile field.

## The registry — append-only, two verticals

The registry is append-only (`vertical_registry()`,
`src/vertical.rs:342`): today `payments` and `public-sector` — the
12-element roster (2 × 6 CHECKED anchors, the gate_045 form). Adding
a profile is an explicit registry transaction with the floor update
in the same PR (the №845 form; the floor is only-up — a lowering is
an OWNER decision, №776). `medicine` is BACKLOG until the PHI
expertise exists (R38(5)) — an owner decision, honestly named by the
`parse` refusal text itself (`src/vertical.rs:77`).

## The consumption contract — fail-closed, no default attach

A package declares a vertical EXPLICITLY in its manifest —
`mlog.toml [vertical]` with `id` + `digest` (the №910 `[registry]`
shape: the pin lives in the declaring package's manifest, never in a
side channel). The verdict `vertical_verdict()`
(`src/vertical.rs:383`) rides AFTER the №911 integrity pass (a
tampered package refuses as INTEGRITY first — the vertical verdict is
a configuration check over an already-integral package), and every
divergence refuses BEFORE any effect, NAMED:

| Violation | Verdict | Anchor |
|---|---|---|
| the declared `id` is not in the registry | `vertical: unknown vertical id '<s>'` — no fuzzy match, no default | `VerticalId::parse` (vertical.rs:77), `UNKNOWN_ID` (:363) |
| the declared `digest` ≠ the registry profile's carrier-digest pin | `vertical: vertical digest pin mismatch` — the package was attested against a different profile generation | `DIGEST_MISMATCH` (:364) |
| a mandatory contour is not verifiable | `vertical: mandatory contour not verifiable` | `CONTOUR_UNVERIFIED` (:365) |
| no `[vertical]` declaration | ZERO behavioral mutations — the «no default attach» negative control: nothing attaches, not «the closest match», not a default | `tests/naryad_921_vertical_profiles.rs` |

A silent skip is impossible: there is no code path where a declared
vertical «passes loosely» — the verdict is all-or-refuse. The tamper
traps of the machine (№921): a removed profile → red; the contours
emptied → red; a broken digest pin → the consumption test red; a
hand-edited GENERATED row → the double `--check` diverges; the
removal of the `VERTICAL_PROFILES :=` literal from ADR-0220 → red
(the №916 mutation contract).

## The legal shield — the contour the verticals operate UNDER

The vertical packages operate UNDER the institutional contour
([ADR-0219](../adr/0219-institutional-contour-legal-shield.md),
consumed by reference; INSTITUTIONAL_READY 12/12 — the 12-item roster
of TRADEMARK.md / SUCCESSION.md / GOVERNANCE.md anchors,
`gate_044`, №918). The shield has three parts: the trademark policy
(the permitted/forbidden use, the anti-endorsement rule: a modified
build is not Metalogos without an explicit mark), the succession
protocol (the written authority for a bus-factor event — consuming
maintainers.md №471 and CODEOWNERS by reference), and the
neutral-structure frame (a FRAME OF CRITERIA — not a legal entity,
not a jurisdiction choice).

**The boundary this spec inherits and does not restate:** the
documents are NOT the owner's acts — the trademark FILING, the
neutral-structure INCORPORATION, the banking and the partner contacts
live outside the repository and are never opened as naryads
(ADR-0219 §2, the R38(9) contour). This spec does not launch any
vertical and gives no legal conclusion; the vertical activation is
triggered by the OWNER (the N1–N5 protocol: the mechanics first, the
launch is the owner's act).

## Vocabulary

- **vertical profile** — the typed configuration of limits and
  mandatory contours over an industry vertical (`VerticalProfile`).
- **contour** — a mandatory, by-reference anchor onto a Phase-8
  niche module with its own machine fact (the six above).
- **carrier digest** — the SHA-256 over the canonical serialization
  of the profile's fields; the package's `[vertical] digest` pin is
  compared against it byte-for-byte.
- **version-pin (the refusal vocabulary generation)** — the named
  generation of the frozen №385 vocabulary the profile is attested
  against.
- **no default attach** — the absence of the `[vertical]` declaration
  attaches nothing; the undeclared path is byte-identical.
- **institutional contour** — the ADR-0219 legal-shield record
  (trademark + succession + neutral-structure frame) the verticals
  operate under.
- **documents ≠ the owner's acts** — the repo↔owner boundary: the
  filings, the incorporation and the banking live outside the
  repository and outside the naryad protocol.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the payment vertical's contour set (the egress rules, the oversight, the trace) | PCI DSS (the payment-card-industry control dictionary) | the REFERENCE DICTIONARY only: the contours CARRY machine-checkable limits over the same concern areas; NO PCI-conformance claim of any kind — the certification is an owner act, outside the repo |
| vertical applications of an AI management system | ISO/IEC 42001 (the sectoral-application dictionary) | the dictionary of «the same system, industry-scoped limits»; the profile is the typed form, not a certificate |
| the jurisdiction contour | the ADR-0209 policy-pack spec (C10) and the GDPR/152-ФЗ/CPRA seed rules | the profile composes the jurisdiction matrix by reference; the norms mapping lives in C10, not restated here |
| the legal shield | the trademark-licensing practice, the succession/continuity planning | ADR-0219's three parts are the machine-checked repo face; the legal acts themselves are the owner's, outside |
| the fail-closed consumption | the №911 integrity-gate ordering (ADR-0218) | the verdict rides AFTER integrity — the same discipline, not a second gate |

## Honest limits

- **Not a certification, not legal advice, not a regulator's
  acceptance.** The C10 frame carries verbatim (ADR-0220 §5): the
  profile is a typed configuration of limits; a regulator's
  acceptance or a PCI certificate is an owner act outside the repo.
- **The trigger is the owner's.** The verticals switch on by the
  owner's trigger — this spec fixes the MECHANICS, never the launch
  (the plan's own rule; the N3 ready-made profile packages —
  installable into a foreign project — live behind the same
  protocol).
- **No profile-scoped labels or sinks on main.** The extension is
  by-reference composition over the language's SSOT lattice/classification
  surfaces; a per-vertical vocabulary is ABSENT (verified) and would
  need a semantics-change naryad with the owner's gate.
- **The run-path/serve-path composition is OUTSIDE** — attaching the
  verdict to the interpreter's run loop and the server startup
  (ADR-0220 §5(4)); the package path (mlogpkg verify/build) is the
  wired surface today.
- **The registry is append-only and owner-gated.** Two verticals on
  main; `medicine` is the named backlog (R38(5)); the floor 12 is
  only-up.
- **The institutional acts are not in the repo and not in this
  spec.** TRADEMARK.md/SUCCESSION.md/GOVERNANCE.md carry the CHECKED
  anchors; the filings and the banking are the owner's acts
  (documents ≠ the owner's acts — ADR-0219 §2).
- **The refusal vocabulary is frozen.** The three verdict strings
  above are the profile lane's named divergences; the №385 machine
  vocabulary never grows from this spec — the version-pin references
  a generation, it does not add words.
