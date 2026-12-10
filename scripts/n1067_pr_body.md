Closes #2220

## The surface

The Stapel task pack MX-006 (the owner's word of 06.12; the owner's execution decision of 09.12 on the executor's recommendations — the approval model is the MANUAL per-skill approve, option (а); the store is the JSON next to the №1061 CONTEXT.md lane).

- **registry 583 → 584** (the category `skills`, `experimental`): `skill_read(name)` — the ONLY in-language door to an installed SKILL.md, returning `Struct<SkillDoc>{name:internal, content:untrusted, chars:untrusted, tokens:untrusted}`. The store lives under `.metalogos/**`, which is ALREADY on the №455 sensitive-path deny vocabulary (src/builtins/io.rs) — a generic file surface cannot reach a pack even by spelling the path. The gate fails closed in the order unknown → pending → sha256: `[SKILL_UNKNOWN]`, `[SKILL_NOT_APPROVED]`, `[SKILL_TAMPERED]`; a digest divergence also lands a `tamper` event in the registry journal.
- **CLI** (`metalogos-server/src/bin/mlog.rs`): `mlog skill add|find|approve|list|rm` — the host seam over `src/skills.rs` (the approval.rs mandate-store form: raw fs by design, atomic tmp+fsync+0600+rename, `METALOGOS_SKILL_REGISTRY` override). A fresh install is PENDING in any channel; only `mlog skill approve <name> --actor <who>` moves it, logged in the append-only journal.
- **MCP** (`metalogos-server/src/mcp_server.rs`): the host tools `skill_find`/`skill_install` ride `tools/list` and `tools/call` in the existing entry/envelope shapes; installs stamp the channel `mcp`; the refusals carry the named codes in the `isError` envelope; auth is the transport's own Bearer `check_auth` — no separate auth surface.
- **Provenance**: path (a dir with SKILL.md at its root, or a direct file) or repo URL (the host `git clone --depth 1` + `rev-parse HEAD` — no git crate dependency); the sha256 of the pack bytes recorded at install, re-verified on EVERY `skill_read`.
- Frontmatter `name:`/`description:` hand-parsed (no YAML crate); the name is a single path component (`[A-Za-z0-9._-]`, no leading dot — `[SKILL_BAD_NAME]` on traversal forms).

## Risk-review checklist item 10 (№686 — the diff touches `src/builtins_classification.rs`)

**Touched sites**: `src/builtins_classification.rs` (the new `skill_read` entry — Source/Internal/Pure, the canonical `gen_classification` regeneration), `src/builtins/registry.rs` (the new spec! row with the label signature `Struct<SkillDoc>{name:internal,content:untrusted,chars:untrusted,tokens:untrusted}`), `src/builtins/skills.rs` (the new source builtin), `src/skills.rs` (the host registry module — raw fs by design, the approval.rs §290-304 posture). `src/builtins/io.rs` is NOT touched: the deny vocabulary is unchanged — the packs merely live under the already-denied `.metalogos/**`.

**Affected `source → sink` paths — before/after**:

- The pack-content path (NEW): before — no path existed (a program reading a `.metalogos/**` path dies on `[SANDBOX_SENSITIVE_PATH]`, layer 1, symlink-proof); after — the content reaches program values ONLY through `skill_read`, gated unknown → pending → sha256, entering `untrusted` (the read_file family ground; chars/tokens derivations conduct untrusted per №623). No sink is attached: `skill_read` is Source/Internal/Pure, no egress added.
- The existing file surfaces: unchanged. `read_file`/`read_file_tokens`/ingest behavior is byte-identical — no new deny entry, no allowlist change; a program attempting the pack path gets the SAME layer-1 refusal it would get for any `.metalogos/**` path (pinned by the regression test below).
- The host faces (`mlog skill *`, the MCP tools): outside the taint lanes (the host seam, the №475 service-module ratchet with the scoped `#[allow]`s and the justification comments).

**Regression pair**: `tests/naryad_1067_skills_contract.rs` — `n1067_direct_file_read_of_pack_denied` (the TW run-red test: a generic file surface spelling the pack path refuses on the deny vocabulary) and the gate-order pair on BOTH backends (`n1067_gate_approved_reads_pending_refuses_tw/_vm` — the approved content enters, the pending refuses with NO content leak in the refusal text, plus the byte-identical unknown refusal `n1067_gate_unknown_refuses_both_backends`). The TAMPER direction: `n1067_tamper_refuses_and_journals` (the post-approval byte change → `[SKILL_TAMPERED]` + the journal event).

## Tests

- `tests/naryad_1067_skills_contract.rs` — 11 (the issue's задача-5 cases 1:1: add→pending with the provenance and the digest over the pack bytes; find by name and by description; the approve lifecycle with the double/unknown loud refusals and the journal order; the approved-only gate TW+VM with the no-leak assert; the byte-identical unknown refusal; the tamper refusal + the journal event; the deny-vocabulary bypass closure; the repo commit provenance over a local file:// clone; rm keeping the journal; the traversal-name refusal; the mcp channel stamp).
- `metalogos-server/tests/naryad_1067_mcp_skills.rs` — 3 (tools/list carries the native entries by the program-tool shape; install → pending → find with the session-label meta; the named-code refusals in the isError envelope).
- `examples/p1067_skill_read.{mlog,error}` joins the golden battery (the unknown-skill refusal — the error contract).

## Docs

REFERENCE §4.17.9 + the CLI rows + the MCP-server note; §6 regenerated (584 builtins); `docs/limitations.md` — the Skill Registry Boundary (LIM-SK-1..5: the human per-skill approval; tamper-evident not tamper-proof; per-workspace no-cross-process-locking; the host-git fetch seam; the MCP transport-auth posture); CHANGELOG `[Unreleased]` row (the honest-boundary verdict on the row: `security: no — the surface IS the fail-closed gate...`).

## Honest scope

The repo install shells the host git (no libgit2); the registry is per-workspace with no cross-process locking (the single-operator semantics); the approval model is the manual approve only — a trusted-source allowlist with auto-approve is a future ADDITIVE policy; the TEHNICHKA wave record is the Stapel-side log outside this repository — the delivery record rides the issue thread. BREAKING: no — additive surfaces; the existing skill index (`skill_index` declarations, `resolve_skill_index`) and its resolver are untouched.
