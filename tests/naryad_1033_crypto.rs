// ── tests/naryad_1033_crypto.rs ──────────────────────────────────────
// Наряд №1033 (ZG-2, gh#2138, P2, [std][crypto][security]): the crypto
// residual gap — (а) label-preserving decrypt, (б) the argon2 cost
// parameters with the weak-config audit warning, (в) the REAL
// authenticate(email, password, stored_hash) -> Bool, (г) the
// pwd/key/plaintext refusal matrix at respond/print/http_post.
//
// The №784 contract (tests/naryad_784_authenticate_not_implemented.rs —
// REMOVED with this naryad) pinned the loud [NOT_IMPLEMENTED] refusal:
// №1033 implements the real check the refusal pointed at, so the stub
// pins are superseded — the same way the №784 pins superseded the
// Ok(Unit) mock. The history stays in git; the arity/type refusals keep
// their loud shapes.
//
// SERIAL DISCIPLINE (the №1032 test file's closing note): the
// user-clearance policy slots (runtime_labels::install_user_policy) are
// a process-global pair — every scenario shares ONE process, so the
// whole file runs as ONE serial test; each parse installs ITS OWN
// declarations before any lane reads them.

use std::path::Path;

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

fn tw_err(source: &str) -> String {
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp.run(parse_decls(source)).expect_err("TW must refuse")
}

fn vm_err(source: &str) -> String {
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    match comp.compile(parse_decls(source)) {
        Err(e) => e,
        Ok(program) => metalogos::run_bytecode(program).expect_err("VM must refuse"),
    }
}

fn assert_parity(source: &str, expected: &str, what: &str) {
    for (backend, res) in [("TW", tw_out(source)), ("VM", vm_out(source))] {
        let out = res.unwrap_or_else(|e| panic!("{what}: {backend} must succeed, got: {e}"));
        assert_eq!(out, expected, "{what}: {backend} output mismatch");
    }
}

fn assert_parity_error(source: &str, fragments: &[&str], what: &str) {
    for (backend, res) in [("TW", tw_out(source)), ("VM", vm_out(source))] {
        let err = res.expect_err(&format!("{what}: {backend} must refuse loudly"));
        for f in fragments {
            assert!(
                err.contains(f),
                "{what}: {backend} refusal must carry '{f}', got: {err}"
            );
        }
    }
}

const AUTH_OK: &str = r#"
pattern P(x: String) -> String {
  let h = hash_password("correct horse battery staple")
  let ok = authenticate("user@example.com", x, h)
  return if ok then "PASS" else "FAIL"
}
flow Main { input: String = "pw" -> P -> output }
"#;

// ── (в) The real authenticate: pass / fail, both backends ────────────

fn n1033_authenticate_pass() {
    assert_parity(
        &AUTH_OK.replace("\"pw\"", "\"correct horse battery staple\""),
        "PASS",
        "authenticate: the correct password passes",
    );
}

fn n1033_authenticate_fail() {
    assert_parity(
        &AUTH_OK.replace("\"pw\"", "\"wrong password\""),
        "FAIL",
        "authenticate: the wrong password fails",
    );
}

fn n1033_authenticate_two_arg_refuses() {
    // The pre-№1033 2-arg shape: the LOUD arity refusal (the registry is
    // 3..3 — a call without the stored hash cannot verify anything).
    assert_parity_error(
        r#"
pattern P(x: String) -> String {
  let ok = authenticate(x, "pw")
  return if ok then "PASS" else "FAIL"
}
flow Main { input: String = "e@b.c" -> P -> output }
"#,
        &["authenticate() requires 3 arguments (email, password, stored_hash)"],
        "authenticate: the 2-arg shape refuses",
    );
}

fn n1033_authenticate_hash_type_refusal() {
    assert_parity_error(
        r#"
pattern P(x: String) -> String {
  let ok = authenticate(x, "pw", "not-a-hash")
  return if ok then "PASS" else "FAIL"
}
flow Main { input: String = "e@b.c" -> P -> output }
"#,
        &["authenticate() expected Hash as third arg (the stored hash), got String"],
        "authenticate: the hash type refusal",
    );
}

// ── (б) The argon2 cost parameters ───────────────────────────────────

fn n1033_hash_custom_params_roundtrip() {
    // The explicit cost tail computes a REAL hash — the round-trip
    // verifies. The [ARGON2_WEAK] audit-event warning for the below-floor
    // sets rides stderr (the 8192 KiB set is below the 19456 floor — the
    // warning is the honest witness; the hash still verifies).
    let src = r#"
pattern P(x: String) -> String {
  let h = hash_password(x, 8192, 2, 2)
  let ok = verify_password(x, h)
  return if ok then "RT-OK" else "RT-BROKEN"
}
flow Main { input: String = "pw" -> P -> output }
"#;
    assert_parity(
        src,
        "RT-OK",
        "hash_password: the explicit cost set round-trips",
    );
}

fn n1033_hash_default_params_roundtrip() {
    let src = r#"
pattern P(x: String) -> String {
  let h = hash_password(x)
  let ok = verify_password(x, h)
  return if ok then "RT-OK" else "RT-BROKEN"
}
flow Main { input: String = "pw" -> P -> output }
"#;
    assert_parity(
        src,
        "RT-OK",
        "hash_password: the default (OWASP floor) set round-trips",
    );
}

fn n1033_hash_wrong_password_fails() {
    let src = r#"
pattern P(x: String) -> String {
  let h = hash_password("the real password")
  let ok = verify_password(x, h)
  return if ok then "RT-OK" else "RT-BROKEN"
}
flow Main { input: String = "not the password" -> P -> output }
"#;
    assert_parity(
        src,
        "RT-BROKEN",
        "verify_password: the wrong password fails",
    );
}

fn n1033_hash_cost_validation_refuses() {
    assert_parity_error(
        r#"
pattern P(x: String) -> String {
  let h = hash_password(x, 1.5, 2)
  return "hashed"
}
flow Main { input: String = "pw" -> P -> output }
"#,
        &["hash_password() m (memory KiB) must be a positive integer, got 1.5"],
        "hash_password: the fractional cost refuses",
    );
}

fn n1033_hash_partial_tail_refuses() {
    assert_parity_error(
        r#"
pattern P(x: String) -> String {
  let h = hash_password(x, 2)
  return "hashed"
}
flow Main { input: String = "pw" -> P -> output }
"#,
        &["hash_password() t (iterations) is required when later cost arguments are supplied"],
        "hash_password: the partial tail refuses",
    );
}

// ── The pre-existing crypto surface stays green (the №173/№757 pins) ──

fn n1033_generate_key_entropy() {
    // Two CSPRNG keys differ — the evidence rides the WRONG-KEY decrypt:
    // the round-trip with the other key fails (r.ok = false). The keys
    // themselves are opaque Secrets: `==` refuses at compile time (the
    // next pin) — the timing-leak discipline.
    let src = r#"
pattern P(x: String) -> String {
  let k1 = generate_key()
  let k2 = generate_key()
  let enc = encrypt("payload", k1)
  let r = try decrypt(enc, k2)
  return if r.ok then "KEYS-SAME" else "KEYS-DIFFER"
}
flow Main { input: String = "x" -> P -> output }
"#;
    assert_parity(
        src,
        "KEYS-DIFFER",
        "generate_key: CSPRNG entropy (the wrong-key round-trip fails)",
    );
}

fn n1033_secret_eq_refuses() {
    // The opaque-Secret discipline: the Secrets refuse `==` (the runtime
    // type check — the compiler admits the shape, the executor refuses;
    // the comparator is ct_eq on Strings, never a plain Eq on the secret
    // material).
    let err = tw_err(
        r#"
pattern P(x: String) -> String {
  let a = generate_key()
  let b = generate_key()
  return if a == b then "SAME" else "DIFFERENT"
}
flow Main { input: String = "x" -> P -> output }
"#,
    );
    assert!(err.contains("Secret Eq Secret"), "got: {}", err);
}

fn n1033_ct_eq_verdicts() {
    let src = r#"
pattern P(x: String) -> String {
  let a = ct_eq(x, "token")
  let b = ct_eq(x, "noken")
  return if a and b == false then "CT-OK" else "CT-BROKEN"
}
flow Main { input: String = "token" -> P -> output }
"#;
    assert_parity(src, "CT-OK", "ct_eq: the constant-time verdicts");
}

// ── (а) The label-preserving round-trip — the three planes ───────────
//
// The static pins live in tests/naryad_1033_refusal_matrix.rs; here the
// RUNTIME twin (the №952 contract: the static gate silenced — the
// executing backend still enforces) and the compile-time verdicts.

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

fn n1033_rt_static_deny_verdict() {
    // The static lane: the restored user dimension is the fact the
    // policy matrix judges — the verdict is the USER_CLEARANCE one (the
    // restored public conf passes the fixed sinks; the deny row does
    // not).
    let err = metalogos::compile_program(RT_DENY).expect_err("the deny row refuses statically");
    assert!(
        err.contains("[CLEARANCE] exact_geo -> respond"),
        "the static verdict must be the user-clearance one, got: {}",
        err
    );
}

fn n1033_rt_static_allow_compiles() {
    // The DIRECT-call form (no flow): the restored label is the fact the
    // policy matrix judges — the allows row admits the round-trip.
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
    if let Err(e) = metalogos::compile_program(src) {
        panic!(
            "the verbatim restore must pass the allows row statically, got: {}",
            e
        );
    }
}

fn n1033_rt_flow_terminator_zero_delta() {
    // The FLOW form: the interproc summary probes the parameters to
    // bottom, the miss default (no label source) is the body's OWN
    // source, and the flow output terminator stays private — the SAME
    // verdict the pre-№1033 key-taint join produced. ZERO DELTA on the
    // flow lane: №1033 changed the restore, not the summary probe's
    // conservative floor. (The runtime lanes have no static terminator —
    // the allow flows RUN clean, pinned by n1033_rt_runtime_allow_*.)
    let err = metalogos::compile_program(RT_ALLOW).expect_err("the flow terminator stays private");
    assert!(err.contains("PII_EGRESS_OUTPUT"), "got: {}", err);
}

fn n1033_rt_runtime_deny_tw() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = tw_err(RT_DENY);
    assert!(
        err.contains("USER_CLEARANCE_RUNTIME") || err.contains("[CLEARANCE]"),
        "TW: the deny row must refuse at runtime, got: {}",
        err
    );
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

fn n1033_rt_runtime_deny_vm() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let err = vm_err(RT_DENY);
    assert!(
        err.contains("USER_CLEARANCE_RUNTIME") || err.contains("[CLEARANCE]"),
        "VM: the deny row must refuse at runtime, got: {}",
        err
    );
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

fn n1033_rt_runtime_allow_tw() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let res = tw_out(RT_ALLOW);
    assert!(
        res.is_ok(),
        "TW: the allows row admits the round-trip, got: {:?}",
        res.err()
    );
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

fn n1033_rt_runtime_allow_vm() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let res = vm_out(RT_ALLOW);
    assert!(
        res.is_ok(),
        "VM: the allows row admits the round-trip, got: {:?}",
        res.err()
    );
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");
}

fn n1033_rt_ciphertext_flows() {
    // The lift's «ciphertext is safe for untrusted channels» promise is
    // real: the ciphertext carries the source label verbatim — the
    // fixed network sinks see public and let it flow where the policy
    // allows the dimension.
    // The DIRECT-call form (no flow — the flow terminator's summary
    // probe is the zero-delta lane, pinned separately): the ciphertext's
    // verbatim label passes the fixed network sink where the policy row
    // allows the dimension.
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
    if let Err(e) = metalogos::compile_program(src) {
        panic!("the ciphertext must flow per the lift promise, got: {}", e);
    }
}

fn n1033_rt_miss_default_stays_secret() {
    // No label source (a literal payload): the plaintext carries the
    // Secret floor — ZERO DELTA for unlabeled round-trips.
    let err = metalogos::compile_program(
        r#"
    pattern P(data: String) -> String {
      let k = generate_key()
      let enc = encrypt(data, k)
      let plain = decrypt(enc, k)
      respond(plain)
      return "ok"
    }
    "#,
    )
    .expect_err("the miss default stays the Secret floor");
    assert!(
        err.contains("PII_EGRESS_OUTPUT") || err.contains("SECRET_LEAK"),
        "got: {}",
        err
    );
}

fn n1033_rt_secret_source_never_laundered() {
    let src = r#"
    pattern P() -> String {
      let s = secret("M1033_PWD")
      let k = generate_key()
      let enc = encrypt(s, k)
      let plain = decrypt(enc, k)
      respond(plain)
      return "ok"
    }
    "#;
    let err = metalogos::compile_program(src).expect_err("the Secret source stays refused");
    assert!(
        err.contains("SECRET_LEAK") || err.contains("PII_EGRESS_OUTPUT"),
        "got: {}",
        err
    );
}

#[test]
fn n1033_all_scenarios_serial() {
    // The №253 process-global env discipline: the serialized mutation.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("M1033_PWD", "s3cret-material");

    // (в) the real authenticate
    n1033_authenticate_pass();
    n1033_authenticate_fail();
    n1033_authenticate_two_arg_refuses();
    n1033_authenticate_hash_type_refusal();
    // (б) the argon2 cost parameters
    n1033_hash_custom_params_roundtrip();
    n1033_hash_default_params_roundtrip();
    n1033_hash_wrong_password_fails();
    n1033_hash_cost_validation_refuses();
    n1033_hash_partial_tail_refuses();
    // the pre-existing surface stays green
    n1033_generate_key_entropy();
    n1033_secret_eq_refuses();
    n1033_ct_eq_verdicts();
    // (а) the label-preserving round-trip
    n1033_rt_static_deny_verdict();
    n1033_rt_static_allow_compiles();
    n1033_rt_flow_terminator_zero_delta();
    n1033_rt_runtime_deny_tw();
    n1033_rt_runtime_deny_vm();
    n1033_rt_runtime_allow_tw();
    n1033_rt_runtime_allow_vm();
    n1033_rt_ciphertext_flows();
    n1033_rt_miss_default_stays_secret();
    n1033_rt_secret_source_never_laundered();

    std::env::remove_var("M1033_PWD");
}
