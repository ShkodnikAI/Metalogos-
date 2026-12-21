#!/usr/bin/env python3
"""№1137 (gh#2387, S6): the pre-release dependency revisit gate.

Contract: every REVISIT marker in a Cargo.toml carries a FUTURE date in
the `REVISIT(YYYY-MM-DD):` form. A marker with a date that is today or
in the past is a STALE revisit commitment — the exact posture the S6
finding called out (the imap 3.0-alpha comment carried «Revisit when
imap 3.0 stable ships» with NO date and NO mechanism: the risk marker
could sit in production unnoticed for years).

The semantics mirror deny_ignore_expiry.sh (№1134): an exception lives,
while its term lives. When the date fires, the naryad that re-derives
the choice bumps the marker forward (or removes the pre-release line
altogether) IN THE SAME PR — the gate may never be muted by deleting a
marker without a replacement decision.

Scanned files: every Cargo.toml in the repo (the root workspace file
and the member crates') — a pre-release dependency may live in any
manifest.

Exit 0  — no REVISIT markers, or every marker carries a future date.
Exit 1  — a stale or undated marker exists; the file:line is named.

Usage: dependency_revisit_gate.py [--check]     (the default = the gate)
CI: the `dependency-revisit (blocking)` job in .github/workflows/ci.yml.
"""

import datetime
import glob
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))

# The dated marker form. Case-sensitive: the prose "Revisit ..." in
# comments is a human note, not a machine commitment.
MARKER_RE = re.compile(r'REVISIT\((\d{4}-\d{2}-\d{2})\)')
# Any bare REVISIT token that is NOT the dated form — an undated marker.
BARE_RE = re.compile(r'\bREVISIT\b')


def manifests():
    for path in sorted(glob.glob(os.path.join(ROOT, '**', 'Cargo.toml'), recursive=True)):
        if '/target/' in path:
            continue
        yield path


def main() -> int:
    today = datetime.date.today()
    failures = []
    markers = []
    for path in manifests():
        rel = os.path.relpath(path, ROOT)
        for i, line in enumerate(open(path, encoding='utf-8', errors='replace')):
            m = MARKER_RE.search(line)
            if m:
                try:
                    date = datetime.date.fromisoformat(m.group(1))
                except ValueError:
                    failures.append(f'{rel}:{i + 1}: REVISIT marker with an unparsable date: {m.group(1)!r}')
                    continue
                markers.append((rel, i + 1, date))
                if date <= today:
                    failures.append(
                        f'{rel}:{i + 1}: STALE revisit commitment — REVISIT({date}) is today or in the past; '
                        're-derive the choice and bump (or remove) the exception IN THIS PR'
                    )
            elif BARE_RE.search(line):
                failures.append(
                    f'{rel}:{i + 1}: UNDATED revisit marker — the form is REVISIT(YYYY-MM-DD): ...'
                )

    if not markers and not failures:
        print('dependency-revisit: no REVISIT markers in any Cargo.toml — OK')
        return 0
    if failures:
        print('DEPENDENCY REVISIT GATE FAILED (№1137, S6; the deny-ignore-expiry semantics: an exception lives, while its term lives):')
        for f in failures:
            print(f'  {f}')
        return 1
    print(f'dependency-revisit: {len(markers)} marker(s), every date in the future — OK')
    for rel, line, date in markers:
        print(f'  {rel}:{line}: REVISIT({date}) OK')
    return 0


if __name__ == '__main__':
    sys.exit(main())
