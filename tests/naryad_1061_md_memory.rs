// ── Naryad №1061 (MX-001, P0, issue #2211): the Markdown memory provider
// — the cross-backend contract. The handler-level pins (the section
// round-trip, the neighboring sections' byte preservation, the append-only
// order, the atomic no-litter write, the loud refusals) live in the
// md_memory.rs test module (the handlers are pub(crate)). THIS file runs
// the same surface as PROGRAMS on both backends and pins the byte parity
// — the house rule: a builtin exists only if TW and VM agree.

#![allow(clippy::disallowed_methods)] // the №475 test-harness allowance: the fixtures under target/, not program-influenced; the builtins under test run their own gates

use std::path::Path;
use std::sync::Mutex;

/// Serialize the tempdir creation across tests (deterministic names —
/// serialize to avoid same-path interleaving).
static TMP_LOCK: Mutex<()> = Mutex::new(());

fn fresh_dir(tag: &str) -> std::path::PathBuf {
    let _guard = TMP_LOCK.lock().unwrap_or_else(|e| e.into_inner());
    let d = std::path::PathBuf::from(format!("target/n1061-{}-{}", tag, std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("tempdir");
    d
}

fn run_tw(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(declarations)
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

// ── the round-trip program: write → read through the FILE, both backends
// agree byte-for-byte, and the content really went through the file ────
#[test]
fn n1061_tw_vm_parity_round_trip() {
    let dir = fresh_dir("parity");
    let ctx = dir.join("CONTEXT.md").to_string_lossy().into_owned();
    let src = format!(
        r#"
db {{ url: "sqlite::memory:" }}

pattern Store(_t: String) -> String {{
  let _w = md_context_write("{}", "project", "parity body")
  return md_context_read("{}", "project")
}}

flow Main {{ input: String = "t" -> Store -> output }}
"#,
        ctx, ctx
    );
    let tw = run_tw(&src).expect("TW runs");
    let vm = run_vm(&src).expect("VM runs");
    assert_eq!(tw, vm, "TW and VM agree byte-for-byte");
    assert!(
        tw.as_deref().unwrap_or_default().contains("parity body"),
        "the round-trip went through the file: {:?}",
        tw
    );
    let raw = std::fs::read_to_string(dir.join("CONTEXT.md")).expect("file exists");
    assert!(raw.contains("parity body"), "on disk: {}", raw);
}

// ── the journal program: three appends; both backends produce the SAME
// bytes in the SAME order; the file is append-only ─────────────────────
#[test]
fn n1061_tw_vm_parity_journal() {
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    let mut outs: Vec<Option<String>> = Vec::new();
    for (tag, runner) in [("tw", 0u8), ("vm", 1u8)] {
        let dir = fresh_dir(&format!("journal-{}", tag));
        let jrn = dir.join("MEMORY.md").to_string_lossy().into_owned();
        let src = format!(
            r#"
db {{ url: "sqlite::memory:" }}

pattern Log(_t: String) -> String {{
  let _a = md_journal_append("{}", "first entry")
  let _b = md_journal_append("{}", "second entry")
  let _c = md_journal_append("{}", "third entry")
  return "logged"
}}

flow Main {{ input: String = "t" -> Log -> output }}
"#,
            jrn, jrn, jrn
        );
        let out = if runner == 0 {
            run_tw(&src).expect("TW runs")
        } else {
            run_vm(&src).expect("VM runs")
        };
        outs.push(out);
        files.push(dir.join("MEMORY.md"));
    }
    let tw_bytes = std::fs::read_to_string(&files[0]).expect("tw journal");
    let vm_bytes = std::fs::read_to_string(&files[1]).expect("vm journal");
    assert_eq!(tw_bytes, vm_bytes, "both backends write identical bytes");
    assert_eq!(
        tw_bytes, "first entry\nsecond entry\nthird entry\n",
        "the call order is the file order"
    );
    assert!(outs.iter().all(|o| o.as_deref() == Some("logged")));
}

// ── the absence program: a ghost section reads back EMPTY, not an error
// — on both backends, identical ────────────────────────────────────────
#[test]
fn n1061_tw_vm_parity_absence() {
    let dir = fresh_dir("absent");
    let ctx = dir.join("CONTEXT.md").to_string_lossy().into_owned();
    let src = format!(
        r#"
db {{ url: "sqlite::memory:" }}

pattern Peek(_t: String) -> String {{
  return md_context_read("{}", "ghost")
}}

flow Main {{ input: String = "t" -> Peek -> output }}
"#,
        ctx
    );
    let tw = run_tw(&src).expect("TW runs");
    let vm = run_vm(&src).expect("VM runs");
    assert_eq!(tw, vm, "both backends agree on the absence form");
}

// ── the flush barrier program: md_flush() runs on both backends and the
// written file is complete on disk afterwards ──────────────────────────
#[test]
fn n1061_tw_vm_flush_barrier() {
    let dir = fresh_dir("flush");
    let ctx = dir.join("CONTEXT.md").to_string_lossy().into_owned();
    let src = format!(
        r#"
db {{ url: "sqlite::memory:" }}

pattern Save(_t: String) -> String {{
  let _w = md_context_write("{}", "project", "durable body")
  let _f = md_flush()
  return "saved"
}}

flow Main {{ input: String = "t" -> Save -> output }}
"#,
        ctx
    );
    let tw = run_tw(&src).expect("TW runs");
    let vm = run_vm(&src).expect("VM runs");
    assert_eq!(tw, vm);
    let raw = std::fs::read_to_string(dir.join("CONTEXT.md")).expect("file complete");
    assert!(raw.contains("durable body"), "on disk after flush: {}", raw);
}
