#!/usr/bin/env bash
# Naryad №1072: the mutation verification for the sim_env harness.
# Every mutant MUST be killed by the contract tests (red → green): the
# driver applies one injection to the working file, runs the 1072 tests,
# and expects a FAILURE (a surviving mutant is a hole). The working tree
# is restored after EVERY mutant (the EXIT trap too).
set -euo pipefail
cd "$(dirname "$0")/.."
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_TEST_DEBUG=0
restore() { git checkout -- src/builtins/sim_env.rs; }
trap restore EXIT
run_test() { # (test filter) -> prints the cargo test result line
  # A FAILING test is the EXPECTED mutation outcome, so cargo's non-zero
  # exit must not trip `set -e`.
  ( cargo test --test naryad_1072_sim_env "$1" 2>&1 | grep -E "test result" | head -1 || true )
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

echo "── M1: drop the retriever config from the composition hash ──"
mutate "src/builtins/sim_env.rs" '
old = """    lines.push_str(&manifest_line(serde_json::json!({
        "kind": "retriever",
        "lane": "fts-bm25",
        "k": retriever_k,
    })));"""
assert old in src, "M1 anchor missing"
src = src.replace(old, "")
'
R=$(run_test "n1072_hash_any_change_moves_the_hash")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M1 — the k-sensitivity mutant is alive"; exit 1;; *) echo "KILLED: M1";; esac

echo "── M2: the pass-rate fabricates a perfect score ──"
mutate "src/builtins/sim_env.rs" '
old = "passed as f64 / total as f64"
assert old in src, "M2 anchor missing"
src = src.replace(old, "1.0")
'
R=$(run_test "n1072_run_core_pass_rate_and_determinism")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M2 — the pass-rate mutant is alive"; exit 1;; *) echo "KILLED: M2";; esac

echo "── M3: remove the rubric-question refusal ──"
mutate "src/builtins/sim_env.rs" '
old = "if fields.contains_key(\"rubric\") {"
assert old in src, "M3 anchor missing"
src = src.replace(old, "if false {")
'
R=$(run_test "n1072_build_gates_are_loud")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M3 — the rubric-gate mutant is alive"; exit 1;; *) echo "KILLED: M3";; esac

echo "── M4: reverse the question order (the run determinism) ──"
mutate "src/builtins/sim_env.rs" '
old = "for q in &env.questions[..total] {"
assert old in src, "M4 anchor missing"
src = src.replace(old, "for q in env.questions[..total].iter().rev() {")
'
R=$(run_test "n1072_run_core_pass_rate_and_determinism")
echo "$R"
restore
case "$R" in *"0 failed"*) echo "SURVIVED: M4 — the order-determinism mutant is alive"; exit 1;; *) echo "KILLED: M4";; esac

echo "n1072 mutations: 4/4 KILLED"
