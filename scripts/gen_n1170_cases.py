#!/usr/bin/env python3
"""Naryad №1170 (issue #2482, wave W-H, P2): the case generator of the
N2 conformance set of the audit-evidence package format —
conformance/audit-evidence/.

The set rides docs/spec/non-permeability.md v0.2 §The audit-evidence
package (ADR-0247: the five parts in the fixed canonical order, the
SHA-256 digest pin, the determinism contract, the fail-closed
refusals) over the №1169 producer kernel (src/audit_evidence.rs:
build_package / verify_package / evidence_bundle, the CLI
`mlog audit evidence build|verify`). 20 cases (10 positive/boundary +
10 negative) — the counter is ONLY-UP.

The battery posture (the issue's «постура батарей» verbatim): the
cases are DATA, the runner knows only the ops vocabulary; a negative
ACCEPTED by the format is a SILENT PASS — the RUNNER'S failure
(fail-closed); the floor is only-up; the existing sets are not
mutated.

Honest contour mapping (the issue's case words → the spec v0.2 /
ADR-0247 §2):
- «сборка на фикстуре пакета» → LIVE: build_package over the case
  fixture (the SSOT bytes + the index paths ride the YAML probes; the
  fs probe accepts exactly the listed paths — the kernel stays pure).
- «верификация digest-пина consumer-проверкой» → LIVE: the №1164 F2
  consumer recheck (verify_package) over the built package — the pin
  is recomputed over the QUOTED parts and compared.
- «byte-identity двойной сборки» → LIVE: the determinism contract
  (ADR-0247 §2.2) — the unsigned AND the keyed double build are
  byte-identical, the pin is marking-free.
- «подменённый факт в пакете (digest diverges)» → LIVE: the consumer
  recheck refuses the flipped byte (the DIGEST PIN diverges form).
- «вырезанная секция» → LIVE: the whole-section cut and the emptied
  section are the loud refusals naming the section (the kernel
  behavior of №1169).
- «битый снапшот-якорь» → LIVE both sides: the non-hex anchor refuses
  AT THE BUILD (before the assembly) and AT THE RE-VERIFY (the
  40/64-hex form).
- «дубль-секция» → LIVE by the №1170 hardening: the battery drove the
  ADDITIVE duplicate-section refusal into verify_package (a
  duplicated part marker is an altered package — SINK_CLEARANCE,
  fail-closed; ADR-0247 §2.3; №385 stays frozen — no new class word).
- «unknown-флаг продюсера» → LIVE: the REAL mlog CLI refuses the
  unknown flag at parse time (exit 2, the clap usage error) — the
  producer surface itself, not a library shim.
- the honest boundary (README, recorded not silenced): the battery
  checks the FORMAT and the producer, NOT the content correctness of
  the facts — that burden rides the generators + the CI gates
  gate_033–046 (the №735 discipline).
"""

import os

BASE = os.path.join(os.path.dirname(__file__), "..", "conformance", "audit-evidence")

# ── the spec norms the cases cite (YAML-ONLY anchors) ──────────────────

NORM_FMT = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the five parts in the fixed canonical order (ADR-0247 §2.1)"
NORM_DET = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the determinism contract: identical inputs → byte-identical package, no wall-clock (ADR-0247 §2.2)"
NORM_REF = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the fail-closed refusals (ADR-0247 §2.3; №385 frozen — the SINK_CLEARANCE class)"
NORM_PIN = NORM_REF + " (the pin is checked, not assumed — the №1164 F2 consumer recheck)"
NORM_PROD = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the producer surfaces: the CLI mlog audit evidence build|verify (ADR-0247 §2.4, №1169)"
NORM_VERB = "docs/spec/non-permeability.md v0.2 §The machine facts — quoted VERBATIM from their own SSOT, never recomputed (ADR-0247 §2.1(2))"
NORM_BND = "docs/spec/non-permeability.md v0.2 §Honest limits — the package is evidence material, not a verdict (ADR-0247 §5)"
NORM_STRICT = "docs/spec/non-permeability.md v0.2 §The audit-evidence package — the fail-closed refusals (the №1170 red-team round: the CANONICAL FORM is enforced byte-strictly — any extra, missing, reordered or smuggled bytes refuse)"

# ── the shared fixture (the case DATA — every case carries it verbatim) ─

SHA = "0123456789abcdef0123456789abcdef01234567"
VERSION = "0.43.1"
GRAMMAR = "1"
METRICS_LINES = [
    "# Machine facts — the noise header",
    "| SOMETHING_ELSE (noise) | 1 |",
    "| TAINT_GENERATOR_SPACE (the 8F-2/C9 machine fact, №906) | 442147839441466715799120 |",
    "| TAINT_PROGRAMS_PER_RUN (the №956 honest counter) | 154 |",
    "| TERMINAL_STOP (the W-T aggregate machine fact, №924) | 13/13 |",
    "| TERMINAL_STOP by CLASS (the №959 honesty split) | structural 13/13 · behavioural 1/13 · user-surface 9/13 |",
    "# tail noise",
]
PROPERTY_LINE = "**The set version:** v1 — **137 cases** (92 positive/boundary in `cases/`, 45 negative in `negative/`)."
INDEX_PATHS = [
    "docs/spec/non-permeability.md",
    "docs/spec/forensic-ledger.md",
    "docs/spec/reproducible-build.md",
    "conformance/property/README.md",
    "docs/audits/taint-saturation-2026-11.md",
    "docs/audits/external-rfp.md",
    "docs/audits/break-attempt-form.md",
]
SEED_HEX = "2a" * 32

# the tamper material (the needles the negatives flip/cut — the DATA
# rides the case, the runner stays generic: replacen + section-scope)
FLIP_NEEDLE = "442147839441466715799120"
FLIP_TO = "442147839441466715799121"
ROW_CUT = METRICS_LINES[2]
INDEX_CUT = "docs/audits/external-rfp.md"


def emit_case(subdir, filename, text):
    d = os.path.join(BASE, subdir)
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, filename), "w", encoding="utf-8", newline="\n") as f:
        f.write(text.rstrip("\n") + "\n")


def yaml_str(v):
    return (
        '"'
        + v.replace("\\", "\\\\")
        .replace('"', '\\"')
        .replace("\r", "\\r")
        .replace("\n", "\\n")
        + '"'
    )


def yaml_list(items):
    return "[" + ", ".join(yaml_str(x) for x in items) + "]"


def fixture_fields():
    """The fixture block every battery case carries (the case is DATA)."""
    return [
        "  - commit_sha: " + yaml_str(SHA),
        "    version: " + yaml_str(VERSION),
        "    grammar_rev: " + yaml_str(GRAMMAR),
        "    metrics_lines: " + yaml_list(METRICS_LINES),
        "    property_line: " + yaml_str(PROPERTY_LINE),
        "    index_paths: " + yaml_list(INDEX_PATHS),
    ]


def case_text(case_id, spec_norm, op, probe_blocks, expect_lines):
    lines = ["id: " + case_id, "spec_norm: \"" + spec_norm + "\"", "op: " + op, "probes:"]
    lines += probe_blocks
    lines.append("expect:")
    lines += ["  " + e for e in expect_lines]
    return "\n".join(lines) + "\n"


CASES = []

# ── positive/boundary (10) ──────────────────────────────────────────────

CASES.append(("cases", "audit-001-build-fixture-ok.yaml", case_text(
    "audit-001-build-fixture-ok", NORM_FMT, "build_fixture",
    fixture_fields() + ["    signed: false"],
    ["verdict: ok", "facts_len: 5", "index_len: 7", "repro_len: 4", "digest_len: 64",
     "contains: [" + yaml_list(["METALOGOS AUDIT EVIDENCE PACKAGE",
                                "audit-evidence/v1", "signature: unsigned", "package_digest: "])[1:-1] + "]"],
)))

CASES.append(("cases", "audit-002-build-facts-verbatim.yaml", case_text(
    "audit-002-build-facts-verbatim", NORM_VERB, "build_fixture",
    fixture_fields() + ["    signed: false"],
    ["verdict: ok",
     "contains: [" + yaml_list([METRICS_LINES[2], PROPERTY_LINE, INDEX_PATHS[5],
                                "python3 scripts/gen_metrics.py --check"])[1:-1] + "]"],
)))

CASES.append(("cases", "audit-003-build-signed-marking.yaml", case_text(
    "audit-003-build-signed-marking", NORM_FMT, "build_fixture",
    fixture_fields() + ["    signed: true"],
    ["verdict: ok", "facts_len: 5", "digest_len: 64",
     "contains: [" + yaml_list(["signature: ed25519"])[1:-1] + "]",
     "not_contains: [" + yaml_list(["signature: unsigned"])[1:-1] + "]"],
)))

CASES.append(("cases", "audit-004-consumer-recheck-pin.yaml", case_text(
    "audit-004-consumer-recheck-pin", NORM_PIN, "consumer_recheck",
    fixture_fields() + ["    signed: false"],
    ["verdict: ok", "digest_matches_build: true", "counts_match_build: true"],
)))

CASES.append(("cases", "audit-005-consumer-recheck-keyed.yaml", case_text(
    "audit-005-consumer-recheck-keyed", NORM_PIN, "consumer_recheck",
    fixture_fields() + ["    signed: true"],
    ["verdict: ok", "digest_matches_build: true", "counts_match_build: true"],
)))

CASES.append(("cases", "audit-006-double-build-byte-identity.yaml", case_text(
    "audit-006-double-build-byte-identity", NORM_DET, "double_build_identity",
    fixture_fields() + ["    signed: false"],
    ["verdict: ok", "byte_identical: true", "digest_matches: true"],
)))

CASES.append(("cases", "audit-007-double-build-keyed-pin-free.yaml", case_text(
    "audit-007-double-build-keyed-pin-free", NORM_DET, "double_build_identity",
    fixture_fields() + ["    signed: true", "    pin_free_of_marking: true"],
    ["verdict: ok", "byte_identical: true", "digest_matches: true"],
)))

CASES.append(("cases", "audit-008-bundle-subject-pin.yaml", case_text(
    "audit-008-bundle-subject-pin", NORM_PROD, "bundle_subject_pin",
    fixture_fields() + ["    signed: false", "    seed_hex: " + yaml_str(SEED_HEX)],
    ["verdict: ok", "bundle_digest_len: 64",
     "contains: [" + yaml_list(["metalogos-audit-evidence-bundle",
                                "audit-evidence/v1"])[1:-1] + "]"],
)))

CASES.append(("cases", "audit-009-bundle-double-identity.yaml", case_text(
    "audit-009-bundle-double-identity", NORM_DET, "bundle_double_identity",
    fixture_fields() + ["    signed: false", "    seed_hex: " + yaml_str(SEED_HEX)],
    ["verdict: ok", "byte_identical: true"],
)))

CASES.append(("cases", "audit-010-honest-boundary-static.yaml", case_text(
    "audit-010-honest-boundary-static", NORM_BND, "static_fact",
    ["  - file: " + yaml_str("conformance/audit-evidence/README.md"),
     "    contains: " + yaml_str("recorded, not silenced"),
     "  - file: " + yaml_str("conformance/audit-evidence/README.md"),
     "    contains: " + yaml_str("№735-discipline"),
     "  - file: " + yaml_str("docs/spec/non-permeability.md"),
     "    contains: " + yaml_str("the N2 battery of the package format (only-up)"),
     "  - file: " + yaml_str("docs/spec/non-permeability.md"),
     "    contains: " + yaml_str("evidence material, not a verdict")],
    ["verdict: ok"],
)))

# ── negative (10) — Err = the honest refusal; Ok = the SILENT PASS ─────

CASES.append(("negative", "audit-neg-001-tampered-fact-pin-diverges.yaml", case_text(
    "audit-neg-001-tampered-fact-pin-diverges", NORM_PIN, "verify_tamper",
    fixture_fields() + ["    signed: false",
                        "    scenario: fact_flip",
                        "    needle: " + yaml_str(FLIP_NEEDLE),
                        "    replacement: " + yaml_str(FLIP_TO)],
    ["verdict: error", "err_contains: [" + yaml_list(["DIGEST PIN diverges"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-002-cut-fact-row-pin-diverges.yaml", case_text(
    "audit-neg-002-cut-fact-row-pin-diverges", NORM_PIN + " (the red-team F2 form: the cut row is caught)", "verify_tamper",
    fixture_fields() + ["    signed: false",
                        "    scenario: fact_row_cut",
                        "    needle: " + yaml_str(ROW_CUT)],
    ["verdict: error", "err_contains: [" + yaml_list(["DIGEST PIN diverges"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-003-cut-index-entry-pin-diverges.yaml", case_text(
    "audit-neg-003-cut-index-entry-pin-diverges", NORM_PIN + " (the section-scoped cut)", "verify_tamper",
    fixture_fields() + ["    signed: false",
                        "    scenario: index_entry_cut",
                        "    needle: " + yaml_str(INDEX_CUT)],
    ["verdict: error", "err_contains: [" + yaml_list(["DIGEST PIN diverges"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-004-cut-repro-section-missing.yaml", case_text(
    "audit-neg-004-cut-repro-section-missing", NORM_REF + " (the whole-section cut)", "verify_section_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: section_cut"],
    ["verdict: error", "err_contains: [" + yaml_list(["repro-commands section is missing"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-005-emptied-index-section.yaml", case_text(
    "audit-neg-005-emptied-index-section", NORM_REF + " (the emptied section — the delimiters stay, the content is gone)", "verify_section_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: emptied_section"],
    ["verdict: error", "err_contains: [" + yaml_list(["EMPTY"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-006-broken-anchor-verify.yaml", case_text(
    "audit-neg-006-broken-anchor-verify", NORM_REF + " (the anchor form at the re-verify)", "verify_anchor_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: anchor_form_at_verify",
                        "    broken_form: " + yaml_str("zz")],
    ["verdict: error", "err_contains: [" + yaml_list(["40/64-hex"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-007-unresolvable-anchor-build.yaml", case_text(
    "audit-neg-007-unresolvable-anchor-build", NORM_REF + " (the anchor refuses BEFORE the assembly)", "verify_anchor_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: anchor_unresolvable_at_build",
                        "    bad_anchor: " + yaml_str("not-a-sha")],
    ["verdict: error", "err_contains: [" + yaml_list(["does not resolve"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-008-duplicate-facts-section.yaml", case_text(
    "audit-neg-008-duplicate-facts-section", NORM_REF + " (the №1170 hardening: a duplicated part marker is an altered package)", "verify_duplicate_section",
    fixture_fields() + ["    signed: false",
                        "    which: facts"],
    ["verdict: error", "err_contains: [" + yaml_list(["DUPLICATE", "SINK_CLEARANCE"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-009-missing-fact-refused.yaml", case_text(
    "audit-neg-009-missing-fact-refused", NORM_REF + " (a fact missing from its SSOT refuses with its name)", "build_missing_fact",
    fixture_fields() + ["    signed: false",
                        "    drop_prefix: " + yaml_str("| TAINT_GENERATOR_SPACE (")],
    ["verdict: error",
     "err_contains: [" + yaml_list(["TAINT_GENERATOR_SPACE", "MISSING", "SINK_CLEARANCE"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-010-producer-unknown-flag.yaml", case_text(
    "audit-neg-010-producer-unknown-flag", NORM_PROD + " (the REAL CLI refuses the unknown flag at parse time)", "producer_unknown_flag",
    ["  - args: [" + yaml_list(["audit", "evidence", "build", "--bogus-flag"])[1:-1] + "]"],
    ["verdict: error", "exit_code: 2",
     "err_contains: [" + yaml_list(["unexpected argument"])[1:-1] + "]"],
)))

# ── the №1170 red-team round (docs/audits/red-team-2026-12-31-n1170/) —
# the adversary's bypasses answered by the executor's additive refusals ─

POISON_ROW = "| TAINT_GENERATOR_SPACE (poison ---END MACHINE FACTS---) | 442147839441466715799120 |"
CRLF_ROW = METRICS_LINES[2] + "\r"


def rt_fixture(metrics_override=None):
    fields = fixture_fields()
    if metrics_override is not None:
        out = []
        for line in fields:
            if line.startswith("    metrics_lines:"):
                out.append("    metrics_lines: " + yaml_list(metrics_override))
            else:
                out.append(line)
        return out
    return fields


CASES.append(("negative", "audit-neg-011-crlf-ssot-build-refused.yaml", case_text(
    "audit-neg-011-crlf-ssot-build-refused", NORM_VERB + " (the №1170 RT round F2: the verbatim quote is an LF discipline)", "build_fault",
    rt_fixture(metrics_override=[l if i != 2 else CRLF_ROW for i, l in enumerate(METRICS_LINES)]) + ["    signed: false",
                        "    scenario: crlf_ssot"],
    ["verdict: error",
     "err_contains: [" + yaml_list(["CR bytes", "LF discipline", "SINK_CLEARANCE"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-012-marker-row-build-refused.yaml", case_text(
    "audit-neg-012-marker-row-build-refused", NORM_REF + " (the №1170 RT round F7: the producer delivers nothing its own recheck refuses)", "build_fault",
    rt_fixture(metrics_override=[l if i != 2 else POISON_ROW for i, l in enumerate(METRICS_LINES)]) + ["    signed: false",
                        "    scenario: marker_in_fact"],
    ["verdict: error",
     "err_contains: [" + yaml_list(["fails its OWN recheck", "DUPLICATE"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-013-reorder-sections-refused.yaml", case_text(
    "audit-neg-013-reorder-sections-refused", NORM_STRICT + " (the RT p36 form: the fixed canonical order is enforced by the consumer)", "verify_structural_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: reorder"],
    ["verdict: error", "err_contains: [" + yaml_list(["canonical form"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-014-junk-in-gap-refused.yaml", case_text(
    "audit-neg-014-junk-in-gap-refused", NORM_STRICT + " (the RT p40 form: no smuggled bytes outside the pinned parts)", "verify_structural_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: junk_gap"],
    ["verdict: error", "err_contains: [" + yaml_list(["canonical form"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-015-dup-anchor-field-refused.yaml", case_text(
    "audit-neg-015-dup-anchor-field-refused", NORM_STRICT + " (the RT p32 form: a duplicated header field cannot ride the gap)", "verify_structural_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: dup_commit_sha"],
    ["verdict: error", "err_contains: [" + yaml_list(["canonical form"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-016-unknown-marking-refused.yaml", case_text(
    "audit-neg-016-unknown-marking-refused", NORM_STRICT + " (the RT p37 form: a package cannot claim a signature it does not carry)", "verify_structural_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: sig_word"],
    ["verdict: error", "err_contains: [" + yaml_list(["not a known marking"])[1:-1] + "]"],
)))

CASES.append(("negative", "audit-neg-017-trailing-bytes-refused.yaml", case_text(
    "audit-neg-017-trailing-bytes-refused", NORM_STRICT + " (the RT p44 form: even the trailing bytes are the canonical form)", "verify_structural_fault",
    fixture_fields() + ["    signed: false",
                        "    scenario: trailing_ws"],
    ["verdict: error", "err_contains: [" + yaml_list(["canonical form"])[1:-1] + "]"],
)))


def main():
    total_pos = sum(1 for s, _, _ in CASES if s == "cases")
    total_neg = sum(1 for s, _, _ in CASES if s == "negative")
    for subdir, filename, text in CASES:
        emit_case(subdir, filename, text)
    print(f"emitted {total_pos} positive + {total_neg} negative cases under {os.path.abspath(BASE)}")


if __name__ == "__main__":
    main()
