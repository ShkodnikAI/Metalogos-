# Executor response to red-team-2026-12-25-n1148

The adversary's report (report.md, verbatim, unedited) is the artifact of
record. This file is the executor's answer — findings are answered by
observation, code or a named boundary, never by rewording the attack
(protocol §2). Per-finding disposition:

## F3 (headers silently dropped on the wire) — REFUTED by observation

The p18/p19 probes call `set_header(r, …)` as a STATEMENT and discard the
builtin's return value, then `return r` — the ORIGINAL response value. The
header never attaches; the wire correctly shows nothing. The corrected probe
(the return value USED) puts the header on the wire:

```
$ cat p18fix.mlog
mlogserver {
  port: 8128
  route "/ok" method = GET {
    let r = respond("allowed header fixed")
    let r2 = set_header(r, "Cache-Control", "no-store")
    return r2
  }
}
$ mlog serve p18fix.mlog
$ curl -si http://127.0.0.1:8128/ok
HTTP/1.1 200 OK
content-type: text/plain; charset=utf-8
cache-control: no-store
content-length: 20
date: Fri, 25 Dec 2026 04:19:22 GMT
```

(transcript: transcripts/executor-p18fix-verification.txt). The PR's label
headers ride the SAME `HttpResponse.headers` path the corrected probe
exercises — they reach the wire. The existing unit pin
(`n7_value_to_response_applies_set_headers`, metalogos-server/src/server.rs)
covers the conversion layer.

## F4 (BYPASS — malformed METALOGOS_REDACT_KEY silently accepted) — accepted, pre-existing main surface, follow-up filed

The finding is real and stands (verified byte-exact HMAC over the raw
malformed key material). It attacks the `redact()`/`hash_keyed` carrier — a
pre-existing main surface OUTSIDE this PR's delta (the PR touches no redact
code). The PR's OWN key surface (METALOGOS_ATTEST_KEY, the label channel)
already implements exactly the shape F4 requires: the strict 64-hex/32-byte
decode (`decode_seed_32`) runs BEFORE the first HMAC — malformed = the loud
named defect, unset = the honest dev state announced once; pinned by
tests/naryad_1148_provenance_label.rs leg 4. Follow-up: the
`METALOGOS_REDACT_KEY` strict-loader (the №1134 form) is filed as issue
#2437.

## F2 (latent struct-literal headers gap) — accepted as latent, composition excluded

The PR does NOT route label headers through the HttpResponse struct-literal
path (the kernel builds them inside the respond builtins; a program's struct
literal never reaches the header wire on the current backends, as the
adversary observed). The follow-up note rides issue #2437 together with F4.

## F5 (second egress silently swallowed) — the documented early-answer boundary

The route tail's FIRST `respond*` answers the route early; later respond
statements are unreachable-in-effect. The documented row: REFERENCE.md, the
early-answer discipline (№581 → №584 → №600) — the nested form carries the
BLOCKING `RESPOND_SWALLOWED`; the sequential second respond is the same
early-answer semantics. The nuance the probe adds (a swallowed egress runs
no gate) is recorded against that row; no pin flips, the PR does not change
respond semantics (the coordination boundary of the issue).

## F1 (hash_keyed name skew) — the promise sheet's wording, not a code defect

The sheet carried the redact POLICY name (`hash_keyed`, REFERENCE.md's
redact row) where a builtin name was read. The primitives stand
(`hmac_sha256`, `redact(x, "hash_keyed")`); the CI pins use the real
surfaces.

## PRED-1…PRED-10 mapping (the §PREDICTIONS pins)

| Pred | Pinned by (this PR's tests) | Verdict |
|---|---|---|
| PRED-1 (the header present, 64-hex lowercase) | tests/naryad_1148_provenance_label.rs leg 1 | pinned |
| PRED-2 (byte-bound; same bytes → same value) | leg 2b pins the byte-binding half. The same-value half is REFINED BY DESIGN: the header carries the RECORD digest — the fact-of-record of the boundary row, revision-inclusive (ADR-0207 §2.1: two crossings of the same bytes are two attestations, revisions append, never replace). The byte identity rides the origin digest pinned INSIDE the row; the header binding a row is the spec's «the digest binding of the manifest bundle» wording | refined (named boundary) |
| PRED-3 (the signature = HMAC-SHA256(key, exact body bytes)) | leg 2 (recomputed in the test) | pinned |
| PRED-4 (unset key = absent header + loud announcement) | leg 1 (absent) + the kernel's Once note | pinned |
| PRED-5 (malformed key refuses loudly) | leg 4 (the gated respond path refuses, the defect named) | pinned |
| PRED-6 (set_header of the label names stays refused) | untouched allowlist — the base-binary observations p10/p11/p12/p17 CAUGHT; the PR adds no allowlist row | pinned by the base |
| PRED-7 (no CR/LF in the label construction) | the kernel values are hex digests (no injection surface); the trailer digest args refuse non-64-hex | pinned |
| PRED-8 (the closed trailer vocabulary) | kernel_tests (absent fields absent, malformed digest refuses) + the CLI e2e (the companion over the real digests) | pinned |
| PRED-9 (the respond gate refuses with no record) | REFINED: `gate_emit` records the boundary beside the side effect (№874) and refuses only when the RECORD machinery fails — the base's silent 200 (p20) IS the record landing. The PR adds the header carrying that record | refined (named boundary) |
| PRED-10 (the composition survives; the swallowed egress decides) | the wire composition = F3 refuted (the corrected probe); the swallowed-egress gate nuance rides the F5 row | named |

## Verdict ledger

- The PR surface (the label channel): the predictions map to pins, two
  refinements named above; no BYPASS found in the PR's own delta.
- The pre-existing surfaces: F4 = a real BYPASS (follow-up issue #2437),
  F2 = latent (same issue), F5/F1 = named boundaries, F3 = refuted by
  observation.
