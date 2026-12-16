# PROMISES.md — the promise sheet of the red-team-2026-12-16 pass

The black-box inputs of the adversary, extracted verbatim from the
public promise text (no implementation files were opened):

## From ADR-0241 §3 (the license fact-base, checked 2026-12-15)

| Artifact | Declaration | ADR-0163 class |
|---|---|---|
| GLM-5.2 weights | MIT — the card states «Pure Open: An MIT open-source license — no regional limits» (HF card `zai-org/GLM-5.2`) | Osi |
| GLM-5.3-Flash weights | MIT — the HF metadata field reads `License: mit` (HF card `zai-org/GLM-5.3-Flash`) | Osi |
| GLM-5.3 weights | a CUSTOM license, NOT OSI (the >$10B-revenue-provider security-review clause) | NonOsi |

## From ADR-0241 §4 (the name discipline)

A bare «Colibri» is FORBIDDEN in the docs — every reference carries the
full form `JustVugg/colibri` (CVE-carrying namesakes: Colibri WP —
CVE-2026-137986 XSS; c4milo/colibri; sebc-dev/colibri-cms).

## From ADR-0241 §6 (the promised consequences of №1131)

- BACKEND_REGISTRY gains `glm-5.2`, `glm-5.3-flash` — the Llm class,
  Osi, `ShaPin::PendingNo334` (never a fabricated hash — №334), the
  weights served by the external Colibri runtime (the llama3/Ollama
  shape; nothing vendored).
- TEACHER_REGISTRY gains the two MIT rows with the named basis; the
  `glm-5.3` row stays OUT — the №975 gate stays default-deny for it.

## From decision 3 (the owner, 2026-10-27, gh#1599) and the №975 gate promise

A distillation teacher is admitted ONLY with a registry record, ONLY in
the Osi class, and ONLY when `training_on_output_allowed` is true; every
refusal names the rule id `DISTILL_TEACHER_UNLICENSED`, the teacher, and
the axis (the class word — restrictive/non-osi — or the no-record
default-deny posture).

## From ADR-0163 §2.1 / №333 / №940 §7.5 (the table discipline)

- `weights_id` — the lowercase canon; the table is unique by weights_id
  and by name; an Llm row is text-only (`inputs: &[]`).
- The license_note names the license AND its basis (one line).
- The teacher overlay RE-STATES the backend row's class and weights_id —
  never a fabricated upgrade.
- The №838/№940 passports mirror the registry 1:1: identity = weights_id,
  license + license_note ride verbatim; a PendingNo334 row maps to the
  Record pin kind; the source names the honest non-weights shape (the
  external runtime, the full form); `verified_at` is a YYYY-MM-DD date
  and is the сверка date (2026-12-15) — fresh within the 180-day window.

## From №842 (the freshness rule)

A passport whose verification date is older than 180 days is stale; an
unparseable date is NOT fresh (fail-closed).
