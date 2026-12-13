#!/usr/bin/env python3
"""Naryad №1089 (issue #2278, wave N-1, P2): generate the N2 conformance
case battery of niche C2 — conformance/grant/{cases,negative}/*.yaml.
The cases are DATA for tests/conformance_grant.rs; the schema is fixed
by the runner. Re-run to regenerate deterministically."""
import os

ROOT = "/home/z/my-project/conformance/grant"
N = "docs/spec/capability-grant.md v0.1"


def case(cid, norm, op, expect, body=""):
    text = f"id: {cid}\nspec_norm: \"{norm}\"\nop: {op}\n{body}expect:\n"
    text += f"  verdict: {expect.get('verdict', 'ok')}\n"
    for k in ("stage", "code", "contains", "state"):
        if k in expect:
            text += f'  {k}: "{expect[k]}"\n'
    for k in ("remaining", "events", "revoked_count", "re_revoke_count",
              "parent_remaining", "child_remaining", "gate_remaining"):
        if k in expect:
            text += f"  {k}: {expect[k]}\n"
    for k in ("attenuates", "covers", "opaque_marker"):
        if k in expect:
            text += f"  {k}: {str(expect[k]).lower()}\n"
    return text


def row(prefix, scope, ttl, cls, uses, issuer="conformance-c2"):
    lines = [f"{prefix}scope: {scope}", f"{prefix}ttl: {ttl}",
             f"{prefix}class: {cls}", f"{prefix}uses: {uses}"]
    if prefix == "":
        lines.append(f"issuer: {issuer}")
    return "\n".join(lines) + "\n"


cases = []

# ── positives / boundaries (20) ────────────────────────────────────────
cases.append(("001-issue-once-ok.yaml", case(
    "grant-001-issue-once-ok", f"{N} §The verb vocabulary (grant_issue)", "issue",
    {"verdict": "ok"},
    row("", "c2-once:action", 60, "once", 0))))
cases.append(("002-issue-n-quota-ok.yaml", case(
    "grant-002-issue-n-quota-ok", f"{N} §The verb vocabulary (grant_issue)", "issue",
    {"verdict": "ok"},
    row("", "c2-n:action", 60, "n", 5))))
cases.append(("003-issue-unlimited-ok.yaml", case(
    "grant-003-issue-unlimited-ok", f"{N} §The verb vocabulary (grant_issue)", "issue",
    {"verdict": "ok", "remaining": -1},
    row("", "c2-unl:action", 60, "unlimited", 0))))
cases.append(("004-class-dsl-roundtrip.yaml", case(
    "grant-004-class-dsl-roundtrip", f"{N} §The verb vocabulary (the classes)", "class_dsl",
    {"verdict": "ok"},
    'class_words: ["once", "n", "unlimited"]\nuses: 7\n'
    'ledger_forms: ["once", "n:7", "unlimited"]\n')))
cases.append(("005-use-once-consumes.yaml", case(
    "grant-005-use-once-consumes", f"{N} §The verb vocabulary (grant_use)", "issue_use",
    {"verdict": "ok", "remaining": 0, "state": "consumed", "events": 2},
    row("", "c2-use-once:action", 60, "once", 0))))
cases.append(("006-use-n-metered.yaml", case(
    "grant-006-use-n-metered", f"{N} §The consumption contract", "use_sequence",
    {"verdict": "ok", "remaining": 0, "state": "active", "events": 4},
    row("", "c2-meter:action", 60, "n", 3) + 'steps: ["ok", "ok", "ok"]\n')))
cases.append(("007-use-unlimited-copyable.yaml", case(
    "grant-007-use-unlimited-copyable", f"{N} §The verb vocabulary (the classes)", "use_sequence",
    {"verdict": "ok", "remaining": -1, "events": 4},
    row("", "c2-copy:action", 60, "unlimited", 0) + 'steps: ["ok", "ok", "ok"]\n')))
cases.append(("008-subgrant-attenuates-scope.yaml", case(
    "grant-008-subgrant-attenuates-scope", f"{N} §The verb vocabulary (grant_subgrant)", "subgrant",
    {"verdict": "ok", "parent_remaining": -1, "child_remaining": 1},
    row("parent_", "c2-att:*", 3600, "unlimited", 0) +
    row("child_", "c2-att:mail.send", 3590, "once", 0))))
cases.append(("009-subgrant-n-quota-debit.yaml", case(
    "grant-009-subgrant-n-quota-debit", f"{N} §The verb vocabulary (grant_subgrant)", "subgrant",
    {"verdict": "ok", "parent_remaining": 6, "child_remaining": 4},
    row("parent_", "c2-debit:action", 3600, "n", 10) +
    row("child_", "c2-debit:action.narrow", 3590, "n", 4))))
cases.append(("010-subgrant-ttl-bound.yaml", case(
    "grant-010-subgrant-ttl-bound", f"{N} §The verb vocabulary (grant_subgrant)", "subgrant",
    {"verdict": "ok", "child_remaining": 2},
    row("parent_", "c2-ttl:action", 3600, "n", 5) +
    row("child_", "c2-ttl:action.short", 3590, "n", 2))))
cases.append(("011-subgrant-once-linear-transfer.yaml", case(
    "grant-011-subgrant-once-linear-transfer", f"{N} §The verb vocabulary (grant_subgrant)", "subgrant",
    {"verdict": "ok", "state": "consumed", "parent_remaining": 0, "child_remaining": 1},
    row("parent_", "c2-lin:action", 3600, "once", 0) +
    row("child_", "c2-lin:action.narrow", 3590, "once", 0))))
cases.append(("012-subgrant-unlimited-from-unlimited.yaml", case(
    "grant-012-subgrant-unlimited-from-unlimited", f"{N} §The verb vocabulary (grant_subgrant)", "subgrant",
    {"verdict": "ok", "parent_remaining": -1, "child_remaining": -1},
    row("parent_", "c2-unl-chain:*", 3600, "unlimited", 0) +
    row("child_", "c2-unl-chain:tool", 3590, "unlimited", 0))))
cases.append(("013-scope-algebra-wildcard.yaml", case(
    "grant-013-scope-algebra-wildcard", f"{N} §The refusal set (the scope algebra)", "scope_algebra",
    {"verdict": "ok", "attenuates": True, "covers": True},
    'attenuates_parent: "c2-scope:*"\nattenuates_child: "c2-scope:mail.send"\n'
    'grant_scope: "db:drop:*"\nop_name: drop\ntable: Users\n')))
cases.append(("014-scope-algebra-shorter-narrows.yaml", case(
    "grant-014-scope-algebra-shorter-narrows", f"{N} §The refusal set (the scope algebra)", "scope_algebra",
    {"verdict": "ok", "attenuates": True, "covers": False},
    'attenuates_parent: "c2-scope2:drop:users"\nattenuates_child: "c2-scope2:drop"\n'
    'grant_scope: "c2-scope2:drop"\nop_name: drop\ntable: users\n')))
cases.append(("015-scope-algebra-case-insensitive.yaml", case(
    "grant-015-scope-algebra-case-insensitive", f"{N} §The refusal set (the scope algebra)", "scope_algebra",
    {"verdict": "ok", "attenuates": True},
    'attenuates_parent: "C2-SCOPE3:*"\nattenuates_child: "c2-scope3:mail"\n'
    'grant_scope: "c2-scope3:*"\nop_name: drop\ntable: users\n')))
cases.append(("016-authorize-baseline-standard.yaml", case(
    "grant-016-authorize-baseline-standard", f"{N} §The consumption contract", "authorize_gate",
    {"verdict": "ok"},
    'carrier: db_execute\nmode: baseline\n')))
cases.append(("017-authorize-via-grant-consumes.yaml", case(
    "grant-017-authorize-via-grant-consumes", f"{N} §The consumption contract", "authorize_gate",
    {"verdict": "ok", "gate_remaining": 1},
    'carrier: http_post\nmode: granted\n' + row("", "builtin:http_post", 60, "n", 2))))
cases.append(("018-state-view-fields.yaml", case(
    "grant-018-state-view-fields", f"{N} §The token (the typed view)", "state_view",
    {"verdict": "ok"},
    row("", "c2-view:action", 60, "n", 5) +
    'view_asserts:\n  scope: "c2-view:action"\n  class: "n:5"\n  revoked: false\n  state: active\n  quota: 5\n')))
cases.append(("019-mint-view-typed.yaml", case(
    "grant-019-mint-view-typed", f"{N} §The token (non-printable, non-serializable)", "mint_view",
    {"verdict": "ok", "opaque_marker": True},
    row("", "c2-typed:action", 60, "once", 0))))
cases.append(("020-ledger-events-journal.yaml", case(
    "grant-020-ledger-events-journal", f"{N} §The Ledger binding", "ledger_events",
    {"verdict": "ok", "events": 3},
    row("", "c2-journal:action", 60, "n", 5))))

# ── negatives (15): a silent pass is the RUNNER'S failure ─────────────
cases.append(("021-neg-issue-empty-scope.yaml", case(
    "grant-021-neg-issue-empty-scope", f"{N} §The verb vocabulary (grant_issue)", "issue",
    {"verdict": "error", "code": "scope must be a non-empty string"},
    row("", "   ", 60, "once", 0))))
cases.append(("022-neg-class-unknown.yaml", case(
    "grant-022-neg-class-unknown", f"{N} §The verb vocabulary (the classes)", "class_dsl",
    {"verdict": "error", "code": "unknown class"},
    'class_words: ["forever"]\nuses: 0\nledger_forms: []\n')))
cases.append(("023-neg-use-expired.yaml", case(
    "grant-023-neg-use-expired", f"{N} §The refusal set (GRANT_EXPIRED)", "issue_use",
    {"verdict": "error", "stage": "use", "code": "GRANT_EXPIRED"},
    row("", "c2-exp:action", 0, "once", 0))))
cases.append(("024-neg-use-once-reused.yaml", case(
    "grant-024-neg-use-once-reused", f"{N} §The refusal set (GRANT_REUSED)", "use_sequence",
    {"verdict": "error", "stage": "use_2", "code": "GRANT_REUSED",
     "remaining": 0, "state": "consumed"},
    row("", "c2-replay:action", 60, "once", 0) + 'steps: ["ok", "error:GRANT_REUSED"]\n')))
cases.append(("025-neg-use-n-exhausted.yaml", case(
    "grant-025-neg-use-n-exhausted", f"{N} §The refusal set (GRANT_EXHAUSTED)", "use_sequence",
    {"verdict": "error", "stage": "use_3", "code": "GRANT_EXHAUSTED",
     "remaining": 0, "state": "active"},
    row("", "c2-budget:action", 60, "n", 2) +
    'steps: ["ok", "ok", "error:GRANT_EXHAUSTED"]\n')))
cases.append(("026-neg-subgrant-scope-escalation.yaml", case(
    "grant-026-neg-subgrant-scope-escalation", f"{N} §The refusal set (GRANT_ESCALATION)", "subgrant",
    {"verdict": "error", "stage": "subgrant", "code": "GRANT_ESCALATION",
     "contains": "does not attenuate"},
    row("parent_", "c2-esc1:mail.send", 3600, "n", 5) +
    row("child_", "c2-esc1:*", 3590, "n", 2))))
cases.append(("027-neg-subgrant-segment-escalation.yaml", case(
    "grant-027-neg-subgrant-segment-escalation", f"{N} §The refusal set (GRANT_ESCALATION)", "subgrant",
    {"verdict": "error", "stage": "subgrant", "code": "GRANT_ESCALATION",
     "contains": "does not attenuate"},
    row("parent_", "c2-esc2:drop", 3600, "n", 5) +
    row("child_", "c2-esc2:drop:users", 3590, "n", 2))))
cases.append(("028-neg-subgrant-ttl-escalation.yaml", case(
    "grant-028-neg-subgrant-ttl-escalation", f"{N} §The refusal set (GRANT_ESCALATION)", "subgrant",
    {"verdict": "error", "stage": "subgrant", "code": "GRANT_ESCALATION",
     "contains": "would outlive"},
    row("parent_", "c2-esc3:action", 60, "n", 5) +
    row("child_", "c2-esc3:action.narrow", 3600, "n", 2))))
cases.append(("029-neg-subgrant-class-escalation.yaml", case(
    "grant-029-neg-subgrant-class-escalation", f"{N} §The refusal set (GRANT_ESCALATION)", "subgrant",
    {"verdict": "error", "stage": "subgrant", "code": "GRANT_ESCALATION",
     "contains": "outranks"},
    row("parent_", "c2-esc4:action", 3600, "once", 0) +
    row("child_", "c2-esc4:action.narrow", 3590, "n", 2))))
cases.append(("030-neg-subgrant-quota-overdebit.yaml", case(
    "grant-030-neg-subgrant-quota-overdebit", f"{N} §The verb vocabulary (the quota conservation)", "subgrant",
    {"verdict": "error", "stage": "subgrant", "code": "GRANT_ESCALATION",
     "contains": "exceeds parent"},
    row("parent_", "c2-esc5:action", 3600, "n", 2) +
    row("child_", "c2-esc5:action.narrow", 3590, "n", 5))))
cases.append(("031-neg-subgrant-twice-once-parent.yaml", case(
    "grant-031-neg-subgrant-twice-once-parent", f"{N} §The verb vocabulary (the linear transfer)", "subgrant_twice",
    {"verdict": "error", "stage": "subgrant_2", "code": "GRANT_REUSED"},
    row("parent_", "c2-amp:action", 3600, "once", 0) +
    row("child_", "c2-amp:child.one", 3590, "once", 0) +
    row("child2_", "c2-amp:child.two", 3590, "once", 0))))
cases.append(("032-neg-revoke-cascade.yaml", case(
    "grant-032-neg-revoke-cascade", f"{N} §The verb vocabulary (grant_revoke)", "revoke_cascade",
    {"verdict": "error", "stage": "child_use", "code": "GRANT_REVOKED",
     "revoked_count": 2, "re_revoke_count": 0},
    row("parent_", "c2-casc:action", 3600, "n", 5) +
    row("child_", "c2-casc:action.narrow", 3590, "n", 2))))
cases.append(("033-neg-forged-handle-fabricated.yaml", case(
    "grant-033-neg-forged-handle-fabricated", f"{N} §The token (the ledger is the truth)", "forged_handle",
    {"verdict": "error", "code": "GRANT_MISSING"},
    'fabricated_id: "c2-forged-no-such-row"\n')))
cases.append(("034-neg-forged-handle-serde-tombstone.yaml", case(
    "grant-034-neg-forged-handle-serde-tombstone", f"{N} §The token (non-serializable)", "serde_tombstone",
    {"verdict": "error", "code": "GRANT_MISSING", "opaque_marker": True},
    row("", "c2-tomb:action", 60, "once", 0))))
cases.append(("035-neg-authorize-no-grant.yaml", case(
    "grant-035-neg-authorize-no-grant", f"{N} §The refusal set (IRREVERSIBLE_NO_GRANT)", "authorize_gate",
    {"verdict": "error", "code": "IRREVERSIBLE_NO_GRANT"},
    'carrier: smtp_send\nmode: refused\n')))

os.makedirs(f"{ROOT}/cases", exist_ok=True)
os.makedirs(f"{ROOT}/negative", exist_ok=True)
for sub in ("cases", "negative"):  # the regen is total — no stale files
    dr = f"{ROOT}/{sub}"
    for stale in os.listdir(dr):
        os.remove(os.path.join(dr, stale))
for fname, text in cases:
    sub = "negative" if "-neg-" in fname else "cases"
    with open(f"{ROOT}/{sub}/{fname}", "w", encoding="utf-8") as f:
        f.write(text)

# the sanity pass: every file parses as YAML and carries the schema keys
import yaml
OPS = {"issue", "issue_use", "use_sequence", "subgrant", "subgrant_twice",
       "revoke_cascade", "forged_handle", "serde_tombstone", "scope_algebra",
       "authorize_gate", "state_view", "mint_view", "ledger_events", "class_dsl"}
count = {"cases": 0, "negative": 0}
for sub in ("cases", "negative"):
    for fname in sorted(os.listdir(f"{ROOT}/{sub}")):
        with open(f"{ROOT}/{sub}/{fname}", encoding="utf-8") as f:
            doc = yaml.safe_load(f)
        assert set(("id", "spec_norm", "op", "expect")) <= set(doc), fname
        assert doc["op"] in OPS, (fname, doc["op"])
        exp = doc["expect"]
        assert exp["verdict"] in ("ok", "error"), fname
        if sub == "negative":
            assert exp["verdict"] == "error" and "code" in exp, fname
        else:
            assert exp["verdict"] == "ok", fname
        count[sub] += 1
print("generated:", count, "total:", sum(count.values()))
