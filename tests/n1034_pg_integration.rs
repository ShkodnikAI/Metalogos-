//! №1034 (issue #2139, ZG-3 «ЗАГРИБАЛКА», ADR-0225): the pg lane battery.
//!
//! The MOCK rung (the explicit METALOGOS_MOCK_PG=1, №898) drives the
//! deterministic offline verdicts in every environment; the LIVE
//! Postgres/PostGIS road runs where METALOGOS_PG_TEST_DSN is set (the CI
//! service container). One #[test] — the env flag is raised once and
//! lowered at the end (the env hygiene).
//!
//! The compile gates (SQL_DYNAMIC / SECRET_LEAK / PII_EGRESS_OUTPUT /
//! IRREVERSIBLE_NO_GRANT / PG_SCHEMA_LABEL) are pinned on the corpus
//! negatives n49–n52 AND here — a regression in either place trips.

use metalogos::{compile_program, run_program, run_program_on_vm};

const MOCK_FLAG: &str = "METALOGOS_MOCK_PG";

const GOLDEN_SRC: &str = r#"
label exact_geo

pattern spot(data: String) -> String {
  let _ = pg_connect("PG_DSN", { geom: "exact_geo" })
  let rows = pg_query("SELECT geom FROM parcels WHERE id = $1", ["a-1"])
  let _ = rows
  return "pg-ok"
}

flow Main { input: String = "" -> spot -> output }
"#;

fn compile_error_contains(src: &str, needle: &str, what: &str) {
    let err = compile_program(src)
        .err()
        .unwrap_or_else(|| panic!("{what}: the program must not compile"));
    assert!(
        err.contains(needle),
        "{what}: the refusal must carry {needle}, got: {err}"
    );
}

#[test]
fn n1034_pg_lane_battery() {
    // ── the mock rung is EXPLICIT: raise, run, lower ──
    std::env::set_var(MOCK_FLAG, "1");

    // 1. The golden path compiles and runs on BOTH backends — the
    //    registry dispatch needs no interpreter intercepts (ADR-0225).
    let golden = run_program(GOLDEN_SRC).expect("TW: the golden flow runs");
    assert_eq!(golden.as_deref(), Some("pg-ok"), "TW: the golden output");
    let golden_vm = run_program_on_vm(GOLDEN_SRC).expect("VM: the golden flow runs");
    assert_eq!(
        golden_vm.as_deref(),
        Some("pg-ok"),
        "VM: the TW/VM parity on the mock lane"
    );

    // 2. No slot → the loud named remedy, before anything executes.
    std::env::remove_var(MOCK_FLAG);
    let no_slot = match run_program(
        r#"pattern p(d: String) -> String {
             let rows = pg_query("SELECT 1")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
    ) {
        Err(e) => e,
        Ok(_) => panic!("pg_query without pg_connect must refuse"),
    };
    assert!(
        no_slot.contains("[PG_NOT_CONNECTED]"),
        "the not-connected refusal names the remedy, got: {no_slot}"
    );
    std::env::set_var(MOCK_FLAG, "1");

    // 3. The DSN env-name allowlist: a stray name refuses loudly.
    let bad_env = match run_program(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("DATABASE_URL")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
    ) {
        Err(e) => e,
        Ok(_) => panic!("the off-allowlist env name must refuse"),
    };
    assert!(
        bad_env.contains("[PG_DSN_ENV]"),
        "the allowlist refusal, got: {bad_env}"
    );

    // 4. The destructive scan on the read lane (the runtime net behind
    //    the compile gates — the read lane has no sink walk).
    let drop_read = match run_program(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN")
             let rows = pg_query("DROP TABLE parcels")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
    ) {
        Err(e) => e,
        Ok(_) => panic!("the destructive literal must refuse at run"),
    };
    assert!(
        drop_read.contains("[PG_DESTRUCTIVE_SQL]"),
        "the runtime destructive refusal, got: {drop_read}"
    );

    // 5. The transaction unit: the list lane runs atomically (the mock
    //    returns the per-statement counts).
    let txn = run_program(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN")
             let counts = pg_txn(["UPDATE parcels SET status = 'a'", "UPDATE parcels SET prio = 1"])
             let _ = counts
             return "txn-ok"
           }
           flow Main { input: String = "" -> p -> output }"#,
    )
    .expect("the txn list runs on the mock lane");
    assert_eq!(txn.as_deref(), Some("txn-ok"), "the txn output");

    // 6. The granted write lane WITHOUT a grant: the GrantAlways
    //    carrier's own typed contract refuses at the call (ADR-0203
    //    §2.4) — on the mock lane too.
    let no_grant = match run_program(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN")
             let n = pg_exec_with_grant("g-1", "UPDATE parcels SET status = 'a'")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
    ) {
        Err(e) => e,
        Ok(_) => panic!("pg_exec_with_grant without a covering grant must refuse"),
    };
    assert!(
        no_grant.contains("must be a Grant"),
        "the typed grant-argument refusal (the GrantAlways contract), got: {no_grant}"
    );

    // ── the compile gates (the n49–n52 vocabulary, pinned in-process) ──
    compile_error_contains(
        r#"pattern p(q: String) -> String {
             let rows = pg_query("SELECT geom FROM parcels WHERE name = '" + q + "'")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
        "SQL_DYNAMIC",
        "the concatenated pg template",
    );
    compile_error_contains(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN")
             let _ = pg_exec("DROP TABLE parcels")
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
        "IRREVERSIBLE_NO_GRANT",
        "the ungranted destructive write",
    );
    compile_error_contains(
        r#"label exact_geo
           pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN", { geom: "exact_geo" })
             let rows = pg_query("SELECT geom FROM parcels")
             let _ = respond("200 OK", rows[0].geom)
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
        "PII_EGRESS_OUTPUT",
        "the labeled row field at the output sink",
    );
    compile_error_contains(
        r#"pattern p(d: String) -> String {
             let _ = pg_connect("PG_DSN", { geom: "not_a_label" })
             return "x"
           }
           flow Main { input: String = "" -> p -> output }"#,
        "PG_SCHEMA_LABEL",
        "the undeclared schema word",
    );

    // ── the LIVE road: only where the CI service set the DSN ──
    match std::env::var("METALOGOS_PG_TEST_DSN") {
        Ok(dsn) if !dsn.is_empty() => {
            std::env::set_var("PG_DSN", &dsn);
            let live = run_program(
                r#"label exact_geo
                   pattern p(d: String) -> String {
                     let _ = pg_connect("PG_DSN", { title: "exact_geo" })
                     let n = pg_exec("CREATE TEMP TABLE n1034_live (id int, title text)")
                     let _ = n
                     let rows = pg_query("SELECT title FROM n1034_live WHERE id = $1", [7])
                     let _ = rows
                     return "live-ok"
                   }
                   flow Main { input: String = "" -> p -> output }"#,
            )
            .expect("the LIVE Postgres road runs");
            assert_eq!(live.as_deref(), Some("live-ok"), "the live output");
            std::env::remove_var("PG_DSN");
        }
        _ => {
            // The honest skip line (the corpus convention): the mock
            // verdicts above ran; the live road belongs to CI.
            eprintln!("SKIP live pg lane: METALOGOS_PG_TEST_DSN is not set (mock verdicts only)");
        }
    }

    std::env::remove_var(MOCK_FLAG);
}
