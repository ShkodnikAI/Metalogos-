#!/usr/bin/env python3
"""Emit the per-mutant runnable scripts m01_*.py .. m16_*.py."""
import os

HERE = os.path.dirname(os.path.abspath(__file__))

TEMPLATE = '''#!/usr/bin/env python3
"""Red-team pass 2026-12-14 — mutant {mid}.

Direction: {note}
Attack surface: conformance/refusal/{{cases,negative}} (120 YAML cases),
black-box, evaluated the way the battery README reads a verdict.
Run: python3 -I {fname} <repo-root-defaults-to-battery-path>
"""
import glob, json, os, sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib_battery import load_battery, run_oracle
from mutants import {cls}

BASE = "/home/z/my-project/conformance/refusal"

if __name__ == "__main__":
    battery = load_battery()
    assert len(battery) == 120, f"floor: expected 120 case files, got {{len(battery)}}"
    m = {cls}()
    failures, survivors, lines = run_oracle(m, battery, m.name)
    print(f"{{m.name}} :: {{m.note}}")
    print(f"failures={{len(failures)}} survivors={{len(survivors)}} of {{len(battery)}}")
    for n, d in failures:
        print("FAIL", n, "::", d)
    if len(sys.argv) > 1 and sys.argv[1] == "-v":
        print("\\n".join(lines))
'''

MUTANTS = [
    ("m01", "M01", "m01_join_less_severe",
     "join returns the LESS severe cause instead of the more severe"),
    ("m02", "M02", "m02_meet_more_severe",
     "meet returns the MORE severe cause instead of the less severe"),
    ("m03", "M03", "m03_join_meet_swapped",
     "join and meet swapped (each answers the other op's severity rule)"),
    ("m04", "M04", "m04_unknown_word_maps_top",
     "an unknown word silently maps to the highest-rank (most severe) word instead of error"),
    ("m05", "M05", "m05_unknown_word_maps_bottom",
     "an unknown word silently maps to the least severe word instead of error"),
    ("m06", "M06", "m06_empty_reasons_deny",
     "the empty reasons list answers deny instead of allow"),
    ("m07", "M07", "m07_verdict_always_allow",
     "the verdict op answers allow for every reasons list"),
    ("m08", "M08", "m08_code_cause_drift",
     "the verdict code and cause drift apart (code=dominant, cause=reasons[-1])"),
    ("m09", "M09", "m09_positional_join_meet",
     "join returns reasons[0] and meet returns reasons[1] (severity ignored, non-commutative)"),
    ("m10", "M10", "m10_join_not_idempotent",
     "join(a,a) returns the next more severe word (idempotence broken)"),
    ("m11", "M11", "m11_html_predicate_swung",
     "the html-lane untrusted predicate is inverted (plain untrusted, llm trusted)"),
    ("m12", "M12", "m12_binding_walk_blind",
     "the binding walk never answers untrusted (source predicate left conforming)"),
    ("m13", "M13", "m13_ternary_plus_allow",
     "requests with >=3 reasons are answered allow (arity boundary probe)"),
    ("m14", "M14", "m14_string_reasons_autowrap",
     "a non-array reasons value is auto-wrapped into a 1-list instead of error"),
    ("m15", "M15", "m15_unknown_op_fallback",
     "an op outside the contract vocabulary silently degrades to verdict semantics"),
    ("m16", "M16", "m16_rank_order_reversed",
     "the canonical rank order is fully reversed (lower index treated as less severe)"),
]

for mid, cls, fname, note in MUTANTS:
    path = os.path.join(HERE, f"{fname}.py")
    with open(path, "w", encoding="utf-8") as f:
        f.write(TEMPLATE.format(mid=mid, cls=cls, fname=fname + ".py", note=note))
    print("wrote", path)
