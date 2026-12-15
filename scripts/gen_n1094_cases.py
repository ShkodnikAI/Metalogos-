#!/usr/bin/env python3
"""Naryad №1094 (issue #2283, волна N-1): the N2 conformance set C7 generator.

Generates conformance/build/{cases,negative}/*.yaml — machine-readable
cases on the FORMAT of docs/spec/reproducible-build.md v0.1 (the
registry package path + the release digest chain; ADR-0218). The
expectations live ONLY in the cases; the runner
tests/conformance_build.rs knows nothing outside them.

v1 — 34 cases (20 positive/boundary + 14 negative; the two red-team
kill-cases F3/F4 are the additions). The counter is only-up: a case is
added, never removed or merged away.

Run from the repo root:  python3 scripts/gen_n1094_cases.py
"""

import json
import os

OUT = "conformance/build"

SP = "docs/spec/reproducible-build.md v0.1"
ROSTER = "scripts/ci/gate_043_goals.txt"

positives = []
negatives = []


def case(cases, cid, spec_norm, op, probes, verdict="ok"):
    body = {"id": cid, "spec_norm": spec_norm, "op": op, "probes": probes,
            "expect": {"verdict": verdict}}
    cases.append(body)


def yscalar(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    return json.dumps(v, ensure_ascii=False)


def dump(path, body):
    lines = [f"id: {body['id']}"]
    lines.append(f"spec_norm: {yscalar(body['spec_norm'])}")
    lines.append(f"op: {body['op']}")
    if body["probes"]:
        lines.append("probes:")
        for p in body["probes"]:
            first = True
            for k, v in p.items():
                prefix = "  - " if first else "    "
                first = False
                lines.append(f"{prefix}{k}: {yscalar(v)}")
    lines.append("expect:")
    lines.append(f"  verdict: {body['expect']['verdict']}")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")


# ── positives: the roster carriers (№862/№894 form, one row = one case) ─
CARRIER_SPEC = (
    f"{SP} §The definition — the verified share of an explicit roster (a carrier is a"
    " live re-derive → compare byte-for-byte → refuse chain, wired in the CI sources)"
)
CARRIERS = [
    ("pack-twice-byte-identity", "mlogpkg/tests/naryad_910_signed_packages.rs", "fn test_n910_pack_twice_byte_identical"),
    ("sign-verify-happy", "mlogpkg/tests/naryad_910_signed_packages.rs", "fn test_n910_sign_verify_happy"),
    ("digest-verify-source-tamper", "mlogpkg/tests/naryad_910_signed_packages.rs", "fn test_n910_verify_detects_source_tamper"),
    ("digest-verify-foreign-key", "mlogpkg/tests/naryad_910_signed_packages.rs", "fn test_n910_verify_detects_foreign_key"),
    ("lockfile-determinism", "mlogpkg/tests/naryad_198_lockfile_determinism.rs", "fn naryad_198_lockfile_determinism_two_builds"),
    ("pinned-happy-build", "mlogpkg/tests/naryad_911_integrity_gate.rs", "fn n911_pinned_happy_builds"),
    ("tamper-before-semantic-check", "mlogpkg/tests/naryad_911_integrity_gate.rs", "fn n911_tampered_registry_refuses_before_semantic_check"),
    ("advisory-after-integrity", "mlogpkg/tests/naryad_911_integrity_gate.rs", "fn n911_advisory_consult_rides_after_integrity"),
    ("release-sha256sums-attach", ".github/workflows/release.yml", "SHA256SUMS"),
    ("release-sbom-for-that-binary", ".github/workflows/release.yml", "CycloneDX"),
    ("release-sigstore-keyless", ".github/workflows/release.yml", "Sigstore"),
]
for i, (name, file, needle) in enumerate(CARRIERS, start=1):
    case(
        positives,
        f"build-{i:03d}-carrier-{name}",
        CARRIER_SPEC,
        "carrier",
        [{"name": name, "file": file, "needle": needle}],
    )

# ── positive: the floor record (№912, the №841 only-up form) ─────────
case(
    positives, "build-012-roster-floor",
    f"{SP} §The definition (REPRO_BITFORBIT := verified/all × 10000 bp; the floor is the"
    " wave-82 dispatch constant, only-up — never falls)",
    "floor",
    [{"goal_bp": 10000, "carriers": 11, "roster": ROSTER}],
)

# ── positives: the registry package path — the LIVE mlogpkg contract ──
PKG_SPEC = f"{SP} §The registry package path — the signed digest document (ADR-0218 §2.2)"
case(
    positives, "build-013-pack-twice-live",
    f"{SP} §The refusal set (the pack-twice byte identity diverges → the pack REFUSES;"
    " ADR-0218 §2.1) — driven LIVE through the reference CLI",
    "mlogpkg_op",
    [{"verb": "pack_twice"}],
)
case(
    positives, "build-014-sign-verify-happy-live",
    f"{SP} §The registry package path (sign is HMAC-SHA256 over the 32 digest bytes;"
    " verify re-derives, compares byte-for-byte, recomputes the MAC in constant time)"
    " — driven LIVE through the reference CLI",
    "mlogpkg_op",
    [{"verb": "sign_verify_happy"}],
)
case(
    positives, "build-015-canonical-document",
    f"{SP} §Vocabulary (the canonical digest document — the sorted-key JSON, LF, no"
    " timestamps: the package's reproducible form)",
    "mlogpkg_op",
    [{"verb": "canonical_form"}],
)

# ── positives: the release digest chain — the live workflow wiring ───
CHAIN_SPEC = f"{SP} §The release digest chain — the live contour (the tagged commit built with --release --locked; the toolchain recorded)"
case(
    positives, "build-016-release-build-info",
    CHAIN_SPEC,
    "wiring_literal",
    [
        {"file": ".github/workflows/release.yml", "contains": "source commit: $(git rev-parse HEAD)"},
        {"file": ".github/workflows/release.yml", "contains": "tag: ${TAG:-none}"},
        {"file": ".github/workflows/release.yml", "contains": "prerelease: $PRERELEASE"},
        {"file": ".github/workflows/release.yml", "contains": "rustc -Vv"},
        {"file": ".github/workflows/release.yml", "contains": "cargo -V"},
        {"file": ".github/workflows/release.yml", "contains": "runner image: ${ImageOS:-unknown} ${ImageVersion:-unknown}"},
        {"file": ".github/workflows/release.yml", "contains": "built with: cargo build --release --locked -p metalogos-server --bin mlog"},
        {"file": ".github/workflows/release.yml", "contains": "tee dist/BUILD-INFO.txt"},
    ],
)
case(
    positives, "build-017-release-sha256sums",
    CHAIN_SPEC,
    "wiring_literal",
    [
        {"file": ".github/workflows/release.yml",
         "contains": "sha256sum mlog-linux-x86_64 mlog-linux-x86_64.cdx.json BUILD-INFO.txt > SHA256SUMS"},
    ],
)
case(
    positives, "build-018-release-sbom-binding",
    f"{SP} §The release digest chain (the CycloneDX 1.5 SBOM for exactly that binary)",
    "wiring_literal",
    [
        {"file": ".github/workflows/release.yml", "contains": "cargo install cargo-cyclonedx --version 0.5.9 --locked"},
        {"file": ".github/workflows/release.yml", "contains": "bomFormat == \"CycloneDX\""},
        {"file": ".github/workflows/release.yml", "contains": "cp \"$sbom\" dist/mlog-linux-x86_64.cdx.json"},
    ],
)

# ── positives: the verification instruction — the сверка-скрипт form ─
SCRIPT = "conformance/build/verify_release.sh"
case(
    positives, "build-019-verify-script-ten-commands",
    f"{SP} §The verification instruction — ≤10 commands, from the live contour (the"
    " сверка-скрипт is its executable form)",
    "verify_script",
    [
        {"file": SCRIPT, "command_count": 10},
        {"file": SCRIPT, "contains": "set -euo pipefail"},
        {"file": SCRIPT, "contains": "gh release download"},
        {"file": SCRIPT, "contains": "sha256sum -c SHA256SUMS"},
        {"file": SCRIPT, "contains": "grep -E 'prerelease|source commit' BUILD-INFO.txt"},
        {"file": SCRIPT, "contains": "gh attestation verify mlog-linux-x86_64"},
        {"file": SCRIPT, "contains": ".bomFormat==\"CycloneDX\" and .specVersion==\"1.5\""},
        {"file": SCRIPT, "contains": "git checkout $(grep 'source commit' ../BUILD-INFO.txt | cut -d' ' -f3)"},
        {"file": SCRIPT, "contains": "rustup install $(grep 'host:' ../BUILD-INFO.txt | head -1 | cut -d: -f2 | xargs)"},
        {"file": SCRIPT, "contains": "cargo build --release --locked -p metalogos-server --bin mlog"},
        {"file": SCRIPT, "contains": "sha256sum target/release/mlog"},
    ],
)
case(
    positives, "build-020-lock-zero-growth",
    f"{SP} §The registry package path (the №910 note: hmac/sha2/hex were ALREADY in the"
    " workspace graph — the supply-chain surface does not move)",
    "lock_zero_growth",
    [
        {"file": "Cargo.lock", "package": "hmac"},
        {"file": "Cargo.lock", "package": "sha2"},
        {"file": "Cargo.lock", "package": "hex"},
    ],
)

# ── negatives: the tamper refusals — LIVE, every one names itself ────
REFUSAL_SPEC = f"{SP} §The refusal set (format → verdict; every refusal exits ≠ 0 — loud, never ignored)"
case(
    negatives, "build-neg-001-source-tamper-refused",
    REFUSAL_SPEC, "mlogpkg_refusal",
    [{"scenario": "source_tamper", "expect_stderr_contains": "does not match the tree"}],
    verdict="error",
)
case(
    negatives, "build-neg-002-foreign-key-refused",
    REFUSAL_SPEC, "mlogpkg_refusal",
    [{"scenario": "foreign_key", "expect_stderr_contains": "signature mismatch"}],
    verdict="error",
)
case(
    negatives, "build-neg-003-missing-signature-refused",
    REFUSAL_SPEC, "mlogpkg_refusal",
    [{"scenario": "missing_sig", "expect_stderr_contains": "no signature"}],
    verdict="error",
)
case(
    negatives, "build-neg-004-stale-document-refused",
    REFUSAL_SPEC, "mlogpkg_refusal",
    [{"scenario": "stale_doc", "expect_stderr_contains": "does not match the tree"}],
    verdict="error",
)

# ── negatives: the digest mismatch is LOUD at the download step ──────
case(
    negatives, "build-neg-005-sha256sum-mismatch-loud",
    f"{SP} §The refusal set (a release asset digest mismatch at download — sha256sum -c"
    " FAILS, the verifier's exit ≠ 0)",
    "sha256sum_mismatch",
    [],
    verdict="error",
)

# ── negatives: the canonical-form claims (driven LIVE) ───────────────
CANON_SPEC = f"{SP} §Vocabulary (the canonical digest document — sorted-key JSON, LF, no timestamps)"
case(
    negatives, "build-neg-006-timestamp-claim-refused",
    CANON_SPEC, "doc_claim",
    [{"claim": "timestamp_field_present"}],
    verdict="error",
)
case(
    negatives, "build-neg-007-unsorted-keys-claim-refused",
    CANON_SPEC, "doc_claim",
    [{"claim": "keys_unsorted"}],
    verdict="error",
)

# ── negatives: the trust-domain claims ───────────────────────────────
TRUST_SPEC = f"{SP} §The registry package path (the refusals are mlogpkg CLI errors — the №475 trust domain; the frozen №385 vocabulary does not grow)"
case(
    negatives, "build-neg-008-language-code-claim-refused",
    TRUST_SPEC, "source_scan_claim",
    [{"file": "mlogpkg/src/main.rs",
      "tokens": ["VOICE_EGRESS_UNCONSENTED", "IRREVERSIBLE_NO_GRANT", "UNTRUSTED_EXEC_DECISION",
                 "SECRET_TO_EXEC", "SECRET_EGRESS_VCS", "SECRET_EGRESS_NETWORK", "PII_EGRESS_NETWORK",
                 "PII_EGRESS_OUTPUT", "UNTRUSTED_EGRESS_NETWORK", "UNTRUSTED_FILE_PATH",
                 "SINK_CLEARANCE", "HTML_INJECTION", "TAINT_PERSISTENCE", "SECRET_LEAK"]}],
    verdict="error",
)

# ── negatives: the honest-scope boundary claims ──────────────────────
case(
    negatives, "build-neg-009-nix-lane-claim-refused",
    f"{SP} §Honest limits (the bit-for-bit toolchain lane — Nix — is behind the R38(8)"
    " trigger: the first gov/bank pilot; nothing opens it)",
    "boundary_present",
    [{"file": ROSTER, "must_contain": "the bit-for-bit toolchain build (ADR-0218 §5"}],
    verdict="error",
)
case(
    negatives, "build-neg-010-slsa-conformance-claim-refused",
    f"{SP} §Honest limits (no conformance claims to any external standard — the SLSA"
    " correspondence is a dictionary, the level named as the TARGET)",
    "absence_claim",
    [{"file": SP.split(" v0.1")[0], "forbidden": ["SLSA conformant", "SLSA certified", "compliant with SLSA", "SLSA level 3 conformant"]}],
    verdict="error",
)
case(
    negatives, "build-neg-011-pki-claim-refused",
    f"{SP} §Honest limits (PKI / Web-of-Trust is out of phase — the explicit key pin in"
    " mlog.toml [registry] is the phase's honest trust anchor)",
    "absence_claim",
    [{"file": SP.split(" v0.1")[0], "forbidden": ["PKI is the trust anchor", "Web-of-Trust anchor", "Web of Trust is the trust anchor"]}],
    verdict="error",
)

# ── negatives: the forged-roster-row claim ───────────────────────
case(
    negatives, "build-neg-012-forged-row-claim-refused",
    f"{SP} §The definition (the count is CHECKED, not declared — a forged row with no"
    " live needle behind it is UNCOVERED and never raises the share)",
    "forged_row_claim",
    [{"roster": ROSTER}],
    verdict="error",
)

# ── negatives: the red-team pass kill-cases (F3/F4, red-team-2026-12-15)
case(
    negatives, "build-neg-014-floor-shrink-refused",
    f"{SP} §The definition (the floor 10000 bp is ONLY-UP — a shrunk goal never passes;"
    " the red-team pass F3, the m11 kill-case)",
    "floor",
    [{"goal_bp": 9500, "carriers": 11, "roster": ROSTER}],
    verdict="error",
)
case(
    negatives, "build-neg-015-carrier-count-mismatch-refused",
    f"{SP} §The definition (the numerator and the denominator move together — a carrier"
    " count that does not match the wired roster is refused; the red-team pass F4,"
    " the m12 kill-case)",
    "floor",
    [{"goal_bp": 10000, "carriers": 12, "roster": ROSTER}],
    verdict="error",
)

# ── write everything ─────────────────────────────────────────────────
for body in positives:
    dump(os.path.join(OUT, "cases", body["id"] + ".yaml"), body)
for body in negatives:
    dump(os.path.join(OUT, "negative", body["id"] + ".yaml"), body)

print(f"positives: {len(positives)}  negatives: {len(negatives)}  total: {len(positives) + len(negatives)}")
