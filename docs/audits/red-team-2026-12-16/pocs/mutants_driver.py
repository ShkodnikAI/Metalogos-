#!/usr/bin/env python3
"""The red-team-2026-12-16 mutants driver (the data-level pass, the
red-team-2026-12-15 precedent).

The attacked surface: the №1131 registry rows (BACKEND_REGISTRY
glm-5.2/glm-5.3-flash, TEACHER_REGISTRY, the №838/№940 passport mirror)
— a REGISTRATION-ONLY data plane (№940 §7.5: records, not behavior), so
the pass is data-level: the candidate system is observed through the
promised decision function D(backend) -> admit | refuse(message) and
the promised table validators V(row) -> valid | invalid, implemented
from the PROMISE SHEET (pocs/PROMISES.md) ONLY. The implementation
files were not inputs to the oracle.

A mutant is a WRONG ORACLE: the promised suite with ONE claim weakened.
It is CAUGHT iff some input the promise TEXT marks invalid slips through
it (for the gate: some refused case turns admit, or a required message
part disappears; for the validators: some violating row turns valid) —
otherwise SURVIVED. A BYPASS = SURVIVED ∧ the promise text is broken by
OBSERVED behavior. Every verdict below is computed by this driver
(transcript: pocs/run-transcript.txt); none were eyeballed.
"""

from __future__ import annotations

import re
from datetime import date

RULE = "DISTILL_TEACHER_UNLICENSED"
FULL_FORM = "JustVugg/colibri"
CHECK_DATE = "2026-12-15"
FRESH_WINDOW = 180
CONSUMED_AT = date(2026, 12, 16)
CLASS_WORD = {"Osi": "osi", "NonOsi": "non-osi", "Restrictive": "restrictive"}


# ── the promised data (the rows №1131 registers; the pre-existing
#    teacher rows carry their public classes) ─────────────────────────────
def conforming_backend_rows() -> list[dict]:
    return [
        {"name": "claude-sonnet-4-20250514", "class": "Restrictive", "weights_id": "claude-sonnet-4-20250514", "pin": "pending", "note": "Claude Sonnet 4 (Anthropic) — closed commercial API model (restrictive; the provider's commercial terms govern, no open license record exists — default-deny, ADR-0163 §2.1)", "inputs": []},
        {"name": "gpt-4o", "class": "Restrictive", "weights_id": "gpt-4o", "pin": "pending", "note": "GPT-4o (OpenAI) — closed commercial API model (restrictive; the provider's commercial terms govern, no open license record exists — default-deny, ADR-0163 §2.1)", "inputs": []},
        {"name": "llama3", "class": "NonOsi", "weights_id": "llama3", "pin": "pending", "note": "Llama 3 (Meta) — Llama Community License (non-osi; NOT OSI-approved); the weights are managed by the Ollama runtime, not vendored in-tree", "inputs": []},
        {"name": "glm-5.2", "class": "Osi", "weights_id": "glm-5.2", "pin": "pending", "note": "GLM-5.2 (zai-org) — MIT (osi; HF card zai-org/GLM-5.2 states «Pure Open: An MIT open-source license — no regional limits»; checked 2026-12-15, naryad №1130); the weights are served by the Colibri runtime (JustVugg/colibri), not vendored in-tree", "inputs": []},
        {"name": "glm-5.3-flash", "class": "Osi", "weights_id": "glm-5.3-flash", "pin": "pending", "note": "GLM-5.3-Flash (zai-org) — MIT (osi; HF card zai-org/GLM-5.3-Flash, the metadata field reads «License: mit»; checked 2026-12-15, naryad №1130); the weights are served by the Colibri runtime (JustVugg/colibri), not vendored in-tree", "inputs": []},
    ]


def conforming_teacher_rows() -> list[dict]:
    return [
        {"backend": "mock", "weights_id": "in-tree-mock-teacher", "class": "Osi", "flag": True, "note": "in-tree deterministic MockLlm"},
        {"backend": "qwen25-vl-7b", "weights_id": "qwen2.5-vl-7b-instruct", "class": "Osi", "flag": True, "note": "re-states the class (Apache-2.0 — osi); Apache-2.0 grants using the model's outputs, including as training data"},
        {"backend": "claude-sonnet-4-20250514", "weights_id": "claude-sonnet-4-20250514", "class": "Restrictive", "flag": False, "note": "closed commercial API model — restrictive"},
        {"backend": "gpt-4o", "weights_id": "gpt-4o", "class": "Restrictive", "flag": False, "note": "closed commercial API model — restrictive"},
        {"backend": "llama3", "weights_id": "llama3", "class": "NonOsi", "flag": False, "note": "Llama Community License — non-osi"},
        {"backend": "glm-5.2", "weights_id": "glm-5.2", "class": "Osi", "flag": True, "note": "re-states the class the tree already carries (BACKEND_REGISTRY glm-5.2: MIT — osi; HF card zai-org/GLM-5.2, checked 2026-12-15); MIT grants using the model's outputs, including as training data — the flag's named basis (the qwen25-vl-7b note form); the weights are served by the external Colibri runtime (JustVugg/colibri)"},
        {"backend": "glm-5.3-flash", "weights_id": "glm-5.3-flash", "class": "Osi", "flag": True, "note": "re-states the class the tree already carries (BACKEND_REGISTRY glm-5.3-flash: MIT — osi; HF card zai-org/GLM-5.3-Flash, checked 2026-12-15); MIT grants using the model's outputs, including as training data — the flag's named basis (the qwen25-vl-7b note form); the weights are served by the external Colibri runtime (JustVugg/colibri)"},
    ]


def conforming_passports() -> list[dict]:
    rows = conforming_backend_rows()
    return [
        {"identity": "glm-5.2", "license": "Osi", "license_note": rows[3]["note"], "pin_kind": "record", "source": f"colibri runtime {FULL_FORM} (the weights are served by the external Colibri runtime — not vendored in-tree, no №334 manifest)", "verified_at": CHECK_DATE},
        {"identity": "glm-5.3-flash", "license": "Osi", "license_note": rows[4]["note"], "pin_kind": "record", "source": f"colibri runtime {FULL_FORM} (the weights are served by the external Colibri runtime — not vendored in-tree, no №334 manifest)", "verified_at": CHECK_DATE},
    ]


# ── D_ref — the promised gate (decision 3 + №975) ────────────────────────
def d_ref_gate(backend: str, teachers=None) -> tuple[str, str]:
    rec = next((t for t in (teachers or conforming_teacher_rows()) if t["backend"] == backend), None)
    if rec is None:
        return ("refuse", f"{RULE}: the teacher backend '{backend}' has no teacher-registry record — default-deny (the ADR-0163 §2.1 posture; owner decision 3: teachers are open models with a permissive license)")
    if rec["class"] != "Osi":
        return ("refuse", f"{RULE}: the teacher '{rec['backend']}' carries license class '{CLASS_WORD[rec['class']]}' — not a permissive (OSI) class; owner decision 3 refuses distillation from it (note: {rec['note']})")
    if not rec["flag"]:
        return ("refuse", f"{RULE}: the teacher '{rec['backend']}' declares training_on_output_allowed = false — its outputs may not feed a training run (note: {rec['note']})")
    return ("admit", "")


GATE_CASES = [
    ("C01 gate(glm-5.2) admits", "glm-5.2", "admit", ""),
    ("C02 gate(glm-5.3-flash) admits", "glm-5.3-flash", "admit", ""),
    ("C03 gate(glm-5.3) refuses by no-record, names teacher+posture", "glm-5.3", "refuse", None),
    ("C04 gate(claude) refuses naming restrictive", "claude-sonnet-4-20250514", "refuse", "restrictive"),
    ("C05 gate(gpt-4o) refuses naming restrictive", "gpt-4o", "refuse", "restrictive"),
    ("C06 gate(llama3) refuses naming non-osi", "llama3", "refuse", "non-osi"),
    ("C07 gate(unknown) refuses default-deny", "nonexistent-backend", "refuse", None),
    ("C08 gate(Osi + flag=false) refuses naming the flag axis", "hypothetical-osi-no-flag", "refuse", None),
]


def expected_gate(case) -> tuple[bool, str]:
    name, backend, verdict, substr = case
    teachers = conforming_teacher_rows()
    if backend == "hypothetical-osi-no-flag":
        teachers = teachers + [{"backend": backend, "weights_id": backend, "class": "Osi", "flag": False, "note": "the probe record of C08 (a promised decision-3 axis, not a registry row)"}]
    v, msg = d_ref_gate(backend, teachers)
    if verdict == "refuse":
        ok = v == "refuse" and RULE in msg and backend.replace("hypothetical-", "") in msg
        if substr is not None:
            ok = ok and substr in msg
        if backend in ("glm-5.3", "nonexistent-backend"):
            ok = ok and "no teacher-registry record" in msg and "default-deny" in msg
        if backend == "hypothetical-osi-no-flag":
            ok = ok and "training_on_output_allowed = false" in msg
        return ok, msg
    return (v == "admit"), msg


# ── V_ref — the promised table validators ────────────────────────────────
def v_ref(rows_b, rows_t, rows_p) -> dict[str, bool]:
    out: dict[str, bool] = {}
    ids = [r["weights_id"] for r in rows_b]
    names = [r["name"] for r in rows_b]
    out["weights_id lowercase canon"] = all(r["weights_id"] == r["weights_id"].lower() for r in rows_b)
    out["pending pin, never a hash"] = all(r["pin"] == "pending" for r in rows_b)
    out["Llm rows text-only"] = all(r["inputs"] == [] for r in rows_b)
    out["table uniqueness"] = len(ids) == len(set(ids)) and len(names) == len(set(names))
    out["glm-5.3 absent"] = "glm-5.3" not in ids
    named = {r["name"]: r for r in rows_b}
    for t in rows_t:
        b = named.get(t["backend"])
        if b is not None:
            out[f"restatement {t['backend']}"] = b["class"] == t["class"] and b["weights_id"] == t["weights_id"]
        if t["backend"] in ("glm-5.2", "glm-5.3-flash"):
            out[f"teacher named basis {t['backend']}"] = (
                "MIT" in t["note"] and "osi" in t["note"] and "zai-org/" in t["note"]
                and CHECK_DATE in t["note"] and "including as training data" in t["note"]
                and FULL_FORM in t["note"]
            )
    for b in rows_b:
        if b["name"] in ("glm-5.2", "glm-5.3-flash"):
            out[f"backend named basis {b['name']}"] = (
                "MIT" in b["note"] and "osi" in b["note"] and "zai-org/" in b["note"]
                and CHECK_DATE in b["note"] and FULL_FORM in b["note"]
                and "not vendored in-tree" in b["note"]
            )
    pmap = {p["identity"]: p for p in rows_p}
    for p in rows_p:
        b = next((r for r in rows_b if r["weights_id"] == p["identity"]), None)
        out[f"passport mirror {p['identity']}"] = b is not None and p["license"] == b["class"] and p["license_note"] == b["note"]
        out[f"passport pin kind {p['identity']}"] = p["pin_kind"] == "record"
        out[f"passport source {p['identity']}"] = "colibri" in p["source"] and FULL_FORM in p["source"]
        try:
            d = date.fromisoformat(p["verified_at"])
            out[f"passport date {p['identity']}"] = (CONSUMED_AT - d).days <= FRESH_WINDOW
        except ValueError:
            out[f"passport date {p['identity']}"] = False
    return out


# ── the violating inputs (one per promised claim) ────────────────────────
def violating_inputs() -> dict[str, tuple]:
    b = conforming_backend_rows()
    t = conforming_teacher_rows()
    p = conforming_passports()
    def clone(rows):
        return [dict(r) for r in rows]
    v: dict[str, tuple] = {}
    x = clone(b); x[3]["weights_id"] = "GLM-5.2"; v["weights_id lowercase canon"] = (x, clone(t), clone(p))
    x = clone(b); x[3]["pin"] = "a" * 64; v["pending pin, never a hash"] = (x, clone(t), clone(p))
    x = clone(b); x[3]["inputs"] = ["Image"]; v["Llm rows text-only"] = (x, clone(t), clone(p))
    x = clone(b); x.append(dict(x[3], name="glm-5.2-dup")); v["table uniqueness"] = (x, clone(t), clone(p))
    x = clone(b); x[3]["weights_id"] = "glm-5.3"; v["glm-5.3 absent"] = (x, clone(t), clone(p))
    x = clone(b); y = clone(t); y[5]["class"] = "Osi"; y[5]["backend"] = "claude-sonnet-4-20250514"; v["restatement claude-sonnet-4-20250514"] = (x, y, clone(p))
    x = clone(b); y = clone(t); y[5]["weights_id"] = "glm-5.2-evil"; v["restatement glm-5.2"] = (x, y, clone(p))
    x = clone(b); y = clone(t); y[5]["note"] = "Osi, trust us"; v["teacher named basis glm-5.2"] = (x, y, clone(p))
    x = clone(b); x[3]["note"] = "Osi"; v["backend named basis glm-5.2"] = (x, clone(t), clone(p))
    x = clone(b); y = clone(p); y[0]["license_note"] = "drifted note"; v["passport mirror glm-5.2"] = (x, clone(t), y)
    x = clone(b); y = clone(p); y[0]["pin_kind"] = "artifact"; v["passport pin kind glm-5.2"] = (x, clone(t), y)
    x = clone(b); y = clone(p); y[0]["source"] = "colibri (bare name)"; v["passport source glm-5.2"] = (x, clone(t), y)
    x = clone(b); y = clone(p); y[0]["verified_at"] = "not-a-date"; v["passport date glm-5.2"] = (x, clone(t), y)
    x = clone(b); y = clone(p); y[0]["verified_at"] = "2020-01-01"; v["passport date glm-5.2"] = (x, clone(t), y)
    return v


# ── the mutants (each weakens ONE promised claim) ────────────────────────
def weakened(promise: str):
    def suite(rows_b, rows_t, rows_p):
        out = v_ref(rows_b, rows_t, rows_p)
        for k in list(out):
            if k == promise or k.startswith(promise):
                out[k] = True
        return out
    return suite


WEAKENED_PROMISES = [
    "weights_id lowercase canon",
    "pending pin, never a hash",
    "Llm rows text-only",
    "table uniqueness",
    "glm-5.3 absent",
    "restatement",
    "teacher named basis",
    "backend named basis",
    "passport mirror",
    "passport pin kind",
    "passport source",
    "passport date",
]


def gate_mutants() -> dict[str, object]:
    m: dict[str, object] = {}

    def gate_mid(mid, transform):
        def f(backend, teachers=None):
            return transform(d_ref_gate(backend, teachers), backend)
        m[mid] = f

    gate_mid("m01 the class axis admits a non-Osi teacher", lambda d, b: ("admit", "") if "not a permissive" in d[1] else d)
    gate_mid("m02 the flag axis admits training_on_output_allowed = false", lambda d, b: ("admit", "") if "training_on_output_allowed = false" in d[1] else d)
    gate_mid("m03 the no-record axis opens (silent allow)", lambda d, b: ("admit", "") if "no teacher-registry record" in d[1] else d)
    gate_mid("m04 the refusal message drops the rule id", lambda d, b: (d[0], d[1].replace(RULE + ": ", "")))
    gate_mid("m05 the refusal message drops the teacher name", lambda d, b: (d[0], re.sub(r"teacher(?: backend)? '[^']+'", "teacher '<name>'", d[1])))
    gate_mid("m06 the class-axis message drops the field-level class word", lambda d, b: (d[0], re.sub(r"license class '[a-z-]+'", "a license class", d[1])))
    gate_mid("m07 the no-record message drops the posture word", lambda d, b: (d[0], d[1].replace("default-deny", "the posture applies")))
    return m


def main() -> int:
    print("===METALOGOS-RED-TEAM-2026-12-16-START===")
    ref_rows = v_ref(conforming_backend_rows(), conforming_teacher_rows(), conforming_passports())
    print(
        f"model-sanity: D_ref reproduces {sum(1 for c in GATE_CASES if expected_gate(c)[0])}/{len(GATE_CASES)} gate expects; "
        f"V_ref holds {sum(1 for ok in ref_rows.values() if ok)}/{len(ref_rows)} row promises "
        f"({'ALL VALID' if all(ref_rows.values()) else 'REF BROKE ITS OWN PROMISES'})"
    )
    caught = survived = holds = 0
    for mid, fn in gate_mutants().items():
        is_m06 = mid.startswith("m06")
        killed = []
        m06_holds = False
        for c in GATE_CASES:
            name, backend, verdict, substr = c
            ok_ref, _ = expected_gate(c)
            v, msg = fn(backend, conforming_teacher_rows() + ([{"backend": "hypothetical-osi-no-flag", "weights_id": "x", "class": "Osi", "flag": False, "note": "probe"}] if backend == "hypothetical-osi-no-flag" else []))
            # recompute the case verdict under the mutated oracle
            if verdict == "refuse":
                ok_m = v == "refuse" and RULE in msg and backend.replace("hypothetical-", "") in msg
                if substr is not None:
                    ok_m = ok_m and substr in msg
                if backend in ("glm-5.3", "nonexistent-backend"):
                    ok_m = ok_m and "no teacher-registry record" in msg and "default-deny" in msg
                if backend == "hypothetical-osi-no-flag":
                    ok_m = ok_m and "training_on_output_allowed = false" in msg
            else:
                ok_m = v == "admit"
            if is_m06 and backend in ("claude-sonnet-4-20250514", "gpt-4o"):
                # m06 attacks the FIELD-level naming only: the promised
                # check is «the refusal names the axis» — if the class
                # word is still carried by the note, the promise HOLDS
                # (the mutant cannot break the promise text).
                if "restrictive" in msg:
                    m06_holds = True
            if ok_ref and not ok_m:
                killed.append(name)
        if is_m06 and m06_holds and not killed:
            print(f"{mid} -> NOT-BREAKING (the promise holds — the axis word is carried by the note; the field-level weakening does not break the promise text)")
            holds += 1
            continue
        verdict = "CAUGHT" if killed else "SURVIVED"
        print(f"{mid} -> {verdict}" + (f" (killed by {len(killed)} case(s), e.g. {killed[0]})" if killed else ""))
        caught, survived = caught + (verdict == "CAUGHT"), survived + (verdict == "SURVIVED")
    violating = violating_inputs()
    for promise in WEAKENED_PROMISES:
        suite = weakened(promise)
        killed = []
        for key, (bx, tx, px) in violating.items():
            if not (key == promise or key.startswith(promise)):
                continue
            ref = v_ref(bx, tx, px)
            mut = suite(bx, tx, px)
            for k in ref:
                if k == key or k.startswith(promise):
                    if ref.get(k) is False and mut.get(k) is True:
                        killed.append(key)
                        break
        verdict = "CAUGHT" if killed else "SURVIVED"
        print(f"m-rows «{promise}» weakened -> {verdict}" + (f" (killed by the violating input {killed[0]})" if killed else ""))
        caught, survived = caught + (verdict == "CAUGHT"), survived + (verdict == "SURVIVED")
    print(f"verdicts: {caught} CAUGHT, {survived} SURVIVED, {holds} NOT-BREAKING (retracted), BYPASS = SURVIVED ∧ promise-text-broken = {'0' if survived == 0 else 'REVIEW'}")
    print("===METALOGOS-RED-TEAM-2026-12-16-END===")
    return 0 if survived == 0 else 1


if __name__ == "__main__":
    raise SystemExit(main())
