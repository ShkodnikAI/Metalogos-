#!/usr/bin/env python3
"""Naryad №1090 (issue #2279, wave N-1, P2): generate the N2 conformance
case battery of niche C3 — conformance/provenance/{cases,negative}/*.yaml.
The cases are DATA for tests/conformance_provenance.rs; the schema is fixed
by the runner. Re-run to regenerate deterministically."""
import hashlib
import os

ROOT = "/home/z/my-project/conformance/provenance"
N = "docs/spec/artifact-provenance.md v0.1"


def sha256_hex(text):
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def case(cid, norm, op, expect, body=""):
    text = f"id: {cid}\nspec_norm: \"{norm}\"\nop: {op}\n{body}expect:\n"
    text += f"  verdict: {expect.get('verdict', 'ok')}\n"
    for k in ("code", "contains", "channel", "direction", "kind", "origin",
              "conf", "provider", "model", "voice", "statement_type",
              "predicate_type"):
        if k in expect:
            text += f'  {k}: "{expect[k]}"\n'
    for k in ("digest_hex", "attestations", "registry_size"):
        if k in expect:
            text += f"  {k}: {expect[k]}\n"
    for k in ("synthetic", "pretty"):
        if k in expect:
            text += f"  {k}: {str(expect[k]).lower()}\n"
    if "native_fields" in expect:
        text += "  native_fields: [" + ", ".join(expect["native_fields"]) + "]\n"
    return text


def s(k, v):
    return f"{k}: \"{v}\"\n"


cases = []

# ── positives / boundaries (18) ────────────────────────────────────────

# 001 — the boundary record: the typed fact about one crossing
cases.append(("001-boundary-record.yaml", case(
    "prov-001-boundary-record", f"{N} §The boundary record", "boundary_record",
    {"verdict": "ok", "channel": "file", "direction": "ingress"},
    s("carrier", "read_file")
    + s("bytes", "the c3 boundary record bytes")
    + "revision: 0\nrecorded_at: 100\n")))

# 002 — the origin digest is the byte identity (the G5 form)
cases.append(("002-origin-digest-pinned.yaml", case(
    "prov-002-origin-digest-pinned", f"{N} §The boundary record (origin_digest)", "digest_form",
    {"verdict": "ok", "digest_hex": sha256_hex("the c3 digest pin bytes")},
    s("bytes", "the c3 digest pin bytes")
    + s("bytes_other", "the OTHER bytes the digest must not equal"))))

# 003 — the carrier registry is the closed vocabulary
cases.append(("003-registry-closed.yaml", case(
    "prov-003-registry-closed", f"{N} §The boundary record (the carrier registry)", "registry_closed",
    {"verdict": "ok", "registry_size": 7},
    "carriers:\n"
    "  - name: read_file\n    channel: file\n    direction: ingress\n"
    "  - name: write_file\n    channel: file\n    direction: egress\n"
    "  - name: http_get\n    channel: network\n    direction: ingress\n"
    "  - name: http_post\n    channel: network\n    direction: egress\n"
    "  - name: http_post_stream_open\n    channel: network\n    direction: egress\n"
    "  - name: respond\n    channel: respond\n    direction: egress\n"
    "  - name: print\n    channel: print\n    direction: egress\n"
    "absent: [\"media_save\", \"vision_export\"]\n")))

# 004 — the record digest pins the row (deterministic, field-sensitive)
cases.append(("004-record-digest-row.yaml", case(
    "prov-004-record-digest-row", f"{N} §The boundary record (record_digest)", "record_digest",
    {"verdict": "ok"},
    s("carrier", "respond")
    + s("bytes", "the c3 row-pinning body")
    + "revision: 7\nrecorded_at: 123\nrevision2: 8\nrecorded_at2: 123\n")))

# 005 — the freshness rule: the same bytes verify
cases.append(("005-verify-fresh-ok.yaml", case(
    "prov-005-verify-fresh-ok", f"{N} §The freshness rule", "verify_fresh",
    {"verdict": "ok"},
    s("carrier", "read_file")
    + s("bytes", "the c3 fresh payload re-hashes to its pin"))))

# 006 — two records of the same bytes are two attestations (append-only map)
cases.append(("006-two-attestations-agree.yaml", case(
    "prov-006-two-attestations-agree", f"{N} §The boundary record (the append-only map)", "map_two_attestations",
    {"verdict": "ok", "attestations": 2},
    s("carrier_a", "read_file")
    + s("carrier_b", "write_file")
    + s("bytes", "the c3 bytes attested twice — neither contradicts"))))

# 007 — the revision sequence is monotone across the seam
cases.append(("007-revision-monotone.yaml", case(
    "prov-007-revision-monotone", f"{N} §The boundary record (revision)", "revision_monotone",
    {"verdict": "ok"},
    s("carrier_ingress", "read_file")
    + s("carrier_egress", "write_file")
    + s("bytes", "the c3 monotone sequence bytes"))))

# 008 — an ingress crossing records ingress/file (read_file)
cases.append(("008-ingress-read-file.yaml", case(
    "prov-008-ingress-read-file", f"{N} §The boundary record", "ingress_records",
    {"verdict": "ok", "channel": "file", "direction": "ingress"},
    s("carrier", "read_file")
    + s("bytes", "the c3 read_file ingress crossing"))))

# 009 — an ingress crossing records ingress/network (http_get)
cases.append(("009-ingress-http-get.yaml", case(
    "prov-009-ingress-http-get", f"{N} §The boundary record", "ingress_records",
    {"verdict": "ok", "channel": "network", "direction": "ingress"},
    s("carrier", "http_get")
    + s("bytes", "the c3 http_get ingress crossing"))))

# 010 — an egress crossing records egress/file (write_file)
cases.append(("010-egress-write-file.yaml", case(
    "prov-010-egress-write-file", f"{N} §The boundary record", "egress_records",
    {"verdict": "ok", "channel": "file", "direction": "egress"},
    s("carrier", "write_file")
    + s("bytes", "the c3 write_file egress crossing"))))

# 011 — the streaming open rides the same network-egress boundary
cases.append(("011-egress-stream-open.yaml", case(
    "prov-011-egress-stream-open", f"{N} §The boundary record (the carrier registry)", "egress_records",
    {"verdict": "ok", "channel": "network", "direction": "egress"},
    s("carrier", "http_post_stream_open")
    + s("bytes", "the c3 streaming-open egress crossing"))))

# 012 — the use-site rule finds the recorded crossing
cases.append(("012-require-recorded-ok.yaml", case(
    "prov-012-require-recorded-ok", f"{N} §The refusal set", "require_recorded",
    {"verdict": "ok"},
    s("carrier", "print")
    + s("bytes", "the c3 recorded crossing vouches for its digest"))))

# 013 — verify_origin: the record exists AND the bytes re-hash to it
cases.append(("013-verify-origin-ok.yaml", case(
    "prov-013-verify-origin-ok", f"{N} §The freshness rule", "verify_origin_ok",
    {"verdict": "ok"},
    s("carrier", "respond")
    + s("bytes", "the c3 verify-origin agreement payload"))))

# 014 — the generation-event sidecar golden (the №706 base + the ADR-0222 fields)
cases.append(("014-sidecar-golden.yaml", case(
    "prov-014-sidecar-golden", f"{N} §The C2PA profile", "sidecar_golden",
    {"verdict": "ok", "kind": "tts_generate", "origin": "", "conf": "unspecified",
     "synthetic": True, "provider": "conformance-provider", "model": "conformance-model",
     "voice": "conformance-voice", "pretty": True,
     "digest_hex": sha256_hex("the c3 generated audio bytes")},
    s("bytes", "the c3 generated audio bytes")
    + s("provider", "conformance-provider")
    + s("model", "conformance-model")
    + s("voice", "conformance-voice"))))

# 015 — the read path returns the 6-field base; the additive fields are ignored
cases.append(("015-sidecar-read-base.yaml", case(
    "prov-015-sidecar-read-base", f"{N} §The C2PA profile (media_manifest_read)", "sidecar_read_base",
    {"verdict": "ok", "synthetic": True,
     "digest_hex": sha256_hex("the c3 additive-fields audio bytes")},
    s("bytes", "the c3 additive-fields audio bytes")
    + s("provider", "conformance-provider")
    + s("model", "conformance-model")
    + s("voice", "conformance-voice"))))

# 016 — the conservative read: a manifest WITHOUT the synthetic field reads marked
cases.append(("016-sidecar-conservative-default.yaml", case(
    "prov-016-sidecar-conservative-default", f"{N} §The C2PA profile (the conservative posture)", "sidecar_conservative_default",
    {"verdict": "ok", "synthetic": True},
    'manifest_json: "{ \\"kind\\": \\"image\\", \\"origin\\": \\"pre-337-store\\", '
    '\\"conf\\": \\"public\\", \\"bytes_sha256\\": \\"' + sha256_hex("the pre-337 bytes")
    + '\\", \\"timestamp\\": \\"2026-12-12T00:00:00Z\\" }"\n')))

# 017 — the store entry's insert-time fact and the provenance layer agree
cases.append(("017-store-entry-agrees.yaml", case(
    "prov-017-store-entry-agrees", f"{N} §The refusal set (the consistency posture)", "store_entry_sha",
    {"verdict": "ok", "digest_hex": sha256_hex("the c3 store-entry plaintext bytes")},
    s("kind", "image")
    + s("bytes", "the c3 store-entry plaintext bytes")
    + s("origin_name", "c3-generation-source")
    + s("origin_kind", "generation"))))

# 018 — the consistency agreement: the record over the media digest vouches for the bytes
cases.append(("018-consistency-agree.yaml", case(
    "prov-018-consistency-agree", f"{N} §The refusal set (№873)", "consistency_agree",
    {"verdict": "ok"},
    s("kind", "audio")
    + s("bytes", "the c3 consistency payload — одинаковые байты"))))

# 019 — the fixed write order: hash (in memory) → data → sidecar
cases.append(("019-write-order-ok.yaml", case(
    "prov-019-write-order-ok", f"{N} §The write order", "write_order",
    {"verdict": "ok"},
    s("bytes", "the c3 ordered artifact bytes")
    + s("provider", "conformance-provider")
    + s("model", "conformance-model")
    + s("voice", "conformance-voice"))))

# 020 — the Ledger export profile: the in-toto Statement layout
cases.append(("020-export-intoto.yaml", case(
    "prov-020-export-intoto", f"{N} §The export form", "export_intoto",
    {"verdict": "ok",
     "statement_type": "https://in-toto.io/Statement/v0.1",
     "predicate_type": "https://metalogos.dev/attestations/action-ledger/v1",
     "native_fields": ["seq", "ts", "kind", "actor", "action", "scope",
                       "prevHash", "recordHash", "keyId", "signature"]},
    "record:\n"
    "  seq: 7\n"
    "  ts: 1765700000\n"
    '  kind: "action"\n'
    '  actor: "conformance-c3"\n'
    '  action: "deny.SINK_CLEARANCE"\n'
    '  scope: "provenance"\n'
    f"  args_hash: \"{sha256_hex('the c3 export args')}\"\n")))

# ── negatives (12) ─────────────────────────────────────────────────────

# 021 — a forged carrier name is not a crossing
cases.append(("021-neg-forged-carrier.yaml", case(
    "prov-021-neg-forged-carrier", f"{N} §The refusal set", "boundary_record",
    {"verdict": "error", "code": "not a registered I/O carrier"},
    s("carrier", "media_save")
    + s("bytes", "the c3 forged-carrier bytes")
    + "revision: 0\nrecorded_at: 100\n")))

# 022 — the origin digest is the G5 pin: malformed forms refuse
cases.append(("022-neg-malformed-digest.yaml", case(
    "prov-022-neg-malformed-digest", f"{N} §The boundary record (record_digest)", "malformed_digest",
    {"verdict": "error", "code": "SHA-256"},
    'carrier: "read_file"\n'
    'bad_digests: ["", "zz", "AAAA", "'
    + "a" * 63 + '", "'
    + "a" * 65 + '", "'
    + "g" * 64 + '"]\n')))

# 023 — «метка изменена» (the digest substitution): the bytes changed → refusal
cases.append(("023-neg-substituted-bytes.yaml", case(
    "prov-023-neg-substituted-bytes", f"{N} §The freshness rule", "verify_fresh",
    {"verdict": "error", "code": "digest mismatch"},
    s("carrier", "read_file")
    + s("bytes", "the c3 original payload")
    + s("bytes_other", "the c3 SUBSTITUTED payload"))))

# 024 — the use-site rule: an unrecorded digest refuses «provenance missing»
cases.append(("024-neg-require-unrecorded.yaml", case(
    "prov-024-neg-require-unrecorded", f"{N} §The refusal set", "require_unrecorded",
    {"verdict": "error", "code": "SINK_CLEARANCE", "contains": "provenance missing"},
    s("bytes", "c3-neg-require-never-crossed-sentinel"))))

# 025 — verify_origin refuses the substituted bytes even over a recorded row
cases.append(("025-neg-verify-origin-substitution.yaml", case(
    "prov-025-neg-verify-origin-substitution", f"{N} §The freshness rule", "verify_origin_ok",
    {"verdict": "error", "code": "digest mismatch"},
    s("carrier", "respond")
    + s("bytes", "the c3 recorded row bytes")
    + s("bytes_other", "the c3 observed-but-different bytes"))))

# 026 — the fail-closed egress gate: no live record → the side effect refuses
cases.append(("026-neg-gate-forged-carrier.yaml", case(
    "prov-026-neg-gate-forged-carrier", f"{N} §The refusal set (№874)", "gate_emit",
    {"verdict": "error", "code": "SINK_CLEARANCE", "contains": "provenance missing"},
    s("carrier", "forged_carrier_c3")
    + s("bytes", "the c3 gate-refused bytes"))))

# 027 — the map is append-only: the exact duplicate refuses
cases.append(("027-neg-map-duplicate.yaml", case(
    "prov-027-neg-map-duplicate", f"{N} §The boundary record (the append-only map)", "map_duplicate",
    {"verdict": "error", "code": "already in the map"},
    s("carrier", "read_file")
    + s("bytes", "the c3 duplicated row bytes"))))

# 028 — a manifest-less read: the EMPTY sidecar is a loud refusal
cases.append(("028-neg-sidecar-empty.yaml", case(
    "prov-028-neg-sidecar-empty", f"{N} §The write order (the loud refusal)", "sidecar_parse",
    {"verdict": "error", "code": "EMPTY"},
    'manifest_json: ""\n')))

# 029 — a corrupt sidecar is a loud refusal
cases.append(("029-neg-sidecar-corrupt.yaml", case(
    "prov-029-neg-sidecar-corrupt", f"{N} §The C2PA profile (media_manifest_read)", "sidecar_parse",
    {"verdict": "error", "code": "corrupt"},
    'manifest_json: "{c3 not json"\n')))

# 030 — the incomplete sidecar (the №706 fixed form is missing a field) refuses
cases.append(("030-neg-sidecar-incomplete.yaml", case(
    "prov-030-neg-sidecar-incomplete", f"{N} §The C2PA profile", "sidecar_parse",
    {"verdict": "error", "code": "missing field"},
    'manifest_json: "{ \\"kind\\": \\"image\\", \\"origin\\": \\"incomplete\\", '
    '\\"conf\\": \\"public\\", \\"timestamp\\": \\"2026-12-12T00:00:00Z\\" }"\n')))

# 031 — «подмена bytes_sha256»: the sidecar digest disagrees with the store's fact
cases.append(("031-neg-sidecar-digest-swap.yaml", case(
    "prov-031-neg-sidecar-digest-swap", f"{N} §The refusal set (№873)", "sidecar_digest_swap",
    {"verdict": "error", "code": "does not agree"},
    s("kind", "image")
    + s("bytes", "the c3 true store bytes")
    + s("bytes_other", "the c3 swapped digest bytes"))))

# 032 — the write order broke: the sidecar does not pin the bytes on disk
cases.append(("032-neg-write-order-hash-mismatch.yaml", case(
    "prov-032-neg-write-order-hash-mismatch", f"{N} §The write order", "write_order_hash_mismatch",
    {"verdict": "error", "code": "on disk"},
    s("bytes", "the c3 disk bytes")
    + s("bytes_other", "the c3 hash-source bytes — NOT what landed on disk")
    + s("provider", "conformance-provider")
    + s("model", "conformance-model")
    + s("voice", "conformance-voice"))))

# ── the writer ─────────────────────────────────────────────────────────

os.makedirs(os.path.join(ROOT, "cases"), exist_ok=True)
os.makedirs(os.path.join(ROOT, "negative"), exist_ok=True)

n_pos = 0
for name, text in cases:
    sub = "negative" if "-neg-" in name else "cases"
    path = os.path.join(ROOT, sub, name)
    with open(path, "w", encoding="utf-8") as f:
        f.write(text)
    if sub == "cases":
        n_pos += 1

n_neg = len(cases) - n_pos
print(f"generated {len(cases)} case files: {n_pos} positive/boundary in cases/, {n_neg} negative in negative/")
