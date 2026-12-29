// ── Naryad №1157 (issue #2437) F2 — the runtime twin of the program
// struct `headers` gate ──────────────────────────────────────────────
//
// The static lane (metalogos::audit::check_program_struct_headers, pinned
// in tests/naryad_1157_redact_key_strict.rs) refuses the `headers` field
// of a PROGRAM struct literal at compile time. This test pins the runtime
// twin: a route that RETURNS a program-built struct carrying `headers`
// gets the loud typed [HTTP_HEADER_NOT_ALLOWED] 500 refusal at the
// response boundary (value_to_response) — the struct NEVER stringifies
// into the body silently (the red-team p21/p21b latent form), and no
// backend step can ever materialize its header list (fail-closed by
// construction, one rule — two lanes).

use metalogos_server::server::ServeBackend;

async fn start_server(
    source: &str,
    backend: ServeBackend,
) -> (
    u16,
    tokio::task::JoinHandle<Result<(), Box<dyn std::error::Error + Send + Sync>>>,
) {
    metalogos_server::server::run_test_server_with_backend(source, backend)
        .await
        .expect("test server should start")
}

async fn http_get(port: u16, path: &str) -> (u16, String) {
    let url = format!("http://127.0.0.1:{port}{path}");
    let resp = reqwest::get(&url)
        .await
        .expect("GET request should succeed");
    let status = resp.status().as_u16();
    let body = resp.text().await.expect("response body should be readable");
    (status, body)
}

const STRUCT_HEADERS_ROUTE: &str = r#"
mlogserver { port: 0 host: "127.0.0.1"
  route "/smuggle" method = GET {
    let r = { status: 200, body: "smuggle?", content_type: "text/plain", headers: ["X-Evil: injected"] }
    return r
  }
}
"#;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn n1157_f2_runtime_struct_headers_refuse_loud_on_both_backends() {
    for backend in [ServeBackend::Interpreter, ServeBackend::Vm] {
        let (port, handle) = start_server(STRUCT_HEADERS_ROUTE, backend).await;
        let (status, body) = http_get(port, "/smuggle").await;
        handle.abort();
        assert_eq!(
            status, 500,
            "the struct-headers route refuses loudly ({backend:?}); body: {body}"
        );
        assert!(
            body.contains("[HTTP_HEADER_NOT_ALLOWED]"),
            "the typed stamp rides the wire refusal ({backend:?}): {body}"
        );
        assert!(
            body.contains("kernel-only"),
            "the refusal names the remedy shape ({backend:?}): {body}"
        );
        // The smuggled header never becomes a wire header on ANY shape:
        // the body carries the refusal message, not the forged content.
        assert!(
            !body.contains("injected"),
            "the smuggled value must not reach the wire ({backend:?}): {body}"
        );
    }
}
