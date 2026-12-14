#!/usr/bin/env python3
"""Naryad №1108 accommodation: the test programs that register cron jobs
against identifier-form prompts declare the target patterns — the
ADR-0239 check-time guard sees a resolvable dispatch target. The pinned
contract assertions are untouched (the declaration only lets the
program compile). Idempotent: a program that already declares the name
is left alone."""
import re

FILES = [
    "tests/naryad_861_approval_gate.rs",
    "tests/naryad_865_migration_path.rs",
    "tests/naryad_868_package.rs",
    "tests/naryad_957_verified_mandate.rs",
    "tests/phase23_v084_v087_tests.rs",
]

CRON_CALL = re.compile(r'cron_add\(\s*"([^"]+)"\s*,\s*"([A-Za-z_][A-Za-z0-9_]*)"\s*[,)]')
RAW_STRING = re.compile(r'r#"(.*?)"#', re.DOTALL)

total = 0
for path in FILES:
    src = open(path, encoding="utf-8").read()
    inserted = 0
    out = []
    pos = 0
    for m in RAW_STRING.finditer(src):
        body = m.group(1)
        names = []
        for cm in CRON_CALL.finditer(body):
            name = cm.group(2)
            if not re.search(rf"pattern\s+{name}\s*\(", body):
                names.append(name)
        if names:
            decls = "".join(
                f"pattern {n}(_x: String) -> String {{\n  return \"\"\n}}\n"
                for n in sorted(set(names))
            )
            # insert before the first pattern/flow declaration in the program
            first_decl = re.search(r"\n(pattern|flow)\s", body)
            if first_decl:
                new_body = (
                    body[: first_decl.start()]
                    + "\n"
                    + decls
                    + body[first_decl.start() :]
                )
            else:
                new_body = body + "\n" + decls
            out.append(src[pos : m.start(1)])
            out.append(new_body)
            pos = m.end(1)
            inserted += len(set(names))
    out.append(src[pos:])
    new_src = "".join(out)
    if inserted:
        open(path, "w", encoding="utf-8").write(new_src)
    total += inserted
    print(f"{path}: +{inserted} declarations")
print(f"total: +{total}")
