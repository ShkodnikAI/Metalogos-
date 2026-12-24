#!/usr/bin/env python3
"""№1145 (issue #2409, волна W-C — C1e): the SARIF 2.1.0 → attest bundle v1
converter — AUTONOMOUS (Python stdlib only, no Rust, no mlog installed).

The target consumer: a third-party repository WITHOUT the Rust toolchain.
The converter reads a SARIF 2.1.0 document (the `mlog audit --format
sarif` output — №1142 — or any SARIF carrying the same shape) and emits
the attest bundle v1 (№1143's format, docs/spec/compliance-evidence.md
§The bundle) — the UNSIGNED form with the honest marking (the naryad's
own boundary: the converter does NOT sign; the signed bundle only via
`mlog attest bundle` with a key — №1143).

The row digests are the KERNEL's digest form, replicated byte-for-byte
in Python and pinned by the cross-implementation battery
(tests/naryad_1145_sarif2attest.rs — the Rust `verify_bundle` consumes
this converter's output):

    canonical_row = "v1" + US + actor + US + subject + US +
                    subject_digest + US + claim + US + kind + US +
                    reference + US + evidence_digest + US + verifier +
                    US + issued + US + expires      (US = \\x1f)
    row_digest     = SHA-256(canonical_row) — lowercase hex
    subject_digest = SHA-256(parts joined by US) — lowercase hex

The mapping discipline (№1141 + the spec §UNMAPPED_RULE): a SARIF result
whose rule carries `properties.norms` (the №1142 export) rides as a
MAPPED row; a result without the norms rides as the row with
`claim=UNMAPPED_RULE` — the spec's own verdict word (§:111): NOT-COVERED,
never a silent «compliant». The bundle still compiles (the spec's own
wording) — the verdict is loud in the claim, the declaration carries the
UNMAPPED list.

Fail-closed: a SARIF that does not parse, does not carry the 2.1.0
version, carries a result whose artifact file does not exist under the
source root — the LOUD refusal, never a silently-empty bundle (the
bundle never vouches for bytes it cannot see — ADR-0206 §2.5).
"""

import argparse
import hashlib
import json
import os
import sys
import time

BUNDLE_VERSION = "v1"
BUNDLE_KIND = "metalogos-attest-bundle"
DECLARATION_FORMAT = "metalogos-declaration-v1"
PACKAGE_VERSION = "v1"
US = "\x1f"  # the unit separator — the kernel's canonical join


def sha256_hex(data: bytes) -> str:
    return hashlib.sha256(data).hexdigest()


def subject_digest(parts) -> str:
    return sha256_hex(US.join(parts).encode("utf-8"))


def canonical_row_digest(actor, subject, subject_digest_hex, claim, kind, reference,
                         evidence_digest, verifier, issued_at, expires_at) -> str:
    canonical = US.join([
        "v1", actor, subject, subject_digest_hex, claim, kind, reference,
        evidence_digest, verifier, str(issued_at), str(expires_at),
    ])
    return sha256_hex(canonical.encode("utf-8"))


def die(message: str) -> None:
    print(f"error: sarif2attest: {message}", file=sys.stderr)
    sys.exit(1)


def load_sarif(path: str):
    try:
        with open(path, "r", encoding="utf-8") as handle:
            return json.load(handle)
    except OSError as exc:
        die(f"cannot read {path}: {exc}")
    except ValueError as exc:
        die(f"{path} is not valid JSON: {exc}")


def validate_sarif(sarif) -> None:
    if sarif.get("version") != "2.1.0":
        die(f"the SARIF version is {sarif.get('version')!r}, expected '2.1.0'")
    runs = sarif.get("runs")
    if not isinstance(runs, list) or len(runs) != 1:
        die(f"expected exactly one run, got {len(runs) if isinstance(runs, list) else 'no runs[]'}")
    driver = runs[0].get("tool", {}).get("driver", {})
    rules = driver.get("rules")
    if not isinstance(rules, list) or not rules:
        die("runs[0].tool.driver.rules[] is missing or empty — the rule vocabulary rides it (№1142)")
    results = runs[0].get("results")
    if not isinstance(results, list):
        die("runs[0].results[] is missing — the findings ride it")


def build_declaration(package_digest: str, rows_total: int, rows_live: int,
                      mapping: dict, unmapped: list) -> str:
    # The mapping table: the rule → the norms (the №1142 properties ride
    # into the honest claim page); the UNMAPPED verdicts are LOUD.
    rows = "\n".join(
        f"| {rule} | {'; '.join(norms)} |" for rule, norms in sorted(mapping.items())
    )
    unmapped_rows = "\n".join(
        f"- `{rule}` — NOT-COVERED (the spec §UNMAPPED_RULE)" for rule in unmapped
    )
    unmapped_block = (
        "\n## The UNMAPPED verdicts (the spec §UNMAPPED_RULE — loud, never silent)\n\n"
        + unmapped_rows
        + "\n"
        if unmapped
        else ""
    )
    return f"""# METALOGOS compliance declaration (the converter form)

**Package:** the METALOGOS compliance package v1 (the №1145 converter form over a SARIF 2.1.0 audit report)
**Package digest (SHA-256):** `{package_digest}`
**Rows:** {rows_total} total, {rows_live} live at conversion time
**Signature:** NONE — this bundle is UNSIGNED by construction (the converter does not sign; the signed bundle only via `mlog attest bundle` with a key — №1143). The honest unsigned marking rides the timestamp block.

## The claim → norm mapping (the №1141 registry form, from the SARIF rule properties)

| claim (the audit check class) | the norms |
|---|---|
{rows}

{unmapped_block}## The boundary

The mapping rows are ENGINEERING claims to external norms' themes — not a
legal opinion, not a certification (ADR-0242 §3; ADR-0206 §5: not a legal
opinion and not a certification; not tamper-PROOF — tamper-EVIDENT). The
rows carry the kernel digest form (the canonical_row serialization), the
windows are the converter's declared freshness (the consumer compares
them against their own verification date — the package carries no wall
clock beyond the declared windows).
"""


def main() -> None:
    parser = argparse.ArgumentParser(
        description="the SARIF 2.1.0 → attest bundle v1 converter (autonomous, unsigned)"
    )
    parser.add_argument("sarif", help="the SARIF 2.1.0 document")
    parser.add_argument("--out", required=True, help="the bundle JSON output path")
    parser.add_argument("--declaration-out", help="the declaration.md output path")
    parser.add_argument(
        "--source-root", default=".",
        help="the checkout root the SARIF artifact URIs resolve against",
    )
    parser.add_argument(
        "--issued-at", type=int, default=None,
        help="the window start (Unix epoch seconds; default: SOURCE_DATE_EPOCH or now)",
    )
    parser.add_argument(
        "--ttl-days", type=int, default=30,
        help="the window length in days (default 30)",
    )
    args = parser.parse_args()

    sarif = load_sarif(args.sarif)
    validate_sarif(sarif)

    rules = sarif["runs"][0]["tool"]["driver"]["rules"]
    mapping = {}
    for rule in rules:
        norms = (rule.get("properties") or {}).get("norms")
        if norms:
            mapping[rule["id"]] = list(norms)

    issued_at = args.issued_at
    if issued_at is None:
        issued_at = int(os.environ.get("SOURCE_DATE_EPOCH", str(int(time.time()))))
    expires_at = issued_at + args.ttl_days * 86400

    rows = []
    unmapped = []
    for result in sarif["runs"][0]["results"]:
        rule_id = result.get("ruleId")
        if not rule_id:
            die("a result without a ruleId — the SARIF is malformed")
        artifact_uri = (
            result.get("locations", [{}])[0]
            .get("physicalLocation", {})
            .get("artifactLocation", {})
            .get("uri")
        )
        if not artifact_uri:
            die(f"the result {rule_id} carries no artifactLocation.uri — the subject is unknown")
        source_path = os.path.join(args.source_root, artifact_uri)
        if not os.path.isfile(source_path):
            die(
                f"the result {rule_id} names {artifact_uri} which does not exist under "
                f"{args.source_root} — the bundle never vouches for bytes it cannot see "
                f"(ADR-0206 §2.5)"
            )
        with open(source_path, "rb") as handle:
            evidence_digest = sha256_hex(handle.read())

        if rule_id in mapping:
            claim = rule_id
        else:
            # The spec §UNMAPPED_RULE: the consumer's verdict is
            # NOT-COVERED — never a silent «compliant»; the bundle still
            # compiles, the verdict is loud in the claim.
            claim = "UNMAPPED_RULE"
            unmapped.append(rule_id)

        subject_digest_hex = subject_digest([artifact_uri])
        row_digest = canonical_row_digest(
            "office-converter", artifact_uri, subject_digest_hex, claim,
            "artifact", artifact_uri, evidence_digest,
            f"mlog-audit-{artifact_uri}", issued_at, expires_at,
        )
        line = (
            f"row {row_digest} live claim={claim} subject={artifact_uri} "
            f"subject_digest={subject_digest_hex} "
            f"evidence=artifact:{artifact_uri}@{evidence_digest} "
            f"verifier=mlog-audit-{artifact_uri} "
            f"window={issued_at}-{expires_at} actor=office-converter"
        )
        for field in line.split(" ")[3:]:
            if "=" not in field:
                die(f"the v1 line contract broke on {rule_id}: the field {field!r} carries no '='")
            if " " in field or "\n" in field or "\t" in field:
                die(f"the v1 line contract refuses: the field {field!r} carries whitespace")
        rows.append((row_digest, line))

    # The deterministic order: by the pinned row digest (the compile form).
    rows.sort(key=lambda pair: pair[0])
    block = "\n".join(line for _, line in rows)
    block_bytes = (block + "\n") if block else ""
    package_digest = sha256_hex(block_bytes.encode("utf-8"))

    package_text = (
        f"# METALOGOS compliance package {PACKAGE_VERSION}\n"
        "# the №1145 converter form over a SARIF 2.1.0 audit report (unsigned — the №1143 signing is a separate act)\n"
        f"# package_digest: {package_digest}\n"
        f"# rows_total: {len(rows)}\n"
        f"# rows_live: {len(rows)}\n"
        "# freshness: the consumer compares each row's window against their own verification date\n"
        + block_bytes
    )

    declaration_text = build_declaration(
        package_digest, len(rows), len(rows), mapping, sorted(set(unmapped))
    )
    declaration_digest = sha256_hex(declaration_text.encode("utf-8"))

    payload = {
        "bundle_version": BUNDLE_VERSION,
        "kind": BUNDLE_KIND,
        "package": {
            "format": PACKAGE_VERSION,
            "package_digest": package_digest,
            "rows_total": len(rows),
            "rows_live": len(rows),
            "text": package_text,
        },
        "declaration": {
            "format": DECLARATION_FORMAT,
            "digest": declaration_digest,
        },
    }
    canonical = json.dumps(payload, sort_keys=True, separators=(",", ":"),
                           ensure_ascii=False)
    bundle_digest = sha256_hex(canonical.encode("utf-8"))
    document = dict(payload)
    document["timestamp"] = {
        "mode": "unsigned",
        "note": "the converter does not sign and does not timestamp (№1145) — the signed bundle only via mlog attest bundle (№1143)",
    }
    document["bundle_digest"] = bundle_digest
    document["note"] = (
        "UNSIGNED CONVERTER OUTPUT (№1145): the signature block is ABSENT by design — "
        "this document carries no trust; sign it via mlog attest bundle with a key (№1143) "
        "if a trust claim is needed"
    )

    with open(args.out, "w", encoding="utf-8") as handle:
        json.dump(document, handle, indent=2, ensure_ascii=False)
        handle.write("\n")
    declaration_out = args.declaration_out or os.path.abspath(
        os.path.join(os.path.dirname(os.path.abspath(args.out)), "declaration.md")
    )
    with open(declaration_out, "w", encoding="utf-8") as handle:
        handle.write(declaration_text)
    print(
        f"bundle built (UNSIGNED): {bundle_digest} "
        f"(package_digest {package_digest}, rows_total {len(rows)}, "
        f"unmapped {len(set(unmapped))})"
    )
    print(f"declaration: {declaration_out}")


if __name__ == "__main__":
    main()
