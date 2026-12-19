#!/usr/bin/env python3
"""№868 package re-attest in Python (the sandbox has no cargo): rebuild
docs/compliance/attestation-map-v1.txt from the live sources, byte-identical
to what `METALOGOS_GEN_COMPLIANCE=1 cargo test --test naryad_868_package`
would write.

Model (verified against the checked-in package before mutating):
  subject_digest = sha256(kind + "\\x1f" + reference)
  canonical_row  = "v1\\x1f" + actor + "\\x1f" + subject + "\\x1f" + subject_digest
                   + "\\x1f" + claim + "\\x1f" + kind + "\\x1f" + reference
                   + "\\x1f" + evidence_digest + "\\x1f" + verifier
                   + "\\x1f" + issued_at + "\\x1f" + expires_at   (0, u64::MAX)
  row_digest     = sha256(canonical_row)
  package_digest = sha256(row-block bytes, each line + "\\n")
The script re-derives EVERY row from the live files, asserts that all
unchanged rows reproduce their checked-in digests exactly (the model
proof), then rewrites the changed rows, re-sorts and re-digests.
"""
import hashlib
import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
PKG = REPO / "docs" / "compliance" / "attestation-map-v1.txt"
US = "\x1f"


def sha_bytes(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def sha_text(s: str) -> str:
    return hashlib.sha256(s.encode("utf-8")).hexdigest()


def main() -> int:
    text = PKG.read_text(encoding="utf-8")
    rows = []
    for line in text.splitlines():
        if not line.startswith("row "):
            continue
        m = re.match(
            r"row (?P<dig>[0-9a-f]{64}) (?P<status>live|revoked) "
            r"claim=(?P<claim>\S+) subject=(?P<subject>\S+) "
            r"subject_digest=(?P<sdig>[0-9a-f]{64}) "
            r"evidence=(?P<kind>[a-z]+):(?P<ref>[^@]+)@(?P<edig>[0-9a-f]{64}) "
            r"verifier=(?P<ver>\S+) window=(?P<w>\d+-\d+) actor=(?P<actor>\S+)\s*$",
            line,
        )
        assert m, f"unparsable row: {line[:100]}"
        rows.append(m.groupdict())

    assert len(rows) == 46, f"expected 46 rows, got {len(rows)}"
    out_rows = []
    model_ok = 0
    changed = 0
    for r in rows:
        ref = r["ref"]
        live = sha_bytes(REPO / ref)
        kind = r["kind"]
        window = r["w"].split("-")
        issued_at, expires_at = window[0], window[1]
        # model self-check: subject_digest from (kind, reference)
        sd = sha_text(kind + US + ref)
        assert sd == r["sdig"], f"subject_digest model mismatch on {r['claim']}"
        # model self-check: row_digest from the canonical form
        canon = US.join(
            [
                "v1",
                r["actor"],
                r["subject"],
                sd,
                r["claim"],
                kind,
                ref,
                r["edig"],
                r["ver"],
                issued_at,
                expires_at,
            ]
        )
        dig = sha_text(canon)
        if dig == r["dig"] and live == r["edig"]:
            model_ok += 1
        elif dig != r["dig"] and live == r["edig"]:
            # digest drift with unchanged source: the window or field
            # order differs from the checked-in row — refuse loudly
            print(f"::error::canonical model mismatch on {r['claim']}")
            return 2
        else:
            # source changed (or digest drift) — re-attest
            canon2 = US.join(
                [
                    "v1",
                    r["actor"],
                    r["subject"],
                    sd,
                    r["claim"],
                    kind,
                    ref,
                    live,
                    r["ver"],
                    issued_at,
                    expires_at,
                ]
            )
            dig = sha_text(canon2)
            changed += 1
            print(f"re-attested {r['claim']}: {ref} {r['edig'][:8]}.. -> {live[:8]}..")
        body = (
            f"claim={r['claim']} subject={r['subject']} subject_digest={sd} "
            f"evidence={kind}:{ref}@{live} verifier={r['ver']} "
            f"window={r['w']} actor={r['actor']}"
        )
        out_rows.append((dig, body))

    print(f"model verified on {model_ok} unchanged rows; re-attested {changed}")
    if changed == 0:
        print("package already matches the live sources — nothing to do")
        return 0

    out_rows.sort(key=lambda t: t[0])
    block = "\n".join(f"row {d} live {b}" for d, b in out_rows) + "\n"
    pkg_digest = sha_text(block)
    header = (
        "# METALOGOS compliance package v1\n"
        "# the compliance evidence compiler of ADR-0206 §2.4 (№868): the deterministic, digest-pinned attestation map export\n"
        f"# package_digest: {pkg_digest}\n"
        f"# rows_total: {len(out_rows)}\n"
        f"# rows_live: {len(out_rows)}\n"
        "# freshness: the consumer compares each row's window against their own verification date (ADR-0206 §3 — the package carries no wall clock)\n"
    )
    PKG.write_text(header + block, encoding="utf-8")
    print(f"wrote {PKG} ({len(header + block)} bytes), package_digest {pkg_digest[:12]}..")
    return 0


if __name__ == "__main__":
    sys.exit(main())
