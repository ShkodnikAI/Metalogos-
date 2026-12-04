// ── tests/naryad_1026_exec_return_strict_runtime.rs ──────────────────
// №1026 (issue #2128): the RUNTIME dedup pins, ISOLATED in their own
// file — the audit recorded the exec-return gap on BOTH backends; №978
// (fed08665) closes it on BOTH. These tests pin the runtime twin:
// with the static gate silenced (METALOGOS_STATIC_LABEL_GATE_OFF —
// the №952 test-only silencer) and the host exec permit (the audit's
// probe posture), the exec-return write refuses on TW and VM alike
// with the durable-store class (the №1025 file gate consumes the
// №978 source), and the arg-side class rides the same runtime line.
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

const EXEC_FILE_BODY: &str = r#"
pattern P(d: String) -> String {
    let raw = exec("echo CANARY-n1026")
    write_file("probe-tmp/n1026_runtime_out.txt", raw)
    return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;

#[test]
fn n1026_runtime_exec_return_refuses_file_both_lanes() {
    let _g = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::fs::create_dir_all("probe-tmp").unwrap();
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    std::env::set_var("METALOGOS_ALLOW_EXEC", "1");
    let res_tw = run_tw(EXEC_FILE_BODY);
    let res_vm = run_vm(EXEC_FILE_BODY);
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
    std::env::remove_var("METALOGOS_ALLOW_EXEC");
    for (lane, res) in [("TW", res_tw), ("VM", res_vm)] {
        let err = match res {
            Err(e) => e,
            Ok(_) => panic!(
                "{lane}: the exec return must refuse at the value-label line (№978, both backends)"
            ),
        };
        assert!(
            err.contains("write_file"),
            "{lane}: the refusal names the sink: {}",
            err
        );
        assert!(
            err.contains("TAINT_PERSISTENCE"),
            "{lane}: the deny reason class is the durable-store class: {}",
            err
        );
    }
}
