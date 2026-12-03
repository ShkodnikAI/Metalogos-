# ADR-0231: http_post_stream — the pull-based streaming POST with the limits as the signature

**Status:** Accepted (executed within naryad №1040, gh#2145, ZG-9 out-of-queue, P2 — the ZAGRIBALKA ZG-9 wave: the streaming without an explicit budget is a DoS in waiting)
**Date:** 2026-12-03
**Naryad:** №1040 (issue #2145)
**Depends on:** №1032 (the egress matrix — the rows judge the network lane), the №874 fail-closed provenance gate, the SSRF pinning posture (N4)
**Blocks:** the future streaming surfaces (the GET variant, the multipart streaming — the same trio shape)

## 1. Context

The ZG-9 wave: `http_post` buffers the whole response; the large-payload flows need the streaming, and EVERY streaming call must carry the explicit max_bytes/timeout budget — the absence is the loud refusal, never a silent default. The owner's decision point excludes the retroactive timeout optionization of the EXISTING http_post/http_get (a breaking change, the owner's separate word).

## 2. Decision

The trio (the llm_stream_open/next/close protocol shape — the office's pull idiom):

- **http_post_stream_open(url, body, opts) → Struct<StreamHandle>** — the opts Struct is MANDATORY: `{max_bytes, timeout_ms}` — the missing field or the non-positive value refuses `[HTTP_LIMITS_REQUIRED]`; the unknown opts field refuses (the closed vocabulary). The open rides the №874 gate_emit + the SSRF resolve-pinning + redirect-none (the http_post posture) and parks the response reader in the process slot (one stream at a time — the honest single-slot contract, documented).
- **http_post_stream_next(handle) → Struct{chunk, bytes}|StreamEnd** — the next ≤4KiB chunk against the remaining budget; the budget exhaustion refuses `[HTTP_LIMITS_REQUIRED]` LOUDLY and drops the connection — **no silent truncation** (the truncation would launder the partial response into a fake-complete payload); the natural EOF reads StreamEnd{done, chunks, bytes_total} and consumes the slot.
- **http_post_stream_close(handle) → Struct<StreamSummary>|Unit** — releases the slot; the summary (the bytes/chunks read) when a stream was live, Unit when nothing was open (the honest empty read).

## 3. The wiring

The classification OVERRIDES (the №777 SSOT): open = Sink/Network/Irreversible (the request leaves — cannot be unsent), next = Source/Internal/Reversible (the response payload = user-input taint), close = Sink/Internal/Reversible. PROFILE_PERMIT_SHARP += http_post_stream_open (the http_post egress twin). The provenance carrier registry += http_post_stream_open (the №873 closed vocabulary). sink_kind "network" — the №1032 rows judge the user dimension; the fixed lanes keep the SSRF posture.

## 4. The honest boundaries

1. **One stream per process** — the slot holds a single live stream; a second open replaces it (the audit event). The multi-stream fan-out is the owner's separate decision.
2. **String chunks** — the chunk payload is the UTF-8-lossy string (the mlog string lane); the binary streaming rides the future bytes surface.
3. **The existing http_post/http_get keep their buffered contract** — the retroactive timeout optionization is the owner's separate word (the wave's decision point).
