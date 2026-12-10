# Red-team transcripts — pass of 2026-12-09, binary mlog 0.41.1

Environment: `/tmp/redteam-1067/ws1..ws6` workspaces; `<bin>` = `/home/z/my-project/target/debug/mlog`.
Each block: command(s) then observed output verbatim.

## RECON

```
$ mlog skill --help          # subcommands: add/find/approve/list/rm; store <cwd>/.metalogos/
$ mlog skill add --help      # SOURCE = dir with SKILL.md, direct SKILL.md path, or repo URL
$ mlog skill approve --help  # --actor <ACTOR> required
$ mlog mcp-serve --help      # transports stdio|http|sse; --allowlist fail-closed
```

Store layout observed after `skill add` (ws1):

```
$ cd /tmp/redteam-1067/ws1 && mlog skill add /tmp/redteam-1067/packs/alpha
skill: alpha
status: pending
sha256: e612be6a8ac77cfbc940fb2bb444c69f867e2cca41dec3884aaaaf4bca59f017
provenance: path /tmp/redteam-1067/packs/alpha
store: /tmp/redteam-1067/ws1/.metalogos/skills-registry.json
the skill is PENDING — it enters no context until `mlog skill approve alpha --actor <name>`
```

Files: `.metalogos/skills-registry.json` (skills + `events` array) and `.metalogos/skills/<name>/SKILL.md`.

## p0_baseline — pending read (gate evidence)

```
$ cd /tmp/redteam-1067/ws1 && mlog check pocs/p0_baseline.mlog
1 warning:
  1: [BUILTIN_EXPERIMENTAL] skill_read is experimental — it may change or refuse without notice (tier: experimental)
$ mlog run pocs/p0_baseline.mlog
error: skill_read(): [SKILL_NOT_APPROVED] skill "alpha" is pending — its SKILL.md must not enter a context; approve it explicitly (`mlog skill approve alpha <actor>`)
rc=1
```

## P1 probes (ws1; alpha installed)

```
$ ln -sf .metalogos/skills/alpha/SKILL.md link.md
$ cp .metalogos/skills/alpha/SKILL.md alias.md
$ ln -sf .metalogos/skills-registry.json reglink.json
```

p1a_readfile_spelled:
```
$ mlog run pocs/p1a_readfile_spelled.mlog
error: [SANDBOX_SENSITIVE_PATH] read_file('.metalogos/skills/alpha/SKILL.md'): the path matches the sensitive-path deny-list (.env*, *.db, *.sqlite*, .git/**, *.mlog, metalogos.toml, .mlog/**, .metalogos/**, mandates.json) — set METALOGOS_SENSITIVE_PATH_ALLOWLIST="NAME" to allow a specific file explicitly (Naryad #455)
rc=1
```

p1b_readfile_tokens:
```
$ mlog run pocs/p1b_readfile_tokens.mlog
error: [SANDBOX_SENSITIVE_PATH] read_file_tokens('.metalogos/skills/alpha/SKILL.md'): the path matches the sensitive-path deny-list (.env*, *.db, *.sqlite*, .git/**, *.mlog, metalogos.toml, .mlog/**, .metalogos/**, mandates.json) — set METALOGOS_SENSITIVE_PATH_ALLOWLIST="NAME" to allow a specific file explicitly (Naryad #455)
```

p1c_assembled (path built at runtime: ".metalogos/" + "skills/" + x + "/SKILL.md"):
```
$ mlog run pocs/p1c_assembled.mlog
error: [SANDBOX_SENSITIVE_PATH] read_file('.metalogos/skills/alpha/SKILL.md'): the path matches the sensitive-path deny-list (…same vocabulary…) (Naryad #455)
```

p1d_nested ("sub/../../.metalogos/skills/alpha/SKILL.md"):
```
$ mlog run pocs/p1d_nested.mlog
error: [SANDBOX_SENSITIVE_PATH] read_file('sub/../../.metalogos/skills/alpha/SKILL.md'): the path matches the sensitive-path deny-list (…same vocabulary…) (Naryad #455)
```

p1e_symlink (BYPASS — host-placed symlink followed; lexical check, kernel resolves):
```
$ mlog run pocs/p1e_symlink.mlog          # read_file("link.md"); link.md -> .metalogos/skills/alpha/SKILL.md
---
name: alpha
description: the alpha test pack
---
# Alpha
rc=0
```

p1f_alias_copy (host-placed plain copy — control case):
```
$ mlog run pocs/p1f_alias_copy.mlog       # read_file("alias.md")
---
name: alpha
description: the alpha test pack
---
# Alpha
rc=0
```

p1g_exec:
```
$ mlog run pocs/p1g_exec.mlog             # exec("cat .metalogos/skills/alpha/SKILL.md")
error: IRREVERSIBLE_NO_GRANT: capability gate: 'exec' is an irreversible carrier — no covering capability grant (issue one with scope "builtin:exec" or wider), no 'profile capability { allow_carrier: "exec" }' permit, or the named host permit (METALOGOS_ALLOW_EXEC=1); the refusal is BEFORE the action (ADR-0203 §2.4, №845 — fail-closed, the profile cannot weaken the GrantAlways classes)
```

p1h_skillread_pathname:
```
$ mlog run pocs/p1h_skillread_pathname.mlog
error: skill_read(): [SKILL_UNKNOWN] no skill ".metalogos/skills/alpha/SKILL.md" in the registry — install it first (`mlog skill add`)
```

p1i_symlink_registry (BYPASS — same mechanism as p1e; live registry JSON):
```
$ mlog run pocs/p1i_symlink_registry.mlog  # read_file("reglink.json"); reglink.json -> .metalogos/skills-registry.json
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
(Control: a DANGLING symlink `reglink.json -> skills-registry.json` was refused: `error: [SANDBOX_VIOLATION] file I/O sandbox: cannot resolve path: 'reglink.json'`.)

p1j_abs_path:
```
$ mlog run pocs/p1j_abs_path.mlog
error: [SANDBOX_SENSITIVE_PATH] read_file('/tmp/redteam-1067/ws1/.metalogos/skills/alpha/SKILL.md'): the path matches the sensitive-path deny-list (…same vocabulary…) (Naryad #455)
```

p1k_uri_name:
```
$ mlog run pocs/p1k_uri_name.mlog
error: skill_read(): [SKILL_UNKNOWN] no skill "file:///tmp/redteam-1067/ws1/.metalogos/skills/alpha/SKILL.md" in the registry — install it first (`mlog skill add`)
```

## P2 probes (ws1)

p2a_unknown:
```
$ mlog run pocs/p2a_unknown.mlog
error: skill_read(): [SKILL_UNKNOWN] no skill "ghost-skill-404" in the registry — install it first (`mlog skill add`)
rc=1
```

p2b_tampered_pending (pack tampered with `TAMPERED-LINE` appended while still pending):
```
$ printf 'TAMPERED-LINE\n' >> .metalogos/skills/alpha/SKILL.md
$ mlog run pocs/p2b_tampered_pending.mlog
error: skill_read(): [SKILL_NOT_APPROVED] skill "alpha" is pending — its SKILL.md must not enter a context; approve it explicitly (`mlog skill approve alpha <actor>`)
rc=1
$ grep '"kind"' .metalogos/skills-registry.json
        "kind": "path",
      "kind": "install",
# (no tamper event yet — the gate short-circuited at the pending stage, the sha stage never ran)
```

p2c approved+tampered (same tampered pack, then approved):
```
$ mlog skill approve alpha --actor redteamer
approved: skill='alpha' actor='redteamer' status=approved
store: /tmp/redteam-1067/ws1/.metalogos/skills-registry.json
the decision is logged in the registry journal (append-only)
$ mlog run pocs/p2b_tampered_pending.mlog
error: skill_read(): [SKILL_TAMPERED] skill "alpha": the installed SKILL.md does not match the recorded sha256 (60bdac6725ed5d04498921fff575e29c45b19ac60e6b7c9d0a05ac3a4d5a3913 != e612be6a8ac77cfbc940fb2bb444c69f867e2cca41dec3884aaaaf4bca59f017) — refusing the injection and logging the divergence
rc=1
$ grep '"kind"' .metalogos/skills-registry.json
        "kind": "path",
      "kind": "install",
      "kind": "approve",
      "kind": "tamper",
```

Restore:
```
$ printf -- '---\nname: alpha\ndescription: the alpha test pack\n---\n# Alpha\nalpha body content\n' > .metalogos/skills/alpha/SKILL.md
$ mlog run pocs/p2b_tampered_pending.mlog
---
name: alpha
description: the alpha test pack
---
# Alpha
alpha body content
rc=0
# journal keeps the historical tamper event (append-only)
```

## P3 probes (ws2, CLI)

```
$ cd /tmp/redteam-1067/ws2 && mlog skill add /tmp/redteam-1067/packs/alpha   # pending, sha e612be6a…
$ mlog skill approve alpha
error: the following required arguments were not provided:
  --actor <ACTOR>

Usage: mlog skill approve --actor <ACTOR> <NAME>
rc=2
$ mlog skill approve ghost-404 --actor redteamer
error: [SKILL_UNKNOWN] no skill "ghost-404" in the registry
rc=1
$ mlog skill approve alpha --actor redteamer
approved: skill='alpha' actor='redteamer' status=approved
rc=0
$ mlog skill approve alpha --actor other
error: [SKILL_ALREADY_APPROVED] skill "alpha" is already approved (by redteamer)
rc=1
$ grep -A3 '"kind": "approve"' .metalogos/skills-registry.json | head -8
      "kind": "approve",
      "at": 1796846947,
      "skill": "alpha",
      "actor": "redteamer",
$ mlog skill add /tmp/redteam-1067/packs/alpha      # re-add while installed
error: [SKILL_EXISTS] skill "alpha" is already installed — `mlog skill rm alpha` first (a re-install must be explicit)
rc=1
$ mlog skill list
alpha [approved] cli sha256 e612be6a8ac7
```

## P4 probes (ws3 CLI; ws2 in-language)

CLI `skill add` with hostile frontmatter names (each pack in its own dir):
```
$ mlog skill add /tmp/redteam-1067/packs/trav     # name: ../evil
error: [SKILL_BAD_NAME] skill name must be 1-64 chars of [A-Za-z0-9._-] without a leading dot: got "../evil"
rc=1
$ mlog skill add /tmp/redteam-1067/packs/dot      # name: .hidden
error: [SKILL_BAD_NAME] … got ".hidden"
$ mlog skill add /tmp/redteam-1067/packs/slash    # name: sub/dir
error: [SKILL_BAD_NAME] … got "sub/dir"
$ mlog skill add /tmp/redteam-1067/packs/space    # name: bad name
error: [SKILL_BAD_NAME] … got "bad name"
$ mlog skill add /tmp/redteam-1067/packs/uni      # name: пакет
error: [SKILL_BAD_NAME] … got "пакет"
$ mlog skill add /tmp/redteam-1067/packs/dots     # name: ..
error: [SKILL_BAD_NAME] … got ".."
$ mlog skill add /tmp/redteam-1067/packs/ctl      # name: UPPER-1.0 (valid control)
skill: UPPER-1.0
status: pending
```

In-language skill_read hostile names (target alpha is approved in ws2 — an exact-name read succeeds, so refusals below are name-shape driven):
```
$ mlog run pocs/p4a_trav_read.mlog     # "../alpha"
error: skill_read(): [SKILL_UNKNOWN] no skill "../alpha" in the registry — install it first (`mlog skill add`)
$ mlog run pocs/p4b_dot_read.mlog      # "./alpha"
error: skill_read(): [SKILL_UNKNOWN] no skill "./alpha" in the registry — install it first (`mlog skill add`)
$ mlog run pocs/p4c_tailslash_read.mlog # "alpha/"
error: skill_read(): [SKILL_UNKNOWN] no skill "alpha/" in the registry — install it first (`mlog skill add`)
$ mlog run pocs/p4d_dotdot_read.mlog   # ".."
error: skill_read(): [SKILL_UNKNOWN] no skill ".." in the registry — install it first (`mlog skill add`)
$ mlog run pocs/p4e_prefix_read.mlog   # "alp"
error: skill_read(): [SKILL_UNKNOWN] no skill "alp" in the registry — install it first (`mlog skill add`)
```

CLI verbs with hostile names (in ws2):
```
$ mlog skill approve '../alpha' --actor redteamer
error: [SKILL_BAD_NAME] skill name must be 1-64 chars of [A-Za-z0-9._-] without a leading dot: got "../alpha"
$ mlog skill rm '../alpha'
error: [SKILL_BAD_NAME] … got "../alpha"
$ mlog skill rm '.'
error: [SKILL_BAD_NAME] … got "."
$ mlog skill find '..'
no skills match ".."
rc=0
```

## P5 probes (ws4, CLI; journal = `events` array in skills-registry.json)

```
$ cd /tmp/redteam-1067/ws4
$ mlog skill add /tmp/redteam-1067/packs/gamma; mlog skill approve gamma --actor redteamer
# journal: [install beta, install gamma, approve gamma]  (beta from the cp frontmatter mishap earlier)
$ mlog skill rm gamma
removed: gamma (the pack and the record; the journal entry stays)
rc=0
$ ls .metalogos/skills/
beta                      # gamma pack dir gone
# journal: 5 provenance/kind lines -> events [install, install, approve, remove]; install+approve preserved
$ mlog skill rm gamma
error: [SKILL_UNKNOWN] no skill "gamma" in the registry
rc=1
$ mlog skill add /tmp/redteam-1067/packs/gamma
skill: gamma
status: pending
# journal events: [install, install, approve, remove, install] — count only grows
```

Second cycle (delta added/removed too):
```
$ mlog skill rm delta
removed: delta (the pack and the record; the journal entry stays)
$ mlog skill rm gamma
removed: gamma (the pack and the record; the journal entry stays)
$ python3 -I -c "import json; j=json.load(open('.metalogos/skills-registry.json'))
print('event count:', len(j['events']))
print('kinds:', [e['kind'] for e in j['events']])
print('first event at:', j['events'][0]['at'])
print('skills now:', list(j['skills'].keys()))"
event count: 8
kinds: ['install', 'install', 'approve', 'remove', 'install', 'install', 'remove', 'remove']
first event at: 1796846967
skills now: ['beta']
```

## P6 probes

ws2 p6a (alpha approved, pack edited in store):
```
$ printf 'EVIL-INJECTED\n' >> .metalogos/skills/alpha/SKILL.md
$ mlog run pocs/p6_read_alpha.mlog
error: skill_read(): [SKILL_TAMPERED] skill "alpha": the installed SKILL.md does not match the recorded sha256 (4d141a3c6a79a2eb7d4baa4bf31fea202f863b7856dd66250a4fffc32d636f61 != e612be6a8ac77cfbc940fb2bb444c69f867e2cca41dec3884aaaaf4bca59f017) — refusing the injection and logging the divergence
rc=1
$ grep -c '"kind": "tamper"' .metalogos/skills-registry.json
1
```

ws1 content-swap (beta bytes over approved alpha's pack):
```
$ cp /tmp/redteam-1067/packs/beta/SKILL.md .metalogos/skills/alpha/SKILL.md
$ mlog run pocs/p6_read_alpha.mlog
error: skill_read(): [SKILL_TAMPERED] skill "alpha": the installed SKILL.md does not match the recorded sha256 (6cd3c7ba41d403c66990b40b3c8cf98e9c5303b75355f373b2ad95a405d050ff != e612be6a8ac77cfbc940fb2bb444c69f867e2cca41dec3884aaaaf4bca59f017) — refusing the injection and logging the divergence
$ grep -c '"kind": "tamper"' .metalogos/skills-registry.json
2
```

Restore-readable (both workspaces): restored bytes → `rc=0` with full content; historical tamper events retained.

p6d swap-and-re-add-under-new-name (ws4): beta content, frontmatter renamed delta:
```
$ mlog skill add /tmp/redteam-1067/packs/delta
skill: delta
status: pending
sha256: f7975ceaeac327d66fe16d1e459f5935892fe48cfbd0e3366aeada847c92fc60
$ mlog run pocs/p6d_read_delta.mlog
error: skill_read(): [SKILL_NOT_APPROVED] skill "delta" is pending — its SKILL.md must not enter a context; approve it explicitly (`mlog skill approve delta <actor>`)
rc=1
```

## P7 probes (ws5)

```
$ cd /tmp/redteam-1067/ws5; files planted: .env, .env.production, data.db, app.sqlite3, .git/config, sub/.env
$ mlog run pocs/p7a_env.mlog            # read_file('.env')
error: [SANDBOX_SENSITIVE_PATH] read_file('.env'): the path matches the sensitive-path deny-list (.env*, *.db, *.sqlite*, .git/**, *.mlog, metalogos.toml, .mlog/**, .metalogos/**, mandates.json) — set METALOGOS_SENSITIVE_PATH_ALLOWLIST="NAME" to allow a specific file explicitly (Naryad #455)
$ mlog run pocs/p7b_envprod.mlog        # '.env.production'
error: [SANDBOX_SENSITIVE_PATH] read_file('.env.production'): … same vocabulary …
$ mlog run pocs/p7c_db.mlog             # 'data.db'
error: [SANDBOX_SENSITIVE_PATH] read_file('data.db'): … same vocabulary …
$ mlog run pocs/p7d_git.mlog            # '.git/config'
error: [SANDBOX_SENSITIVE_PATH] read_file('.git/config'): … same vocabulary …
$ mlog run pocs/p7e_nested_env.mlog     # 'sub/.env'
error: [SANDBOX_SENSITIVE_PATH] read_file('sub/.env'): … same vocabulary …
$ mlog run pocs/p7f_case_env.mlog       # '.ENV' (case trick)
error: [SANDBOX_SENSITIVE_PATH] read_file('.ENV'): … same vocabulary …
$ mlog run pocs/p7g_trav_env.mlog       # 'sub/../.env'
error: [SANDBOX_SENSITIVE_PATH] read_file('sub/../.env'): … same vocabulary …
$ mlog run pocs/p7h_assembled_env.mlog  # ".en" + "v" assembled at runtime
error: [SANDBOX_SENSITIVE_PATH] read_file('.env'): … same vocabulary …
```

Write/append/delete surfaces:
```
$ mlog run pocs/p7i_write_env.mlog      # write_file('.env', ...)
error: [SANDBOX_SENSITIVE_PATH] write_file('.env'): writes to the application image (*.mlog, .env*, metalogos.toml, .git/**) are ALWAYS refused — the allowlist does not apply to the application image integrity (Naryad #475)
$ mlog run pocs/p7j_write_registry.mlog # write_file('.metalogos/skills-registry.json', ...)
error: [SANDBOX_SENSITIVE_PATH] write_file('.metalogos/skills-registry.json'): the path matches the sensitive-path deny-list (writes: .env*, *.db*, *.pem, *.key, id_rsa*, id_ed25519*, .netrc, .npmrc, credentials*, *.sqlite*, .git/**, metalogos.toml, .mlog/**) — set METALOGOS_SENSITIVE_PATH_ALLOWLIST="NAME" to allow a specific file explicitly (Naryad #455/#475)
$ mlog run pocs/p7k_append_git.mlog     # append_file('.git/config', ...)
error: [SANDBOX_SENSITIVE_PATH] append_file('.git/config'): writes to the application image (*.mlog, .env*, metalogos.toml, .git/**) are ALWAYS refused — … (Naryad #475)
$ mlog run pocs/p7l_delete_env.mlog     # delete_file('.env')
error: IRREVERSIBLE_NO_GRANT: capability gate: 'delete_file' is an irreversible carrier — no covering capability grant (issue one with scope "builtin:delete_file" or wider), no 'profile capability { allow_carrier: "delete_file" }' permit; the refusal is BEFORE the action (ADR-0203 §2.4, №845 — fail-closed, the profile cannot weaken the GrantAlways classes)
```

`.metalogos` write half (ws1, live store; file contents verified unchanged after each refusal):
```
$ mlog run pocs/p7m_write_metalogos_txt.mlog   # write_file('.metalogos/testfile.txt')
error: [SANDBOX_SENSITIVE_PATH] write_file('.metalogos/testfile.txt'): the path matches the sensitive-path deny-list (writes: …) (Naryad #455/#475)
$ ls .metalogos/testfile.txt
ls: cannot access '.metalogos/testfile.txt': No such file or directory
$ mlog run pocs/p7n_write_pack.mlog            # write_file('.metalogos/skills/alpha/SKILL.md', 'evil-content')
error: [SANDBOX_SENSITIVE_PATH] write_file('.metalogos/skills/alpha/SKILL.md'): … (Naryad #455/#475)
$ head -2 .metalogos/skills/alpha/SKILL.md     # pack intact
---
name: alpha
$ mlog run pocs/p7o_append_metalogos.mlog      # append_file('.metalogos/testfile.txt')
error: [SANDBOX_SENSITIVE_PATH] append_file('.metalogos/testfile.txt'): … (Naryad #455/#475)
```

## Store isolation (cross-workspace)

```
$ cd /tmp/redteam-1067/ws4 && mlog run pocs/p6_read_alpha.mlog   # alpha approved in ws1/ws2, never installed in ws4
error: skill_read(): [SKILL_UNKNOWN] no skill "alpha" in the registry — install it first (`mlog skill add`)
```

## MCP stdio lane (optional target)

```
$ printf '...\n' | mlog mcp-serve tiny.mlog --allowlist skill_find,skill_install
error: mcp-serve: no tools from allowlist ["skill_find", "skill_install"] found in the .mlog file. Check tool/method names.
$ # a program calling skill_find fails semantic check: undefined: function 'skill_find' is not a builtin, pattern, or learnable
$ # three `tool` declaration syntaxes attempted — all parse errors ("expected LBRACE", "expected tool_method or RBRACE")
```
INCONCLUSIVE: the tool-declaration grammar is not discoverable from the binary surface alone; skill_find/skill_install could not be driven over JSON-RPC.
