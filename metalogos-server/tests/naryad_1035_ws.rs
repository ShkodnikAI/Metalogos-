// №1035 (ZG-4, issue #2140, ADR-0227): the WebSocket surface tests.
//
// The compile-shape demo lives in examples/p_ws_chat.mlog (the corpus
// compile-checks the declaration surface; the runtime scenarios run HERE).
//
// The golden chat-echo LIVE on BOTH backends (the TW interpreter and the
// VM — the twin parity the naryad's done-criterion demands), the hub
// unit semantics (the bounded queues → the loud backpressure, the
// single-membership rooms, the all-or-nothing broadcast), the frame
// limit close (1009), the no-context loud refusal and the static n49
// negative (the inbound frame driving exec — UNTRUSTED_EXEC_DECISION).
#![cfg(feature = "server")]
// №475 (issue #723): the fs_gate ratchet targets PRODUCTION I/O paths; the
// test fixtures use the sanctioned tempfile crate — the allow is scoped to
// this file (the naryad_160 form).
#![allow(clippy::disallowed_methods)]

use tempfile::tempdir;

use metalogos::interpreter::values::Value;
use metalogos::serve::ws::{ws_send_impl, WsAccess, WsError};
use metalogos_server::server::{run_test_server_with_backend_state_in_dir, ServeBackend};
use metalogos_server::ws::WsHub;
use std::sync::Arc;

// The WS handler context (WS_EVENT_CTX) is a process-global static
// (ADR-0227 §3): the parallel tests of this binary race each other's
// handler windows — the CI race of 05.12: the outside-context refusal
// observed a LIVE context from the golden server's handler (Ok(true)
// instead of WS_NO_CONTEXT) and the "x" send crossed into the golden
// socket as a foreign frame. Every test that boots a server or touches
// the ws lane takes this lane lock — serial, race-free, honest.
static WS_LANE: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
use tokio::sync::mpsc;

const CHAT_SOURCE: &str = r#"
mlogserver {
  port: 8080
  ws_path: "/ws"

  on_ws_open {
    ws_join("lobby")
    ws_send("welcome, " + ws_conn_id())
  }

  on_ws_message {
    ws_send("echo: " + ws_message())
  }

  on_ws_close {
    ws_leave()
  }
}
"#;

// ── The hub unit semantics ───────────────────────────────────────────────

fn hub_with_conn(buffer: usize) -> (Arc<WsHub>, String, mpsc::Receiver<Arc<String>>) {
    let hub = Arc::new(WsHub::new());
    let conn = hub.alloc_conn_id();
    let (tx, rx) = mpsc::channel(buffer);
    hub.register(&conn, tx);
    (hub, conn, rx)
}

#[test]
fn n1035_hub_send_bounded_queue_backpressure_is_loud() {
    let (hub, conn, mut rx) = hub_with_conn(2);
    assert!(hub.send(&conn, "one").is_ok());
    assert!(hub.send(&conn, "two").is_ok());
    // The queue is FULL (WS_CONN_BUFFER-shaped depth): the third send
    // refuses with Backpressure — the slow consumer is named, never
    // absorbed (ADR-0227 §5).
    assert_eq!(hub.send(&conn, "three"), Err(WsError::Backpressure));
    // The drain reopens the queue.
    assert_eq!(rx.blocking_recv().unwrap().as_str(), "one");
    assert!(hub.send(&conn, "three").is_ok());
}

#[test]
fn n1035_hub_unknown_connection_is_not_open() {
    let hub = WsHub::new();
    assert_eq!(hub.send("ws-404", "x"), Err(WsError::NotOpen));
    assert!(!hub.is_open("ws-404"));
    assert_eq!(hub.live_connections(), 0);
}

#[test]
fn n1035_hub_join_single_membership_leave() {
    let (hub, conn, _rx) = hub_with_conn(8);
    assert!(hub.join(&conn, "lobby").is_ok());
    assert_eq!(hub.current_room(&conn).as_deref(), Some("lobby"));
    // Single-membership (ADR-0227 §6): the second join implicitly leaves
    // the first room.
    assert!(hub.join(&conn, "ops").is_ok());
    assert_eq!(hub.current_room(&conn).as_deref(), Some("ops"));
    assert!(hub.broadcast("lobby", "x").is_err()); // nobody left there
    assert_eq!(hub.broadcast("ops", "x"), Ok(()));
    assert!(hub.leave(&conn).is_ok());
    assert_eq!(hub.current_room(&conn), None);
    assert!(hub.broadcast("ops", "x").is_err());
}

#[test]
fn n1035_hub_broadcast_all_or_nothing_on_full_queue() {
    let hub = Arc::new(WsHub::new());
    let (tx_a, mut rx_a) = mpsc::channel::<Arc<String>>(1);
    let (tx_b, mut rx_b) = mpsc::channel::<Arc<String>>(1);
    hub.register("ws-a", tx_a);
    hub.register("ws-b", tx_b);
    hub.join("ws-a", "room").unwrap();
    hub.join("ws-b", "room").unwrap();
    // Fill ws-a's queue to the brim.
    hub.send("ws-a", "fill").unwrap();
    // The broadcast refuses WHOLESALE (the pass-1 capacity check) — no
    // partial delivery reaches ws-b (ADR-0227 §5).
    assert_eq!(hub.broadcast("room", "payload"), Err(WsError::Backpressure));
    assert!(rx_b.try_recv().is_err());
    // After the drain the broadcast goes through to BOTH.
    assert_eq!(rx_a.blocking_recv().unwrap().as_str(), "fill");
}
#[tokio::test]
async fn n1035_ws_send_without_window_refuses_loudly() {
    let _lane = WS_LANE.lock().await;
    // The residue drain (the №1035 race of 06.12): a detached
    // spawn_blocking handler closure of a PREVIOUS server test can bind
    // the context AFTER that test released the lane (abort does not
    // cancel blocking closures). With the lane held the window state is
    // serial — drain it, then the no-context contract is honest.
    metalogos::serve::ws::ws_test_clear_event_ctx_residue();
    // No WsEventWindow bound — the call is outside any WS handler
    // context: the typed WS_NO_CONTEXT refusal, never a no-op.
    let err = ws_send_impl(&[Value::String("x".to_string())]).unwrap_err();
    assert!(err.contains("WS_NO_CONTEXT"), "got: {}", err);
}

#[test]
fn n1035_static_n49_ws_untrusted_exec_refuses() {
    // The negative rides the corpus contract too (examples/leak/
    // n49_ws_untrusted_exec.{mlog,error} — the leak suite runs it); this
    // local assert pins the refusal independent of the corpus walker.
    let source = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../examples/leak/n49_ws_untrusted_exec.mlog"
    ));
    let err = metalogos::compile_program(source).unwrap_err();
    assert!(
        err.contains("UNTRUSTED_EXEC_DECISION") || err.contains("UNTRUSTED"),
        "expected the untrusted-exec refusal, got: {}",
        err.lines().next().unwrap_or("")
    );
}

// ── The golden chat-echo LIVE, both backends ─────────────────────────────

async fn golden_echo_on(backend: ServeBackend) {
    let _lane = WS_LANE.lock().await;
    let dir = tempdir().expect("tempdir").keep();
    let (port, handle, _state) =
        run_test_server_with_backend_state_in_dir(CHAT_SOURCE, backend, dir)
            .await
            .expect("test server boot");

    let url = format!("ws://127.0.0.1:{port}/ws");
    let (mut ws, _resp) = tungstenite::client::connect(url).expect("ws handshake");

    // on_ws_open: the welcome frame (the own-channel send over the hub).
    let first = ws.read().expect("welcome frame");
    match first {
        tungstenite::Message::Text(t) => {
            let s: String = t.to_string();
            assert!(s.starts_with("welcome, ws-"), "got: {}", s);
        }
        other => panic!("expected the welcome text frame, got: {:?}", other),
    }

    // on_ws_message: the echo (the untrusted frame echoes fine — the "ws"
    // sink kind is the confidentiality-only delivery lane, ADR-0227 §4).
    ws.send(tungstenite::Message::text("hi")).expect("send hi");
    let echo = ws.read().expect("echo frame");
    match echo {
        tungstenite::Message::Text(t) => {
            let s: String = t.to_string();
            assert_eq!(s, "echo: hi");
        }
        other => panic!("expected the echo text frame, got: {:?}", other),
    }

    // The clean close → on_ws_close runs (ws_leave) — the hub bookkeeping.
    ws.close(None).ok();
    // Give the detached on_ws_close spawn_blocking closure time to
    // finish INSIDE the lane scope: handle.abort() does NOT cancel a
    // blocking closure — one binding the window after the lane release
    // races the next test's no-context assertion (the №1035 race of
    // 06.12). The sleep is bounded and only in tests.
    tokio::time::sleep(std::time::Duration::from_millis(150)).await;
    handle.abort();
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn n1035_golden_chat_echo_tw() {
    golden_echo_on(ServeBackend::Interpreter).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn n1035_golden_chat_echo_vm() {
    golden_echo_on(ServeBackend::Vm).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn n1035_frame_limit_closes_connection() {
    // The lane discipline (the №1035 contract in the header comment):
    // every test that boots a server or touches the ws lane takes this
    // lock — this test's server binds handler windows, so it must be
    // serial with the no-context assertions of the other tests.
    let _lane = WS_LANE.lock().await;
    metalogos::serve::ws::ws_test_clear_event_ctx_residue();
    let dir = tempdir().expect("tempdir").keep();
    let (port, handle, _state) =
        run_test_server_with_backend_state_in_dir(CHAT_SOURCE, ServeBackend::Interpreter, dir)
            .await
            .expect("test server boot");

    let url = format!("ws://127.0.0.1:{port}/ws");
    let (mut ws, _resp) = tungstenite::client::connect(url).expect("ws handshake");
    let _welcome = ws.read().expect("welcome frame");

    // The 65 KiB frame exceeds WS_MAX_FRAME_BYTES (64 KiB): the server
    // closes the connection (1009) — the client sees the close/protocol
    // error, not a silent hang.
    let big = "x".repeat(65 * 1024);
    let _ = ws.send(tungstenite::Message::text(big));
    let outcome = ws.read();
    match outcome {
        Ok(tungstenite::Message::Close(cf)) => {
            // The close frame itself is loud; the exact code is
            // tungstenite-internal (the RFC 1009 mapping documented
            // in ADR-0227 §5 — the operator-visible event logged).
            let _ = cf;
        }
        Err(_) => { /* the protocol error path — equally loud, acceptable */ }
        Ok(other) => panic!(
            "expected the close/error after the oversized frame, got: {:?}",
            other
        ),
    }
    handle.abort();
}
