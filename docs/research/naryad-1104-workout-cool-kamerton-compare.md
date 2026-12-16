# workout-cool (Snouzy/workout-cool) — the study and the kamerton-standard comparison

**Naryad №1104** (gh#2303, out-of-wave, P3, class [research][process]). **Report date: 2026-12-15.**
The external-research queue item: an open-source fitness-coaching platform (8.8k-class stars, MIT)
studied and compared with the kamerton protocol — the external-audit standard this repository fixed
in `docs/audits/kamerton-report-v0.29.0.md` (№618/gh#1076) — on PROCESS dimensions only: the release
provenance, the external audit, the defect reaction, the verifiability of claims, the documentation
honesty. The comparison is NOT a product comparison: the domains are incomparable (a Next.js SaaS
application vs a language runtime for agents).

**Honest scope.** This naryad installs nothing, runs nothing of the studied product, touches no
dependency tree, and changes no code, grammar, builtin, golden, or counter. The assessment rides on
public GitHub API reads only (the repo metadata, the v1.3.3 release API, the workflow listing, the
`ci.yml` and `package.json` blobs) plus the kamerton report already on main. The verdict on
portability closes the queue item; adoption/transfer is not proposed.

**The 12.12 → 15.12 drift note.** The naryad body's fact-base was snapshotted 2026-12-12. Every
cell below was re-verified against the live sources on 2026-12-15; the drifts found are recorded in
§2.4. One cell the 12.12 snapshot honestly marked «не верифицировано» (the `ci.yml` content) is
UPGRADED to a verified fact by this report (§4.5) — and the upgrade strengthens, not weakens, the
final verdict.

## 1. The method

1. The kamerton bar is reconstructed from the primary source, not from memory:
   `docs/audits/kamerton-report-v0.29.0.md` (blob `b93bd7c6` on main `c7aca25`), §1 (the SHA256
   re-run), the BUILD-INFO paragraph, §2 (the R1–R6 real-run verdicts), §3 (the defect → naryad →
   PR → fixing-release map), §5 (the honest corrections to the auditor's matrix).
2. Every workout-cool cell is verified against a named source fetched 2026-12-15: the repo
   metadata (stars/forks/license/topics/pushed_at), the release API record of v1.3.3 (id 476571948,
   the `assets` array), the `.github/workflows/` listing (5 files with sizes), the `ci.yml` blob
   `6316d6a2`, the `package.json` blob `ba71451b`.
3. Cells that could not be re-verified are marked as such instead of being silently carried over
   (§7).

## 2. The workout-cool profile (verified 2026-12-15)

### 2.1 The repository metadata

| Field | Value (2026-12-15) | Source |
|---|---|---|
| Repository | `Snouzy/workout-cool`, public, not archived | repo API |
| Description | modern open-source fitness coaching platform: workout plans, progress tracking, exercise database | repo API |
| Homepage | https://workout.cool | repo API |
| Stars / forks | 8755 / 775 (12.12 snapshot: ~8.8k / 773 — consistent drift) | repo API |
| Open issues | 40 | repo API |
| License | MIT (`spdx_id: mit`) | repo API |
| Language | TypeScript (94.9% per the 12.12 snapshot; the primary language field: TypeScript) | repo API |
| Created | 2025-06-11 | repo API |
| Last push | 2026-12-10T11:32:03Z — the v1.3.3 publication minute; no pushes after it as of 15.12 | repo API |
| Topics | coach, exercise, **feature-sliced-design**, fitness, gym, health, nextjs, open-source, postgresql, prisma, radix-ui, react, shadcn-ui, tailwindcss, training, typescript, webapp, workout | repo API |

### 2.2 The stack (package.json blob `ba71451b`, verified 2026-12-15)

- **Version 1.3.3** in `package.json` — the release lockstep holds.
- Next.js **16.2.1** (App Router), React **19.2.1**, TypeScript 5, Prisma **6.5** + PostgreSQL
  (`pg`), **better-auth ^1.2.7** (the 12.12 snapshot's "Better Auth" — confirmed), Stripe **18.2.1**
  (subscriptions/webhooks), `next-safe-action`, `zod`, `zustand`, `react-hook-form`.
- UI: the Radix set + shadcn-ui conventions + Tailwind **3.4** + daisyUI 5; `framer-motion`,
  `recharts`, `next-international` (i18n), `next-mdx-remote`.
- Feature-Sliced Design: the repo topic `feature-sliced-design` (the 12.12 snapshot's FSD claim —
  confirmed at the metadata level; the directory layout itself was not re-audited — §7).
- Data import: `csv-parser`, `papaparse`, `tsx` scripts (the exercise CSV import, the seed scripts).

### 2.3 The activity

- The latest release **v1.3.3** published **2026-12-10T11:32:03Z** (target commit `960055dc`); the
  monthly December release per its own notes ("December release notes", PR #280).
- The last repo push coincides with the release publication; between 10.12 and 15.12 — no pushes.
  Active by the release cadence; the trunk went quiet for the 5 days before this report's date.

### 2.4 The drift vs the 12.12 snapshot

| Item | 12.12 (the naryad body) | 15.12 (verified) | Verdict |
|---|---|---|---|
| Stars | ~8.8k | 8755 | consistent |
| Forks | 773 | 775 | consistent |
| Latest release | v1.3.3 (10.12) | v1.3.3 (10.12), nothing newer | confirmed |
| Commits | 495 | **not re-verified** (marked, not carried as fact) | §7 |
| v1.2.x style claims | — | no drift observed in any verified cell | — |

## 3. The kamerton standard reconstructed (the №618 report, blob `b93bd7c6`)

The bar against which the comparison runs, dimension by dimension, each with the report's own
evidence:

1. **Release provenance.** The v0.29.0 assets were downloaded afresh and `sha256sum -c SHA256SUMS`
   passed on every line (§1 of the report: `mlog-linux-x86_64`, the CycloneDX SBOM
   `*.cdx.json`, `BUILD-INFO.txt` — three digests, all OK). `BUILD-INFO.txt` pins the provenance
   end to end: the source commit `4be0f729`, rustc 1.99.0, the pinned runner ubuntu-24.04, the
   build command `cargo build --release --locked -p metalogos-server --bin mlog`. Two Sigstore
   attestations (the SLSA build provenance and the SBOM attestation) bind to the same binary
   subject digest and were checked present via the attestations API.
2. **The independent audit as a protocol, not a stamp.** An external matrix of defects (the
   Kamerton cycle) produced a repro corpus (`scripts/repro_kamerton/`, 8 self-describing `.mlog`
   probes); every R1–R6 verdict in the report comes from a REAL run on the fixed main, reproducible
   "with any build from the tag `v0.29.0` onward" — nothing taken from memory.
3. **The honest corrections to the auditor.** The report §5 carries the t92 corrections VERBATIM —
   two cells of the external auditor's own matrix were wrong (the R2 attribution; the pattern-tail
   execution) and the core said so loudly instead of silently absorbing the matrix.
4. **The defect → naryad → regression → correcting-release chain.** D1 → №611 (gh#1060/gh#1067,
   `7b72f09`), D2 → №612 (gh#1061/gh#1068, `082a213`), both published in v0.29.0; the CHANGELOG
   §Fixed documents the mechanisms with the pre/post demonstration (the honest counter 1 → 3).
   "No silent releases since t92."
5. **The verifiability of claims.** Every verdict in the report carries the command that reproduces
   it; the corpus doubles as executable documentation.

## 4. The cell-by-cell verification

### 4.1 External audit — «not observed; the defects arrive through community PRs» — CONFIRMED

No audit artifact exists in the repo (no audit reports, no bounty program, no external matrix). The
v1.3.3 security fixes themselves (§4.3) arrived as community PRs (#269 by the maintainer closing a
class, #231, #268), not as findings of an independent audit protocol. Source: the repo listing and
the v1.3.3 release notes (verified 15.12). Nothing contradicts the cell.

### 4.2 Release provenance — «empty assets; a GHCR image from a workflow» — CONFIRMED, primary-source verified

The v1.3.3 release API record (id 476571948): **`"assets": []`** — literally empty. No SHA256SUMS,
no SBOM, no BUILD-INFO, no attestations, no binaries. The only distribution artifact is the GHCR
image produced by `publish-ghcr-image.yml` (1498 bytes, the workflow listing) — the provenance is
the tag plus the workflow run, exactly the naryad's formulation. Against the kamerton bar
(fresh-download SHA256 verification + BUILD-INFO + two subject-bound attestations) the gap is
total, and it is verifiable by one API call.

### 4.3 Defect reaction — «fast point fixes in a monthly release» — CONFIRMED, with the honest credit

The v1.3.3 notes close three security classes in one release: `#269` — workout-session
sync/delete/history scoped to the authenticated owner; `#231` — session-progress/start scoped to
the enrolled program; `#268` — the Discord notification workflows stopped executing issue/PR
titles (the CI script-injection class). The classes are real and worth fixing; the channel is
reactive (community/maintainer PRs), the release note names the fix but not the mechanism or a
pre/post demonstration, and there is no regression-corpus artifact tied to the fixes. The
kamerton-form chain (defect → naryad → regression test → correcting release → CHANGELOG with
mechanisms) is not present.

### 4.4 Verifiability of claims — «Vitest in the stack; no repro artifacts attached to releases» — CONFIRMED and SHARPENED

- Vitest **is** in the stack (the 12.12 cell verified at the metadata level is now blob-verified):
  `package.json` carries `"test": "vitest run"`, `"test:watch": "vitest"`, and the devDependency
  `vitest ^4.1.10`.
- **But no CI job runs it.** See §4.5 — the sharpening this report adds.

### 4.5 The NEW verified cell: the `ci.yml` content (the 12.12 snapshot's honest «не верифицировано» → verified 15.12)

`ci.yml` (blob `6316d6a2`, 5977 bytes) declares exactly two jobs: `lint` (`pnpm lint` over an
eslint 9 stack) and `build` (`next build` exercised with ~70 stub env vars — Stripe/Resend/
RevenueCat/ad-slot dummies). **There is no `test` job; the Vitest suite is wired into no CI
surface.** The workflow set is `ci.yml`, three Discord notify workflows, and
`publish-ghcr-image.yml` — five files total. The «runner 11 гейтов»-class claim of the Стапель
project does NOT transfer here: the green CI of workout-cool asserts lint and a stub-env build,
not behavior.

The honest consequence: the 12.12 formulation "Vitest присутствует в стеке" (from repo metadata)
stays true, but the observable CI verification of claims is **lint + build only** — this STRENGTHENS
the §6 portability verdict on the independent-verification dimension.

## 5. The comparison table (the naryad's verbatim table, translated to technical English per the docs_language_lint — the №1088 form)

| Dimension (the kamerton bar) | Metalogos core (the v0.29.0 cycle) | workout-cool v1.3.3 |
|---|---|---|
| External audit | the Kamerton cycle: an independent defect matrix, an 8-probe repro corpus, the R1–R6 verdicts on real runs, the honest corrections to the auditor's matrix | not observed; the defects arrive through community PRs |
| Release provenance | SHA256SUMS (fresh-download re-run) + CycloneDX SBOM + SLSA attestations + BUILD-INFO | empty assets; a GHCR image produced by a workflow |
| Defect reaction | naryad → regression test → correcting release → CHANGELOG with the mechanisms and the pre/post demonstration | fast point fixes inside a monthly release; the notes name the classes, not the mechanisms |
| Verifiability of claims | the repro corpus re-runnable by any build from the tag | Vitest in the stack; no repro artifacts attached to releases |
| Documentation honesty | the CHANGELOG with the mechanisms | PR-by-PR release notes with links and a new-contributors block — the strong side |
| CI content (added by this report, 15.12) | the 61-check blocking set (compile, fmt, the golden and leak suites, the docs lints) | lint + build only; the test suite runs in no CI job |

## 6. The portability conclusion

**No portable practices; no adoption surfaces** — the 12.12 verdict holds after the 15.12
re-verification, and the one previously unverified cell (§4.5) resolved in the direction that
strengthens it.

1. The domains are incomparable by product: a SaaS fitness application (ads, subscriptions,
   seasonal themes) vs a language runtime whose release contract is "the claims are re-runnable by
   any build from the tag". The comparison is correct only on the process dimensions above.
2. The candidate for transfer by face value — the PR-by-PR release notes with links and the
   new-contributors block — is already exceeded by the core's CHANGELOG depth (per-naryad bullets
   with mechanisms, evidence, honest-scope and NO-DRIFT statements): adopting the shallower form
   would be a downgrade, not a transfer.
3. The reactive-security speed of workout-cool (three classes closed within one monthly release)
   is real, but the kamerton-form chain closes the same classes with a regression artifact and a
   reproducible verdict — the faster-to-verify form, not the slower one.
4. The gap that would have to close for the verdict to change is factual, and listed as fact, not
   as advice: the release assets carry no checksums/SBOM/provenance; the test suite is not wired
   into CI; no external-audit artifact exists.

**The verdict: nothing to adopt; the queue item closes.**

## 7. Honest limits

- The commit count (495) and the internal FSD directory layout are carried from the 12.12 snapshot
  and were NOT re-verified on 15.12 (the repo API does not expose the commit count without
  pagination walks; the layout audit was out of scope — the metadata topic is the verified claim).
- The GHCR image internals (layers, its own SBOM if any) were not pulled; the provenance verdict
  rests on the release-assets API record, which is the consumer-visible surface.
- The product itself was not run; no runtime claims (auth behavior, leaderboard, i18n) are made
  beyond the release notes' own text.
- The kamerton bar is reconstructed from the №618 report on main `c7aca25` only; the later
  releases' provenance (v0.42.0 and on) is out of this naryad's scope (it belongs to the
  acceptance docs of those releases).
