// ── №1035 (ZG-4, issue #2140, ADR-0227): the serve WebSocket transport ──
//
// The tokio/axum side of the language's WebSocket surface. The LANGUAGE
// contract lives in metalogos::serve::ws (the WsAccess trait, the limits,
// the typed degradation vocabulary, the builtin handlers over the
// process-ambient event window); THIS module owns:
//   * `WsHub` — the connection/room registry implementing WsAccess. The
//     outbound queues are BOUNDED mpsc channels (WS_CONN_BUFFER): a send
//     against a full queue refuses LOUDLY (WsError::Backpressure → the
//     Degraded(ws_send: backpressure) refusal + the [WS_BACKPRESSURE]
//     audit event) — the slow consumer is named, never absorbed;
//   * `ws_upgrade` — the axum upgrade handler registered at the declared
//     `ws_path`; the frame cap is set on the upgrade itself
//     (WS_MAX_FRAME_BYTES — the breach closes the connection with 1009
//     and fires [WS_FRAME_LIMIT][audit-event]);
//   * the event loop: on_ws_open → per-frame on_ws_message → on_ws_close.
//     Each event runs the handler body in the serve-route context (the
//     SAME exec-deny guard and budget scope as the HTTP routes, №253/
//     №546) inside the process-exclusive WsEventWindow (the builtins'
//     context slot), on BOTH backends (the TW interpreter and the VM).

use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::State;
use axum::response::Response;
use dashmap::DashMap;
use futures_util::{SinkExt, StreamExt};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::mpsc;

use crate::server::{
    extract_session_cookie, flush_audit_entries_to_db, fresh_program_context, verify_cookie,
    ServeBackend, ServerState,
};
use metalogos::ast::Statement;
use metalogos::builtins::io::ServeRouteExecGuard;
use metalogos::interpreter::values::Value;
use metalogos::serve::ws::{WsAccess, WsError, WsEventWindow, WS_CONN_BUFFER, WS_MAX_FRAME_BYTES};

/// The declared WebSocket surface (parsed from the mlogserver block).
#[derive(Debug, Clone)]
pub struct WsSurface {
    /// The upgrade endpoint (`ws_path: "/ws"`). REQUIRED — no declaration,
    /// no surface (fail-closed default, ADR-0227 §2).
    pub path: String,
    pub on_open: Option<Vec<Statement>>,
    pub on_message: Option<Vec<Statement>>,
    pub on_close: Option<Vec<Statement>>,
}

/// The VM-compiled handler codes (filled at the VM boot; the TW lane
/// executes the AST statements directly).
#[derive(Clone)]
pub struct WsSurfaceVm {
    pub open: Option<Vec<metalogos::bytecode::Instruction>>,
    pub message: Option<Vec<metalogos::bytecode::Instruction>>,
    pub close: Option<Vec<metalogos::bytecode::Instruction>>,
}

pub(crate) enum WsEvent {
    Open,
    Message,
    Close,
}

/// Compile the declared WS handler bodies into the VM fragments (the VM
/// boot calls this once; the interpreter lane never needs it). `None`
/// surface → None.
pub(crate) fn compile_surface_vm(
    compiler: &metalogos::compiler::Compiler,
    surface: &Option<WsSurface>,
) -> Option<WsSurfaceVm> {
    let surface = surface.as_ref()?;
    let [open, message, close] = compiler
        .compile_ws_handlers(
            surface.on_open.as_deref(),
            surface.on_message.as_deref(),
            surface.on_close.as_deref(),
        )
        .ok()?;
    Some(WsSurfaceVm {
        open,
        message,
        close,
    })
}

struct ConnEntry {
    tx: mpsc::Sender<Arc<String>>,
    room: Option<String>,
}

/// The connection/room registry — the WsAccess implementation the ws_*
/// builtins reach through the event window. Sync (DashMap) by design:
/// the builtins run on the blocking executors.
pub struct WsHub {
    conns: DashMap<String, ConnEntry>,
    rooms: DashMap<String, Vec<String>>,
    conn_seq: std::sync::atomic::AtomicU64,
}

impl WsHub {
    pub fn new() -> Self {
        Self {
            conns: DashMap::new(),
            rooms: DashMap::new(),
            conn_seq: std::sync::atomic::AtomicU64::new(0),
        }
    }

    /// Register a live connection with its outbound queue sender.
    pub fn register(&self, conn_id: &str, tx: mpsc::Sender<Arc<String>>) {
        self.conns
            .insert(conn_id.to_string(), ConnEntry { tx, room: None });
    }

    /// Unregister (the loop calls it after the close handler ran).
    pub fn unregister(&self, conn_id: &str) {
        if let Some((_, entry)) = self.conns.remove(conn_id) {
            if let Some(room) = entry.room {
                if let Some(mut list) = self.rooms.get_mut(&room) {
                    list.retain(|c| c != conn_id);
                }
            }
        }
    }

    pub fn alloc_conn_id(&self) -> String {
        let n = self
            .conn_seq
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        format!("ws-{n}")
    }
}

impl Default for WsHub {
    fn default() -> Self {
        Self::new()
    }
}

impl WsAccess for WsHub {
    fn send(&self, conn_id: &str, text: &str) -> Result<(), WsError> {
        let entry = self.conns.get(conn_id).ok_or(WsError::NotOpen)?;
        entry
            .tx
            .try_send(Arc::new(text.to_string()))
            .map_err(|e| match e {
                mpsc::error::TrySendError::Full(_) => WsError::Backpressure,
                mpsc::error::TrySendError::Closed(_) => WsError::NotOpen,
            })
    }

    fn broadcast(&self, room: &str, text: &str) -> Result<(), WsError> {
        let list = self.rooms.get(room).ok_or(WsError::NoRoom)?;
        if list.is_empty() {
            return Err(WsError::NoRoom);
        }
        // All-or-nothing (ADR-0227 §5): pass 1 verifies EVERY target queue
        // has room; pass 2 sends. A race between the passes can still fill
        // a queue — the send-pass failure refuses the whole broadcast with
        // the loud event (the partial-delivery window is bounded by the
        // try_send cost; the refusal is the honest worst case).
        let frame = Arc::new(text.to_string());
        for conn_id in list.iter() {
            let entry = self.conns.get(conn_id).ok_or(WsError::NotOpen)?;
            if entry.tx.capacity() == 0 {
                return Err(WsError::Backpressure);
            }
        }
        for conn_id in list.iter() {
            let entry = self.conns.get(conn_id).ok_or(WsError::NotOpen)?;
            entry.tx.try_send(frame.clone()).map_err(|e| match e {
                mpsc::error::TrySendError::Full(_) => WsError::Backpressure,
                mpsc::error::TrySendError::Closed(_) => WsError::NotOpen,
            })?;
        }
        Ok(())
    }

    fn join(&self, conn_id: &str, room: &str) -> Result<(), WsError> {
        if !self.conns.contains_key(conn_id) {
            return Err(WsError::NotOpen);
        }
        let mut entry = self.conns.get_mut(conn_id).ok_or(WsError::NotOpen)?;
        // Single-membership (ADR-0227 §6): joining a second room
        // implicitly leaves the first.
        if let Some(old) = entry.room.take() {
            if old != room {
                if let Some(mut list) = self.rooms.get_mut(&old) {
                    list.retain(|c| c != conn_id);
                }
            }
        }
        entry.room = Some(room.to_string());
        drop(entry);
        self.rooms
            .entry(room.to_string())
            .or_default()
            .push(conn_id.to_string());
        Ok(())
    }

    fn leave(&self, conn_id: &str) -> Result<(), WsError> {
        let mut entry = self.conns.get_mut(conn_id).ok_or(WsError::NotOpen)?;
        if let Some(room) = entry.room.take() {
            drop(entry);
            if let Some(mut list) = self.rooms.get_mut(&room) {
                list.retain(|c| c != conn_id);
            }
        }
        Ok(())
    }

    fn current_room(&self, conn_id: &str) -> Option<String> {
        self.conns.get(conn_id)?.room.clone()
    }

    fn is_open(&self, conn_id: &str) -> bool {
        self.conns.contains_key(conn_id)
    }

    fn live_connections(&self) -> usize {
        self.conns.len()
    }
}

// ── The upgrade endpoint and the event loop ─────────────────────────────

/// The axum upgrade handler — registered at the declared ws_path by
/// `build_router` (only when the program declares the surface).
pub async fn ws_upgrade(
    State(state): State<ServerState>,
    headers: axum::http::HeaderMap,
    ws: WebSocketUpgrade,
) -> Response {
    // The role extraction parity with the route handler: the session
    // middleware feeds require() inside the handlers (the roles ride the
    // per-event interpreter/VM injections).
    let roles = if state.middleware.contains(&"session".to_string()) {
        extract_session_cookie(&headers)
            .and_then(|sid| verify_cookie(&sid, &state.hmac_key))
            .and_then(|raw| state.sessions.get(&raw).map(|e| e.value().roles.clone()))
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    let surface = state
        .ws_surface
        .clone()
        .expect("ws_upgrade registered without a declared surface");
    ws.max_message_size(WS_MAX_FRAME_BYTES)
        .max_frame_size(WS_MAX_FRAME_BYTES)
        .on_upgrade(move |socket| async move {
            conn_loop(state, surface, roles, socket).await;
        })
}

async fn conn_loop(state: ServerState, surface: WsSurface, roles: Vec<String>, socket: WebSocket) {
    let (mut sink, mut stream) = socket.split();
    let (tx, mut rx) = mpsc::channel::<Arc<String>>(WS_CONN_BUFFER);
    let conn_id = state.ws_hub.alloc_conn_id();
    state.ws_hub.register(&conn_id, tx);

    // The outbound pump: the hub queues frames; this task drains them to
    // the socket. The slow-consumer backpressure surfaces at the hub's
    // try_send (the builtin refusal), NOT here.
    let pump = tokio::spawn(async move {
        while let Some(frame) = rx.recv().await {
            if sink.send(Message::text((*frame).clone())).await.is_err() {
                break;
            }
        }
    });

    // The OPEN event.
    let _ = run_ws_event(&state, &surface, WsEvent::Open, &conn_id, None, &roles).await;

    // The message loop.
    loop {
        match stream.next().await {
            Some(Ok(Message::Text(t))) => {
                let _ = run_ws_event(
                    &state,
                    &surface,
                    WsEvent::Message,
                    &conn_id,
                    Some(t.to_string()),
                    &roles,
                )
                .await;
            }
            // The pongs ride axum/tungstenite automatically for Ping; the
            // binary frames are not part of the text surface — ignored
            // (documented, ADR-0227 §6).
            Some(Ok(Message::Ping(_)))
            | Some(Ok(Message::Pong(_)))
            | Some(Ok(Message::Binary(_))) => {}
            Some(Ok(Message::Close(_))) => break,
            Some(Err(_)) => {
                // The protocol-level error — the frame-limit breach closes
                // the connection with 1009 (max_message_size). LOUD: the
                // operator sees the degradation, never a silent drop.
                eprintln!(
                    "[WS_FRAME_LIMIT][audit-event] Degraded(ws: frame-limit) — the inbound frame exceeded WS_MAX_FRAME_BYTES={} or the transport errored; the connection closes (1009)",
                    WS_MAX_FRAME_BYTES
                );
                break;
            }
            None => break,
        }
    }

    // The CLOSE event (the bookkeeping runs even after an error close —
    // the handlers may clean up keyed on ws_conn_id).
    let _ = run_ws_event(&state, &surface, WsEvent::Close, &conn_id, None, &roles).await;
    state.ws_hub.unregister(&conn_id);
    pump.abort();
}

/// Run ONE WS event's handler body in the serve-route context, inside the
/// process-exclusive event window, on the configured backend. The audit
/// entries the handler produced flush to the shared audit log (the same
/// table the HTTP routes use).
pub(crate) async fn run_ws_event(
    state: &ServerState,
    surface: &WsSurface,
    event: WsEvent,
    conn_id: &str,
    message: Option<String>,
    roles: &[String],
) -> Result<(), String> {
    let stmts = match event {
        WsEvent::Open => surface.on_open.clone(),
        WsEvent::Message => surface.on_message.clone(),
        WsEvent::Close => surface.on_close.clone(),
    };
    let stmts = match stmts {
        Some(s) if !s.is_empty() => s,
        _ => return Ok(()),
    };
    let hub = state.ws_hub.clone();
    let conn_id = conn_id.to_string();
    let roles = roles.to_vec();
    let is_vm = state.backend == ServeBackend::Vm;

    // The event executes on a blocking thread (the ADR-0096 rule — no
    // nested tokio runtime panics from the sync builtins). The WINDOW
    // binds the builtins' context for the duration; the guard and the
    // budget scope give the handler the serve-route posture (№253/№546).
    if is_vm {
        let program = state
            .vm_program
            .clone()
            .ok_or_else(|| "WS VM: no compiled program".to_string())?;
        let codes = state
            .ws_vm
            .as_ref()
            .ok_or_else(|| "WS VM: no compiled WS handlers".to_string())?;
        let code = match event {
            WsEvent::Open => codes.open.clone(),
            WsEvent::Message => codes.message.clone(),
            WsEvent::Close => codes.close.clone(),
        };
        let code = match code {
            Some(c) if !c.is_empty() => c,
            _ => return Ok(()),
        };
        let distill_hub = state.distill.clone();
        let run = tokio::task::spawn_blocking(move || {
            let _window = WsEventWindow::enter(hub, conn_id, message);
            let _serve_exec_guard = ServeRouteExecGuard::new();
            let _contour_budget_scope = metalogos::builtins::embed_seam::ContourBudgetScope::new();
            let mut vm = metalogos::vm::Vm::new();
            let outcome = (|| -> Result<Value, String> {
                vm.load_program(&program)
                    .map_err(|e| format!("WS VM init: {}", e))?;
                vm.clear_server_context();
                vm.distill_hub = distill_hub;
                if !roles.is_empty() {
                    vm.set_server_user_roles(roles);
                }
                let fake = metalogos::bytecode::CompiledRoute {
                    path: "ws".to_string(),
                    method: "WS".to_string(),
                    requires: Vec::new(),
                    code,
                };
                vm.execute_route_code(&fake, &program)
            })();
            let entries = vm.take_audit_log();
            (outcome, entries)
        })
        .await
        .map_err(|e| format!("WS event join error: {}", e))?;
        let (outcome, entries) = run;
        finish_ws_event(state, outcome, entries).await;
        Ok(())
    } else {
        let mut interp = fresh_program_context(state).await;
        if !roles.is_empty() {
            interp.set_server_user_roles(roles);
        }
        let run = tokio::task::spawn_blocking(move || {
            let _window = WsEventWindow::enter(hub, conn_id, message);
            let _serve_exec_guard = ServeRouteExecGuard::new();
            let _contour_budget_scope = metalogos::builtins::embed_seam::ContourBudgetScope::new();
            let mut env = HashMap::new();
            let outcome = interp.eval_statements(&stmts, &mut env);
            let entries = interp.take_audit_log();
            (outcome, entries)
        })
        .await
        .map_err(|e| format!("WS event join error: {}", e))?;
        let (outcome, entries) = run;
        finish_ws_event(state, outcome, entries).await;
        Ok(())
    }
}

/// The shared tail of both lanes: the loud error line (№818 — the handler
/// error is OBSERVABLE, never silent) and the audit flush.
async fn finish_ws_event(
    state: &ServerState,
    outcome: Result<Value, String>,
    entries: Vec<String>,
) {
    if let Err(e) = outcome {
        eprintln!("[ws] handler error: {}", e);
    }
    flush_audit_entries_to_db(state, &entries, "ws").await;
}
