// ── Naryad №1056 (red-team, issue #2204): the runtime twin of the
// top-level CONTENT gate. SEPARATE PROCESS from
// naryad_1056_positions.rs — the env flag below is per-process, so the
// runtime pins must not share a file with the static ones (the №1055
// split). The runtime gates refused the top-level DROP even before the
// check-layer fix; the pair keeps that refusal pinned on both backends.

use std::path::Path;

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

fn seed_static_off() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
}

fn entity_probe(call: &str) -> String {
    format!(
        r#"
db {{ url: "sqlite::memory:" }}

entity a: String = {}

flow Main {{
  input: String = "x" -> output
}}
"#,
        call
    )
}

#[test]
fn n1056_runtime_entity_drop_refuses_both_backends() {
    seed_static_off();
    let src = entity_probe("db_execute(\"DROP TABLE users\")");
    let tw_err = run_tw(&src).expect_err("p17: the runtime must refuse the entity DROP");
    assert!(
        tw_err.contains("IRREVERSIBLE"),
        "TW: expected the runtime CONTENT refusal, got: {}",
        tw_err
    );
    let vm_err = run_vm(&src).expect_err("p17: the runtime must refuse the entity DROP");
    assert!(
        vm_err.contains("IRREVERSIBLE"),
        "VM: expected the runtime CONTENT refusal, got: {}",
        vm_err
    );
}
