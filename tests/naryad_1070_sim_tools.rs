// ── Naryad №1070 (DR-1, issue #2231): the sim_* search tools contract ──
//
// The issue's contract tests (задача 4, 1:1): the retrieval over a FIXED
// corpus with the deterministic order, the snippet limits (the contract
// constants), the unknown id as a loud error, the private-corpus refusal
// (SIM_PRIVATE_REFUSED — the snippet channel must never become a redact
// bypass), and the TW/VM parity (the homestead rule — the builtins ride
// the shared registry, the VM dispatches through the same table).
//
// Value carries no PartialEq (the known contract) — the structural
// comparisons go through the Debug forms and the explicit field reads.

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

fn unique(tag: &str) -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    format!("{}-{}-{}", tag, std::process::id(), nanos)
}

/// The fixed corpus: three pages with the DISTINCT relevance shape —
/// "ruller" hits the first page hardest (the term twice), "ruler"
/// page second (once), the third page matches NOTHING.
fn open_corpus(tag: &str) -> Value {
    let subject = unique(tag);
    let handle = call_builtin("memory_open", &[s(&subject), s("public")])
        .expect("public open needs no consent");
    for (key, text) in [
        (
            "p1",
            "Ruler report\nThe ruler measures twice. The ruler is precise.",
        ),
        (
            "p2",
            "Weather notes\nA ruler was borrowed once for the repair.",
        ),
        (
            "p3",
            "Unrelated memo\nThe garden needs water and the cat sleeps.",
        ),
    ] {
        call_builtin(
            "memory_put",
            &[handle.clone(), s(key), s(text), Value::Unit],
        )
        .expect("put succeeds");
    }
    handle
}

/// Read a Struct field as a String (a loud panic on a wrong shape —
/// the tests own the shape contract).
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

fn list_len(v: &Value) -> usize {
    match v {
        Value::List(items) => items.len(),
        other => panic!("not a List: {other:?}"),
    }
}

// ── 1. The retrieval over the fixed corpus ──

#[test]
fn n1070_search_ranking_is_relevant_and_ordered() {
    let handle = open_corpus("n1070-rank");
    let hits = call_builtin("sim_search", &[handle, s("ruler"), f(3.0)])
        .expect("the search over a public corpus succeeds");
    assert_eq!(list_len(&hits), 2, "only the two matching pages return");
    let items = match &hits {
        Value::List(items) => items,
        _ => unreachable!(),
    };
    // The hardest match first (the term twice in p1), then p2; the
    // non-matching page NEVER enters the channel (the score floor).
    assert_eq!(str_field(&items[0], "id"), "p1");
    assert_eq!(str_field(&items[1], "id"), "p2");
    assert!(float_field(&items[0], "score") > float_field(&items[1], "score"));
    assert!(float_field(&items[0], "score") > 0.0);
    // The snippet carries the term.
    assert!(str_field(&items[0], "snippet")
        .to_lowercase()
        .contains("ruler"));
}

#[test]
fn n1070_search_is_deterministic() {
    let handle = open_corpus("n1070-det");
    let a =
        call_builtin("sim_search", &[handle.clone(), s("ruler"), f(3.0)]).expect("first search");
    let b = call_builtin("sim_search", &[handle, s("ruler"), f(3.0)]).expect("second search");
    // The field-EXPLICIT comparison: the Struct Debug prints the
    // HashMap fields in a randomized order — the Debug form of a
    // Struct is NOT a stable fingerprint (the contract checks the
    // CONTENT: the ids, the score bits, the snippets).
    fn fingerprint(v: &Value) -> Vec<(String, u64, String)> {
        match v {
            Value::List(items) => items
                .iter()
                .map(|item| {
                    (
                        str_field(item, "id"),
                        float_field(item, "score").to_bits(),
                        str_field(item, "snippet"),
                    )
                })
                .collect(),
            other => panic!("not a List: {other:?}"),
        }
    }
    assert_eq!(
        fingerprint(&a),
        fingerprint(&b),
        "the double run is identical"
    );
}

#[test]
fn n1070_search_tie_breaks_by_id() {
    let subject = unique("n1070-tie");
    let handle = call_builtin("memory_open", &[s(&subject), s("public")]).expect("open");
    for (key, text) in [("b_key", "alpha document"), ("a_key", "alpha document")] {
        call_builtin(
            "memory_put",
            &[handle.clone(), s(key), s(text), Value::Unit],
        )
        .expect("put");
    }
    let hits = call_builtin("sim_search", &[handle, s("alpha"), f(5.0)]).expect("search");
    let items = match &hits {
        Value::List(items) => items,
        _ => unreachable!(),
    };
    // The identical scores → the key-asc order (the deterministic tie).
    assert_eq!(str_field(&items[0], "id"), "a_key");
    assert_eq!(str_field(&items[1], "id"), "b_key");
}

// ── 2. The limits are loud, not silent ──

#[test]
fn n1070_search_k_contract_is_loud() {
    let handle = open_corpus("n1070-k");
    for k in [0.0, -2.0, 1.5, 1001.0] {
        let err = call_builtin("sim_search", &[handle.clone(), s("ruler"), f(k)])
            .expect_err("a bad k must be a loud error");
        assert!(
            err.contains("sim_search()"),
            "the error names the builtin: {err}"
        );
    }
    // The result cap: the выдача never exceeds the contract constant.
    let subject = unique("n1070-cap");
    let handle = call_builtin("memory_open", &[s(&subject), s("public")]).expect("open");
    for i in 0..55 {
        call_builtin(
            "memory_put",
            &[
                handle.clone(),
                s(&format!("d{i:02}")),
                s("needle text"),
                Value::Unit,
            ],
        )
        .expect("put");
    }
    let hits = call_builtin("sim_search", &[handle, s("needle"), f(60.0)]).expect("search");
    assert_eq!(
        list_len(&hits),
        metalogos::builtins::sim_env::SIM_RESULTS_MAX
    );
}

#[test]
fn n1070_search_empty_and_punct_only() {
    let subject = unique("n1070-empty");
    let handle = call_builtin("memory_open", &[s(&subject), s("public")]).expect("open");
    // An empty corpus → an empty List (not an error — a fresh provider).
    let hits = call_builtin("sim_search", &[handle.clone(), s("anything"), f(3.0)])
        .expect("an empty corpus is an empty result");
    assert_eq!(list_len(&hits), 0);
    // A punctuation-only query matches nothing honestly.
    let hits = call_builtin("sim_search", &[handle, s("!!! ???"), f(3.0)])
        .expect("a punct-only query is an empty result");
    assert_eq!(list_len(&hits), 0);
}

// ── 3. The privacy gate ──

#[test]
fn n1070_private_corpus_is_refused_loudly() {
    let subject = unique("n1070-priv");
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
    let handle = call_builtin("memory_open", &[s(&subject), s("private")])
        .expect("the consented private open succeeds");
    call_builtin(
        "memory_put",
        &[handle.clone(), s("p1"), s("secret ruler text"), Value::Unit],
    )
    .expect("the private put succeeds");
    for name in ["sim_search", "sim_page"] {
        let err = match name {
            "sim_search" => call_builtin(name, &[handle.clone(), s("ruler"), f(3.0)]),
            _ => call_builtin(name, &[handle.clone(), s("p1")]),
        }
        .expect_err("the private corpus must be refused");
        assert!(err.contains("SIM_PRIVATE_REFUSED"), "{name}: {err}");
    }
}

// ── 4. sim_page: the full document ──

#[test]
fn n1070_page_title_body_links() {
    let subject = unique("n1070-page");
    let handle = call_builtin("memory_open", &[s(&subject), s("public")]).expect("open");
    call_builtin(
        "memory_put",
        &[
            handle.clone(),
            s("doc1"),
            s("The Ruler Manual\nSee [[doc2]] for the calibration. Also [[doc2]] and [[doc3]]."),
            Value::Unit,
        ],
    )
    .expect("put");
    let page = call_builtin("sim_page", &[handle, s("doc1")]).expect("page");
    assert_eq!(str_field(&page, "id"), "doc1");
    assert_eq!(str_field(&page, "title"), "The Ruler Manual");
    assert_eq!(
        str_field(&page, "body"),
        "See [[doc2]] for the calibration. Also [[doc2]] and [[doc3]]."
    );
    match &page {
        Value::Struct { fields, .. } => match fields.get("links") {
            Some(Value::List(items)) => {
                // The appearance order, deduplicated.
                assert_eq!(items.len(), 2);
                match (&items[0], &items[1]) {
                    (Value::String(a), Value::String(b)) => {
                        assert_eq!((a.as_str(), b.as_str()), ("doc2", "doc3"));
                    }
                    other => panic!("links must be Strings: {other:?}"),
                }
            }
            other => panic!("links must be a List: {other:?}"),
        },
        _ => unreachable!(),
    }
}

#[test]
fn n1070_page_unknown_id_is_loud() {
    let handle = open_corpus("n1070-unknown");
    let err = call_builtin("sim_page", &[handle, s("no-such-page")])
        .expect_err("an unknown id must be a loud error");
    assert!(err.contains("SIM_UNKNOWN_PAGE"), "{err}");
}

// ── 5. The TW/VM parity ──

const SEARCH_CONTRACT: &str = r#"
pattern Simulate(subject: String) -> String {
  let handle = memory_open(subject, "public")
  let _ = memory_put(handle, "p1", "Ruler report\nThe ruler is precise and [[p2]] links on.")
  let _ = memory_put(handle, "p2", "Weather notes\nNothing about the topic.")
  let hits = sim_search(handle, "ruler", 3)
  let first = json_get(hits, "0.id")
  let page = sim_page(handle, first)
  return json_get(page, "title")
}
flow Main {
  input: String = "SUBJ"
  -> Simulate
  -> output<public, untrusted>
}
"#;

fn run_tw(src: &str) -> String {
    metalogos::run_program(src)
        .expect("TW must run the sim contract")
        .expect("the contract produces an output")
}

fn run_vm(src: &str) -> String {
    let declarations = metalogos::parser::parse(src).expect("the contract must parse");
    let program = metalogos::compiler::Compiler::new()
        .compile(declarations)
        .expect("the contract must compile");
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
        .expect("VM must run the sim contract")
        .expect("the contract produces an output")
}

#[test]
fn n1070_parity_tw_vm_identical() {
    // The unique subjects (the registry is process-global); the JSON
    // indexing form "0.id" — json_get over a List element (the flat
    // vocabulary path).
    let subj = unique("n1070-parity");
    let src = SEARCH_CONTRACT.replace("SUBJ", &subj);
    assert_eq!(run_tw(&src), run_vm(&src), "TW and VM must agree");
}

// ── 6. The unit seams (the mutant-killable surface) ──

#[test]
fn n1070_unit_tokenizer_folds() {
    // The case fold + the script fold + the punctuation split.
    let toks = metalogos::builtins::sim_env::tokenize_for_test("Привет, WORLD 12!");
    assert_eq!(
        toks,
        vec!["привет".to_string(), "world".to_string(), "12".to_string()]
    );
}

#[test]
fn n1070_unit_snippet_window_is_bounded() {
    let terms: std::collections::BTreeSet<String> = ["needle".to_string()].into_iter().collect();
    let text = format!("{}needle{}", "a".repeat(500), "b".repeat(500));
    let snip = metalogos::builtins::sim_env::make_snippet_for_test(&text, &terms);
    assert!(snip.contains("needle"));
    assert!(snip.chars().count() <= metalogos::builtins::sim_env::SIM_SNIPPET_MAX_CHARS + 2);
}

#[test]
fn n1070_unit_links_dedup_and_order() {
    let links = metalogos::builtins::sim_env::extract_links(
        "see [[alpha]] then [[beta]] and [[alpha]] again",
    );
    assert_eq!(links, vec!["alpha".to_string(), "beta".to_string()]);
    assert!(metalogos::builtins::sim_env::extract_links("unclosed [[link").is_empty());
    assert!(metalogos::builtins::sim_env::extract_links("[[]] empty").is_empty());
}
