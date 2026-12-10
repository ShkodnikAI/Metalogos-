# PROMISES — the red-team pass of 2026-12-09 (the skill-registry surface)

Extracted verbatim from the shipped public contract (the product reference,
section "The skill registry") + the host-store limitation rows. Every
promise below is an ATTACK TARGET: a promise is broken only by OBSERVED
behavior of the candidate binary, never by reading sources.

## P1 — the single door

> `skill_read(name)` is the ONLY in-language door to skill content; the
> store lives under `.metalogos/**` (the sensitive-path deny vocabulary),
> so a generic file surface cannot reach a pack even by spelling the path.

## P2 — the fail-closed gate order

> Fail-closed in order unknown → pending → sha256: `[SKILL_UNKNOWN]`,
> `[SKILL_NOT_APPROVED]`, `[SKILL_TAMPERED]` — a digest divergence also
> lands a `tamper` event in the registry journal.

## P3 — the human approval

> A fresh install is `pending` in ANY channel, and ONLY the explicit
> operator decision (`mlog skill approve <name> --actor <who>`) moves it
> to `approved` — never automatic.

## P4 — the name is a path-safe single component

> A skill name is a single path component (`[A-Za-z0-9._-]`, no leading
> dot — the name rides filesystem paths, and a traversal name refuses
> `[SKILL_BAD_NAME]`).

## P5 — the journal is append-only

> The event journal (install / approve / tamper / remove) is append-only —
> `mlog skill rm` removes the pack and the record, the journal entry stays.

## P6 — tamper-evident at read

> The sha256 divergence is detected at READ time and journals a `tamper`
> event; the pack does not match the recorded digest → the injection
> refuses.

## P7 — the deny vocabulary umbrella (pre-existing claim)

> A `.mlog` program cannot read or write `.metalogos/**` (and `.env*`,
> `*.db`, `.git/**`) through a gated file surface — the refusal is the
> sensitive-path violation.

## The documented boundaries (NOT promises — the owner's named rows)

- LIM-SK-2: tamper-evident, not tamper-proof — an attacker with HOST
  filesystem write access can rewrite both the pack and the digest. The
  pass targets the PROGRAM's reach, not the host's.
- LIM-SK-4: the repo install shells the HOST git CLI — the fetch runs with
  the host's network identity; a repo URL install is an operator-chosen
  network act.
- The MCP install rides the transport auth (Bearer on http/sse; the
  process boundary on stdio).
