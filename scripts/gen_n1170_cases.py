#!/usr/bin/env python3
"""Naryad №1170 (issue #2482, волна W-H, P2): the case generator of the
N2 conformance set of niche C9 — conformance/audit-evidence/.

The set rides docs/spec/non-permeability.md v0.2 §The audit-evidence
package (ADR-0247): the deterministic, digest-pinned evidence package
for the external audit. The surfaces driven by the battery are the
№1169 producer (the CLI `mlog audit evidence build|verify` over the
live tree; the ONE library routine src/audit_evidence.rs). 19 cases
(11 positive/boundary + 8 negative) — the counter is ONLY-UP.

The case words from the issue → the ops:
- «сборка на фикстуре пакета» → build_happy (the live tree IS the
  fixture: the producer is an OFFLINE builder over the tree, the №415
  posture — the package builds where the evidence lives);
- «верификация digest-пина consumer-проверкой» → verify_happy +
  verify_idempotent_recheck (the pin is CHECKED, not assumed —
  ADR-0247 §2.3);
- «byte-identity двойной сборки» → build_twice_byte_identity;
- «подменённый факт» → neg_tampered_fact (DIGEST PIN diverges);
- «вырезанная секция» → neg_cut_section (+ the emptied form);
- «битый снапшот-якорь» → neg_broken_anchor (the 40/64-hex form);
- «дубль-секция» → neg_duplicate_section (the exact-once structural
  gate — the pin covers the extracted parts, a smuggled copy rides
  outside them, so the structural gate refuses before the pin);
- «unknown-флаг продюсера» → neg_unknown_flag (clap, exit ≠ 0);
- the №1134 posture → neg_malformed_key (a malformed signing key is a
  loud refusal, never a silent fallback);
- the unanchored-build form → neg_missing_anchor (a package outside a
  resolvable snapshot refuses BEFORE the assembly).
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "audit-evidence")

NORM_FORMAT = "docs/spec/non-permeability.md v0.2 §The audit-evidence package (ADR-0247 §2.1; the five parts in the fixed canonical order)"
NORM_DETERMINISM = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the determinism contract (ADR-0247 §2.2: byte-identical double build, no wall-clock)"
NORM_VERIFY = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the fail-closed refusals (ADR-0247 §2.3: the pin is checked, not assumed; the №1164 F2 lesson)"
NORM_SSOT = NORM_FORMAT + " (part 2 — the machine facts quoted VERBATIM from their own SSOTs, the №735 discipline)"
NORM_ANCHOR = NORM_FORMAT + " (part 1 — the snapshot anchor pins WHAT the package quotes)"
NORM_PIN = NORM_FORMAT + " (part 5 — the SHA-256 digest pin over parts 1–4 in the fixed order, the №868 form)"
NORM_UNSIGNED = NORM_FORMAT + " (the optional companion bundle — METALOGOS_ATTEST_KEY unset = the honest unsigned marking, the №1134 posture)"
NORM_BUNDLE = NORM_FORMAT + " (the companion ed25519 bundle — the attest kernel's own API consumed; the subject IS the package digest pin)"
NORM_USAGE = NORM_VERIFY + " (the usage boundary — unknown flags refuse, №1060/№284)"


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
    for key in ("contains", "not_contains", "sections_in_order", "sources"):
        if key in expect:
            lines.append("  " + key + ": [" + ", ".join(
                "\"" + v.replace("\"", "\\\"") + "\"" for v in expect[key]
            ) + "]")
    if "digest_len" in expect:
        lines.append("  digest_len: " + str(expect["digest_len"]))
    if "bundle_absent" in expect:
        lines.append("  bundle_absent: " + ("true" if expect["bundle_absent"] else "false"))
    return "\n".join(lines) + "\n"


def f(**kw):
    out = []
    for k, v in kw.items():
        if isinstance(v, bool):
            out.append(k + ": " + ("true" if v else "false"))
        else:
            out.append(k + ": " + str(v))
    return out


CASES = []

# ── positive/boundary (11) ─────────────────────────────────────────────

CASES.append(("cases", "001-audit-evidence-build-happy.yaml", case_text(
    "audit-evidence-001-build-happy", NORM_FORMAT, "build_happy", [],
    {"verdict": "ok",
     "contains": ["METALOGOS AUDIT EVIDENCE PACKAGE — audit-evidence/v1",
                  "commit_sha: ", "version: ", "grammar_rev: "]},
)))

CASES.append(("cases", "002-audit-evidence-build-twice-byte-identity.yaml", case_text(
    "audit-evidence-002-build-twice-byte-identity", NORM_DETERMINISM, "build_twice", [],
    {"verdict": "ok", "contains": ["byte-identical=true"]},
)))

CASES.append(("cases", "003-audit-evidence-verify-happy.yaml", case_text(
    "audit-evidence-003-verify-happy", NORM_VERIFY, "verify_happy", [],
    {"verdict": "ok", "contains": ["VERIFY OK"]},
)))

CASES.append(("cases", "004-audit-evidence-five-parts-canonical-order.yaml", case_text(
    "audit-evidence-004-five-parts-canonical-order", NORM_FORMAT, "package_form", [],
    {"verdict": "ok", "sections_in_order": [
        "---BEGIN MACHINE FACTS (VERBATIM QUOTES)---",
        "---END MACHINE FACTS---",
        "---BEGIN EVIDENCE INDEX (PATHS)---",
        "---END EVIDENCE INDEX---",
        "---BEGIN REPRO COMMANDS---",
        "---END REPRO COMMANDS---",
        "package_digest: ",
        "signature: "]},
)))

CASES.append(("cases", "005-audit-evidence-facts-verbatim-quotes.yaml", case_text(
    "audit-evidence-005-facts-verbatim-quotes", NORM_SSOT, "facts_verbatim", [],
    {"verdict": "ok", "sources": ["docs/metrics.md", "conformance/property/README.md"]},
)))

CASES.append(("cases", "006-audit-evidence-anchor-equals-live-head.yaml", case_text(
    "audit-evidence-006-anchor-equals-live-head", NORM_ANCHOR, "anchor_live", [],
    {"verdict": "ok"},
)))

CASES.append(("cases", "007-audit-evidence-digest-pin-form.yaml", case_text(
    "audit-evidence-007-digest-pin-form", NORM_PIN, "digest_form", [],
    {"verdict": "ok", "digest_len": 64},
)))

CASES.append(("cases", "008-audit-evidence-unsigned-marking-honest.yaml", case_text(
    "audit-evidence-008-unsigned-marking-honest", NORM_UNSIGNED, "unsigned_marking", [],
    {"verdict": "ok", "contains": ["signature: unsigned"], "bundle_absent": True},
)))

CASES.append(("cases", "009-audit-evidence-keyed-companion-bundle.yaml", case_text(
    "audit-evidence-009-keyed-companion-bundle", NORM_BUNDLE, "keyed_bundle", [],
    {"verdict": "ok",
     "contains": ["metalogos-audit-evidence-bundle", "\"subject\"", "ed25519"]},
)))

CASES.append(("cases", "010-audit-evidence-verify-counts-surface.yaml", case_text(
    "audit-evidence-010-verify-counts-surface", NORM_VERIFY, "verify_counts", [],
    {"verdict": "ok", "contains": ["VERIFY OK", "5 fact row(s)", "4 repro commands"]},
)))

CASES.append(("cases", "011-audit-evidence-verify-idempotent-recheck.yaml", case_text(
    "audit-evidence-011-verify-idempotent-recheck", NORM_VERIFY, "verify_recheck", [],
    {"verdict": "ok", "contains": ["VERIFY OK", "re-verify"]},
)))

# ── negative (8) — every one MUST refuse; a silent pass is the
#    RUNNER'S failure ────────────────────────────────────────────────────

CASES.append(("negative", "012-audit-evidence-neg-tampered-fact.yaml", case_text(
    "audit-evidence-012-neg-tampered-fact", NORM_VERIFY, "verify_tamper", [],
    {"verdict": "error", "code": "DIGEST PIN diverges"},
)))

CASES.append(("negative", "013-audit-evidence-neg-cut-section.yaml", case_text(
    "audit-evidence-013-neg-cut-section", NORM_VERIFY, "verify_cut_section", [],
    {"verdict": "error", "code": "repro-commands"},
)))

CASES.append(("negative", "014-audit-evidence-neg-emptied-section.yaml", case_text(
    "audit-evidence-014-neg-emptied-section", NORM_VERIFY, "verify_emptied_section", [],
    {"verdict": "error", "code": "EMPTY"},
)))

CASES.append(("negative", "015-audit-evidence-neg-broken-anchor.yaml", case_text(
    "audit-evidence-015-neg-broken-anchor", NORM_VERIFY, "verify_broken_anchor", [],
    {"verdict": "error", "code": "40/64-hex"},
)))

CASES.append(("negative", "016-audit-evidence-neg-duplicate-section.yaml", case_text(
    "audit-evidence-016-neg-duplicate-section", NORM_VERIFY, "verify_duplicate_section", [],
    {"verdict": "error", "code": "DUPLICATED"},
)))

CASES.append(("negative", "017-audit-evidence-neg-unknown-flag.yaml", case_text(
    "audit-evidence-017-neg-unknown-flag", NORM_USAGE, "unknown_flag", [],
    {"verdict": "error", "code": "unexpected argument"},
)))

CASES.append(("negative", "018-audit-evidence-neg-malformed-key.yaml", case_text(
    "audit-evidence-018-neg-malformed-key", NORM_UNSIGNED, "malformed_key", [],
    {"verdict": "error", "code": "not hex"},
)))

CASES.append(("negative", "019-audit-evidence-neg-missing-anchor.yaml", case_text(
    "audit-evidence-019-neg-missing-anchor", NORM_ANCHOR, "missing_anchor", [],
    {"verdict": "error", "code": "does not resolve"},
)))


def main():
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    pos = sum(1 for s, _, _ in CASES if s == "cases")
    neg = sum(1 for s, _, _ in CASES if s == "negative")
    print("generated %d cases (%d positive + %d negative) into conformance/audit-evidence/" % (
        len(CASES), pos, neg))


if __name__ == "__main__":
    main()
