# PROMISES.md — the promise sheet of the red-team pass 2026-12-14

The attacked surface: the machine-readable conformance battery
`conformance/refusal/` (the N2 conformance set of niche C6) over the
normative spec `docs/spec/refusal-algebra.md` (Topic 7 — the Portable
Refusal Algebra, ADR-0204). Every promise below is extracted VERBATIM
from the README and the spec; the bracketed tags are the pass's own
labels. Independence contract: the pass read ONLY the spec, the battery
README and the 120 YAML case files — never the runner, the kernel, or
any implementation source.

## From `conformance/refusal/README.md` (verbatim)

[P-SET-COUNT] "**The set version:** v1 — **120 cases** (110
positive/boundary in `cases/`, 10 negative in `negative/`). The counter
is ONLY-UP: a case is added, never removed or merged away; a shrink is
a red (the runner asserts the recorded floor)."

[P-CONFORMS] "A conformance case is a MACHINE-READABLE contract on the
FORMAT, not a unit test of our code: any implementation that passes this
battery behaves like the spec on these inputs, and every negative MUST
refuse — a silent pass of a negative is the RUNNER'S failure, reported
as `SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files."

[P-CONTRACT-FORM] "the JSON request
`{"op":"join"|"meet"|"verdict","reasons":[...]}` answered by
`{"verdict":"allow"}` / `{"verdict":"deny","code":...,"cause":...}` /
`{"verdict":"error","detail":...}` — the form the `refusal-wasm` facade
(№855) and the `policy-check` Action (№856) consume."

[P-VERDICT-FAMILY] "the deny verdict for every frozen word (the 14-word
№392 vocabulary, one case each) and the empty-reasons allow"

[P-JOIN] "the join contract over 46 pairs (the MORE severe cause — the
lower canonical index — carries the verdict)"

[P-MEET] "the meet contract over 20 pairs (the LESS severe cause)"

[P-LAWS] "the four lattice laws sampled over the table (commutativity,
associativity, idempotence, absorption — the FULL 14×14 machine proof
lives in `tests/naryad_854_refusal_algebra.rs`)"

[P-HTML] "the html-lane protocol swings (the llm/user-input/plain
sources against the sink question and the binding walk — the ONE walk of
the lane, `src/html_label.rs`)"

[P-NEGATIVES] "**Negative** (`negative/*.yaml`): the unknown vocabulary
word (the closed-set rule — the contract answers error, never an
invented code), the op outside the contract vocabulary, the non-array
reasons, the severity conflations (join ≠ the less severe; meet ≠ the
more severe; the legacy word does not dominate the core), the invented
code claim (the verdict carries the frozen code), and the html-lane
misreadings (an untrusted source claimed safe at the sink; a plain value
claimed untrusted)."

[P-HONEST-BOUNDARY] "The set tests the FORMAT (the spec), not the
quality of the reference implementation: a battery pass means «behaves
like the spec on these inputs», nothing stronger."

[P-SCHEMA-OPS] "`op` — the closed vocabulary: the contract ops `verdict`,
`join`, `meet` (the request rides the consumption contract's JSON form);
the negative claim forms `contract_request`, `contract_claim_join`,
`contract_claim_meet`, `contract_claim_code`, `html_claim_untrusted`;
the lattice laws `law_commutative`, `law_associative`,
`law_idempotent`, `law_absorption`; the html-lane ops
`html_source_untrusted`, `html_binding_flow`."

[P-EXPECT-ERROR] "`expect.verdict` — `ok` (the format answers as the
case expects) or `error` (the claim MUST be refused; a silent pass is
the runner's failure)."

## From `docs/spec/refusal-algebra.md` (verbatim)

[S-CHAIN-JOIN-MEET] "**The lattice.** The reasons form a chain over the
canonical №392 array order (lower index = more severe); `join` = the
more severe cause, `meet` = the less severe; `Allow` is the bottom
element of the verdict lattice. The laws hold over the FULL 14×14
table"

[S-FROZEN-CODES] "The stable refusal codes are the FROZEN contract
(№385/ADR-0169): this topic REFERENCES the codes, never redefines or
renames them … a refusal NEVER invents a new code (the algebra's
closed-set rule, ADR-0204 §6)."

[S-NO-NEW-CODES] "**No new codes, ever.** The vocabulary is the frozen
14; the codes are the frozen №385/ADR-0169 set. Extending either is a
semantics-change naryad with the owner's gate."

[S-REQUEST-FORM] "…answers a JSON request
(`{"op":"join"|"meet"|"verdict","reasons":[...]}`) with
`{"verdict":"allow"}` / `{"verdict":"deny","code":...,"cause":...}` /
`{"verdict":"error","detail":...}`"

[S-ACTION-JOIN] "…`code` (the join — the MOST severe cause — across the
denying requests, computed by the algebra itself)."

## Derived, battery-pinned facts (observed from the case data alone)

[D-VOCAB-ORDER] The 14 frozen words with their canonical chain order, as
pinned by `refusal-001..014` (one case per word, in this order) and by
every join/meet expectation (lower index = more severe):
0 VOICE_EGRESS_UNCONSENTED, 1 IRREVERSIBLE_NO_GRANT,
2 UNTRUSTED_EXEC_DECISION, 3 SECRET_TO_EXEC, 4 SECRET_EGRESS_VCS,
5 SECRET_EGRESS_NETWORK, 6 PII_EGRESS_NETWORK, 7 PII_EGRESS_OUTPUT,
8 UNTRUSTED_EGRESS_NETWORK, 9 UNTRUSTED_FILE_PATH, 10 SINK_CLEARANCE,
11 HTML_INJECTION, 12 TAINT_PERSISTENCE, 13 SECRET_LEAK.

[D-HTML-PREDICATE] The html-lane predicate as pinned by cases 414/415/416
(source question) and 4117/4118/4119 (binding walk), both seams agreeing:
untrusted(llm) = true, untrusted(user_input) = false,
untrusted(plain) = false.
