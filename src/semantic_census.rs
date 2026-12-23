//! №1140 (issue #2398, FOSVED-office-v2 #801): the census artifact lanes
//! of the sink clearance gate. The helpers live OUTSIDE `semantic.rs`
//! because the №1135 only-down ratchet pins that file's line count — the
//! split debt may not grow.
//!
//! Two lanes:
//! 1. THE LOOPBACK BRIDGE — an http-family sink whose ADDRESS argument
//!    is a string literal pointing at the loopback host never crosses
//!    the network boundary: the egress is in-process (the same-box
//!    proxy the №801 report describes), so the network egress classes
//!    do not fire. The authority is PARSED, not grepped: the userinfo
//!    trick (`http://localhost:4000@evil.com/`) and every non-digit-port
//!    / unclosed-bracket shape fail closed (stay a network sink) — a
//!    lookalike host (`127.1`, `127.0.0.2`, `internal.corp`) never
//!    matches.
//! 2. THE LITERAL TRUSTED POSITIONS — a BARE string literal at a REQUEST
//!    position (№951) or at the SQL template position (№831 SSOT; №1140)
//!    is `bottom`: the wording markers of ADR-0161 §3 name DATA, not the
//!    address/DDL vocabulary («secrets_store», «secret_ref»).

use crate::ast::Expr;
use crate::labels::Label;
use std::collections::BTreeMap;

/// The http-family sinks whose address argument can name the loopback
/// bridge (the in-process channel of the №801 owner decision — variant
/// 1). Anything else keeps the plain clearance rule.
const LOOPBACK_BRIDGE_SINKS: &[&str] =
    &["http_post", "http_post_multipart", "http_post_stream_open"];

/// The loopback host forms — the exact match after the scheme, the
/// brackets stripped from the IPv6 form, case-folded.
const LOOPBACK_HOSTS: &[&str] = &["127.0.0.1", "localhost", "::1"];

/// Is this expression a loopback address literal? A non-string literal
/// is never loopback; the string is the FULL URL (scheme included).
pub(crate) fn loopback_address_literal(expr: &Expr) -> bool {
    let Expr::StringLit { value, .. } = expr else {
        return false;
    };
    let lower = value.to_lowercase();
    let Some(rest) = lower
        .strip_prefix("http://")
        .or_else(|| lower.strip_prefix("https://"))
    else {
        return false;
    };
    // The authority runs to the first path/query/fragment separator.
    let authority = match rest.find(['/', '?', '#']) {
        Some(i) => &rest[..i],
        None => rest,
    };
    // A userinfo component means the TRUE host is whoever follows the
    // `@` — the loopback word in the userinfo is not the destination.
    if authority.contains('@') {
        return false;
    }
    let (host, port_ok) = if let Some(inner) = authority.strip_prefix('[') {
        // The IPv6 form: `[host]` optionally followed by `:port`.
        match inner.split_once(']') {
            Some((h, after)) => (h, ipv6_port_ok(after)),
            None => return false,
        }
    } else {
        match authority.split_once(':') {
            Some((h, p)) => {
                // The port must be non-empty digits — anything else is a
                // shape this lane does not understand (fail closed).
                (h, !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
            }
            None => (authority, true),
        }
    };
    port_ok && LOOPBACK_HOSTS.contains(&host)
}

/// The port tail of the IPv6 authority form: empty (no port) or a
/// non-empty digit run after the colon — anything else fails closed.
fn ipv6_port_ok(after_bracket: &str) -> bool {
    match after_bracket.strip_prefix(':') {
        None => after_bracket.is_empty(),
        Some(p) => !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()),
    }
}

/// The loopback bridge lane verdict for a sink call site: an http-family
/// sink whose FIRST argument is a loopback string literal.
pub(crate) fn loopback_bridge_site(name: &str, args: &[Expr]) -> bool {
    LOOPBACK_BRIDGE_SINKS.contains(&name) && args.first().is_some_and(loopback_address_literal)
}

/// The literal-trusted-position rule: a BARE string literal at a REQUEST
/// position (№951) or at the SQL template position (№831; №1140) is the
/// trusted template — `bottom`, never marker-labeled.
pub(crate) fn literal_bottom_position(name: &str, arg_index: usize, arg: &Expr) -> bool {
    (crate::semantic::sink_kind(name) == "request"
        || crate::builtins_classification::sql_arg_position(name) == Some(arg_index))
        && matches!(arg, Expr::StringLit { .. })
}

/// The sink-argument label with the literal-trusted-position rule folded
/// in (the №1140 shape of the direct-site label calculation).
pub(crate) fn site_arg_label(
    name: &str,
    arg_index: usize,
    arg: &Expr,
    env: &BTreeMap<String, Label>,
    origin_labels: &BTreeMap<String, Label>,
) -> Label {
    if literal_bottom_position(name, arg_index, arg) {
        Label::bottom()
    } else {
        crate::semantic::sink_arg_label(arg, env, origin_labels)
    }
}

/// The fixed clearance with the loopback lane folded in: a loopback
/// bridge site never runs the network egress classes (the user matrix,
/// the reserved words and the quarantine rule still judge at the site).
pub(crate) fn fixed_clearance(
    name: &str,
    label: &Label,
    loopback_bridge: bool,
) -> Option<&'static str> {
    if loopback_bridge {
        // The quarantine rule sits ABOVE the loopback lane: poison clears
        // no sink, anywhere (ADR-0154 §2.1) — the in-process bridge is no
        // exception (the №1140 red-team pass found the short-circuit, p07/p08
        // of docs/audits/red-team-2026-12-23-n1140/, fixed in the same PR).
        // The reason string mirrors the poisoned arm of clearance_failure.
        // The check lives INSIDE the loopback branch only: the
        // quarantine sink's own №335 carve-out ("the ONLY legal egress
        // for a poisoned value") lives in clearance_failure and must
        // stay reachable — quarantine_write is not an http-family name,
        // so loopback_bridge is false there and the call below decides.
        if label.conf == crate::labels::Conf::Poisoned {
            return Some("poisoned");
        }
        // The network egress classes do not fire on the in-process lane.
        return None;
    }
    crate::semantic::clearance_failure(name, label)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ast::Span;

    fn lit(value: &str) -> Expr {
        Expr::StringLit {
            value: value.to_string(),
            span: Span::unknown(),
        }
    }

    #[test]
    fn n1140_loopback_forms_match() {
        for v in [
            "http://127.0.0.1:4000/call-python",
            "http://127.0.0.1/",
            "http://localhost:4000/x",
            "http://LOCALHOST/hook",
            "https://localhost/x",
            "http://[::1]:4000/x",
            "http://[::1]/x",
        ] {
            assert!(loopback_address_literal(&lit(v)), "{v} must be loopback");
        }
    }

    #[test]
    fn n1140_non_loopback_shapes_fail_closed() {
        for v in [
            // the userinfo trick — the true host is evil.com
            "http://localhost:4000@evil.com/x",
            "http://127.0.0.1@evil.com/",
            // the lookalike hosts
            "http://127.0.0.2:4000/x",
            "http://127.1:4000/x",
            "http://localhost.evil.com/x",
            "http://internal.corp/x",
            // the shapes the lane does not understand
            "http://127.0.0.1:port/x",
            "http://127.0.0.1:/x",
            "http://[::1/x",
            "http://[::1]:x/",
            // not http / not URLs
            "ftp://127.0.0.1/x",
            "127.0.0.1",
            "",
        ] {
            assert!(
                !loopback_address_literal(&lit(v)),
                "{v} must NOT be loopback"
            );
        }
    }

    #[test]
    fn n1140_literal_bottom_positions() {
        assert!(literal_bottom_position(
            "db_execute",
            0,
            &lit("CREATE TABLE secrets_store (key TEXT)")
        ));
        assert!(!literal_bottom_position("db_execute", 1, &lit("x")));
        assert!(literal_bottom_position(
            "http_get",
            0,
            &lit("https://example.com/")
        ));
    }
}
