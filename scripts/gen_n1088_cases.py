#!/usr/bin/env python3
"""Naryad №1088 (issue #2277, wave N-1, P2): generate the N2 conformance
case battery of niche C1 — conformance/attest/{cases,negative}/*.yaml.
The cases are DATA for tests/conformance_attest.rs; the schema is fixed
by the runner. Re-run to regenerate deterministically."""
import hashlib
import os

ROOT = "/home/z/my-project/conformance/attest"

def d(seed: str) -> str:
    return hashlib.sha256(seed.encode()).hexdigest()

def row(actor="office-machine", subject="vocab-pin-sandbox",
        parts=None, claim="vocabulary.frozen.SANDBOX_SENSITIVE_PATH",
        kind="artifact", reference="src/audit.rs", digest=None,
        resolves=True, live_digest=None, verifier="gen_metrics--check",
        issued_at=1000, ttl=0):
    if parts is None:
        parts = ["frozen", "SANDBOX_SENSITIVE_PATH"]
    lines = [
        f"- actor: {actor}",
        f"  subject: {subject}",
        "  parts: [" + ", ".join(parts) + "]",
        f"  claim: {claim}",
        f"  kind: {kind}",
        f"  reference: {reference}",
        f'  digest: "{digest or d(reference)}"',
    ]
    if not resolves:
        lines.append("  resolves: false")
    if live_digest:
        lines.append(f'  live_digest: "{live_digest}"')
    lines += [
        f"  verifier: {verifier}",
        f"  issued_at: {issued_at}",
        f"  ttl: {ttl}",
    ]
    return "\n".join(lines)

def case(cid, norm, op, expect, body=""):
    text = f"id: {cid}\nspec_norm: \"{norm}\"\nop: {op}\n{body}expect:\n"
    verdict = expect.get("verdict", "ok")
    text += f"  verdict: {verdict}\n"
    for k in ("code", "contains"):
        if k in expect:
            text += f'  {k}: "{expect[k]}"\n'
    for k in ("rows_total", "rows_live"):
        if k in expect:
            text += f"  {k}: {expect[k]}\n"
    return text

N = "docs/spec/compliance-evidence.md v0.1"  # the spec every case cites
cases = []  # (filename, text)

# ── positives / boundaries (24) ────────────────────────────────────────
cases.append(("001-single-row-compiles.yaml", case(
    "attest-001-single-row-compiles", f"{N} §The bundle", "compile",
    {"rows_total": 1, "rows_live": 1},
    "now: 2000\nrows:\n" + row() + "\n")))
cases.append(("002-bundle-all-eight-fields.yaml", case(
    "attest-002-bundle-all-eight-fields", f"{N} §The bundle (the field table)", "compile",
    {"contains": "claim=vocabulary.frozen.SANDBOX_SENSITIVE_PATH"},
    "now: 2000\nrows:\n" + row() + "\n")))
cases.append(("003-determinism-byte-identical.yaml", case(
    "attest-003-determinism-byte-identical", f"{N} §The determinism contract", "determinism",
    {"verdict": "ok"},
    "now: 2000\nrows:\n" + row() + "\n" + row(subject="vocab-pin-second",
        parts=["frozen", "SECOND"], claim="gate.record.goal_approval_coverage_bp",
        reference="src/approval.rs") + "\n")))
cases.append(("004-determinism-sorted-by-digest.yaml", case(
    "attest-004-determinism-sorted-by-digest", f"{N} §The determinism contract", "determinism",
    {"contains": "sorted"},
    "now: 2000\nrows:\n" + row(subject="vocab-pin-zebra", parts=["frozen", "ZEBRA"],
        reference="src/audit.rs") + "\n" + row(subject="vocab-pin-alpha",
        parts=["frozen", "ALPHA"], reference="src/audit.rs") + "\n")))
cases.append(("005-package-digest-stamped.yaml", case(
    "attest-005-package-digest-stamped", f"{N} §The determinism contract", "package_digest",
    {"verdict": "ok"},
    "now: 2000\nrows:\n" + row() + "\n")))
cases.append(("006-verify-inside-window.yaml", case(
    "attest-006-verify-inside-window", f"{N} §The bundle (the window field)", "verify",
    {"verdict": "ok"},
    "verify_now: 1500\nrows:\n" + row(ttl=900) + "\n")))
cases.append(("007-verify-no-window-ttl0.yaml", case(
    "attest-007-verify-no-window-ttl0", f"{N} §The bundle (the no-window form)", "verify",
    {"verdict": "ok"},
    "verify_now: 18446744073709551000\nrows:\n" + row(ttl=0) + "\n")))
cases.append(("008-neg-verify-past-expiry.yaml", case(
    "attest-008-neg-verify-past-expiry", f"{N} §The refusal set (expired)", "verify",
    {"verdict": "error", "code": "deny"},
    "verify_now: 1900\nrows:\n" + row(ttl=900) + "\n")))
cases.append(("009-neg-verify-before-issued.yaml", case(
    "attest-009-neg-verify-before-issued", f"{N} §The refusal set (not yet valid)", "verify",
    {"verdict": "error", "code": "deny"},
    "verify_now: 500\nrows:\n" + row(ttl=900) + "\n")))
cases.append(("010-neg-verify-revoked.yaml", case(
    "attest-010-neg-verify-revoked", f"{N} §The refusal set (revoked)", "revoke_and_verify",
    {"verdict": "error", "code": "deny"},
    "verify_now: 1500\nrows:\n" + row(ttl=900) + "\n")))
cases.append(("011-bundle-revoked-stays.yaml", case(
    "attest-011-bundle-revoked-stays", f"{N} §The bundle (revoked STAYS)", "revoke_and_compile",
    {"contains": "revoked", "rows_total": 1},
    "now: 2000\nrows:\n" + row() + "\n")))
cases.append(("012-bundle-expired-status.yaml", case(
    "attest-012-bundle-expired-status", f"{N} §The bundle (the lifecycle verdict)", "compile",
    {"contains": "expired", "rows_total": 1, "rows_live": 0},
    "now: 2000\nrows:\n" + row(ttl=900) + "\n")))
cases.append(("013-subject-digest-equal-parts.yaml", case(
    "attest-013-subject-digest-equal-parts", f"{N} §The bundle (subject_digest)", "subject_digest_compare",
    {"contains": "equal"},
    "rows:\n" + row(parts=["frozen", "SANDBOX_SENSITIVE_PATH"]) + "\n" +
    row(subject="vocab-pin-other", parts=["frozen", "SANDBOX_SENSITIVE_PATH"]) + "\n")))
cases.append(("014-subject-digest-differs-part.yaml", case(
    "attest-014-subject-digest-differs-part", f"{N} §The bundle (subject_digest)", "subject_digest_compare",
    {"contains": "differ"},
    "rows:\n" + row(parts=["frozen", "SANDBOX_SENSITIVE_PATH"]) + "\n" +
    row(parts=["frozen", "OTHER_PATH"]) + "\n")))
cases.append(("015-row-digest-differs-verifier.yaml", case(
    "attest-015-row-digest-differs-verifier", f"{N} §The bundle (row_digest)", "row_digest_compare",
    {"contains": "differ"},
    "rows:\n" + row() + "\n" + row(verifier="other-check") + "\n")))
kinds = [("ledger", "ledger-seq-42"), ("mandate", "carrier:cron_run"),
         ("passport", "passport-model-1"), ("capability", "builtin:file_write"),
         ("gateway", "gateway-policy-1"), ("artifact", "src/audit.rs")]
kind_rows = "\n".join(
    row(subject=f"kind-check-{i}", parts=["kind", str(i)],
        claim=f"gate.record.kind-{i}", kind=k, reference=r)
    for i, (k, r) in enumerate(kinds))
cases.append(("016-evidence-kinds-all-six.yaml", case(
    "attest-016-evidence-kinds-all-six", f"{N} §The evidence kinds (the closed set)", "compile",
    {"rows_total": 6, "rows_live": 6},
    "now: 2000\nrows:\n" + kind_rows + "\n")))
cases.append(("017-claim-family-gate-record.yaml", case(
    "attest-017-claim-family-gate-record", f"{N} §The bundle (the claim families)", "compile",
    {"contains": "claim=gate.record.goal_approval_coverage_bp"},
    "now: 2000\nrows:\n" + row(subject="gate-goal-pin", parts=["gate", "goal"],
        claim="gate.record.goal_approval_coverage_bp",
        reference="scripts/ci/gate_036_goals.txt") + "\n")))
cases.append(("018-roundtrip-parse-row.yaml", case(
    "attest-018-roundtrip-parse-row", f"{N} §The refusal set (the roundtrip guard)", "parse_row",
    {"contains": "vocabulary.frozen.SANDBOX_SENSITIVE_PATH"},
    "now: 2000\nrows:\n" + row() + "\n")))
cases.append(("019-consumer-vocabulary-frozen.yaml", case(
    "attest-019-consumer-vocabulary-frozen", f"{N} §The rule-mapping registry", "consumer_verdict",
    {"verdict": "ok"},
    "claim: vocabulary.frozen.SANDBOX_SENSITIVE_PATH\n")))
cases.append(("020-consumer-gate-record.yaml", case(
    "attest-020-consumer-gate-record", f"{N} §The rule-mapping registry", "consumer_verdict",
    {"verdict": "ok"},
    "claim: gate.record.goal_approval_coverage_bp\n")))
cases.append(("021-consumer-parent-adr.yaml", case(
    "attest-021-consumer-parent-adr", f"{N} §The rule-mapping registry", "consumer_verdict",
    {"verdict": "ok"},
    "claim: parent.adr-0167-ledger\n")))
cases.append(("022-consumer-baseline-record.yaml", case(
    "attest-022-consumer-baseline-record", f"{N} §The rule-mapping registry", "consumer_verdict",
    {"verdict": "ok"},
    "claim: baseline.record.1\n")))
cases.append(("023-neg-verify-exclusive-bound.yaml", case(
    "attest-023-neg-verify-exclusive-bound", f"{N} §The bundle (the exclusive window)", "verify",
    {"verdict": "error", "code": "deny"},
    "verify_now: 1900\nrows:\n" + row(issued_at=1000, ttl=900) + "\n")))
cases.append(("024-verify-just-inside-bound.yaml", case(
    "attest-024-verify-just-inside-bound", f"{N} §The bundle (the exclusive window)", "verify",
    {"verdict": "ok"},
    "verify_now: 1899\nrows:\n" + row(issued_at=1000, ttl=900) + "\n")))

# ── negatives (16): a silent pass is the RUNNER'S failure ─────────────
cases.append(("025-neg-empty-actor.yaml", case(
    "attest-025-neg-empty-actor", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "the actor must be non-empty"},
    "rows:\n" + row(actor="   ") + "\n")))
cases.append(("026-neg-empty-claim.yaml", case(
    "attest-026-neg-empty-claim", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "the claim must be non-empty"},
    "rows:\n" + row(claim="") + "\n")))
cases.append(("027-neg-empty-verifier.yaml", case(
    "attest-027-neg-empty-verifier", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "the verifier must be non-empty"},
    "rows:\n" + row(verifier="") + "\n")))
cases.append(("028-neg-empty-subject-parts.yaml", case(
    "attest-028-neg-empty-subject-parts", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "the subject parts must be non-empty"},
    "rows:\n" + row(subject="vocab-pin-no-parts", parts=[]) + "\n")))
cases.append(("029-neg-empty-evidence-reference.yaml", case(
    "attest-029-neg-empty-evidence-reference", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "the evidence reference must be non-empty"},
    "rows:\n" + row(reference="") + "\n")))
cases.append(("030-neg-digest-not-hex.yaml", case(
    "attest-030-neg-digest-not-hex", f"{N} §The refusal set (constructor)", "issue",
    {"verdict": "error", "code": "must be a lowercase SHA-256 hex"},
    "rows:\n" + row(digest="zz" * 32) + "\n")))
cases.append(("031-neg-dangling-parent.yaml", case(
    "attest-031-neg-dangling-parent", f"{N} §The refusal set (dangling parent)", "issue",
    {"verdict": "error", "code": "absent"},
    "rows:\n" + row(reference="src/absent.rs", resolves=False) + "\n")))
cases.append(("032-neg-line-contract-space.yaml", case(
    "attest-032-neg-line-contract-space", f"{N} §The bundle (the v1 line contract)", "compile",
    {"verdict": "error", "code": "line contract"},
    "now: 2000\nrows:\n" + row(subject="two words") + "\n")))
cases.append(("033-neg-line-contract-break.yaml", case(
    "attest-033-neg-line-contract-break", f"{N} §The bundle (the v1 line contract)", "compile",
    {"verdict": "error", "code": "line contract"},
    # a REAL newline inside the field value — the YAML double-quoted
    # escape carries the actual 0x0A into the kernel check
    "now: 2000\nrows:\n"
    "- actor: office-machine\n"
    "  subject: vocab-pin-broken\n"
    "  parts: [frozen, BROKEN]\n"
    "  claim: \"vocabulary.frozen.BROKEN\\nCLAIM\"\n"
    f'  kind: artifact\n  reference: src/audit.rs\n  digest: "{d("src/audit.rs")}"\n'
    "  verifier: gen_metrics--check\n  issued_at: 1000\n  ttl: 0\n")))
cases.append(("034-neg-compile-evidence-mismatch.yaml", case(
    "attest-034-neg-compile-evidence-mismatch", f"{N} §The refusal set (the map never lies)", "compile",
    {"verdict": "error", "code": "does not match the source"},
    "now: 2000\nrows:\n" + row(live_digest=d("different-bytes")) + "\n")))
cases.append(("035-neg-package-tamper.yaml", case(
    "attest-035-neg-package-tamper", f"{N} §The determinism contract (the stamp)", "package_digest",
    {"verdict": "error", "code": "diverges"},
    "now: 2000\nmutate:\n  find: \"verifier=gen_metrics--check\"\n  replace: \"verifier=tampered--check\"\nrows:\n" + row() + "\n")))
cases.append(("036-neg-row-digest-tamper.yaml", case(
    "attest-036-neg-row-digest-tamper", f"{N} §The refusal set (the pinned row)", "row_digest_tamper",
    {"verdict": "error", "code": "re-digest"},
    "now: 2000\nmutate:\n  find: \"verifier=gen_metrics--check\"\n  replace: \"verifier=tampered--check\"\nrows:\n" + row() + "\n")))
cases.append(("037-neg-consumer-unmapped-custom.yaml", case(
    "attest-037-neg-consumer-unmapped-custom", f"{N} §UNMAPPED_RULE", "consumer_verdict",
    {"verdict": "error", "code": "UNMAPPED_RULE"},
    "claim: custom.new.claim\n")))
cases.append(("038-neg-consumer-unmapped-vendor.yaml", case(
    "attest-038-neg-consumer-unmapped-vendor", f"{N} §UNMAPPED_RULE", "consumer_verdict",
    {"verdict": "error", "code": "UNMAPPED_RULE"},
    "claim: vendor.magic.claim\n")))
cases.append(("039-neg-consumer-unmapped-doc-upgrade.yaml", case(
    "attest-039-neg-consumer-unmapped-doc-upgrade",
    f"{N} §UNMAPPED_RULE (a live family with no mapping row)", "consumer_verdict",
    {"verdict": "error", "code": "UNMAPPED_RULE"},
    "claim: doc.upgrade-0.40.0\n")))
cases.append(("040-neg-parse-garbage.yaml", case(
    "attest-040-neg-parse-garbage", f"{N} §The refusal set (the parser)", "parse_garbage",
    {"verdict": "error", "code": "not a v1 row"},
    'garbage: "not a row line at all"\n')))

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
count = {"cases": 0, "negative": 0}
for sub in ("cases", "negative"):
    for fname in sorted(os.listdir(f"{ROOT}/{sub}")):
        with open(f"{ROOT}/{sub}/{fname}", encoding="utf-8") as f:
            doc = yaml.safe_load(f)
        assert set(("id", "spec_norm", "op", "expect")) <= set(doc), fname
        assert doc["expect"]["verdict"] in ("ok", "error"), fname
        assert doc["op"] in ("issue", "compile", "determinism", "package_digest",
                             "row_digest_tamper", "verify", "consumer_verdict",
                             "parse_row", "parse_garbage", "revoke_and_compile", "revoke_and_verify",
                             "subject_digest_compare", "row_digest_compare"), fname
        count[sub] += 1
print("generated:", count, "total:", sum(count.values()))
