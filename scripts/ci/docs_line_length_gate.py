#!/usr/bin/env python3
"""№1138 (gh#2388, A3): the docs line-length gate — the checked-in fact
vs the live tree, movement ONLY DOWN.

The audit 19.12 (REPORT.md, pin d0ca14a, §A3) found 34 lines longer than
1000 chars in docs/limitations.md (11 over 2000): the «cell = mini
article» format let the honest-index numbers drift (the S4 split drift
was one consequence, fixed in №1135). The owner's word 20.12.2026
(«Принимаю твои рекомендации, заводи»): the auditor's mechanical 400-char
limit is REJECTED (the format is a deliberate design choice); the gate is
built on the repo's baseline mechanics, the re-topology is targeted and
loss-free.

Contract (exact sync — the mutation contract of the issue):
  - the SCOPED file set is fixed: docs/limitations.md,
    docs/threat-model.md, docs/security/advisory-2026-11-12.md
    (README is covered by readme_consistency; docs/book by №1135);
  - the baseline file records the number of lines > 1000 chars per file;
  - actual > baseline  → NEW violations = exit 1 (only-down: growth is
    forbidden, the file:line of every new offender is named);
  - actual < baseline  → the fact IMPROVED = exit 1 until the baseline is
    lowered to the new fact IN THE SAME PR (the fact is synced; a stale
    baseline is a drift exactly like a stale number);
  - a scoped file missing from the baseline, or a baseline entry outside
    the scope, is a desync = exit 1.

Usage:
  docs_line_length_gate.py            → the gate (CI + local)
  docs_line_length_gate.py --root DIR → the gate against an alternate
                                        tree root (the mutation-probe
                                        harness for the claim test)
CI: the `docs-line-length (blocking)` job in .github/workflows/ci.yml.
"""

import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
DEFAULT_ROOT = os.path.dirname(os.path.dirname(HERE))
BASELINE_REL = os.path.join("scripts", "ci", "docs_line_length_baseline.txt")

THRESHOLD = 1000

# The fixed scope (the issue's boundary; extending it is a one-line PR
# that lands WITH the measured baseline value for the new file).
SCOPE = (
    "docs/limitations.md",
    "docs/threat-model.md",
    "docs/security/advisory-2026-11-12.md",
)


def parse_baseline(path):
    """(entries, header) — entries: {relpath: count}."""
    entries = {}
    header = []
    for raw in open(path, encoding="utf-8"):
        line = raw.rstrip("\n")
        if line.startswith("#") or not line.strip():
            header.append(line)
            continue
        parts = line.rsplit(" ", 1)
        if len(parts) != 2 or not parts[1].isdigit():
            raise SystemExit(f"baseline format error at: {line!r} (want '<path> <count>')")
        entries[parts[0].strip()] = int(parts[1])
    return entries, header


def main() -> int:
    root = DEFAULT_ROOT
    args = sys.argv[1:]
    if "--root" in args:
        i = args.index("--root")
        root = os.path.abspath(args[i + 1])
        del args[i : i + 2]
    if args:
        print(f"unknown arguments: {args}")
        return 2

    baseline_path = os.path.join(root, BASELINE_REL)
    if not os.path.exists(baseline_path):
        print(f"the baseline file is missing: {BASELINE_REL}")
        return 1
    entries, _header = parse_baseline(baseline_path)

    # scope sync
    missing_scope = [p for p in SCOPE if p not in entries]
    extra = [p for p in entries if p not in SCOPE]
    if missing_scope or extra:
        print("the baseline is out of scope-sync:")
        for p in missing_scope:
            print(f"  missing from the baseline: {p}")
        for p in extra:
            print(f"  not in the scope: {p}")
        return 1

    failures = []
    improvements = []
    for rel in SCOPE:
        path = os.path.join(root, rel)
        if not os.path.exists(path):
            failures.append(f"the scoped file is gone: {rel}")
            continue
        actual = sum(
            1
            for line in open(path, encoding="utf-8", errors="replace")
            if len(line.rstrip("\n")) > THRESHOLD
        )
        allowed = entries[rel]
        if actual > allowed:
            # name every offender above the allowed fact
            seen = 0
            for i, line in enumerate(
                open(path, encoding="utf-8", errors="replace"), 1
            ):
                if len(line.rstrip("\n")) > THRESHOLD:
                    seen += 1
                    if seen > allowed:
                        failures.append(
                            f"{rel}:{i} — a {len(line.rstrip(chr(10)))}-char line over "
                            f"the only-down baseline {allowed} (new violation)"
                        )
        elif actual < allowed:
            improvements.append(
                f"{rel}: the fact is {actual}, the baseline says {allowed} — "
                f"lower the baseline to {actual} in this PR (the fact is synced)"
            )

    if failures:
        print("docs line-length gate: RED (the only-down ratchet)")
        for f in failures:
            print(f"  FAIL: {f}")
        for im in improvements:
            print(f"  note: {im}")
        return 1
    if improvements:
        print("docs line-length gate: RED (a stale-high baseline — the fact moved down)")
        for im in improvements:
            print(f"  SYNC: {im}")
        return 1
    total = sum(entries[r] for r in SCOPE)
    print(f"docs line-length gate: green (the fact is synced, {total} over-threshold line(s) in the scoped set)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
