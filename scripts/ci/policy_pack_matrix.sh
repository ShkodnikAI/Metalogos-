#!/usr/bin/env bash
# ── №1160 (issue #2458, волна W-F): the policy-pack CI matrix ─────────
# The blocking evidence of the DoD: the three live pack files
# (policy/eu.pack, policy/ru.pack, policy/us-ca.pack — DATA 1:1 with
# the seed matrix, ADR-0245 §2.1) run the canonical examples through
# the №1159 flag form (`mlog check --policy=<pack>`), and the
# fail-closed legs are proven IN CI, not only in tests:
#
#   positive ×9  — the three erasure examples (the audited carrier
#                  [forget], the erasure `allow` every live pack
#                  carries) PASS under ALL THREE packs;
#   coverage ×3  — the minimisation example (the audited carrier
#                  [http_post]) PASSES under EU (the data-minimisation
#                  `limit`) and LOUDLY REFUSES under RU and US-CA (the
#                  uncovered carrier — the №845 form, never an implicit
#                  allow); this is the «jurisdictions ≥ 3 in the CI
#                  matrix» fact on the LIVE packs;
#   negative ×2  — a digest-drifted pack (a norm-pointer edit with the
#                  stale digest) and a pack with an unknown
#                  jurisdiction code both REFUSE the run (fail-closed).
#
# Usage: policy_pack_matrix.sh [path-to-mlog]   (cwd = the repo root)
# Exit 0 = every leg behaved; exit 1 = a leg misbehaved (named loudly).
set -u

MLOG="${1:-}"
if [ -z "$MLOG" ]; then
  for cand in target/release/mlog target/debug/mlog; do
    [ -x "$cand" ] && MLOG="$cand" && break
  done
fi
if [ -z "$MLOG" ] || [ ! -x "$MLOG" ]; then
  echo "FAIL: no mlog binary given/found (pass the path as \$1)" >&2
  exit 1
fi

fail() { echo "FAIL: $*" >&2; exit 1; }

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

run_pass() { # run_pass <pack> <example> <what>
  local out rc
  out="$("$MLOG" check --policy="$1" "$2" 2>/dev/null)"
  rc=$?
  [ "$rc" -eq 0 ] || fail "$3: expected exit 0, got $rc"
  printf '%s\n' "$out" | grep -q "\[policy\] verdict: PASS" \
    || fail "$3: the PASS verdict line is missing in: $out"
  echo "ok: $3"
}

run_refuse() { # run_refuse <pack> <example> <grep-pattern> <what>
  local out rc
  out="$("$MLOG" check --policy="$1" "$2" 2>&1)"
  rc=$?
  [ "$rc" -ne 0 ] || fail "$4: expected a non-zero exit (the refusal), got 0"
  printf '%s\n' "$out" | grep -q "$3" \
    || fail "$4: the refusal does not name the cause ('$3'): $out"
  echo "ok: $4 (refused, rc=$rc)"
}

# ── the positive legs: 3 examples × 3 packs = 9 PASS runs ────────────
for ex in erasure_query erasure_days erasure_tool; do
  for pack in eu ru us-ca; do
    run_pass "policy/$pack.pack" "policy/examples/$ex.mlog" \
      "$ex.mlog under policy/$pack.pack"
  done
done

# ── the coverage legs: the jurisdictions ≥ 3 fact on the live packs ──
run_pass "policy/eu.pack" "policy/examples/minimisation_http_post.mlog" \
  "minimisation_http_post.mlog under policy/eu.pack (the limit row covers)"
run_refuse "policy/ru.pack" "policy/examples/minimisation_http_post.mlog" \
  "no rule covers 'http_post' in RU" \
  "minimisation_http_post.mlog under policy/ru.pack (uncovered refusal)"
run_refuse "policy/us-ca.pack" "policy/examples/minimisation_http_post.mlog" \
  "no rule covers 'http_post' in US-CA" \
  "minimisation_http_post.mlog under policy/us-ca.pack (uncovered refusal)"

# ── the negative legs: the fail-closed posture proven in CI ──────────
# leg N1: the digest drift — a norm-pointer edit with the stale digest
sed 's/Art\. 17/Art. 71/' policy/eu.pack > "$tmp/drifted.pack"
grep -q "Art\. 71" "$tmp/drifted.pack" \
  || fail "the drifted-pack fixture did not edit the norm pointer"
run_refuse "$tmp/drifted.pack" "policy/examples/erasure_query.mlog" \
  "drifted from its digest" \
  "the digest-drifted pack refuses"

# leg N2: the unknown jurisdiction — the GOV form is not a valid code
# (the constructor refuses AT LOAD, before the digest even matters);
# the fixture carries a CORRECT digest so the jurisdiction refusal is
# the ONLY possible cause.
US="$(printf '\037')"
row="GOV${US}forget${US}allow${US}Test Norm (fixture, №1160 CI leg)${US}2026-11-03${US}pack/wf-n1160"
canon="v1${US}${row}"
digest="$(printf '%s' "$canon" | sha256sum | cut -d' ' -f1)"
printf '%s\ndigest=%s\n' "$row" "$digest" > "$tmp/gov.pack"
run_refuse "$tmp/gov.pack" "policy/examples/erasure_query.mlog" \
  "not a valid jurisdiction code" \
  "the unknown-jurisdiction pack refuses"

echo "policy-pack-matrix: 9 positive + 3 coverage + 2 negative legs — all behaved"
