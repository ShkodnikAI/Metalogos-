#!/usr/bin/env python3
"""Naryad №1098 (issue #2287, wave N-1, P2): the case generator of the
N2 conformance set of niche C11 — conformance/approval/.

The set rides docs/spec/typed-approval.md v0.1 (the typed approval
FORMAT: the mandate object — actor + target digest + window +
revocation + the verified mark, the fail-closed gate, the consent
ledger; ADR-0205 over ADR-0211). 20 cases (13 positive/boundary +
7 negative) — the counter is ONLY-UP.

Honest contour mapping (the issue's case words → the spec v0.1):
- «пороги согласия» → v0.1 carries NO threshold/quorum concept; the
  honest contour is the WINDOW semantics — the typed fields
  (granted_at / the EXCLUSIVE expires_at, ttl 0 = the no-window form,
  the saturating overflow) are the machine form of «specific»
  consent (ADR-0205 §2.1).
- «срок действия и отзыв» → direct: the verify() window + the
  PERMANENT idempotent revoke() (a stale mandate cannot revive).
- «журналирование решения» → the mandate store (append-only, a
  revocation MARKS, never deletes) + the consent ledger (one table,
  two record kinds; the active-grant read is the row-order truth).
- «WebAuthn-верификация» → ABSENT in v0.1 (§Honest limits — no
  authenticator protocol on main); the honest contour is the
  actor_verified MARKING mechanic: the program-reachable constructor
  NEVER mints the verified class, issue_verified() is its only birth,
  and a missing mark reads fail-closed `false` (never-counted, never
  forged; ADR-0211 §3).
- «regulator-facing текст отказа» → the refusal text names the exact
  human remedy verbatim (`mlog approve carrier:<name> …`) over the
  frozen `IRREVERSIBLE_NO_GRANT` class; the non-developer explanation
  PAGE is the N3 line — ABSENT (the external correspondence table).
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "approval")

NORM_MANDATE = "docs/spec/typed-approval.md v0.1 §The mandate object — the typed view of the human decision"
NORM_DIGEST = NORM_MANDATE + " (the target digest — the canonical SHA-256 binding)"
NORM_GATE = "docs/spec/typed-approval.md v0.1 §The gate — one decision, fail-closed"
NORM_REFUSAL = "docs/spec/typed-approval.md v0.1 §The refusal set (the frozen class, the human remedy verbatim)"
NORM_LEDGER = "docs/spec/typed-approval.md v0.1 §The consent ledger — the GDPR-side record"
NORM_MARKING = "docs/spec/typed-approval.md v0.1 §The mandate object (the actor_verified marking — ADR-0211 §3)"
NORM_WEB = "docs/spec/typed-approval.md v0.1 §Honest limits (no WebAuthn — the marking mechanic is the honest contour)"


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
    for key in ("contains", "edges", "roster"):
        if key in expect:
            lines.append("  " + key + ": [" + ", ".join("\"" + v + "\"" for v in expect[key]) + "]")
    for key in ("verified", "no_window", "digest_stable", "digest_diverges"):
        if key in expect:
            lines.append("  " + key + ": " + ("true" if expect[key] else "false"))
    if "digest_len" in expect:
        lines.append("  digest_len: " + str(expect["digest_len"]))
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

CASES.append(("cases", "001-approval-mandate-issue-fields.yaml", case_text(
    "approval-001-mandate-issue-fields", NORM_MANDATE, "mandate_issue",
    f(actor="owner", parts=["goal", "archive-2025", "delete"], granted_at=1000, ttl=600, now=1200),
    {"verdict": "ok", "verified": False, "contains": ["expires=1600", "verify=allow"]},
)))

CASES.append(("cases", "002-approval-mandate-ttl-zero-no-window.yaml", case_text(
    "approval-002-mandate-ttl-zero-no-window", NORM_MANDATE, "mandate_issue",
    f(actor="owner", parts=["carrier:cron_run"], granted_at=1000, ttl=0, now=100000),
    {"verdict": "ok", "verified": False, "no_window": True, "contains": ["no-window", "verify=allow"]},
)))

CASES.append(("cases", "003-approval-mandate-overflow-saturates.yaml", case_text(
    "approval-003-mandate-overflow-saturates", NORM_MANDATE, "mandate_issue",
    f(actor="owner", parts=["carrier:cron_run"], granted_at=1000, ttl=18446744073709551615, now=1100),
    {"verdict": "ok", "verified": False, "no_window": True, "contains": ["no-window", "verify=allow"]},
)))

CASES.append(("cases", "004-approval-verify-window-edges.yaml", case_text(
    "approval-004-verify-window-edges", NORM_MANDATE, "verify_edges",
    f(parts=["carrier:cron_run"], granted_at=1000, ttl=600),
    {"verdict": "ok", "edges": ["allow", "allow", "deny"]},
)))

CASES.append(("cases", "005-approval-digest-canonical.yaml", case_text(
    "approval-005-digest-canonical", NORM_DIGEST, "digest_canonical",
    f(parts=["goal", "archive-2025", "delete"]),
    {"verdict": "ok", "digest_len": 64, "digest_stable": True},
)))

CASES.append(("cases", "006-approval-digest-field-sensitive.yaml", case_text(
    "approval-006-digest-field-sensitive", NORM_DIGEST, "digest_diverges",
    f(parts=["goal", "archive-2025", "delete"], parts_b=["goal", "archive-2026", "delete"]),
    {"verdict": "ok", "digest_diverges": True},
)))

CASES.append(("cases", "007-approval-revoke-permanent-idempotent.yaml", case_text(
    "approval-007-revoke-permanent-idempotent", NORM_MANDATE, "revoke_permanent",
    f(parts=["carrier:cron_run"], granted_at=1000, ttl=600, now=1100),
    {"verdict": "ok", "contains": ["revoked=true", "verify-after-revoke=deny", "re-revoke-idempotent=true"]},
)))

CASES.append(("cases", "008-approval-verified-class-birth.yaml", case_text(
    "approval-008-verified-class-birth", NORM_MARKING, "verified_birth",
    f(actor="owner", parts=["carrier:cron_run"], granted_at=10, ttl=60),
    {"verdict": "ok", "contains": ["program-verified=false", "host-verified=true"]},
)))

CASES.append(("cases", "009-approval-serde-marking.yaml", case_text(
    "approval-009-serde-marking", NORM_WEB, "serde_marking",
    f(actor="owner", parts=["carrier:cron_run"], granted_at=10, ttl=60),
    {"verdict": "ok", "contains": ["roundtrip-verified=true", "legacy-row-default=false"]},
)))

CASES.append(("cases", "010-approval-gate-roster-boundary.yaml", case_text(
    "approval-010-gate-roster-boundary", NORM_GATE, "roster_boundary",
    f(carrier="read_file"),
    {"verdict": "ok", "roster": ["cron_run"], "contains": ["trivially-ok=true"]},
)))

CASES.append(("cases", "011-approval-gate-verified-mandate-allows.yaml", case_text(
    "approval-011-gate-verified-mandate-allows", NORM_GATE, "gate_verified",
    f(carrier="cron_run", actor="owner", ttl=600),
    {"verdict": "ok", "contains": ["gate-open=true"]},
)))

CASES.append(("cases", "012-approval-gate-transition-window.yaml", case_text(
    "approval-012-gate-transition-window", NORM_GATE, "gate_transition",
    f(carrier="cron_run", actor="program-actor", ttl=600),
    {"verdict": "ok", "contains": ["transition-window-open=true"]},
)))

CASES.append(("cases", "020-approval-consent-ledger-journal.yaml", case_text(
    "approval-020-consent-ledger-journal", NORM_LEDGER, "consent_journal",
    f(subject="patient-1", scope="c11-gdpr-journal", ttl=60),
    {"verdict": "ok", "contains": ["active=true", "active=false"]},
)))

# ── negative (7) — every one MUST refuse; a silent pass is the
#    RUNNER'S failure ────────────────────────────────────────────────────

CASES.append(("negative", "013-approval-neg-verify-foreign-digest.yaml", case_text(
    "approval-013-neg-verify-foreign-digest", NORM_DIGEST, "verify_foreign",
    f(parts=["goal", "archive-2025", "delete"], parts_b=["goal", "archive-2026", "delete"],
      granted_at=1000, ttl=600, now=1100),
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT"},
)))

CASES.append(("negative", "014-approval-neg-verify-expired.yaml", case_text(
    "approval-014-neg-verify-expired", NORM_MANDATE, "verify_expired",
    f(parts=["carrier:cron_run"], granted_at=1000, ttl=600, now=1600),
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT"},
)))

CASES.append(("negative", "015-approval-neg-verify-revoked.yaml", case_text(
    "approval-015-neg-verify-revoked", NORM_MANDATE, "verify_revoked",
    f(parts=["carrier:cron_run"], granted_at=1000, ttl=600, now=1100),
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT"},
)))

CASES.append(("negative", "016-approval-neg-gate-no-mandate.yaml", case_text(
    "approval-016-neg-gate-no-mandate", NORM_REFUSAL, "gate_refusal",
    f(carrier="cron_run"),
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT",
     "contains": ["mlog approve carrier:cron_run"]},
)))

CASES.append(("negative", "017-approval-neg-gate-program-mandate-never-counts.yaml", case_text(
    "approval-017-neg-gate-program-mandate-never-counts", NORM_MARKING, "gate_program_never_counts",
    f(carrier="cron_run", actor="program-actor", ttl=600),
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT"},
)))

CASES.append(("negative", "018-approval-neg-gate-corrupt-store.yaml", case_text(
    "approval-018-neg-gate-corrupt-store", NORM_GATE, "gate_corrupt",
    f(carrier="cron_run"),
    {"verdict": "error", "code": "unavailable"},
)))

CASES.append(("negative", "019-approval-neg-consent-empty-scope.yaml", case_text(
    "approval-019-neg-consent-empty-scope", NORM_LEDGER, "consent_empty_scope",
    f(subject="patient-1", ttl=60),
    {"verdict": "error", "code": "non-empty consent scope"},
)))


def main():
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    pos = sum(1 for s, _, _ in CASES if s == "cases")
    neg = sum(1 for s, _, _ in CASES if s == "negative")
    print("generated %d cases (%d positive + %d negative) into conformance/approval/" % (
        len(CASES), pos, neg))


if __name__ == "__main__":
    main()
