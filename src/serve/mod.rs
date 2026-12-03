// ── №1035 (ZG-4, issue #2140, ADR-0227): the serve WebSocket surface ──
// The language-side contract (the trait, the limits, the typed
// degradation vocabulary, the shared builtin cores). The tokio-side
// hub and the axum upgrade live in the metalogos-server crate.
pub mod ws;
