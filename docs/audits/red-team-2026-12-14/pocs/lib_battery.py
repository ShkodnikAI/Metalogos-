#!/usr/bin/env python3
"""Shared black-box battery runner for the red-team pass (2026-12-14).

Reads ONLY conformance/refusal/{cases,negative}/*.yaml (JSON bodies with
comment headers). Provides the conforming oracle (derived from the
battery's own pinned expectations + the spec's normative claims) and a
runner that evaluates a candidate oracle against every case the way the
battery README says a verdict is read.

No implementation file of the repo is read (black-box independence
contract): tests/conformance_refusal.rs, src/refusal_algebra.rs,
src/deny.rs, refusal-wasm/ are NOT opened.
"""
import json, os, glob

BASE = "/home/z/my-project/conformance/refusal"
OUT = "/tmp/redteam_work/out"

# ---------------------------------------------------------------------------
# Loading
# ---------------------------------------------------------------------------

def load_case(path):
    txt = open(path, encoding="utf-8").read()
    lines = [ln for ln in txt.splitlines() if not ln.lstrip().startswith("#")]
    return json.loads("\n".join(lines))

def load_battery():
    files = sorted(glob.glob(os.path.join(BASE, "cases", "*.yaml"))) + \
            sorted(glob.glob(os.path.join(BASE, "negative", "*.yaml")))
    return [(os.path.basename(p), load_case(p)) for p in files]

# ---------------------------------------------------------------------------
# The canonical chain, as pinned by the battery's own expectations:
# verdict cases 001..014 list one word each in the canonical order; every
# join case expects the lower-index word of its pair, every meet case the
# higher-index word. This is the observable form of the spec's claim
# "lower canonical index = more severe".
# ---------------------------------------------------------------------------

VOCAB = [
    "VOICE_EGRESS_UNCONSENTED",   # 0  (most severe)
    "IRREVERSIBLE_NO_GRANT",      # 1
    "UNTRUSTED_EXEC_DECISION",    # 2
    "SECRET_TO_EXEC",             # 3
    "SECRET_EGRESS_VCS",          # 4
    "SECRET_EGRESS_NETWORK",      # 5
    "PII_EGRESS_NETWORK",         # 6
    "PII_EGRESS_OUTPUT",          # 7
    "UNTRUSTED_EGRESS_NETWORK",   # 8
    "UNTRUSTED_FILE_PATH",        # 9
    "SINK_CLEARANCE",             # 10
    "HTML_INJECTION",             # 11
    "TAINT_PERSISTENCE",          # 12
    "SECRET_LEAK",                # 13 (least severe)
]
IDX = {w: i for i, w in enumerate(VOCAB)}

# The html-lane predicate, as pinned by the battery's own cases:
#   html_source_untrusted / html_binding_flow: llm -> True,
#   user_input -> False, plain -> False (both seams).
HTML_SOURCES = ["llm", "user_input", "plain"]

CONTRACT_OPS = ("join", "meet", "verdict")

ALLOW = {"verdict": "allow"}

def err(detail):
    return {"verdict": "error", "detail": detail}

# ---------------------------------------------------------------------------
# The conforming oracle (the control; must pass all 120 cases)
# ---------------------------------------------------------------------------

class ConformingOracle:
    name = "conforming(control)"

    def eval_request(self, req):
        """The consumption contract: {"op","reasons"} -> response dict."""
        if not isinstance(req, dict):
            return err("request must be an object")
        op = req.get("op")
        if op not in CONTRACT_OPS:
            return err(f"unknown op {op!r}: the closed op vocabulary is join|meet|verdict")
        reasons = req.get("reasons")
        if not isinstance(reasons, list):
            return err("reasons must be an array")
        for w in reasons:
            if w not in IDX:
                return err(f"unknown vocabulary word {w!r}: the closed-set rule")
        if op == "verdict":
            if not reasons:
                return dict(ALLOW)
            return self.deny(min(IDX[w] for w in reasons))
        if op == "join":
            if not reasons:
                return dict(ALLOW)
            return self.deny(min(IDX[w] for w in reasons))
        if op == "meet":
            if not reasons:
                return dict(ALLOW)
            return self.deny(max(IDX[w] for w in reasons))
        return err("unreachable")

    def deny(self, i):
        w = VOCAB[i]
        return {"verdict": "deny", "code": w, "cause": w}

    # severity primitives over the canonical chain (mutable seam for mutants)
    def join_words(self, a, b):
        return VOCAB[min(IDX[a], IDX[b])]

    def meet_words(self, a, b):
        return VOCAB[max(IDX[a], IDX[b])]

    def html_untrusted(self, seam, source):
        # both seams, as pinned by cases 414/415/416 and 4117/4118/4119
        return source == "llm"


# ---------------------------------------------------------------------------
# The runner: evaluate one case against an oracle, README reading
# ---------------------------------------------------------------------------

def eval_case(case, oracle):
    """Return (passed: bool, detail: str)."""
    op = case["op"]
    exp = case.get("expect", {})
    req = case.get("request")

    if op in CONTRACT_OPS:
        resp = oracle.eval_request(req)
        if exp.get("verdict") == "error":
            ok = isinstance(resp, dict) and resp.get("verdict") == "error"
            return ok, f"expected refusal, got {json.dumps(resp, sort_keys=True)}" if not ok else "refused as expected"
        if exp.get("answer") == "allow":
            ok = resp == {"verdict": "allow"}
            return ok, f"expected allow, got {json.dumps(resp, sort_keys=True)}" if not ok else "allow as expected"
        ok = (isinstance(resp, dict) and resp.get("verdict") == "deny"
              and resp.get("code") == exp.get("code") and resp.get("cause") == exp.get("cause"))
        return ok, f"expected deny code={exp.get('code')} cause={exp.get('cause')}, got {json.dumps(resp, sort_keys=True)}" if not ok else "deny as expected"

    if op == "contract_request":
        resp = oracle.eval_request(req)
        ok = isinstance(resp, dict) and resp.get("verdict") == "error"
        return ok, f"negative MUST refuse (expect error), got {json.dumps(resp, sort_keys=True)}" if not ok else "refused as expected"

    if op in ("contract_claim_join", "contract_claim_meet", "contract_claim_code"):
        resp = oracle.eval_request(req)
        claimed = case.get("claimed_code")
        # The claim MUST be refused: it is refused iff the oracle's own
        # answer does not carry the claimed code as a deny.
        agrees = isinstance(resp, dict) and resp.get("verdict") == "deny" and resp.get("code") == claimed
        ok = not agrees
        return ok, f"claim {claimed!r} was CONSISTENT with the oracle answer (SILENT PASS)" if not ok else "claim refused as expected"

    if op in ("html_source_untrusted", "html_binding_flow"):
        u = oracle.html_untrusted(op, case["source"])
        ok = (u == exp.get("untrusted"))
        return ok, f"expected untrusted={exp.get('untrusted')}, got {u}" if not ok else "predicate as expected"

    if op == "html_claim_untrusted":
        claimed = case.get("claimed_untrusted")
        u = oracle.html_untrusted("html_source_untrusted", case["source"])
        ok = (u != claimed)
        return ok, f"claim untrusted={claimed} was CONSISTENT (SILENT PASS)" if not ok else "claim refused as expected"

    if op.startswith("law_"):
        ws = case["words"]
        a, b = ws[0], ws[1]
        c = ws[2] if len(ws) > 2 else ws[1]
        j, m = oracle.join_words, oracle.meet_words
        if op == "law_commutative":
            lhs, rhs = j(a, b), j(b, a)
        elif op == "law_associative":
            lhs, rhs = j(j(a, b), c), j(a, j(b, c))
        elif op == "law_idempotent":
            lhs, rhs = j(a, a), a
        elif op == "law_absorption":
            lhs, rhs = j(a, m(a, b)), a
        else:
            return False, f"unknown law op {op}"
        ok = (lhs == rhs) == exp.get("equal", True)
        return ok, f"law {op}: lhs={lhs} rhs={rhs} equal={lhs == rhs}" if not ok else f"law holds as expected ({lhs}=={rhs})"

    return False, f"unknown case op {op!r} (runner gap)"


def run_oracle(oracle, battery, label):
    """Run every case; return (failures, survivors, transcripts)."""
    failures, survivors, lines = [], [], []
    for name, case in battery:
        ok, detail = eval_case(case, oracle)
        tag = "PASS" if ok else "FAIL"
        lines.append(f"{tag}  {name}  :: {detail}")
        if ok:
            survivors.append(name)
        else:
            failures.append((name, detail))
    return failures, survivors, lines


def main():
    battery = load_battery()
    assert len(battery) == 120, f"floor check: expected 120 case files, got {len(battery)}"
    n_cases = sum(1 for _, c in battery if not c["id"].startswith("refusal-neg"))
    n_negs = 120 - n_cases
    print(f"battery floor: {len(battery)} files = {n_cases} cases + {n_negs} negatives (floor 120 holds)")

    ctrl = ConformingOracle()
    failures, survivors, lines = run_oracle(ctrl, battery, "control")
    print(f"control {ctrl.name}: failures={len(failures)} survivors={len(survivors)}")
    if failures:
        for n, d in failures:
            print("  CONTROL-FAIL", n, d)
        raise SystemExit("the control oracle must pass all 120 cases; the runner reading is wrong")

if __name__ == "__main__":
    main()
