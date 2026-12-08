// ── tests/naryad_1062_failover_semantics.rs ──────────────────────────
// Наряд №1062 (issue #2212, MX-002, внеочередной, P1, [llm][core]):
// the 403 retryable/advance semantics (ТЗ §9) + the failover events.
//
// The test harness is the justified №475 fs-ratchet class: the local
// stub servers and the trace-file assertions read/write the temp paths
// directly (no program-influenced I/O — the loopback-only stubs and
// the test-owned files).
#![allow(clippy::disallowed_methods)]
//
// Form (а): the retry/advance set is {429, 403, 5xx, timeout}. The
// legacy ladder RETRIES 403 (3 × 1/2/4s backoff — the observable change
// the naryad names); the SmartRouter advance on 403/503/timeout is
// PINNED (it was de-facto, never tested — the fact-base: grep `403` in
// the №880 battery = 0 hits). The failover events (fallback_used /
// provider_unavailable / provider_recovered) ride the bounded
// in-process ring: the `llm_failover_events()` builtin readout (the
// mlog-visible feed the UI consumes) + the METALOGOS_LLM_TRACE
// `llm.failover` file twin.
//
// The fail-closed №880 (ADR-0208 §4) contract is NOT weakened: the
// exhaustion verdict keeps the frozen form (the last test pins it).

use std::io::{Read as _, Write as _};
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// Serialize the whole file — the tests mutate the process-global LLM
/// state (the router, the env, the failover event ring).
static FILE_LOCK: Mutex<()> = Mutex::new(());

fn lock_file() -> std::sync::MutexGuard<'static, ()> {
    FILE_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// №401 hygiene: no test ever dials a real host — the dead rung is the
/// loopback port 1 (connect refused, deterministic, instant).
const DEAD_URL: &str = "http://127.0.0.1:1/v1/chat/completions";

/// The 200 body the vendorx rung's parser accepts (parse_openai_response:
/// choices[0].message.content).
const OK_BODY: &str = "{\"choices\":[{\"message\":{\"content\":\"stub-ok\"}}]}";

/// A local HTTP stub: answers every request with the NEXT status from
/// `statuses` (the last one repeats), counting hits. `slow` delays each
/// answer (the timeout-class rung). Loopback only — never a real host.
struct Stub {
    url: String,
    hits: Arc<AtomicUsize>,
}

fn spawn_stub(statuses: Vec<u16>, slow: Option<Duration>) -> Stub {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().expect("local addr");
    let hits = Arc::new(AtomicUsize::new(0));
    let hits_thread = hits.clone();
    let statuses = Arc::new(Mutex::new(statuses));
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut s) = stream else { continue };
            let mut buf = [0u8; 2048];
            let _ = s.read(&mut buf);
            if let Some(d) = slow {
                std::thread::sleep(d);
            }
            let n = hits_thread.fetch_add(1, Ordering::SeqCst);
            let st = {
                let seq = statuses.lock().unwrap_or_else(|e| e.into_inner());
                if seq.is_empty() {
                    500
                } else if n < seq.len() {
                    seq[n]
                } else {
                    *seq.last().unwrap()
                }
            };
            let body = if st == 200 { OK_BODY } else { "stub refusal" };
            let resp = format!(
                "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                st,
                match st {
                    200 => "OK",
                    403 => "Forbidden",
                    503 => "Service Unavailable",
                    _ => "Refused",
                },
                body.len(),
                body
            );
            let _ = s.write_all(resp.as_bytes());
            let _ = s.flush();
        }
    });
    Stub {
        url: format!("http://{}/v1/chat/completions", addr),
        hits,
    }
}

/// Serialize a source's llm {} declaration through from_config (the
/// №880 form).
fn router_for(source: &str) -> metalogos::llm::SmartRouter {
    let decls = metalogos::parser::parse(source).expect("llm decl must parse");
    let config = decls
        .iter()
        .find_map(|d| match d {
            metalogos::ast::Declaration::LlmConfig(c) => Some(c.clone()),
            _ => None,
        })
        .expect("llm decl present");
    metalogos::llm::SmartRouter::from_config(&config)
}

fn roster_with(url: &str) -> String {
    format!(
        "llm {{ failover: auto, providers: [{{alias: f, provider: vendorx, url: \"{}\"}}, {{alias: l, provider: local}}] }}",
        url
    )
}

/// The env mutations ride ONE file-wide lock (already held) + the
/// restore-on-drop guard.
struct EnvGuard {
    vars: Vec<&'static str>,
}

impl EnvGuard {
    fn set(var: &'static str, val: &str) -> Self {
        // Serialized under FILE_LOCK; the vars are the LLM config
        // surface, no other test reads them concurrently.
        std::env::set_var(var, val);
        EnvGuard { vars: vec![var] }
    }

    fn remove(var: &'static str) -> Self {
        std::env::remove_var(var);
        EnvGuard { vars: vec![var] }
    }
}

impl Drop for EnvGuard {
    fn drop(&mut self) {
        for v in &self.vars {
            std::env::remove_var(v);
        }
    }
}

// ── 1. The classifier contract (ТЗ §9 set membership) ───────────────

#[test]
fn n1062_classifier_403_is_not_fatal() {
    let _env = lock_file();
    // The advance/retry set.
    assert!(!metalogos::llm::is_client_error("(403): forbidden"));
    assert!(metalogos::llm::is_forbidden("(403): forbidden"));
    assert!(!metalogos::llm::is_client_error("(429): rate limit"));
    assert!(!metalogos::llm::is_client_error("(503): unavailable"));
    assert!(!metalogos::llm::is_client_error(
        "request failed: operation timed out"
    ));
    // The rest of 4xx stays fatal.
    assert!(metalogos::llm::is_client_error("(400): bad request"));
    assert!(metalogos::llm::is_client_error("(401): unauthorized"));
    assert!(metalogos::llm::is_client_error("(404): missing"));
    // The exact-code discipline: a body MENTIONING 403 under a 500
    // status is a 500, not a 403.
    assert!(!metalogos::llm::is_forbidden("(500): body says 403"));
    assert!(!metalogos::llm::is_forbidden("(4030): not a status"));
}

// ── 2. The legacy ladder RETRIES 403 (the named observable change) ──

#[test]
fn n1062_legacy_ladder_retries_403() {
    let _lock = lock_file();
    let stub = spawn_stub(vec![403], None);
    let _g0 = EnvGuard::set("METALOGOS_API_KEY", "stub-key");
    let _g1 = EnvGuard::remove("METALOGOS_MOCK_LLM");
    let _g2 = EnvGuard::set("METALOGOS_LLM_PROVIDER", "openai");
    let _g3 = EnvGuard::set("METALOGOS_OPENAI_BASE_URL", &stub.url);
    // The empty roster = the legacy lane (the create_llm_backend path).
    let router = router_for("llm { }");
    let verdict = router.call("ping", "pong", None, None);
    // Form (а): 4 attempts (1 + MAX_RETRIES 3), not the pre-№1062
    // single fatal shot. The verdict stays an honest refusal.
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        4,
        "403 must be retried by the ladder"
    );
    let err = verdict.expect_err("a 403-only provider exhausts");
    assert!(err.contains("403"), "the verdict names the status: {}", err);
}

// ── 3-5. The router advance on {403, 503, timeout} — PINNED ─────────

#[test]
fn n1062_router_advances_on_403() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    let stub = spawn_stub(vec![403], None);
    let router = router_for(&roster_with(&stub.url));
    let verdict = router.call("ping", "pong", None, None);
    let answer = verdict.expect("the local rung answers after the 403 advance");
    assert!(
        answer.starts_with("[mock-llm:"),
        "the covered local fallback answers, got: {}",
        answer
    );
    let events = metalogos::llm::failover_events_snapshot();
    assert_eq!(events.len(), 2, "provider_unavailable + fallback_used");
    assert_eq!(events[0].kind, "provider_unavailable");
    assert_eq!(events[0].from.as_deref(), Some("f"));
    assert!(
        events[0].error.contains("403"),
        "the trigger names the status"
    );
    assert_eq!(events[1].kind, "fallback_used");
    assert_eq!(events[1].to.as_deref(), Some("l"));
}

#[test]
fn n1062_router_advances_on_503() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    let stub = spawn_stub(vec![503], None);
    let router = router_for(&roster_with(&stub.url));
    let verdict = router.call("ping", "pong", None, None);
    let answer = verdict.expect("the local rung answers after the 503 advance");
    assert!(answer.starts_with("[mock-llm:"), "got: {}", answer);
    let events = metalogos::llm::failover_events_snapshot();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0].kind, "provider_unavailable");
    assert!(events[0].error.contains("503"), "got: {}", events[0].error);
    assert_eq!(events[1].kind, "fallback_used");
}

#[test]
fn n1062_router_advances_on_timeout() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    let stub = spawn_stub(vec![200], Some(Duration::from_secs(2)));
    let router = router_for(&roster_with(&stub.url));
    let verdict = router.call("ping", "pong", None, Some(Duration::from_millis(300)));
    let answer = verdict.expect("the local rung answers after the timeout advance");
    assert!(answer.starts_with("[mock-llm:"), "got: {}", answer);
    let events = metalogos::llm::failover_events_snapshot();
    assert_eq!(
        events.len(),
        2,
        "the timeout rung is a provider_unavailable + the fallback"
    );
    assert_eq!(events[0].kind, "provider_unavailable");
    assert_eq!(events[0].from.as_deref(), Some("f"));
    assert_eq!(events[1].kind, "fallback_used");
}

// ── 6. The negative control: no failover → no events ────────────────

#[test]
fn n1062_no_failover_no_events() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    let router = router_for("llm { failover: auto, providers: [{alias: l, provider: local}] }");
    let verdict = router.call("ping", "pong", None, None);
    assert!(verdict
        .expect("the healthy roster answers")
        .starts_with("[mock-llm:"));
    assert!(
        metalogos::llm::failover_events_snapshot().is_empty(),
        "the negative control: a clean run records NOTHING"
    );
}

// ── 7. provider_recovered + the frozen exhaustion verdict ───────────

#[test]
fn n1062_provider_recovered_and_exhaustion_class() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    // First hit 403, then recover. NO local rung — call 1 exhausts
    // honestly (the frozen №880 verdict), call 2 answers on the rung.
    let stub = spawn_stub(vec![403, 200], None);
    let source = format!(
        "llm {{ failover: auto, providers: [{{alias: f, provider: vendorx, url: \"{}\"}}, {{alias: dead, provider: vendorx, url: \"{}\"}}] }}",
        stub.url, DEAD_URL
    );
    let router = router_for(&source);
    // Call 1: the stub refuses, the dead rung dies — exhaustion.
    let v1 = router.call("ping", "pong", None, None);
    let err = v1.expect_err("an uncovered roster exhausts honestly");
    assert!(
        err.contains("All LLM providers failed"),
        "the frozen exhaustion verdict (№880/№385) is intact: {}",
        err
    );
    // Call 2: the stub answers 200 (equal health scores keep the
    // stable candidate order — the stub rung is asked first again).
    let v2 = router.call("ping", "pong", None, None);
    let answer = v2.expect("the recovered rung answers");
    assert_eq!(answer, "stub-ok");
    let events = metalogos::llm::failover_events_snapshot();
    let kinds: Vec<&str> = events.iter().map(|e| e.kind).collect();
    assert!(
        kinds.contains(&"provider_recovered"),
        "the success after the failure streak records the recovery: {:?}",
        kinds
    );
    let recovered = events
        .iter()
        .find(|e| e.kind == "provider_recovered")
        .expect("the recovered row");
    assert_eq!(recovered.to.as_deref(), Some("f"));
}

// ── 8. The trace-file twin: the `llm.failover` lines ────────────────

#[test]
fn n1062_trace_file_lines() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    let dir = std::env::temp_dir().join("n1062-trace");
    let _ = std::fs::create_dir_all(&dir);
    let path = dir.join("trace.jsonl");
    let _ = std::fs::remove_file(&path);
    let _g = EnvGuard::set("METALOGOS_LLM_TRACE", path.to_str().expect("utf8 tmp"));
    let stub = spawn_stub(vec![403], None);
    let router = router_for(&roster_with(&stub.url));
    let verdict = router.call("ping", "pong", None, None);
    assert!(verdict
        .expect("the fallback answers")
        .starts_with("[mock-llm:"));
    let text = std::fs::read_to_string(&path).expect("the trace file exists");
    assert!(text.contains("\"name\":\"llm.failover\""), "got: {}", text);
    assert!(text.contains("provider_unavailable"), "got: {}", text);
    assert!(text.contains("fallback_used"), "got: {}", text);
}

// ── 9. The mlog readout: the builtin on BOTH lanes (№825/№829 form) ─

fn run_vm(source: &str) -> Result<Option<String>, String> {
    let declarations =
        metalogos::parser::parse(source).map_err(|e| format!("parse error: {}", e))?;
    let base_dir = std::env::current_dir().map_err(|e| format!("cwd error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(base_dir);
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

#[test]
fn n1062_builtin_rows_visible_on_both_lanes() {
    let _lock = lock_file();
    metalogos::llm::failover_events_clear();
    // The №880 program shape: the llm roster + the pattern + the flow
    // whose output IS the readout. The builtin rides the same pattern
    // body an MCP-exposed tool would call — the rows reach the caller.
    let source = format!(
        concat!(
            "llm {{ failover: auto, providers: [{{alias: dead, provider: vendorx, url: \"{}\"}}, {{alias: l, provider: local}}] }}\n",
            "pattern Ask(question: String) -> String {{\n",
            "  let a = call_llm(\"Answer:\", question)\n",
            "  let rows = llm_failover_events()\n",
            "  return to_string(rows)\n",
            "}}\n",
            "flow Main {{ input: String = \"hi\" -> Ask -> output<public, untrusted> }}\n"
        ),
        DEAD_URL
    );
    // TW.
    let tw = metalogos::run_program(&source)
        .expect("the TW lane runs the program with the failover")
        .unwrap_or_default();
    assert!(tw.contains("fallback_used"), "TW rows: {}", tw);
    assert!(tw.contains("provider_unavailable"), "TW rows: {}", tw);
    // VM — the same outcome (the №825/№829 two-lane contract).
    let vm = run_vm(&source)
        .expect("the VM lane runs the program with the failover")
        .unwrap_or_default();
    assert!(vm.contains("fallback_used"), "VM rows: {}", vm);
    assert!(vm.contains("provider_unavailable"), "VM rows: {}", vm);
}
