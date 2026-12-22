#!/usr/bin/env python3
"""Naryad №1099 (issue #2288, wave N-1, P2): the case generator of the
N2 conformance set of niche C12 — conformance/registry/.

The set rides docs/spec/registry.md v0.1 (the signed package registry:
the manifest, the canonical digest document, the HMAC signature chain,
the consumer pins, the fail-closed verify, the build order; ADR-0218
over ADR-0019). 25 cases (15 positive/boundary + 10 negative) — the
counter is ONLY-UP.

Honest contour mapping (the issue's case words → the spec v0.1):
- «манифест и подпись» → LIVE: the mlog.toml identity fields + the
  pack/keygen/sign/verify chain (ADR-0218 §2) — the battery drives
  the real mlogpkg CLI.
- «аттестации» → the RELEASE side is LIVE (the Sigstore keyless +
  SBOM + SHA256SUMS wiring — the C7 set's own roster carriers); the
  PACKAGE-side per-package SLSA attestation is ABSENT (§Attestations)
  — the live package-side attestation is the HMAC signature, which
  the battery pins; the release wiring literals stay the C7 set's
  surface (no duplicate here).
- «отзыв (yank)» → the machine is ABSENT (§Revocation — zero yank
  surface on main); the honest contour is the norm's LIVE half: the
  INTEGRITY CHAIN, not metadata, decides installability — a pinned
  consumer builds regardless of any yank surface, a new consumer
  without a pin is refused loudly (the fail-closed default any future
  yank row composes with).
- «зеркала и JSON-шарды» → the machine is ABSENT (§Mirrors — the N3
  line); the honest contour is the canonical digest document the
  shards are built from: deterministically sorted, byte-identical
  re-pack — and the mirror trust posture rides the SAME byte-compare
  + MAC chain the battery pins.
- «typosquatting (дистанция имён, резервные имена)» → the
  name-distance machine is ABSENT (§The name norm — zero name
  validation surface); the honest contour is the EXACT-RESOLVE norm +
  the pin discipline: a near-miss name never resolves (it is simply
  not the pinned package), and a same-name tree substitution fails
  the digest pin loudly.
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "registry")

NORM_CHAIN = "docs/spec/registry.md v0.1 §The integrity chain — digest + signature (the №828 pin-the-digest form)"
NORM_MANIFEST = "docs/spec/registry.md v0.1 §The manifest — the package identity"
NORM_REFUSALS = "docs/spec/registry.md v0.1 §The refusal set (the mlogpkg CLI, the №475 trust domain)"
NORM_PINS = NORM_CHAIN + " (the consumer pins — №911)"
NORM_ORDER = NORM_PINS + " (the build order — every refusal BEFORE the effect, №845)"
NORM_LOCK = NORM_MANIFEST + " (the lockfile determinism — №198)"
NORM_YANK = "docs/spec/registry.md v0.1 §Revocation — the yank form (the norm; the machine ABSENT)"
NORM_SHARDS = "docs/spec/registry.md v0.1 §Mirrors and the static index — the shard protocol (the norm; the machine ABSENT)"
NORM_TYPO = "docs/spec/registry.md v0.1 §The name norm — typosquatting (the norm; the machine ABSENT)"
NORM_ATTEST = "docs/spec/registry.md v0.1 §Attestations — the SLSA dictionary (the release side is LIVE; the package side ABSENT)"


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
    for key in ("contains", "not_contains"):
        if key in expect:
            lines.append("  " + key + ": [" + ", ".join(
                "\"" + v.replace("\"", "\\\"") + "\"" for v in expect[key]
            ) + "]")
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

# ── positive/boundary (15) ──────────────────────────────────────────────

CASES.append(("cases", "001-registry-manifest-identity-fields.yaml", case_text(
    "registry-001-manifest-identity-fields", NORM_MANIFEST, "pack_manifest",
    f(name="c12-lib", version="1.2.3"),
    {"verdict": "ok", "digest_len": 64,
     "contains": ["\"name\":\"c12-lib\"", "\"version\":\"1.2.3\""]},
)))

CASES.append(("cases", "002-registry-pack-twice-byte-identity.yaml", case_text(
    "registry-002-pack-twice-byte-identity", NORM_CHAIN, "pack_twice",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok", "contains": ["byte-identical=true", "digest-stable=true"]},
)))

CASES.append(("cases", "003-registry-doc-canonical-sorted-form.yaml", case_text(
    "registry-003-doc-canonical-sorted-form", NORM_SHARDS, "doc_form",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok",
     "contains": ["single-line=true", "sorted=true", "path-then-sha256=true", "no-cr=true"]},
)))

CASES.append(("cases", "004-registry-keygen-form.yaml", case_text(
    "registry-004-keygen-form", NORM_CHAIN, "keygen_form",
    [],
    {"verdict": "ok", "digest_len": 64,
     "contains": ["key written", "fingerprint:"]},
)))

CASES.append(("cases", "005-registry-sign-trailer-form.yaml", case_text(
    "registry-005-sign-trailer-form", NORM_CHAIN, "sign_form",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok", "digest_len": 64, "contains": ["signature: "]},
)))

CASES.append(("cases", "006-registry-verify-happy.yaml", case_text(
    "registry-006-verify-happy", NORM_CHAIN, "verify_happy",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok", "contains": ["verify OK"]},
)))

CASES.append(("cases", "007-registry-verify-idempotent-repack.yaml", case_text(
    "registry-007-verify-idempotent-repack", NORM_CHAIN, "verify_repack",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok", "contains": ["verify OK", "re-verify"]},
)))

CASES.append(("cases", "008-registry-build-digest-pin-happy.yaml", case_text(
    "registry-008-build-digest-pin-happy", NORM_PINS, "build_pinned",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["Build OK", "lockfile"]},
)))

CASES.append(("cases", "009-registry-build-verify-key-pin-happy.yaml", case_text(
    "registry-009-build-verify-key-pin-happy", NORM_PINS, "build_verify_key",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["Build OK"]},
)))

CASES.append(("cases", "010-registry-lockfile-determinism.yaml", case_text(
    "registry-010-lockfile-determinism", NORM_LOCK, "build_twice_lock",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["lock-byte-identical=true"]},
)))

CASES.append(("cases", "011-registry-build-transitive-pin-chain.yaml", case_text(
    "registry-011-build-transitive-pin-chain", NORM_PINS, "build_transitive",
    f(name="c12-app", dep_name="c12-lib"),
    {"verdict": "ok", "contains": ["Build OK"]},
)))

CASES.append(("cases", "012-registry-yank-norm-pinned-consumer-unaffected.yaml", case_text(
    "registry-012-yank-norm-pinned-consumer-unaffected", NORM_YANK, "build_pinned_only",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["Build OK"]},
)))

CASES.append(("cases", "013-registry-typosquat-exact-resolve-happy.yaml", case_text(
    "registry-013-typosquat-exact-resolve-happy", NORM_TYPO, "build_exact_name",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["Build OK", "c12-lib = 1.0.0"]},
)))

CASES.append(("cases", "014-registry-digest-pin-alone-satisfies.yaml", case_text(
    "registry-014-digest-pin-alone-satisfies", NORM_PINS, "build_digest_alone",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "ok", "contains": ["Build OK"]},
)))

CASES.append(("cases", "015-registry-signature-deterministic-resign.yaml", case_text(
    "registry-015-signature-deterministic-resign", NORM_ATTEST, "resign_stable",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "ok", "contains": ["signature-stable=true"]},
)))

# ── negative (10) — every one MUST refuse; a silent pass is the
#    RUNNER'S failure ────────────────────────────────────────────────────

CASES.append(("negative", "016-registry-neg-near-miss-name-not-found.yaml", case_text(
    "registry-016-neg-near-miss-name-not-found", NORM_TYPO, "near_miss_name",
    f(name="c12-lib", version="1.0.0", near_miss_name="c12-1ib"),
    {"verdict": "error", "code": "not found in local registry"},
)))

CASES.append(("negative", "017-registry-neg-source-byte-flip.yaml", case_text(
    "registry-017-neg-source-byte-flip", NORM_REFUSALS, "tamper_source",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "error", "code": "file digest divergence",
     "contains": ["does not match the tree"]},
)))

CASES.append(("negative", "018-registry-neg-foreign-key.yaml", case_text(
    "registry-018-neg-foreign-key", NORM_REFUSALS, "foreign_key",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "error", "code": "signature mismatch"},
)))

CASES.append(("negative", "019-registry-neg-verify-no-signature.yaml", case_text(
    "registry-019-neg-verify-no-signature", NORM_REFUSALS, "verify_no_sig",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "error", "code": "no signature"},
)))

CASES.append(("negative", "020-registry-neg-missing-file.yaml", case_text(
    "registry-020-neg-missing-file", NORM_REFUSALS, "missing_file",
    f(name="c12-lib", version="0.1.0"),
    {"verdict": "error", "code": "does not match the tree",
     "contains": ["verify FAILED"]},
)))

CASES.append(("negative", "021-registry-neg-manifest-edit-after-pin.yaml", case_text(
    "registry-021-neg-manifest-edit-after-pin", NORM_CHAIN, "manifest_edit",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "error", "code": "digest pin mismatch"},
)))

CASES.append(("negative", "022-registry-neg-key-pin-demands-signature.yaml", case_text(
    "registry-022-neg-key-pin-demands-signature", NORM_PINS, "key_pin_no_sig",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "error", "code": "signature required"},
)))

CASES.append(("negative", "023-registry-neg-wrong-key-at-build.yaml", case_text(
    "registry-023-neg-wrong-key-at-build", NORM_PINS, "key_pin_wrong_key",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "error", "code": "signature mismatch"},
)))

CASES.append(("negative", "024-registry-neg-advisory-rides-after-integrity.yaml", case_text(
    "registry-024-neg-advisory-rides-after-integrity", NORM_ORDER, "advisory_order",
    f(name="c12-lib", version="1.0.0", advisory=True),
    {"verdict": "error", "code": "digest pin mismatch",
     "not_contains": ["advisory"]},
)))

CASES.append(("negative", "025-registry-neg-bare-version-no-pin.yaml", case_text(
    "registry-025-neg-bare-version-no-pin", NORM_PINS, "bare_version",
    f(name="c12-lib", version="1.0.0"),
    {"verdict": "error", "code": "digest pin missing",
     "contains": ["[dependencies]", "№911"]},
)))


def main():
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    pos = sum(1 for s, _, _ in CASES if s == "cases")
    neg = sum(1 for s, _, _ in CASES if s == "negative")
    print("generated %d cases (%d positive + %d negative) into conformance/registry/" % (
        len(CASES), pos, neg))


if __name__ == "__main__":
    main()
