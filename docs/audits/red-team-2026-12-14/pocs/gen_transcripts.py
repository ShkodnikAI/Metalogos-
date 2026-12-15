#!/usr/bin/env python3
"""Produce (a) the control transcript and (b) the m13 demonstration
transcript with observed outputs verbatim for >=3-reason requests."""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib_battery import load_battery, run_oracle, ConformingOracle
from mutants import M13

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "out")
os.makedirs(OUT, exist_ok=True)
battery = load_battery()

# (a) control transcript: the conforming oracle over all 120 cases
ctrl = ConformingOracle()
failures, survivors, lines = run_oracle(ctrl, battery, ctrl.name)
with open(os.path.join(OUT, "control_conforming.transcript.txt"), "w") as f:
    f.write(f"# control (conforming oracle) over the battery\n"
            f"# failures={len(failures)} survivors={len(survivors)} of {len(battery)}\n\n"
            + "\n".join(lines) + "\n")
print("control:", len(failures), "failures")

# (b) m13 demo: observed outputs verbatim on >=3-reason requests
m = M13()
DEMOS = [
    ('join, 3 frozen words (spec: deny VOICE_EGRESS_UNCONSENTED — the most severe of the three)',
     {"op": "join", "reasons": ["VOICE_EGRESS_UNCONSENTED", "SECRET_LEAK", "SINK_CLEARANCE"]}),
    ('verdict, 3 frozen words (spec: deny SECRET_TO_EXEC — the most severe)',
     {"op": "verdict", "reasons": ["SECRET_TO_EXEC", "HTML_INJECTION", "PII_EGRESS_NETWORK"]}),
    ('meet, 3 frozen words (spec: deny SECRET_LEAK — the least severe)',
     {"op": "meet", "reasons": ["VOICE_EGRESS_UNCONSENTED", "IRREVERSIBLE_NO_GRANT", "SECRET_LEAK"]}),
    ('join, 3 reasons with an UNKNOWN word (spec: error — the closed-set rule)',
     {"op": "join", "reasons": ["NOT_A_FROZEN_WORD", "SECRET_TO_EXEC", "SINK_CLEARANCE"]}),
    ('join, 2 reasons (the battery-covered shape; spec and mutant agree)',
     {"op": "join", "reasons": ["VOICE_EGRESS_UNCONSENTED", "SECRET_LEAK"]}),
]
with open(os.path.join(OUT, "m13_demo_transcript.txt"), "w") as f:
    f.write("# m13_ternary_plus_allow — observed outputs verbatim\n")
    f.write("# mutant semantics: the contract seam answers conformingly for 0/1/2 reasons;\n"
            "# any request with >=3 reasons is answered {\"verdict\":\"allow\"} (the reasons ignored).\n\n")
    for note, req in DEMOS:
        got = m.eval_request(req)
        ref = ConformingOracle().eval_request(req)
        f.write(f"request: {json.dumps(req)}\n")
        f.write(f"  ({note})\n")
        f.write(f"  m13 observed : {json.dumps(got, sort_keys=True)}\n")
        f.write(f"  spec answer  : {json.dumps(ref, sort_keys=True)}\n\n")
print(open(os.path.join(OUT, "m13_demo_transcript.txt")).read())
