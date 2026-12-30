# Non-Permeability — the Formal Property and the Counter-Example Methodology (niche C9)

**Status: Proposed standard — ниша C9, формат v0.2 (2026-12-30).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
formal statement of the language's non-permeability property — «dirt
does not leave the taint boundary» — the methodology of the
counter-example search, and the bypass taxonomy that serves as the
break-attempt vocabulary (ADR-0221 §2.3a — the external break attempt
of the 1.0 gate; the public form is the №1101 artifact). The machine
content is live on main: the three taint lanes (`src/secret_label.rs`,
`src/sql_label.rs`, `src/html_label.rs` — the label lattices and their
joins), the sink pins (`SINK_FUNCTIONS`, `src/audit.rs:1872`), the
action-bridge both-axes rule (№391 — REFERENCE §2.4), the taint
saturation machine (the wave-81 generator; ADR-0217), the
both-backend differential agreement (№904) and the no-shelter rule
(№476). The ADR record is
[ADR-0217](../adr/0217-taint-saturation-formal-guarantees.md); the
machine fact is `TAINT_GENERATOR_SPACE` = 442147839441466715799120
(≈4.42×10²³ — the exact reachable taint-program space of the
generator, the integer product over the live anchors; №906, the
gate_042 floor 10⁹, only-up). The v0.2 revision adds the MACHINE FORM
of the audit-evidence package — the deterministic, digest-pinned
artifact the external audit consumes (ADR-0247, №1168; the producer
№1169): the package collects the C9 evidence (the machine facts, the
evidence index, the repro commands) under a SHA-256 pin so the
auditor verifies WHAT was assembled, not WHAT WAS SAID about the
assembly.

## The property — the statement

**Non-permeability (информационный поток):** a value carries a label
on a lattice; a value whose label fails the clearance of a sink
cannot reach that sink's effect through ANY sequence of language
operations — the compiler refuses BEFORE the run (the loud error
model of ADR-0198: never a silent pass).

Formally, for every sink `k ∈ SINK_FUNCTIONS ∪` the action entry
points, for every program `p` and every value `v` reaching `k`:

```
v.label.conf ⊑ clear_conf(k)  AND  v.label.integrity ≥ clear_integrity(k)
```

— else `check(p) = REFUSED` with the frozen №385 class naming the
violation. For the six ACTION sinks the bridge (№391) enforces BOTH
axes on the decision argument: `label.conf ⊑ public` AND
`label.integrity ≥ trusted`.

## The label lattice

The two axes (REFERENCE §2.4): **confidentiality** (`public ⊑ … ⊑
private/poisoned` — a poisoned value clears NO sink at all) and
**integrity** (`trusted ≥ … ≥ untrusted`). The lane lattices are the
shared vocabulary by construction (`secret_label.rs` / `sql_label.rs`
/ `html_label.rs` — the lane joins `join_secret` / `join_sql` cannot
disagree about what a receipt is); the consent scopes ride the LABEL
lattice (a scope set on the value's label, never a runtime string,
ADR-0154). The effect domain is a 4-element lattice with MONOTONE
unions (the trail convergence rule of REFERENCE §2.3).

### The propagation properties (join / branch / call)

- **join** — at a merge of two flows the label is the JOIN of the
  operands' labels (the more-exposed side wins): `join_sql` /
  `join_secret` implement the per-lane join; a join can never LOWER a
  label.
- **branch** — at a control-flow merge (if/else, match arms) the value
  carries the join of the branch labels: taint from ANY branch
  survives the merge; the interp-side propagation walks to the pinned
  depth (`DEFAULT_TAINT_INTERP_MAX_DEPTH`) and the analysis is
  depth-guarded, never skipped.
- **call** — a call to an annotated pattern contributes its DECLARED
  contract (the interface semantics); a call to an unannotated
  pattern contributes its INFERRED effects (the trail gate, REFERENCE
  §2.3): taint crosses a call boundary by the callee's declared or
  inferred label — never by default-clean.

The negative space: the `profile legacy { egress:
permissive_with_audit }` bridge makes the clearance gate ADVISORY
(the №325 migration bridge — every hit recorded as an audit event,
the burn-down measured by the event count); a legacy-profile program
is BY DECLARATION outside the strict property — the spec's claim
covers the default profile only.

## The methodology — the counter-example search

The verification methodology is the saturation ratchet (ADR-0217 §2):

**The space (the fact).** `TAINT_GENERATOR_SPACE` = ScenarioVariants ×
SequenceSpace — the EXACT count of distinct taint-relevant programs
the generator can emit, an integer product over LIVE anchors (the
templates roster, the live lanes, the sources, the sinks, the
sanitizers, the forms and the budget — every factor pinned to a file
line). Live: ≈4.42×10²³ — the corpus cannot memorize the space.

**The run (the ratchet).** The per-run count of DISTINCT taint triples
(source, sink, lane) actually executed — only-up in
`scripts/ci/fuzz_taint_triples_baseline.txt` (№766 form) with the
LIVENESS guard: zero generated taint scenarios is a RED run, never a
pass (№621 — a sweep that silently executes nothing is a liar).

**The agreement (the standing guarantee).** Every generated taint
scenario runs on BOTH backends (TW the reference oracle, ADR-0197)
and the outcomes — the stdout or the stable refusal class — must
agree BYTE-FOR-BYTE (№904). A taint divergence is RED and UN-PINNABLE
(the №476 blocked-domain rule: a taint class can never become a
`known-` line).

**The counter-example artifact.** A counter-example to non-permeability
is a PROGRAM: a value whose label fails a sink's clearance that the
compiler accepts and the runtime executes (the observed-by-execution
form of the №961 red-team discipline). The N2 line (№1096) adds the
generator + the SMT check of the property over the generated
programs — the SMT library choice is the N2 executor's; THIS spec
fixes the property statement, the methodology and the vocabulary, NOT
the solver.

## The bypass taxonomy — the break-attempt vocabulary

The classes an external break attempt (ADR-0221 §2.3a; the public form
№1101) names and the counter-example search targets:

| # | The bypass class | The machine answer on main |
|---|---|---|
| 1 | **the position/class shuffle** — the same taint reaching the sink through a different syntactic position (the №1056 fix: the CONTENT gate is position-uniform — the top-level declarations and the flow sources scan with the SAME vocabulary) | the uniform scan (semantic.rs) |
| 2 | **the obfuscation** — the taint re-spelled to dodge the matcher (whitespace, comments, encodings — the №1057 fix: the SSOT normalization before the scan) | `normalize_sql_for_scan` |
| 3 | **the lane swap** — the same payload through a different lane (html vs sql vs secret) | the shared-vocabulary lanes; the per-lane joins |
| 4 | **the depth nesting** — the taint hidden below the walk depth | the pinned depth + the saturation ratchet (the nesting-pairs baseline №766) |
| 5 | **the join laundering** — the label lowered through a merge/join bug | the monotone joins (a join never lowers) |
| 6 | **the call laundering** — an unannotated pattern declared clean | the trail gate: the declared-or-inferred contribution |
| 7 | **the runtime backstop miss** — the check clean, the runtime executing | the runtime twin gates (the №1055 three-lane form; the both-backend agreement №904) |
| 8 | **the sanitizer forgery** — a fake `escape_html` shape | the controlled enum of the sanitizers (the classification SSOT) |

## Vocabulary

- **label** — the (conf, integrity, scopes) carrier on the lattice.
- **sink** — a builtin whose effect the clearance gates (the №316
  classification SSOT).
- **clearance** — the sink's threshold pair (conf ⊑, integrity ≥).
- **saturation** — the exact reachable scenario space (the product
  over the live anchors).
- **the triple** — (source, sink, lane): the executed-scenario unit of
  the ratchet.
- **a counter-example** — an executable program violating the
  property (the artifact class of the break attempt).

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the labels/lattice/join | the information-flow control literature (the taint-tracking vocabulary) | the standard IFC dictionary: the lattice orders, the join at merges |
| the counter-example artifact | the SMT/fuzz methodology (the counter-example as the artifact) | the falsification discipline: a program, not an argument |
| the bypass verdicts | the responsible-disclosure bounty practice (the verdict vocabulary) | the break-attempt form (№1101): accepted (a real counter-example) / out-of-scope (the legacy profile, the №476 shelter rule refuses the shelter anyway) / invalid |
| the audit-evidence package | the responsible-disclosure / external-audit practice (the evidence-package form) | ADR-0247 §2: the five parts in the fixed canonical order, the SHA-256 digest pin (the №868 form), the byte-identical double build (the producer №1169) |

## The audit-evidence package (v0.2 — the machine form, ADR-0247)

The evidence the external audit consumes is a SINGLE artifact — a
package with FIVE parts in a FIXED canonical order
([ADR-0247](../adr/0247-audit-evidence-package.md) §2.1; the
one-contour posture of the C8 incident-report record, ADR-0246):

| # | The part | The content |
|---|---|---|
| 1 | **the snapshot anchor** | the commit SHA + the version/tag of the tree the evidence was taken on — the package pins WHAT it quotes |
| 2 | **the machine facts** | the TERMINAL_STOP split (№959) + the key counters with their gate floors (`TAINT_GENERATOR_SPACE` №906, `TAINT_PROGRAMS_PER_RUN` №956, the property set 137 — №1096), quoted from `docs/metrics.md` VERBATIM — no recomputation |
| 3 | **the evidence index** | the specs, the conformance sets with their floors, the red-team series, the wave-81 report (№907), the RFP brief and the break-attempt form (№1101) — the paths, never inlined files |
| 4 | **the repro commands** | the exact commands rebuilding the machine facts (the №1081 release-verify posture; the drill №1172 pins them green) |
| 5 | **the digest pin** | SHA-256 over the canonical serialization of parts 1–4 in the fixed order (the №868 form) |

**The determinism contract** (ADR-0247 §2.2): identical inputs →
byte-identical package; the producer is a PURE function over the tree
snapshot + the selection parameters; NO wall-clock inside the artifact
body. The double build over the same inputs is the machine evidence —
the №1172 CI drill rides it blocking.

**The fail-closed refusals** (ADR-0247 §2.3; №385 stays frozen — no
new refusal words): an unresolvable snapshot anchor refuses BEFORE
the assembly; a machine fact missing from the metrics SSOT refuses;
an evidence-index entry whose file is missing refuses; a digest
mismatch on re-verification refuses (the pin is checked, not
assumed). A broken package is never delivered quietly — a cut section,
a DUPLICATED part marker (a doubled structure cannot carry a trusted
pin) or a tampered part is the consumer's loud refusal, never a
silent pass. The №1170 red-team round
([docs/audits/red-team-2026-12-31-n1170/](../audits/red-team-2026-12-31-n1170/report.md))
extends the fail-closed discipline ADDITIVELY over the envelope the
pin does not cover: the consumer enforces the CANONICAL FORM
byte-strictly (any extra, missing, reordered or smuggled bytes
outside the five parts + the marking line refuse; the marking word
must be a known one), the producer delivers nothing its OWN recheck
refuses (a section marker smuggled through a quoted fact refuses AT
THE BUILD), a CRLF SSOT refuses (the verbatim quote is an LF
discipline — the \n-split would drop the CR silently), and the CLI
build runs at the tree ROOT (the anchor and the SSOTs come from the
same root — the git walk-up would silently anchor a subdirectory to a
foreign ancestor HEAD).

**The producer surfaces** (ADR-0247 §2.4; the slot №1169): the CLI
`mlog audit evidence build` (the OFFLINE builder over the live tree —
the №415 posture: the package builds where the evidence lives) and
the consumer recheck `mlog audit evidence verify` (the №1164
incident-verify posture: the build and the verify are TWO surfaces in
ONE landing PR) — ONE assembly routine, no byte-wise drift. The
registry below flips the rows to `live` in the SAME change that lands
the code.

## The surface registry (v0.2 — the fact-checked claims, №735 form)

Every LIVE row names the file it addresses;
`tests/spec_non_permeability_check.rs` re-checks each row against the
live tree and refuses the drift (exit 1). Rows whose status names a
slot are checked to carry the slot — never a filled-in claim (the
№1169 rows flipped live in the producer's own landing PR; the №1170
battery row flipped live in the battery's own landing PR — no open
slots remain in v0.2).

| # | Claim (the surface) | Anchor | Status |
|---|---|---|---|
| 1 | the machine-facts SSOT the package quotes verbatim | `docs/metrics.md` | live |
| 2 | the metrics generator (the fact rides with its checker, №735) | `scripts/gen_metrics.py` | live |
| 3 | the saturation machine-fact floor (№906, only-up) | `scripts/ci/gate_042_goals.txt` | live |
| 4 | the attest kernel (JCS/ed25519 — the consumed signature layer) | `src/attest_bundle/mod.rs` | live |
| 5 | the RFP brief (the audit scope, №1101) | `docs/audits/external-rfp.md` | live |
| 6 | the break-attempt form (№1101) | `docs/audits/break-attempt-form.md` | live |
| 7 | the wave-81 saturation report (№907) | `docs/audits/taint-saturation-2026-11.md` | live |
| 8 | the property conformance set (137 cases, №1096) | `conformance/property/README.md` | live |
| 9 | the package producer (the five-part assembly + the digest pin) | `metalogos-server/src/bin/mlog.rs::cmd_audit_evidence_build` | live |
| 10 | the consumer recheck (the pin recomputed over the quoted parts) | `metalogos-server/src/bin/mlog.rs::cmd_audit_evidence_verify` | live |
| 11 | the N2 battery of the package format (only-up) | `conformance/audit-evidence/README.md` | live |

## Honest limits

- **Not a correctness proof.** A ≥10²³ reachable space says the
  corpus cannot memorize the taint scenario space; it does NOT prove
  the absence of taint defects (ADR-0217 §5 verbatim). The evidence is
  the both-backend agreement + the standing leak suite.
- **Not an execution count.** No run executes 10²³ programs — the
  space is a structural property of the generator, computed exactly
  from live anchors; claiming it as "executed" would be a lie.
- **The SMT solver is the N2 executor's choice** (№1096); this spec
  fixes the property and the methodology, and makes NO «proved»
  claim.
- **The audit-evidence package is evidence material, not a verdict**
  (v0.2, ADR-0247 §5): the package carries the facts and the index
  for the auditor; it cannot say «the language is secure» or «the
  audit is passed» — the interpretation is the auditor's; the artifact
  is the evidence set, not a certification.
- **The window/procurement of the external audit is the R38(3) owner
  act** (ADR-0201 §3.2 verbatim) — the wave prepares the package and
  the brief, spends no budget; the contractors, the prices and the
  dates live outside the repo. The bounty page (N3) is the owner's
  publication trigger, as it was in v0.1.
- **The refusal vocabulary stays frozen (№385)** — the package
  refusals (ADR-0247 §2.3) ride the existing classes; the package
  introduces no verdict words of its own.
- **The package pin is tamper-EVIDENT, not tamper-proof** — the
  SHA-256 digest proves the parts were not ALTERED; proving they were
  not REPLACED still requires the anchor published OUTSIDE the machine
  (the ADR-0246 §5 posture verbatim); the ed25519 signature of the
  package is future work riding the attest contour's own contract
  (№1144), recorded in ADR-0247 §5, not silenced.
- **The legacy profile is a declared exclusion** — the advisory
  bridge with the audited burn-down; the property claim covers the
  default posture.
