// ── №1035 (ZG-4, issue #2140, ADR-0227): the WebSocket surface ──────────
//
// The LANGUAGE-side contract of the serve WebSocket lane. This module owns:
//   * the `WsAccess` trait — the hub handle the metalogos-server crate
//     implements (the DistillAccess pattern, №495: the main crate cannot
//     know the server's tokio types, the trait object crosses the crate
//     boundary);
//   * the documented limits (the frame cap, the per-connection queue
//     depth, the default upgrade path) — the SSOT the server crate reads
//     and the tests pin;
//   * the typed degradation vocabulary: a full queue or a closed
//     connection surfaces as the LOUD `Degraded(op: reason)` refusal with
//     the `[WS_BACKPRESSURE]` / `[WS_NOT_OPEN]` audit events — never a
//     silent drop, never a panic (the backends.rs Degraded(t) discipline;
//     the decision-trace rule: the marker names its subject);
//   * the shared builtin cores the TW and the VM dispatch arms both call
//     (one rule, two lanes — the №952 twin discipline).
//
// The label/clearance enforcement does NOT live here: `ws_send` and
// `ws_broadcast` are classified Role::Sink (builtins_classification.rs),
// which wires them into the clearance matrix (`semantic::sink_kind` "ws"
// — the confidentiality-only delivery lane, ADR-0227 §4) and the №1032
// user-policy rows automatically, on both backends, via the same
// `gate_labels_only` / `runtime_user_clearance` twins every other sink
// uses.

/// The inbound frame size cap, bytes. The server crate sets axum's
/// `max_message_size` to this value; an oversized frame closes the
/// connection with the close code 1009 (Message Too Big) and fires the
/// `[WS_FRAME_LIMIT][audit-event]` — loud by design.
pub const WS_MAX_FRAME_BYTES: usize = 64 * 1024;

/// The per-connection outbound queue depth (frames). A send against a
/// full queue refuses with `Degraded(ws_send: backpressure)` and fires
/// `[WS_BACKPRESSURE][audit-event]` — the slow consumer is named, not
/// absorbed.
pub const WS_CONN_BUFFER: usize = 64;

/// The default WebSocket upgrade endpoint when `ws_path` is declared
/// without an explicit value is NOT supported: the path is REQUIRED in
/// the declaration (`ws_path: "/ws"`). This constant is the DOCUMENTED
/// convention the examples use, not an implicit fallback (fail-closed:
/// no declaration → no WS surface at all).
pub const DOCUMENTED_WS_PATH: &str = "/ws";

/// The close code the server sends on the frame-limit breach (RFC 6455
/// §7.4.1: message too big for processing).
pub const WS_CLOSE_TOO_BIG: u16 = 1009;

pub const CODE_WS_DEGRADED: &str = "WS_DEGRADED";
pub const CODE_WS_NO_CONTEXT: &str = "WS_NO_CONTEXT";

// The builtin-name SSOT (one literal each — the tw-vm-dup-names gate
// counts the duplicated literals; both dispatch lanes read these).
pub const NAME_WS_MESSAGE: &str = "ws_message";
pub const NAME_WS_CONN_ID: &str = "ws_conn_id";
pub const NAME_WS_ROOM: &str = "ws_room";
pub const NAME_WS_JOIN: &str = "ws_join";
pub const NAME_WS_LEAVE: &str = "ws_leave";
pub const NAME_WS_SEND: &str = "ws_send";
pub const NAME_WS_BROADCAST: &str = "ws_broadcast";

/// Why a hub operation refused. The builtin cores map every variant to
/// the loud coded error + the audit event; no variant is silent.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WsError {
    /// The connection's outbound queue is full — the slow-consumer
    /// backpressure (ADR-0227 §5).
    Backpressure,
    /// The target connection is gone (closed mid-handler) or unknown.
    NotOpen,
    /// The room does not exist (nothing joined it on this server).
    NoRoom,
}

impl WsError {
    /// The audit-event tag and the Degraded subject for this error.
    pub fn event_tag(&self) -> &'static str {
        match self {
            WsError::Backpressure => "[WS_BACKPRESSURE][audit-event]",
            WsError::NotOpen => "[WS_NOT_OPEN][audit-event]",
            WsError::NoRoom => "[WS_NO_ROOM][audit-event]",
        }
    }

    /// The Degraded(t) subject marker — the decision-trace rule: the
    /// marker names its subject (decision_trace.rs).
    pub fn degraded_subject(&self, op: &str) -> String {
        match self {
            WsError::Backpressure => format!("Degraded({op}: backpressure)"),
            WsError::NotOpen => format!("Degraded({op}: connection-not-open)"),
            WsError::NoRoom => format!("Degraded({op}: no-such-room)"),
        }
    }
}

/// The hub handle the server crate implements. Sync by design: the
/// builtins run on the blocking executors (the TW worker threads / the
/// VM blocking lane), the hub queues frames without blocking the caller
/// (`try_send` — the queue is bounded, the overflow is the loud refusal).
pub trait WsAccess: Send + Sync {
    /// Queue one text frame to ONE connection.
    /// Err: Backpressure (the queue full), NotOpen (gone/unknown).
    fn send(&self, conn_id: &str, text: &str) -> Result<(), WsError>;

    /// Queue one text frame to EVERY connection in the room. All-or-nothing
    /// (ADR-0227 §5: a partial broadcast is a silent partial delivery —
    /// forbidden; if ANY target queue is full the whole broadcast refuses).
    /// Err: Backpressure, NoRoom.
    fn broadcast(&self, room: &str, text: &str) -> Result<(), WsError>;

    /// Attach the connection to a room (creates the room on first join).
    fn join(&self, conn_id: &str, room: &str) -> Result<(), WsError>;

    /// Detach the connection from every room it is in.
    fn leave(&self, conn_id: &str) -> Result<(), WsError>;

    /// The connection's current room, if any (single-membership design,
    /// ADR-0227 §6).
    fn current_room(&self, conn_id: &str) -> Option<String>;

    /// Whether the connection is still open (the close handler may run
    /// bookkeeping on an already-torn connection — the calls stay loud).
    fn is_open(&self, conn_id: &str) -> bool;

    /// The count of live connections (the README/CHANGELOG numbers and
    /// the operator's /health half stay honest — no peeking at payloads).
    fn live_connections(&self) -> usize;
}

// ── The process-ambient event window and the builtin handlers ───────────
//
// The ws_* builtins are PLAIN registry handlers (`fn(&[Value])`) — they
// ride the STANDARD dispatch path on both backends: the arity gate, the
// classification, the label/clearance gates (№952/№1032), the capability
// decision (№845) and the on_deny protocol all apply without a single
// special case. The per-event context (the hub handle, the connection
// id, the inbound frame) rides a process-ambient slot set by
// `WsEventWindow::enter` — the SAME pattern as the label-policy state
// (runtime_labels.rs: process-ambient by design, per-window exclusive).
//
// CONCURRENCY CONTRACT (ADR-0227 §3): a WS event window is
// process-exclusive (the WS_EVENT_GATE mutex) — two WS events on two
// connections serialize for the handler duration. The handlers are
// short (the echo shapes); the HTTP route lane stays concurrent. The
// window is reentrant-safe per thread (the nested mlog calls inside one
// handler read the same slot without re-locking a second window).

use crate::interpreter::values::{coded_error, Value};
use std::sync::Mutex;

static WS_EVENT_GATE: Mutex<()> = Mutex::new(());
static WS_EVENT_CTX: Mutex<Option<(std::sync::Arc<dyn WsAccess>, String)>> = Mutex::new(None);
static WS_EVENT_MESSAGE: Mutex<Option<String>> = Mutex::new(None);

/// The RAII WS event window: holds the process gate, binds the handler
/// context (the hub + the connection + the optional inbound frame) for
/// the handler's statements, unbinds on drop (panic-safe).
pub struct WsEventWindow {
    _gate: std::sync::MutexGuard<'static, ()>,
}

impl WsEventWindow {
    /// Enter the window. Blocks until the concurrent WS event (if any)
    /// finishes its handler — the documented serialization contract.
    pub fn enter(
        hub: std::sync::Arc<dyn WsAccess>,
        conn_id: String,
        message: Option<String>,
    ) -> WsEventWindow {
        let gate = WS_EVENT_GATE.lock().unwrap_or_else(|e| e.into_inner());
        *WS_EVENT_CTX.lock().unwrap_or_else(|e| e.into_inner()) = Some((hub, conn_id));
        *WS_EVENT_MESSAGE.lock().unwrap_or_else(|e| e.into_inner()) = message;
        WsEventWindow { _gate: gate }
    }
}

impl Drop for WsEventWindow {
    fn drop(&mut self) {
        *WS_EVENT_CTX.lock().unwrap_or_else(|e| e.into_inner()) = None;
        *WS_EVENT_MESSAGE.lock().unwrap_or_else(|e| e.into_inner()) = None;
    }
}

/// The test-only residue drain for the WS event window (the №1035 CI
/// race of 06.12, the spawn_blocking variant). The handler window lives
/// inside a `spawn_blocking` closure (metalogos-server/src/ws.rs): the
/// server task's `handle.abort()` does NOT cancel a blocking closure —
/// a detached one can bind the context AFTER its test released the lane
/// lock, and the next test's no-context refusal then observes a stale
/// bind (`WS_DEGRADED` instead of `WS_NO_CONTEXT`). Every test that
/// boots a server takes the WS_LANE test lock; while the lane is held
/// the window state is serial, so draining here is race-free. The name
/// and the doc say "test": production code never calls it.
#[doc(hidden)]
pub fn ws_test_clear_event_ctx_residue() {
    *WS_EVENT_CTX.lock().unwrap_or_else(|e| e.into_inner()) = None;
    *WS_EVENT_MESSAGE.lock().unwrap_or_else(|e| e.into_inner()) = None;
}

fn ctx() -> Result<(std::sync::Arc<dyn WsAccess>, String), String> {
    WS_EVENT_CTX
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .ok_or_else(|| {
            coded_error(
                CODE_WS_NO_CONTEXT,
                "the ws_* call outside the WebSocket handler context — the mlogserver block declares no ws_path or the call runs outside on_ws_open/on_ws_message/on_ws_close (ADR-0227 §3)".to_string(),
            )
        })
}

/// `ws_message()` — the inbound frame text in `on_ws_message`. The
/// SOURCE of the untrusted dimension: `source_return_label` pins the
/// UserInput taint — the n49 negative (the message driving exec) refuses
/// on both lanes by the very same source label the static walk sees.
pub fn ws_message_impl(_args: &[Value]) -> Result<Value, String> {
    let msg = WS_EVENT_MESSAGE
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone()
        .ok_or_else(|| {
            coded_error(
                CODE_WS_NO_CONTEXT,
                "ws_message() outside the on_ws_message handler context — no inbound frame bound (ADR-0227 §3)".to_string(),
            )
        })?;
    Ok(Value::String(msg))
}

/// `ws_conn_id()` — the current connection's identifier (stable for the
/// connection's lifetime; the handlers key their own bookkeeping on it).
pub fn ws_conn_id_impl(_args: &[Value]) -> Result<Value, String> {
    let (_hub, conn) = ctx()?;
    Ok(Value::String(conn))
}

/// `ws_room()` — the current connection's room (the empty string when
/// the connection has joined none — the honest empty read, not an error:
/// a handler may check membership before broadcasting).
pub fn ws_room_impl(_args: &[Value]) -> Result<Value, String> {
    let (hub, conn) = ctx()?;
    Ok(Value::String(hub.current_room(&conn).unwrap_or_default()))
}

/// `ws_send(text)` — one frame to the CURRENT connection. The own-channel
/// egress (the BASELINE_STANDARD roster row; the sink_kind "ws" — the
/// confidentiality-only gate, ADR-0227 §4).
pub fn ws_send_impl(args: &[Value]) -> Result<Value, String> {
    let (hub, conn) = ctx()?;
    let text = text_arg(args, 0, "ws_send")?;
    match hub.send(&conn, &text) {
        Ok(()) => Ok(Value::Bool(true)),
        Err(e) => Err(map_hub_error(e, "ws_send")),
    }
}

/// `ws_broadcast(room, text)` — one frame to every connection in the
/// room. The cross-peer delivery lane (the PROFILE_PERMIT_SHARP roster —
/// every call needs the covering grant or the profile permit, ADR-0227
/// §4: a broadcast reaches OTHER sockets, the send_message class).
pub fn ws_broadcast_impl(args: &[Value]) -> Result<Value, String> {
    let (hub, _conn) = ctx()?;
    let room = text_arg(args, 0, "ws_broadcast")?;
    let text = text_arg(args, 1, "ws_broadcast")?;
    match hub.broadcast(&room, &text) {
        Ok(()) => Ok(Value::Bool(true)),
        Err(e) => Err(map_hub_error(e, "ws_broadcast")),
    }
}

/// `ws_join(room)` — attach the current connection to the room.
/// Single-membership: joining a second room implicitly leaves the first
/// (ADR-0227 §6 — the honest, documented semantics; no silent
/// multi-room fan-out).
pub fn ws_join_impl(args: &[Value]) -> Result<Value, String> {
    let (hub, conn) = ctx()?;
    let room = text_arg(args, 0, "ws_join")?;
    if room.is_empty() {
        return Err(coded_error(
            CODE_WS_NO_CONTEXT,
            "ws_join: the room name must be non-empty",
        ));
    }
    match hub.join(&conn, &room) {
        Ok(()) => Ok(Value::Bool(true)),
        Err(e) => Err(map_hub_error(e, "ws_join")),
    }
}

/// `ws_leave()` — detach the current connection from every room.
pub fn ws_leave_impl(_args: &[Value]) -> Result<Value, String> {
    let (hub, conn) = ctx()?;
    match hub.leave(&conn) {
        Ok(()) => Ok(Value::Unit),
        Err(e) => Err(map_hub_error(e, "ws_leave")),
    }
}

fn text_arg(args: &[Value], index: usize, op: &str) -> Result<String, String> {
    match args.get(index) {
        Some(Value::String(s)) => Ok(s.clone()),
        Some(other) => Err(coded_error(
            CODE_WS_NO_CONTEXT,
            format!(
                "{op} argument #{} must be String, got {}",
                index + 1,
                other.type_name()
            ),
        )),
        None => Err(coded_error(
            CODE_WS_NO_CONTEXT,
            format!(
                "{op} argument #{} missing (the arity gate should have refused earlier)",
                index + 1
            ),
        )),
    }
}

fn map_hub_error(err: WsError, op: &str) -> String {
    eprintln!("{} {}", err.event_tag(), err.degraded_subject(op));
    coded_error(
        CODE_WS_DEGRADED,
        format!(
            "{} — the WebSocket lane degraded loudly ({}); the handler decides whether to degrade the session or terminate it (ADR-0227 §5)",
            err.degraded_subject(op),
            match err {
                WsError::Backpressure => format!("the per-connection queue depth WS_CONN_BUFFER={WS_CONN_BUFFER} is full"),
                WsError::NotOpen => "the connection is closed or unknown".to_string(),
                WsError::NoRoom => "no connection has joined the room".to_string(),
            }
        ),
    )
}
