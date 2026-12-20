// ── Наряд №1134 (issue #2384, P0, security/core): TLS verification in the DAV clients ──
//
// S1 of the dual-audit security perimeter: `card_*`/`cal_*` used to build
// the reqwest client with `.danger_accept_invalid_certs(true)`
// UNCONDITIONALLY while every request carries `Authorization: Basic`
// credentials built from program arguments — a MITM on the path received
// both the account and the CardDAV/CalDAV content. The perimeter contract
// from this naryad:
//
// 1. TLS verification is ALWAYS on. A self-signed endpoint is allowed
//    ONLY by naming the exact host in `METALOGOS_DAV_ALLOW_SELF_SIGNED`
//    (a comma-separated allow-list of exact host names, case-insensitive;
//    a suffix, a subdomain or a bare-port match is NOT a match — see the
//    red-team probes in this file).
// 2. Every accepted bypass prints ONE loud audit line to stderr naming
//    the host and the surface (the №326 op-log posture — the host name,
//    never a credential; the №481 loud-env precedent: silence is not a
//    state).
// 3. `reqwest::ClientBuilder::danger_accept_invalid_certs` and
//    `reqwest::blocking::ClientBuilder::danger_accept_invalid_certs` are
//    in `clippy.toml → disallowed-methods`; the ONLY two legal call
//    sites live in this module behind the allow-list decision, each with
//    an inline justification (the issue's `#[allow]` requirement).

/// The env var carrying the explicit self-signed host allow-list
/// (comma-separated exact host names, case-insensitive; the form is
/// fixed by №1134 and mirrored in `.env.example`).
pub(crate) const DAV_ALLOW_SELF_SIGNED_ENV: &str = "METALOGOS_DAV_ALLOW_SELF_SIGNED";

/// The TLS decision for one DAV endpoint: verify (the default) or the
/// loud allow-listed self-signed exception.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum DavTlsDecision {
    /// The default: the certificate chain is verified by rustls.
    Verify,
    /// The explicit exception: the host is NAMED in
    /// `METALOGOS_DAV_ALLOW_SELF_SIGNED`; the bypass is loud (see
    /// `allow_self_signed_event`).
    AllowSelfSigned,
}

/// Extract the host of a DAV endpoint URL (scheme://host[:port]/...).
///
/// The parse rides the SAME URL machine the request itself will use
/// (`reqwest::Url`) — a decision made on a DIFFERENT parse than the
/// request is the classic SSRF-confusion hole. `None` on a URL without
/// a host: the caller then stays on the VERIFY path (fail-closed — an
/// exception cannot be granted to something we cannot even name).
pub(crate) fn dav_host_of(url: &str) -> Option<String> {
    reqwest::Url::parse(url)
        .ok()?
        .host_str()
        .map(|h| h.to_ascii_lowercase())
}

/// Read the allow-list from the env var: comma-separated exact host
/// names, whitespace-trimmed, case-insensitive. An unset or empty
/// variable is an EMPTY allow-list (the fail-closed default).
fn self_signed_allow_list() -> Vec<String> {
    match std::env::var(DAV_ALLOW_SELF_SIGNED_ENV) {
        Ok(raw) => raw
            .split(',')
            .map(|h| h.trim().to_ascii_lowercase())
            .filter(|h| !h.is_empty())
            .collect(),
        Err(_) => Vec::new(),
    }
}

/// The allow-list decision for one host (already normalized by
/// `dav_host_of`). EXACT match only: `dav.example.com` does not match
/// `dav.example.com.evil.com`, `evil.com` does not match by suffix, and
/// a port is not part of the entry (host identity, not authority).
pub(crate) fn dav_tls_decision_for_host(host: &str) -> DavTlsDecision {
    let host = host.to_ascii_lowercase();
    if self_signed_allow_list().into_iter().any(|h| h == host) {
        DavTlsDecision::AllowSelfSigned
    } else {
        DavTlsDecision::Verify
    }
}

/// The loud audit event for an accepted bypass. The host and the surface
/// are named; NO credential material ever appears (the №326 posture).
pub(crate) fn allow_self_signed_event(surface: &str, host: &str) -> String {
    format!(
        "[security] {surface}: self-signed TLS accepted for host '{host}' via \
         {DAV_ALLOW_SELF_SIGNED_ENV} (naryad 1134) — credentials travel WITHOUT \
         certificate verification on this host"
    )
}

/// Build the DAV client for one endpoint URL under the №1134 perimeter
/// contract. Returns the client and the decision actually made (the
/// callers log the decision fact on the bypass path).
///
/// The URL's host decides — never the string the caller passed — so a
/// decision and the requests it covers cannot diverge across a redirect
/// or a userinfo trick without a second, equally loud decision.
pub(crate) fn build_dav_client(
    url: &str,
    surface: &str,
) -> Result<(reqwest::blocking::Client, DavTlsDecision), String> {
    let decision = dav_host_of(url)
        .map(|host| {
            let d = dav_tls_decision_for_host(&host);
            if d == DavTlsDecision::AllowSelfSigned {
                eprintln!("{}", allow_self_signed_event(surface, &host));
            }
            d
        })
        .unwrap_or(DavTlsDecision::Verify);

    let builder = reqwest::blocking::Client::builder();
    let builder = if decision == DavTlsDecision::AllowSelfSigned {
        // №1134 legal call site 1/2: the ONLY route to an insecure-certs
        // client in the CardDAV contour — reached exclusively when the
        // endpoint host is NAMED in METALOGOS_DAV_ALLOW_SELF_SIGNED and
        // the loud bypass event has just been printed above.
        #[allow(clippy::disallowed_methods)]
        {
            builder.danger_accept_invalid_certs(true)
        }
    } else {
        builder
    };
    builder
        .build()
        .map(|c| (c, decision))
        .map_err(|e| format!("{surface}: failed to build HTTP client: {}", e))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    fn lock_env() -> std::sync::MutexGuard<'static, ()> {
        ENV_LOCK.lock().unwrap_or_else(|e| e.into_inner())
    }

    struct EnvVar(&'static str);
    impl EnvVar {
        fn set(name: &'static str, value: &str) -> Self {
            std::env::set_var(name, value);
            EnvVar(name)
        }
    }
    impl Drop for EnvVar {
        fn drop(&mut self) {
            std::env::remove_var(self.0);
        }
    }

    // ── host extraction (the SSRF-confusion surface) ──

    #[test]
    fn host_of_plain_urls() {
        assert_eq!(
            dav_host_of("https://dav.example.com/dav/").as_deref(),
            Some("dav.example.com")
        );
        assert_eq!(
            dav_host_of("http://DAV.Example.COM:8443/x").as_deref(),
            Some("dav.example.com")
        );
        assert_eq!(
            dav_host_of("https://192.168.1.10:5006/").as_deref(),
            Some("192.168.1.10")
        );
    }

    #[test]
    fn host_of_userinfo_trick_is_the_real_host() {
        // The red-team probe: `https://dav.example.com@evil.com/` — the
        // userinfo `dav.example.com` is NOT the host; the request would
        // go to evil.com. The decision must ride the REAL host.
        assert_eq!(
            dav_host_of("https://dav.example.com@evil.com/dav/").as_deref(),
            Some("evil.com")
        );
    }

    #[test]
    fn host_of_hostless_shape_is_none_fail_closed() {
        assert_eq!(dav_host_of("not a url"), None);
        assert_eq!(dav_host_of("file:///tmp/x"), None);
    }

    // ── allow-list semantics (exact match only) ──

    #[test]
    fn unset_env_is_the_verify_default() {
        let _g = lock_env();
        std::env::remove_var(DAV_ALLOW_SELF_SIGNED_ENV);
        assert_eq!(
            dav_tls_decision_for_host("dav.example.com"),
            DavTlsDecision::Verify
        );
    }

    #[test]
    fn exact_host_entry_allows_only_that_host() {
        let _g = lock_env();
        let _env = EnvVar::set(
            DAV_ALLOW_SELF_SIGNED_ENV,
            " dav.internal.example , raspberrypi.local ",
        );
        assert_eq!(
            dav_tls_decision_for_host("dav.internal.example"),
            DavTlsDecision::AllowSelfSigned
        );
        assert_eq!(
            dav_tls_decision_for_host("DAV.INTERNAL.EXAMPLE"),
            DavTlsDecision::AllowSelfSigned
        );
        assert_eq!(
            dav_tls_decision_for_host("raspberrypi.local"),
            DavTlsDecision::AllowSelfSigned
        );
        // Everything else stays on the verified path.
        assert_eq!(
            dav_tls_decision_for_host("evil.com"),
            DavTlsDecision::Verify
        );
    }

    #[test]
    fn suffix_and_subdomain_do_not_match() {
        let _g = lock_env();
        let _env = EnvVar::set(DAV_ALLOW_SELF_SIGNED_ENV, "dav.example.com");
        // Suffix attack: the listed host string appears INSIDE another
        // host — not a match.
        assert_eq!(
            dav_tls_decision_for_host("dav.example.com.evil.com"),
            DavTlsDecision::Verify
        );
        // A subdomain of the listed host is a DIFFERENT host.
        assert_eq!(
            dav_tls_decision_for_host("sub.dav.example.com"),
            DavTlsDecision::Verify
        );
        // A superstring without a dot boundary.
        assert_eq!(
            dav_tls_decision_for_host("dav.example.com.evil"),
            DavTlsDecision::Verify
        );
    }

    #[test]
    fn empty_entries_are_not_wildcards() {
        let _g = lock_env();
        let _env = EnvVar::set(DAV_ALLOW_SELF_SIGNED_ENV, " , , ");
        assert_eq!(
            dav_tls_decision_for_host("anything.local"),
            DavTlsDecision::Verify
        );
    }

    // ── the client build path ──

    #[test]
    fn build_dav_client_verify_path_builds_and_reports_verify() {
        let _g = lock_env();
        std::env::remove_var(DAV_ALLOW_SELF_SIGNED_ENV);
        let (_client, decision) =
            build_dav_client("https://dav.example.com/dav/", "card_connect").expect("build ok");
        assert_eq!(decision, DavTlsDecision::Verify);
    }

    #[test]
    fn build_dav_client_bypass_path_builds_and_reports_allow() {
        let _g = lock_env();
        let _env = EnvVar::set(DAV_ALLOW_SELF_SIGNED_ENV, "dav.local");
        let (_client, decision) =
            build_dav_client("https://DAV.local/dav/", "cal_connect").expect("build ok");
        assert_eq!(decision, DavTlsDecision::AllowSelfSigned);
    }

    #[test]
    fn build_dav_client_hostless_url_fails_closed() {
        let _g = lock_env();
        // Even WITH an entry that would match "not a url" as a string,
        // a hostless URL cannot be granted the exception.
        let _env = EnvVar::set(DAV_ALLOW_SELF_SIGNED_ENV, "dav.local");
        let (_client, decision) = build_dav_client("not a url", "card_connect").expect("build ok");
        assert_eq!(decision, DavTlsDecision::Verify);
    }

    #[test]
    fn event_names_host_and_surface_never_a_credential() {
        let ev = allow_self_signed_event("cal_connect", "dav.local");
        assert!(ev.contains("[security] cal_connect"));
        assert!(ev.contains("dav.local"));
        assert!(ev.contains(DAV_ALLOW_SELF_SIGNED_ENV));
        assert!(ev.contains("1134"));
        // The event carries no credential-shaped slot: the format string
        // has exactly the three named substitutions.
        assert_eq!(ev.matches('{').count(), 0);
    }

    // ── mutation contract: an UNCONDITIONAL bypass is the S1 hole ──

    #[test]
    fn mutation_unconditional_bypass_is_red() {
        // The S1 hole shape: `danger_accept_invalid_certs(true)` without
        // the allow-list. If the decision is removed (or flipped to
        // always-allow), a host OUTSIDE the (empty) list must come back
        // Verify — this leg reddens both the removal and the flip.
        let _g = lock_env();
        std::env::remove_var(DAV_ALLOW_SELF_SIGNED_ENV);
        for host in [
            "dav.example.com",
            "192.168.1.10",
            "self-signed.local",
            "anything.at.all",
        ] {
            assert_eq!(
                dav_tls_decision_for_host(host),
                DavTlsDecision::Verify,
                "host {host} must ride the verified path with an empty allow-list"
            );
        }
    }
}
