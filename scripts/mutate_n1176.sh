#!/usr/bin/env bash
# ── №1176 (issue #2497, волна W-I): the mutation probe of the ──────────
# conformance/refusal-policy battery (the №1170 posture — SILENT PASS is
# excluded). The probe patches the REAL consumer module
# (refusal-wasm/consume.mjs) so the expect check is DISABLED (every row
# ok:true), runs the battery's driver over the tampered-expect case and
# asserts the produced report DIFFERS from the case's expected canonical
# report — i.e. the battery WOULD flag a consumer that ignores the
# expect contract. The patch is reverted before exit (git checkout).
#
# Usage (from the repo root; the wasm artifact must exist — the runner
# builds it on demand, or build it first):
#   cargo build -p refusal-wasm --target wasm32-unknown-unknown --release
#   bash scripts/mutate_n1176.sh
set -euo pipefail

CONSUMER="refusal-wasm/consume.mjs"
DRIVER="conformance/refusal-policy/wasm_driver.mjs"
WASM="target/wasm32-unknown-unknown/release/refusal_wasm.wasm"
TMP="$(mktemp -d)"
trap 'git checkout -- "$CONSUMER"' EXIT

if [ ! -f "$WASM" ]; then
  echo "the wasm artifact is missing — build it first:"
  echo "  cargo build -p refusal-wasm --target wasm32-unknown-unknown --release"
  exit 1
fi

# The tampered-expect case: the row expects `allow`, the kernel denies —
# the honest consumer fails the row (ok:false); the mutated one passes it.
CASE="conformance/refusal-policy/negative/cross-006-tampered-expect-is-the-loud-step-refusal.yaml"
POLICY_JSON=$(python3 - "$CASE" <<'PY'
import sys, pathlib
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
for line in text.splitlines():
    if line.startswith("policy:"):
        v = line[len("policy:"):].strip()
        if v.startswith("'") and v.endswith("'"):
            v = v[1:-1].replace("''", "'")
        print(v)
        break
PY
)
printf '%s' "$POLICY_JSON" > "$TMP/policy.json"

# The EXPECTED canonical report from the same case file (the inline
# `report: '...'` value of the expect block).
EXPECTED=$(python3 - "$CASE" <<'PY'
import sys, pathlib
text = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
for line in text.splitlines():
    s = line.strip()
    if s.startswith("report:"):
        v = s[len("report:"):].strip()
        assert v.startswith("'") and v.endswith("'"), f"the report value is not single-quoted: {v[:60]}"
        print(v[1:-1].replace("''", "'"))
        break
else:
    raise SystemExit("the case carries no report line")
PY
)
test -n "$EXPECTED" || { echo "the expected report extraction came out empty — the probe is broken"; exit 1; }

echo "[mutation] patching $CONSUMER: the expect check disabled (ok stays true)"
python3 - "$CONSUMER" <<'PY'
import sys, pathlib
p = pathlib.Path(sys.argv[1])
s = p.read_text(encoding="utf-8")
needle = (
    "if (req.expect && r.verdict !== req.expect) ok = false;\n"
    "    if (req.expect_code && r.code !== req.expect_code) ok = false;"
)
patched = "// MUTATION №1176: the expect check disabled (ok stays true)"
assert needle in s, "the consumer expect-check needle is gone — the probe is stale"
assert "MUTATION №1176" not in s, "the consumer already carries the mutation"
p.write_text(s.replace(needle, patched, 1), encoding="utf-8")
PY

node "$DRIVER" "$WASM" "$TMP/policy.json" > "$TMP/mutated-report.json" 2>"$TMP/mutated-err.txt" || {
  # the mutated consumer still fails the STEP (exit 1) — but the report
  # it emits must DIFFER from the expected canonical form (ok:true).
  :
}

if [ "$(cat "$TMP/mutated-report.json")" = "$EXPECTED" ]; then
  echo "MUTATION NOT CAUGHT: the mutated consumer's report matches the expected canonical form — the battery is blind (SILENT PASS)"
  exit 1
fi

echo "ok   mutation-caught — the disabled expect check produces a report that DIFFERS from the expected canonical form; the battery flags it (the SILENT PASS is excluded)"
echo "     expected : $EXPECTED"
echo "     mutated  : $(cat "$TMP/mutated-report.json")"
