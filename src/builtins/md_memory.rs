// ── Naryad №1061 (MX-001, P0, issue #2211): the Markdown memory provider ──
// The Stapel task pack (METALOGOS_EXTENSIONS.md MX-001, the owner's word of
// 06.12 «проверь и заводи наряды») — the temporary TypeScript adapter
// `orchestrator/src/memory/markdown.ts` becomes the mlog builtin surface.
//
// The model (the Stapel contract):
// - `CONTEXT.md` holds NAMED SECTIONS (`## <name>` h2 headers) — the
//   read/write lane for the learnable-pattern context;
// - `MEMORY.md` is the APPEND-ONLY journal (entries land at the end, the
//   order is the call order — never rewritten);
// - every write is ATOMIC: tmp file + write + fsync + rename, the parent
//   directory synced best-effort (unix); the touched paths are registered
//   in the process-wide ledger, and `md_flush` syncs EVERYTHING before
//   any downstream compaction/consumption step — the fsync is complete
//   before the flush call returns.
//
// The №475 fs-ratchet: the program-influenced paths enter the SAME gates
// the facade runs (fs_gate::precheck_write_raw + io::sandbox_path_ex —
// relative-in-cwd only, the sensitive deny-list); the raw primitives
// below carry a local `#[allow]` with the durability reason — the facade
// has no atomic-rename or fsync form (the approval.rs mandate-store
// shape, the host-owned store lane).
//
// The section format (REFERENCE §4.9.4): a section is an `## ` h2 header
// line; its body runs to the next `## ` header or EOF. The layout a
// write produces is canonical (preamble, then one `## name\n\n<body>\n\n`
// block per section); the BODIES of untouched sections are preserved
// byte-for-byte. A section name is one line — no newline, no leading `#`
// (a loud refusal names the offending argument).

use super::core::expect_string_arg;
use crate::builtins::io::{sandbox_path_ex, SandboxMode};
use crate::fs_gate;
use crate::interpreter::Value;
use std::collections::BTreeSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex as StdMutex;
use std::sync::OnceLock;

/// The №455 precheck + the №475 sandbox resolve — the SAME gates the
/// facade's open_write runs, before any raw primitive below.
fn resolve_for_write(raw: &str, purpose: &str) -> Result<PathBuf, String> {
    fs_gate::precheck_write_raw(raw, purpose)?;
    sandbox_path_ex(raw, SandboxMode::ForWrite)
        .map_err(|e| format!("{}('{}'): {}", purpose, raw, e))
}

fn resolve_for_read(raw: &str, purpose: &str) -> Result<PathBuf, String> {
    sandbox_path_ex(raw, SandboxMode::ForRead).map_err(|e| format!("{}('{}'): {}", purpose, raw, e))
}

/// The process-wide ledger of every path the provider touched — `md_flush`
/// syncs exactly this set (the fsync-before-compaction contract).
fn touched_paths() -> &'static StdMutex<BTreeSet<PathBuf>> {
    static LEDGER: OnceLock<StdMutex<BTreeSet<PathBuf>>> = OnceLock::new();
    LEDGER.get_or_init(|| StdMutex::new(BTreeSet::new()))
}

fn register_touched(path: &Path) {
    if let Ok(mut ledger) = touched_paths().lock() {
        ledger.insert(path.to_path_buf());
    }
}

/// One parsed section: the header name and its verbatim body (the body
/// keeps its internal newlines exactly as they were on disk).
struct MdSection {
    name: String,
    body: String,
}

/// The parsed file: the text before the first `## ` header (preserved
/// verbatim) plus the sections in file order.
struct MdDoc {
    preamble: String,
    sections: Vec<MdSection>,
}

fn parse_md_doc(raw: &str) -> MdDoc {
    let mut preamble = String::new();
    let mut sections: Vec<MdSection> = Vec::new();
    let mut in_section = false;
    for line in raw.lines() {
        if let Some(name) = line.strip_prefix("## ") {
            sections.push(MdSection {
                name: name.trim().to_string(),
                body: String::new(),
            });
            in_section = true;
        } else if in_section {
            if let Some(last) = sections.last_mut() {
                // The canonical layout is `## name\n\n<body>` — the blank
                // line right after the header is the SEPARATOR, not body.
                if last.body.is_empty() && line.is_empty() {
                    continue;
                }
                last.body.push_str(line);
                last.body.push('\n');
            }
        } else {
            preamble.push_str(line);
            preamble.push('\n');
        }
    }
    MdDoc { preamble, sections }
}

/// The canonical layout: the preamble, then one `## name\n\n<body>\n\n`
/// block per section. The body keeps its bytes; the separators are the
/// writer's (deterministic across calls and backends).
fn serialize_md_doc(preamble: &str, sections: &[MdSection]) -> String {
    let mut out = String::new();
    out.push_str(preamble);
    for s in sections {
        out.push_str("## ");
        out.push_str(&s.name);
        out.push_str("\n\n");
        out.push_str(&s.body);
        if !s.body.ends_with("\n\n") {
            if !s.body.ends_with('\n') {
                out.push('\n');
            }
            out.push('\n');
        }
    }
    out
}

/// The atomic write: tmp + write + fsync + rename, the parent directory
/// synced best-effort (unix) — the approval.rs mandate-store form. The
/// gates ran in resolve_for_write; the raw primitives are the durability
/// contract itself.
#[allow(clippy::disallowed_methods)] // №1061: the atomic durability write (tmp+fsync+rename+dir-fsync) — no facade form exists; the №455/№475 gates ran in resolve_for_write
fn atomic_write(resolved: &Path, content: &str) -> Result<(), String> {
    let tmp = resolved.with_extension("md.tmp");
    {
        let mut f =
            std::fs::File::create(&tmp).map_err(|e| format!("md write {}: {e}", tmp.display()))?;
        f.write_all(content.as_bytes())
            .map_err(|e| format!("md write {}: {e}", tmp.display()))?;
        f.sync_all()
            .map_err(|e| format!("md sync {}: {e}", tmp.display()))?;
    }
    std::fs::rename(&tmp, resolved)
        .map_err(|e| format!("md rename {} -> {}: {e}", tmp.display(), resolved.display()))?;
    #[cfg(unix)]
    if let Some(parent) = resolved.parent() {
        if let Ok(d) = std::fs::File::open(parent) {
            let _ = d.sync_all();
        }
    }
    Ok(())
}

fn validate_section_name(name: &str, builtin: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err(format!("{builtin}() requires a non-empty section name"));
    }
    if name.contains('\n') || name.contains('#') {
        return Err(format!(
            "{builtin}() section name must be one line without '#': got {:?}",
            name
        ));
    }
    Ok(())
}

/// `md_context_read(path, section)` — the section body, or "" when the
/// section (or the file) is absent (the kv_get absence form). The path is
/// sandbox-relative (the whole file layer's rule).
pub(crate) fn builtin_md_context_read(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("md_context_read", args, 0)?;
    let section = expect_string_arg("md_context_read", args, 1)?;
    validate_section_name(&section, "md_context_read")?;
    let resolved = match resolve_for_read(&path, "md_context_read") {
        Ok(r) => r,
        Err(_) => return Ok(Value::String(String::new())),
    };
    #[allow(clippy::disallowed_methods)]
    // №1061: the read of the RESOLVED (gated) path — the facade read_to_string takes the raw form and re-resolves
    let raw = match std::fs::read_to_string(&resolved) {
        Ok(r) => r,
        Err(_) => return Ok(Value::String(String::new())),
    };
    let doc = parse_md_doc(&raw);
    for s in &doc.sections {
        if s.name == section {
            return Ok(Value::String(s.body.trim_end_matches('\n').to_string()));
        }
    }
    Ok(Value::String(String::new()))
}

/// `md_context_write(path, section, content)` — upsert one section,
/// atomically; the neighboring sections' bodies survive byte-for-byte.
/// Returns the content written (the mem_set honesty form).
pub(crate) fn builtin_md_context_write(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("md_context_write", args, 0)?;
    let section = expect_string_arg("md_context_write", args, 1)?;
    let content = expect_string_arg("md_context_write", args, 2)?;
    validate_section_name(&section, "md_context_write")?;
    let resolved = resolve_for_write(&path, "md_context_write")?;
    #[allow(clippy::disallowed_methods)]
    // №1061: the read of the RESOLVED (gated) path — an absent file is a fresh document
    let raw = std::fs::read_to_string(&resolved).unwrap_or_default();
    let mut doc = parse_md_doc(&raw);
    let mut body = content.clone();
    if !body.ends_with('\n') {
        body.push('\n');
    }
    if let Some(slot) = doc.sections.iter_mut().find(|s| s.name == section) {
        slot.body = body;
    } else {
        doc.sections.push(MdSection {
            name: section.clone(),
            body,
        });
    }
    let serialized = serialize_md_doc(&doc.preamble, &doc.sections);
    atomic_write(&resolved, &serialized)?;
    register_touched(&resolved);
    Ok(Value::String(content))
}

/// `md_journal_append(path, entry)` — the append-only journal: the entry
/// lands at the end with a trailing newline; the order is the call order;
/// existing bytes are never rewritten. Returns the entry written.
pub(crate) fn builtin_md_journal_append(args: &[Value]) -> Result<Value, String> {
    let path = expect_string_arg("md_journal_append", args, 0)?;
    let entry = expect_string_arg("md_journal_append", args, 1)?;
    let resolved = resolve_for_write(&path, "md_journal_append")?;
    #[allow(clippy::disallowed_methods)]
    // №1061: the APPEND+CREATE (NOT create_new — the journal survives the process restarts) durability form; the gates ran in resolve_for_write
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&resolved)
        .map_err(|e| format!("md_journal_append {}: {e}", path))?;
    let mut line = entry.clone();
    line.push('\n');
    f.write_all(line.as_bytes())
        .map_err(|e| format!("md_journal_append {}: {e}", path))?;
    f.sync_all()
        .map_err(|e| format!("md_journal_append sync {}: {e}", path))?;
    register_touched(&resolved);
    Ok(Value::String(entry))
}

/// `md_flush()` — the fsync barrier before any downstream compaction:
/// syncs EVERY path the provider touched in this process (the ledger),
/// returns a deterministic report naming the count. The fsync is complete
/// before the call returns.
pub(crate) fn builtin_md_flush(args: &[Value]) -> Result<Value, String> {
    if !args.is_empty() {
        return Err("md_flush() takes no arguments".to_string());
    }
    let ledger = touched_paths()
        .lock()
        .map_err(|e| format!("md_flush() lock error: {}", e))?;
    let mut synced = 0usize;
    for p in ledger.iter() {
        #[allow(clippy::disallowed_methods)]
        // №1061: the ledger holds the RESOLVED paths this process wrote through the gated entry
        if let Ok(f) = std::fs::File::open(p) {
            // A path removed between the write and the flush has nothing
            // to sync — the stale ledger entry is not an error.
            f.sync_all()
                .map_err(|e| format!("md_flush sync {}: {e}", p.display()))?;
            synced += 1;
        }
    }
    Ok(Value::String(format!("flushed {} path(s)", synced)))
}

#[cfg(test)]
#[allow(clippy::disallowed_methods)] // №475: the test-harness allowance — the fixture tempdir under target/ (not program-influenced); the BUILTINS under test still run their own gates
mod tests {
    use super::*;

    #[test]
    fn n1061_unit_parse_serialize_roundtrip() {
        let raw = "# Title\n\n## a\n\none\n\n## b\n\ntwo\n";
        let doc = parse_md_doc(raw);
        assert_eq!(doc.preamble, "# Title\n\n");
        assert_eq!(doc.sections.len(), 2);
        assert_eq!(doc.sections[0].name, "a");
        assert_eq!(doc.sections[0].body.trim_end(), "one");
        let s = serialize_md_doc(&doc.preamble, &doc.sections);
        assert!(s.contains("## a\n\none\n\n"));
        assert!(s.contains("## b\n\ntwo\n"));
    }

    /// The sandbox requires RELATIVE paths (cwd-joined) — the fixtures
    /// live under target/ (gitignored) instead of the system temp.
    fn tmp_dir(tag: &str) -> PathBuf {
        let d = PathBuf::from(format!("target/n1061-unit-{}-{}", std::process::id(), tag));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).expect("tempdir");
        d
    }

    fn sv(s: &str) -> Value {
        Value::String(s.to_string())
    }

    /// Value carries no PartialEq (the №331 truth) — the tests compare the
    /// STRING shape explicitly.
    fn assert_str(v: Value, expected: &str) {
        match v {
            Value::String(s) => assert_eq!(s, expected),
            other => panic!("expected String({:?}), got {:?}", expected, other),
        }
    }

    /// pin 1 (unit): the section round-trip, byte-exact.
    #[test]
    fn n1061_unit_section_round_trip() {
        let dir = tmp_dir("roundtrip");
        let p = dir.join("CONTEXT.md").to_string_lossy().into_owned();
        let out = builtin_md_context_write(&[sv(&p), sv("project"), sv("hello world")])
            .expect("write runs");
        assert_str(out, "hello world");
        let read = builtin_md_context_read(&[sv(&p), sv("project")]).expect("read runs");
        assert_str(read, "hello world");
    }

    /// pin 2 (unit): the neighboring sections survive byte-for-byte; the
    /// section order is stable; the rewritten body replaces only its own.
    #[test]
    fn n1061_unit_neighbors_preserved() {
        let dir = tmp_dir("neighbors");
        let p = dir.join("CONTEXT.md").to_string_lossy().into_owned();
        builtin_md_context_write(&[sv(&p), sv("a"), sv("alpha body\nline two of alpha")])
            .expect("w a");
        builtin_md_context_write(&[sv(&p), sv("b"), sv("beta body")]).expect("w b");
        builtin_md_context_write(&[sv(&p), sv("c"), sv("gamma body")]).expect("w c");
        builtin_md_context_write(&[sv(&p), sv("b"), sv("beta REWRITTEN")]).expect("w b2");
        let raw = std::fs::read_to_string(&p).expect("file");
        assert!(
            raw.contains("alpha body\nline two of alpha"),
            "a kept: {}",
            raw
        );
        assert!(raw.contains("beta REWRITTEN"), "b new: {}", raw);
        assert!(raw.contains("gamma body"), "c kept: {}", raw);
        assert!(!raw.contains("beta body"), "b old gone: {}", raw);
        let (ia, ib, ic) = (
            raw.find("## a").expect("a"),
            raw.find("## b").expect("b"),
            raw.find("## c").expect("c"),
        );
        assert!(ia < ib && ib < ic, "stable order");
    }

    /// pin 3 (unit): the journal keeps the call order, entries + newline.
    #[test]
    fn n1061_unit_journal_order() {
        let dir = tmp_dir("journal");
        let p = dir.join("MEMORY.md").to_string_lossy().into_owned();
        for e in ["first entry", "second entry", "third entry"] {
            let r = builtin_md_journal_append(&[sv(&p), sv(e)]).expect("append");
            assert_str(r, e);
        }
        let raw = std::fs::read_to_string(&p).expect("journal");
        assert_eq!(raw, "first entry\nsecond entry\nthird entry\n");
    }

    /// pin 4 (unit): the atomic write leaves no .tmp litter; md_flush
    /// syncs and reports.
    #[test]
    fn n1061_unit_atomic_no_litter_flush() {
        let dir = tmp_dir("atomic");
        let p = dir.join("CONTEXT.md").to_string_lossy().into_owned();
        builtin_md_context_write(&[sv(&p), sv("project"), sv("body")]).expect("w");
        let litter: Vec<String> = std::fs::read_dir(&dir)
            .expect("dir")
            .filter_map(|e| e.ok())
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.ends_with(".tmp"))
            .collect();
        assert!(litter.is_empty(), "no .tmp litter: {:?}", litter);
        let flush = builtin_md_flush(&[]).expect("flush");
        assert!(matches!(flush, Value::String(s) if s.contains("flushed")));
    }

    /// absence = an empty string (the kv_get form), never an error.
    #[test]
    fn n1061_unit_absence_reads_empty() {
        let dir = tmp_dir("absent");
        let p = dir.join("CONTEXT.md").to_string_lossy().into_owned();
        assert_str(
            builtin_md_context_read(&[sv(&p), sv("project")]).expect("r"),
            "",
        );
        builtin_md_context_write(&[sv(&p), sv("real"), sv("x")]).expect("w");
        assert_str(
            builtin_md_context_read(&[sv(&p), sv("ghost")]).expect("r"),
            "",
        );
    }

    /// loud refusals: one-line names, no '#', non-empty; flush arity; the
    /// ABSOLUTE path refuses (the sandbox, the whole file layer's rule).
    #[test]
    fn n1061_unit_loud_refusals() {
        let dir = tmp_dir("loud");
        let p = dir.join("CONTEXT.md").to_string_lossy().into_owned();
        for bad in ["", "two\nlines", "has#hash"] {
            assert!(
                builtin_md_context_write(&[sv(&p), sv(bad), sv("body")]).is_err(),
                "name {:?} refuses",
                bad
            );
        }
        assert!(builtin_md_flush(&[sv("unexpected")]).is_err(), "arity");
        let abs = std::env::current_dir()
            .expect("cwd")
            .join(&dir)
            .join("CONTEXT.md");
        assert!(
            builtin_md_context_write(&[sv(&abs.to_string_lossy()), sv("x"), sv("y")]).is_err(),
            "the absolute path refuses (the sandbox)"
        );
    }
}
