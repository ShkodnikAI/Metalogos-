//! №1033 probe (scratch, removed before the PR): the verbatim round-trip.

use metalogos::compile_program;

fn probe_exact_geo_policy_still_gates() {
    let src = r#"
        label exact_geo

        policy {
          sink respond denies exact_geo;
        }

        pattern P(data: String<public, exact_geo>) -> String {
          let k = generate_key()
          let enc = encrypt(data, k)
          let plain = decrypt(enc, k)
          respond(plain)
          return "ok"
        }
    "#;
    let err = compile_program(src).err();
    println!("EXACT_GEO deny err: {:?}", err);
    let e = err.expect("the deny row must still refuse the restored label");
    assert!(
        e.contains("[CLEARANCE] exact_geo -> respond"),
        "the verdict must be the USER-CLEARANCE one (the restored public conf passes the fixed sinks), got: {}",
        e
    );
}

fn probe_exact_geo_allowed_roundtrip_compiles() {
    // THE №1033 FEATURE PROOF: the original label restores VERBATIM —
    // public, exact_geo — so the allows-row posture admits the
    // round-tripped value where the pre-№1033 private join refused it.
    let src = r#"
        label exact_geo

        policy {
          sink respond allows exact_geo;
        }

        pattern P(data: String<public, exact_geo>) -> String {
          let k = generate_key()
          let enc = encrypt(data, k)
          let plain = decrypt(enc, k)
          respond(plain)
          return "ok"
        }
    "#;
    let err = compile_program(src).err();
    println!("EXACT_GEO allow err: {:?}", err);
    assert!(err.is_none(), "the verbatim restore must pass the allows row");
}

fn probe_ciphertext_flows_to_network() {
    // The lift's «ciphertext is safe for untrusted channels» promise is
    // real now: the ciphertext carries the source label verbatim — the
    // fixed network sinks see public and let it flow (the user-policy
    // rows still gate the dimension where declared).
    let src = r#"
        label exact_geo

        policy {
          sink http_post allows exact_geo;
        }

        pattern P(data: String<public, exact_geo>, url: String<public>) -> String {
          let k = generate_key()
          let enc = encrypt(data, k)
          http_post(url, enc)
          return "sent"
        }
    "#;
    let err = compile_program(src).err();
    println!("CIPHERTEXT FLOW err: {:?}", err);
    assert!(err.is_none(), "the ciphertext must flow per the lift promise");
}

fn probe_plain_roundtrip_miss_default() {
    let src = r#"
        pattern P(data: String) -> String {
          let k = generate_key()
          let enc = encrypt(data, k)
          let plain = decrypt(enc, k)
          respond(plain)
          return "ok"
        }
    "#;
    let err = compile_program(src).err();
    println!("PLAIN roundtrip err: {:?}", err);
    assert!(
        err.is_some(),
        "the no-source miss stays the Secret floor (zero delta for unlabeled)"
    );
}

fn probe_secret_data_roundtrip() {
    let src = r#"
        pattern P() -> String {
          let s = secret("DATA")
          let k = generate_key()
          let enc = encrypt(s, k)
          let plain = decrypt(enc, k)
          respond(plain)
          return "ok"
        }
    "#;
    let err = compile_program(src).err();
    println!("SECRET roundtrip err: {:?}", err);
    assert!(
        err.is_some(),
        "the Secret source stays refused through the round-trip"
    );
}

// ── The runtime planes (the №952 contract: the static gate silenced —
// the executing backend still refuses) ────────────────────────────────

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

const RT_DENY: &str = r#"
    label exact_geo

    policy {
      sink respond denies exact_geo;
    }

    pattern P(data: String<public, exact_geo>) -> String {
      let k = generate_key()
      let enc = encrypt(data, k)
      let plain = decrypt(enc, k)
      respond(plain)
      return "ok"
    }

    flow Main { input: String = "geo" -> P -> output }
"#;

const RT_ALLOW: &str = r#"
    label exact_geo

    policy {
      sink respond allows exact_geo;
    }

    pattern P(data: String<public, exact_geo>) -> String {
      let k = generate_key()
      let enc = encrypt(data, k)
      let plain = decrypt(enc, k)
      respond(plain)
      return "ok"
    }

    flow Main { input: String = "geo" -> P -> output }
"#;

fn probe_rt_deny_tw() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = run_tw(RT_DENY).err();
    println!("RT DENY TW err: {:?}", err);
    let e = err.expect("TW: the deny row must refuse at runtime");
    assert!(
        e.contains("USER_CLEARANCE_RUNTIME") || e.contains("[CLEARANCE]"),
        "got: {}",
        e
    );
}

fn probe_rt_deny_vm() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = run_vm(RT_DENY).err();
    println!("RT DENY VM err: {:?}", err);
    let e = err.expect("VM: the deny row must refuse at runtime");
    assert!(
        e.contains("USER_CLEARANCE_RUNTIME") || e.contains("[CLEARANCE]"),
        "got: {}",
        e
    );
}

fn probe_rt_allow_tw() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = run_tw(RT_ALLOW).err();
    println!("RT ALLOW TW err: {:?}", err);
    assert!(err.is_none(), "TW: the allows row admits the round-trip");
}

fn probe_rt_allow_vm() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = run_vm(RT_ALLOW).err();
    println!("RT ALLOW VM err: {:?}", err);
    assert!(err.is_none(), "VM: the allows row admits the round-trip");
}

// The process-global policy slots (№1032's install_user_policy) are shared
// by every scenario in ONE process — the parallel harness races the installs
// between a parse and its static walk. Serial order, exactly like the №1032
// test file's closing note prescribes.
#[test]
fn n1033_probe_all_serial() {
    probe_exact_geo_policy_still_gates();
    probe_exact_geo_allowed_roundtrip_compiles();
    probe_ciphertext_flows_to_network();
    probe_plain_roundtrip_miss_default();
    probe_secret_data_roundtrip();
    probe_rt_deny_tw();
    probe_rt_deny_vm();
    probe_rt_allow_tw();
    probe_rt_allow_vm();
}
