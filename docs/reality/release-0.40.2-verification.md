# The v0.40.2 release — the recorded act (№1029, issue #2131)

### 6.84. The v0.40.2 release — the patch-slice fact, the gate verdict, the publication (№1029, issue #2131)

## The fact

The patch slice 0.40.2 (`release/0.40.2`, head `952eb93b`, PR #2119 —
never merged into main, the patch-cut form gh#1985/№976) is a cut from
the `v0.40.1` tag tree (`245fe996`) plus the №1018 cherry-pick (the
`check --root` per-module №802 suppression, issue #2115), the lockstep
(the version stamp 0.40.2, the llms range №1-№1018, the CHANGELOG
section) and the `url` 2.5.9 bump (RUSTSEC-2026-0592 — the advisory
published after the `v0.40.1` tag). Its blocking CI set is green
(54/55 — the single red is the `coverage (non-blocking)` lane, the
№991 mechanism, the same red the `v0.40.1` CI carried).

## The gate verdict (the dispatch run, recorded)

The release-commit-gate verdict arrived via the `workflow_dispatch`
from main with `ref=release/0.40.2`: run 46215065646 verified exactly
the release commit `952eb93b` — `required 26, waived 2, present 24,
missing 0, not-green 0` → **OK**; both waivers printed by name
(`Red-team gate (№961)`, `rust-doc-tests` — not defined in the release
tree AND required after the `v0.40.0` line moment). The first gate run
(46106932865, 28.11) refused on fmt/audit/deny — all three causes were
closed on the release branch before the cut.

## The act, as it was performed (the owner's order 29.11)

The owner ordered the release acts executed by the machine («Тег
v0.40.2 на 952eb93b + публикуй новый релиз», 29.11):

1. The tag `v0.40.2` on `952eb93b` — lightweight, the `v0.40.1` form
   (the tag push runs no gate: the workflow files do not exist on the
   patch branch — a patch tag does not self-verify).
2. The release published (id 462019611, 2026-11-29T02:33:07Z, not a
   draft, not a prerelease; the body = the CHANGELOG [0.40.2] section
   verbatim + the recorded gate verdict — the `v0.40.1` body form).
3. `release.yml` (run 46216328743, the `release: published` event)
   green in 4.5 minutes: the binary 37 470 328 B, the CycloneDX SBOM
   (300 components; `url 2.5.9` — RUSTSEC-2026-0592 closed in the
   published binary; `lettre 0.11.24`; `form_urlencoded 1.2.3`),
   `SHA256SUMS`, `BUILD-INFO.txt` (rustc 1.100.1, built
   `--release --locked`).

## The result place (filled at the record time)

| What | Where |
|---|---|
| The dispatch-run link (the gate against the release commit) | https://github.com/ShkodnikAI/Metalogos-/actions/runs/46215065646 |
| The verdict text (the summary line + the waivers) | `SHA=952eb93bd3d54bf963e9fd8800a94e5f18812d6e — verifying exactly this commit; required 26, waived 2, present 24, missing 0, not-green 0` — OK |
| The release URL | https://github.com/ShkodnikAI/Metalogos-/releases/tag/v0.40.2 |
| The binary SHA256 | `f828a286589b9db525b470478e9a1d42a0f4411b588a09277161d6147c45a688` |
