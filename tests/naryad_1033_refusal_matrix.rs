// ── tests/naryad_1033_refusal_matrix.rs ──────────────────────────────
// Наряд №1033 (г, gh#2138): the pwd/key/plaintext refusal matrix at
// respond / print / http_post — the spec's «матрица отказов pwd/key/
// plaintext в respond/log/http — подтверждается SECRET_LEAK-метками,
// зафиксировать тестами». The log surface is print (the stdout log —
// the n01 negative's own naming).
//
// The value forms:
// - pwd      — a Secret from the secret() source (the password material);
// - key      — a Secret from generate_key() (the key material);
// - plaintext — the round-trip's output with no label source (the miss
//   default: private, trusted — the №1033 (а) Secret floor).
//
// The static lane refuses all NINE cells (compile_program — the same
// gate `mlog check` runs); the runtime second line (№952) re-refuses the
// pwd row with the static gate silenced, BOTH backends. SERIAL: the
// process-global policy slots (the №1032 discipline) — the pwd row's
// secret() reads the test-unique env var under the №253 mutex.

use std::path::Path;

fn compile_err(source: &str) -> String {
    metalogos::compile_program(source).expect_err("the static lane must refuse")
}

fn parse_decls(source: &str) -> Vec<metalogos::ast::Declaration> {
    metalogos::parser::parse(source).expect("parse")
}

fn run_tw(source: &str) -> Result<String, String> {
    let mut interp = metalogos::interpreter::Interpreter::new();
    interp
        .run(parse_decls(source))
        .map(|o| o.unwrap_or_default().trim_end().to_string())
}

fn run_vm(source: &str) -> Result<String, String> {
    let mut comp =
        metalogos::compiler::Compiler::with_std_root(Path::new("examples").to_path_buf());
    let program = comp.compile(parse_decls(source))?;
    metalogos::run_bytecode(program)
        .map(|o| o.unwrap_or_default().trim_end().to_string())
}

/// The cell program: the named form flows to the named sink. The sink
/// call sits INSIDE the pattern (the intraprocedural refusal — the
/// static gate catches it without any call-site help).
fn cell_program(form: &str, sink: &str) -> String {
    // The plaintext: the round-trip of an UNLABELED literal — the
    // №1033 (а) miss default (private, trusted) — built as statements
    // (the language has no lambda literal).
    let (prelude, value) = match (form, sink) {
        ("pwd", _) => (String::new(), r#"secret("M1033_MATRIX_PWD")"#.to_string()),
        ("key", _) => (String::new(), "generate_key()".to_string()),
        ("plaintext", _) => (
            "  let k = generate_key()\n  let e = encrypt(\"payload\", k)\n  let pt = decrypt(e, k)\n"
                .to_string(),
            "pt".to_string(),
        ),
        _ => unreachable!(),
    };
    let sink_call = match sink {
        "respond" => format!("respond({})", value),
        "print" => format!("print({})", value),
        "http_post" => format!("http_post(\"https://example.invalid\", {})", value),
        _ => unreachable!(),
    };
    format!(
        r#"
pattern P(x: String) -> String {{
{prelude}  {sink_call}
  return "unreachable"
}}
"#
    )
}

fn assert_static_refusal(form: &str, sink: &str, what: &str) {
    let err = compile_err(&cell_program(form, sink));
    assert!(
        err.contains("SECRET_LEAK") || err.contains("PII_EGRESS_"),
        "{what}: expected the SECRET_LEAK/PII_EGRESS class, got: {}",
        err
    );
}

fn assert_runtime_refusal(source: &str, backend: &str, what: &str) {
    let res = if backend == "TW" {
        run_tw(source)
    } else {
        run_vm(source)
    };
    let err = res.expect_err(&format!("{what}: {backend} must refuse at runtime"));
    assert!(
        err.contains("SINK_CLEARANCE_RUNTIME") || err.contains("SECRET_LEAK"),
        "{what}: {backend} expected the runtime sink-clearance refusal, got: {}",
        err
    );
}

const PWD_RESPOND: &str = r#"
pattern P(x: String) -> String {
  respond(secret("M1033_MATRIX_PWD"))
  return "unreachable"
}
flow Main { input: String = "x" -> P -> output }
"#;

#[test]
fn n1033_matrix_serial() {
    // №253: the env mutation serialized per binary.
    static ENV_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = ENV_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_var("M1033_MATRIX_PWD", "matrix-secret-material");

    // ── The static 3×3: every cell refuses ──
    for form in ["pwd", "key", "plaintext"] {
        for sink in ["respond", "print", "http_post"] {
            assert_static_refusal(
                form,
                sink,
                &format!("the static matrix cell {form} × {sink}"),
            );
        }
    }

    // ── The runtime second line: the pwd row, both backends, the static
    //    gate silenced (the №952 contract) ──
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    assert_runtime_refusal(PWD_RESPOND, "TW", "the runtime matrix pwd × respond");
    assert_runtime_refusal(PWD_RESPOND, "VM", "the runtime matrix pwd × respond");
    std::env::remove_var("METALOGOS_STATIC_LABEL_GATE_OFF");

    std::env::remove_var("M1033_MATRIX_PWD");
}
