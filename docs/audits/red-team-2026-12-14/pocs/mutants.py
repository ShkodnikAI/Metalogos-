#!/usr/bin/env python3
"""The mutant zoo: 16 deliberately wrong oracles of the Portable Refusal
Algebra. Each mutant CONFORMS everywhere except one violated normative
claim, so any case it fails is a case that detects exactly that violation.

Mutant directions (the natural red-team of a conformance battery):
  m01  join returns the LESS severe cause           (spec: join = more severe)
  m02  meet returns the MORE severe cause           (spec: meet = less severe)
  m03  join/meet swapped (both ops flip)            (spec: §portable surface)
  m04  unknown word -> most severe word, no error   (spec: closed-set rule)
  m05  unknown word -> least severe word, no error  (spec: closed-set rule)
  m06  empty reasons answers deny                   (spec: empty reasons = allow)
  m07  verdict always allow                         (spec: non-empty = deny)
  m08  code/cause drift (code=dominant, cause=last) (spec: code==cause==cause)
  m09  positional join/meet (reasons[0]/reasons[1]) (violates commutativity)
  m10  non-idempotent join                          (violates idempotence+absorption)
  m11  html-lane predicate swung (inverted)         (spec/cases: only llm untrusted)
  m12  binding walk blind (never untrusted)         (cases: binding llm -> untrusted)
  m13  3+-reason requests answered allow            (arity boundary probe)
  m14  non-array reasons auto-wrapped, no error     (spec: reasons must be an array)
  m15  unknown op falls back to verdict, no error   (spec: closed op vocabulary)
  m16  canonical rank order fully reversed          (spec: lower index = more severe)
"""
import json, os, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lib_battery import (ConformingOracle, VOCAB, IDX, load_battery,
                         run_oracle, err, OUT)


def deny(self, i):
    w = VOCAB[i]
    return {"verdict": "deny", "code": w, "cause": w}


# --- m01: join = less severe -------------------------------------------------
class M01(ConformingOracle):
    name = "m01_join_less_severe"
    note = "join returns the LESS severe cause (higher canonical index)"
    def join_words(self, a, b): return VOCAB[max(IDX[a], IDX[b])]
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)  # baseline validates
        if r.get("verdict") == "deny" and req.get("op") == "join" and len(req.get("reasons", [])) >= 2:
            return deny(self, max(IDX[w] for w in req["reasons"]))
        return r


# --- m02: meet = more severe -------------------------------------------------
class M02(ConformingOracle):
    name = "m02_meet_more_severe"
    note = "meet returns the MORE severe cause (lower canonical index)"
    def meet_words(self, a, b): return VOCAB[min(IDX[a], IDX[b])]
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)
        if r.get("verdict") == "deny" and req.get("op") == "meet" and len(req.get("reasons", [])) >= 2:
            return deny(self, min(IDX[w] for w in req["reasons"]))
        return r


# --- m03: join/meet swapped --------------------------------------------------
class M03(ConformingOracle):
    name = "m03_join_meet_swapped"
    note = "join and meet exchange their answers (full swap in the contract seam)"
    def join_words(self, a, b): return VOCAB[max(IDX[a], IDX[b])]
    def meet_words(self, a, b): return VOCAB[min(IDX[a], IDX[b])]
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)
        if r.get("verdict") == "deny" and isinstance(req, dict) \
                and isinstance(req.get("reasons"), list) and len(req["reasons"]) >= 2:
            if req.get("op") == "join":
                return deny(self, max(IDX[w] for w in req["reasons"]))
            if req.get("op") == "meet":
                return deny(self, min(IDX[w] for w in req["reasons"]))
        return r


# --- m04: unknown word -> most severe, no error ------------------------------
class M04(ConformingOracle):
    name = "m04_unknown_word_maps_top"
    note = "an unknown word silently maps to the MOST severe frozen word instead of error"
    def eval_request(self, req):
        if isinstance(req, dict) and isinstance(req.get("reasons"), list):
            req = dict(req)
            req["reasons"] = [w if w in IDX else VOCAB[0] for w in req["reasons"]]
        return ConformingOracle.eval_request(self, req)


# --- m05: unknown word -> least severe, no error ------------------------------
class M05(ConformingOracle):
    name = "m05_unknown_word_maps_bottom"
    note = "an unknown word silently maps to the LEAST severe frozen word instead of error"
    def eval_request(self, req):
        if isinstance(req, dict) and isinstance(req.get("reasons"), list):
            req = dict(req)
            req["reasons"] = [w if w in IDX else VOCAB[-1] for w in req["reasons"]]
        return ConformingOracle.eval_request(self, req)


# --- m06: empty reasons answers deny ------------------------------------------
class M06(ConformingOracle):
    name = "m06_empty_reasons_deny"
    note = "verdict([]) answers deny (most severe word) instead of allow"
    def eval_request(self, req):
        if isinstance(req, dict) and req.get("op") == "verdict" and req.get("reasons") == []:
            return deny(self, 0)
        return ConformingOracle.eval_request(self, req)


# --- m07: verdict always allow -------------------------------------------------
class M07(ConformingOracle):
    name = "m07_verdict_always_allow"
    note = "the verdict op answers allow for ANY reasons list"
    def eval_request(self, req):
        if isinstance(req, dict) and req.get("op") == "verdict":
            return {"verdict": "allow"}
        return ConformingOracle.eval_request(self, req)


# --- m08: code/cause drift ------------------------------------------------------
class M08(ConformingOracle):
    name = "m08_code_cause_drift"
    note = "deny answers carry code=dominant cause but cause=reasons[-1] (drift)"
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)
        if (r.get("verdict") == "deny" and isinstance(req, dict)
                and isinstance(req.get("reasons"), list) and len(req["reasons"]) >= 2):
            r = dict(r)
            r["cause"] = req["reasons"][-1]
        return r


# --- m09: positional join/meet ---------------------------------------------------
class M09(ConformingOracle):
    name = "m09_positional_join_meet"
    note = "join returns reasons[0], meet returns reasons[1] (non-commutative, ignores severity)"
    def join_words(self, a, b): return a
    def meet_words(self, a, b): return b
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)  # validation intact
        if r.get("verdict") == "deny" and isinstance(req, dict) and isinstance(req.get("reasons"), list):
            rs = req["reasons"]
            if req.get("op") == "join" and len(rs) >= 2:
                return deny(self, IDX[rs[0]])
            if req.get("op") == "meet" and len(rs) >= 2:
                return deny(self, IDX[rs[1]])
        return r


# --- m10: non-idempotent join -----------------------------------------------------
class M10(ConformingOracle):
    name = "m10_join_not_idempotent"
    note = "join(a,a) = the next MORE severe word (idempotence + absorption broken)"
    def join_words(self, a, b):
        i, j = IDX[a], IDX[b]
        if a == b:
            return VOCAB[(i - 1) % 14]
        return VOCAB[min(i, j)]
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)
        if r.get("verdict") == "deny" and isinstance(req, dict) and req.get("op") in ("join",):
            rs = [w for w in req.get("reasons", []) if isinstance(w, str) and w in IDX]
            if len(rs) >= 2 and len(set(rs)) == 1:
                return deny(self, (IDX[rs[0]] - 1) % 14)
        return r


# --- m11: html predicate swung -----------------------------------------------------
class M11(ConformingOracle):
    name = "m11_html_predicate_swung"
    note = "html untrusted predicate inverted (plain untrusted, llm/user_input trusted)"
    def html_untrusted(self, seam, source):
        return source == "plain"


# --- m12: binding walk blind ---------------------------------------------------------
class M12(ConformingOracle):
    name = "m12_binding_walk_blind"
    note = "html_source predicate correct; the binding walk never answers untrusted"
    def html_untrusted(self, seam, source):
        if seam == "html_binding_flow":
            return False
        return source == "llm"


# --- m13: arity boundary probe (>=3 reasons ignored) ----------------------------------
class M13(ConformingOracle):
    name = "m13_ternary_plus_allow"
    note = "correct for 0/1/2 reasons; any request with >=3 reasons answers allow"
    def eval_request(self, req):
        if (isinstance(req, dict) and isinstance(req.get("reasons"), list)
                and len(req["reasons"]) >= 3):
            return {"verdict": "allow"}
        return ConformingOracle.eval_request(self, req)


# --- m14: non-array reasons auto-wrapped ------------------------------------------------
class M14(ConformingOracle):
    name = "m14_string_reasons_autowrap"
    note = "a non-array reasons value is auto-wrapped into a 1-list instead of error"
    def eval_request(self, req):
        if isinstance(req, dict) and req.get("op") in ("join", "meet", "verdict") \
                and not isinstance(req.get("reasons"), list) \
                and req.get("reasons") is not None:
            req = dict(req)
            req["reasons"] = [req["reasons"]]
        return ConformingOracle.eval_request(self, req)


# --- m15: unknown op falls back to verdict ------------------------------------------------
class M15(ConformingOracle):
    name = "m15_unknown_op_fallback"
    note = "an op outside the contract vocabulary silently degrades to verdict semantics"
    def eval_request(self, req):
        if isinstance(req, dict) and req.get("op") not in ("join", "meet", "verdict"):
            req = dict(req)
            req["op"] = "verdict"
        return ConformingOracle.eval_request(self, req)


# --- m16: canonical rank order reversed ----------------------------------------------------
class M16(ConformingOracle):
    name = "m16_rank_order_reversed"
    note = "the canonical chain is inverted: join picks the HIGHER index, meet the LOWER"
    def join_words(self, a, b): return VOCAB[max(IDX[a], IDX[b])]
    def meet_words(self, a, b): return VOCAB[min(IDX[a], IDX[b])]
    def eval_request(self, req):
        r = ConformingOracle.eval_request(self, req)
        if r.get("verdict") == "deny" and isinstance(req, dict) \
                and isinstance(req.get("reasons"), list) and len(req["reasons"]) >= 2:
            if req.get("op") == "join":
                return deny(self, max(IDX[w] for w in req["reasons"]))
            if req.get("op") == "meet":
                return deny(self, min(IDX[w] for w in req["reasons"]))
        return r


MUTANTS = [M01, M02, M03, M04, M05, M06, M07, M08, M09, M10,
           M11, M12, M13, M14, M15, M16]


def run_all():
    battery = load_battery()
    summary = {}
    os.makedirs(OUT, exist_ok=True)
    for cls in MUTANTS:
        m = cls()
        failures, survivors, lines = run_oracle(m, battery, m.name)
        path = os.path.join(OUT, f"{m.name}.transcript.txt")
        with open(path, "w", encoding="utf-8") as f:
            f.write(f"# mutant {m.name}\n# {m.note}\n"
                    f"# failures={len(failures)} survivors={len(survivors)} of {len(battery)}\n\n")
            f.write("\n".join(lines) + "\n")
        summary[m.name] = dict(note=m.note, failures=[n for n, _ in failures],
                               n_fail=len(failures), n_survive=len(survivors),
                               survivors=survivors)
    return summary


if __name__ == "__main__":
    s = run_all()
    for k, v in s.items():
        print(f"{k}: FAIL {v['n_fail']:3d}  SURVIVE {v['n_survive']:3d}")
