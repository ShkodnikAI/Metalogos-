// Naryad #475 (issue #723): the fs_gate ratchet (clippy disallowed-methods)
// targets PRODUCTION I/O paths. This test file exercises the REAL filesystem
// for fixtures and assertions by design — the allow is scoped to this file.
#![allow(clippy::disallowed_methods)]

// ── Block 4: the cross-check — VM (the executor) vs the TW oracle ──
// Runs .mlog programs through interpreter (tree-walking) and VM,
// comparing outputs. JIT is experimental (ADR-0073) — skipped.
//
// №373 (ADR-0141 Stage 2 parity gate): the VM is NO LONGER experimental
// for Match / block if-else / binop / PRNG / Bool-formatting — all Stage-1
// gaps are closed (№369–№372). The ONLY sanctioned exclusions below are
// (a) negative-test contracts (designed to fail) and (b) candle-feature-
// gated examples (fail identically on both backends without the feature;
// covered by the candle-tests job). The frozen exclusion list is asserted
// by tests/naryad_373_parity_gate.rs — adding a new `continue` statement here
// FAILS that test loudly.
//
// Discrepancies are red tests — each mismatch is a separate assertion.
// Collects ALL mismatches, then fails if any exist.

use std::fs;
use std::path::{Path, PathBuf};

/// Execute via tree-walking interpreter.
fn run_tw(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    metalogos::run_program_with_dir(source, base_dir.to_path_buf())
}

/// Execute via bytecode VM.
fn run_vm(source: &str, base_dir: &Path) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(base_dir.to_path_buf());
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// Trim trailing whitespace from an Option<String>.
fn trim_opt(s: &Option<String>) -> String {
    s.as_deref()
        .map(|v| v.trim_end().to_string())
        .unwrap_or_default()
}

/// №385: an optional per-example environment sidecar `examples/X.env`
/// (KEY=VALUE lines, `#` comments allowed) is applied before running BOTH
/// backends and removed afterwards — so the TW↔VM parity gate compares the
/// fault-injected run (e.g. `METALOGOS_MOCK_LLM_FAULT=timeout`) on both
/// backends, not a faultless one. The suite runs sequentially in-process.
fn sidecar_env(mlog_path: &Path) -> Vec<(String, String)> {
    let sidecar = mlog_path.with_extension("env");
    if !sidecar.exists() {
        return Vec::new();
    }
    fs::read_to_string(&sidecar)
        .unwrap_or_else(|e| panic!("cannot read env sidecar {:?}: {}", sidecar, e))
        .lines()
        .filter(|l| !l.trim_start().starts_with('#') && !l.trim().is_empty())
        .map(|l| {
            let (k, v) = l
                .split_once('=')
                .unwrap_or_else(|| panic!("bad env sidecar line in {:?}: {}", sidecar, l));
            (k.trim().to_string(), v.trim().to_string())
        })
        .collect()
}

/// Find all .mlog files with .expected files.
/// Skips negative-test contracts (e.g. p50_unknown_fn) that are designed
/// to produce errors — crosscheck only tests valid programs.
fn collect_pairs(examples_dir: &Path) -> Vec<(PathBuf, PathBuf)> {
    let mut pairs = Vec::new();
    if let Ok(entries) = fs::read_dir(examples_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if let Some(ext) = path.extension() {
                if ext == "mlog" {
                    let name = path.file_name().unwrap_or_default().to_string_lossy();
                    // Skip negative-test contracts (designed to produce errors)
                    if name.contains("unknown_fn") || name.contains("wrong_") {
                        continue;
                    }
                    // №369 (ADR-0141 Stage 1.1): the p_match_switch exclusion
                    // is LIFTED — Match statement + match_expr compile to
                    // bytecode natively, and the example now runs end-to-end
                    // (flow Main drives all four patterns), so TW↔VM parity
                    // is asserted by the regular crosscheck below.
                    // №371 (ADR-0141 Stage 1.3): the p118_collection_utils
                    // exclusion is LIFTED. The VM's eval_binop now mirrors the
                    // TW interpreter exactly: same opaque-type restriction on
                    // `+`, same MAX_STRING_LENGTH (1 MB) limit, and the same
                    // loud messages for heterogeneous operands (List + String
                    // errors identically in both backends). The example runs
                    // end-to-end on both backends with identical output, so
                    // TW↔VM parity is asserted by the regular crosscheck.
                    // №372 (ADR-0141 Stage 1.4): the reflex_math exclusion
                    // is LIFTED. PRNG: random_seed/random route through the
                    // SHARED registry (src/builtins/math.rs thread-local
                    // xorshift64 state) on BOTH backends — identical seed
                    // yields identical sequences (the "VM has no PRNG state"
                    // comment was stale). Bool→String: VM comparisons now
                    // produce Value::Bool (eval_cmp), so to_string prints
                    // "true"/"false" exactly like TW. TW↔VM parity asserted
                    // by the regular crosscheck below.
                    // Наряд №199 (ADR-0121): reflex_train_predict.mlog is now
                    // supported on the VM! The exclusion has been removed and
                    // the test runs on both backends. The VM intercepts
                    // reflex_train/reflex_predict in call_builtin (before the
                    // generic builtin fallback), routes to the VM's own
                    // reflex_registry via the shared dispatch functions in
                    // src/builtins/reflex.rs. Determinism is verified by
                    // tests/naryad_199_vm_matches_tw_determinism.rs.
                    //
                    // All reflex_* exclusions have been removed (Наряды №199-205).
                    // The VM now supports all reflex_* builtins with byte-for-byte
                    // TW parity.
                    // Наряд №204 (ADR-0121 stage 2): reflex_introspect.mlog
                    // now supported on the VM! reflex_metrics/reflex_list are
                    // intercepted in call_builtin. The exclusion has been
                    // removed.
                    //
                    // Наряд №204 (ADR-0121 stages 3-4): reflex_seq and
                    // reflex_gen examples are candle-feature-gated. The
                    // crosscheck job runs without candle, so these examples
                    // would fail with "the 'candle' feature is not enabled"
                    // on both backends — the error messages may differ, so
                    // skip them in the no-candle crosscheck. The candle-tests
                    // job (Наряд №200) verifies these examples under candle.
                    if name == "reflex_seq_declare.mlog"
                        || name == "reflex_seq_mixed_error.mlog"
                        || name == "reflex_seq_missing_labels_error.mlog"
                        || name == "reflex_seq_train_predict.mlog"
                        || name == "reflex_seq_transformer_block.mlog"
                        || name == "reflex_seq_gqa.mlog"
                        || name == "reflex_seq_stacked.mlog"
                        || name == "reflex_seq_gqa_stack.mlog"
                        || name == "reflex_gen_declare.mlog"
                        || name == "reflex_gen_from_text.mlog"
                        || name == "reflex_batch_train.mlog"
                    // ADR-0192 (N5, gh#1215): n5_html_tender.mlog is
                    // html-feature-gated (off by default). Without the
                    // feature `html_select` refuses LOUDLY on BOTH backends
                    // (the refusal wording is a registry constant, so the
                    // messages match — but the example is a positive
                    // contract, not a refusal one, so the crosscheck skips
                    // it). The feature-on lane: the html-tests CI job runs
                    // tests/naryad_n5_html_builtins.rs — its
                    // n5_golden_pair_tw_and_vm_identical leg asserts the
                    // TW/VM byte-identity of this very pair.
                    || name == "n5_html_tender.mlog"
                    // ADR-0192 (N6, gh#1216): n6_feed_parse.mlog is
                    // xml-feature-gated — same sanctioned class as the
                    // candle list and the html pair; the feature-on lane
                    // is the xml-tests CI job (the n6 contract test, H8).
                    || name == "n6_feed_parse.mlog"
                    // №513 (issue #797): p71_retry_demo declared
                    // call_proxy_with_retry referencing `env_get` — a
                    // function that existed in NEITHER backend. The TW
                    // compiled pattern bodies lazily, so the never-called
                    // pattern never failed and the real run's output was
                    // honestly empty (the .expected sidecar); the VM
                    // compiler refused the whole file with
                    // [UNDEFINED_FUNCTION] — a compile-time TW/VM
                    // asymmetry, not a program defect. №523 surfaced the
                    // dormant reference at the semantic gate, and the
                    // example was repaired to the real `env()` builtin
                    // (same naryad) — the reference is known to both
                    // backends now, so the exclusion is gone. (The №204
                    // posture: exclusions carry their reason; this
                    // removed exclusion keeps its record here.)
                    {
                        continue;
                    }

                    let expected = path.with_extension("expected");
                    if expected.exists() {
                        pairs.push((path, expected));
                    }
                }
            }
        }
    }
    pairs.sort_by(|a, b| a.0.file_name().cmp(&b.0.file_name()));
    pairs
}

/// Cross-check: TW vs VM for all golden examples.
/// Collects mismatches, then reports them all at once.
#[test]
fn crosscheck_tw_vs_vm_all_golden() {
    // Наряд №268: пример p100_mcp_echo через mcp_call спавнит fixture
    // MCP-сервер (tests/fixtures/mcp_echo_server.py) — требует exec-гейта
    // (№253-А). cargo test исполняет каждый tests/*.rs ОТДЕЛЬНЫМ процессом,
    // поэтому установка переменной здесь не влияет на другие тест-файлы;
    // внутри этого файла exec-gated пример один.
    std::env::set_var("METALOGOS_ALLOW_EXEC", "1");

    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    let examples_dir = Path::new(&manifest_dir).join("examples");
    let base_dir = examples_dir.parent().unwrap_or(Path::new("."));

    let pairs = collect_pairs(&examples_dir);
    assert!(
        !pairs.is_empty(),
        "no .mlog/.expected pairs found in examples/"
    );

    let mut passed: Vec<String> = Vec::new();
    let mut mismatches: Vec<(String, String, String)> = Vec::new(); // (name, tw, vm)
    let mut tw_errors: Vec<(String, String)> = Vec::new(); // (name, error)
    let mut vm_errors: Vec<(String, String)> = Vec::new(); // (name, error)

    for (mlog_path, _expected_path) in &pairs {
        let name = mlog_path
            .file_name()
            .unwrap_or_default()
            .to_str()
            .unwrap_or("?")
            .to_string();
        let source = fs::read_to_string(mlog_path)
            .unwrap_or_else(|e| panic!("cannot read {:?}: {}", mlog_path, e));

        // №385: same fault-injection env on BOTH backends — parity of the
        // error path is part of the parity contract.
        let env_vars = sidecar_env(mlog_path);
        for (k, v) in &env_vars {
            std::env::set_var(k, v);
        }
        let tw_result = run_tw(&source, base_dir);
        let vm_result = run_vm(&source, base_dir);
        for (k, _) in &env_vars {
            std::env::remove_var(k);
        }

        match (&tw_result, &vm_result) {
            (Ok(tw), Ok(vm)) => {
                let tw_trimmed = trim_opt(tw);
                let vm_trimmed = trim_opt(vm);
                if tw_trimmed == vm_trimmed {
                    passed.push(name);
                } else {
                    mismatches.push((name, tw_trimmed, vm_trimmed));
                }
            }
            (Ok(_), Err(e)) => {
                vm_errors.push((name, e.clone()));
            }
            (Err(e), Ok(_)) => {
                tw_errors.push((name, e.clone()));
            }
            (Err(e1), Err(e2)) => {
                // Both error — check if same error
                if e1 != e2 {
                    mismatches.push((name, format!("TW err: {}", e1), format!("VM err: {}", e2)));
                } else {
                    // Same error in both — acceptable
                    passed.push(name);
                }
            }
        }
    }

    // Report results
    eprintln!(
        "\n═══ Cross-check TW vs VM: {}/{} passed ═══",
        passed.len(),
        pairs.len()
    );

    if !mismatches.is_empty() {
        eprintln!("\n── Mismatches ({}): ──", mismatches.len());
        for (name, tw, vm) in &mismatches {
            eprintln!("  ✗ {}: TW={:?} VM={:?}", name, tw, vm);
        }
    }

    if !vm_errors.is_empty() {
        eprintln!("\n── VM errors ({}): ──", vm_errors.len());
        for (name, err) in &vm_errors {
            eprintln!("  ✗ {}: {}", name, err);
        }
    }

    if !tw_errors.is_empty() {
        eprintln!("\n── TW errors ({}): ──", tw_errors.len());
        for (name, err) in &tw_errors {
            eprintln!("  ✗ {}: {}", name, err);
        }
    }

    // Assertion: all 58 golden examples must match between TW and VM.
    // All discrepancies documented in ADR-0075 have been resolved (Наряд №36).
    assert!(
        mismatches.is_empty(),
        "{} TW vs VM mismatches found",
        mismatches.len()
    );
    assert!(vm_errors.is_empty(), "{} VM errors found", vm_errors.len());
    assert!(tw_errors.is_empty(), "{} TW errors found", tw_errors.len());
}

// ── №981 (issue #1995): the external-return cross-check — the TW/VM
// divergence on the external-return class must be caught by this gate,
// not by a reviewer's eye. The rule: a sink's value that carries
// EXTERNAL data arrives `public, untrusted` — the TW gate fires at the
// sink's arm head (before evaluation), the VM's after it (the stack
// machine evaluates the sink's arguments first), so:
//   - `exec` under `METALOGOS_ALLOW_EXEC=1` runs on BOTH backends and
//     both refuse on the LABEL of the return — the same marker, the
//     divergence-free contract;
//   - `http_post` refuses on both backends but at DIFFERENT layers (the
//     TW: the label line, pre-evaluation; the VM: the capability/SSRF
//     guard, pre-value) — the contract here is «both refuse, the flow
//     never executes», not «the same text» (the layering is pinned
//     honestly in tests/naryad_981_external_returns_runtime.rs).
#[test]
fn n981_crosscheck_the_exec_return_refuses_identically() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    std::env::set_var("METALOGOS_ALLOW_EXEC", "1");
    let src = r#"
pattern P(d: String) -> String {
  let _ = respond(exec("echo hi"))
  return "ok"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let base = Path::new("examples");
    let tw = run_tw(src, base);
    let vm = run_vm(src, base);
    for (backend, r) in [("TW", tw), ("VM", vm)] {
        let err = r.err().unwrap_or_else(|| {
            panic!("{backend}: the external return executed — no gate saw it (№981)")
        });
        assert!(
            err.contains("[SINK_CLEARANCE_RUNTIME]"),
            "{backend}: expected the same sink-clearance runtime refusal \
             on the external return (the divergence-free contract), got: {}",
            err
        );
    }
}

#[test]
fn n981_crosscheck_the_http_post_return_refuses_on_both_backends() {
    std::env::set_var("METALOGOS_STATIC_LABEL_GATE_OFF", "1");
    let src = r#"
pattern P(d: String) -> String {
  let _ = respond(http_post("http://127.0.0.1:1/x", "hi"))
  return "ok"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let base = Path::new("examples");
    let tw = run_tw(src, base);
    let vm = run_vm(src, base);
    for (backend, r) in [("TW", tw.clone()), ("VM", vm)] {
        assert!(
            r.is_err(),
            "{backend}: respond(http_post(…)) executed — the flow never \
             refuses on this backend (№981)"
        );
    }
    // The TW layer detail: the label line, before evaluation.
    let tw_err = tw.unwrap_err();
    assert!(
        tw_err.contains("[SINK_CLEARANCE_RUNTIME]"),
        "TW: expected the label line's refusal (pre-evaluation), got: {}",
        tw_err
    );
}

// ── F2 (№1115, issue #2326, the owner's verdict B): the redact runtime
// mirror is TWO-LANE since F2 (ADR-0156 §5). The rule: redact ≠
// declassification — the №326 registry's conservative policies
// (`pii`/`pii_strip`/`truncate`) keep the source conf, so
// `print(redact(private, "pii"))` refuses in BOTH lanes with the SAME
// runtime marker (`SINK_CLEARANCE_RUNTIME`, deny reason
// `PII_EGRESS_OUTPUT`) and the SAME floored label (`private, trusted`).
// The TW lane refused to run this shape before F2 (the walk kept the
// input literal's bottom label — the static passthrough reached the
// runtime gate); the VM refused since №952. This test IS the mutation
// detector for the mirror arm: remove the `redact` arm in
// `interpreter/labels.rs::label_of_call` and the TW leg here goes green
// → RED. The static lane stays green on this literal form — that is the
// p27-class static-only gap of the `max(Private)` floor, documented
// (not fixed) in F2 (ADR-0156 §5, the known-boundary note).
#[test]
fn n1115_crosscheck_redact_pii_floor_refuses_on_both_backends() {
    // NO env-var toggling here: the literal form is statically green, so
    // the static gate stays in its default state — the refusal below is
    // the RUNTIME second line firing under the honest posture (and the
    // process-global env must stay clean for the parallel legs — the
    // all-golden test shares this binary's process env).
    let src = r#"
entity note: String = "карта 4111 1111 1111 1111"
pattern SafeLog(note: String) -> String {
  let _ = print(redact(note, "pii"))
  return "ok"
}
flow Main { input: String = note -> SafeLog -> output }
"#;
    let base = Path::new("examples");
    let tw = run_tw(src, base);
    let vm = run_vm(src, base);
    for (backend, r) in [("TW", tw), ("VM", vm)] {
        let err = r.err().unwrap_or_else(|| {
            panic!("{backend}: print(redact(private, \"pii\")) executed — the №326 conservatism rule is not pinned on this backend (F2/№1115)")
        });
        assert!(
            err.contains("[SINK_CLEARANCE_RUNTIME]"),
            "{backend}: expected the sink-clearance runtime refusal, got: {}",
            err
        );
        assert!(
            err.contains("PII_EGRESS_OUTPUT"),
            "{backend}: expected the deny reason class PII_EGRESS_OUTPUT, got: {}",
            err
        );
        assert!(
            err.contains("private, trusted"),
            "{backend}: expected the floored label 'private, trusted' \
             (the redact_return_label floor, one rule two lanes), got: {}",
            err
        );
    }
}

// ── F2 (№1115) leg 2: the recalibrated ok_01 (the `all` policy — the
// legal «mask before sink» move, №326) is GREEN on BOTH backends. The
// fixture lives in examples/leak/ (outside this suite's scan), so the
// two-lane read is pinned here explicitly (п.3 of the F2 form).
#[test]
fn n1115_crosscheck_ok_01_all_policy_passes_on_both_backends() {
    // NO env-var toggling (the all-policy form is statically green; the
    // process env stays clean for the parallel legs of this binary).
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("examples")
        .join("leak")
        .join("ok_01_redact_pii_print.mlog");
    let src = fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    let base = Path::new("examples");
    for (backend, r) in [("TW", run_tw(&src, base)), ("VM", run_vm(&src, base))] {
        let out = r.unwrap_or_else(|e| {
            panic!(
                "{backend}: the recalibrated ok_01 (redact(note, \"all\")) \
                    refused — the legal mask-before-sink move must stay green \
                    on both lanes (F2/№1115), got: {}",
                e
            )
        });
        assert_eq!(
            trim_opt(&out),
            "masked",
            "{backend}: ok_01 output drifted (F2/№1115)"
        );
    }
}
