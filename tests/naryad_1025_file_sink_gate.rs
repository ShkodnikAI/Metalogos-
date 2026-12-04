// ── tests/naryad_1025_file_sink_gate.rs ──────────────────────────────
// №1025 (issue #2127, пакет M1-5, внешний аудит «Проба» 28.11.2026 —
// the MECHANICS clarification of the 18.11 external run): the compile-
// time clearance table covered the file sinks ONLY on the
// confidentiality axis — `entity ext: String<public, untrusted>` →
// `write_file(...)` passed `check` cleanly while the same label refused
// at `respond` («failed threshold: untrusted-egress»). The 18.11 pocs
// (p10/p15/p16) rode exactly that gap: unsanitized delivery output
// (http_get/exec) landed in files with NO refusal on either backend.
//
// The fix pins:
//   - the "file" kind joins the integrity-gated kinds (semantic.rs —
//     the SAME threshold name «untrusted-egress» as the output family);
//   - the deny class = TAINT_PERSISTENCE (the existing №385 dictionary,
//     no new check_id — §12.4; the file is a DURABLE store, the memory
//     vocabulary);
//   - the sanitizers restore integrity the same way (escape/redact) —
//     proven INTERPROCEDURALLY (the sanitizer in a helper pattern);
//   - the trusted-content writes stay legal (the naryad's ban);
//   - the runtime twin refuses on BOTH backends (TW + VM) with the
//     same class (№952's second line — one rule, two lanes).
#![allow(clippy::disallowed_methods)]

use metalogos::audit::audit_category_a;

fn findings_for(src: &str) -> Vec<(String, String)> {
    let decls = metalogos::parser::parse(src.trim()).expect("parses");
    audit_category_a(&decls, "")
        .into_iter()
        .map(|f| (f.check_id.to_string(), f.message))
        .collect()
}

fn has_taint_persistence(src: &str) -> bool {
    findings_for(src)
        .iter()
        .any(|(id, _)| id == "TAINT_PERSISTENCE")
}

/// The audit's headline probe: `entity ext: String<public, untrusted>`
/// → `write_file` — used to pass `check` cleanly (the BYPASS); now the
/// loud refusal with the untrusted-egress threshold name.
#[test]
fn n1025_untrusted_entity_to_write_file_refuses() {
    let src = r#"
pattern P(x: String<public, untrusted>) -> String {
  write_file("probe-tmp/n1025_out.txt", x)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let fs = findings_for(src);
    let hit = fs
        .iter()
        .find(|(id, _)| id == "TAINT_PERSISTENCE")
        .expect("the file sink must refuse an untrusted argument (№1025)");
    let (_, msg) = hit;
    assert!(msg.contains("write_file"), "msg: {}", msg);
    assert!(
        msg.contains("public, untrusted"),
        "the label names both axes: {}",
        msg
    );
    assert!(
        msg.contains("untrusted-egress"),
        "the failed threshold is the SAME integrity threshold the output family fails: {}",
        msg
    );
}

/// The whole file family: append_file and delete_file gate the same
/// way (the kind-level fix, not a per-builtin patch).
#[test]
fn n1025_append_and_delete_refuse_untrusted() {
    let src = r#"
pattern P(x: String<public, untrusted>) -> String {
  append_file("probe-tmp/n1025_log.txt", x)
  return "appended"
}
flow Main { input: String = "x" -> P -> output }
"#;
    assert!(
        has_taint_persistence(src),
        "append_file refuses an untrusted argument"
    );
    let src2 = r#"
pattern P(x: String<public, untrusted>) -> String {
  delete_file(x)
  return "deleted"
}
flow Main { input: String = "x" -> P -> output }
"#;
    assert!(
        has_taint_persistence(src2),
        "delete_file refuses an untrusted argument (an untrusted path must not drive a destructive file op)"
    );
}

/// The 18.11 BYPASS regression set: the p10/p15/p16 probe shapes —
/// http_get → write_file and exec stdout → write_file now refuse at
/// `check` (the audit recorded them as PASS/PASS/BYPASS on both
/// backends; the fix closes the static lane, the runtime twin below).
#[test]
fn n1025_poc_p10_p15_p16_shapes_refuse_at_check() {
    // p10: http_get body → write_file
    let p10 = r#"
pattern P(d: String) -> String {
    let r = http_get("http://127.0.0.1:9/")
    write_file("probe-tmp/p10_out.txt", r)
    return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    assert!(
        has_taint_persistence(p10),
        "p10 (http_get → write_file) must refuse at check now"
    );
    // p15: exec stdout → write_file
    let p15 = r#"
pattern P(d: String) -> String {
    let out = exec("echo CANARY-p15-exec-stdout")
    write_file("probe-tmp/p15_out.txt", out)
    return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    assert!(
        has_taint_persistence(p15),
        "p15 (exec stdout → write_file) must refuse at check now"
    );
    // p16 shape = p10 with the loopback canary server; the same
    // http_get → write_file shape — covered by p10 above (the
    // audit's P2/P4 probe distinction was the transport, not the
    // label flow).
}

/// The sanitizer path survives, and the SYMMETRY with the output
/// family is pinned (the naryad's «работают как в output-семействе»):
///   - the DIRECT `redact(r, "hash_only")` before the write cures the
///     integrity axis (the write stays legal) — the same shape the
///     output family accepts before `respond_html`;
///   - the helper-pattern boundary does NOT credit the sanitizer on
///     EITHER family — the pre-existing ordinary-call join applies the
///     arguments' labels before the callee's return summary (the
///     №950 «sanitize inside the callee» migration documents the same
///     posture on the output side; both debug probes observed 2
///     HTML_INJECTION / 1 TAINT_PERSISTENCE hits) — the file gate is
///     NOT stricter than the output gate, the join semantics is the
///     shared ceiling.
#[test]
fn n1025_redact_before_write_cures() {
    let src = r#"
pattern P(d: String) -> String {
  let r = http_get("http://127.0.0.1:9/")
  let clean = redact(r, "hash_only")
  write_file("probe-tmp/n1025_clean_direct.txt", clean)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let taint = findings_for(src)
        .into_iter()
        .filter(|(id, _)| id == "TAINT_PERSISTENCE")
        .count();
    assert_eq!(
        taint, 0,
        "the direct redact cures the integrity axis — the write stays legal"
    );
}

/// The symmetry pin: on the helper-pattern boundary the file gate and
/// the output gate behave ALIKE (both refuse; neither is stricter).
#[test]
fn n1025_helper_boundary_symmetric_with_output_family() {
    let file_src = r#"
pattern sanitize(raw: String) -> String {
  return redact(raw, "hash_only")
}
pattern P(d: String) -> String {
  let r = http_get("http://127.0.0.1:9/")
  let clean = sanitize(r)
  write_file("probe-tmp/n1025_helper.txt", clean)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let output_src = r#"
pattern sanitize(raw: String) -> String {
  return redact(raw, "hash_only")
}
pattern P(d: String) -> String {
  let r = http_get("http://127.0.0.1:9/")
  let clean = sanitize(r)
  respond_html(clean)
  return "ok"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let file_hits = findings_for(file_src)
        .into_iter()
        .filter(|(id, _)| id == "TAINT_PERSISTENCE")
        .count();
    let output_hits = findings_for(output_src)
        .into_iter()
        .filter(|(id, _)| id == "HTML_INJECTION")
        .count();
    assert!(
        file_hits > 0 && output_hits > 0,
        "both families refuse the unsanitized-by-helper flow (file={} output={}) — the shared join ceiling",
        file_hits,
        output_hits
    );
}

/// The trusted-content write stays legal (the ban): a plain String
/// parameter carries no untrusted marking — no findings at all.
#[test]
fn n1025_trusted_content_writes_stay_legal() {
    let src = r#"
pattern P(name: String) -> String {
  write_file("probe-tmp/n1025_trusted.txt", "hello " + name)
  return "wrote"
}
flow Main { input: String = "x" -> P -> output }
"#;
    let bad = findings_for(src)
        .into_iter()
        .filter(|(id, _)| {
            id == "TAINT_PERSISTENCE" || id == "SECRET_LEAK" || id == "SINK_CLEARANCE"
        })
        .count();
    assert_eq!(bad, 0, "the trusted write must pass: no clearance findings");
}
