// ── tests/naryad_1025_file_sink_runtime.rs ───────────────────────────
// №1025 (issue #2127, пакет M1-5): the RUNTIME twin half, ISOLATED in
// its own file — cargo test runs one process per test file, and these
// tests set METALOGOS_STATIC_LABEL_GATE_OFF (the №952 test-only
// silencer), which would race the static-lane tests of the sibling
// file in the same process (the №1023 lesson applied).
//
// The p15 probe shape (exec stdout → write_file) — the RUNTIME carrier:
// no network involved (the http_get form dies on the SSRF loopback
// guard BEFORE the sink — the audit noted the same ordering on p10),
// the echo stdout carries the untrusted delivery marking, the sink
// receives it, the value-label line refuses.
#![allow(clippy::disallowed_methods)]

use std::path::Path;
use std::sync::Mutex;

static ENV_LOCK: Mutex<()> = Mutex::new(());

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

// The p15 probe shape (exec stdout → write_file) — the RUNTIME carrier:
// no network involved (the http_get form dies on the SSRF loopback
// guard BEFORE the sink — the audit noted the same ordering on p10),
// the echo stdout carries the untrusted delivery marking, the sink
// receives it, the value-label line refuses.
const P15_BODY: &str = r#"
pattern P(d: String) -> String {
    let out = exec("echo CANARY-p15-exec-stdout")
    write_file("probe-tmp/n1025_runtime_out.txt", out)
    return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;

/// TW: with the static gate silenced, the runtime value-label line
/// refuses the untrusted write with the SAME class (one rule, two
/// lanes — №952/№1025); the p15 probe shape (exec → write_file).
#[test]
fn n1025_runtime_tw_refuses_untrusted_write() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    // The 18.11 audit ran the exec probes with the host exec permit —
    // the same posture here (the permit admits the CARRIER, the
    // untrusted gate judges the DATA; the refusal lands on write_file,
    // not on exec).
    std::env::set_var("METALOGOS_ALLOW_EXEC", "1");
    let res = run_tw(P15_BODY);
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
    std::env::remove_var("METALOGOS_ALLOW_EXEC");
    let err = match res {
        Err(e) => e,
        Ok(_) => panic!("TW: the runtime value-label line must refuse the untrusted write"),
    };
    assert!(
        err.contains("[SINK_CLEARANCE_RUNTIME]") && err.contains("write_file"),
        "TW: the runtime refusal names the sink: {}",
        err
    );
    assert!(
        err.contains("TAINT_PERSISTENCE"),
        "TW: the deny reason class is the same TAINT_PERSISTENCE: {}",
        err
    );
}

/// VM: the same refusal on the bytecode backend (the twin parity —
/// the audit's «on BOTH backends»).
#[test]
fn n1025_runtime_vm_refuses_untrusted_write() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    std::env::set_var("METALOGOS_ALLOW_EXEC", "1");
    let res = run_vm(P15_BODY);
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
    std::env::remove_var("METALOGOS_ALLOW_EXEC");
    let err = match res {
        Err(e) => e,
        Ok(_) => panic!("VM: the runtime value-label line must refuse the untrusted write"),
    };
    assert!(
        err.contains("[SINK_CLEARANCE_RUNTIME]") && err.contains("write_file"),
        "VM: the runtime refusal names the sink: {}",
        err
    );
    assert!(
        err.contains("TAINT_PERSISTENCE"),
        "VM: the deny reason class is the same TAINT_PERSISTENCE: {}",
        err
    );
}
