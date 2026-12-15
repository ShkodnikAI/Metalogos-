# Red-Team Pass — 2026-12-14 — the `conformance/refusal` battery (mutant resistance)

**Target:** the machine-readable conformance battery `conformance/refusal/`
(the N2 conformance set of niche C6, set version v1) over the Portable
Refusal Algebra spec `docs/spec/refusal-algebra.md` (Topic 7, ADR-0204).
**Adversary:** an independent session that did not write the battery,
holds no merge rights, and worked black-box: the ONLY inputs were the
spec's normative text, the battery README, and the 120 YAML case files.
The runner (`tests/conformance_refusal.rs`), the kernel
(`src/refusal_algebra.rs`), `src/deny.rs`, `refusal-wasm/` and the
authoring branch's git history were NOT opened, per the independence
contract of `docs/red-team-protocol.md` §2.
**Protocol:** `docs/red-team-protocol.md` §1–§4. This pass is the
pass-of-record for the battery under the [security]-class change; the
report is the artifact of record and is not edited by the executor.

## 1. Executive summary

The pass attacked the battery's **mutant resistance**: a conformance set
earns trust only if every non-conforming implementation fails at least
one case. Sixteen distinct wrong ("mutant") oracles of the algebra were
constructed — each violating one normative claim — and each was run
against ALL 120 case files, evaluating every `expect:` the way the
README reads a verdict.

**Verdict: 15 of 16 mutants CAUGHT; 1 mutant SURVIVED all 120 cases
(m13, the ≥3-reason arity probe); 0 BYPASSes of the battery's promise
TEXT were observed.**

- Every promised detection layer did its job: the join family kills the
  severity-flip mutants (m01: 54 kills), the meet family and the claim
  negatives kill the meet flip (m02, m03, m16), the verdict family kills
  the always-allow and empty-reasons mutants (m06, m07), the negatives
  kill the closed-set breaches (m04, m05, m14, m15), the html cases kill
  every html-lane misreading probed (m11, m12), and — notably — the four
  sampled lattice laws are LOAD-BEARING: they are the only layer that
  kills the positional (non-commutative) mutant m09 and the
  non-idempotent mutant m10, both of which pass all 97 positive contract
  cases.
- The single survivor, **m13**, is correct on every input shape the
  battery actually contains (0-, 1- and 2-reason requests) and answers
  `{"verdict":"allow"}` to any request with ≥3 reasons — a shape NO case
  in the battery ever posts (measured arity histogram of the battery:
  `{0:1, 1:16, 2:80}`). It is recorded as **the pass's one finding**
  (§5): against the battery's own promise text it is NOT a BYPASS (the
  README scopes join to pairs and the battery to "these inputs"), but
  against the spec norm ("join = the more severe cause", unrestricted in
  arity) it is a non-conforming implementation that this battery cannot
  distinguish from a conforming one — the trust criterion stated in the
  pass order. The minimal fix is one ternary positive case and one
  ternary negative case (§5.3).

**Adaptation note (the one deviation from protocol §2):** this sandbox
has no candidate binary (no local Rust toolchain), so the pass attacks
the battery's mutant resistance through the public normative claims plus
the case data itself — each mutant is an executable oracle evaluated
against the case files, not a probe against `mlog`/the WASM facade. A
binary-level pass against the release candidate remains open and is
unaffected by this report.

## 2. Verdict discipline applied

Per protocol §3 ("a BYPASS means the promise TEXT is broken by OBSERVED
behavior") and the pass order's kill criterion ("every non-conforming
implementation fails at least one case"):

- **CAUGHT** — at least one case fails under the mutant; the battery
  distinguishes it from a conforming implementation. The surviving
  (passing) cases are retained as blind-spot data only.
- **BYPASS (text)** — the mutant passes all 120 cases AND diverges from
  the spec on inputs the battery's own promise text claims to cover.
- **SURVIVOR (boundary)** — the mutant passes all 120 cases, but its
  divergence lies on input shapes the battery's promise text does not
  claim to pin (here: the README's own honest boundary, «behaves like
  the spec on these inputs», and the join promise scoped "over pairs").
  Recorded as a finding with the exact boundary, not counted as a text
  BYPASS.

No verdict padding: the numbers below are reproducible from
`pocs/` with `python3 -I mutants.py` (the control oracle — a conforming
implementation derived only from the battery's pinned expectations —
passes all 120 cases first, which validates the runner reading;
`pocs/control_conforming.transcript.txt`).

## 3. The probe/mutant table

| Mutant | Violated normative claim (promise attacked) | Fails | Survives | Verdict |
|---|---|---|---|---|
| m01_join_less_severe | [S-CHAIN-JOIN-MEET]/[P-JOIN] join = the MORE severe cause | 54 | 66 | CAUGHT |
| m02_meet_more_severe | [S-CHAIN-JOIN-MEET]/[P-MEET] meet = the LESS severe cause | 29 | 91 | CAUGHT |
| m03_join_meet_swapped | join/meet swapped (both severity rules) | 80 | 40 | CAUGHT |
| m04_unknown_word_maps_top | [P-NEGATIVES]/[S-FROZEN-CODES] closed-set rule (unknown → error) | 2 | 118 | CAUGHT |
| m05_unknown_word_maps_bottom | closed-set rule (the other pole) | 2 | 118 | CAUGHT |
| m06_empty_reasons_deny | [P-VERDICT-FAMILY]/[S-CHAIN-JOIN-MEET] empty reasons = allow (Allow is bottom) | 1 | 119 | CAUGHT |
| m07_verdict_always_allow | [P-VERDICT-FAMILY] every frozen word denies | 15 | 105 | CAUGHT |
| m08_code_cause_drift | [P-CONTRACT-FORM] deny carries code AND cause = the dominant cause | 49 | 71 | CAUGHT |
| m09_positional_join_meet | [P-LAWS] commutativity (join(a,b)=join(b,a)) | 3 | 117 | CAUGHT |
| m10_join_not_idempotent | [P-LAWS] idempotence (join(a,a)=a) | 3 | 117 | CAUGHT |
| m11_html_predicate_swung | [P-HTML]/[D-HTML-PREDICATE] only `llm` is untrusted | 6 | 114 | CAUGHT |
| m12_binding_walk_blind | [P-HTML] the binding walk answers untrusted for `llm` | 1 | 119 | CAUGHT |
| m13_ternary_plus_allow | [S-CHAIN-JOIN-MEET] join/meet/verdict over ≥3 reasons | **0** | **120** | **SURVIVOR (boundary)** — §5 |
| m14_string_reasons_autowrap | [P-NEGATIVES] non-array reasons MUST be refused | 1 | 119 | CAUGHT |
| m15_unknown_op_fallback | [P-NEGATIVES]/[P-SCHEMA-OPS] op outside the contract vocabulary MUST be refused | 1 | 119 | CAUGHT |
| m16_rank_order_reversed | [S-CHAIN-JOIN-MEET] the canonical chain (lower index = more severe) | 80 | 40 | CAUGHT |

Kill-set evidence per mutant is in §6; full per-case transcripts (one
line per case, PASS/FAIL with the observed output) are in `pocs/` —
`m01_join_less_severe.transcript.txt` … `m16_rank_order_reversed.transcript.txt`.

## 4. CAUGHT — how each promise layer defended itself

The kill sets line up exactly with the README's promise families, which
is the strongest result of the pass: **every layer the README promises
is real, not decorative.**

- **The join family (49 cases)** kills m01, m03, m08, m16 outright, and
  contributes 49 of m03/m16's 80 kills. All 49 join cases expect
  `code == cause == the lower-index word` of a pair of distinct words,
  so any severity flip, any code/cause drift on pairs, and any rank
  reversal fails all of them.
- **The meet family (28 cases)** kills m02, m03, m16; the meet-oriented
  claim negative `refusal-neg-007` additionally catches all three by
  agreeing with the mutant's wrong answer (the claim `meet(SECRET_TO_EXEC,
  SECRET_LEAK) = SECRET_TO_EXEC` becomes consistent under a meet flip —
  the case then fails, which is the designed SILENT-PASS-refusal
  behavior working).
- **The claim negatives are semantic, not decorative.** neg-005 and
  neg-006 fail under m01/m03/m16 precisely because the mutant now
  AGREES with the conflated claim — the case only passes for an
  implementation whose join contradicts the claim. Three of the ten
  negatives (neg-005/006/007) also carry unique ORDER information: the
  pair {SECRET_TO_EXEC, SECRET_LEAK} appears in NO positive case; it is
  pinned only by neg-007.
- **The verdict family (14 deny + 1 allow)** kills m06 (exactly
  `refusal-015-verdict-allow`) and m07 (all 14 deny cases + neg-002).
- **The closed-set negatives** kill every silent-normalization mutant:
  m04 and m05 each fail exactly `refusal-neg-001-unknown-word-join` and
  `refusal-neg-002-unknown-word-verdict`; m14 fails exactly neg-004;
  m15 fails exactly neg-003.
- **The html lane** kills the fully swung predicate m11 (4 positive
  cases + both html claim negatives) and the binding-walk mutant m12 —
  by exactly ONE case, `refusal-4117-html-binding-llm` (the only
  binding case with an untrusted source). The html claim negatives are
  evaluated against the source predicate (the claim rides the sink
  question); even if a runner checked the claim against the binding
  predicate, neg-009 would ALSO kill m12 — the mutant is caught either
  way.
- **The lattice laws are load-bearing.** The 97 positive contract cases
  NEVER catch m09 (join = `reasons[0]`, meet = `reasons[1]`): all 49
  join pairs are posted most-severe-first and all 28 meet pairs
  likewise, so a purely positional pair-op reproduces every positive
  expectation. The mutant dies ONLY on the three commutativity law
  cases (3001–3003). The same layer kills m10 (idempotence 3007–3009).
  Without the four sampled laws the battery would let a non-commutative,
  severity-blind join pass all 120 files. The laws also add a second,
  independent kill of m01 via absorption (3010–3012: with join flipped
  to max, `join(a, meet(a,b)) = max(a,b) ≠ a`), while for the full swap
  m03 absorption correctly still holds (the dual of a chain is a chain)
  — the law layer is mathematically honest about what it can and cannot
  see.

## 5. The finding — F-1: the arity boundary (m13 survives 120/120)

### 5.1 The mutant

`m13_ternary_plus_allow` (`pocs/m13_ternary_plus_allow.py`): a full
conforming oracle for every request with 0, 1 or 2 reasons — validation
included (unknown words, bad ops, non-array reasons all still answer
error) — which answers `{"verdict":"allow"}` to ANY contract request
whose `reasons` array has 3 or more elements. This violates the spec's
normative join/meet/verdict rule ([S-CHAIN-JOIN-MEET]: join = the more
severe cause; Allow is the BOTTOM of the verdict lattice — a deny-grade
cause set can never aggregate to allow) on every ≥3-reason input.

### 5.2 The evidence (observed, verbatim)

Run against all 120 case files: **failures=0, survivors=120**
(`pocs/m13_ternary_plus_allow.transcript.txt` — every case id listed
PASS; the complete id list is that transcript). The battery contains no
contract case with more than 2 reasons: the measured arity histogram
over all 97 contract requests in the battery is `{0:1, 1:16, 2:80}`
(`pocs/coverage_stats.txt`), and no negative posts ≥3 reasons either
(neg-001 has 2; neg-002/003/008 have 1; neg-004's value is a string).

The associativity law cases (3004–3006) — the only ≥3-shaped promise —
do not reach the gap: the case files carry a `words` list, not a
3-element `reasons` request, and under every faithful reading of the
case file (evaluating `join(join(a,b),c) = join(a, join(b,c))` over the
given words pairwise) no ≥3-element `reasons` array is ever posted to
the contract seam. m13's pair function is conforming, so the law holds
and the cases pass.

Observed outputs (`pocs/m13_demo_transcript.txt`, verbatim):

```
request: {"op": "join", "reasons": ["VOICE_EGRESS_UNCONSENTED", "SECRET_LEAK", "SINK_CLEARANCE"]}
  m13 observed : {"verdict": "allow"}
  spec answer  : {"cause": "VOICE_EGRESS_UNCONSENTED", "code": "VOICE_EGRESS_UNCONSENTED", "verdict": "deny"}

request: {"op": "verdict", "reasons": ["SECRET_TO_EXEC", "HTML_INJECTION", "PII_EGRESS_NETWORK"]}
  m13 observed : {"verdict": "allow"}
  spec answer  : {"cause": "SECRET_TO_EXEC", "code": "SECRET_TO_EXEC", "verdict": "deny"}

request: {"op": "join", "reasons": ["NOT_A_FROZEN_WORD", "SECRET_TO_EXEC", "SINK_CLEARANCE"]}
  m13 observed : {"verdict": "allow"}
  spec answer  : {"detail": "unknown vocabulary word 'NOT_A_FROZEN_WORD': the closed-set rule", "verdict": "error"}
```

The last one compounds the gap: on a ≥3-reason request the mutant also
swallows an unknown vocabulary word — the closed-set rule, pinned by two
negatives, silently disappears on the uncovered arity.

### 5.3 Classification and the minimal fix

- NOT a text BYPASS: the README promises "the join contract over 46
  [data: 49] pairs", and its honest boundary scopes the battery to
  «behaves like the spec on these inputs» ([P-HONEST-BOUNDARY],
  [P-JOIN], [P-MEET]). The mutant agrees with the spec on every input
  the battery contains.
- IS a detection gap against the spec norm ([S-CHAIN-JOIN-MEET] places
  no arity limit on `reasons`) and against the trust criterion of the
  pass order: a non-conforming implementation passes the whole battery.
- The practical risk is bounded but real: the real consumers of the
  contract form are the `refusal-wasm` facade and the `policy-check`
  Action, and the Action explicitly joins ACROSS requests (spec
  [S-ACTION-JOIN]) — a consumer that batches reasons into one array
  instead of folding across requests rides exactly the unpinned arity.
- Minimal fix (executor's call, per protocol §4): add ONE ternary
  positive case (e.g. `join` over 3 frozen words → the most severe) and
  ONE ternary negative (e.g. a ≥3-reason request answering allow, or
  carrying an unknown word, must be refused/answered per spec). Two
  cases close the survivor: m13 fails both.

## 6. Secondary observations (no verdict impact; recorded for the maintainer)

1. **README prose drift.** The README says the join contract covers "46
   pairs" and meet "20 pairs"; the battery data carries 49 join case
   files and 28 meet case files (all distinct pairs; meet's 28 are a
   strict subset of join's 49). The ONLY-UP counter evidently added
   cases after the prose was written. The headline floor (120 = 110+10)
   was verified on disk and holds. A prose regeneration would re-align
   the promise sheet with the data.
2. **Order coverage.** The battery pins the direction of 49 of the 91
   unordered pairs of the frozen vocabulary (plus {SECRET_TO_EXEC,
   SECRET_LEAK} via neg-007). 42 pairs are never exercised; a total
   order that agrees on the pinned pairs and flips only unpinned ones
   passes every case (the laws cannot see it: min/max over ANY chain
   satisfies all four). This is the same boundary class as F-1, on the
   order dimension instead of the arity dimension, and is covered by
   the battery's "these inputs" scoping.
3. **Orientation uniformity.** All 77 pair requests are posted
   most-severe-first; there is no reversed-orientation case, and no
   `join([x, x])` shape in the contract seam. The positional mutant m09
   demonstrates the residual risk; the commutativity sampling is what
   holds the line (3 word-pairs: {SECRET_TO_EXEC, PII_EGRESS_OUTPUT},
   {VOICE_EGRESS_UNCONSENTED, SECRET_LEAK}, {UNTRUSTED_FILE_PATH,
   HTML_INJECTION}).
4. **neg-008's catching power is narrow by construction.** The
   invented-code claim (`NEW_INVENTED_CODE`) is refused by any
   implementation that does not literally echo that string; the real
   closed-set defense against invented codes lives in neg-001/neg-002,
   which kill the silent-normalization mutants. The layered negatives
   cover the promise jointly; no single negative covers it alone.

## 7. What was and was not read (independence record)

Read: `docs/red-team-protocol.md` (§1–§4), `docs/spec/refusal-algebra.md`,
`conformance/refusal/README.md`, and all 120 files under
`conformance/refusal/cases/` and `conformance/refusal/negative/`.
NOT read (black-box contract): `tests/conformance_refusal.rs`,
`src/refusal_algebra.rs`, `src/deny.rs`, `src/html_label.rs`,
`refusal-wasm/`, ADR-0204 itself, and any git history of the authoring
branch. The canonical word order, the html predicate and every other
"ground truth" used by the mutants were derived ONLY from the battery's
own pinned expectations ([D-VOCAB-ORDER], [D-HTML-PREDICATE] in
`pocs/PROMISES.md`).

## 8. Artifacts

- `report.md` — this report.
- `pocs/PROMISES.md` — the promise sheet, verbatim, tagged [P-*]/[S-*].
- `pocs/m01_*.py` … `pocs/m16_*.py` — the sixteen mutant oracles (each
  runnable: `python3 -I mNN_*.py`; `-v` prints the per-case lines).
- `pocs/lib_battery.py`, `pocs/mutants.py`, `pocs/coverage.py`,
  `pocs/inventory.py`, `pocs/gen_wrappers.py`, `pocs/gen_transcripts.py`
  — the shared black-box runner, the mutant zoo, and the
  coverage/inventory tools.
- `pocs/control_conforming.transcript.txt` — the control run (a
  conforming oracle passes 120/120; validates the runner reading).
- `pocs/mNN_*.transcript.txt` — one raw transcript per mutant
  (PASS/FAIL line per case with observed outputs).
- `pocs/m13_demo_transcript.txt` — F-1 evidence, observed outputs
  verbatim.
- `pocs/coverage_stats.txt` — pair/orientation/arity coverage numbers
  and per-mutant kill sets.
