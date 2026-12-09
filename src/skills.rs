// ── Naryad №1067 (MX-006, P1, issue #2220): the skill registry ──
//
// The Stapel task pack (METALOGOS_EXTENSIONS.md MX-006, the owner's word
// of 06.12 «проверь и заводи наряды», the owner's execution decision of
// 09.12 on the executor's recommendation). The model:
//
// - `SKILL.md` files are INSTRUCTIONS that reach an agent's context — a
//   prompt-injection vector. The registry is the source of truth for
//   WHAT is installed, WHERE it came from (provenance: path or repo +
//   commit + sha256), and WHETHER it may enter a context (the
//   pending → approved lifecycle; only an explicit operator approval
//   moves the status — the (а) model of the issue's decision point).
// - The store is HOST territory, the approval.rs mandate-store form:
//   the default layout is `<cwd>/.metalogos/skills-registry.json` with
//   the packs under `<cwd>/.metalogos/skills/<name>/SKILL.md`, next to
//   the №1061 CONTEXT.md lane; `METALOGOS_SKILL_REGISTRY` (the JSON
//   path) overrides the whole store for tests and multi-store hosts.
//   `.metalogos/**` is on the №455 sensitive-path deny vocabulary
//   (src/builtins/io.rs), so a program cannot read or write ANY of it
//   through a gated file surface — the fail-closed direction is
//   structural. `skill_read` is the ONLY in-language door to skill
//   content, and it refuses everything that is not approved AND
//   byte-identical to the sha256 recorded at install.
// - The registry JSON carries an append-only event journal (install /
//   approve / tamper / remove). Like the mandate store, the journal is
//   never pruned by a status change: `rm` removes the pack and the
//   record, the event stays.
//
// The file I/O here is raw `std::fs` BY DESIGN (the №475 ratchet's
// explicitly-justified service module, the approval.rs posture): this
// is the HOST'S approval authority, not a program-influenced surface —
// routing it through `crate::fs_gate` would apply the program-facing
// sandbox to the very file the program must never touch. Every call
// runs in the host seam (`mlog skill …`, the MCP serve handlers) or the
// runtime gate's read (`skill_read`); no `.mlog` path reaches them.

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

/// Refusal codes (the named-code form of the frozen №385 dictionary).
pub const CODE_SKILL_UNKNOWN: &str = "SKILL_UNKNOWN";
pub const CODE_SKILL_NOT_APPROVED: &str = "SKILL_NOT_APPROVED";
pub const CODE_SKILL_ALREADY_APPROVED: &str = "SKILL_ALREADY_APPROVED";
pub const CODE_SKILL_TAMPERED: &str = "SKILL_TAMPERED";
pub const CODE_SKILL_EXISTS: &str = "SKILL_EXISTS";
pub const CODE_SKILL_BAD_NAME: &str = "SKILL_BAD_NAME";
pub const CODE_SKILL_STORE: &str = "SKILL_STORE";
pub const CODE_SKILL_SOURCE: &str = "SKILL_SOURCE";

/// The install provenance: a local path copy or a git repo snapshot.
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq)]
pub struct SkillProvenance {
    /// `"path"` or `"repo"` — the accepted source form.
    pub kind: String,
    /// The origin as given (path) or the clone URL.
    pub origin: String,
    /// The cloned HEAD commit (`git rev-parse HEAD`); `None` for a path.
    pub commit: Option<String>,
}

/// One registry record. A fresh install is `pending`; ONLY
/// `approve` (an explicit operator decision, logged) moves it to
/// `approved` — the fail-closed injection gate of the issue.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct SkillRecord {
    pub name: String,
    pub description: String,
    pub provenance: SkillProvenance,
    /// sha256 of the installed SKILL.md bytes — re-verified on EVERY
    /// `skill_read` (the tamper-evident line; a divergence refuses
    /// loudly and lands a tamper event).
    pub sha256: String,
    /// Unix-epoch install stamp (the approval.rs `now_epoch` form).
    pub installed_at: u64,
    /// `"cli"` or `"mcp"` — the install channel.
    pub channel: String,
    /// `"pending"` or `"approved"`.
    pub status: String,
    pub approved_by: Option<String>,
    pub approved_at: Option<u64>,
}

/// One journal entry — append-only, never pruned.
#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct RegistryEvent {
    /// `"install" | "approve" | "tamper" | "remove"`.
    pub kind: String,
    pub at: u64,
    pub skill: String,
    pub actor: String,
    pub detail: String,
}

/// The persisted registry (the JSON store file).
#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct SkillRegistry {
    pub version: u32,
    pub skills: BTreeMap<String, SkillRecord>,
    pub events: Vec<RegistryEvent>,
}

/// What `skill_read` returns to the program (the FileInfo form plus the
/// registry name).
pub struct SkillDoc {
    pub name: String,
    pub content: String,
    pub chars: f64,
    pub tokens: f64,
}

fn now_epoch() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The store path: `METALOGOS_SKILL_REGISTRY` wins (the host contour's
/// override — tests and multi-store hosts, the METALOGOS_MANDATE_STORE
/// form), the default is the workspace-scoped `.metalogos/` next to the
/// №1061 CONTEXT.md lane. Empty override → the loud error.
pub fn skill_registry_path() -> Result<PathBuf, String> {
    if let Ok(p) = std::env::var("METALOGOS_SKILL_REGISTRY") {
        if p.trim().is_empty() {
            return Err("METALOGOS_SKILL_REGISTRY is set but empty".to_string());
        }
        return Ok(PathBuf::from(p));
    }
    let cwd = std::env::current_dir().map_err(|_| {
        "no skill registry: no working directory; set METALOGOS_SKILL_REGISTRY".to_string()
    })?;
    Ok(cwd.join(".metalogos").join("skills-registry.json"))
}

/// The packs root: `skills/` next to the registry JSON — under
/// `.metalogos/**` (the №455 deny vocabulary) in the default layout.
pub fn skills_dir() -> Result<PathBuf, String> {
    let reg = skill_registry_path()?;
    reg.parent()
        .map(|p| p.join("skills"))
        .ok_or_else(|| format!("[{CODE_SKILL_STORE}] the registry path has no parent directory"))
}

/// Load the registry. A MISSING file is the normal empty state (no
/// skill has ever been installed); an UNREADABLE or CORRUPT store is
/// the loud error (the mandate-store posture — fail-closed, never a
/// silent pass).
#[allow(clippy::disallowed_methods)] // №1067: the host-owned skill registry — the approval.rs §302 posture (raw fs BY DESIGN; the path is on the №455 deny vocabulary)
fn registry_load() -> Result<SkillRegistry, String> {
    let path = skill_registry_path()?;
    let Ok(bytes) = std::fs::read(&path) else {
        if std::fs::metadata(&path).is_err() {
            return Ok(SkillRegistry {
                version: 1,
                skills: BTreeMap::new(),
                events: Vec::new(),
            });
        }
        return Err(format!(
            "[{CODE_SKILL_STORE}] the skill registry {} is unreadable",
            path.display()
        ));
    };
    let parsed: SkillRegistry = serde_json::from_slice(&bytes).map_err(|e| {
        format!(
            "[{CODE_SKILL_STORE}] the skill registry {} is corrupt: {e}",
            path.display()
        )
    })?;
    Ok(parsed)
}

/// Persist the registry ATOMICALLY (temp + write + fsync + 0600 +
/// rename + best-effort dir fsync — the approval.rs mandate-store
/// form; a torn write must never become a silent store reset).
#[allow(clippy::disallowed_methods)] // №1067: the host-owned skill registry — the approval.rs §302 posture
fn registry_save(reg: &SkillRegistry) -> Result<PathBuf, String> {
    use std::io::Write;
    let path = skill_registry_path()?;
    let mut body_reg = reg.clone();
    body_reg.version = 1;
    let body = serde_json::to_vec_pretty(&body_reg)
        .map_err(|e| format!("[{CODE_SKILL_STORE}] the skill registry serialize: {e}"))?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).map_err(|e| {
            format!(
                "[{CODE_SKILL_STORE}] the registry dir {}: {e}",
                dir.display()
            )
        })?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
        }
    }
    let tmp = path.with_extension("json.tmp");
    {
        let mut f = std::fs::File::create(&tmp)
            .map_err(|e| format!("[{CODE_SKILL_STORE}] the registry {}: {e}", tmp.display()))?;
        f.write_all(&body)
            .map_err(|e| format!("[{CODE_SKILL_STORE}] the registry {}: {e}", tmp.display()))?;
        f.sync_all().map_err(|e| {
            format!(
                "[{CODE_SKILL_STORE}] the registry sync {}: {e}",
                tmp.display()
            )
        })?;
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, &path).map_err(|e| {
        let _ = std::fs::remove_file(&tmp);
        format!(
            "[{CODE_SKILL_STORE}] the registry rename {}: {e}",
            path.display()
        )
    })?;
    #[cfg(unix)]
    if let Some(parent) = path.parent() {
        if let Ok(d) = std::fs::File::open(parent) {
            let _ = d.sync_all();
        }
    }
    Ok(path)
}

/// A skill name is a single path component: alphanumerics plus `.`, `_`,
/// `-`, no leading dot, no separators — the install layout is
/// `skills/<name>/SKILL.md` and the name rides filesystem paths.
pub fn validate_skill_name(name: &str) -> Result<(), String> {
    let ok = !name.is_empty()
        && name.len() <= 64
        && !name.starts_with('.')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_' || c == '-');
    if ok {
        Ok(())
    } else {
        Err(format!(
            "[{CODE_SKILL_BAD_NAME}] skill name must be 1-64 chars of [A-Za-z0-9._-] without a leading dot: got {name:?}"
        ))
    }
}

/// Parse the SKILL.md YAML frontmatter (`---` fenced, `key: value`
/// lines) for `name` and `description` — std-only, no YAML crate; a
/// missing name falls back to the pack directory's basename.
fn parse_frontmatter(bytes: &[u8]) -> (Option<String>, String) {
    let text = String::from_utf8_lossy(bytes);
    let mut lines = text.lines();
    if lines.next() != Some("---") {
        return (None, String::new());
    }
    let mut name = None;
    let mut description = String::new();
    for line in lines {
        if line.trim_end() == "---" {
            break;
        }
        if let Some(v) = line.strip_prefix("name:") {
            let v = v.trim().trim_matches('"').trim_matches('\'');
            if !v.is_empty() {
                name = Some(v.to_string());
            }
        } else if let Some(v) = line.strip_prefix("description:") {
            let v = v.trim().trim_matches('"').trim_matches('\'');
            if !v.is_empty() && description.is_empty() {
                description = v.to_string();
            }
        }
    }
    (name, description)
}

/// The pack bytes + its name + description from a source directory or a
/// direct SKILL.md file path.
#[allow(clippy::disallowed_methods)] // №1067: reading the operator-provided SOURCE pack (host seam, before the install lands in the deny-listed store)
fn read_pack_from_path(source: &Path) -> Result<(Vec<u8>, Option<String>), String> {
    if source.is_file() {
        let bytes = std::fs::read(source).map_err(|e| {
            format!(
                "[{CODE_SKILL_SOURCE}] cannot read {}: {e}",
                source.display()
            )
        })?;
        return Ok((bytes, None));
    }
    if source.is_dir() {
        let pack = source.join("SKILL.md");
        let bytes = std::fs::read(&pack).map_err(|e| {
            format!(
                "[{CODE_SKILL_SOURCE}] {} has no SKILL.md at its root: {e}",
                source.display()
            )
        })?;
        let name = source.file_name().map(|n| n.to_string_lossy().to_string());
        return Ok((bytes, name));
    }
    Err(format!(
        "[{CODE_SKILL_SOURCE}] no such path: {}",
        source.display()
    ))
}

/// A repo URL: clone `--depth 1` into a temp dir (the host `git` CLI —
/// no git crate dependency), record the HEAD commit as the provenance.
/// The temp dir is a unique `std::env::temp_dir` child (pid + epoch —
/// no `tempfile` dependency in the runtime surface) and is removed
/// best-effort after the pack bytes are read.
#[allow(clippy::disallowed_methods)] // №1067: the host `git` CLI in the host seam — the fetch half of the issue's add contract (no git crate dep; the subprocess audit log rides io.rs)
fn read_pack_from_repo(source: &str) -> Result<(Vec<u8>, Option<String>, String), String> {
    let tmp = std::env::temp_dir().join(format!(
        "mlog-skill-clone-{}-{}",
        std::process::id(),
        now_epoch()
    ));
    std::fs::create_dir_all(&tmp).map_err(|e| {
        format!(
            "[{CODE_SKILL_SOURCE}] the clone temp dir {}: {e}",
            tmp.display()
        )
    })?;
    let clone_root = tmp.join("repo");
    let out = std::process::Command::new("git")
        .args(["clone", "--depth", "1", source])
        .arg(&clone_root)
        .output()
        .map_err(|e| {
            let _ = std::fs::remove_dir_all(&tmp);
            format!("[{CODE_SKILL_SOURCE}] git is unavailable for the repo install: {e}")
        })?;
    if !out.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        let stderr = String::from_utf8_lossy(&out.stderr);
        let tail: String = stderr.lines().last().unwrap_or("clone failed").to_string();
        return Err(format!(
            "[{CODE_SKILL_SOURCE}] git clone of {source} failed: {tail}"
        ));
    }
    let head = std::process::Command::new("git")
        .args(["-C"])
        .arg(&clone_root)
        .args(["rev-parse", "HEAD"])
        .output()
        .map_err(|e| format!("[{CODE_SKILL_SOURCE}] git rev-parse: {e}"))?;
    if !head.status.success() {
        let _ = std::fs::remove_dir_all(&tmp);
        return Err(format!(
            "[{CODE_SKILL_SOURCE}] git rev-parse failed for the clone of {source}"
        ));
    }
    let commit = String::from_utf8_lossy(&head.stdout).trim().to_string();
    let pack = clone_root.join("SKILL.md");
    let bytes = std::fs::read(&pack).map_err(|e| {
        let _ = std::fs::remove_dir_all(&tmp);
        format!(
            "[{CODE_SKILL_SOURCE}] the repo {} has no SKILL.md at its root: {e}",
            source
        )
    })?;
    let _ = std::fs::remove_dir_all(&tmp);
    Ok((bytes, None, commit))
}

fn is_repo_url(source: &str) -> bool {
    source.starts_with("http://")
        || source.starts_with("https://")
        || source.starts_with("file://")
        || source.starts_with("git@")
        || source.ends_with(".git")
}

/// `add` — install a skill pack (a directory with SKILL.md at its root,
/// or a direct SKILL.md file path, or a repo URL) into the store as
/// `pending`. Returns the record and the store path.
#[allow(clippy::disallowed_methods)] // №1067: the host-owned skill registry — the approval.rs §302 posture
pub fn skill_add(source: &str, channel: &str) -> Result<(SkillRecord, PathBuf), String> {
    if source.trim().is_empty() {
        return Err(format!("[{CODE_SKILL_SOURCE}] the source is empty"));
    }
    let (bytes, dir_name, provenance) = if is_repo_url(source) {
        let (bytes, _, commit) = read_pack_from_repo(source)?;
        (
            bytes,
            None,
            SkillProvenance {
                kind: "repo".to_string(),
                origin: source.to_string(),
                commit: Some(commit),
            },
        )
    } else {
        let path = PathBuf::from(source);
        let (bytes, dir_name) = read_pack_from_path(&path)?;
        let dir_name = dir_name.unwrap_or_else(|| {
            path.file_stem()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default()
        });
        (
            bytes,
            Some(dir_name),
            SkillProvenance {
                kind: "path".to_string(),
                origin: source.to_string(),
                commit: None,
            },
        )
    };
    let (fm_name, description) = parse_frontmatter(&bytes);
    let name = fm_name.or(dir_name).unwrap_or_default();
    validate_skill_name(&name)?;
    let sha = crate::vision::provenance::sha256_hex(&bytes);

    let mut reg = registry_load()?;
    if reg.skills.contains_key(&name) {
        return Err(format!(
            "[{CODE_SKILL_EXISTS}] skill {name:?} is already installed — `mlog skill rm {name}` first (a re-install must be explicit)"
        ));
    }
    // The pack lands under the deny-listed store: write the bytes, then
    // the registry (a pack without a record is inert — nothing reads
    // the directory except `skill_read`, which demands the record).
    let dir = skills_dir()?.join(&name);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("[{CODE_SKILL_STORE}] the pack dir {}: {e}", dir.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o700));
    }
    let pack = dir.join("SKILL.md");
    std::fs::write(&pack, &bytes)
        .map_err(|e| format!("[{CODE_SKILL_STORE}] the pack {}: {e}", pack.display()))?;

    let record = SkillRecord {
        name: name.clone(),
        description,
        provenance,
        sha256: sha,
        installed_at: now_epoch(),
        channel: channel.to_string(),
        status: "pending".to_string(),
        approved_by: None,
        approved_at: None,
    };
    reg.events.push(RegistryEvent {
        kind: "install".to_string(),
        at: record.installed_at,
        skill: name.clone(),
        actor: channel.to_string(),
        detail: format!(
            "kind={} origin={} commit={}",
            record.provenance.kind,
            record.provenance.origin,
            record.provenance.commit.as_deref().unwrap_or("-")
        ),
    });
    reg.skills.insert(name.clone(), record.clone());
    let store = registry_save(&reg)?;
    Ok((record, store))
}

/// `approve` — the explicit operator decision: pending → approved,
/// logged with the actor (the (а) model; never automatic).
pub fn skill_approve(name: &str, actor: &str) -> Result<(SkillRecord, PathBuf), String> {
    validate_skill_name(name)?;
    if actor.trim().is_empty() {
        return Err(
            "approve requires a non-empty --actor (the decision is attributed)".to_string(),
        );
    }
    let mut reg = registry_load()?;
    let record = reg
        .skills
        .get_mut(name)
        .ok_or_else(|| format!("[{CODE_SKILL_UNKNOWN}] no skill {name:?} in the registry"))?;
    if record.status == "approved" {
        return Err(format!(
            "[{CODE_SKILL_ALREADY_APPROVED}] skill {name:?} is already approved (by {})",
            record.approved_by.as_deref().unwrap_or("?")
        ));
    }
    record.status = "approved".to_string();
    record.approved_by = Some(actor.to_string());
    record.approved_at = Some(now_epoch());
    let stamp = record.approved_at.unwrap_or(0);
    reg.events.push(RegistryEvent {
        kind: "approve".to_string(),
        at: stamp,
        skill: name.to_string(),
        actor: actor.to_string(),
        detail: "pending -> approved".to_string(),
    });
    let approved = record.clone();
    let store = registry_save(&reg)?;
    Ok((approved, store))
}

/// `find` — case-insensitive substring over name + description; an
/// empty query lists everything (the records come out name-sorted).
pub fn skill_find(query: &str) -> Result<Vec<SkillRecord>, String> {
    let reg = registry_load()?;
    let q = query.trim().to_lowercase();
    Ok(reg
        .skills
        .values()
        .filter(|r| {
            q.is_empty()
                || r.name.to_lowercase().contains(&q)
                || r.description.to_lowercase().contains(&q)
        })
        .cloned()
        .collect())
}

/// `rm` — remove the pack directory and the record; the event stays in
/// the journal (a removal is bookkeeping, not history erasure).
#[allow(clippy::disallowed_methods)] // №1067: removing the host-owned pack dir — the approval.rs §302 posture
pub fn skill_remove(name: &str) -> Result<PathBuf, String> {
    validate_skill_name(name)?;
    let mut reg = registry_load()?;
    if reg.skills.remove(name).is_none() {
        return Err(format!(
            "[{CODE_SKILL_UNKNOWN}] no skill {name:?} in the registry"
        ));
    }
    let dir = skills_dir()?.join(name);
    if dir.exists() {
        std::fs::remove_dir_all(&dir)
            .map_err(|e| format!("[{CODE_SKILL_STORE}] cannot remove {}: {e}", dir.display()))?;
    }
    reg.events.push(RegistryEvent {
        kind: "remove".to_string(),
        at: now_epoch(),
        skill: name.to_string(),
        actor: "host".to_string(),
        detail: "pack + record removed; the journal entry stays".to_string(),
    });
    registry_save(&reg)
}

/// The `skill_read` gate — the ONLY in-language door to skill content.
/// The order is fail-closed: unknown → pending → bytes → sha256. A
/// tampered pack refuses AND lands a `tamper` event (the registry is
/// the record, not just the verdict).
#[allow(clippy::disallowed_methods)] // №1067: the runtime gate's read of the HOST-owned pack (the approval.rs §298 posture — the raw fs call runs behind the status+sha256 gate, no `.mlog` path reaches it)
pub fn skill_read(name: &str) -> Result<SkillDoc, String> {
    // №1067 red-team RT-2 (09.12): the name shape is validated HERE too —
    // the CLI verbs refused a traversal form with [SKILL_BAD_NAME] while
    // the in-language door fell through to the registry lookup and
    // answered [SKILL_UNKNOWN]. The reach held either way (fail-closed),
    // but the named-code contract is one vocabulary, not two.
    validate_skill_name(name)?;
    let reg = registry_load()?;
    let record = reg
        .skills
        .get(name)
        .ok_or_else(|| {
            format!("[{CODE_SKILL_UNKNOWN}] no skill {name:?} in the registry — install it first (`mlog skill add`)")
        })?;
    if record.status != "approved" {
        return Err(format!(
            "[{CODE_SKILL_NOT_APPROVED}] skill {name:?} is {} — its SKILL.md must not enter a context; approve it explicitly (`mlog skill approve {} <actor>`)",
            record.status, name
        ));
    }
    let pack = skills_dir()?.join(name).join("SKILL.md");
    let bytes = std::fs::read(&pack).map_err(|_| {
        format!(
            "[{CODE_SKILL_TAMPERED}] skill {name:?}: the installed SKILL.md is missing — the pack does not match the provenance record"
        )
    })?;
    let sha = crate::vision::provenance::sha256_hex(&bytes);
    if sha != record.sha256 {
        // The tamper event rides the record (best-effort persist: the
        // refusal is the verdict, the event is the audit trail).
        if let Ok(mut reg2) = registry_load() {
            if let Some(r) = reg2.skills.get_mut(name) {
                let _ = r; // the record itself stays untouched — the event carries the divergence
            }
            reg2.events.push(RegistryEvent {
                kind: "tamper".to_string(),
                at: now_epoch(),
                skill: name.to_string(),
                actor: "skill_read".to_string(),
                detail: format!(
                    "sha256 mismatch: recorded {}, observed {}",
                    record.sha256, sha
                ),
            });
            let _ = registry_save(&reg2);
        }
        return Err(format!(
            "[{CODE_SKILL_TAMPERED}] skill {name:?}: the installed SKILL.md does not match the recorded sha256 ({sha} != {}) — refusing the injection and logging the divergence",
            record.sha256
        ));
    }
    let content = String::from_utf8_lossy(&bytes).to_string();
    let chars = content.chars().count() as f64;
    let tokens = (chars / 4.0).ceil();
    Ok(SkillDoc {
        name: record.name.clone(),
        content,
        chars,
        tokens,
    })
}

/// The JSON summary the CLI and the MCP tool render — one stable field
/// set: name, status, sha256, channel, provenance.
pub fn record_summary_json(record: &SkillRecord) -> String {
    serde_json::json!({
        "name": record.name,
        "status": record.status,
        "sha256": record.sha256,
        "channel": record.channel,
        "description": record.description,
        "provenance": {
            "kind": record.provenance.kind,
            "origin": record.provenance.origin,
            "commit": record.provenance.commit,
        },
        "installed_at": record.installed_at,
    })
    .to_string()
}
