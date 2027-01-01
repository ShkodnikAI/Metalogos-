# ADR-0250: The 1.0 Gate Behavioural Closure — the Line Contract (the Wave W-AK Record)

- Status: **Proposed** (executed within naryad №1186, волна W-AK, P1 —
  the status flips to Accepted at the owner's acceptance; the
  ADR-0242…0249 precedent)
- Date: 2027-01-01
- Naryad: №1186 (issue #2528, волна W-AK, dispatch gh#2534 — the owner's
  verbatim word of 2027-01-01 recorded in the dispatch issue)
- Depends on: [ADR-0221](0221-terminal-stop-1-0.md) (the
  TERMINAL_STOP aggregate and §2.3a — the operational 1.0 gate this
  record executes point (1) of), №959 (the fact-class roster machine —
  `scripts/ci/slot_class_roster.txt` + the GENERATED TERMINAL_STOP by
  class line), №956 (the behavioural test form — «the counter and the
  run must not diverge»), ADR-0221 §2.3a acceptance (the owner's
  verbatim «Принято», ACC-1 2026-12-11, landed №1075), №841/№921 (the
  floor discipline — the dispatch constants ride the gate files),
  №776 (the FLOOR LOWERING REFUSED form), №385/ADR-0169 (the frozen
  refusal vocabulary — no new codes), ADR-0201 §3.2 (the owner-act
  boundary the wave does not cross)
- Extends: the 1.0-gate line (the ADR-0221 §2.3a amendment) — the
  BEHAVIOURAL and USER-SURFACE closure layer over the 13 capability
  slots. Supersedes nothing; the structural ratchet stands untouched.
- Owner decisions: the ADR file is Proposed — the Acceptance is the
  separate owner word (the ADR-0242…0249 precedent). The wave label
  W-AK and the five-naryad composition are the owner's dispatch word
  of 2027-01-01 (gh#2534, verbatim in §1).

## §1. Context — the machine-read remainder of the 1.0 gate

The plan's terminal stop (§23) reads «1.0 = all 13 facts GREEN + an
external audit + ≥1 paying pilot». The train W-A…W-L is executed (the
last acceptance — wave 84, 2026-11-06, ADR-0221 §1); wave 85 (W-T)
assembled the aggregate **TERMINAL_STOP 13/13**. The amendment
**ADR-0221 §2.3a** (naryad №959; the owner's verbatim «Принято»,
ACC-1, 2026-12-11; landed №1075) made the gate operational: a 1.0
release departs when (1) all 13 slots are **behavioural-GREEN**, (2)
external-audit evidence is held, (3) paying-pilot evidence is held,
and (4) an external break attempt without a bypass is held.

The live machine (№959, the GENERATED TERMINAL_STOP by class line)
reads:

```text
structural 13/13 · behavioural 1/13 · user-surface 9/13
```

Points (2)–(4) are owner acts OUTSIDE the repository by name (ADR-0201
§3.2: the audit purchase — R38(3), the budget reserved; the paying
pilot — R38(9), the partner lane; the external break attempt — the
same external engagement form). The machine-executable remainder of
the plan is exactly point (1): flip the behavioural count 1 → 13 and
the user-surface count 9 → 13, each flip produced by a real artifact
(an executed test, a wired surface), never by an edit of the counter.

The December deepening cycle W-A…W-J closed with wave W-J on
2027-01-01 (5/5 naryads merged, main @ `50770412`); the REALITY §6.93
record left the next wave's composition to the owner («the next wave
and its composition is the owner's decision — a dispatch by the
owner's word»). The word sounded on 2027-01-01: **«Заводи следующую
волну нарядов согласно стратегического плана развития языка
Металогос»** (verbatim in the dispatch gh#2534). The wave label is
**W-AK** — a free two-letter-cycle label (waves 97–105 hold W-AA…W-AI;
the December cycle reused the one-letter W-A…W-J over the §23
registry rows; the 2027-01-01 search for «W-AK» over issues/PRs = 0
hits). The line is born from the §2.3a amendment and carries no §23
registry row — stated honestly (the W-T precedent, the letter-drift
form ADR-0244 §6).

The ADR booking 0250 is free (docs/adr max = 0249, №1181).

## §2. Decision — the closure contract, fixed BEFORE any code

This record fixes the forms the wave's executor slots (№1187–№1189)
implement; it lands ZERO product code itself (the J1/H1/G1/F1/I1
precedent — the contract is the wave's first step).

### 2.1 The flip protocol — structural → behavioural

A roster row flips `class=structural` → `class=behavioural` when and
only when BOTH hold:

1. **An executed test asserts the fact's number against the fact
   itself** (the №956 form): the test runs the slot's LIVE user
   surface (§2.2), counts the real outcomes of that run, and asserts
   the count against the machine fact's number — the divergence of
   the counter and the run is RED. The test's roster/cells and the
   machine's counter read the SAME source, so they cannot drift
   apart silently: a moved number without a moved run is red, and a
   moved run without a moved number is red.
2. **The row carries a live `exec=<file>#<needle>`** pointing INTO
   the executed test (the №959 mutation contract verbatim: declaring
   a structural fact behavioural without a live exec needle turns
   `gen_metrics --check` RED — the machine refuses the flip the
   moment the test dies).

The flip and the test land in the SAME PR (the roster both-directions
gate — a flip riding a later PR would paint a number the tree does
not yet produce). The floors of the facts themselves (gate_033 …
gate_045) do not move in this wave: the closure asserts the existing
numbers, it does not raise them.

### 2.2 The surface forms — the four slots without a user surface

The criterion, fixed: **a surface READS the slot's verdict and
answers it; it NEVER changes behaviour, state or policy.** The refusal
vocabulary is the frozen №385 dictionary — a surface's refusal names
an existing class; no new codes, no domain extensions.

Per slot (one surface per slot; the form each row then carries in
`scripts/ci/slot_class_roster.txt` is `surface=cli` — the host CLI is
the read-only address every one of the four modules already speaks
through the `metalogos::` library seam, and the №1182
`Commands::Revoke` + `cmd_revoke` precedent in
`metalogos-server/src/bin/mlog.rs` is the wiring template):

| Slot | Module (the roster row) | The surface (read-only) | The verdict it answers |
|---|---|---|---|
| C6 | `src/semantic_types.rs` | `mlog sema types <file>` — parses the file's declarations and answers the stage-1 semantic-type warnings of the analyzer (the SEMA_EXTERNAL machinery's verdict over a real program) | the stage-1 type-warnings list / the clean verdict |
| C9 | `src/audit.rs` | `mlog audit taint-roster` — prints the live №956 delivery roster and the programs-per-run counter the run really executes | TAINT_PROGRAMS_PER_RUN / the delivery cells |
| C12 | `src/compliance.rs` | `mlog compliance verify <package>` — structurally parses the attestation package and answers the per-row verification verdict (live / revoked / expired), a digest over the canonical row included | the package's attestation rows verdict |
| C13 | `src/provider_contract.rs` + `src/vertical.rs` | `mlog contract <name>` — answers the provider-contract report (the INSTITUTIONAL_READY machinery's verdict for the named provider); `mlog vertical <id>` — answers the vertical-profile verdict of the named profile over the live registry (the VERTICAL_PROFILES machinery) | the contract report / the profile verdict |

The roster rows ride in the SAME PR as the wiring (№959 verbatim: «a
kernel-only row fails the moment a builtin or the CLI starts
referencing it — the row must then be updated, in the same PR as the
wiring»). The rows' `evidence=` moves onto the wiring anchor; the row
format itself does NOT change.

### 2.3 The party plan

- **Party A (№1188)** — the nine slots whose user surfaces are already
  live: C1, C2, C3, C4 (two facts), C5, C7, C8, C10, C11. Each
  structural fact of the party gets the §2.1 executed test through
  the slot's live surface; ten roster rows flip in the same PR.
- **Party B (№1189)** — the four slots C6, C9, C12, C13, AFTER the
  surfaces land (№1187): the same §2.1 form through the new
  surfaces; the party-B roster rows flip in №1189's PR. The C9
  `TAINT_PROGRAMS_PER_RUN` row is ALREADY behavioural (№956) — it is
  not touched; its surface row rides №1187.
- **The docs-sync (№1190)** rides strictly last (the №789/№890/№1179/
  №1185 form).

The graph: №1186 → №1187 → {№1188 ∥ №1189} → №1190.

### 2.4 The wave ratchets — the floors only-up

The wave carries two floors in the gate family (the №841/№921
discipline — the dispatch constants, only-up):

- the **behavioural** floor: starts at **1** (the single №956 row),
  the wave target **13**;
- the **user-surface** floor: starts at **9**, the wave target **13**.

The floor value a PR lands is the FACTUAL merged count at that PR's
moment — if a party lands incomplete, the floor is the factual
number, honestly (the floor follows the fact, never ahead of it).
Lowering a floor is refused loudly — `FLOOR LOWERING REFUSED` (the
№776 form). The gate_046 structural floor 13 stands untouched —
ADR-0221 §2.3a verbatim: «the CI ratchet over the structural anchors
stands untouched».

### 2.5 The machine's reach — stated honestly

The machine verifies the SLOT COUNT and the digest pins' PRESENCE —
not the audit's substantive force, not the pilot's business validity
(ADR-0221 §5 verbatim). A behavioural-green tree is not a
certification, not a legal opinion, not a regulator's acceptance
(ADR-0221 §5). The gate reads «the closure is machine-done», never
«the product is 1.0».

## §3. The honest limits

1. **Three owner evidence acts stay OUTSIDE the wave, by name**: the
   external audit purchase (R38(3), the budget reserved), the paying
   pilot (R38(9), the partner lane), the external break attempt (the
   external engagement form). The repo's digest-pin forms (№925) are
   not touched by the wave; the wave does not manufacture their
   evidence.
2. **The C7 toolchain lane stays behind its trigger**: the
   bit-for-bit toolchain lane and Nix are strictly the first
   gov/bank pilot's trigger (ADR-0218 §2.4/§5; ADR-0221 §5 п.4) —
   the 1.0 gate does not trip them.
3. **The 1.0.0 release is NOT in the wave** (ADR-0221 §2.4): it
   departs after the owner HOLDS the evidence, not when the machine
   counter closes.
4. **The frozen zones are frozen**: the №385 refusal dictionary, the
   verdict algebra, the HUMAN_OVERSIGHT roster, the floors of the 14
   machine facts, the gate_046 structural ratchet, the roster row
   format — none move in this wave.

## §4. The consumption contracts of the wave

- №1187 — the four surfaces of §2.2, the roster rows in the same PR,
  the pin tests + the fresh-process binary e2e probe (the №957/№1178
  form);
- №1188 — the party-A executed tests (§2.1, the №956 form), the ten
  row flips in the same PR, the mutation probe (a disabled counting
  branch reds `gen_metrics --check`, restore byte-identical — the
  №1183 form);
- №1189 — the party-B executed tests, the two floors landed at the
  factual values, the lowering trap proven;
- №1190 — the REALITY wave record, the PLAN-SUMMARY/metrics/llms
  regenerates, the honest boundaries verbatim from this §3.

*The ADR defines the contract; the executor slots implement it. The
acceptance is the owner's word — the wave's own gates verify only
the machine-side forms.*
