#!/usr/bin/env bash
# №1073 final: try creating the PR (the owner may have added pull_requests:write
# to the existing fine-grained PAT).
set -euo pipefail
cd /home/z/my-project
tok="$(git config --get remote.origin.url | sed 's|https://x-access-token:||; s|@github.com.*||')"
body_file="$(mktemp)"
cat >"$body_file" <<'EOF'
## Naryad №1073 (issue #2241, волна AN-1, внеочередной, P2, [std][skills][verify])

**The live skill-index verifier — `skill_index_verify(corpus_dir)`.**

The program's `skill_index` declarations are proven against the REAL skill
corpus, not taken on metadata (the R57 registry-entry principle: a
declaration is proven by a live check).

### The contract

- `skill_index_verify(corpus_dir)` walks EVERY tier name (the `always`
  skills + the `when_matches` rules) of EVERY declared `skill_index`:
  - each name must resolve to `<corpus_dir>/<name>.md` inside the №131
    read sandbox — a dead name refuses LOUDLY `[SKILLV_MISSING]` carrying
    the name;
  - a name that cannot form a safe corpus path (`..`, a separator, a
    leading dot) refuses `[SKILLV_NAME]` BEFORE any read;
  - the per-index token estimate (the documented chars/4 heuristic —
    LIM-SKV-1) must fit the declared `budget` — `[SKILLV_BUDGET]`;
  - a `when_matches` rule with EMPTY triggers refuses `[SKILLV_TRIGGER]`;
  - a missing corpus dir refuses `[SKILLV_NO_CORPUS]`;
  - a name declared in more than one tier is a WARNING, not a refusal.
- The report: `Struct{ok, checked, missing, over_budget, warnings}` (a
  sorted deterministic walk — byte-identical on both lanes).
- All five codes ride the №1065 typed-refusal form and are whitelisted in
  `ORIGIN_STAMPED_CODES` → `try` classifies them on BOTH backends
  (ADR-0169).

### The lanes

ONE shared dispatch (`src/builtins/skill_verify.rs`): the TW (invoke +
expression paths, the AST `SkillIndexDecl` → the flat `VerifyIndex`) and
the VM (the `CallBuiltin` arm, `CompiledSkillIndex` → the same flat
view) — the parity is by construction (the №1072 sim_env run_core
shape). The registry row is the fail-closed anchor: an intercept that
misses is an undefined function, never a silent no-op.

### Tests

- `tests/naryad_1073_skill_index_verify.rs` — 8 batteries, EVERY one on
  BOTH lanes (the run_tw/run_vm parity harness): the valid pair, the
  dead name, the budget breach, the empty triggers, the duplicate as a
  warning, the missing corpus dir, the path-unsafe name BEFORE the read,
  the `try` classification. All 8 were green locally before the sandbox
  recycle removed the local toolchain; CI is the final verdict.
- `examples/skill_index_verify_demo.{mlog,expected}` + the corpus
  fixtures `tests/fixtures/n1073_corpus/` join the golden battery.
- `scripts/ci/registry_vs_corpus.py`: OK — 797 corpus pair(s),
  338 registry-bound accepted (+1).

### The generated companions

- REFERENCE §6 (584 → 585, `stable` 527 → 528, `stub` 17 → 18) — the row
  via the generator's `MANUAL_DESCRIPTIONS` (the VM-native convention).
- `scripts/ci/registry_arity.txt` (+`skill_index_verify|1|1`, sorted).
- llms.txt: 585 builtins, 277 examples.
- CHANGELOG №1073 (the `security: no` verdict on the row) + the stray
  second `[Unreleased]` block dedup (the #2240 merge artifact, a
  separate commit).
- `docs/limitations.md`: LIM-SKV-1..3 (chars/4; the FLAT layout; the
  budget verdict ignores `truncation`).
- `docs/metrics.md` / `docs/PLAN-SUMMARY.md` regenerated (gen_metrics).

### Item 10 — risk-review checklist (docs/risk-review-checklist.md)

**N/A — no sanitizer/source/sink site touched.** The diff touches none
of the A2 lane files (`src/audit.rs`, `src/html_label.rs`,
`src/semantic.rs`, `src/builtins_classification.rs`,
`src/secret_label.rs`, `src/sql_label.rs`), no name sets, no
`render`/`template_render`/`set_header`-class contracts. The new surface
is READ-ONLY over the existing №131 sandbox: `skill_index_verify` reads
corpus files into program values (the same lane `read_file` uses), adds
no egress, no network, no label change. The path-unsafe-name gate is a
new anti-traversal guard and fires BEFORE the read.

### Honest scope

The corpus layout is flat by design (a manifest form is an owner
decision, LIM-SKV-2); the token estimate is the documented heuristic
shared with `read_file_tokens` (LIM-SKV-1); the verifier does not model
`truncation` (LIM-SKV-3).
EOF
jq -n --rawfile body "$body_file" --arg title "Naryad №1073 (issue #2241, волна AN-1, внеочередной, P2, [std][skills][verify]): the live skill-index verifier — skill_index_verify(corpus_dir), the [SKILLV_*] typed refusals on both lanes" \
  '{title: $title, head: "n1073-skill-index-verify", base: "main", body: $body}' > /tmp/n1073_pr.json
code="$(curl -s -o /tmp/n1073_pr_resp.json -w '%{http_code}' -H "Authorization: Bearer $tok" -H 'Accept: application/vnd.github+json' -X POST 'https://api.github.com/repos/ShkodnikAI/Metalogos-/pulls' --data @/tmp/n1073_pr.json)"
echo "HTTP $code"
jq -r '.number, .html_url, .message' /tmp/n1073_pr_resp.json 2>/dev/null || head -c 200 /tmp/n1073_pr_resp.json
rm -f "$body_file" /tmp/n1073_pr.json
