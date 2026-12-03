# ADR-0227: serve — the WebSocket surface (the handlers, the rooms, the bounded backpressure)

**Status:** Accepted (executed within naryad №1035, gh#2140, ZG-4 out-of-queue, P1 — the ZAGRIBALKA ZG-4 wave: realtime leaves the sidecar and enters the language)
**Date:** 2026-12-03
**Naryad:** №1035 (issue #2140)
**Depends on:** №1032 (the user-clearance matrix — `ws_send`/`ws_broadcast` register their clearance rows in it), №951/№952 (the delivery-vs-decision integrity reasoning and the runtime value-label gate the ws sinks ride), №495 (the DistillAccess trait pattern the WsAccess trait copies)
**Blocks:** the ZG wave's chat/live-tracking surfaces (the language-side realtime lane)

## 1. Context

The ZG-4 wave (the fact-base re-verified by the dispatcher on main 335de02) claimed the realtime lane gap: no WebSocket stack anywhere in the tree, while the serve context already exists (the mlogserver block — port, middleware, routes; the deny-by-default exec in the serve-route context). The chat, live-tracking and presence scenarios need: the connection lifecycle handlers, the room fan-out, and the SAME label discipline the HTTP surfaces already carry — incoming data untrusted by construction, the egress gated by the №1032 matrix.

## 2. Decision

The WebSocket surface is DECLARED, not ambient: an `mlogserver` block gains `ws_path: "/ws"` plus three handler bodies (`on_ws_open`, `on_ws_message`, `on_ws_close`), parsed exactly like route bodies (the same `statement*` rule, the same №490 uniqueness guard, the same duplicate-loud parse errors). **No declaration — no surface**: a program without `ws_path` serves no upgrade route at all (fail-closed default; the pre-№1035 behavior is byte-identical). The declared path colliding with a program route is a LOUD boot refusal.

The language-side contract lives in `metalogos::serve::ws` (the main crate): the `WsAccess` trait (the hub handle the server crate implements — the №495 DistillAccess pattern: the main crate cannot know tokio types), the documented limits (`WS_MAX_FRAME_BYTES` = 64 KiB, `WS_CONN_BUFFER` = 64 frames), the typed degradation vocabulary (`Degraded(op: reason)` + the `[WS_BACKPRESSURE]` / `[WS_NOT_OPEN]` / `[WS_NO_ROOM]` / `[WS_FRAME_LIMIT]` audit events — a marker names its subject, the decision-trace rule), and the seven builtin handlers.

The seven builtins are PLAIN registry handlers over a process-ambient event window (`WsEventWindow::enter` — the label-state pattern: process-ambient by design, per-window exclusive, reentrant-safe per thread). No interception, no parallel dispatch: the arity gate, the classification, the label/clearance gates (№952), the №1032 user-policy rows, the №845 capability decision and the on_deny protocol all apply through the ONE standard path on BOTH backends. A WS event window is process-exclusive for the handler duration (the handlers are short; the HTTP route lane stays concurrent) — the honest documented cost of keeping the builtin context race-free.

## 3. The surface

| Builtin | Arity | Class | Lane |
| --- | --- | --- | --- |
| `ws_message()` | 0 | Source, UserInput taint (Untrusted) | the inbound frame text in `on_ws_message` |
| `ws_conn_id()` | 0 | Source, Internal | the server-generated connection id |
| `ws_room()` | 0 | Source, Internal | the connection's current room (`""` when none) |
| `ws_join(room)` | 1 | Sink, Reversible | the room membership write |
| `ws_leave()` | 0 | Sink, Reversible | clear the membership |
| `ws_send(text)` | 1 | Sink, Irreversible, **BASELINE_STANDARD** | the own-channel frame (the respond posture) |
| `ws_broadcast(room, text)` | 2 | Sink, Irreversible, **PROFILE_PERMIT_SHARP** | the cross-peer fan-out (the send_message class) |

`sink_kind` gains the **`ws`** kind for `ws_send`/`ws_broadcast`: the CONFIDENTIALITY-ONLY gate — the №951 request-side reasoning extended to delivery. Delivering UNTRUSTED text back to the chat peers is the lane's primary use (the echo): the integrity axis is for data that DECIDES something, and exec keeps its own untrusted gate (n49). The XSS class is the client-rendering boundary — the redact middleware is the operator's opt-in. A confidential label (`exact_geo` in the wave's example) refuses with `[CLEARANCE]` exactly like the respond/http_post rows.

## 4. Runtime

The transport lives in `metalogos-server/src/ws.rs`: the axum upgrade handler (`max_message_size`/`max_frame_size` = WS_MAX_FRAME_BYTES; the breach closes with RFC 1009 and fires `[WS_FRAME_LIMIT][audit-event]`), the connection loop (open → per-frame message → close; the binary frames ignored — a text surface, documented), and the `WsHub` (the DashMap registries + the per-connection BOUNDED mpsc queues). Every event runs the handler body in the serve-route context on a blocking thread: the exec-deny guard (№253), the contour budget scope (№546), the session roles parity, and the audit flush to the SAME SQLite audit log the HTTP routes use.

The VM lane: the handler bodies compile at boot (`compile_ws_handlers` — the plain pattern-body lowering, NO terminal-respond rewrite) and execute per event via `execute_route_code` over a fabricated CompiledRoute — the twin parity the golden tests pin (`n1035_golden_chat_echo_tw` and `n1035_golden_chat_echo_vm`).

## 5. Backpressure

The queues are bounded (`WS_CONN_BUFFER` = 64). A send against a full queue refuses LOUDLY: `Degraded(ws_send: backpressure)` + `[WS_BACKPRESSURE][audit-event]` — the slow consumer is named, never absorbed, never a panic. The room fan-out is ALL-OR-NOTHING: the capacity pass verifies every target queue before the send pass; a race-window failure refuses the whole broadcast (a partial delivery is a silent partial delivery — forbidden). The load criterion of the naryad rides the hub unit tests (the deterministic bounded-queue assertions) plus the live frame-limit test.

## 6. Membership

Rooms are single-membership per connection (`ws_join` implicitly leaves the previous room — no silent multi-room fan-out), `ws_leave` clears, `ws_room()` reads (the empty string when none — the honest empty read, not an error). The broadcast to an empty or unknown room refuses `[WS_NO_ROOM]` — it is never a silent no-op.

## 7. The uniform-walk rule

The WS handler bodies join EVERY body-walking pass the route bodies join: the label/sink walk (`check_stmts`, the Category-A site — the n49 negative refuses statically), the sink-clearance `walk_container`, the integrity decisions, the break-outside-loop, the license-class, the backend, the recall, the forecast and the pg-schema walks (semantic.rs), the string walk, the scopes, the tainted-memory writes and the recall+respond scope (audit.rs) — via the `MlogServerDecl::ws_bodies()` helper (one iterator, no drifted copies). The ONE deliberate exception: the route-respond terminality check does NOT apply to the WS bodies (no HTTP response to terminate into — a respond* call inside a WS handler compiles as the ordinary sink call it is).

## 8. Non-goals

The wss:// termination stays the reverse-proxy's concern (the server serves plain HTTP/WS — the same posture as the HTTP routes). The multiplexed sub-protocols, the per-message compression and the binary frames are outside the wave's claim. The room fan-out semantics stay exact-delivery (no delivery guarantees beyond the process lifetime).
