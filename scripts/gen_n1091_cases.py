#!/usr/bin/env python3
"""Naryad №1091 (issue #2280, wave N-1, P2): generate the N2 conformance
case battery of niche C4 — conformance/model-passport/{cases,negative}/*.yaml.
The cases are DATA for tests/conformance_model-passport.rs; the schema is
fixed by the runner. Re-run to regenerate deterministically."""
import os

ROOT = "/home/z/my-project/conformance/model-passport"
N = "docs/spec/model-passport.md v0.1"

DEFAULT_PIN = "ab" * 32
REPIN_PIN = "cd" * 32


def case(cid, norm, op, expect, body=""):
    text = f"id: {cid}\nspec_norm: \"{norm}\"\nop: {op}\n{body}expect:\n"
    text += f"  verdict: {expect.get('verdict', 'ok')}\n"
    for k in ("code", "contains", "license", "note_contains", "pin_kind"):
        if k in expect:
            text += f'  {k}: "{expect[k]}"\n'
    for k in ("fresh", "allows"):
        if k in expect:
            text += f"  {k}: {str(expect[k]).lower()}\n"
    return text


def construct_body(license_word, note, digest=DEFAULT_PIN, pin_kind="artifact",
                   identity="c4-conformance-model", verified_at="today",
                   version="v1", source="conformance-c4",
                   license_note_override="", origin="conformance-c4: the case-provided origin link"):
    lines = [
        f"identity: \"{identity}\"",
        f"license: \"{license_word}\"",
        f"license_note: \"{license_note_override or note}\"",
        f"digest: \"{digest}\"",
        f"pin_kind: {pin_kind}",
        f"version: \"{version}\"",
        f"source: \"{source}\"",
        f"verified_at: \"{verified_at}\"",
        f"origin: \"{origin}\"",
    ]
    return "\n".join(lines) + "\n"


cases = []

# ── positives / boundaries (22) ────────────────────────────────────────

# 001/002 — the validating constructor over real license families
cases.append(("001-construct-mit.yaml", case(
    "passport-001-construct-mit", f"{N} §The passport (the mandatory field set)", "construct",
    {"verdict": "ok"},
    construct_body("osi", "MIT — osi (the SPDX id in the basis note, the ADR-0163 one-line rule)"))))
cases.append(("002-construct-apache.yaml", case(
    "passport-002-construct-apache", f"{N} §The passport (the mandatory field set)", "construct",
    {"verdict": "ok"},
    construct_body("osi", "Apache-2.0 — osi (the SPDX id in the basis note)"))))

# 003-008 — the REAL registry rows (the live SSOT, one case per family)
cases.append(("003-registry-license-mit.yaml", case(
    "passport-003-registry-license-mit", f"{N} §The license-rights vocabulary", "registry_license",
    {"verdict": "ok", "license": "osi", "note_contains": "MIT", "pin_kind": "artifact-pin"},
    'weights_id: "whisper-large-v3-turbo"\n')))
cases.append(("004-registry-license-apache.yaml", case(
    "passport-004-registry-license-apache", f"{N} §The license-rights vocabulary", "registry_license",
    {"verdict": "ok", "license": "osi", "note_contains": "Apache-2.0", "pin_kind": "artifact-pin"},
    'weights_id: "qwen2.5-vl-7b-instruct"\n')))
cases.append(("005-registry-license-llama.yaml", case(
    "passport-005-registry-license-llama", f"{N} §The license-rights vocabulary", "registry_license",
    {"verdict": "ok", "license": "non-osi", "note_contains": "Llama Community License", "pin_kind": "record-digest"},
    'weights_id: "llama3"\n')))
cases.append(("006-registry-license-nvidia-oml.yaml", case(
    "passport-006-registry-license-nvidia-oml", f"{N} §The license-rights vocabulary", "registry_license",
    {"verdict": "ok", "license": "non-osi", "note_contains": "NVIDIA Open Model License"},
    'weights_id: "nemotron-3-nano-omni-30b-a3b"\n')))
cases.append(("007-registry-license-custom-commercial.yaml", case(
    "passport-007-registry-license-custom-commercial", f"{N} §The license-rights vocabulary (the default-deny)", "registry_license",
    {"verdict": "ok", "license": "restrictive", "note_contains": "closed commercial API model"},
    'weights_id: "gpt-4o"\n')))
cases.append(("008-registry-license-unverified.yaml", case(
    "passport-008-registry-license-unverified", f"{N} §The fail-closed posture", "registry_license",
    {"verdict": "ok", "license": "restrictive", "note_contains": "NOT verified in-tree"},
    'weights_id: "wall-oss-0.5"\n')))

# 009/010 — the SSOT integrity: self-consistency + the 1:1 arity
cases.append(("009-registry-self-consistent.yaml", case(
    "passport-009-registry-self-consistent", f"{N} §The passport (the integrity anchor)", "registry_self_consistent",
    {"verdict": "ok"})))
cases.append(("010-registry-arity.yaml", case(
    "passport-010-registry-arity", f"{N} §The passport (the single source of truth)", "registry_arity",
    {"verdict": "ok"})))

# 011/012 — the freshness window boundaries (0 and 180 inclusive)
cases.append(("011-fresh-age-0.yaml", case(
    "passport-011-fresh-age-0", f"{N} §The freshness window", "freshness",
    {"verdict": "ok", "fresh": True},
    construct_body("osi", "MIT — osi (the fresh construct)") + "age_days: 0\n")))
cases.append(("012-fresh-age-180.yaml", case(
    "passport-012-fresh-age-180", f"{N} §The freshness window (the inclusive boundary)", "freshness",
    {"verdict": "ok", "fresh": True},
    construct_body("osi", "Apache-2.0 — osi (the boundary construct)") + "age_days: 180\n")))

# 013 — the Flag mode consumes a stale passport (the honest finding is
# the freshness predicate's job, not a refusal)
cases.append(("013-consume-flag-stale.yaml", case(
    "passport-013-consume-flag-stale", f"{N} §The refusal set (the stale row)", "consume_flag_stale",
    {"verdict": "ok"},
    construct_body("osi", "MIT — osi (the stale-in-flag-mode construct)") + "age_days: 181\n")))

# 014 — the explicit re-pin transaction (one act: digest + date; clears
# the revocation)
cases.append(("014-re-pin-act.yaml", case(
    "passport-014-re-pin-act", f"{N} §Vocabulary (re-pin)", "re_pin_act",
    {"verdict": "ok"},
    construct_body("osi", "MIT — osi (the re-pin construct)")
    + f"new_digest: \"{REPIN_PIN}\"\n")))

# 015-018 — the №839 profile permit predicate (the single decision point)
cases.append(("015-profile-default-allows-osi.yaml", case(
    "passport-015-profile-default-allows-osi", f"{N} §The profile binding (№839)", "profile_permit",
    {"verdict": "ok"},
    'profile_mode: default\nclass: "osi"\n')))
cases.append(("016-profile-nonosi-permit.yaml", case(
    "passport-016-profile-nonosi-permit", f"{N} §The profile binding (№839)", "profile_permit",
    {"verdict": "ok"},
    'profile_mode: nonosi\nclass: "non-osi"\n')))
cases.append(("017-profile-restrictive-permit.yaml", case(
    "passport-017-profile-restrictive-permit", f"{N} §The profile binding (№839)", "profile_permit",
    {"verdict": "ok"},
    'profile_mode: restrictive\nclass: "restrictive"\n')))
cases.append(("018-profile-bridge-implies-nonosi.yaml", case(
    "passport-018-profile-bridge-implies-nonosi", f"{N} §The profile binding (№839, the advisory bridge)", "profile_permit",
    {"verdict": "ok"},
    'profile_mode: bridge\nclass: "non-osi"\n')))

# 019-022 — the teacher registry (№975): the permissive gate passes,
# the declarations carry their named bases
cases.append(("019-teacher-gate-ok.yaml", case(
    "passport-019-teacher-gate-ok", f"{N} §The distill teacher rule", "teacher_gate",
    {"verdict": "ok"},
    'backend: "mock"\n')))
cases.append(("020-teacher-gate-ok-qwen.yaml", case(
    "passport-020-teacher-gate-ok-qwen", f"{N} §The distill teacher rule", "teacher_gate",
    {"verdict": "ok"},
    'backend: "qwen25-vl-7b"\n')))
cases.append(("021-teacher-declaration-llama.yaml", case(
    "passport-021-teacher-declaration-llama", f"{N} §The distill teacher rule (the declaration, not a fact-check)", "teacher_declaration",
    {"verdict": "ok", "license": "non-osi", "allows": False},
    'backend: "llama3"\n')))
cases.append(("022-teacher-declaration-qwen.yaml", case(
    "passport-022-teacher-declaration-qwen", f"{N} §The distill teacher rule (the declaration, not a fact-check)", "teacher_declaration",
    {"verdict": "ok", "license": "osi", "allows": True},
    'backend: "qwen25-vl-7b"\n')))

# ── negatives (14) ─────────────────────────────────────────────────────

# 023/024 — a mandatory field missing → the passport does not construct
cases.append(("023-neg-missing-license-note.yaml", case(
    "passport-023-neg-missing-license-note", f"{N} §The refusal set (the missing mandatory field)", "construct",
    {"verdict": "error", "code": "mandatory field 'license_note'"},
    construct_body("osi", "", license_note_override=""))))
cases.append(("024-neg-missing-origin.yaml", case(
    "passport-024-neg-missing-origin", f"{N} §The refusal set (the missing mandatory field)", "construct",
    {"verdict": "error", "code": "mandatory field 'origin'"},
    construct_body("osi", "MIT — osi", origin=""))))

# 025/026 — the digest pin and the date shapes
cases.append(("025-neg-bad-digest.yaml", case(
    "passport-025-neg-bad-digest", f"{N} §The passport (the SHA-256 pin)", "construct",
    {"verdict": "error", "code": "must be 64 lowercase hex"},
    construct_body("osi", "MIT — osi", digest="Z" * 64))))
cases.append(("026-neg-bad-date.yaml", case(
    "passport-026-neg-bad-date", f"{N} §The passport (the verification date)", "construct",
    {"verdict": "error", "code": "must be a YYYY-MM-DD date"},
    construct_body("osi", "MIT — osi", verified_at="2026-13-40"))))

# 027 — a Record-kind digest that is NOT the passport's own record
# digest (never a fabricated hash)
cases.append(("027-neg-forged-record-digest.yaml", case(
    "passport-027-neg-forged-record-digest", f"{N} §The passport (the record digest)", "construct",
    {"verdict": "error", "code": "must equal the passport's own record digest"},
    construct_body("osi", "MIT — osi", digest="cd" * 32, pin_kind="record"))))

# 028 — the stale passport (past the 180-day window): the honest finding
cases.append(("028-neg-fresh-181.yaml", case(
    "passport-028-neg-fresh-181", f"{N} §The freshness window (the stale side)", "freshness",
    {"verdict": "error", "code": "passport stale", "fresh": False},
    construct_body("osi", "MIT — osi (the stale construct)") + "age_days: 181\n")))

# 029/030 — the fail-closed default-deny posture of the №839 predicate
cases.append(("029-neg-profile-default-nonosi.yaml", case(
    "passport-029-neg-profile-default-nonosi", f"{N} §The profile binding (the default-deny)", "profile_permit",
    {"verdict": "error", "code": "LICENSE_CLASS_NOT_ALLOWED"},
    'profile_mode: default\nclass: "non-osi"\n')))
cases.append(("030-neg-profile-default-restrictive.yaml", case(
    "passport-030-neg-profile-default-restrictive", f"{N} §The profile binding (the default-deny)", "profile_permit",
    {"verdict": "error", "code": "LICENSE_CLASS_NOT_ALLOWED"},
    'profile_mode: default\nclass: "restrictive"\n')))

# 031/032 — the consumption refusals (digest mismatch; revoked)
cases.append(("031-neg-consume-digest-mismatch.yaml", case(
    "passport-031-neg-consume-digest-mismatch", f"{N} §The refusal set (the digest row)", "consume_mismatch",
    {"verdict": "error", "code": "passport digest mismatch"},
    construct_body("osi", "MIT — osi (the mismatch construct)")
    + f"new_digest: \"{'0' * 64}\"\n")))
cases.append(("032-neg-consume-revoked.yaml", case(
    "passport-032-neg-consume-revoked", f"{N} §The refusal set (the revocation row)", "consume_revoked",
    {"verdict": "error", "code": "passport revoked"},
    construct_body("osi", "MIT — osi (the revoked construct)"))))

# 033 — the post-construction mutation (the detempo-guard, fail-closed)
cases.append(("033-neg-tampered.yaml", case(
    "passport-033-neg-tampered", f"{N} §The refusal set (the integrity row)", "tampered",
    {"verdict": "error", "code": "passport digest mismatch"},
    construct_body("osi", "MIT — osi (the tamper construct)"))))

# 034-036 — the DISTILL_TEACHER_UNLICENSED rule (№975): the restrictive
# teacher, the non-permissive teacher, the no-record teacher
cases.append(("034-neg-teacher-restrictive.yaml", case(
    "passport-034-neg-teacher-restrictive", f"{N} §The distill teacher rule (decision 3)", "teacher_gate",
    {"verdict": "error", "code": "DISTILL_TEACHER_UNLICENSED"},
    'backend: "claude-sonnet-4-20250514"\n')))
cases.append(("035-neg-teacher-nonosi.yaml", case(
    "passport-035-neg-teacher-nonosi", f"{N} §The distill teacher rule (decision 3, the conservative read)", "teacher_gate",
    {"verdict": "error", "code": "DISTILL_TEACHER_UNLICENSED"},
    'backend: "llama3"\n')))
cases.append(("036-neg-teacher-no-record.yaml", case(
    "passport-036-neg-teacher-no-record", f"{N} §The distill teacher rule (default-deny)", "teacher_gate",
    {"verdict": "error", "code": "DISTILL_TEACHER_UNLICENSED"},
    'backend: "unsanctioned-c4-teacher"\n')))

# ── the writer ─────────────────────────────────────────────────────────

os.makedirs(os.path.join(ROOT, "cases"), exist_ok=True)
os.makedirs(os.path.join(ROOT, "negative"), exist_ok=True)

n_pos = 0
for name, text in cases:
    sub = "negative" if "-neg-" in name else "cases"
    path = os.path.join(ROOT, sub, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    if sub == "cases":
        n_pos += 1

n_neg = len(cases) - n_pos
print(f"generated {len(cases)} case files: {n_pos} positive/boundary in cases/, {n_neg} negative in negative/")
