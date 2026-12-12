# Artifact Provenance — the Boundary Record and the C2PA Profile (niche C3)

**Status: Proposed standard — ниша C3, формат v0.1 (2026-12-12).**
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
[ADR-0207](../adr/0207-provenance-native-io.md) and
[ADR-0222](../adr/0222-c2pa-generation-path-egress.md); the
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

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the sidecar form | C2PA 2.x specification | the profile SUBSET over the shared vocabulary (the claim structure and the honest markers); NO SDK conformance (ADR-0152 D5) |
| the refusal texts of the HTTP carriers | RFC 9457 (Problem Details) | the REFERENCE DICTIONARY for the problem-shaped refusals; the carriers do not emit RFC 9457 bodies in v0.1 |
| the export profile | in-toto (ITE-5 Statement) / W3C PROV-JSON | the live `ledger_export_intoto` mapping (ADR-0157) — lossless where possible, versioned by the URI suffix |
| the origin digest / the artifact identity | SPDX (the provenance vocabulary) | the reference dictionary for the artifact/provenance terms |

## Honest limits

- **Not a taint rewrite.** The label lattice keeps governing
  CONFIDENTIALITY; this layer records ORIGIN (ADR-0207 §5 — the two
  axes stay separate).
- **Not the media-domain rewrite.** The №337 C2PA store contour stays
  the media SSOT; the media carriers are NOT in the boundary registry
  — extending it is an explicit future transaction (ADR-0222 §3).
- **Tamper-EVIDENT, not tamper-PROOF** — the ADR-0167 boundary
  verbatim; an attacker who controls the process can re-record.
- **The code-trailer and HTTP-header record forms — ABSENT — вне
  спеки v0.1.** The strategy plan's table names them for the niche;
  on main no such record form exists (verified: no provenance header
  emitter, no code-trailer provenance writer); v0.1 records the three
  LIVE forms only — the boundary record, the sidecar manifest, the
  Ledger export. When a machine form lands, the spec grows through a
  versioned format bump, never silently.
- **`tts_send` (the delivery egress) is OUTSIDE the contour** — the
  №325 sink clearance governs it; a delivery-side provenance record is
  a separate owner decision (ADR-0222 §3). The VideoSegment consumer
  path — the owner's gate (ADR-0182 §7.3).
- **No new refusal surface**: the frozen `SINK_CLEARANCE` class and
  the №385 fourteen words stand.
