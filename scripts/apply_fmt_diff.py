#!/usr/bin/env python3
"""Apply a rustfmt --check diff extracted from a GitHub Actions log.
The rustfmt diff is NOT a unified patch: hunks start at 'Diff in
<file>:LINE:' markers, followed by lines whose FIRST char is the tag
(' ' context / '-' old / '+' new). Log lines carry a timestamp prefix
'<ts> ' that must be stripped first. This script splices the hunks
into the target file (bottom-up, verifying the old lines match).
Usage: apply_fmt_diff.py <ci-log-file> <target-file>"""
import re
import sys

log_path, target = sys.argv[1], sys.argv[2]

TS = re.compile(r"^\d{4}-\d{2}-\d{2}T[\d:.]+Z ")
log_lines = []
with open(log_path, encoding="utf-8", errors="replace") as f:
    for raw in f:
        log_lines.append(TS.sub("", raw.rstrip("\n")))

hunks = []  # [(start, [(tag, text)])]
cur = None
for ln in log_lines:
    m = re.match(r"^Diff in .*:(\d+):$", ln)
    if m:
        if cur:
            hunks.append(cur)
        cur = (int(m.group(1)), [])
        continue
    if cur is None:
        continue
    if ln == "" or ln.startswith("##[") or not ln[0] in " -+":
        if cur:
            hunks.append(cur)
            cur = None
        continue
    cur[1].append((ln[0], ln[1:]))
if cur:
    hunks.append(cur)

with open(target, encoding="utf-8") as f:
    content = [l.rstrip("\n") for l in f.readlines()]

applied = skipped = 0
for start, entries in sorted(hunks, key=lambda h: h[0], reverse=True):
    old = [t for tag, t in entries if tag in (" ", "-")]
    new = [t for tag, t in entries if tag in (" ", "+")]
    if not old:
        skipped += 1
        continue
    i = start - 1
    if i < 0 or i + len(old) > len(content):
        print(f"SKIP hunk at {start}: out of range (old {len(old)} lines)")
        skipped += 1
        continue
    if content[i : i + len(old)] != old:
        print(f"MISMATCH hunk at {start}:")
        for a, b in zip(content[i : i + len(old)], old):
            if a != b:
                print("  file: " + repr(a) + "\n  diff: " + repr(b))
        skipped += 1
        continue
    content[i : i + len(old)] = new
    applied += 1

with open(target, "w", encoding="utf-8") as f:
    f.write("\n".join(content) + "\n")
print(f"applied {applied}, skipped {skipped}, of {len(hunks)} hunks")
