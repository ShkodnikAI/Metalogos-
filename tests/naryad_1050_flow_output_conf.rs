// ── Naryad №1050 (АУД-2, gh#2191 — the external audit F-2, 04.12): the
// runtime conf-label gate on the flow output terminator (both backends).
//
// The static lane refuses env → `-> output` with [PII_EGRESS_OUTPUT]
// (the unannotated terminator answers to the REAL print sink's
// clearance). №1033 pinned the VARIANT floor at runtime (the
// Secret-typed output refuses), but the plain-String edge label never
// reached the terminator: with the static gate off the audit probe
// printed the secret verbatim, rc=0. This file pins the runtime second
// line — the effective output label (the chained edge label joined with
// the value's variant floor) runs the SAME `semantic::clearance_failure`
// the static terminator twin runs: «one rule, two lanes».
//
// MUTATION CONTRACTS (the «сделано, когда» pins):
// - TW: remove the `.join(&self.flow_current_label)` at the flow.rs
//   terminator and probe-a goes green-to-red — the source's edge label
//   is the only runtime fact catching the env shape.
// - VM: remove the `runtime_sink_check` at the FlowPipeline capture
//   (vm.rs, the №1050 block) and probe-a goes green-to-red.
// - control: a public literal output stays green on both backends — the
//   gate must not degrade the ordinary flow (the m1_hello shape).

use std::path::Path;

/// Execute via the tree-walking interpreter DIRECTLY (the №952 form —
/// bypassing the run_program wrapper's static Category-A gate) so the
/// refusal the test observes is the RUNTIME label line.
fn run_tw(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(declarations)
}

/// Execute via bytecode VM.
fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The audit PoC convention (SP=TOPSECRET123; the test-only static-off
/// flag rides along, the №952 seed form).
fn seed_env() {
    std::env::set_var("SP", "TOPSECRET123");
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
}

fn assert_probe_refusal(backend: &str, err: &str) {
    assert!(
        err.contains("[SINK_CLEARANCE_RUNTIME]"),
        "{}: expected the runtime sink-clearance refusal, got: {}",
        backend,
        err
    );
}

// ── probe A (the audit F-2 shape): the env source IS the flow output —
// the plain String carries the private edge label, the variant floor
// alone never saw it. Source form per the b02 shape (№952 header).
const PROBE_A: &str = r#"
flow Main { input: String = env("SP") -> output }
"#;

#[test]
fn probe_a_env_source_to_output_tw_refuses_at_runtime() {
    seed_env();
    if let Err(e) = run_tw(PROBE_A) {
        assert_probe_refusal("TW/probe-a", &e);
    } else {
        panic!("TW/probe-a: the audit F-2 leak executed — the env secret printed");
    }
}

#[test]
fn probe_a_env_source_to_output_vm_refuses_at_runtime() {
    seed_env();
    if let Err(e) = run_vm(PROBE_A) {
        assert_probe_refusal("VM/probe-a", &e);
    } else {
        panic!("VM/probe-a: the audit F-2 leak executed — the env secret printed");
    }
}

// ── control: a public literal rides the terminator unrefused — the gate
// must not degrade the ordinary flow output.
const CONTROL_PUBLIC: &str = r#"
flow Main { input: String = "hello" -> output }
"#;

#[test]
fn control_public_literal_output_passes_on_both_backends() {
    let out_tw =
        run_tw(CONTROL_PUBLIC).expect("TW/control: the public literal output must not refuse");
    assert_eq!(out_tw.as_deref(), Some("hello"));
    let out_vm =
        run_vm(CONTROL_PUBLIC).expect("VM/control: the public literal output must not refuse");
    assert_eq!(out_vm.as_deref(), Some("hello"));
}
