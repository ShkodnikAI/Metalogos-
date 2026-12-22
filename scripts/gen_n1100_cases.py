#!/usr/bin/env python3
"""Naryad №1100 (issue #2289, wave N-1, P2): the case generator of the
N2 conformance set of niche C13 — conformance/profile-fintech/.

The set rides docs/spec/vertical-profiles.md v0.1 (the vertical
profile FORMAT: the typed configuration of limits over the SIX
mandatory contours, the by-reference composition, the carrier digest
pin, the fail-closed consumption with no default attach, the
ADR-0219 legal-shield boundary; ADR-0220 over ADR-0219). 20 cases
(13 positive/boundary + 7 negative) — the counter is ONLY-UP.

Honest contour mapping (the issue's case words → the spec v0.1):
- «расширение решётки метками профиля» → ABSENT in v0.1 (§What this
  means for labels and sinks, honestly: a profile-scoped label/sink
  vocabulary is ABSENT — verified, no label/sink surface in
  src/vertical.rs); the honest contour is the BY-REFERENCE
  composition: each of the six contours names its live parent module
  (ADR-0209/0205/0210/0217/0202/№385) and never re-derives it — the
  canonical_anchor derivation pins the reference form.
- «добавка sink'ов» → the same ABSENT contour: a profile adds NO sink
  of its own; the №316 classification stays the language's SSOT
  surface. Extending the lattice per-vertical would be a
  semantics-change naryad with the owner's gate, never a profile
  field — the battery pins the live surface (the profile object
  carries exactly: id, the six contours, the anchor literals, the
  version-pin, the carrier digest).
- «6 обязательных контуров профиля» → direct: the fail-closed
  constructor (№879/№888 form) — a profile without the FULL six does
  not construct (each contour exactly once; a duplicate/missing
  refuses), every anchor literal must equal the canonical derivation,
  the version-pin must be non-empty.
- «конфликт профиль↔ядро» → the never-widens boundaries (the spec's
  REFERENCES paragraph): ADR-0203 (rights SSOT), ADR-0207 (egress
  SSOT), №385 (the frozen vocabulary — the version-pin REFERENCES a
  generation, never restates), ADR-0220 §3 (by reference, never
  re-derived). The machine form: a drifted anchor literal refuses at
  construction; the carrier digest binds (id, the six anchors, the
  version) so any claim outside the roster moves the pin; the
  consumption refuses the unknown id with NO fuzzy match and NO
  default.
- «изоляция профиля» → direct: the no-default-attach negative control
  — no `[vertical]` declaration attaches NOTHING (Ok(None)); the
  undeclared path carries ZERO behavioral mutations.
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "profile-fintech")

NORM_PROFILE = "docs/spec/vertical-profiles.md v0.1 §The profile object — the typed carrier of the vertical's limits"
NORM_CONTOURS = "docs/spec/vertical-profiles.md v0.1 §The six mandatory contours — the extension is BY REFERENCE"
NORM_REGISTRY = "docs/spec/vertical-profiles.md v0.1 §The registry — append-only, two verticals"
NORM_CONSUME = "docs/spec/vertical-profiles.md v0.1 §The consumption contract — fail-closed, no default attach"
NORM_LABELS = "docs/spec/vertical-profiles.md v0.1 §The six mandatory contours (What this means for labels and sinks, honestly)"


def emit_case(subdir, filename, text):
    d = os.path.join(BASE, subdir)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, filename), "w", encoding="utf-8", newline="\n") as f:
        f.write(text.rstrip("\n") + "\n")


def case_text(case_id, spec_norm, op, fields, expect):
    lines = ["id: " + case_id, "spec_norm: \"" + spec_norm + "\"", "op: " + op]
    lines += fields
    lines.append("expect:")
    lines.append("  verdict: " + expect["verdict"])
    if "code" in expect:
        lines.append("  code: \"" + expect["code"] + "\"")
    for key in ("contains", "names", "roster", "parents"):
        if key in expect:
            lines.append("  " + key + ": [" + ", ".join("\"" + v + "\"" for v in expect[key]) + "]")
    for key in ("digest_len", "digest_stable", "digest_diverges"):
        if key in expect:
            lines.append("  " + key + ": " + str(expect[key]))
    return "\n".join(lines) + "\n"


def f(**kw):
    out = []
    for k, v in kw.items():
        if isinstance(v, list):
            out.append(k + ": [" + ", ".join("\"" + x + "\"" for x in v) + "]")
        elif isinstance(v, bool):
            out.append(k + ": " + ("true" if v else "false"))
        else:
            out.append(k + ": " + str(v))
    return out


CASES = []

# ── positive/boundary (13) ──────────────────────────────────────────────

CASES.append(("cases", "001-profile-construct-full-six.yaml", case_text(
    "profile-fintech-001-profile-construct-full-six", NORM_PROFILE, "profile_construct",
    f(profile="payments"),
    {"verdict": "ok", "digest_len": 64, "contains": ["fresh-equals-registry=true", "contours=6"]},
)))

CASES.append(("cases", "002-profile-registry-roster.yaml", case_text(
    "profile-fintech-002-profile-registry-roster", NORM_REGISTRY, "registry_roster",
    f(profile="payments"),
    {"verdict": "ok", "roster": ["payments", "public-sector"], "contains": ["len=2"]},
)))

CASES.append(("cases", "003-profile-contour-set-full.yaml", case_text(
    "profile-fintech-003-profile-contour-set-full", NORM_CONTOURS, "contour_set_full",
    f(profile="payments"),
    {"verdict": "ok", "names": ["jurisdiction-coverage", "human-oversight-approval",
                                 "decision-trace-verify", "taint-floor", "license-class",
                                 "refusal-vocabulary-pin"]},
)))

CASES.append(("cases", "004-profile-contour-parents-by-reference.yaml", case_text(
    "profile-fintech-004-profile-contour-parents-by-reference", NORM_CONTOURS, "parents_by_reference",
    f(profile="payments"),
    {"verdict": "ok",
     "parents": ["ADR-0209", "ADR-0205", "ADR-0210", "ADR-0217", "ADR-0202", "385"],
     "contains": ["by-reference=true"]},
)))

CASES.append(("cases", "005-profile-anchor-canonical.yaml", case_text(
    "profile-fintech-005-profile-anchor-canonical", NORM_CONTOURS, "anchor_canonical",
    f(profile="payments"),
    {"verdict": "ok", "digest_stable": True,
     "contains": ["literals-equal-canonical=true", "payments contour (1) jurisdiction-coverage"]},
)))

CASES.append(("cases", "006-profile-digest-pin-self-describing.yaml", case_text(
    "profile-fintech-006-profile-digest-pin-self-describing", NORM_PROFILE, "digest_pin",
    f(profile="payments"),
    {"verdict": "ok", "digest_len": 64, "digest_stable": True, "contains": ["pin=recomputed"]},
)))

CASES.append(("cases", "007-profile-digest-id-discriminates.yaml", case_text(
    "profile-fintech-007-profile-digest-id-discriminates", NORM_PROFILE, "digest_discriminates",
    f(profile="payments"),
    {"verdict": "ok", "digest_diverges": True, "contains": ["discriminates=true"]},
)))

CASES.append(("cases", "008-profile-digest-field-sensitive.yaml", case_text(
    "profile-fintech-008-profile-digest-field-sensitive", NORM_PROFILE, "digest_field_sensitive",
    f(profile="payments", version="385-frozen-2026-12"),
    {"verdict": "ok", "digest_diverges": True, "contains": ["field-sensitive=true"]},
)))

CASES.append(("cases", "009-profile-canonical-serialization.yaml", case_text(
    "profile-fintech-009-profile-canonical-serialization", NORM_PROFILE, "canonical_serialization",
    f(profile="payments"),
    {"verdict": "ok", "digest_stable": True, "contains": ["parts=8", "stable=true"]},
)))

CASES.append(("cases", "010-profile-verdict-live-pin.yaml", case_text(
    "profile-fintech-010-profile-verdict-live-pin", NORM_CONSUME, "verdict_live_pin",
    f(profile="payments"),
    {"verdict": "ok", "contains": ["verdict=attached", "id=payments"]},
)))

CASES.append(("cases", "011-profile-verdict-public-sector-pin.yaml", case_text(
    "profile-fintech-011-profile-verdict-public-sector-pin", NORM_CONSUME, "verdict_live_pin",
    f(profile="public-sector"),
    {"verdict": "ok", "contains": ["verdict=attached", "id=public-sector"]},
)))

CASES.append(("cases", "012-profile-verdict-no-declaration.yaml", case_text(
    "profile-fintech-012-profile-verdict-no-declaration", NORM_CONSUME, "verdict_no_declaration",
    f(profile="payments"),
    {"verdict": "ok", "contains": ["attach=none", "mutations=zero"]},
)))

CASES.append(("cases", "013-profile-parse-live-ids.yaml", case_text(
    "profile-fintech-013-profile-parse-live-ids", NORM_CONSUME, "parse_live_ids",
    f(profile="payments"),
    {"verdict": "ok", "roster": ["payments", "public-sector"], "contains": ["parse=ok", "roundtrip=true"]},
)))

# ── negative (7) — every one MUST refuse; a silent pass is the
#    RUNNER'S failure ────────────────────────────────────────────────────

CASES.append(("negative", "014-profile-neg-parse-medicine-backlog.yaml", case_text(
    "profile-fintech-014-neg-parse-medicine-backlog", NORM_REGISTRY, "parse_unknown_id",
    f(profile="medicine"),
    {"verdict": "error", "code": "vertical: unknown vertical id",
     "contains": ["medicine is backlog"]},
)))

CASES.append(("negative", "015-profile-neg-parse-typo-refuses.yaml", case_text(
    "profile-fintech-015-neg-parse-typo-refuses", NORM_CONSUME, "parse_unknown_id",
    f(profile="Payments"),
    {"verdict": "error", "code": "vertical: unknown vertical id",
     "contains": ["Payments"]},
)))

CASES.append(("negative", "016-profile-neg-verdict-unknown-id.yaml", case_text(
    "profile-fintech-016-neg-verdict-unknown-id", NORM_CONSUME, "verdict_unknown_id",
    f(profile="healthcare"),
    {"verdict": "error", "code": "vertical: unknown vertical id",
     "contains": ["the registry carries payments, public-sector"]},
)))

CASES.append(("negative", "017-profile-neg-verdict-digest-mismatch.yaml", case_text(
    "profile-fintech-017-neg-verdict-digest-mismatch", NORM_CONSUME, "verdict_digest_mismatch",
    f(profile="payments"),
    {"verdict": "error", "code": "vertical: vertical digest pin mismatch"},
)))

CASES.append(("negative", "018-profile-neg-partial-contour-set.yaml", case_text(
    "profile-fintech-018-neg-partial-contour-set", NORM_PROFILE, "profile_partial_set",
    f(profile="payments"),
    {"verdict": "error", "code": "does not carry the FULL six mandatory contours"},
)))

CASES.append(("negative", "019-profile-neg-drifted-anchor-literal.yaml", case_text(
    "profile-fintech-019-neg-drifted-anchor-literal", NORM_PROFILE, "profile_drifted_anchor",
    f(profile="payments"),
    {"verdict": "error", "code": "does not match the canonical derivation"},
)))

CASES.append(("negative", "020-profile-neg-empty-version-pin.yaml", case_text(
    "profile-fintech-020-neg-empty-version-pin", NORM_PROFILE, "profile_empty_version",
    f(profile="payments"),
    {"verdict": "error", "code": "empty refusal-vocabulary version-pin"},
)))


def main():
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    pos = sum(1 for s, _, _ in CASES if s == "cases")
    neg = sum(1 for s, _, _ in CASES if s == "negative")
    print("generated %d cases (%d positive + %d negative) into conformance/profile-fintech/" % (
        len(CASES), pos, neg))


if __name__ == "__main__":
    main()
