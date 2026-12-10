# ADR-0237: The binary multipart ingress — form_data FileField with the opaque Secret content

- Status: accepted (naryad №1060, ZG-12, issue #2208)
- Date: 2026-12-10
- Wave: ZG-2 (the D-066/D-071/D-088 residue; the owner's word of 05.12 — the wave is completed, issued)

## Context

The binary form intake was never built: `form_data` was a string-wrapper stub on
BOTH backends (the empty `FormData` struct, no server state), and binary file
fields had no in-process representation at all — chat media uploads (photo,
video, audio) lived in a sidecar OUTSIDE the label lattice. The egress half
(`http_post_multipart`) was already in the tree (naryad №260's sandbox, the №130
SSRF gate) but carried no request limits. reqwest was already built with the
multipart feature; the parsing infrastructure was missing only on the receive
side. See the issue's fact-base (verified on main a7f51006 before the work: the
wave file's two stale spots are corrected there).

## Decision

1. **The ingress is the hand-rolled RFC 2046 reader** (`metalogos-server/src/multipart.rs`),
   no new dependency. The axum `multipart` feature would pull multer into the
   server tree; the parsing task is small, security-sensitive, and owned
   end-to-end — the same posture as the №1035 WS test client choice (take the
   dependency only when the task is NOT ours). The parser is fail-closed: the
   boundary is validated against the RFC 2046 bchar set (CR/LF refuses — the
   header-injection defense, the RUSTSEC-2026-0668 class the egress side fixed
   via the lettre bump), CR/LF inside a Content-Disposition attribute value
   refuses, client-supplied path components are stripped from `filename`, a part
   without the closing delimiter refuses (NEVER a truncation), and a malformed
   body is a loud 400 with NO partial form state set.
2. **The file field's content rides the typed opaque `Value::Secret`** — the
   conservative secret floor (the №1033 rule: unlabeled bytes → Secret),
   implemented as the Phase 6.4 opaque contract so the variant floor
   `(private, trusted)` follows the value everywhere: a print/to_string over it
   renders the typed `[Secret]` marker (never the bytes), and a sink egress
   refuses unless the program legitimately lowers it through the №1032 matrix.
   The digest (`sha256`) and the `size` are taken over the RAW bytes — the
   receipt form (the №806 discipline: a fingerprint is not a content
   disclosure).
3. **`max_body_bytes` is a declared server option with the loud default** — the
   №255 constant (2 MiB) stays the default; the refusal is the SSOT check in
   `route_handler` (413, the body is NOT processed — never a silent
   truncation), layered over the transport-level `DefaultBodyLimit`.
4. **The egress opts are the CLOSED dictionary, not a BREAKING signature change**
   (the owner's decision (b), the recommended default from the issue): the
   optional 4th argument of `http_post_multipart` accepts
   `{max_bytes, timeout_ms}` only — an unknown field refuses
   `[MPART_OPTS_UNKNOWN_FIELD]`, a non-whole/negative value refuses
   `[MPART_OPTS_BAD_VALUE]`, a non-Struct opts refuses `[MPART_OPTS_SHAPE]`.
   The cap is checked cumulatively on the RAW bytes BEFORE any send. Absent
   opts keep the historical behavior verbatim (120 s timeout, no cap) — the
   honest limitation until the owner moves the default.
5. **The registry form of `form_data` widens to 0..1**: `form_data()` returns
   the whole FormData state, `form_data("name")` returns one field (the empty
   string for an absent text field — the query_param №40 fail-closed contract).
   Off the server both forms return the empty FormData struct (the historical
   stub contract, byte-identical — the golden pins it).

## Consequences

- The leak corpus gains the pair `n1060_exact_geo_file_field_no_grant` /
  `ok_1060_media_file_with_grant` (the issue's §6, append-only): the negative
  rides the existing UNTRUSTED_EGRESS_NETWORK compile refusal; the legal flow is
  the digest receipt (the digest/size inspection without the content egress).
- The string/base64 slice is a documented limitation (LIM-MP-1): the MVP content
  carrier is the lossy UTF-8 view inside the opaque Secret; a byte-exact base64
  lane is a future additive decision, never a silent switch.
- One multipart request per route invocation (the buffered read) — the
  streaming multipart receive stays a future decision (the issue's honest-scope
  point 5); the buffered `http_post`/`http_get` surfaces are unchanged.

## Alternatives rejected

- **multer/axum-multipart**: a new compiled crate for a task the project owns;
  the parser is ~300 lines with the security defenses inlined and unit-tested.
- **A mandatory 4th argument** (the owner's option (а)): BREAKING for every
  existing program; deferred to a separate owner word if the opt-in opts prove
  too weak in production (the №1040 precedent path).
- **A plain-String content field**: the label-laundering hazard the issue names
  explicitly — the content would pass the sha256 checkpoint «illuminated»; the
  typed Secret keeps the floor.
