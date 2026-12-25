#![allow(clippy::disallowed_methods)]

// ── Naryad №1149 (issue #2422, волна W-D — D3, P1, [core][security]) ───
//
// The tri-state verify contract (ADR-0243 §4, spec v0.2 §The tri-state
// verify contract): `verify_provenance(data, label)` returns
// ok / tampered / unsigned — and every non-OK verdict FLAGS the bytes
// `unverified_provenance`; the flagged bytes refuse at db_execute
// (fail-closed: «an unverified carrier does not pass to db_execute»).
//
// The legs (the issue's task 4):
//   - one bit of the covered bytes → TAMPERED (the kernel leg);
//   - unsigned → UNSIGNED — a verdict, never a pass (the kernel leg);
//   - unverified → the db_execute refusal (the e2e leg, BOTH lanes —
//     the ONE db_ops body carries the gate: TW/VM parity by
//     construction, exercised on both runners per the №874 form);
//   - positive — the valid label passes (the kernel leg) and the clean
//     flow without any verify call is untouched (the e2e control).

use std::path::Path;

const MANIFEST: &str = env!("CARGO_MANIFEST_DIR");

fn run_tw(source: &str) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source.trim(), Path::new(MANIFEST).to_path_buf())
}

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source.trim()).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(Path::new(MANIFEST).to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// The lane-runner type — the TW/VM parity harness form (№748/№829/№874).
type LaneRunner = fn(&str) -> Result<Option<String>, String>;

fn runners() -> [(&'static str, LaneRunner); 2] {
    [("tw", run_tw), ("vm", run_vm)]
}

// ── The kernel legs: the tri-state verdicts themselves ─────────────────

#[test]
#[serial_test::serial]
fn the_tri_state_verdicts_are_fail_closed() {
    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();

    use metalogos::provenance::{verify_inbound, ProvenanceVerdict};

    // The crossing records; the label = the record digest (the SAME
    // digest family the №1148 label channels carry).
    let payload = b"the verified artifact bytes";
    let m = metalogos::provenance::ingest("write_file", payload).unwrap();

    // OK: the exact bytes + the exact label — the valid label passes.
    assert_eq!(
        verify_inbound(payload, &m.record_digest).unwrap(),
        ProvenanceVerdict::Ok,
        "the positive leg: the valid label passes"
    );

    // TAMPERED: ONE bit of the covered bytes → the digest diverges →
    // the loud refusal with the named reason.
    let mut flipped = payload.to_vec();
    flipped[4] ^= 0x01;
    let v = verify_inbound(&flipped, &m.record_digest).unwrap();
    assert_eq!(v.word(), "tampered", "one bit is enough: {v:?}");
    assert!(v.reason().contains("diverge"), "the reason names it");

    // UNSIGNED: the label absent — NOT a silent pass.
    let v = verify_inbound(payload, &"ab".repeat(32)).unwrap();
    assert_eq!(v.word(), "unsigned", "the absence is a verdict: {v:?}");
    assert!(v.reason().contains("unverified carrier"));

    // UNSIGNED: a malformed label — the honest refusal, not a panic.
    let v = verify_inbound(payload, "not-hex").unwrap();
    assert_eq!(v.word(), "unsigned");

    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();
}

// ── The e2e legs: the gate at db_execute, BOTH lanes ───────────────────

/// The program: the inbound artifact arrives, `verify_provenance`
/// returns "unsigned" (no recorded fact carries the label) — the bytes
/// become an unverified carrier — and `db_execute` REFUSES them (the
/// refusal rides SINK_CLEARANCE, the reason names the class). The
/// program never reaches the write: the run FAILS on BOTH lanes.
const UNVERIFIED_TO_DB: &str = r#"
db { url: "sqlite::memory:" }
pattern Probe(data: String) -> String {
  let verdict = verify_provenance(data, "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
  return db_execute("INSERT INTO t VALUES (?1)", [data])
}
flow Main { input: String = "x" -> Probe -> output }
"#;

#[test]
#[serial_test::serial]
fn the_unverified_carrier_refuses_at_db_execute_on_both_lanes() {
    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();

    for (lane, run) in runners() {
        let err = run(UNVERIFIED_TO_DB).expect_err(&format!(
            "{lane}: the unverified carrier must refuse at db_execute"
        ));
        assert!(
            err.contains("SINK_CLEARANCE"),
            "{lane}: the frozen class rides the refusal, got: {err}"
        );
        assert!(
            err.contains("unverified_provenance"),
            "{lane}: the class word names the taint, got: {err}"
        );
        assert!(
            err.contains("db_execute"),
            "{lane}: the gate names the sink, got: {err}"
        );
    }

    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();
}

/// The control: the clean flow WITHOUT any verify call — db_execute
/// passes byte-for-byte (the gate adds no semantics for verified/never-
/// flagged flows; the №874 positive-leg posture).
#[test]
#[serial_test::serial]
fn the_clean_flow_passes_untouched_on_both_lanes() {
    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();

    let src = r#"
db { url: "sqlite::memory:" }
pattern Probe(data: String) -> String {
  let _ = db_execute("CREATE TABLE t (a TEXT)")
  return db_execute("INSERT INTO t VALUES (?1)", [data])
}
flow Main { input: String = "x" -> Probe -> output }
"#;
    for (lane, run) in runners() {
        let out = run(src).unwrap_or_else(|e| panic!("{lane}: the clean flow must pass, got: {e}"));
        let _ = out; // the affected-row count; the parity is the pass itself
    }

    metalogos::provenance::store_reset();
    metalogos::provenance::unverified_reset();
}
