#!/usr/bin/env python3
"""Coverage statistics of the battery + detailed kill-set verification."""
import json, os, sys, itertools
from collections import Counter
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib_battery import load_battery, VOCAB, IDX, run_oracle, ConformingOracle
from mutants import MUTANTS

battery = load_battery()

# ---- pair coverage --------------------------------------------------------
join_pairs, meet_pairs = set(), set()
orient_join = Counter()   # (severe_first, less_first)
repeat_req = 0
arity = Counter()
for name, c in battery:
    r = c.get("request")
    if not (isinstance(r, dict) and isinstance(r.get("reasons"), list)):
        continue
    rs = r["reasons"]
    if not all(w in IDX for w in rs):
        continue
    arity[len(rs)] += 1
    if len(rs) != 2:
        continue
    if len(set(rs)) == 1:
        repeat_req += 1
        continue
    i, j = IDX[rs[0]], IDX[rs[1]]
    key = frozenset((rs[0], rs[1]))
    if c["op"] == "join":
        join_pairs.add(key)
        orient_join["severe_first" if i < j else "less_first"] += 1
    elif c["op"] == "meet":
        meet_pairs.add(key)
        orient_join.setdefault("meet_" + ("severe_first" if i < j else "less_first"), 0)
        orient_join["meet_" + ("severe_first" if i < j else "less_first")] += 1

all_pairs = set(frozenset(p) for p in itertools.combinations(VOCAB, 2))
print("join pair files -> distinct pairs:", sum(1 for n, c in battery if c["op"] == "join"), "->", len(join_pairs))
print("meet pair files -> distinct pairs:", sum(1 for n, c in battery if c["op"] == "meet"), "->", len(meet_pairs))
print("meet pairs that are also join pairs (overlap):", len(meet_pairs & join_pairs))
union = join_pairs | meet_pairs
print("union of pinned pairs:", len(union), "of", len(all_pairs), "=> UNPINNED pairs:", len(all_pairs - union))
print("join orientation:", dict(orient_join))
print("requests with a repeated word (join([x,x]) shape):", repeat_req)
print("contract-request arity histogram:", dict(sorted(arity.items())))

# which unpinned pairs (sample)
unpinned = sorted(tuple(sorted(p, key=lambda w: -IDX[w])) for p in (all_pairs - union))
print("sample unpinned pairs (more-severe, less-severe):", unpinned[:10], "...")

# README prose drift
print("\nREADME says: join 'over 46 pairs', meet 'over 20 pairs'; data carries",
      sum(1 for n, c in battery if c["op"] == 'join'), "join files /",
      sum(1 for n, c in battery if c['op'] == 'meet'), "meet files")

# ---- per-mutant kill sets (names only) ------------------------------------
print("\nper-mutant kill sets:")
for cls in MUTANTS:
    m = cls()
    failures, survivors, _ = run_oracle(m, battery, m.name)
    print(f"{m.name} (FAIL {len(failures)}):")
    for n, d in failures:
        print(f"   {n}  :: {d[:110]}")

# ---- m13 deep check: does ANY faithful reading of the law cases post a >=3 reasons array?
print("\nlaw-case word lists:")
for name, c in battery:
    if c["op"].startswith("law_"):
        print("  ", name, c["words"], "|", c["expect"]["law"])
