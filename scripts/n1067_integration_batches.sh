#!/bin/bash
# n1067: the local phase-wise reproduction of the test-integration job
# (the sandbox disk does not fit the whole 424-target test tree at once —
# the runner frees gigabytes first; here the exes are dropped per batch).
export PATH="$HOME/.cargo/bin:$PATH"
export CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd /home/z/my-project || exit 1

mapfile -t TARGETS < <(ls tests/*.rs | sed 's|tests/||; s|\.rs||')
echo "root-crate targets: ${#TARGETS[@]}"

BATCH=15
RESULT=/tmp/n1067_integration_results.txt
: > "$RESULT"

# The job's exact skip list (ci.yml test-integration step).
SKIP_ARGS=(--skip crosscheck --skip registry_arity_check --skip llm_cache_contract)

for ((i=0; i<${#TARGETS[@]}; i+=BATCH)); do
  batch=("${TARGETS[@]:i:BATCH}")
  args=()
  for t in "${batch[@]}"; do args+=(--test "$t"); done
  echo "=== batch $((i/BATCH+1)): ${batch[0]} .. ${batch[-1]}" | tee -a "$RESULT"
  cargo test -p metalogos "${args[@]}" --no-fail-fast -- "${SKIP_ARGS[@]}" \
    > /tmp/n1067_batch_out.txt 2>&1
  rc=$?
  res=$(grep -E "^test result:" /tmp/n1067_batch_out.txt | awk '{p+=$4; f+=$6} END {printf "%d passed, %d failed", p, f}')
  echo "rc=$rc  $res" | tee -a "$RESULT"
  if [ "$rc" -ne 0 ] && grep -qE "test result: FAILED|^error" /tmp/n1067_batch_out.txt; then
    grep -E "^test .+ FAILED|panicked at|^error" /tmp/n1067_batch_out.txt | head -8 | tee -a "$RESULT"
    cp /tmp/n1067_batch_out.txt "/tmp/n1067_FAIL_batch$((i/BATCH+1)).txt"
  fi
  # Drop this batch's linked exes (they live under target/debug/build/*/out).
  for t in "${batch[@]}"; do find target/debug/build -name "${t}-*" -type f -delete 2>/dev/null; done
done

echo "=== ALL BATCHES DONE ===" | tee -a "$RESULT"
df -h / | tail -1 | tee -a "$RESULT"
