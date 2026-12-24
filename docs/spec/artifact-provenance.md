# Artifact Provenance — the Boundary Record, the Three Label Channels and the C2PA Profile (niche C3)

**Status: Proposed standard — ниша C3, формат v0.2 (2026-12-24; extends
v0.1 of 2026-12-12 through the versioned bump, never silently).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the provenance record for artifacts — the values that cross
the I/O boundaries and the media bytes a program generates or stores.
The machine content is live on main: the provenance kernel
(`src/provenance.rs`, 683 lines — `ProvenanceManifest`, the
append-only `ProvenanceMap`, the closed `PROVENANCE_CARRIERS`
registry), the C2PA profile of the media sidecars
(`src/media/` — the №706 `MediaManifest` base, ADR-0222's
generation-event sidecar, the №337 media-store contour) and the
Ledger export profile (ADR-0157 — the in-toto Statement and
PROV-JSON mappings). The ADR records are
[ADR-0207](../adr/0207-provenance-native-io.md),
[ADR-0222](../adr/0222-c2pa-generation-path-egress.md) and
[ADR-0243](../adr/0243-artifact-provenance-three-channels.md) — the
last one records the v0.2 label-channel forms (the code trailers, the
HTTP headers, the tri-state verify contract) as PROPOSED; the
acceptance machine fact is `PROVENANCE_SHARE` 10000 bp (7/7 — every
registered I/O carrier's boundary record is live-wired; №875, the
floor 10000 bp in `scripts/ci/gate_038_goals.txt`, only-up).

This page REFERENCES the frozen contracts, never redefines them: the
14-word deny vocabulary (№385/ADR-0169 — the egress refusal reuses the
existing `SINK_CLEARANCE` class), the label lattice (ADR-0154) and the
media contour of №337.

## The boundary record — the typed fact about a crossing

Every value that enters or leaves a Metalogos program crosses one of
the shared I/O boundaries, and the crossing records a
`ProvenanceManifest` (ADR-0207 §2.1 — the field semantics; the shape
is `src/provenance.rs`):

| Field | Meaning | Anchor |
|---|---|---|
| `origin_digest` | the SHA-256 (lowercase hex) of the value bytes that crossed — the byte identity (the G5 digest-pinning form of №828) | `origin_digest()` |
| `channel` | the channel class: `file` / `network` / `respond` / `print` — a CLOSED enum (a new channel is an explicit registry transaction) | `Channel` |
| `direction` | `ingress` / `egress` | `Direction` |
| `revision` | the monotone per-process sequence — later records of the same bytes are REVISIONS, never replacements | `next_revision()` |
| `timestamp` | Unix epoch seconds of the crossing (the G5 «дата сверки») | the manifest |
| `record_digest` | the digest over the canonical row — pins the record itself | `record_digest_of()` |
| `carrier` | the `PROVENANCE_CARRIERS` name — the closed registry | `CarrierSpec` |

The carrier registry (the closed vocabulary, machine-checked by the
totality test against the classification SSOT — a non-carrier name
reddens): `read_file` (ingress/file), `write_file` (egress/file),
`http_get` (ingress/network), `http_post` (egress/network),
`respond` (egress/respond), `print` (egress/print), and the streaming
open №1040. The map is append-only and content-addressed: two records
of the same bytes do not contradict — they are two attestations of
the same origin digest (ADR-0207 §2.3).

### The freshness rule — digest equality at the use site

The origin digest is pinned when the bytes cross; a use that must
prove its origin re-hashes the observed bytes and compares
(`verify_bytes` — the digest-pinning negative control of №828). A
substituted digest — the bytes changed between the read and the use
without crossing a recorded boundary — REFUSES.

## The write order — hash, data, sidecar; the loud refusal

For every artifact egress that writes bytes plus a sidecar manifest,
the order is fixed (ADR-0222 §2.2 — one posture across
`vision_export`, `media_save`, `tts_generate`):

1. **hash** — the SHA-256 of the bytes computed in memory BEFORE any
   write (the byte identity; never a re-read);
2. **data** — the artifact write through the fs_gate facade (№475 —
   sandbox-resolve, symlink-safe; the gate is not weakened for the
   derived sidecar file);
3. **sidecar** — the manifest write, `<path>.manifest.json` (the №241
   naming, the pretty JSON form).

**A failed sidecar write is a LOUD error — a manifest-less media
egress cannot happen through the marked carriers** (the ADR-0166
§2.2 wording verbatim): the egress is the returned path / the stored
entry — the refusal means the program never receives it. The failure
window between the data write and the sidecar write can leave a
partial artifact on disk — the honest residue bounded by the window
and named by the program-invisible generated filename. No opt-out, no
optional flag: the marking is by default (the №320 Art. 50 posture).

## The three label channels — media (live), code (new), HTTP (new)

> **The v0.1 → v0.2 boundary.** v0.2 ADDS this section, §The
> `provenance` declaration, §The tri-state verify contract, the
> vocabulary entries, the correspondence row and the honest-limits
> rewrite. The v0.1 sections are UNCHANGED — the boundary record, the
> write order, the C2PA profile, the export form (the extends
> posture, ADR-0243; never a rewrite of a recorded form). Until the
> wave's emitters merge (№1148/№1149), the channel forms below are
> DEFINED here but NOT live on main — the spec records format, never
> a behavior that does not exist.

The niche's three channels carry the SAME digest family (the origin
and record digests of the boundary record) over three carriers, each
with its status:

| Channel | The form | Status |
|---|---|---|
| media | the sidecar C2PA profile (§The C2PA profile — the №706 base + the generation-event fields) | live — ADR-0152/0166/0222 |
| code | the provenance trailer block on the generated code artifacts + the commit trailers | new (v0.2 — the emitter is №1148) |
| HTTP | the `X-Content-Provenance` + `Content-Signature` response headers on the JSON egress | new (v0.2 — the emitter is №1148) |

### Code trailers

Every generated code artifact carries the trailer block — the
plan §IV C3 vocabulary, verbatim:

```text
AI-Generated-By: mlog/<version>
AI-Model: <model id — present only when the manifest carries one>
AI-Provider: <provider id — present only when the manifest carries one>
AI-Policy: sha256:…
AI-Grant: <grant id>
AI-Attestation: sha256:…
```

An unknown field is NOT invented — absent: the trailer vocabulary is
closed the same way the carrier registry is (a field the manifest
does not carry does not appear in a trailer). Commits that land
generated code carry the same facts as git trailers (`git
interpret-trailers` is the reference dictionary for the commit form —
the correspondence posture, not a conformance claim).

### HTTP headers

The JSON egress of `serve` and of the `respond` / `respond_html`
builtins carries:

- `X-Content-Provenance` — the digest binding of the manifest bundle
  (the same digest family the boundary record pins);
- `Content-Signature` — the response-byte binding under the keyed-
  digest mechanics the tree already carries (`hmac_sha256`, the
  fail-loud key posture of №1134 — a missing key refuses, never
  silently degrades). **No new cryptography** is introduced by this
  channel; the signature discipline stays with the attest contour's
  key surface (№1143-line), not a new one.

The label is a digest fact, not a signature: the trailer and the
header pin bytes, they never sign identity (the honest-limits
boundary below, ADR-0243 §5).

## The `provenance` declaration — the PROPOSED program surface

```text
provenance { mark_outputs, schemes, sign_key, verify_inbound }
```

The four-field declaration is PROPOSED — not in the grammar (as of
v0.2 `src/grammar.pest` carries only the `from <origin>` ProvBind of
Phase 2): `mark_outputs` (which egress classes must carry the label),
`schemes` (the accepted label schemes), `sign_key` (the keyed-digest
key surface — the fail-loud posture), `verify_inbound` (the inbound
verification posture). The grammar decision — a reserved user word
(the №1032/№1119 reservation line) or a member of the integrity axis
of ADR-0154 — is the ADR-0243 open slot; **№1149 finalizes** the
enforcement and the grammar answer. The book carries the PLANNED note
only until then — no teaching snippet for syntax that does not
parse.

## The tri-state verify contract — OK / TAMPERED / UNSIGNED

`verify-provenance` returns ONE of three verdicts, fail-closed, and
the absence of a label is a VERDICT, not a pass:

| Verdict | Meaning | Anchor |
|---|---|---|
| OK | the label present, the digest equality holds at the use site (§The freshness rule) | the spec v0.2 |
| TAMPERED | one bit of the covered bytes changed → the digest diverges → the loud refusal with the named reason | the digest-pinning negative control of №828/№873 |
| UNSIGNED | the label absent — NOT a silent pass; the inbound artifact becomes an **unverified carrier** | ADR-0243 §4 |

**The silent «нет метки = ок» is a DEFECT** (the plan §IV C3 wording
verbatim): an unverified carrier does not pass to `db_execute` — the
gate refuses with the named reason (the №1149 record; the refusal
rides the existing sink-clearance semantics, no new deny word — the
frozen №385 vocabulary stands, the grant semantics of the №334 line
are untouched). The verify does NOT re-invent signatures: the
label is a digest fact; the cryptographic signature lives in the
attest contour (ADR-0206, №1143).

## The C2PA profile — the sidecar manifests (the subset, honestly)

The sidecar record is the fixed 6-field `MediaManifest` base (№706 —
`kind`, `origin`, `conf`, `bytes_sha256`, `synthetic`, `timestamp`)
EXTENDED by the generation-event fields (`provider` / `model` /
`voice` — the ADR-0222 GenerationEvent form). The honest markers
travel: `origin: ""` (generation has no declared origin to bind) and
`conf: "unspecified"` (the ADR-0125 precedent — the manifest records
ORIGIN, the confidentiality stays with the label lattice; a value can
be «perfectly tainted and perfectly provenanced at once», ADR-0207 §5)
are statements of what the layer does NOT know, not fabricated facts.
`synthetic: true` is marked BY CONSTRUCTION on the generation path.
`media_manifest_read` (the №706 fixed form) is the read path — the
additive fields are ignored by the serde posture; the compatibility is
pinned by test (№943).

**The profile boundary (verbatim ADR-0222 §3 / ADR-0152 D5):** the
sidecar is the №241 JSON posture, NOT a binary C2PA Manifest — COSE
signatures and the JUMBF container are unvalidated; this spec claims
NO C2PA-SDK conformance. The word «C2PA» names the contour
(the profile subset over the shared vocabulary), not a certification.

## The export form — the Ledger profile

The trace-level provenance rides the Action Ledger (ADR-0167) and
exports through the ADR-0157 profile: one JSON object per line
(JSONL), the in-toto ITE-5 Statement layout
(`_type` / `subject` / `predicateType` / `predicate` — every native
record field survives, nothing invented, the subject digest is the
`args_hash` content-binding) and the PROV-JSON mapping. The
`predicateType` is a fixed versioned URI; a future incompatible
profile bumps the `/v1` suffix, never mutates field meanings.

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| an egress carrier whose boundary record is missing or refused | the side effect does NOT happen — the loud refusal names «provenance missing», reusing the frozen `SINK_CLEARANCE` class (no new deny word) | ADR-0207 §2.5, №874 |
| a substituted origin digest at the use site | REFUSED (the digest-pinning negative control) | `verify_bytes` |
| an ingress carrier's record missing | refuses ON USE, not on read — «молча пропустить» is forbidden (the №584/№601 posture) | ADR-0207 §2.5 |
| a sidecar write failure on an artifact egress | the LOUD `tts_generate(): …`-class error — the manifest-less egress never completes | ADR-0222 §2.2 |
| the sidecar digests disagreeing with the media store's facts | the consistency guard REFUSES (the №337 digest forms agree — two records of the same bytes never contradict) | №873 |
| a record-less boundary demand | the negative-control constructor REFUSES «provenance missing» | №873 |
| a TAMPERED verify verdict (one bit changed under the label) | the loud refusal with the named reason — the digest divergence is never coerced to OK | ADR-0243 §4, №828 |
| an unverified (UNSIGNED) carrier demanded by a sink | the gate refuses BEFORE the sink — `db_execute` never consumes an unverified inbound (the №1149 record) | ADR-0243 §4 |

## Vocabulary

- **boundary record** — the typed fact about one I/O crossing (the
  `ProvenanceManifest` of ADR-0207 §2.1).
- **origin digest** — the SHA-256 of the value bytes that crossed.
- **carrier** — a shared I/O builtin of the closed registry; the
  crossing records beside the value (the signature does not change).
- **sidecar manifest** — the `<path>.manifest.json` document beside an
  artifact (the №241 form; the №706 base + the ADR-0222 event fields).
- **generation event** — a synthesis that has no declared origin to
  bind (`origin: ""`), marked `synthetic: true` by construction.
- **revision** — the monotone record sequence; later records of the
  same bytes are revisions, never replacements.
- **profile (the C2PA profile)** — the honest SUBSET: the shared
  vocabulary over the sidecar form, without the binary C2PA/JUMBF
  conformance claims.
- **label channel** — one of the three carriers of the digest family:
  media (the sidecar), code (the trailer block), HTTP (the response
  headers); each carries its status — live / new (v0.2).
- **code trailer** — the closed-vocabulary `AI-*` trailer block on a
  generated artifact (or the git-trailer commit form); an unknown
  field is absent, never invented.
- **unverified carrier** — an inbound artifact that arrived without a
  valid label; the tri-state contract names the state instead of
  silently passing it.
- **tri-state verdict** — OK / TAMPERED / UNSIGNED; the absence of a
  label is a verdict, not a pass.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the sidecar form | C2PA 2.x specification | the profile SUBSET over the shared vocabulary (the claim structure and the honest markers); NO SDK conformance (ADR-0152 D5) |
| the refusal texts of the HTTP carriers | RFC 9457 (Problem Details) | the REFERENCE DICTIONARY for the problem-shaped refusals; the carriers do not emit RFC 9457 bodies in v0.1 |
| the export profile | in-toto (ITE-5 Statement) / W3C PROV-JSON | the live `ledger_export_intoto` mapping (ADR-0157) — lossless where possible, versioned by the URI suffix |
| the origin digest / the artifact identity | SPDX (the provenance vocabulary) | the reference dictionary for the artifact/provenance terms |
| the commit-trailer form | git trailers (`git interpret-trailers`) | the REFERENCE DICTIONARY for the commit form of the code channel; no conformance claim |

## Honest limits

- **Not a taint rewrite.** The label lattice keeps governing
  CONFIDENTIALITY; this layer records ORIGIN (ADR-0207 §5 — the two
  axes stay separate).
- **Not the media-domain rewrite.** The №337 C2PA store contour stays
  the media SSOT; the media carriers are NOT in the boundary registry
  — extending it is an explicit future transaction (ADR-0222 §3).
- **Tamper-EVIDENT, not tamper-PROOF** — the ADR-0167 boundary
  verbatim; an attacker who controls the process can re-record.
- **The code-trailer and HTTP-header forms — DEFINED in v0.2, the
  emitters ABSENT from main (the honest line).** v0.2 fixes the FORMS
  (§The three label channels, §The tri-state verify contract)
  through the versioned format bump the v0.1 wording promised; the
  machine EMITTERS are the wave's later naryads (№1148 — the trailers
  and the headers, №1149 — the verify and the unverified gate, №1150 —
  the conformance negatives/positive, №1151 — the post-wave docs-sync
  and the `provenance_share_bp` fact). Until they merge, main carries
  no provenance header emitter and no code-trailer writer (verified
  2026-12-24 on `40392575`: `verify-provenance`,
  `X-Content-Provenance`, `AI-Generated-By` — 0 occurrences) — the
  spec records the format, never a behavior that does not exist.
- **Not an identity system.** WebAuthn and biometric binding — OUT
  (no form, no claim). SynthID — the external reference-dictionary
  direction only, NOT an implementation. The consent/grant surface
  (C11) — another wave's line (W-I), untouched. The multi-host label
  transfer (a label re-bound across hosts) — beyond v0.2; the
  transfer semantics need their own record.
- **`tts_send` (the delivery egress) is OUTSIDE the contour** — the
  №325 sink clearance governs it; a delivery-side provenance record is
  a separate owner decision (ADR-0222 §3). The VideoSegment consumer
  path — the owner's gate (ADR-0182 §7.3).
- **No new refusal surface**: the frozen `SINK_CLEARANCE` class and
  the №385 fourteen words stand.
