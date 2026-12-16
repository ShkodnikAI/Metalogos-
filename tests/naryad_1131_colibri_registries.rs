// ── tests/naryad_1131_colibri_registries.rs ─────────────────────────────
// №1131 (gh#2345, the wave COL-1 dispatch gh#2348 — naryad 2 of 4, P2,
// [security][core]): the ADR-0241 license fact-base (naryad №1130,
// checked 2026-12-15) turned into machine rows — the BACKEND_REGISTRY
// glm-5.2/glm-5.3-flash entries (the Llm class, the llama3/Ollama
// §7.5 registration shape) and the TEACHER_REGISTRY records with the
// named MIT output-training basis.
//
// The pin seams:
//   * the BACKEND_REGISTRY rows — class/pin/inputs discipline (the
//     PendingNo334 honest boundary, the text-only Llm shape, the named
//     license basis with the HF card + the сверка date);
//   * the TEACHER_REGISTRY records — the Osi class + the flag's named
//     basis, and the DEFAULT-DENY negative: the NonOsi glm-5.3 row
//     stays OUT (the InternVL3 lesson №408 held inside one family —
//     ADR-0241 §3/§6), so the gate refuses it by the no-record axis;
//   * the green path — `distill_teacher_gate_for` passes the two MIT
//     rows (the first non-mock text teachers, decision 3);
//   * the passports — the 1:1 mirror holds for the new rows (the №838
//     posture), the source names the external Colibri runtime (the
//     full form `JustVugg/colibri` — the ADR-0241 §4 name discipline).

#![allow(clippy::disallowed_methods)]

use metalogos::backends::{
    distill_teacher_gate_for, find_by_weights_id_ci, teacher_record, BackendClass, LicenseClass,
    ShaPin, BACKEND_REGISTRY, TEACHER_REGISTRY,
};
use metalogos::model_passport::{all_passports, passport_for, PassportPinKind};

const CHECK_DATE: &str = "2026-12-15";

#[test]
fn the_two_colibri_rows_join_the_llm_class() {
    for name in ["glm-5.2", "glm-5.3-flash"] {
        let e = find_by_weights_id_ci(name).unwrap_or_else(|| panic!("the {name} row exists"));
        assert_eq!(e.name, name, "{name}: the program-visible id matches");
        assert_eq!(e.class, BackendClass::Llm, "{name}: the Llm class");
        // The honest pin: the weights are served by the EXTERNAL Colibri
        // runtime (JustVugg/colibri) — never a fabricated hash (№334).
        assert!(
            matches!(e.pin, ShaPin::PendingNo334),
            "{name}: the pin must be PendingNo334, got {:?}",
            e.pin
        );
        // The class per the ACTUAL HF card declaration (ADR-0163 §2.1).
        assert_eq!(e.license, LicenseClass::Osi, "{name}: MIT is osi");
        // The named basis: the license, the HF card, the сверка date,
        // and the external-runtime shape (the llama3 note form).
        assert!(
            e.license_note.contains("MIT")
                && e.license_note.contains("osi")
                && e.license_note.contains("zai-org/")
                && e.license_note.contains(CHECK_DATE)
                && e.license_note.contains("JustVugg/colibri")
                && e.license_note.contains("not vendored in-tree"),
            "{name}: the license_note must carry the full named basis, got: {}",
            e.license_note
        );
        // Text-only (§3.2 «empty = text-only») — the Llm class consumes
        // no media input.
        assert!(
            e.inputs.is_empty(),
            "{name}: an Llm record stays text-only, got {:?}",
            e.inputs
        );
    }
    // The NonOsi sibling stays OUT (default-deny; ADR-0241 §6): the
    // exact weights_id `glm-5.3` is NOT registered — only the MIT rows
    // carry ids (`glm-5.2`, `glm-5.3-flash`).
    assert!(
        find_by_weights_id_ci("glm-5.3").is_none(),
        "glm-5.3 (NonOsi) must NOT join the registry — the ADR-0241 §6 boundary"
    );
    // The table discipline: the new rows restate the lowercase canon
    // and keep the registry unique (the in-file table tests re-check
    // the whole table; here the local seam).
    for e in BACKEND_REGISTRY
        .iter()
        .filter(|e| e.class == BackendClass::Llm)
    {
        assert_eq!(e.weights_id, e.weights_id.to_lowercase());
    }
}

#[test]
fn the_teacher_records_carry_the_named_mit_basis() {
    for backend in ["glm-5.2", "glm-5.3-flash"] {
        let t = teacher_record(backend)
            .unwrap_or_else(|| panic!("the {backend} teacher record exists (№1131)"));
        assert_eq!(t.weights_id, backend, "{backend}: the weights id matches");
        assert_eq!(
            t.license_class,
            LicenseClass::Osi,
            "{backend}: the class re-states the BACKEND_REGISTRY claim (MIT — osi)"
        );
        assert!(
            t.training_on_output_allowed,
            "{backend}: MIT grants output training — the flag is honest true"
        );
        assert!(
            t.note.contains("MIT")
                && t.note.contains("osi")
                && t.note.contains("zai-org/")
                && t.note.contains(CHECK_DATE)
                && t.note.contains("including as training data")
                && t.note.contains("JustVugg/colibri"),
            "{backend}: the note must carry the flag's named basis, got: {}",
            t.note
        );
        // The overlay discipline: the record re-states the class the
        // backend row already carries (the №975 test re-checks the
        // whole table; here the new rows locally).
        let b = find_by_weights_id_ci(backend).expect("the backend row");
        assert_eq!(b.license, t.license_class);
        assert_eq!(b.weights_id, t.weights_id);
    }
    // The count seam: exactly the two MIT rows joined.
    let colibri: Vec<_> = TEACHER_REGISTRY
        .iter()
        .filter(|t| t.note.contains("JustVugg/colibri"))
        .collect();
    assert_eq!(
        colibri.len(),
        2,
        "exactly the two MIT rows carry the Colibri basis"
    );
}

#[test]
fn the_teacher_gate_passes_the_mit_rows() {
    for backend in ["glm-5.2", "glm-5.3-flash"] {
        let t = distill_teacher_gate_for(backend)
            .unwrap_or_else(|e| panic!("{backend}: the green path must pass, got: {e}"));
        assert_eq!(t.license_class, LicenseClass::Osi);
        assert!(t.training_on_output_allowed);
    }
}

#[test]
fn the_teacher_gate_denies_glm_53_by_the_no_record_axis() {
    // The NonOsi sibling never got a record — the DEFAULT-DENY axis
    // fires (not the class axis): the message names the teacher and
    // the posture (ADR-0241 §6; decision 3).
    let err = distill_teacher_gate_for("glm-5.3")
        .expect_err("glm-5.3 has no teacher record — default-deny");
    assert!(
        err.contains("DISTILL_TEACHER_UNLICENSED"),
        "the rule id is named: {err}"
    );
    assert!(err.contains("glm-5.3"), "the teacher is named: {err}");
    assert!(
        err.contains("no teacher-registry record"),
        "the no-record axis is named: {err}"
    );
    assert!(err.contains("default-deny"), "the posture is named: {err}");
}

#[test]
fn the_colibri_passports_mirror_the_registration() {
    // The №838 1:1 posture holds for the new rows too.
    assert_eq!(
        all_passports().len(),
        BACKEND_REGISTRY.len(),
        "the passport table must mirror the registry 1:1 (the Colibri rows included)"
    );
    for name in ["glm-5.2", "glm-5.3-flash"] {
        let entry = find_by_weights_id_ci(name).expect("the row exists");
        let p = passport_for(name).unwrap_or_else(|| panic!("no passport for {name}"));
        assert_eq!(p.license, entry.license, "{name}: the class rides verbatim");
        assert_eq!(
            p.license_note, entry.license_note,
            "{name}: the note rides verbatim"
        );
        assert_eq!(
            p.pin_kind,
            PassportPinKind::Record,
            "{name}: PendingNo334 maps to the Record pin kind"
        );
        assert!(
            p.verify_integrity().is_ok(),
            "{name}: the passport passes its own integrity check"
        );
        // The honest source shape: the external runtime serves the
        // weights, the full form is named (the ADR-0241 §4 discipline),
        // and the verification date is the №1130 сверка date.
        assert!(
            p.source.contains("colibri") && p.source.contains("JustVugg/colibri"),
            "{name}: the source must name the Colibri runtime in full form, got: {}",
            p.source
        );
        assert_eq!(
            p.verified_at, CHECK_DATE,
            "{name}: the freshness anchor is the сверка date"
        );
    }
}
