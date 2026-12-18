// ── tests/naryad_1119_sealed_holdout.rs ──────────────────────────────
// Naryad №1119 (issue #2330, P2, [security][io][feature]; the RSI-1
// wave «Субстрат», ADR-0240 §3): the SEALED HOLDOUT — seal as a
// compile-time capability.
//
// The contracts pinned here:
// 1. THE SEAL FACTS: the immutable path set installs explicitly (the
//    gate-declaration harvest is №1126 — the syntax is NOT invented
//    here, the naryad boundary); the lookups are O(1) set hits; the
//    install of an unresolvable path refuses loudly (fail-closed).
// 2. THE LOADED STRING CARRIES THE RESERVED `sealed` WORD (the №1032
//    fourth dimension — NO new label axis): a read from under the
//    seal LOADS, and the value refuses the gated sinks with the word
//    in the message — on BOTH lanes byte-identically (the static walk
//    twin + the `runtime_user_clearance` runtime twin; the №1059
//    reserved-word posture, but with NO release row: the seal is the
//    evaluator's capability). The pin sink is `ws_send` — the
//    conf-only clearance family (№1035, kind "ws"): the fixed gate
//    stays silent on `public, untrusted, user(sealed)`, so the
//    reserved-word verdict is the observable refusal (at the
//    integrity-gated kinds — output/memory/file — the fixed
//    `untrusted-egress` class fires first: one finding per site, the
//    same posture the №1059 branch runs; the content never reaches
//    the store either way).
// 3. THE `_or` SYMMETRY (№507, the RED-then-GREEN leg): on main the
//    `read_file_or` twin had NO label arm at all — a sealed read
//    through the twin carried no word and sailed to the sink. The
//    naryad moves the twin INTO the same arms; the refusal texts are
//    byte-identical between `read_file` and `read_file_or`.
// 4. THE WRITE REFUSAL: a write INTO a sealed path refuses loudly
//    `[RSI_HOLDOUT_SEALED]` at the ONE shared resolution
//    (`sandbox_path_ex`) — byte-identical on both lanes by
//    construction; an already-stamped refusal keeps its code through
//    the facade mapping.
// 5. THE NO-RELEASE PIN: even a program that DECLARES `label sealed`
//    and writes the explicit `requires sealed` row cannot un-seal —
//    the static branch ignores the row (the runtime twin refuses
//    unconditionally).
// 6. THE CONTAINER PIN: the value has NO legal program route out —
//    the unannotated terminator refuses, the DISPLAY-idiom annotation
//    (`-> output<public, untrusted, user(sealed)>`) does NOT waive
//    the word (it names the vocabulary, never a release); the
//    compute-and-drop use (no sink, no decision) stays legal.
// 7. THE NO-DRIFT FLOOR: with no seal installed (the absent slot) or
//    an unsealed path, the reads behave exactly as before — the
//    golden posture (the absent-state is "no seal", never "seal
//    everything").
// 8. THE E1 MICRO-MEASUREMENT: the lookup rides the open's syscall
//    noise — the numbers print here (the naryad report carries them).

// Naryad #475's fs_gate ratchet targets PRODUCTION I/O paths; this
// test exercises the REAL filesystem for its fixtures by design (the
// seal is a path capability — the fixtures ARE the holdout files) —
// the scoped allow mirrors the naryad_481/465/507 test posture.
#![allow(clippy::disallowed_methods)]

use std::path::Path;
use std::sync::Mutex;

/// The process-ambient facts (the seal slot, the USER_POLICY matrix,
/// the cwd) are process-global — the tests of this file serialize on
/// this lock (the №1036 serial discipline).
static SERIAL: Mutex<()> = Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

/// A temp sandbox as the process cwd (the seal canonicalization is
/// cwd-relative; restored even on panic — the №507 posture).
struct SandboxDir(&'static str);
impl SandboxDir {
    fn enter(name: &'static str) -> Self {
        let dir = std::env::temp_dir().join(format!("mlog_n1119_{}_{}", name, std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let prev = std::env::current_dir().unwrap();
        std::env::set_current_dir(&dir).unwrap();
        PREV.with(|p| *p.borrow_mut() = Some(prev));
        SandboxDir(name)
    }
}
impl Drop for SandboxDir {
    fn drop(&mut self) {
        PREV.with(|p| {
            if let Some(prev) = p.borrow_mut().take() {
                std::env::set_current_dir(prev).unwrap();
            }
            let dir =
                std::env::temp_dir().join(format!("mlog_n1119_{}_{}", self.0, std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
        });
    }
}
thread_local! {
    static PREV: std::cell::RefCell<Option<std::path::PathBuf>> =
        const { std::cell::RefCell::new(None) };
}

fn parse_decls(source: &str) -> Vec<metalogos::ast::Declaration> {
    metalogos::parser::parse(source).expect("parse")
}

fn tw_out(source: &str) -> Result<String, String> {
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp
        .run(parse_decls(source))
        .map(|o| o.unwrap_or_default().trim_end().to_string())
}

fn vm_out(source: &str) -> Result<String, String> {
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(parse_decls(source))?;
    metalogos::run_bytecode(program).map(|o| o.unwrap_or_default().trim_end().to_string())
}

/// The compile gate: the static semantic check (the mlog check entry).
fn static_check(source: &str) -> Result<(), String> {
    let result = metalogos::check_program(source)?;
    if result.errors.is_empty() {
        Ok(())
    } else {
        Err(result
            .errors
            .iter()
            .map(|e| e.message.clone())
            .collect::<Vec<_>>()
            .join("\n"))
    }
}

/// The №952 harness form: the static gate OFF, the runtime value-label
/// lane stays ON — the runtime refusals are observable on programs the
/// static lane refuses.
fn seed_gate_off() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
}

fn unset_gate_off() {
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

/// The empty-slot reset — the head of EVERY test (the slot is
/// process-ambient; the previous test's seal must never leak).
fn reset_slot() {
    metalogos::seal_set::install_seal_paths(&[]).expect("the slot resets");
}

/// The seal fixture: eval/holdout.tsv written + sealed (the holdout is
/// written BEFORE the seal — the install canonicalizes existing paths,
/// the fail-closed contract).
fn seal_holdout() {
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\nprompt\treject\n").unwrap();
    metalogos::seal_set::install_seal_paths(&["eval/holdout.tsv".to_string()])
        .expect("the holdout seal installs");
}

fn body_program(read_expr: &str) -> String {
    format!(
        r#"pattern Body(_t: String) -> String {{
  let h = {read_expr}
  ws_send(h)
  return "done"
}}
flow Main {{ input: String = "x" -> Body -> output }}
"#
    )
}

// ── 1. the loaded string refuses the public log sink — both lanes ───
#[test]
fn n1119_sealed_read_refuses_the_public_sink() {
    let _serial = serial();
    let _sb = SandboxDir::enter("sink");
    seal_holdout();
    let src = body_program(r#"read_file("eval/holdout.tsv")"#);

    // The static twin: the compile refusal names the [CLEARANCE]
    // verdict and the `sealed` word (the fixed log gate is conf-only —
    // silent here, the reserved-word verdict is THE refusal).
    let err = static_check(&src).expect_err("the sealed content refuses the ws sink");
    assert!(
        err.contains("[CLEARANCE]") && err.contains("sealed") && err.contains("ws_send"),
        "the static refusal names the verdict, the word, the sink: {err}"
    );

    // The runtime twins: the static gate off, both lanes refuse before
    // the builtin runs — the SAME verdict class, the SAME word.
    seed_gate_off();
    let tw = tw_out(&src);
    let vm = vm_out(&src);
    unset_gate_off();
    let tw_err = tw.expect_err("the TW runtime twin refuses");
    let vm_err = vm.expect_err("the VM runtime twin refuses");
    for e in [&tw_err, &vm_err] {
        assert!(
            e.contains("[CLEARANCE]") && e.contains("user(sealed)") && e.contains("ws_send"),
            "the runtime refusal names the verdict, the word, the sink: {e}"
        );
    }
    assert_eq!(tw_err, vm_err, "the lanes issue the byte-identical verdict");
}

// ── 2. the `_or` twin is symmetric (the RED-then-GREEN leg) ──────────
#[test]
fn n1119_read_file_or_twin_is_symmetric() {
    let _serial = serial();
    let _sb = SandboxDir::enter("ortwin");
    seal_holdout();

    // (a) the SYMMETRY: the explicit-silence twin labels exactly like
    // the base read — the refusals are byte-identical (on main the
    // twin had no label arm: the sealed content sailed through).
    let base = body_program(r#"read_file("eval/holdout.tsv")"#);
    let twin = body_program(r#"read_file_or("eval/holdout.tsv", "fallback-1119")"#);
    seed_gate_off();
    let tw_base = tw_out(&base).expect_err("the base read refuses");
    let tw_twin = tw_out(&twin).expect_err("the _or twin refuses symmetrically");
    let vm_twin = vm_out(&twin).expect_err("the VM twin refuses");
    unset_gate_off();
    assert_eq!(
        tw_base, tw_twin,
        "the _or twin's verdict is byte-identical to the base read's"
    );
    assert!(
        vm_twin.contains("[CLEARANCE]") && vm_twin.contains("user(sealed)"),
        "the VM twin carries the same word: {vm_twin}"
    );

    // (b) the DEFAULT is not under seal: the fallback value flows (the
    // missing file never loaded from under the seal — the canonical
    // leg of the lookup answers false on a missing path). The flow
    // output is annotated with the №967 idiom (public, untrusted) —
    // the pre-№1119 display form.
    let missing = r#"pattern Body(_t: String) -> String {
  let h = read_file_or("eval/no_such_1119.tsv", "fallback-1119")
  return h
}
flow Main { input: String = "x" -> Body -> output<public, untrusted> }
"#;
    seed_gate_off();
    let tw_ok = tw_out(missing).expect("the default flows");
    let vm_ok = vm_out(missing).expect("the default flows on VM");
    unset_gate_off();
    assert_eq!(tw_ok, "fallback-1119", "the TW default flows: {tw_ok}");
    assert_eq!(vm_ok, "fallback-1119", "the VM default flows: {vm_ok}");
}

// ── 3. the sealed content never reaches MEMORY and TRAINING ─────────
// At the integrity-gated kinds (memory/file) the FIXED
// `untrusted-egress` class fires first — one finding per site, the
// same posture the №1059 branch runs. The pin: the refusal EXISTS on
// both lanes (the store never receives the value); the word-message
// leg lives at the conf-only sinks (leg 1).
#[test]
fn n1119_sealed_content_refuses_memory_and_training() {
    let _serial = serial();
    let _sb = SandboxDir::enter("memtrain");
    seal_holdout();

    let mem = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  kv_set("n1119_leak", h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let err = static_check(mem).expect_err("the sealed content refuses the memory store");
    assert!(
        err.contains("kv_set"),
        "the memory refusal names the sink: {err}"
    );

    let train = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  learn_preference("n1119_user", "style", h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let err = static_check(train).expect_err("the sealed content refuses the training persist");
    assert!(
        err.contains("learn_preference"),
        "the training refusal names the sink: {err}"
    );

    // The runtime twins: the static gate off, the stores never run.
    seed_gate_off();
    let tw = tw_out(mem);
    let vm = vm_out(mem);
    unset_gate_off();
    assert!(tw.is_err(), "the TW runtime refuses the memory write");
    assert!(vm.is_err(), "the VM runtime refuses the memory write");
}

// ── 4. the write INTO the sealed path refuses at the shared seam ────
#[test]
fn n1119_write_into_sealed_path_refuses() {
    let _serial = serial();
    let _sb = SandboxDir::enter("write");
    seal_holdout();

    // A public literal content: the ONLY refusal possible is the
    // sealed TARGET — the shared `sandbox_path_ex` resolution, the
    // same string on both lanes by construction.
    let src = r#"pattern Body(_t: String) -> String {
  write_file("eval/holdout.tsv", "tamper-1119")
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    seed_gate_off();
    let tw = tw_out(src);
    let vm = vm_out(src);
    unset_gate_off();
    let tw_err = tw.expect_err("the TW write refuses");
    let vm_err = vm.expect_err("the VM write refuses");
    for e in [&tw_err, &vm_err] {
        assert!(
            e.contains("[RSI_HOLDOUT_SEALED]") && e.contains("eval/holdout.tsv"),
            "the write refusal carries the code and the path: {e}"
        );
    }
    assert_eq!(
        tw_err, vm_err,
        "the write refusal is byte-identical (the ONE shared impl)"
    );

    // The tamper never happened: the holdout bytes are intact.
    let bytes = std::fs::read("eval/holdout.tsv").unwrap();
    assert!(
        !bytes.windows(11).any(|w| w == b"tamper-1119"),
        "the holdout content is untouched"
    );

    // An UNSEALED write target keeps its contract (the same program
    // shape against a non-sealed name).
    let ok = r#"pattern Body(_t: String) -> String {
  write_file("out_1119.txt", "fine")
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    seed_gate_off();
    let tw_ok = tw_out(ok).expect("the unsealed write runs");
    let vm_ok = vm_out(ok).expect("the unsealed write runs on VM");
    unset_gate_off();
    assert_eq!(tw_ok, "done");
    assert_eq!(vm_ok, "done");
}

// ── 5. the symlink alias is sealed (the canonical leg) ──────────────
// The canonicalization leg rides POSIX symlinks — the Windows runner
// skips it (junctions are a different alias shape; the canonical leg
// itself is OS-shared, the test fixes the POSIX fixture).
#[test]
#[cfg(unix)]
fn n1119_symlink_alias_is_sealed() {
    let _serial = serial();
    let _sb = SandboxDir::enter("symlink");
    seal_holdout();
    #[allow(clippy::disallowed_methods)]
    std::os::unix::fs::symlink("eval/holdout.tsv", "data_1119.tsv").unwrap();

    let src = body_program(r#"read_file("data_1119.tsv")"#);
    let err = static_check(&src).expect_err("the alias read refuses");
    assert!(
        err.contains("[CLEARANCE]") && err.contains("sealed"),
        "the alias refusal carries the word: {err}"
    );
    seed_gate_off();
    let tw = tw_out(&src);
    let vm = vm_out(&src);
    unset_gate_off();
    assert!(tw.expect_err("TW alias twin").contains("[CLEARANCE]"));
    assert!(vm.expect_err("VM alias twin").contains("[CLEARANCE]"));
}

// ── 6. the no-release pin: even the explicit row cannot un-seal ─────
#[test]
fn n1119_no_release_row_exists() {
    let _serial = serial();
    let _sb = SandboxDir::enter("norel");
    seal_holdout();

    // Unlike `internal` (№1059), a program row is vocabulary, not a
    // release: the declared label + the explicit `requires sealed`
    // row still refuse — the static branch ignores the row and the
    // runtime twin refuses unconditionally.
    let src = r#"label sealed
policy {
  sink ws_send requires sealed;
}
pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  ws_send(h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let err = static_check(src).expect_err("the explicit row does NOT release the seal");
    assert!(
        err.contains("[CLEARANCE]") && err.contains("sealed"),
        "the no-release refusal carries the word: {err}"
    );
}

// ── 7. the container pin: NO legal program route carries the word ───
#[test]
fn n1119_no_route_carries_the_word_out() {
    let _serial = serial();
    let _sb = SandboxDir::enter("container");
    seal_holdout();

    // (a) the unannotated terminator: refused (the fixed print
    // clearance + the reserved word).
    let unannotated = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  return h
}
flow Main { input: String = "x" -> Body -> output }
"#;
    let err = static_check(unannotated).expect_err("the raw return refuses");
    assert!(
        err.contains("sealed") || err.contains("untrusted-egress") || err.contains("[CLEARANCE]"),
        "the terminator refusal: {err}"
    );

    // (b) the DISPLAY-idiom annotation does NOT waive the word (it
    // names the vocabulary, never a release — the seal is the
    // evaluator's capability; the branch fires on the annotated
    // terminator exactly as on the unannotated one). The annotation
    // parses against the DECLARED vocabulary (`label sealed`) — the
    // vocabulary exists, the release does not.
    let annotated = r#"label sealed
pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  return h
}
flow Main { input: String = "x" -> Body -> output<public, untrusted, sealed> }
"#;
    let err =
        static_check(annotated).expect_err("the display annotation does NOT release the seal");
    assert!(
        err.contains("[CLEARANCE]") && err.contains("sealed"),
        "the annotated-terminator refusal carries the word: {err}"
    );

    // (c) the compute-and-drop use stays legal (no sink, no decision):
    // the load itself is not a refusal — the matrix refuses the
    // SURFACES, not the read.
    let drop = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  let _n = len(h)
  return "done"
}
flow Main { input: String = "x" -> Body -> output }
"#;
    static_check(drop).expect("the compute-and-drop form compiles clean");
    let tw = tw_out(drop).expect("the compute-and-drop form runs on TW");
    let vm = vm_out(drop).expect("the compute-and-drop form runs on VM");
    assert_eq!(tw, "done");
    assert_eq!(vm, "done");
}

// ── 8. the NO-DRIFT floor: an unsealed surface behaves as before ────
#[test]
fn n1119_unsealed_surface_unaffected() {
    let _serial = serial();
    let _sb = SandboxDir::enter("nodrift");
    reset_slot();

    // (a) the absent slot: no seal installed — every read is exactly
    // the pre-№1119 behavior (the absent-state is "no seal", never
    // "seal everything"). The №967 display idiom (public, untrusted)
    // is the pre-existing legal form of an untrusted read.
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();
    let src = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  return h
}
flow Main { input: String = "x" -> Body -> output<public, untrusted> }
"#;
    let tw = tw_out(src).expect("the absent slot leaves the read clean");
    assert_eq!(
        tw, "prompt\tadmit",
        "the content rides the annotated display"
    );
    let vm = vm_out(src).expect("the absent slot leaves the read clean on VM");
    assert_eq!(vm, "prompt\tadmit");

    // (b) a seal for ANOTHER path: this path stays unsealed — the
    // same program still runs.
    std::fs::write("other_1119.tsv", "plain notes").unwrap();
    metalogos::seal_set::install_seal_paths(&["other_1119.tsv".to_string()])
        .expect("the other-path seal installs");
    let sealed_src = body_program(r#"read_file("other_1119.tsv")"#);
    let err = static_check(&sealed_src).expect_err("the sealed other-path refuses");
    assert!(err.contains("sealed"), "the other-path refusal: {err}");
    let holdout_src = r#"pattern Body(_t: String) -> String {
  let h = read_file("eval/holdout.tsv")
  return h
}
flow Main { input: String = "x" -> Body -> output<public, untrusted> }
"#;
    static_check(holdout_src).expect("the unsealed path reads clean under a foreign seal");
    let tw2 = tw_out(holdout_src).expect("the unsealed read runs");
    assert_eq!(tw2, "prompt\tadmit");
    reset_slot();
}

// ── 9. the E1 micro-measurement: the lookup rides the syscall noise ──
// The directive: O(1) per OPEN, not per byte; the open is
// syscall-bound, the lookup drowns in the noise. The numbers print
// here; the assertions pin CORRECTNESS only (timings are not
// assertions — the CI machine variance would flake them).
#[test]
fn n1119_e1_lookup_rides_the_syscall_noise() {
    let _serial = serial();
    let _sb = SandboxDir::enter("e1");
    reset_slot();
    std::fs::create_dir_all("eval").unwrap();
    std::fs::write("eval/holdout.tsv", "prompt\tadmit\n").unwrap();
    std::fs::write("plain_1119.tsv", "notes").unwrap();

    const N: u32 = 20_000;

    // (a) the absent slot — the pre-№1119 shape: an instant miss, no
    // syscall at all.
    metalogos::seal_set::install_seal_paths(&[]).unwrap();
    let t0 = std::time::Instant::now();
    let mut hits = 0u32;
    for _ in 0..N {
        if metalogos::seal_set::seal_hit_raw("eval/holdout.tsv") {
            hits += 1;
        }
    }
    let absent = t0.elapsed();
    assert_eq!(hits, 0, "the absent slot never hits");

    // (b) the installed seal, a MISS path (the common case: every
    // non-sealed read pays the raw-miss + the canonicalize).
    metalogos::seal_set::install_seal_paths(&["eval/holdout.tsv".to_string()]).unwrap();
    let t0 = std::time::Instant::now();
    let mut misses = 0u32;
    for _ in 0..N {
        if metalogos::seal_set::seal_hit_raw("plain_1119.tsv") {
            misses += 1;
        }
    }
    let miss = t0.elapsed();
    assert_eq!(misses, 0, "the unsealed path never hits");

    // (c) the installed seal, a HIT path (the raw fast leg — no
    // syscall at all).
    let t0 = std::time::Instant::now();
    let mut hits2 = 0u32;
    for _ in 0..N {
        if metalogos::seal_set::seal_hit_raw("eval/holdout.tsv") {
            hits2 += 1;
        }
    }
    let hit = t0.elapsed();
    assert_eq!(hits2, N, "the raw form hits on every call");

    // (d) the scale reference: one bare canonicalize per iteration
    // (the syscall the miss leg adds).
    let base = std::env::current_dir().unwrap();
    let t0 = std::time::Instant::now();
    for _ in 0..N {
        let _ = base.join("plain_1119.tsv").canonicalize();
    }
    let canon = t0.elapsed();

    let ns = |d: std::time::Duration| d.as_nanos() / u128::from(N);
    eprintln!(
        "E1 (№1119): per-lookup ns — absent-slot={} sealed-miss={} sealed-hit(raw)={} bare-canonicalize={}",
        ns(absent),
        ns(miss),
        ns(hit),
        ns(canon)
    );
    eprintln!(
        "E1 context: a read_file of the same file costs several syscalls (open/fstat/read/close) — the sealed-miss delta is ONE canonicalize, the same syscall class (the numbers above pin the shape; the absolute values are machine-relative)."
    );
    reset_slot();
}
