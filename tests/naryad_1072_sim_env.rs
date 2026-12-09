// ── Naryad №1072 (DR-1, issue #2233): the sim_env environment harness ──
//
// The issue's contract tests (задача 5, 1:1): the reproducibility (a fixed
// corpus and question order → a byte-identical run), the composition-hash
// invariant (the same composition → the same hash; any change → a
// different one), the pass-rate over the mini environment (3-5 questions),
// and the TW/VM parity (the SAME mlog program produces the SAME report on
// both backends — the agent pattern is re-entered by both engines).
//
// Value carries no PartialEq — the structural checks go through the
// explicit field reads and the Debug of the STRING fields.

use metalogos::builtins::sim_env;
use metalogos::builtins::BUILTIN_REGISTRY;
use metalogos::interpreter::Value;

fn call_builtin(name: &str, args: &[Value]) -> Result<Value, String> {
    let spec = BUILTIN_REGISTRY
        .iter()
        .find(|s| s.name == name)
        .unwrap_or_else(|| panic!("builtin {name} not in BUILTIN_REGISTRY"));
    let handler = spec.handler.expect("builtin has handler");
    handler(args)
}

fn s(v: &str) -> Value {
    Value::String(v.to_string())
}

fn f(v: f64) -> Value {
    Value::Float(v)
}

fn str_field(v: &Value, name: &str) -> String {
    match v {
        Value::Struct { fields, .. } => match fields.get(name) {
            Some(Value::String(x)) => x.clone(),
            other => panic!("field {name} is not a String: {other:?}"),
        },
        other => panic!("not a Struct: {other:?}"),
    }
}

fn float_field(v: &Value, name: &str) -> f64 {
    match v {
        Value::Struct { fields, .. } => match fields.get(name) {
            Some(Value::Float(x)) => *x,
            other => panic!("field {name} is not a Float: {other:?}"),
        },
        other => panic!("not a Struct: {other:?}"),
    }
}

fn questions_value(entries: &[(&str, &str)]) -> Value {
    let items: Vec<Value> = entries
        .iter()
        .map(|(q, a)| {
            let mut fields = std::collections::HashMap::new();
            fields.insert("question".to_string(), Value::String(q.to_string()));
            fields.insert("answer".to_string(), Value::String(a.to_string()));
            Value::Struct {
                type_name: "Dict".to_string(),
                fields,
            }
        })
        .collect();
    Value::List(items)
}

/// The fixed corpus: the answer pages, the id IS the answer location —
/// the agent contract returns the page BODY, so the body carries the
/// exact answer (the numeric equivalence of grade_exact covers "42").
fn open_corpus(tag: &str, answer: &str) -> Value {
    let subject = format!("{}-{}", tag, std::process::id());
    let handle = call_builtin("memory_open", &[s(&subject), s("public")])
        .expect("public open needs no consent");
    for (key, text) in [
        ("d1", format!("The Measures\n{answer}")),
        ("d2", "The Weather\nThe rain falls".to_string()),
        ("d3", "Unrelated\nnothing here".to_string()),
    ] {
        call_builtin(
            "memory_put",
            &[handle.clone(), s(key), s(&text), Value::Unit],
        )
        .expect("put succeeds");
    }
    handle
}

fn build_env(handle: &Value, entries: &[(&str, &str)]) -> Value {
    call_builtin(
        sim_env::NAME_SIM_ENV_BUILD,
        &[handle.clone(), questions_value(entries), mk_config()],
    )
    .expect("the build over a public corpus succeeds")
}

fn mk_config() -> Value {
    let mut fields = std::collections::HashMap::new();
    fields.insert("k".to_string(), Value::Float(3.0));
    Value::Struct {
        type_name: "Dict".to_string(),
        fields,
    }
}

// ── 1. The composition-hash invariant ──

#[test]
fn n1072_hash_same_composition_same_hash() {
    let h1 = open_corpus("n1072-h1", "42");
    let env1 = build_env(&h1, &[("How many", "42"), ("Weather", "raining")]);
    // The SAME (subject, questions, k) triple → the same hash. The
    // subject is the memory address (memory_open is idempotent), so a
    // rebuild over the same data is the same composition.
    let env2 = build_env(&h1, &[("How many", "42"), ("Weather", "raining")]);
    assert_eq!(
        str_field(&env1, "composition_hash"),
        str_field(&env2, "composition_hash"),
        "the same composition must hash identically"
    );
    assert_eq!(str_field(&env1, "env_id"), str_field(&env2, "env_id"));
    assert_eq!(str_field(&env1, "composition_hash").len(), 64);
}

#[test]
fn n1072_hash_any_change_moves_the_hash() {
    let h = open_corpus("n1072-h2", "42");
    let base = build_env(&h, &[("How many", "42")]);
    // The answer moves → the hash moves.
    let changed_answer = build_env(&h, &[("How many", "43")]);
    // The question set moves → the hash moves.
    let more = build_env(&h, &[("How many", "42"), ("Weather", "raining")]);
    // The k moves → the hash moves (the retriever config is PART of the
    // composition — the issue's «конфиг ретривера»).
    let mut cfg = mk_config();
    if let Value::Struct { fields, .. } = &mut cfg {
        fields.insert("k".to_string(), Value::Float(5.0));
    }
    let changed_k = call_builtin(
        sim_env::NAME_SIM_ENV_BUILD,
        &[h.clone(), questions_value(&[("How many", "42")]), cfg],
    )
    .expect("build with k=5");
    for other in [changed_answer, more, changed_k] {
        assert_ne!(
            str_field(&base, "composition_hash"),
            str_field(&other, "composition_hash")
        );
    }
}

// ── 2. The build gates ──

#[test]
fn n1072_build_gates_are_loud() {
    // The rubric-shaped question refuses (the deterministic no-network
    // contour — LIM-GR-1).
    let h = open_corpus("n1072-g1", "42");
    let mut rubric_fields = std::collections::HashMap::new();
    rubric_fields.insert("question".to_string(), s("How many"));
    rubric_fields.insert(
        "rubric".to_string(),
        Value::List(vec![s("names the number")]),
    );
    let rubric_q = Value::List(vec![Value::Struct {
        type_name: "Dict".to_string(),
        fields: rubric_fields,
    }]);
    let err = call_builtin(
        sim_env::NAME_SIM_ENV_BUILD,
        &[h.clone(), rubric_q, mk_config()],
    )
    .expect_err("the rubric question must refuse");
    assert!(err.contains("SIM_ENV_RUBRIC_UNSUPPORTED"), "{err}");
    // An unknown config field refuses (the №281 opts posture).
    let mut bad_cfg = mk_config();
    if let Value::Struct { fields, .. } = &mut bad_cfg {
        fields.insert("dense".to_string(), Value::Bool(true));
    }
    let err = call_builtin(
        sim_env::NAME_SIM_ENV_BUILD,
        &[h.clone(), questions_value(&[("q", "a")]), bad_cfg],
    )
    .expect_err("the unknown config field must refuse");
    assert!(err.contains("unknown config field"), "{err}");
    // The private container refuses (the №1070 gate rides the build).
    let subject = format!("n1072-priv-{}", std::process::id());
    call_builtin(
        "consent_grant",
        &[
            s("typed-memory-access"),
            s(&format!("memory:{subject}")),
            s(&subject),
            f(0.0),
        ],
    )
    .expect("the consent grant succeeds");
    let private = call_builtin("memory_open", &[s(&subject), s("private")])
        .expect("the consented private open");
    call_builtin(
        "memory_put",
        &[private.clone(), s("p1"), s("text"), Value::Unit],
    )
    .expect("the private put");
    let err = call_builtin(
        sim_env::NAME_SIM_ENV_BUILD,
        &[private, questions_value(&[("q", "a")]), mk_config()],
    )
    .expect_err("the private corpus must refuse");
    assert!(err.contains("SIM_PRIVATE_REFUSED"), "{err}");
}

// ── 3. The run loop (the Rust seam — the same run_core both engines call) ──

#[test]
fn n1072_run_core_pass_rate_and_determinism() {
    let h = open_corpus("n1072-run", "42");
    let env = build_env(
        &h,
        &[
            ("The Measures", "42"),
            ("The Measures", "42"),
            ("Weather", "raining"),
        ],
    );
    let env_id = str_field(&env, "env_id");
    let built = sim_env::resolve_env("test", &env_id).expect("the env resolves");
    // The AGENT the run_core calls: the search → page → body contract —
    // the same shape the TW/VM programs spell. The first two questions
    // land on d1 (body "42" == the expected "42"), the third on d2
    // (the body is NOT "raining" — the honest 2/3).
    let mut first_id = String::new();
    let mut call = |q: &sim_env::SimQuestion| -> Result<Value, String> {
        if first_id.is_empty() {
            first_id = q.id.clone();
        }
        let hits = call_builtin("sim_search", &[h.clone(), s(&q.text), f(3.0)])?;
        let top = str_field(
            match &hits {
                Value::List(items) => items.first().expect("the corpus always hits"),
                _ => panic!("hits must be a List"),
            },
            "id",
        );
        let page = call_builtin("sim_page", &[h.clone(), s(&top)])?;
        Ok(Value::String(str_field(&page, "body")))
    };
    let rep = sim_env::run_core(&built, 3, &mut call).expect("the run succeeds");
    assert_eq!(str_field(&rep, "env_id"), env_id);
    assert_eq!(float_field(&rep, "runs"), 3.0);
    assert_eq!(float_field(&rep, "passed"), 2.0);
    assert_eq!(float_field(&rep, "pass_rate"), 2.0 / 3.0);
    // The determinism: the second run over the SAME env is identical.
    let rep2 = sim_env::run_core(&built, 3, &mut call).expect("the second run");
    assert_eq!(
        (float_field(&rep, "runs"), float_field(&rep, "passed")),
        (float_field(&rep2, "runs"), float_field(&rep2, "passed"))
    );
    // The limit truncates the run (the honest partial evaluation).
    let rep3 = sim_env::run_core(&built, 1, &mut call).expect("the limited run");
    assert_eq!(float_field(&rep3, "runs"), 1.0);
    assert_eq!(float_field(&rep3, "passed"), 1.0);
    // The run rides the BUILD order (the determinism contract): the FIRST
    // question the loop ever served is the first built one (q1 — the
    // default serial id). The borrow of first_id ends with the closure.
    assert_eq!(first_id, "q1", "the question order is the build order");
}

#[test]
fn n1072_env_store_is_loud_on_unknown() {
    let err =
        sim_env::resolve_env("test", "env-nonexistent").expect_err("the unknown env must refuse");
    assert!(err.contains("SIM_ENV_UNKNOWN"), "{err}");
}

// ── 4. The TW/VM parity — the SAME mlog program, the SAME report ──

const RUN_CONTRACT: &str = r#"
pattern Agent(x: String) -> String {
  let h = memory_open("n1072-parity", "public")
  let hits = sim_search(h, x, 3)
  let top = json_get(hits, "0.id")
  let page = sim_page(h, top)
  return json_get(page, "body")
}
pattern Harness(prev: String) -> String {
  let h = memory_open("n1072-parity", "public")
  let _ = memory_put(h, "d1", "The Measures\n42")
  let _ = memory_put(h, "d2", "The Weather\nThe rain falls")
  let qs = parse_json("[{\"question\":\"The Measures\",\"answer\":\"42\"},{\"question\":\"The Measures\",\"answer\":\"42\"}]")
  let env = sim_env_build(h, qs, { k: 3 })
  let rep = sim_env_run(json_get(env, "env_id"), "Agent", 2)
  return json_get(rep, "passed")
}
flow Main {
  input: String = "go"
  -> Harness
  -> output<public, untrusted>
}
"#;

fn run_tw(src: &str) -> String {
    metalogos::run_program(src)
        .expect("TW must run the sim_env contract")
        .expect("the contract produces an output")
}

fn run_vm(src: &str) -> String {
    let declarations = metalogos::parser::parse(src).expect("the contract must parse");
    let program = metalogos::compiler::Compiler::new()
        .compile(declarations)
        .expect("the contract must compile");
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
        .expect("VM must run the sim_env contract")
        .expect("the contract produces an output")
}

#[test]
fn n1072_parity_tw_vm_and_reproducibility() {
    // Both engines re-enter the SAME agent pattern (the question → the
    // search → the page → the body), grade through №1069, and aggregate.
    // The corpus seed rides the program itself (memory_put twice is
    // idempotent — the same key overwrites).
    let tw = run_tw(RUN_CONTRACT);
    assert_eq!(tw, "2", "TW: both exact answers pass");
    let vm = run_vm(RUN_CONTRACT);
    assert_eq!(vm, tw, "VM must produce the identical report");
    // The reproducibility: the SAME program again → the same output
    // (no clock, no network, no randomness).
    assert_eq!(run_tw(RUN_CONTRACT), tw);
}
