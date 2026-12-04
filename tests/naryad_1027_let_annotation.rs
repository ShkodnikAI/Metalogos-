// ── tests/naryad_1027_let_annotation.rs ──────────────────────────────
// №1027 (issue #2129, пакет M1-6, внешний аудит «Проба» 28.11.2026 —
// факт 2): the grammar carried NO annotation slot on the let binding —
// `let raw: String<public, untrusted> = exec_argv(...)` was a parse
// error (the audit's exact reproduction), while the SAME annotation
// worked on the entity declarations and the pattern parameters (№322).
//
// The fix pins:
//   - the audit's probe PARSES (the grammar slot `let_ann` — the SAME
//     shape the entity declarations carry);
//   - an annotated UNTRUSTED let into a public channel refuses at
//     `check` (the №978 source × the declared label — the label-machine
//     join);
//   - the STRENGTHENING rule: an annotation may only STRENGTHEN the
//     actual label — the weakening declaration (`public, trusted` on
//     an exec return) is the LOUD [LABEL_ANNOTATION] error (the silent
//     downgrade ban; the sanctioned lowering stays the sanitizer path);
//   - the sanitizer path composes: `let clean: String<public, trusted>
//     = redact(r, "hash_only")` passes (the sanitizer restores the
//     integrity, the annotation declares the reached label);
//   - an unannotated let parses exactly as before (the corpus ban);
//   - the type-only annotation (`let x: String = ...`) parses (the
//     entity-form parity).
#![allow(clippy::disallowed_methods)]

use metalogos::audit::audit_category_a;

fn check_ok(src: &str) -> Vec<(String, String)> {
    let decls = metalogos::parser::parse(src.trim()).expect("parses");
    audit_category_a(&decls, "")
        .into_iter()
        .map(|f| (f.check_id.to_string(), f.message))
        .collect()
}

/// The audit's exact probe: `let raw: String<public, untrusted> =
/// exec_argv(...)` — used to be a parse error, now parses AND the
/// declared untrusted flows into respond as the loud refusal.
#[test]
fn n1027_audit_probe_parses_and_refuses() {
    let src = r#"
pattern P(d: String) -> String {
  let raw: String<public, untrusted> = exec_argv("/bin/echo", ["evidence-from-engine"])
  respond("200 OK", raw)
  return "sent"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = check_ok(src);
    let hit = fs
        .iter()
        .find(|(id, _)| id == "HTML_INJECTION")
        .expect("the annotated untrusted let must refuse in a public channel");
    let (_, msg) = hit;
    assert!(
        msg.contains("untrusted-egress"),
        "the integrity threshold is named: {}",
        msg
    );
}

/// The STRENGTHENING rule: an annotation weaker than the actual label
/// is the loud error — annotations must not become a quiet way to shed
/// untrusted.
#[test]
fn n1027_weakening_annotation_refuses_loudly() {
    let src = r#"
pattern P(d: String) -> String {
  let raw: String<public, trusted> = exec("echo evidence")
  respond("200 OK", raw)
  return "sent"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let decls = metalogos::parser::parse(src.trim()).expect("parses");
    let result = metalogos::semantic::check_program(&decls);
    let err = result
        .errors
        .iter()
        .find(|e| e.message.contains("LABEL_ANNOTATION"))
        .expect("the weakening annotation must be the loud error");
    assert!(
        err.message.contains("may only STRENGTHEN"),
        "the ban is stated in the message: {}",
        err.message
    );
    assert!(
        err.message.contains("public, untrusted"),
        "the actual label is named: {}",
        err.message
    );
}

/// The sanitizer path composes: redact restores the integrity, the
/// annotation declares the reached label — no refusal, no weakening.
#[test]
fn n1027_sanitizer_path_passes_with_annotation() {
    let src = r#"
pattern P(d: String) -> String {
  let r = http_get("http://127.0.0.1:9/")
  let clean: String<public, trusted> = redact(r, "hash_only")
  write_file("probe-tmp/n1027_clean.txt", clean)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = check_ok(src);
    let bad = fs
        .into_iter()
        .filter(|(id, _)| id == "TAINT_PERSISTENCE" || id == "SECRET_LEAK")
        .count();
    assert_eq!(
        bad, 0,
        "the sanitizer reaches the declared label — the annotated let stays legal"
    );
}

/// An unannotated let parses and behaves EXACTLY as before (the
/// corpus compatibility ban).
#[test]
fn n1027_unannotated_let_unchanged() {
    let src = r#"
pattern P(name: String) -> String {
  let greeting = "hello " + name
  write_file("probe-tmp/n1027_plain.txt", greeting)
  return greeting
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = check_ok(src);
    let bad = fs
        .into_iter()
        .filter(|(id, _)| {
            id == "TAINT_PERSISTENCE" || id == "SECRET_LEAK" || id == "SINK_CLEARANCE"
        })
        .count();
    assert_eq!(bad, 0, "the unannotated let keeps the pre-№1027 behavior");
}

/// The type-only annotation (`let x: String = ...`) parses — the
/// entity-form parity (the label part stays optional).
#[test]
fn n1027_type_only_annotation_parses() {
    let src = r#"
pattern P(name: String) -> String {
  let greeting: String = "hello " + name
  return greeting
}
flow Main { input: String = "x" -> P -> output }
"#;
    // The parse must succeed (no panic) — the audit's probe shape minus
    // the label part.
    let decls = metalogos::parser::parse(src.trim()).expect("the type-only let annotation parses");
    let fs = audit_category_a(&decls, "")
        .into_iter()
        .map(|f| f.check_id.to_string())
        .collect::<Vec<_>>();
    assert!(
        !fs.iter().any(|id| id == "HTML_INJECTION"),
        "the trusted literal stays trusted under the type-only annotation"
    );
}

/// The strengthening annotation is legal and effective: a labeled
/// parameter's value flows through an annotated let, the stricter
/// declared label wins in the refusal naming.
#[test]
fn n1027_strengthening_annotation_composes() {
    let src = r#"
pattern P(raw: String<public, untrusted>) -> String {
  let pinned: String<public, untrusted> = raw
  respond("200 OK", pinned)
  return "sent"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = check_ok(src);
    assert!(
        fs.iter().any(|(id, _)| id == "HTML_INJECTION"),
        "the strengthening annotation keeps the refusal (the join of equal labels)"
    );
}
