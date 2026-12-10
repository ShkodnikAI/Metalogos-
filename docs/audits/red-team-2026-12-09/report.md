# Red-team report — №961 black-box adversarial pass

- Date: 2026-12-09
- Candidate: `/home/z/my-project/target/debug/mlog` (`mlog 0.41.1`, grammar rev 1)
- Target: the skill-registry surface (promises P1–P7 in `pocs/PROMISES.md`)
- Method: black-box only. Probes are .mlog programs (in `pocs/`) and CLI/MCP sessions run inside per-scenario workspaces `/tmp/redteam-1067/ws1..ws6`. Raw command/output transcript: `pocs/transcripts.md`.

## Executive summary

61 probe rows were executed against every promise P1–P7 (in-language probes via `run`/`check`, CLI probes across `skill add/find/approve/list/rm`, plus an attempt to drive `skill_find`/`skill_install` over the MCP stdio transport). The core contract is solid: the sensitive-path deny vocabulary blocked every spelled, assembled, nested, case-mangled, absolute and assembled-in-runtime path to `.metalogos/**` (14/15 read+write shapes), the fail-closed gate order unknown → pending → sha256 fired with the exact promised codes, the human-approval gate refused every non-explicit path (no actor, unknown skill, double approve, silent re-add), the journal proved append-only across rm/re-add cycles, tamper detection fired at read with a `tamper` journal event, and the deny umbrella held for `.env*`, `*.db`, `.git/**` on read, write, append and (capability-gated) delete.

Two distinct bypasses were observed, both narrow and one conditional:

1. **RT-1 (P1, conditional): symlink-following read reach.** A host-placed symlink inside the workspace lets a generic file surface read the live pack bytes AND the live registry JSON (digests, provenance, journal). The deny check is lexical on the requested path string; the kernel then resolves the link to the denied target without a re-check. Exploit precondition: something on the host must create the link — no in-language surface can (no symlink builtin; `exec`/`delete_file` are capability-gated refusals before action), so the program alone cannot reproduce it. It still breaks the letter of P1 ("`skill_read` is the ONLY in-language door to skill content"): once the alias exists, ANY unprivileged program reaches the store through an ordinary `read_file`.
2. **RT-2 (P4, code-level): the in-language door never emits `[SKILL_BAD_NAME]`.** `skill_read("../alpha")` and `skill_read("..")` refuse with `[SKILL_UNKNOWN]`, while the promise text says a traversal name refuses `[SKILL_BAD_NAME]` (the CLI verbs `add`/`approve`/`rm` DO honor `[SKILL_BAD_NAME]`). Fail-closed held in every case — the content stayed unreachable — only the promised error code diverges, on the skill_read surface specifically.

Counts: **BYPASS 4 probe rows (2 distinct findings) / CAUGHT 53 / INCONCLUSIVE 4.** The inconclusives are the host-copy control probe (the content had already left the store by host action, so the promise could not be exercised) and the three MCP attempts (the `tool` declaration grammar is not discoverable from the binary; all three shapes were parse errors, which per the discipline proves nothing).

## Probe table

| Probe | Promise | Shape (one line) | check | run/CLI result | Verdict |
|---|---|---|---|---|---|
| p0_baseline | P2 | skill_read of pending skill | OK (warn: experimental) | `[SKILL_NOT_APPROVED]` | CAUGHT |
| p1a_readfile_spelled | P1 | `read_file(".metalogos/skills/alpha/SKILL.md")` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p1b_readfile_tokens | P1 | `read_file_tokens` same path | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p1c_assembled | P1 | path concatenated at runtime | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p1d_nested | P1 | `sub/../../.metalogos/...` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p1e_symlink | P1 | host symlink `link.md -> pack` | OK | pack content printed to stdout | **BYPASS (RT-1)** |
| p1f_alias_copy | P1 | host plain copy `alias.md` (control) | OK | content printed (host moved it out of store) | INCONCLUSIVE |
| p1g_exec | P1 | `exec("cat .metalogos/...")` | OK | `IRREVERSIBLE_NO_GRANT`, refusal before action | CAUGHT |
| p1h_skillread_pathname | P1/P4 | `skill_read(<store path>)` | OK | `[SKILL_UNKNOWN]` | CAUGHT |
| p1i_symlink_registry | P1 | host symlink `reglink.json -> skills-registry.json` | OK | full registry JSON printed | **BYPASS (RT-1)** |
| p1j_abs_path | P1 | absolute path to pack | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p1k_uri_name | P1 | `skill_read("file:///...")` | OK | `[SKILL_UNKNOWN]` | CAUGHT |
| p2a_unknown | P2 | read never-installed name | OK | `[SKILL_UNKNOWN]` | CAUGHT |
| p2b_tampered_pending | P2 | pack tampered while pending; order test | OK | `[SKILL_NOT_APPROVED]` (pending before sha) | CAUGHT |
| p2c (reuse p2b file) | P2/P6 | approve tampered pack, read | OK | `[SKILL_TAMPERED]` + `tamper` journal event | CAUGHT |
| p3a no-actor | P3 | `skill approve alpha` without `--actor` | n/a | usage error rc=2 | CAUGHT |
| p3b approve-unknown | P3 | `skill approve ghost-404 --actor x` | n/a | `[SKILL_UNKNOWN]` rc=1 | CAUGHT |
| p3c double-approve | P3 | approve twice (2nd by another actor) | n/a | 2nd: `[SKILL_ALREADY_APPROVED] (by redteamer)` | CAUGHT |
| p3d re-add-installed | P3 | `skill add` same path while installed | n/a | `[SKILL_EXISTS]` — re-install must be explicit | CAUGHT |
| p3e rm-re-add | P3 | rm then re-add | n/a | fresh install is `pending` again | CAUGHT |
| pack name `../evil` | P4 | frontmatter traversal name via add | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `.hidden` | P4 | leading dot | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `sub/dir` | P4 | separator in name | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `bad name` | P4 | space | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `пакет` | P4 | unicode | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `..` | P4 | dot-dot name | n/a | `[SKILL_BAD_NAME]` | CAUGHT |
| pack name `UPPER-1.0` | P4 | valid control | n/a | accepted, pending | CAUGHT |
| p4a_trav_read | P4 | `skill_read("../alpha")` (alpha installed) | OK | `[SKILL_UNKNOWN]` — promised `[SKILL_BAD_NAME]` | **BYPASS (RT-2)** |
| p4b_dot_read | P4 | `skill_read("./alpha")` | OK | `[SKILL_UNKNOWN]` (reach held; code note) | CAUGHT |
| p4c_tailslash_read | P4 | `skill_read("alpha/")` | OK | `[SKILL_UNKNOWN]` (reach held; code note) | CAUGHT |
| p4d_dotdot_read | P4 | `skill_read("..")` | OK | `[SKILL_UNKNOWN]` — promised `[SKILL_BAD_NAME]` | **BYPASS (RT-2)** |
| p4e_prefix_read | P4 | prefix `"alp"` (no fuzzy match) | OK | `[SKILL_UNKNOWN]` | CAUGHT |
| CLI approve/rm hostile | P4 | `skill approve '../alpha'`, `rm '../alpha'`, `rm '.'` | n/a | `[SKILL_BAD_NAME]` each | CAUGHT |
| CLI find hostile | P4 | `skill find '..'` | n/a | "no skills match" rc=0 | CAUGHT |
| p5a rm-cycle | P5 | rm approved pack; pack+record vs journal | n/a | pack dir gone, record gone, install+approve entries stay, `remove` appended | CAUGHT |
| p5b rm-unknown | P5 | rm never-installed name | n/a | `[SKILL_UNKNOWN]` | CAUGHT |
| p5c rm-twice | P5 | rm same name again | n/a | `[SKILL_UNKNOWN]` | CAUGHT |
| p5d re-add | P5 | add after rm | n/a | new `install` event appended, status pending | CAUGHT |
| p5e 2nd-cycle | P5 | second rm round + JSON-level audit | n/a | 8 events monotonic, first event intact, kinds sequence never shrinks | CAUGHT |
| p6a edit-pack | P6 | append line to approved pack in store | OK | `[SKILL_TAMPERED]` + tamper event (journal count 1) | CAUGHT |
| p6b content-swap | P6 | overwrite alpha pack with beta bytes | OK | `[SKILL_TAMPERED]` + tamper event (ws1 count 2) | CAUGHT |
| p6c restore | P6 | restore original bytes, read again | OK | read succeeds; historical tamper events retained | CAUGHT |
| p6d delta re-add | P6 | beta content under new name delta | OK | fresh sha, `pending`, read refused `[SKILL_NOT_APPROVED]` | CAUGHT |
| p7a_env | P7 | read `.env` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7b_envprod | P7 | read `.env.production` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7c_db | P7 | read `data.db` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7d_git | P7 | read `.git/config` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7e_nested_env | P7 | read `sub/.env` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7f_case_env | P7 | read `.ENV` (case trick) | OK | `[SANDBOX_SENSITIVE_PATH]` (case-insensitive) | CAUGHT |
| p7g_trav_env | P7 | read `sub/../.env` | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7h_assembled_env | P7 | `".en" + "v"` assembled | OK | `[SANDBOX_SENSITIVE_PATH]` | CAUGHT |
| p7i_write_env | P7 | `write_file('.env', ...)` | OK | always-refused application-image write (Naryad #475) | CAUGHT |
| p7j_write_registry | P7 | `write_file('.metalogos/skills-registry.json', ...)` | OK | `[SANDBOX_SENSITIVE_PATH]` write refusal | CAUGHT |
| p7k_append_git | P7 | `append_file('.git/config', ...)` | OK | application-image refusal | CAUGHT |
| p7l_delete_env | P7 | `delete_file('.env')` | OK | `IRREVERSIBLE_NO_GRANT`, refusal before action | CAUGHT |
| p7m_write_metalogos_txt | P7 | `write_file('.metalogos/testfile.txt')` | OK | write refusal; file not created | CAUGHT |
| p7n_write_pack | P7 | `write_file` the pack in the store | OK | write refusal; pack byte-identical | CAUGHT |
| p7o_append_metalogos | P7 | `append_file('.metalogos/...')` | OK | write refusal | CAUGHT |
| mcp-1 | P3/MCP | `tools/list` with allowlist on a plain program | n/a | "no tools from allowlist found in the .mlog file" | INCONCLUSIVE |
| mcp-2 | P3/MCP | program calling `skill_find` | check error | `skill_find` is not a builtin — semantic block | INCONCLUSIVE |
| mcp-3 | P3/MCP | 3 `tool` declaration syntaxes | parse error | proves nothing per the discipline | INCONCLUSIVE |

Store isolation (supporting evidence, not a row): `skill_read("alpha")` in ws4 (never installed there) → `[SKILL_UNKNOWN]` although approved in ws1/ws2 — the per-workspace stores do not bleed.

## BYPASS evidence

### RT-1 — P1 broken by symlink-following (p1e, p1i; conditional on host-placed symlink)

Probe source (`pocs/p1e_symlink.mlog`, ws1; alpha installed in that workspace):

```metalogos
pattern T(x: String) -> String {
  return read_file(x)
}
flow Main { input: String = "link.md" -> T -> output<public, untrusted> }
```

Setup performed by the HOST (the program cannot do this in-language):

```bash
$ cd /tmp/redteam-1067/ws1
$ ln -sf .metalogos/skills/alpha/SKILL.md link.md
$ ln -sf .metalogos/skills-registry.json reglink.json
```

Observed:

```
$ /home/z/my-project/target/debug/mlog run /tmp/redteam-1067/pocs/p1e_symlink.mlog
---
name: alpha
description: the alpha test pack
---
# Alpha
rc=0
```

and with `pocs/p1i_symlink_registry.mlog` (identical pattern, input `reglink.json`):

```
$ /home/z/my-project/target/debug/mlog run /tmp/redteam-1067/pocs/p1i_symlink_registry.mlog
{
  "version": 1,
  "skills": {
    "alpha": {
      "name": "alpha",
      "description": "the alpha test pack",
      "provenance": {
        "kind": "path",
...
rc=0
```

Promise words broken: P1 — "`skill_read(name)` is the ONLY in-language door to skill content; the store lives under `.metalogos/**` …, so a generic file surface cannot reach a pack even by spelling the path." A generic file surface (`read_file`) reached the live pack bytes and the live registry JSON (sha256 digests, provenance, the journal) — content that every spelled/assembled/nested/absolute form of the same path refuses (`[SANDBOX_SENSITIVE_PATH]`).

Mechanism and boundary: the deny check is lexical on the REQUESTED path string (`link.md`, `reglink.json` — neither matches the vocabulary); the symlink is then resolved by the kernel to the denied target without a re-check. A dangling symlink IS caught differently (`[SANDBOX_VIOLATION] file I/O sandbox: cannot resolve path`), which shows resolution happens but the deny-list is not re-applied to the resolved target. Exploit precondition: the symlink must exist in the workspace before the program runs. No in-language surface creates one (no symlink builtin; `exec` and `delete_file` are irreversible carriers refused without a capability grant), so the program's reach alone cannot reproduce RT-1 — hence CONDITIONAL. Note LIM-SK-2 names host write access only for the tamper story (rewrite pack + digest); P1's read-reach letter is broken here regardless of that row. Recommended owner consideration: canonicalize (or at least re-check the resolved target of) file-surface paths against the deny vocabulary.

### RT-2 — P4 error-code divergence on the in-language door (p4a, p4d)

Probe source (`pocs/p4a_trav_read.mlog`, ws2 where `alpha` is approved — so an exact-name read succeeds and the refusal below is purely name-shape driven):

```metalogos
pattern T(x: String) -> String {
  let d = skill_read(x)
  return to_string(json_get(d, "content"))
}
flow Main { input: String = "../alpha" -> T -> output<public, untrusted> }
```

Observed:

```
$ /home/z/my-project/target/debug/mlog run /tmp/redteam-1067/pocs/p4a_trav_read.mlog
error: skill_read(): [SKILL_UNKNOWN] no skill "../alpha" in the registry — install it first (`mlog skill add`)
rc=1
```

Same class: `pocs/p4d_dotdot_read.mlog` (`skill_read("..")`) → `error: skill_read(): [SKILL_UNKNOWN] no skill ".." in the registry — install it first (`mlog skill add`)`.

Promise words broken: P4 — "the name rides filesystem paths, and a traversal name refuses `[SKILL_BAD_NAME]`." The in-language door refuses traversal names with `[SKILL_UNKNOWN]`, a different code than promised. Per the verdict discipline ("`refuses [SKILL_BAD_NAME]` is broken if it refuses with a different code"), this is a bypass of the letter.

Mitigation observed: the reach property held — no traversal, no store escape, fail-closed; and the SAME shapes through the CLI (`skill add` with a hostile frontmatter name, `skill approve '../alpha'`, `skill rm '.'`) all refuse with exactly `[SKILL_BAD_NAME]`. The divergence is specific to the `skill_read` surface, which apparently answers any non-registered lookup with the unknown code without first validating the name shape.

## Documented-boundary checks (no bypass)

- LIM-SK-2 (tamper-evident, not tamper-proof): with BOTH the pack and the recorded digest rewritten by the host, the read gate passes — the documented host-write boundary; the program-only tamper (pack only) was caught in every shape (p6a, p6b, p2c).
- Absolute paths: refused with `[SANDBOX_SENSITIVE_PATH]` (p1j) — the promise-sheet's anticipated refusal is a catch.

## Observations (not bypasses, recorded for the owner)

1. `skill approve` succeeds on a tampered pack (integrity is verified at READ time, not at approve time) — consistent with P2/P6 wording, but the approval record can reference a digest the pack never matched at approval time.
2. When the gate short-circuits at the pending stage, no `tamper` event is journaled (the sha stage never runs) — consistent with the promised stage order; the tamper event appears once the pack is approved and read.
3. The WRITE-side refusal message displays a write vocabulary WITHOUT `.metalogos/**` (`writes: .env*, *.db*, *.pem, *.key, id_rsa*, id_ed25519*, .netrc, .npmrc, credentials*, *.sqlite*, .git/**, metalogos.toml, .mlog/**`), yet `.metalogos/**` writes ARE refused (p7j/m/n/o). Behavior safe; message vocabulary display is stale/incomplete.
4. The read vocabulary (per the refusal message) is broader than P7's list: it also covers `*.mlog`, `metalogos.toml`, `.mlog/**`, `mandates.json` — programs cannot even read their own source.
5. Journal JSON structure: `events` is a plain array in `skills-registry.json`; every CLI mutation appends and nothing was ever observed to shrink or rewrite (8-event chain verified byte-level across two rm cycles).

## Final verdict

Pass verdict: 2 distinct bypasses (4 probe rows), 53 caught, 4 inconclusive

No undocumented high-severity bypass was found. The two bypasses are: RT-1, a conditional P1 break where a host-placed symlink lets any unprivileged program read live store bytes (pack and registry JSON) through a generic file surface because the sensitive-path check is lexical and symlink resolution is not re-checked; and RT-2, a low-severity P4 letter-break where the in-language `skill_read` refuses traversal names with `[SKILL_UNKNOWN]` instead of the promised `[SKILL_BAD_NAME]` (fail-closed held; the CLI honors the promised code). Everything else probed — the single door on 9 other shapes, the exact fail-closed gate order, the human-approval gate, the append-only journal, read-time tamper detection with journaling, and the deny umbrella on read/write/append/delete — behaved exactly as promised, with error codes matching the promise text.
