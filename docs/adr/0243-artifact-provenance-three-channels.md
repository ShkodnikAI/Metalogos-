# ADR-0243: the artifact provenance — the three label channels (code trailers / HTTP headers / media C2PA live), the tri-state verify contract

**Status:** Proposed (executed within naryad №1147, волна W-D «Провенанс: три канала метки», P1 — the status flips to Accepted at the owner's acceptance)
**Date:** 2026-12-24
**Naryad:** №1147 (issue #2420, the dispatch gh#2429 — the owner's verbatim word of 2026-12-24 recorded in the dispatch issue)
**Depends on:** ADR-0207 (the provenance-native I/O kernel — the boundary record, the fail-closed `gate_emit`, the `PROVENANCE_SHARE` 10000 bp fact), ADR-0222 (the generation-path egress sidecar — the hash→data→sidecar order), docs/spec/artifact-provenance.md (the v0.1 → v0.2 bump rides THIS transaction), №383 (the docs language lint)
**Extends:** the C3 line (8C) — the label-channel layer ON TOP of the accepted kernel (`src/provenance.rs` and the `src/media/` contour are consumed, never rewritten; the dedup guards hold). Supersedes nothing: the spec grows through the versioned format bump v0.1 → v0.2 — the exact mechanism its own v0.1 Honest-limits wording promised («When a machine form lands, the spec grows through a versioned format bump, never silently»).
**Owner decisions:** the ADR files Proposed — the Acceptance is the separate owner word (the ADR-0242 precedent; the plan's C3 `owner_decision: true` line).

## 1. Context

The kernel is live, the label surface of the GENERATED artifacts is not. The fact-base, recounted from the tree (main `40392575`, verified 2026-12-24):

- **The kernel lives** (ADR-0207, wave 77): `src/provenance.rs` (683 lines — the `ProvenanceManifest` boundary record, the append-only map, the closed `PROVENANCE_CARRIERS` registry), the fail-closed `gate_emit` (№874), the `PROVENANCE_SHARE` 10000 bp machine fact (7/7 registered carriers live-wired, №875 — the gate_038/gate_046 floors, only-up). The media channel lives (ADR-0152 D5 / ADR-0166 / ADR-0222): the sidecar `MediaManifest` profile over the №706 base, the hash→data→sidecar write order, the loud-refusal posture.
- **The spec v0.1** (№1090) honestly recorded the code-trailer and HTTP-header record forms as ABSENT — the strategy plan's niche table named them, the tree did not carry them, and v0.1 defined the three LIVE forms only (the boundary record, the sidecar manifest, the Ledger export). The v0.2 bump closes exactly that recorded gap.
- **The gap, grepped on main** (2026-12-24): `verify-provenance`, `X-Content-Provenance`, `AI-Generated-By` — **0 occurrences**; the `provenance { }` declaration is NOT in the grammar (`src/grammar.pest` carries only the `from <origin>` ProvBind of Phase 2); the leak corpus carries no provenance negatives (the nearest neighbor is the media-class n12 vision-export fixture).
- **The numbering drift of the plan, recorded here (the №1141 form):** the strategy plan §V.5 numbered the wave's ADR as 0196 — taken (`0196-mcp-policy-gateway.md`, the ACCEPTED C1(b) flagship of 2026-10-23). The next free number is **0243** (the tail of docs/adr: `0242-compliance-mapping-registry.md` — №1141). The drift is RECORDED, the number is not silently reassigned, and no taken number is touched.
- **The plan's layout drift, honest:** the plan's §IV C3 named `src/codegen/` and `tests/provenance.rs` — neither exists in the tree. The actual generation/serve surfaces are `src/serve/` (mod.rs, ws.rs) and the respond builtins (`src/builtins/http.rs`); the existing test files are `tests/naryad_873_provenance_kernel.rs` and `tests/naryad_874_provenance_gate.rs`. The wave's later naryads follow the tree, not the plan's stale layout.

## 2. The decision — the three label channels, each with its status

| Channel | The form | Status | Anchor |
|---|---|---|---|
| **media** | the sidecar C2PA profile — `<path>.manifest.json` over the №706 6-field base + the ADR-0222 generation-event fields, the hash→data→sidecar order | **живо** (LIVE) | ADR-0152/0166/0222, `src/media/`, the spec §The C2PA profile |
| **code** | the provenance TRAILER block on the generated code artifacts + the commit trailers | **новое** (NEW — the form is fixed here and in the spec v0.2; the emitter is №1148) | the spec v0.2 §The three label channels |
| **HTTP** | the `X-Content-Provenance` + `Content-Signature` response headers on the JSON egress | **новое** (NEW — the form here; the emitter is №1148) | the spec v0.2 §The three label channels |

The code-trailer vocabulary (the plan §IV C3 form, carried verbatim into the spec v0.2):

- `AI-Generated-By: mlog/<version>`
- `AI-Model`
- `AI-Provider`
- `AI-Policy: sha256:…`
- `AI-Grant: <id>`
- `AI-Attestation: sha256:…`

**An unknown field is NOT invented — absent.** The trailer vocabulary is closed the same way the carrier registry is: a field the manifest does not carry does not appear in a trailer. The commit-trailer form rides the git trailer convention (`git interpret-trailers` is the reference dictionary for the COMMIT form — the correspondence-table posture, not a conformance claim).

**The label is a digest fact, not a signature.** The `AI-Policy` / `AI-Attestation` digests pin bytes; the cryptographic signature lives in the attest contour (ADR-0206, №1143 — `METALOGOS_ATTEST_KEY`), never in the trailer or the header. No new cryptography is introduced anywhere in this record.

The HTTP form: `X-Content-Provenance` carries the digest binding of the manifest bundle (the same digest family the boundary record pins — the origin/record digest forms of `src/provenance.rs`); `Content-Signature` binds the response bytes with the keyed-digest mechanics the tree already carries (the `hmac_sha256` primitive, the fail-loud key posture of №1134 — a missing key refuses, never silently degrades).

## 3. The `provenance { … }` declaration — the PROPOSED program surface

```
provenance { mark_outputs, schemes, sign_key, verify_inbound }
```

The four-field declaration of the strategy plan's §IV C3, carried verbatim into the spec v0.2 with the PROPOSED mark: `mark_outputs` (which egress classes must carry the label), `schemes` (the accepted label schemes), `sign_key` (the keyed-digest key surface — the fail-loud posture), `verify_inbound` (the inbound verification posture). **The grammar decision is open and this ADR does not pre-empt it:** the label-carrier form (a reserved user word — the №1032/№1119 reservation line — or a member of the integrity axis of ADR-0154) is the ADR's decision slot; **№1149 finalizes the enforcement and the grammar answer**. The book grows the syntax lines only AFTER that decision — №1147's book change is the PLANNED note only (no fenced teaching snippet, the book-audit trap of #1353 avoided by form).

## 4. The tri-state verify contract — OK / TAMPERED / UNSIGNED, fail-closed

`verify-provenance` returns ONE of three verdicts, and the absence of a label is a VERDICT, not a pass:

- **OK** — the label present and the digest equality holds at the use site (the freshness rule of the spec — the re-hash of the observed bytes equals the pinned origin digest);
- **TAMPERED** — one bit of the covered bytes changed → the digest diverges → the loud refusal with the named reason (the digest-pinning negative-control posture of №828/№873);
- **UNSIGNED** — the label absent → NOT a silent pass. **The silent «no label = ok» is a DEFECT** (the plan §IV C3 wording, carried verbatim into the spec v0.2).

An inbound artifact without a valid label becomes an **unverified carrier** — the taint-class gate before `db_execute` (the №1149 record; the refusal rides the existing sink-clearance semantics, no new deny word — the frozen №385 vocabulary stands; the grant semantics of the №334 line are untouched).

## 5. The honest limits

- **The label is a digest fact, not a signature and not a legal authorship claim** — the C2PA boundary of ADR-0222 verbatim (the contour word, no certification); the signatures live in the attest contour (№1143-line), not in the channels of this record.
- **WebAuthn / biometrics — OUT.** No form, no claim, no field.
- **SynthID — the external reference-dictionary mention only**, NOT an implementation; no watermark detection or generation rides this record.
- **The consent/grant surface (C11) — another line (W-I)**; the typed-approval contour is not touched, extended or referenced normatively here.
- **The multi-host label transfer — beyond spec v0.2.** The honest boundary: re-binding a label across hosts (a transfer of provenance between systems) needs its own record; v0.2 defines single-system forms only.
- **The media channel is NOT re-touched.** ADR-0152/0166/0222 stay the media SSOT; this record adds nothing inside `src/media/`, does not extend the carrier registry, does not move the `PROVENANCE_SHARE` floor down (the bp fact is the №1151-generated metric; the floors are only-up).
- **Tamper-EVIDENT, not tamper-PROOF** — the ADR-0167 boundary verbatim; an attacker who controls the process can re-record a label. The verify contract makes the SUBSTITUTION loud, it cannot make the RE-RECORDING impossible.
- **Until the wave's emitters merge, main carries no header/trailer writer.** The spec v0.2 records FORMS; the machine facts (the header in a serve response, the trailer on an artifact, the TAMPERED/UNSIGNED verdicts) are the later naryads' proofs — never a behavior claimed before it exists.

## 6. Consequences

- №1148 lands the emitters (the trailers on the generated artifacts + the `X-Content-Provenance` header in serve/respond), №1149 the verify + the unverified gate, №1150 the conformance negatives/positive (32 → +3, only-up, no mutation of the existing cases), №1151 the post-wave docs-sync with the `provenance_share_bp` fact.
- The grammar stays untouched in this naryad; the §3 declaration decision closes with №1149's record or a separate owner word — until then the spec marks the surface PROPOSED and the book carries the planned note.
- The spec v0.2 is the format SSOT for the three channels; a channel's machine form changing later means another versioned spec bump, never a silent edit.
- The numbering drift of §1 (0196 → 0243) is the record of record: the plan's ADR digits are hints, the tail of docs/adr is the allocator — the same lesson the №1141 record fixed for the plan's counters.
