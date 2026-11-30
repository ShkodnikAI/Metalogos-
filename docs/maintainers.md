# Maintainers — the supply-chain perimeter and the second-maintainer authority (№471)

Decision 6-A (gate gh#680): the project's bus factor is 1 at ~9 PRs a
day; the second maintainer is recruited with a NARROW, real veto — not
"the core as a whole", and not a for-show role. This document is the
written authority: what the perimeter is, what the veto covers, what is
expected, and how conflicts escalate.

## The perimeter (the veto zone)

The second maintainer holds the right to **block a merge** into the
supply-chain perimeter, defined in `.github/CODEOWNERS` as:

- `.github/**` — the CI surface: workflows, templates, dependabot;
- `.gitleaks.toml` — the secret-scanner config;
- `.cargo/audit.toml` — the cargo-audit overrides (created on the first
  RUSTSEC exception);
- `Cargo.lock` — the dependency lock (the supply-chain fact itself);
- `scripts/ci/**` — the threshold gates and their checked-in baselines
  (the dedup family: the №462 dup-names gate, the №484 ops-pair gate
  (gh#732), the №502 vm-mirror gate (gh#785); the №463 generative
  stop-list, the №467 type-share floor, the №468 debt gate, the №469
  risk-review script; the №472 core→media ban (gh#693), the №482
  unfreeze-gate summary (gh#730), the №497 badge sync, the №505
  naryad-number check, the №525 gate-facts sync, the №529
  registry-bounds gate, the №535 blocking-checks sync — the blocking
  table `blocking_checks.tsv` is the machine-read record of what
  blocks).

The perimeter is FROZEN at this list: it does not grow with the codebase.
Everything outside it (the core, the domains, the docs) stays the
owner's lane — the second maintainer has no veto there.

## The veto, mechanically

- A PR touching the perimeter requires the code owner's review before
  merge (`Require review from Code Owners` on `main`'s protection).
  Today the code owner of the perimeter lines is `@ShkodnikAI` (the
  single-maintainer fact); the second maintainer's handle is added to
  the same lines on the day they join — the veto becomes real without
  any perimeter change.
- The veto is exercised as a request-for-changes or a blocking review
  comment with the checklist item or the supply-chain rule cited. A
  veto is never silent: the reason is written in the PR.
- The maintainer does NOT open their own perimeter changes without a
  second pair of eyes either: the perimeter has no self-merge lane.

## Onboarding (the first week, in order)

1. Read this document, `.github/CODEOWNERS`, and the threshold gates
   listed above (each gate's baseline header explains its
   only-down / only-up rule; `blocking_checks.tsv` records what
   blocks).
2. Run the gates locally: `python3 scripts/ci/count_duplicated_names.py
   --gate scripts/ci/tw_vm_dup_names_baseline.txt`,
   `python3 scripts/ci/ops_pair_counter.py --gate
   scripts/ci/ops_pair_baseline.txt`,
   `python3 scripts/ci/mirror_counter.py --gate
   scripts/ci/src_mirror_baseline.txt`,
   `scripts/ci/type_signature_share.py --gate ...`,
   `scripts/ci/debt_counters.py --gate ...`,
   `scripts/ci/generative_stop_list_gate.py` and
   `scripts/ci/risk_review.py --report`.
3. The protection toggle (the owner does it once, together): enable
   `Require review from Code Owners` on `main` — the veto becomes
   machine-enforced from that moment.
4. Take one of the `good-first-issue` onboarding tasks (see below) as
   the first PR — the step-by-step path (fork → branch → CI → PR →
   report) and the pool's health metric (the time to the first merge)
   are written down in `CONTRIBUTING.md` ("Your First PR — the
   Good-First-Issue Lane", naryad №541).

## Expectations

- A few hours a week (2–4) — the perimeter is narrow by design: the
  gates are automatic, the human duty is the review of the perimeter
  PRs and the periodic upkeep tasks below.
- No on-call, no core review duty, no roadmap authority — those stay
  with the owner.

## The upkeep tasks (the good-first-issue pool)

Nine self-contained tasks as of naryad №541 (each carries a full guide:
the reproducible check, the expected scope, the acceptance criteria and
the honest boundary — follow its issue text; the first-PR path lives in
`CONTRIBUTING.md`):

- The №468 debt-gate upkeep: review the `#[ignore]`/`dead_code`
  inventory drift at each release, keep the baseline honest (movement
  only down) — gh#716.
- The №463 stop-list upkeep: new generative-model candidates in the
  tree → the manifest row + the LOC baseline, before the merge — gh#717.
- The №462/№467 floors: regenerate the dup-names and type-share
  baselines at releases (the counters print the follow-up note), one PR
  per movement, the history line in the baseline header each time —
  gh#718.
- The cargo-audit override ledger: the release-time review of
  `.cargo/audit.toml` exceptions against the live advisory DB — gh#777.
- The maintainers × CODEOWNERS sync review: keep the written authority
  matching reality — gh#778.
- The book examples freshness pass: every fenced mlog snippet in
  `docs/book/src/` runs against the live binary — gh#872.
- The ADR index freshness review: `gen_adr_index.py` output vs
  `docs/adr/` at each release — gh#873.
- The limitations.md anchor walk: every claim keeps a live
  `file:line` anchor — gh#874.
- The fresh-clone quickstart pass: README and CONTRIBUTING commands
  work verbatim on a clean machine — gh#875.

## The honest-boundary protocol (№588, audit d63cc1d §8)

Any "honest boundary" marker a PR adds to the diff (a commit body or a code
comment: `honest boundary`, `pre-existing divergence`, `known divergence`)
obliges, in the SAME PR:

1. **A `docs/limitations.md` row** — the divergence leaves the git history
   and becomes a fact the release gate reads (the limitations page is part
   of the gate's fact surface).
2. **If the divergence is security-relevant** — the `release-block` label on
   the linking issue + an explicit flag line in the PR description (the
   ADR-0179 §4 discipline; `fact_open_high_server` reads the label).

The mechanical companion: the `Honest boundary protocol (blocking on the
security class — №604)` CI job (`scripts/ci/honest_boundary_check.py`) scans
the PR's ADDED lines for the markers and warns loudly when
`docs/limitations.md` is not among the changed files. The №588 marker/row
form gap stays ADVISORY by fact (the naryad's warn-only precedent; the
blocking escalation is decided by the false-positive experience) — loudness
is mandatory, the block is by fact, never silent.

**The SECURITY class BLOCKS (№604, the audit 25b375e §3 Y-2):** a
`docs/limitations.md` row added by the PR that matches the machine-readable
dictionary (`scripts/ci/honest_boundary_security_dict.txt` — a respond*/
deny*/return being ignored; a semantic error or a category-A check
skipped/downgraded; backend-dependent behavior in the №476 domains: SQL,
filesystem, exec, labels, secrets) MUST carry the release-block evidence —
the row links its release-block carrier issue, or the PR itself carries the
label — and the check verifies it via the GitHub API (a missing GH_TOKEN is
a loud SKIP; an API error is a loud infra exit 2). Without the evidence the
PR is RED. The retrospective discipline: the whole limitations page passes
the same gate (`--retrospective`); the dictionary is extensible — a new
pattern is a one-line PR. The forward-only boundary:
the check reads added diff lines, never the landed history — the existing
in-tree markers already carry their ADR/limitations records and no
retrospective scan is performed (№588's boundary 4).

## When CI is down (the M-1 rule, №551)

**No merges while GitHub Actions is degraded. A merge without a green
required-check run is a process violation, not a judgement call.**

The 2026-09-30 event-delivery outage (14:30–19:37 UTC) let six PRs
merge with zero checks and shipped two defects to main unseen (the
hotfix gh#865: "the two shipped-unseen CI defects the dead event
delivery hid"). The rule above is written down so the next outage meets
a policy, not an improvisation:

- GitHub Actions degraded (an incident on
  [githubstatus.com](https://www.githubstatus.com/) or runs simply not
  appearing): merges STOP. The queue waits; no PR is "small enough to
  skip".
- A PR whose required checks have NOT RUN (no check-runs at all — the
  dead event delivery looks exactly like this) is UNVERIFIED, not
  green. "No red X" is not "green".
- If a merge is business-critical during an outage: document the
  decision in the PR, merge, and open a follow-up issue the moment
  Actions recovers. The weekly audit flags it anyway (below) — the
  honest paper trail is the difference between a recorded decision and
  a violation.

### The weekly detective control (the machine half of the rule)

`scripts/ci/merge_ci_audit.py` — scheduled weekly in the
`merge-ci-audit` workflow (Mondays 05:00 UTC, plus `workflow_dispatch`)
— re-checks every main merge of the last 7 days against a GREEN run of
the required set on its PR's head SHA. A divergence is a red workflow
run AND an automatically filed issue with the list. Honest boundaries
of the check: a `skipped` required check is NOT green; a check absent
from the head SHA's workflow set (a job born after the merge) is
flagged too — it cannot be proven retroactively, so every flag needs a
human verdict, and the issue is closed WITH that verdict (e.g., the
documented 30.09-outage merges predating the №525/№535 jobs). The
script only reports — it never merges, reverts, or edits history; the
required set is pinned by `tests/naryad_551_merge_ci_audit.rs` and
moves together with the checklist below, never alone.

Two more directions ride the same detective since №824 (issue #1592):

- **The reverse direction** — the LIVE protection (read via the
  `BRANCH_PROTECTION_TOKEN` repo secret, Administration: read-only,
  the №586 precedent) is diffed against the required set: a context
  the protection ENFORCES but the detective never verifies is the M-1
  blind class and is a named divergence. An unreadable protection
  (no token, 403, 404, 5xx) is exit 2 fail-closed — an unreadable
  state is not a pass (№525).
- **The №809-class tripwire** — every required context must have a
  producing job in a `pull_request`-triggered workflow (a stdlib
  scanner over `.github/workflows/*.yml`; `pull_request_target` does
  not count — it runs on the base ref). A context required by
  protection with no PR producer is never green on a PR head — every
  PR unmergeable forever, the exact №809 episode shape. The offline
  `--tripwire-check` mode also runs on every CI test lane via the
  driver test, so the class cannot reintroduce silently.

№972 (issue #1971, the reaction to #1961) adds four lanes to the same
detective:

- **The required−protection direction ("и наоборот" of №824)** — a
  required-set row the live protection does NOT enforce is a loud
  `unenforced` divergence: the detective keeps verifying a check the
  rule no longer demands, and the M-1 class returns through exactly
  this door. The records follow the rule (№971's form: sync AFTER the
  live read confirms the toggle), so at rest this is empty; the
  `branch-protection-audit` job remains the weekly whole-surface fact
  job — the two lanes do not conflict, one names the required-set
  mismatch, the other audits the protection as a whole.
- **The association lane covers tail-less squash merges** — a main
  commit with no trailing `(#N)` resolves through `commits/<sha>/pulls`
  the determinate way (exactly one merged PR → the merge IS verified
  against that PR's head runs, and a message-convention divergence is
  filed; zero/ambiguous → the commit stays `no-pr`). The fact that
  forced the lane: №967/№968/№969 (PRs #1966/#1968/#1970, 2026-11-17)
  are PR merges whose squash messages lost the tail — the №960 form
  misreported them `no-pr` while #1966's head carried ZERO check-runs
  (the real class hidden behind a message defect). `no-pr` now means
  only genuine non-PR commits, which is what makes the trend below
  honest.
- **The dispatcher heartbeat at merge time is machine-visible** — one
  `heartbeat:` line per merge in the report (and the issue body for the
  divergent merges), stating live / silent <gap> before, resumed +<r> /
  no-timeline. Every `no-ci-silent` merge is grouped into an
  INFRASTRUCTURE EVENTS section — the №551 "When CI is down" escalation
  form: an infrastructure event, not a process miss; the cause reads
  ONLY from the audit log (owner access), the detective states the
  shape and stops there.
- **The trend line** — new merge divergences since the PREVIOUS audit
  issue (the newest earlier `merge↔CI audit:` issue is the watermark;
  its creation instant needs no parsing of old reports), per class,
  with the standing goal: **zero new `no-pr` records from №972's merge
  onward** — a `no-pr` after this lane means a genuine direct push and
  needs a verdict naming who and why.

Honest limitation (recorded): the tripwire checks that the trigger
EXISTS, not its filter semantics (a path- or types-filtered producer
still counts) — the №809 class is "no PR producer at all"; narrower
filter abuse stays a human read.

Two further directions ride it since №960 (issue #1927, the gh#1892
breakdown — [docs/ci/gh1892-merge-ci-breakdown.md](ci/gh1892-merge-ci-breakdown.md)):

- **Per class, never one number.** A divergence line carries its class
  (`no-ci-silent`, `no-ci`, `not-green`, `convention`, `no-pr`,
  `unverified`, `blind`) and the report leads with the BY CLASS head.
  gh#1892's «51 merges without green required checks» was a sum over
  four incomparable things: ten verified merges with a message-convention
  break, 33 charged for a context that did not exist yet, eight commits
  that were not PR squashes, and 48 lines belonging to exactly TWO pull
  requests. A context is now charged only from its own birth date
  (`REQUIRED_SINCE` / `required_at`).
- **The dispatcher state at merge time.** A `NO RUN` line is tagged
  `no-ci-silent` when nothing was dispatched repo-wide for ≥90 minutes
  before the merge AND the next run is the merge's own push within 120 s
  — the shape both gh#1892 merges have (2 h 07 m and 3 h 26 m of silence,
  resumption 3 s after the merge). That is an infrastructure event to
  escalate, not a merge performed in disregard of a verdict, and the two
  must never share a count again. A long gap alone is not the signature:
  a quiet night is also a long gap, and the self-test pins that case as
  NOT silent.

**The title convention (the preventive half, №960).** A PR title must
NOT end with `(#N)`. The squash merge appends ` (#<PR number>)` itself,
and every machine downstream reads that tail as the PR number; a title
that already carries one puts an issue number in the PR number's
position, which is where gh#1892's ten `convention` lines came from. The
issue belongs in the title's `(issue #N, …)` field. The check rides the
existing `Naryad numbering (blocking)` gate — no new required context.

### The parked-features lane and the soft release rule (№809, the C3-a T3 form)

The four feature-gated pillar jobs (candle / vision / voice / video)
have the dedicated `parked-features.yml` lane (nightly schedule + PR
path filter on the pillar catalogs + manual dispatch) AS the health
signal; they STAY in the every-push CI until the owner's protection
toggle drops their four required contexts (the №809 episode: the
contexts are required by branch protection, so removing the jobs
makes every PR unmergeable — the toggle is the owner's admin act,
форма №755). **The release rule:** a red nightly parked-features run
does NOT block a tag. But it is never lost: the lane files the fix
issue automatically (`nightly-failure-record`), and the next release's
CHANGELOG/limitations carries the line "the parked-features nightly
is red on X.Y.Z — <pillar>" until the fix lands. A releaser checks
the last nightly verdict before tagging — the verdict is context,
not a gate.

### The good-first-issue pool policy (№561, the audit 02.10 §7.2 W-1)

The pool exists for the INCOMING external contributors — the №491/№471
onboarding lane (the "second maintainer" procedure prepared, the grant
wording honest). The audit's finding: the pool drains from the INSIDE —
of the №541 positions, five were closed by owner/agent commits within a
day (gh#778, gh#872–gh#875, closed 02.10 15:08 UTC), and a newcomer
arriving on 03.10 saw an EMPTY pool. The policy:

- **Internal closing is allowed, but the refill happens in the same
  wave**: closing a pool position by an owner/agent commit obligates
  the same wave to re-open enough good-first-issues to bring the pool
  back to **8–10 open positions** (the №541 size);
- **the pool-size counter is part of the wave report** (the dispatch
  summary states the open-pool count next to the wave progress);
- **the domain-quota line is part of the wave report** (№608, the audit
  25b375e Y-4): the wave summary states the `naryad_classes.py --line`
  output — the domain share and the <= 1/3 verdict — beside the
  pool-size counter; the quota must be externally checkable, never
  asserted (the counter reads the classes the naryads declare about
  themselves: the body meta «класс [X]», the `[class: X]` marker, the
  title field; the composites count via any component in the domain
  set);
- the `reserved-for-newcomer` label marks the pool's positions; per
  AGENTS.md §3, agents do NOT take labeled tasks — a recurring upkeep
  task an agent did internally is re-opened as a good-first-issue for
  the next external contributor (internal work trains nobody);
- the №491 filter holds for every new position: self-contained volume,
  test-helpers/doc passes over core changes, no context dependency
  beyond the repo; each issue carries the expected volume and the
  entry point (the #872–#875 shape);
- the health metric stays **the time to the first merge** (§ above) —
  an empty pool is an infinite time-to-first-merge, which is why the
  refill rule exists.

### The branch-protection checklist (the owner's admin toggle)

Applying the settings is an ADMIN action on the repository — this
document records the checklist; the executor cannot apply it. Settings
→ Branches → Branch protection rule for `main`:

- [ ] **Require a pull request before merging** (no direct pushes);
- [ ] **Require status checks to pass before merging** — the required
      set (the job display names as the check-runs API reports them,
      fact-checked against `.github/workflows/ci.yml` and the
      live-protection API read of 2026-11-18 (№971, issue #1976 —
      25 required contexts; the earlier reads: 22 on 2026-10-05 (the
      №586 first audit), 27 on 2026-10-26 (the №824 fact — before the
      owner's №1593 toggle dropped the four pillar contexts), 23 on
      2026-10-28 (№824, issue #1592), 24 on 2026-11-05 (№899, gh#1793 —
      the release-train-gate); the 25th — the `Red-team gate (blocking
      on the security class — №961)` context — was ALREADY ENFORCED by
      the owner's protection toggle between the №961 landing (17.11)
      and the №969 merge (the gate's success run on the №969 merge SHA
      `e3a02bee`, `2026-11-17T20:11:03Z`, is the first verifiable
      enforcement point); №971 only synced the detective records to the
      live rule):
      `test-lib (blocking)`, `test-integration (blocking)`,
      `crosscheck (blocking)`, `clippy (blocking)`, `fmt (blocking)`,
      `release-train-gate (blocking)` (№899, gh#1793, 2026-11-05 — the calendar-train numbering and the rc↔final SHA gate),
      `Red-team gate (blocking on the security class — №961)` (№971, issue #1976, 2026-11-18 — the security-class PR merges only with the red-team pass attached; the producing job №961, gh#1928),

      `cargo-audit (blocking)`, `cargo-deny (blocking)`,
      `gitleaks (blocking)`, `gate-facts-sync (blocking)`,
      `blocking-checks-sync (blocking)`,
      `registry-arity-check (blocking)`, `msrv (blocking)`,
      `release-gap (blocking)`,
      `ADR numbering (blocking)`, `branch-freshness (blocking)`,
      `doc-tests (blocking)`,
      `rust-doc-tests (blocking)` (№976, gh#1985 — the landing
      2026-11-19, REQUIRED_SINCE `2026-11-19T00:00:00Z` per the
      `merge_ci_audit.py` map; the check is DISTINCT from
      `doc-tests (blocking)` — the cargo doctest fences vs the mlog
      docs gate),
      `html-tests (blocking)`,
      `ledger-golden (blocking)`, `minimal-build (blocking)`,
      `module-size-guard (blocking)`,
      `test-llm-cache-contract (blocking)`,
      `vscode-extension (blocking)`,
      `xml-tests (blocking)`;
      the four pillar contexts (`candle-tests`, `vision-tests`,
      `voice-tests`, `video-tests`) LEFT the rule with the owner's
      toggle of 2026-10-27 (gh#1593 — the №809 parked-features form:
      the health signal is the nightly + path-filtered lane); they are
      NOT in the required set anymore and their return is a new owner
      decision.

      The checklist-sync of 2026-11-30 (the №971 form; the owner
      verdict in #2146): the `rust-doc-tests (blocking)` row above
      joined THIS document with that act — №976 (2026-11-19) moved the
      context into the machine records (`REQUIRED_CHECKS` /
      `REQUIRED_SINCE` in `merge_ci_audit.py`, the 551 tripwire pin,
      `blocking_checks.tsv` + its pin) but missed this checklist, so
      the live rule never gained the context (the #2146 `unenforced`
      audit class). The documented set is 26 rows now; until the
      owner's toggle applies the 26th context to the live rule, the
      daily `branch-protection-audit` runs RED — by design (№586: a
      documented required-check absent from the live rule is red).
- [ ] **Require branches to be up to date before merging** (no merge
      over a stale base);
- [ ] **Do not allow bypassing the above settings** — including
      administrators: an outage bypass defeats the whole rule;
- [ ] (the №471 lane, with the second maintainer) **Require review
      from Code Owners** — the veto becomes active with the same
      toggle.

The checklist above is machine-audited (naryad №586, audit d63cc1d
X-4): the `branch-protection-audit (daily)` job reads the live
protection via the read-only `BRANCH_PROTECTION_TOKEN` repo secret
(Administration: read-only, 90-day rotation) and compares it to THIS
checklist — the state is fixated, not assumed. A documented required
check missing from the live rule, or one of the toggles above being
off, is a RED run; live checks not yet in the list are RECORDED
(doc-stale warning, never failed — over-protection is not a hole) and
re-enter the list by the fact-check procedure above. The state-on-date
report line lands in the run's summary and artifact; the job is
read-only and never modifies the protection. Applying the divergent
toggles remains the OWNER's admin action — the first audit run
(2026-10-05) is fixated in the №586 record (gh#1000).

**The cadence is DAILY since naryad №960** (issue #1927, 13.11), and the
reason is a limit the weekly form hit. The gh#1892 breakdown needed the
protection state at two specific merges (2026-11-02 13:51Z and
2026-11-04 16:48Z); the nearest snapshots were 2026-10-26 and 2026-11-02
16:27Z, so both merges sat INSIDE a snapshot window. The audit could
report only that the protection was in force 2 h 36 m after the first of
them (GREEN, `contexts=23 strict=True enforce_admins=True`) — which
refutes "the protection was never applied" but cannot refute a toggle
around the merge itself. A weekly snapshot cannot witness a short
window; a daily one narrows any divergence to a day. **What no cadence
can witness is the toggle event itself** — only the audit log records
that (`protected_branch.policy_override`, `protected_branch.update`,
`repo.actions_enabled`), and reading it needs owner-level access, so a
merge that the merge button should have refused stays an OWNER read, not
an agent inference (see [docs/ci/gh1892-merge-ci-breakdown.md](ci/gh1892-merge-ci-breakdown.md)).

## Escalation

A disagreement between the maintainer and a PR author that the two
cannot close escalates to the OWNER — the owner's call is final and is
recorded in the PR. A disagreement about the PERIMETER ITSELF (growing
or shrinking the veto zone) is an owner decision by definition; the
maintainer may propose, not decide.
