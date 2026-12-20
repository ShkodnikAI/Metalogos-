#!/usr/bin/env python3
"""Generate the measured architecture facts for docs/book/src/architecture.md.

Naryad №1135 (issue #2385, A2 — the 19.12/20.12 audit): the book page carried
hand-written sizes that drifted from the live tree on every merge («Pest ~595
lines, 328 rules» vs the real 847/418; «Total effective Rust LOC ~59 000» and
«src/ ~93 000 LOC» vs the measured tree totals). The fix is the gen_metrics.py
posture (naryad #460): the numbers are MEASURED from the repository state by
this script and embedded between explicit BEGIN/END GENERATED markers; the
hand-written prose carries no sizes at all — the numbers live only in the
generated block.

The claim-surface test (tests/docs_consistency.rs,
architecture_facts_match_the_generated_block) runs the same --check gate:
if the committed block and the committed tree ever disagree, CI is red —
by construction.

Run from the repo root:
    python3 scripts/gen_architecture.py [--check]

    --check   exit 1 if regeneration would change the file (CI-style gate)
"""

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
BOOK = REPO / "docs" / "book" / "src" / "architecture.md"

BEGIN = (
    "<!-- BEGIN GENERATED: architecture facts — scripts/gen_architecture.py "
    "(naryad №1135; the live tree is the source — do not edit the numbers by hand) -->"
)
END = "<!-- END GENERATED: architecture facts (naryad №1135) -->"

# The wc -l semantics (newline count) — the same numbers the CI guard and the
# naryad fact-base measure. No locale-dependent formatting: plain digits only,
# the block is compared byte-for-byte.
PEST_RULE = re.compile(r"(?m)^[A-Za-z_][A-Za-z0-9_]*[ \t]*=[ \t]*(@|\$|_|=|\{)")


def wc_lines(path: Path) -> int:
    """wc -l semantics: the number of newline bytes in the file."""
    return path.read_bytes().count(b"\n")


def pest_facts() -> tuple[int, int]:
    pest = REPO / "src" / "grammar.pest"
    text = pest.read_text(encoding="utf-8")
    lines = wc_lines(pest)
    rules = len(PEST_RULE.findall(text))
    return lines, rules


def rust_lines(root: Path) -> int:
    total = 0
    for path in sorted(root.rglob("*.rs")):
        total += wc_lines(path)
    return total


def measured_facts() -> list[tuple[str, int]]:
    glines, grules = pest_facts()
    src = rust_lines(REPO / "src")
    server = rust_lines(REPO / "metalogos-server" / "src")
    return [
        ("`src/grammar.pest` — grammar lines", glines),
        ("`src/grammar.pest` — grammar rules", grules),
        ("main crate `src/**` — Rust lines", src),
        ("`metalogos-server/src/**` — Rust lines", server),
        ("workspace src trees — Rust lines, total", src + server),
    ]


def block() -> str:
    rows = "\n".join(f"| {name} | {value} |" for name, value in measured_facts())
    return (
        f"{BEGIN}\n\n"
        "| Measured fact | Value |\n"
        "|---|---|\n"
        f"{rows}\n\n"
        f"{END}"
    )


def main() -> int:
    check = "--check" in sys.argv[1:]
    text = BOOK.read_text(encoding="utf-8")
    if BEGIN not in text or END not in text:
        print(
            "STALE: architecture.md lacks the GENERATED markers "
            "(naryad №1135) — run: python3 scripts/gen_architecture.py"
        )
        return 1
    pattern = re.compile(re.escape(BEGIN) + r".*?" + re.escape(END), re.DOTALL)
    new_text, n = pattern.subn(lambda _: block(), text)
    if n != 1:
        print(f"STALE: expected exactly one GENERATED block, found {n}")
        return 1
    if new_text == text:
        print("OK: the generated architecture facts match the live tree")
        return 0
    if check:
        print(
            "STALE: docs/book/src/architecture.md drifted from the live tree "
            "— run: python3 scripts/gen_architecture.py (numbers are measured, "
            "never hand-written — naryad №1135)"
        )
        return 1
    BOOK.write_text(new_text, encoding="utf-8")
    print("OK: docs/book/src/architecture.md regenerated from the live tree")
    return 0


if __name__ == "__main__":
    sys.exit(main())
