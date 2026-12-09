// ── Naryad №1067 (MX-006, issue #2220): the skill-registry contract ──
//
// The №475 fs-ratchet note (the tests/golden.rs form): this test file
// exercises the REAL filesystem for fixtures and assertions by design —
// the packs, the journal JSON, the symlink shape. The disallowed-methods
// allow is scoped to this file.
#![allow(clippy::disallowed_methods)]
//
// The issue's contract cases (задача 5, 1:1):
//   1. add → pending (the provenance fields filled, the sha256 matches
//      the source pack bytes);
//   2. find finds the installed skill;
//   3. approve → approved (the operator decision, logged);
//   4. the context carries the approved skill and NEVER the pending one
//      (the approved-only injection gate, TW and VM);
//   5. the tamper case: a modified SKILL.md → the sha256 divergence →
//      the loud refusal + a tamper event in the registry journal.
//
// Plus the structural teeth: the direct file read of a pack path dies
// on the №455 deny vocabulary (`.metalogos/**`) — the gate cannot be
// bypassed by spelling the path; the repo provenance records the
// cloned HEAD commit; `rm` removes the pack but the journal entry
// stays. The in-language runs serialize on ENV_LOCK (the №1071 form)
// because the registry path rides the process env.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::Mutex;

use tempfile::TempDir;

/// The process env is shared — the in-language runs serialize on one
/// lock (the №1069/№1071 ENV_LOCK form).
static ENV_LOCK: Mutex<()> = Mutex::new(());

fn lock_env() -> std::sync::MutexGuard<'static, ()> {
    ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

fn mlog_bin() -> &'static str {
    static BIN: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    BIN.get_or_init(|| {
        let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
        std::path::Path::new(&manifest_dir)
            .join("target")
            .join("debug")
            .join("mlog")
            .to_string_lossy()
            .into_owned()
    })
}

/// One isolated registry store: a temp dir with the registry JSON under
/// `reg/` and the packs under `reg/skills/` (the METALOGOS_SKILL_REGISTRY
/// override — the METALOGOS_MANDATE_STORE form).
struct Store(TempDir);

impl Store {
    fn new() -> Store {
        Store(TempDir::new().expect("the temp store"))
    }
    fn reg(&self) -> PathBuf {
        self.0.path().join("reg").join("skills-registry.json")
    }
    fn pack(&self, name: &str) -> PathBuf {
        self.reg()
            .parent()
            .unwrap()
            .join("skills")
            .join(name)
            .join("SKILL.md")
    }
    /// A CLI invocation with the store pointed at this temp dir.
    fn mlog(&self, args: &[&str]) -> (String, String, bool) {
        let out = Command::new(mlog_bin())
            .args(args)
            .env("METALOGOS_SKILL_REGISTRY", self.reg())
            .output()
            .expect("failed to spawn mlog");
        (
            String::from_utf8_lossy(&out.stdout).to_string(),
            String::from_utf8_lossy(&out.stderr).to_string(),
            out.status.success(),
        )
    }
    fn registry_json(&self) -> serde_json::Value {
        let bytes = fs::read(self.reg()).expect("the registry JSON must exist after a write op");
        serde_json::from_slice(&bytes).expect("the registry JSON must parse")
    }
}

/// A source pack: SKILL.md with the name/description frontmatter.
fn make_pack(dir: &Path, name: &str, description: &str, body: &str) -> PathBuf {
    let src = dir.join(name);
    fs::create_dir_all(&src).expect("the source dir");
    let pack = src.join("SKILL.md");
    fs::write(
        &pack,
        format!("---\nname: {name}\ndescription: {description}\n---\n\n# {name}\n\n{body}\n"),
    )
    .expect("the source SKILL.md");
    src
}

fn run_tw(src: &str) -> Result<String, String> {
    metalogos::run_program(src)?.ok_or_else(|| "the gate program produced no output".to_string())
}

fn run_vm(src: &str) -> Result<String, String> {
    let declarations = metalogos::parser::parse(src).map_err(|e| format!("{e:?}"))?;
    let program = metalogos::compiler::Compiler::new()
        .compile(declarations)
        .map_err(|e| format!("{e:?}"))?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)?
        .ok_or_else(|| "the gate program produced no output".to_string())
}

fn set_registry_env(store: &Store) {
    std::env::set_var("METALOGOS_SKILL_REGISTRY", store.reg());
}

/// The in-language gate consumer: reads a skill by a fixed name.
fn gate_program(skill: &str) -> String {
    format!(
        r#"
pattern Gate(x: String) -> String {{
  let doc = skill_read("{skill}")
  return to_string(json_get(doc, "content"))
}}
flow Main {{
  input: String = "go"
  -> Gate
  -> output
}}
"#
    )
}

// ── Case 1: add → pending, the provenance filled, sha256 == the pack ──

#[test]
fn n1067_add_pending_provenance_sha256() {
    let store = Store::new();
    let src = make_pack(
        store.0.path(),
        "web-summarize",
        "summarize a web page",
        "Step one: fetch. Step two: condense.",
    );
    let source_bytes = fs::read(src.join("SKILL.md")).unwrap();
    let (out, err, ok) = store.mlog(&["skill", "add", src.to_str().unwrap()]);
    assert!(ok, "add must succeed; stderr: {err}");
    assert!(
        out.contains("status: pending"),
        "fresh install is pending: {out}"
    );
    assert!(out.contains("provenance: path "), "path provenance: {out}");
    let expected_sha = metalogos::vision::provenance::sha256_hex(&source_bytes);
    assert!(
        out.contains(&expected_sha),
        "the recorded sha256 matches the pack bytes: {out}"
    );

    let reg = store.registry_json();
    let rec = &reg["skills"]["web-summarize"];
    assert_eq!(rec["status"], "pending");
    assert_eq!(rec["channel"], "cli");
    assert_eq!(rec["description"], "summarize a web page");
    assert_eq!(rec["provenance"]["kind"], "path");
    assert_eq!(rec["sha256"], expected_sha.as_str());
    assert!(
        rec["approved_by"].is_null(),
        "no approver on a fresh install"
    );
    // The pack landed under the store, byte-identical.
    let installed = fs::read(store.pack("web-summarize")).unwrap();
    assert_eq!(
        installed, source_bytes,
        "the installed pack is byte-identical"
    );
}

// ── Case 2: find finds the installed skill ────────────────────────────

#[test]
fn n1067_find_finds_installed() {
    let store = Store::new();
    let src = make_pack(store.0.path(), "diary-photo", "store diary photos", "body");
    let (_, err, ok) = store.mlog(&["skill", "add", src.to_str().unwrap()]);
    assert!(ok, "add must succeed; stderr: {err}");

    let (out, _, ok) = store.mlog(&["skill", "find", "diary"]);
    assert!(ok, "find must succeed");
    assert!(
        out.contains("diary-photo"),
        "find by a name substring: {out}"
    );
    assert!(
        out.contains("[pending]"),
        "the status rides the find line: {out}"
    );

    let (out2, _, _) = store.mlog(&["skill", "find", "photos"]);
    assert!(
        out2.contains("diary-photo"),
        "find by a description substring: {out2}"
    );

    let (out3, _, ok3) = store.mlog(&["skill", "find", "zzz-no-such"]);
    assert!(ok3);
    assert!(
        out3.contains("no skills match"),
        "an empty find says so: {out3}"
    );
}

// ── Case 3: approve → approved, logged; double/unknown refuse ────────

#[test]
fn n1067_approve_lifecycle_loud_refusals() {
    let store = Store::new();
    let src = make_pack(store.0.path(), "chat-reply", "reply templates", "body");
    let (_, err, ok) = store.mlog(&["skill", "add", src.to_str().unwrap()]);
    assert!(ok, "add must succeed; stderr: {err}");

    let (out, err2, ok2) = store.mlog(&["skill", "approve", "chat-reply", "--actor", "ana"]);
    assert!(ok2, "approve must succeed; stderr: {err2}");
    assert!(
        out.contains("approved: skill='chat-reply' actor='ana'"),
        "{out}"
    );
    let reg = store.registry_json();
    assert_eq!(reg["skills"]["chat-reply"]["status"], "approved");
    assert_eq!(reg["skills"]["chat-reply"]["approved_by"], "ana");

    // A second approve is a loud refusal (the decision would double-count).
    let (_, err3, ok3) = store.mlog(&["skill", "approve", "chat-reply", "--actor", "bob"]);
    assert!(!ok3, "double approve must refuse");
    assert!(err3.contains("SKILL_ALREADY_APPROVED"), "{err3}");

    // An unknown skill refuses with the named code.
    let (_, err4, ok4) = store.mlog(&["skill", "approve", "ghost", "--actor", "ana"]);
    assert!(!ok4);
    assert!(err4.contains("SKILL_UNKNOWN"), "{err4}");

    // The journal carries install + approve, in order.
    let reg = store.registry_json();
    let events = reg["events"].as_array().unwrap();
    let kinds: Vec<&str> = events.iter().map(|e| e["kind"].as_str().unwrap()).collect();
    assert_eq!(
        kinds,
        vec!["install", "approve"],
        "the journal is append-only"
    );
}

// ── Case 4: the approved-only gate — TW and VM ────────────────────────

#[test]
fn n1067_gate_approved_reads_pending_refuses_tw() {
    let _env = lock_env();
    let store = Store::new();
    let a = make_pack(
        store.0.path(),
        "approved-skill",
        "d",
        "APPROVED CONTENT MARKER",
    );
    let p = make_pack(
        store.0.path(),
        "pending-skill",
        "d",
        "PENDING CONTENT MARKER",
    );
    let (_, e1, ok1) = store.mlog(&["skill", "add", a.to_str().unwrap()]);
    assert!(ok1, "{e1}");
    let (_, e2, ok2) = store.mlog(&["skill", "add", p.to_str().unwrap()]);
    assert!(ok2, "{e2}");
    let (_, e3, ok3) = store.mlog(&["skill", "approve", "approved-skill", "--actor", "ana"]);
    assert!(ok3, "{e3}");
    set_registry_env(&store);

    let out = run_tw(&gate_program("approved-skill")).expect("the approved skill reads");
    assert!(
        out.contains("APPROVED CONTENT MARKER"),
        "the approved content enters the context: {out}"
    );

    let err = run_tw(&gate_program("pending-skill")).unwrap_err();
    assert!(
        err.contains("SKILL_NOT_APPROVED"),
        "a pending skill refuses the injection: {err}"
    );
    assert!(
        !err.contains("PENDING CONTENT MARKER"),
        "no content leaks in the refusal: {err}"
    );
}

#[test]
fn n1067_gate_approved_reads_pending_refuses_vm() {
    let _env = lock_env();
    let store = Store::new();
    let a = make_pack(store.0.path(), "approved-skill", "d", "VM APPROVED MARKER");
    let p = make_pack(store.0.path(), "pending-skill", "d", "VM PENDING MARKER");
    let (_, e1, ok1) = store.mlog(&["skill", "add", a.to_str().unwrap()]);
    assert!(ok1, "{e1}");
    let (_, e2, ok2) = store.mlog(&["skill", "add", p.to_str().unwrap()]);
    assert!(ok2, "{e2}");
    let (_, e3, ok3) = store.mlog(&["skill", "approve", "approved-skill", "--actor", "ana"]);
    assert!(ok3, "{e3}");
    set_registry_env(&store);

    let out = run_vm(&gate_program("approved-skill")).expect("VM reads the approved skill");
    assert!(out.contains("VM APPROVED MARKER"), "{out}");
    let err = run_vm(&gate_program("pending-skill")).unwrap_err();
    assert!(err.contains("SKILL_NOT_APPROVED"), "{err}");
    assert!(
        !err.contains("VM PENDING MARKER"),
        "no content leaks in the refusal: {err}"
    );
}

#[test]
fn n1067_gate_unknown_refuses_both_backends() {
    let _env = lock_env();
    let store = Store::new(); // an EMPTY registry
    set_registry_env(&store);
    let prog = gate_program("never-installed-skill");
    let e_tw = run_tw(&prog).unwrap_err();
    let e_vm = run_vm(&prog).unwrap_err();
    assert!(e_tw.contains("SKILL_UNKNOWN"), "{e_tw}");
    assert!(e_vm.contains("SKILL_UNKNOWN"), "{e_vm}");
    assert_eq!(
        e_tw, e_vm,
        "the refusal is byte-identical across the backends"
    );
}

// ── Case 5: the tamper case — divergence refuses and journals ─────────

#[test]
fn n1067_tamper_refuses_and_journals() {
    let _env = lock_env();
    let store = Store::new();
    let a = make_pack(store.0.path(), "tamper-me", "d", "original body");
    let (_, e1, ok1) = store.mlog(&["skill", "add", a.to_str().unwrap()]);
    assert!(ok1, "{e1}");
    let (_, e2, ok2) = store.mlog(&["skill", "approve", "tamper-me", "--actor", "ana"]);
    assert!(ok2, "{e2}");

    // Tamper AFTER the approval: the recorded sha256 diverges.
    fs::write(store.pack("tamper-me"), "INJECTED INSTRUCTIONS").unwrap();
    set_registry_env(&store);
    let err = run_tw(&gate_program("tamper-me")).unwrap_err();
    assert!(err.contains("SKILL_TAMPERED"), "{err}");

    // The tamper event landed in the journal.
    let reg = store.registry_json();
    let events = reg["events"].as_array().unwrap();
    assert!(
        events
            .iter()
            .any(|e| e["kind"] == "tamper" && e["skill"] == "tamper-me"),
        "the tamper event rides the journal: {events:?}"
    );
}

// ── The structural teeth: the deny vocabulary closes the bypass ───────

#[test]
fn n1067_direct_file_read_of_pack_denied() {
    let _env = lock_env();
    let store = Store::new();
    let a = make_pack(store.0.path(), "direct-read", "d", "SECRET BODY");
    let (_, e1, ok1) = store.mlog(&["skill", "add", a.to_str().unwrap()]);
    assert!(ok1, "{e1}");
    set_registry_env(&store);
    // LAYER 1 (static): a SENSITIVE-NAMED LITERAL path poisons the
    // read's result label (the №455 rule — a sensitive-named literal
    // yields the Secret label), so the flow output refuses the
    // non-public egress BEFORE any byte is read (the Category-A
    // confidentiality half). Status does not matter — the path itself
    // is out of the program's reach.
    let literal = r#"
pattern Peek(x: String) -> String {
  let f = read_file_tokens(".metalogos/skills/direct-read/SKILL.md")
  return to_string(json_get(f, "content"))
}
flow Main { input: String = "go" -> Peek -> output }
"#;
    let err = run_tw(literal).unwrap_err();
    assert!(
        err.contains("PII_EGRESS_OUTPUT"),
        "the literal pack path dies at the static egress gate: {err}"
    );
    // LAYER 2 (runtime): a path ASSEMBLED at runtime does not poison
    // statically, so the read itself reaches the ingest gate — and the
    // `.metalogos/**` deny vocabulary refuses it there (the №455
    // layer-1 matcher, symlink-proof, context-independent).
    let assembled = r#"
pattern Peek(x: String) -> String {
  let p = ".metalogos" + "/skills/direct-read/SKILL.md"
  let f = read_file_tokens(p)
  return to_string(json_get(f, "content"))
}
flow Main { input: String = "go" -> Peek -> output }
"#;
    let err2 = run_tw(assembled).unwrap_err();
    assert!(
        err2.to_lowercase().contains("sensitive"),
        "the assembled pack path dies on the deny vocabulary: {err2}"
    );
}

// ── The repo provenance: a cloned HEAD commit rides the record ────────

#[test]
fn n1067_repo_provenance_records_commit() {
    let store = Store::new();
    let repo = store.0.path().join("repo");
    fs::create_dir_all(&repo).unwrap();
    fs::write(
        repo.join("SKILL.md"),
        "---\nname: repo-skill\ndescription: from a git repo\n---\n\nbody\n",
    )
    .unwrap();
    for args in [
        vec!["init", "-q"],
        vec!["add", "."],
        vec![
            "-c",
            "user.email=t@t",
            "-c",
            "user.name=t",
            "commit",
            "-qm",
            "init",
        ],
    ] {
        let out = Command::new("git")
            .args(args.clone())
            .current_dir(&repo)
            .output()
            .expect("git must be available");
        assert!(
            out.status.success(),
            "git {:?} failed: {}",
            args,
            String::from_utf8_lossy(&out.stderr)
        );
    }
    let url = format!("file://{}", repo.display());
    let (_, err, ok) = store.mlog(&["skill", "add", &url]);
    assert!(ok, "repo add must succeed; stderr: {err}");

    let reg = store.registry_json();
    assert_eq!(reg["skills"]["repo-skill"]["provenance"]["kind"], "repo");
    let commit = reg["skills"]["repo-skill"]["provenance"]["commit"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(commit.len(), 40, "the HEAD commit is recorded: {commit}");
    assert!(out_contains_only_hex(&commit), "a hex commit: {commit}");
}

fn out_contains_only_hex(s: &str) -> bool {
    s.chars().all(|c| c.is_ascii_hexdigit())
}

// ── rm removes the pack + the record, the journal entry stays ─────────

#[test]
fn n1067_rm_removes_pack_record_not_journal() {
    let store = Store::new();
    let src = make_pack(store.0.path(), "short-lived", "d", "body");
    let (_, e1, ok1) = store.mlog(&["skill", "add", src.to_str().unwrap()]);
    assert!(ok1, "{e1}");
    let (out2, e2, ok2) = store.mlog(&["skill", "rm", "short-lived"]);
    assert!(ok2, "{e2}");
    assert!(out2.contains("removed"), "{out2}");

    let (_, _, ok3) = store.mlog(&["skill", "list"]);
    assert!(ok3);
    let reg = store.registry_json();
    assert!(
        reg["skills"].as_object().unwrap().is_empty(),
        "the record is gone"
    );
    assert!(!store.pack("short-lived").exists(), "the pack dir is gone");
    let kinds: Vec<&str> = reg["events"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["kind"].as_str().unwrap())
        .collect();
    assert_eq!(
        kinds,
        vec!["install", "remove"],
        "the journal keeps the history"
    );
}

// ── The name rides filesystem paths — traversal refuses ───────────────

#[test]
fn n1067_bad_name_refused() {
    let store = Store::new();
    let src = make_pack(store.0.path(), "evil-name", "d", "body");
    // Rewrite the frontmatter name to a path-traversal form.
    fs::write(
        src.join("SKILL.md"),
        "---\nname: ../evil\ndescription: d\n---\n\nbody\n",
    )
    .unwrap();
    let (_, err, ok) = store.mlog(&["skill", "add", src.to_str().unwrap()]);
    assert!(!ok, "a traversal name must refuse");
    assert!(err.contains("SKILL_BAD_NAME"), "{err}");
}

// ── The MCP channel stamps `mcp` (the library seam both faces share) ──

#[test]
fn n1067_mcp_channel_stamped() {
    let _env = lock_env();
    let store = Store::new();
    set_registry_env(&store);
    let src = make_pack(store.0.path(), "mcp-skill", "d", "body");
    let (record, _) = metalogos::skills::skill_add(src.to_str().unwrap(), "mcp")
        .expect("the library add must succeed");
    assert_eq!(record.channel, "mcp");
    assert_eq!(record.status, "pending");
    let reg = store.registry_json();
    assert_eq!(reg["skills"]["mcp-skill"]["channel"], "mcp");
}

// ── The red-team negatives (the independent pass of 09.12: RT-1, RT-2) ─

/// RT-1: a host-placed symlink must never become a second door. The
/// №455 resolved-path re-check now carries the `.metalogos` directory
/// form (the io.rs fix) — the pack bytes stay unreachable through an
/// ordinary `read_file` over a link. The probe runs as a CHILD process
/// with the workspace as cwd (in-language paths are relative-in-cwd;
/// a process-global chdir would race the parallel tests). The DEFAULT
/// store layout is used (cwd/.metalogos) so the RESOLVED path actually
/// carries the directory component — the env override is removed from
/// every child under the shared env lock.
#[test]
#[cfg(unix)]
fn n1067_rt1_symlink_reach_refused() {
    let _env = lock_env();
    let ws = TempDir::new().expect("the workspace");
    let root = ws.path();
    let src = root.join("pack-src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("SKILL.md"),
        "---\nname: alpha\ndescription: d\n---\n\n# Alpha\nSYMLINK REACH BODY\n",
    )
    .unwrap();
    let run_in_ws = |args: &[&str]| {
        Command::new(mlog_bin())
            .args(args)
            .current_dir(root)
            .env_remove("METALOGOS_SKILL_REGISTRY")
            .output()
            .expect("failed to spawn mlog")
    };
    let out = run_in_ws(&["skill", "add", src.to_str().unwrap()]);
    assert!(
        out.status.success(),
        "add must succeed: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    // The default layout: <ws>/.metalogos/skills/alpha/SKILL.md.
    let pack = root
        .join(".metalogos")
        .join("skills")
        .join("alpha")
        .join("SKILL.md");
    assert!(pack.exists(), "the pack landed in the default layout");
    let link = root.join("link.md");
    std::os::unix::fs::symlink(&pack, &link).expect("the symlink");
    fs::write(
        root.join("p_rt1.mlog"),
        r#"
pattern Peek(x: String) -> String {
  return read_file("link.md")
}
flow Main { input: String = "go" -> Peek -> output<public, untrusted> }
"#,
    )
    .unwrap();
    let out = run_in_ws(&["run", "p_rt1.mlog"]);
    assert!(!out.status.success(), "the symlink read must refuse");
    let err = String::from_utf8_lossy(&out.stderr);
    assert!(
        err.contains("SANDBOX_SENSITIVE_PATH") && err.contains(".metalogos"),
        "the resolved re-check must name the .metalogos arm: {err}"
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        !stdout.contains("SYMLINK REACH BODY"),
        "no pack content may leak: {stdout}"
    );
}

/// RT-2: the in-language door answers the traversal name with the SAME
/// named code as the CLI verbs ([SKILL_BAD_NAME]) — one vocabulary,
/// byte-identical across the backends.
#[test]
fn n1067_rt2_skill_read_bad_name_code() {
    let _env = lock_env();
    let store = Store::new();
    set_registry_env(&store);
    let prog = gate_program("../alpha");
    let e_tw = run_tw(&prog).unwrap_err();
    let e_vm = run_vm(&prog).unwrap_err();
    assert!(e_tw.contains("SKILL_BAD_NAME"), "{e_tw}");
    assert!(e_vm.contains("SKILL_BAD_NAME"), "{e_vm}");
    assert_eq!(
        e_tw, e_vm,
        "the refusal is byte-identical across the backends"
    );
}
