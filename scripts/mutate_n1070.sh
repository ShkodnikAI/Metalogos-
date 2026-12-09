#!/usr/bin/env bash
# Naryad №1070: the mutation verification for the sim_* search tools.
# Every mutant MUST be killed by the contract tests (red → green):
# the driver applies one injection to the working file, runs the 1070
# tests, and expects a FAILURE (a surviving mutant is a hole). The
# working tree is restored after EVERY mutant (the EXIT trap too).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
restore() { git checkout -- src/builtins/sim_env.rs src/memory_typed.rs; }
trap restore EXIT
run_test() { # (test filter) -> prints the cargo test result line
  # A FAILING test is the EXPECTED mutation outcome, so cargo's non-zero
  # exit must not trip `set -e`.
  ( cargo test --test naryad_1070_sim_tools "$1" 2>&1 | grep -E "test result" | head -1 || true )
}
mutate() { # (file, python snippet) — apply one injection
  python3 - "$1" << PYEOF
import sys
p = sys.argv[1]
src = open(p).read()
$2
open(p, "w").write(src)
PYEOF
}

echo "── M1: invert the ranking order ──"
mutate "src/builtins/sim_env.rs" '
old = "b.1.partial_cmp(&a.1)"
assert old in src, "M1 anchor missing"
src = src.replace(old, "a.1.partial_cmp(&b.1)")
'
R=$(run_test "n1070_search_ranking_is_relevant_and_ordered")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M1 — the tie-break mutant is alive"; exit 1;; *) echo "KILLED: M1";; esac

echo "── M2: widen the snippet window past the contract limit ──"
mutate "src/builtins/sim_env.rs" '
old = "let half = SIM_SNIPPET_MAX_CHARS / 2;"
assert old in src, "M2 anchor missing"
src = src.replace(old, "let half = SIM_SNIPPET_MAX_CHARS;")
'
R=$(run_test "n1070_unit_snippet_window_is_bounded")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M2 — the snippet-limit mutant is alive"; exit 1;; *) echo "KILLED: M2";; esac

echo "── M3: remove the private-corpus refusal (the redact bypass) ──"
mutate "src/memory_typed.rs" '
old = "if matches!(c.label, MemLabel::Private) {"
assert old in src, "M3 anchor missing"
src = src.replace(old, "if false {")
'
R=$(run_test "n1070_private_corpus_is_refused_loudly")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M3 — the privacy-gate mutant is alive"; exit 1;; *) echo "KILLED: M3";; esac

echo "── M4: remove the score floor (zero-score hits leak in) ──"
mutate "src/builtins/sim_env.rs" '
old = "if *score <= 0.0 {"
assert old in src, "M4 anchor missing"
src = src.replace(old, "if false {")
'
R=$(run_test "n1070_search_ranking_is_relevant_and_ordered")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M4 — the score-floor mutant is alive"; exit 1;; *) echo "KILLED: M4";; esac

echo "n1070 mutations: 4/4 KILLED"
