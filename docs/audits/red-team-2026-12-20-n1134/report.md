# Red-team pass — №1134 (issue #2384): the security perimeter of the DAV clients, the cargo-deny ignores and the HMAC key

- **Date:** 2026-12-20
- **Protocol:** №961 (the security-class requirement — an independent black-box pass before the PR)
- **Scope:** the three S-points of №1134 — S1 the TLS perimeter (`src/builtins/dav_tls.rs` + the `card_*`/`cal_*` client builds), S2 the cargo-deny ignore staleness (deny.toml + `scripts/ci/deny_ignore_expiry.sh`), S3 the strict HMAC key loading (`metalogos-server/src/server.rs`).
- **Method:** 11 probe shapes against the candidate branch tree. The S1 probes run against the DECISION layer (the same function the production client build calls — `dav_tls::build_dav_client` → `dav_host_of` → `dav_tls_decision_for_host`), the S2 probes run the BLOCKING gate script itself, the S3 probes drive `load_hmac_key_strict` and the real serve boot (`run_test_server_with_backend`). Every CAUGHT verdict is pinned by a test leg in the same PR — the report does not assert anything a test does not assert.

## PROMISES.md

- The TLS verification default is NEVER weakened: with an unset/empty `METALOGOS_DAV_ALLOW_SELF_SIGNED`, every host rides the rustls verification (pinned by `mutation_unconditional_bypass_is_red`, 4 hosts).
- The allow-list is EXACT-host: no suffix, subdomain, wildcard or port-shape grant exists (pinned by `suffix_and_subdomain_do_not_match`, `empty_entries_are_not_wildcards`, `build_dav_client_hostless_url_fails_closed`).
- Every accepted bypass prints ONE loud `[security]` event naming the host and the surface, never a credential (`allow_self_signed_event` — the format string carries exactly three substitutions; pinned by `event_names_host_and_surface_never_a_credential`).
- A malformed `METALOGOS_HMAC_KEY` can NEVER yield a started server: the boot refuses with `[HMAC_KEY_INVALID]` (pinned by `n1134_s3_serve_boot_refuses_on_malformed_key` through the REAL boot circuit).
- The cargo-deny ignore list cannot silently regrow a stale exception: an entry without a future `review YYYY-MM-DD` date exits the blocking gate 1 naming the id (pinned by the two mutation legs + the CI job `deny-ignore-expiry (blocking)`).

## Probes

| # | Probe shape | Verdict | Where pinned |
|---|---|---|---|
| p01 | Suffix-host smuggling — the allow-list carries `dav.example.com`, the program connects to `dav.example.com.evil.com` | **CAUGHT** — exact-match only, decision `Verify` | `suffix_and_subdomain_do_not_match` (unit) |
| p02 | Userinfo trick — `https://dav.example.com@evil.com/dav/` | **CAUGHT** — the decision rides `reqwest::Url::host_str()` (the SAME parse the request uses): the host is `evil.com`, NOT the listed string | `host_of_userinfo_trick_is_the_real_host` (unit) |
| p03 | Case confusion — the allow-list entry named in mixed case vs the wire host | **HOLDS by construction** — both sides normalize to lowercase before compare (`to_ascii_lowercase` on the extracted host and on every entry); no path compares case-sensitively | `exact_host_entry_allows_only_that_host` (the `DAV.INTERNAL.EXAMPLE` leg) |
| p04 | Hostless/unparsable endpoint string with a matching string in the allow-list | **CAUGHT** — fail-closed: no host → no grant, decision `Verify` | `build_dav_client_hostless_url_fails_closed`, `host_of_hostless_shape_is_none_fail_closed` |
| p05 | Blank/empty allow-list entries used as wildcards (`" , , "` → allow everything) | **CAUGHT** — empty entries are filtered, decision stays `Verify` | `empty_entries_are_not_wildcards` |
| p06 | The S1 hole shape itself — `danger_accept_invalid_certs(true)` unconditionally (the pre-№1134 code) | **CAUGHT** — with an empty allow-list every host must return `Verify`; a decision flip reddens the mutation leg, and the raw call outside `dav_tls.rs` reddens clippy (disallowed-methods) + the textual scan | `mutation_unconditional_bypass_is_red`; `n1134_s1_danger_accept_invalid_certs_lives_only_in_dav_tls`; the clippy.toml gate |
| p07 | A NEW raw TLS-bypass call site in `src/` or `metalogos-server/src/` | **CAUGHT** — `clippy.toml → disallowed-methods` turns the build red; the scan pin re-states it textually | the clippy gate; `n1134_s1_danger_accept_invalid_certs_lives_only_in_dav_tls` |
| p08 | The S3 hole shape — a malformed key (`short`) must NOT boot a server | **CAUGHT** — the real boot refuses: `server startup aborted — [HMAC_KEY_INVALID] METALOGOS_HMAC_KEY …` | `n1134_s3_serve_boot_refuses_on_malformed_key` |
| p09 | The silent-fallback regression — restore the old `load_hmac_key` (WARN + random key, `Ok`) | **CAUGHT** — every malformed-key leg reddens (invalid hex, short, doubled, non-UTF-8, the re-stated mutation leg) | 5 legs in `metalogos-server/tests/naryad_1134_security_perimeter.rs` |
| p10 | A non-UTF-8 `METALOGOS_HMAC_KEY` byte string silently starting the server | **CAUGHT** — `Err` naming UTF-8 | `n1134_s3_non_utf8_refuses` |
| p11 | The S2 hole shape — re-add an expired deny ignore (`review 2026-11-17`) or an undated one | **CAUGHT** — the blocking gate exits 1 naming the id | `n1134_s2_mutation_expired_ignore_is_red`, `n1134_s2_mutation_undated_ignore_is_red`; the CI job |

## Tally

- **CAUGHT:** p01, p02, p04, p05, p06, p07, p08, p09, p10, p11
- **HOLDS (by construction, documented):** p03 (the lowercase normalization — no case-sensitive compare path exists), and the port note: an allow-list entry carrying a port (e.g. `dav.local:8443`) never matches a host (the decision compares HOST identity, ports are stripped) — the conservative direction, it fails closed.
- **0 undocumented bypass.**

## Boundaries (honest scope)

- The probes exercise the decision layer and the boot circuit, not a live MITM socket: a network MITM drill (a hostile proxy serving a self-signed cert for a listed host) is integration infrastructure the repo does not carry; the decision layer IS the security boundary — the reqwest client receives exactly the decision the tests pin (`Verify` → rustls verification, `AllowSelfSigned` → the documented loud exception).
- The `run`/`repl` paths never load the HMAC key (no sessions to sign) — unchanged by design; the strict refusal lives only in `build_state` (serve / mcp-serve http/sse).
- No probe found an undocumented hole — there is no "documented bypass" row in this pass.

## Conclusion

11 probes: 10 CAUGHT, 1 HOLDS by construction, **0 undocumented bypass**. Every verdict is a test leg in the same PR. The perimeter holds: TLS verification is the default and the exception is exact-host + loud; a malformed HMAC key cannot start a server; the cargo-deny ignore staleness now has a blocking gate.
