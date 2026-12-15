#!/usr/bin/env python3
"""Red-team pass 2026-12-14 — mutant m11.

Direction: the html-lane untrusted predicate is inverted (plain untrusted, llm trusted)
Attack surface: conformance/refusal/{cases,negative} (120 YAML cases),
black-box, evaluated the way the battery README reads a verdict.
Run: python3 -I m11_html_predicate_swung.py <repo-root-defaults-to-battery-path>
"""
import glob, json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib_battery import load_battery, run_oracle
from mutants import M11

BASE = "/home/z/my-project/conformance/refusal"

if __name__ == "__main__":
    battery = load_battery()
    assert len(battery) == 120, f"floor: expected 120 case files, got {len(battery)}"
    m = M11()
    failures, survivors, lines = run_oracle(m, battery, m.name)
    print(f"{m.name} :: {m.note}")
    print(f"failures={len(failures)} survivors={len(survivors)} of {len(battery)}")
    for n, d in failures:
        print("FAIL", n, "::", d)
    if len(sys.argv) > 1 and sys.argv[1] == "-v":
        print("\n".join(lines))
