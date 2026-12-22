#!/usr/bin/env python3
"""Naryad №1097 (issue #2286, wave N-1, P2): the case generator of the
N2 conformance set of niche C10 — conformance/policy/.

The set rides docs/spec/policy-pack.md v0.1 (the policy-pack FORMAT:
the typed rule DSL, the strictest-wins conflict semantics, the
fail-closed compile, the EU/RU/US-CA seed instances; ADR-0209).
25 cases (16 positive/boundary + 9 negative) — the counter is ONLY-UP.

Honest contour mapping (the issue's case words → the spec v0.1):
- «eu/us-ca/gov» → the LIVE seed set is EU/RU/US-CA (the spec §The
  reference instances: no `gov` jurisdiction exists on main — adding
  one is an append-only matrix transaction with its norm pointer and
  verification date); the battery drives the live three + the GOV-form
  refusal (GOV is not even a valid jurisdiction code form).
- UNMAPPED_RULE → there is no UNMAPPED_RULE code on main (the refusal
  vocabulary is frozen, №385); the honest contour is the
  uncovered-carrier refusal at the consumption point
  (jurisdiction_verdict, the №845 fail-closed form).
- «автогенерация декларации» → ABSENT in v0.1 (§Honest limits); the
  honest contour is the compiled view's digest binding + the
  recompile identity (the declaration fact stays verifiable from its
  matrix).
- «byte-identical против SARIF/action-экспорта» → the canonical row
  serialization (the №828 byte-deterministic form) + the
  recompile-identical view; the policy-check Action (№856) rides the
  frozen 14-word refusal vocabulary — its own surface, not this
  battery.
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "policy")

NORM_DSL = "docs/spec/policy-pack.md v0.1 §The rule DSL — the typed artifact"
NORM_DIGEST = NORM_DSL + " (the №828/№868 digest-pinned canonical row)"
NORM_APPEND = NORM_DSL + " (the append-only matrix, ADR-0209 §2.2)"
NORM_ID = NORM_DSL + " (the validated jurisdiction code)"
NORM_VOCAB = "docs/spec/policy-pack.md v0.1 §Vocabulary (the closed three-word effect)"
NORM_SEED = "docs/spec/policy-pack.md v0.1 §The reference instances — the seed matrix (№886)"
NORM_CONFLICT = "docs/spec/policy-pack.md v0.1 §The conflict semantics — strictest wins (ADR-0209 §2.3)"
NORM_COMPILE = "docs/spec/policy-pack.md v0.1 §The compilation (the compiled view + the matrix digest binding)"
NORM_FAILCLOSED = "docs/spec/policy-pack.md v0.1 §The fail-closed rules"
NORM_RECHECK = NORM_FAILCLOSED + " (the compile-site re-check — the KPI C10 machine check)"
NORM_UNCOVERED = "docs/spec/policy-pack.md v0.1 §The refusal set (the uncovered carrier — the №845 fail-closed form)"
NORM_DUP = NORM_APPEND + " (no exact-duplicate rows)"
NORM_GOVLIVE = "docs/spec/policy-pack.md v0.1 §The reference instances (the LIVE set — no gov jurisdiction exists)"

SRC = "conformance-c10"
NORM_REF = "GDPR (EU) 2016/679 Art. 17"
DATE = "2026-11-03"


def rule(jur, carrier, effect, norm=NORM_REF, date=DATE, source=SRC):
    return {
        "jurisdiction": jur,
        "carrier": carrier,
        "effect": effect,
        "norm_ref": norm,
        "checked_at": date,
        "source": source,
    }


def yaml_rule(r):
    lines = [
        "  - jurisdiction: " + r["jurisdiction"],
        "    carrier: " + r["carrier"],
        "    effect: " + r["effect"],
        "    norm_ref: \"" + r["norm_ref"] + "\"",
        "    checked_at: \"" + r["checked_at"] + "\"",
        "    source: " + r["source"],
    ]
    return "\n".join(lines)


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
    for key in ("code", "effect"):
        if key in expect:
            lines.append("  " + key + ": \"" + expect[key] + "\"")
    for key in ("contains", "jurisdictions", "deny", "limit", "allow"):
        if key in expect:
            lines.append("  " + key + ": [" + ", ".join("\"" + v + "\"" for v in expect[key]) + "]")
    for key in ("rows", "digest_len", "sep_count"):
        if key in expect:
            lines.append("  " + key + ": " + str(expect[key]))
    for key in ("digest_stable", "digest_diverges", "digest_matches", "recompile_identical"):
        if key in expect:
            lines.append("  " + key + ": " + ("true" if expect[key] else "false"))
    return "\n".join(lines) + "\n"


def rules_block(rules):
    return ["rules:"] + [yaml_rule(r) for r in rules]


CASES = []

# ── positive/boundary (16) ──────────────────────────────────────────────

CASES.append((
    "cases", "001-policy-rule-canonical-row.yaml",
    case_text(
        "policy-001-rule-canonical-row", NORM_DSL, "rule_canonical",
        [
            "jurisdiction: EU",
            "carrier: forget",
            "effect: allow",
            "norm_ref: \"" + NORM_REF + "\"",
            "checked_at: \"" + DATE + "\"",
            "source: " + SRC,
        ],
        {
            "verdict": "ok",
            "contains": ["v1", "EU", "forget", "allow", NORM_REF, DATE, SRC],
            "sep_count": 6,
        },
    ),
))

CASES.append((
    "cases", "002-policy-rule-digest-pinned.yaml",
    case_text(
        "policy-002-rule-digest-pinned", NORM_DIGEST, "rule_digest",
        rules_block([rule("EU", "forget", "allow")]),
        {"verdict": "ok", "digest_len": 64, "digest_stable": True},
    ),
))

CASES.append((
    "cases", "003-policy-rule-digest-field-sensitive.yaml",
    case_text(
        "policy-003-rule-digest-field-sensitive", NORM_DIGEST, "rule_digest",
        rules_block([
            rule("EU", "forget", "allow", date=DATE),
            rule("EU", "forget", "allow", date="2026-11-04"),
        ]),
        {"verdict": "ok", "digest_len": 64, "digest_diverges": True},
    ),
))

CASES.append((
    "cases", "004-policy-matrix-append-order.yaml",
    case_text(
        "policy-004-matrix-append-order", NORM_APPEND, "matrix_append",
        rules_block([
            rule("EU", "forget", "allow"),
            rule("RU", "forget", "allow", norm="152-ФЗ «О персональных данных» ст. 21"),
            rule("EU", "http_post", "limit", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
        ]),
        {"verdict": "ok", "rows": 3, "jurisdictions": ["EU", "RU"]},
    ),
))

CASES.append((
    "cases", "005-policy-jurisdiction-id-forms.yaml",
    case_text(
        "policy-005-jurisdiction-id-forms", NORM_ID, "id_form",
        ["id_words: [EU, RU, US-CA]"],
        {"verdict": "ok"},
    ),
))

CASES.append((
    "cases", "006-policy-effect-vocabulary-closed.yaml",
    case_text(
        "policy-006-effect-vocabulary-closed", NORM_VOCAB, "effect_vocab",
        ["effect_words: [allow, deny, limit]"],
        {"verdict": "ok", "contains": ["allow deny limit"]},
    ),
))

CASES.append((
    "cases", "007-policy-seed-three-jurisdictions.yaml",
    case_text(
        "policy-007-seed-three-jurisdictions", NORM_SEED, "seed_facts",
        [],
        {"verdict": "ok", "jurisdictions": ["EU", "RU", "US-CA"], "rows": 4},
    ),
))

for n, (jur, norm) in enumerate([
    ("EU", NORM_REF),
    ("RU", "152-ФЗ «О персональных данных» ст. 21"),
    ("US-CA", "Cal. Civ. Code §1798.105 (CPRA)"),
], start=8):
    CASES.append((
        "cases", "00%d-policy-seed-%s-forget-allow.yaml" % (
            n, {"EU": "eu", "RU": "ru", "US-CA": "usca"}[jur]),
        case_text(
            "policy-00%d-seed-%s-forget-allow" % (n, {"EU": "eu", "RU": "ru", "US-CA": "usca"}[jur]),
            NORM_SEED, "seed_compile",
            ["jurisdiction: " + jur, "carrier: forget"],
            {"verdict": "ok", "effect": "allow"},
        ),
    ))

CASES.append((
    "cases", "011-policy-seed-eu-http-post-limit.yaml",
    case_text(
        "policy-011-seed-eu-http-post-limit", NORM_SEED, "seed_compile",
        ["jurisdiction: EU", "carrier: http_post"],
        {"verdict": "ok", "effect": "limit"},
    ),
))

CASES.append((
    "cases", "012-policy-conflict-deny-beats-allow.yaml",
    case_text(
        "policy-012-conflict-deny-beats-allow", NORM_CONFLICT, "conflict_effect",
        rules_block([
            rule("EU", "mail.send", "allow"),
            rule("EU", "mail.send", "deny", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
        ]) + ["jurisdiction: EU", "carrier: mail.send"],
        {"verdict": "ok", "effect": "deny"},
    ),
))

CASES.append((
    "cases", "013-policy-conflict-limit-beats-allow.yaml",
    case_text(
        "policy-013-conflict-limit-beats-allow", NORM_CONFLICT, "conflict_effect",
        rules_block([
            rule("EU", "http_post", "allow"),
            rule("EU", "http_post", "limit", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
        ]) + ["jurisdiction: EU", "carrier: http_post"],
        {"verdict": "ok", "effect": "limit"},
    ),
))

CASES.append((
    "cases", "014-policy-conflict-deny-beats-limit.yaml",
    case_text(
        "policy-014-conflict-deny-beats-limit", NORM_CONFLICT, "conflict_effect",
        rules_block([
            rule("EU", "http_post", "deny", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
            rule("EU", "http_post", "limit", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
        ]) + ["jurisdiction: EU", "carrier: http_post"],
        {"verdict": "ok", "effect": "deny"},
    ),
))

CASES.append((
    "cases", "015-policy-compile-view-digest-binding.yaml",
    case_text(
        "policy-015-compile-view-digest-binding", NORM_COMPILE, "compile_view",
        rules_block([
            rule("EU", "forget", "allow"),
            rule("EU", "http_post", "limit", norm="GDPR (EU) 2016/679 Art. 5(1)(c)"),
        ]) + ["jurisdiction: EU"],
        {"verdict": "ok", "digest_matches": True, "recompile_identical": True},
    ),
))

CASES.append((
    "cases", "016-policy-compile-view-buckets.yaml",
    case_text(
        "policy-016-compile-view-buckets", NORM_COMPILE, "compile_view",
        rules_block([
            rule("EU", "a-carrier", "deny"),
            rule("EU", "b-carrier", "limit"),
            rule("EU", "c-carrier", "allow"),
        ]) + ["jurisdiction: EU"],
        {
            "verdict": "ok",
            "deny": ["a-carrier"],
            "limit": ["b-carrier"],
            "allow": ["c-carrier"],
        },
    ),
))

# ── negative (9) — every one MUST refuse; a silent pass is the
#    RUNNER'S failure ────────────────────────────────────────────────────

CASES.append((
    "negative", "017-policy-neg-jurisdiction-empty.yaml",
    case_text(
        "policy-017-neg-jurisdiction-empty", NORM_ID, "id_form",
        ["id_words: [\"\"]"],
        {"verdict": "error", "code": "not a valid jurisdiction code"},
    ),
))

CASES.append((
    "negative", "018-policy-neg-jurisdiction-lowercase.yaml",
    case_text(
        "policy-018-neg-jurisdiction-lowercase", NORM_ID, "id_form",
        ["id_words: [eu]"],
        {"verdict": "error", "code": "not a valid jurisdiction code"},
    ),
))

CASES.append((
    "negative", "019-policy-neg-jurisdiction-gov-form.yaml",
    case_text(
        "policy-019-neg-jurisdiction-gov-form", NORM_GOVLIVE, "id_form",
        ["id_words: [GOV]"],
        {"verdict": "error", "code": "not a valid jurisdiction code"},
    ),
))

CASES.append((
    "negative", "020-policy-neg-rule-empty-norm-ref.yaml",
    case_text(
        "policy-020-neg-rule-empty-norm-ref", NORM_FAILCLOSED, "rule_new",
        [
            "jurisdiction: EU",
            "carrier: forget",
            "effect: allow",
            "norm_ref: \"\"",
            "checked_at: \"" + DATE + "\"",
            "source: " + SRC,
        ],
        {"verdict": "error", "code": "no norm reference"},
    ),
))

CASES.append((
    "negative", "021-policy-neg-rule-fake-date.yaml",
    case_text(
        "policy-021-neg-rule-fake-date", NORM_FAILCLOSED, "rule_new",
        [
            "jurisdiction: EU",
            "carrier: forget",
            "effect: allow",
            "norm_ref: \"" + NORM_REF + "\"",
            "checked_at: \"2026-02-30\"",
            "source: " + SRC,
        ],
        {"verdict": "error", "code": "no valid verification date"},
    ),
))

dup = rule("EU", "forget", "allow")
CASES.append((
    "negative", "022-policy-neg-matrix-duplicate-row.yaml",
    case_text(
        "policy-022-neg-matrix-duplicate-row", NORM_DUP, "matrix_append",
        rules_block([dup, dict(dup)]),
        {"verdict": "error", "code": "already in the matrix"},
    ),
))

CASES.append((
    "negative", "023-policy-neg-compile-unknown-jurisdiction.yaml",
    case_text(
        "policy-023-neg-compile-unknown-jurisdiction", NORM_FAILCLOSED, "compile_unknown",
        rules_block([rule("EU", "forget", "allow")]) + ["jurisdiction: JP"],
        {"verdict": "error", "code": "not in the matrix"},
    ),
))

RAW = (
    '{"jurisdiction":"EU","carrier":"forget","effect":"Allow",'
    '"norm_ref":"","checked_at":"' + DATE + '","source":"forged-payload","row_digest":"00"}'
)
CASES.append((
    "negative", "024-policy-neg-compile-incomplete-row.yaml",
    case_text(
        "policy-024-neg-compile-incomplete-row", NORM_RECHECK, "serde_incomplete",
        ["raw_rule: '" + RAW + "'", "jurisdiction: EU"],
        {"verdict": "error", "code": "incomplete"},
    ),
))

CASES.append((
    "negative", "025-policy-neg-verdict-uncovered-carrier.yaml",
    case_text(
        "policy-025-neg-verdict-uncovered-carrier", NORM_UNCOVERED, "verdict_uncovered",
        rules_block([rule("EU", "forget", "allow")]) + ["jurisdiction: EU", "carrier: http_post"],
        {"verdict": "error", "code": "no rule covers"},
    ),
))


def main():
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    pos = sum(1 for s, _, _ in CASES if s == "cases")
    neg = sum(1 for s, _, _ in CASES if s == "negative")
    print("generated %d cases (%d positive + %d negative) into conformance/policy/" % (
        len(CASES), pos, neg))


if __name__ == "__main__":
    main()
