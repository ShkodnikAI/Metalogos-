#!/usr/bin/env python3
"""Release train v0.42.0 lockstep (docs/release-checklist.md step 6, the
№1066 form: version + Cargo.lock ×5 + CHANGELOG date-stamp; badge_sync and
gen_metrics run AFTER this script render the derived lines).

- Cargo.toml [workspace.package] version 0.41.1 -> 0.42.0 (the FINAL number
  at the rc cut, the №1066 rule)
- the FIVE workspace-inherited Cargo.lock members (the №1049 five-package
  form): metalogos, metalogos-reflex, metalogos-server, mlog-lsp, mlogpkg
- the [0.42.0] CHANGELOG section: the [Unreleased] rows absorbed verbatim
  (the 0.40.0-rc.1 transfer form), the gh#1793 blocks with the verbatim
  Russian titles and the English values (the №383 lint threshold)
- an empty ## [Unreleased] stays on top (the 0.41.0 file form)

Docs edits first, gen_metrics second (the AGENTS.md §7 sequence).
"""
import re
import sys

MEMBERS = [
    "metalogos",
    "metalogos-reflex",
    "metalogos-server",
    "mlog-lsp",
    "mlogpkg",
]

PROSE = """The release cut of the 0.42.0 window (the calendar train, ADR-0189 §5 — the
amended cycle; the owner's cut directive of 2026-12-11): the candidate tag
`v0.42.0-rc.1` sits on THIS commit (the SHA the Monday final must repeat —
the release_train_gate.py rule 2, the rc↔final SHA equality). The rows below
are the rows merged to main since v0.41.0, kept verbatim (the 0.40.0-rc.1
transfer form); the section rides the lockstep PR (0.41.1 → 0.42.0, the five
workspace-inherited lock members, the badge + the generated Version line)."""

PODFAZY = """Вошедшие подфазы: ZG-2 (№1058–№1060 — the std/jobs pg lease reclaim, the std/telemetry metric read seam, the std/http binary multipart ingress + ADR-0237); the red-team DB pass (№1055+№1057, №1056 — the destructive-SQL query gate, the position-uniform CONTENT gate); MX-001–MX-005 (№1061–№1065 — the Markdown memory provider, the LLM 403/failover events, the wave runtime + ADR-0235, the mlog serve session auth, graph_compile + ADR-0236); the MX skill line (№1067 — the skill registry, the MCP skill_find/skill_install allowlist fix, the approved-only injection gate); DR-1 (№1069–№1072 — std/eval graders, sim_search/sim_page, dt_cost, sim_env); AN-1 (№1073–№1074 — skill_index_verify, the skill-unit contract); ACC-1 (№1075 — ADR-0221 §2.3a → Accepted on the owner verbatim + the train-docs reconciliation); the CI/process line (№1068, the branch-protection parser fix gh#2258, the В111 dependabot-wave form gh#2259); the security/lock line (the lettre RUSTSEC-2026-0665..0669 bump; the dependabot patch wave 11.12 — axum/hyper/postgres/postgres-types/pdf-inspector)."""

STAND = """Проверено на стенде офиса: not verified — the Sunday stand (2026-12-13; the verdict is the owner's act at the draft pinning; RED → rc.2)."""


def main():
    # 1. Cargo.toml — the single workspace version line
    t = open("Cargo.toml", encoding="utf-8").read()
    assert t.count('version = "0.41.1"') == 1, "Cargo.toml 0.41.1 count != 1"
    open("Cargo.toml", "w", encoding="utf-8").write(
        t.replace('version = "0.41.1"', 'version = "0.42.0"')
    )
    print("Cargo.toml: 0.41.1 -> 0.42.0")

    # 2. Cargo.lock — the five workspace members
    lock = open("Cargo.lock", encoding="utf-8").read()
    for name in MEMBERS:
        old = f'name = "{name}"\nversion = "0.41.1"'
        assert lock.count(old) == 1, f"Cargo.lock member {name}: count != 1"
        lock = lock.replace(old, f'name = "{name}"\nversion = "0.42.0"')
    open("Cargo.lock", "w", encoding="utf-8").write(lock)
    print(f"Cargo.lock: {len(MEMBERS)} members -> 0.42.0")

    # 3. CHANGELOG — absorb [Unreleased] into the dated [0.42.0] section
    text = open("CHANGELOG.md", encoding="utf-8").read()
    m = re.search(r"^## \[Unreleased\]\n(.*?)(?=^## \[)", text, re.S | re.M)
    assert m, "[Unreleased] section not found"
    body = m.group(1).lstrip("\n")
    assert body.startswith("### Security"), "unexpected [Unreleased] head"
    assert "### Added" in body, "### Added missing"
    rows = len(re.findall(r"^- ", m.group(1), re.M))
    section = (
        f"## [0.42.0] - 2026-12-14\n\n{PROSE}\n\n{PODFAZY}\n\n{STAND}\n\n{body}"
    )
    text = text[: m.start()] + "## [Unreleased]\n\n" + section + text[m.end():]
    open("CHANGELOG.md", "w", encoding="utf-8").write(text)
    assert text.count("## [0.42.0]") == 1
    assert text.count("## [Unreleased]") == 1
    print(f"CHANGELOG: [0.42.0] section written, {rows} rows absorbed")


if __name__ == "__main__":
    sys.exit(main())
