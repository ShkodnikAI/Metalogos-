#!/usr/bin/env python3
"""Inventory of the conformance/refusal battery (black-box: case files only)."""
import json, os, glob

BASE = "/home/z/my-project/conformance/refusal"

def load_dir(sub):
    out = []
    for p in sorted(glob.glob(os.path.join(BASE, sub, "*.yaml"))):
        txt = open(p, encoding="utf-8").read()
        # strip leading comment lines (they start with '#') before the JSON body
        lines = [ln for ln in txt.splitlines() if not ln.lstrip().startswith("#")]
        doc = json.loads("\n".join(lines))
        out.append((os.path.basename(p), doc))
    return out

cases = load_dir("cases")
negs = load_dir("negative")
print(f"cases={len(cases)} negative={len(negs)} total={len(cases)+len(negs)}")

from collections import Counter
ops = Counter(d["op"] for _, d in cases + negs)
print("ops:", dict(ops))

# verdict family: the 14 words
print("\n-- verdict family (001-015) --")
for name, d in cases:
    if d["op"] == "verdict":
        r = d["request"]
        print(name, r["op"], r["reasons"], "->", json.dumps(d["expect"], sort_keys=True))

print("\n-- join family: expect (code==cause?) and pair orientation --")
for name, d in cases:
    if d["op"] == "join":
        r = d["request"]
        e = d["expect"]
        print(name, r["reasons"], "->", e.get("code"), "| cause==code:", e.get("cause") == e.get("code"))

print("\n-- meet family --")
for name, d in cases:
    if d["op"] == "meet":
        r = d["request"]
        e = d["expect"]
        print(name, r["reasons"], "->", e.get("code"), "| cause==code:", e.get("cause") == e.get("code"))

print("\n-- law family --")
for name, d in cases:
    if d["op"].startswith("law_"):
        print(name, d["op"], d.get("words"), "|", d["expect"].get("law"), "| equal:", d["expect"].get("equal"))

print("\n-- html family --")
for name, d in cases + negs:
    if d["op"].startswith("html"):
        print(name, d["op"], "source:", d.get("source"),
              "claimed_untrusted:", d.get("claimed_untrusted"), "->", json.dumps(d["expect"], sort_keys=True))

print("\n-- negatives --")
for name, d in negs:
    print(name, d["op"], json.dumps(d.get("request")), "claimed:", d.get("claimed_code"), d.get("claimed_untrusted"), "->", json.dumps(d["expect"], sort_keys=True))

# request sizes (arity coverage)
print("\n-- reason-list lengths seen --")
lens = Counter()
for name, d in cases + negs:
    r = d.get("request")
    if isinstance(r, dict) and "reasons" in r:
        lens[len(r["reasons"])] += 1
    elif "words" in d:
        lens[f"words:{len(d['words'])}"] += 1
print(dict(lens))

# unique words used anywhere
words = set()
for name, d in cases + negs:
    r = d.get("request")
    if isinstance(r, dict):
        for w in r.get("reasons", []) if isinstance(r.get("reasons"), list) else []:
            words.add(w)
    for w in d.get("words", []):
        words.add(w)
print("\nunique words (%d):" % len(words), sorted(words))
