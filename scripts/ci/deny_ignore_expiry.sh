#!/usr/bin/env bash
# ── №1134 (issue #2384, P0 security): the cargo-deny ignore expiry gate ──
#
# Contract: EVERY entry in deny.toml [advisories].ignore carries a future
# `review YYYY-MM-DD` date inside its reason string. An entry without the
# date, or with a date that is today or in the past, is a STALE exception
# — the exact posture the S2 finding called out (the zip ignores sat with
# review 2026-11-17 for a month after their own removal trigger fired).
#
# Exit 0  — the ignore list is empty, or every entry carries a future review date.
# Exit 1  — a stale/undated entry exists; the offending entry is named.
#
# Usage: deny_ignore_expiry.sh [path-to-deny.toml]   (default: ./deny.toml)
# CI: the `deny-ignore-expiry (blocking)` job in .github/workflows/ci.yml.
set -euo pipefail

DENY_FILE="${1:-deny.toml}"
TODAY="$(date +%Y-%m-%d)"

if [[ ! -f "$DENY_FILE" ]]; then
  echo "deny-ignore-expiry: config file not found: $DENY_FILE" >&2
  exit 1
fi

# Extract the [advisories].ignore = [ ... ] block (up to the closing bracket).
BLOCK="$(awk '
  /^[[:space:]]*ignore[[:space:]]*=[[:space:]]*\[/ { inside=1 }
  inside { print }
  inside && /^\]/ { inside=0 }
' "$DENY_FILE")"

if [[ -z "$BLOCK" ]]; then
  echo "deny-ignore-expiry: no ignore block in $DENY_FILE (or it is empty) — OK"
  exit 0
fi

# Each entry is a TOML inline table on its own line: { id = "RUSTSEC-...", reason = "..." }.
FAIL=0
while IFS= read -r line; do
  ID="$(printf '%s' "$line" | sed -n 's/.*[[:space:]]id[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' || true)"
  REVIEW="$(printf '%s' "$line" | grep -oE 'review [0-9]{4}-[0-9]{2}-[0-9]{2}' | head -1 | sed 's/^review //' || true)"

  if [[ -z "$ID" ]]; then
    echo "deny-ignore-expiry: STALE entry without a parsable id: $line" >&2
    FAIL=1
    continue
  fi

  if [[ -z "$REVIEW" ]]; then
    echo "deny-ignore-expiry: STALE ignore entry '$ID' — no 'review YYYY-MM-DD' date in the reason (naryad 1134 contract)" >&2
    FAIL=1
    continue
  fi

  if [[ "$REVIEW" < "$TODAY" || "$REVIEW" == "$TODAY" ]]; then
    echo "deny-ignore-expiry: EXPIRED ignore entry '$ID' — review date $REVIEW is not in the future (today: $TODAY); renew the review or remove the entry (naryad 1134 contract)" >&2
    FAIL=1
    continue
  fi

  echo "deny-ignore-expiry: entry '$ID' review $REVIEW — OK"
done < <(printf '%s\n' "$BLOCK" | grep -E '\{.*id[[:space:]]*=')

if [[ "$FAIL" -ne 0 ]]; then
  echo "deny-ignore-expiry: the ignore list carries stale exceptions — refusing (blocking gate, naryad 1134)" >&2
  exit 1
fi

echo "deny-ignore-expiry: all ignore entries carry future review dates — OK"
