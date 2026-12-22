# conformance/registry — the N2 conformance set of niche C12

**The spec under test:** [docs/spec/registry.md](../../docs/spec/registry.md)
— the niche-C12 Proposed standard, format v0.1 (2026-12-12) (the
signed package registry: the manifest, the canonical digest document,
the HMAC signature chain, the consumer pins, the fail-closed verify,
the build order; ADR-0218 over ADR-0019). **The set version:** v1 —
**25 cases** (15 positive/boundary in `cases/`, 10 negative in
`negative/`). The counter is ONLY-UP: a case is added, never removed
or merged away; a shrink is a red (the runner asserts the recorded
floor).

## What «conforms» means here

A conformance case is a MACHINE-READABLE contract on the FORMAT, not
a unit test of our code: any implementation that passes this battery
behaves like the spec on these inputs, and every negative MUST refuse
— a silent pass of a negative is the RUNNER'S failure, reported as
`SILENT PASS`. The cases carry their own expectations (`expect:` in
the YAML); the runner knows nothing outside the case files.

- **Positive/boundary** (`cases/*.yaml`): the manifest identity
  fields riding the canonical document, the pack-twice BYTE-IDENTITY,
  the canonical document form (single line, sorted file rows,
  `path`-then-`sha256`, LF only — the shape the JSON shards of the
  index norm are built from), the keygen form (32 bytes → 64 hex, the
  printed fingerprint), the signature trailer form (`signature: ` +
  64-hex HMAC, EXCLUDED from the hashed line — a signature never
  signs itself), the verify happy path, the verify idempotence over a
  re-pack (pack→sign→verify twice), the pinned build (the №911 digest
  pin + the written lockfile), the strengthened build (the
  `[registry] verify_key` pin over a signed package), the transitive
  pin chain (A→B, both re-derived), the lockfile determinism (two
  builds → byte-identical lock), the digest-pin-alone boundary (no
  key pinned — the digest pin satisfies), the deterministic re-sign
  (the same key produces the same HMAC), the EXACT-name resolve over
  a registry that also carries a near-miss tree, and the pinned
  consumer that builds with NO metadata surface present (the yank
  norm's live half).
- **Negative** (`negative/*.yaml`, `expect.verdict: error`): the
  near-miss name that never resolves (it is simply not the pinned
  package), the flipped source byte (`file digest divergence`), the
  foreign key at verify (`signature mismatch`), the verify without a
  signature (`no signature`), the deleted file (`does not match the
  tree` — the verify FAILED form), the manifest edit after the digest
  was pinned (`digest pin mismatch` — the №828 form), the pinned
  `verify_key` demanding a signature (`signature required`), the
  wrong key at build (`signature mismatch`), the advisory consult
  riding STRICTLY AFTER the integrity pass (a tampered package with a
  matching advisory row refuses as INTEGRITY — the refusal must NOT
  carry the advisory word), and the bare version with no digest pin
  (`digest pin missing` + the pinned-form teaching, №911).

## The honest contour mapping (the issue's case words → the spec v0.1)

The issue names «манифест и подпись», «аттестации», «отзыв (yank)»,
«зеркала и JSON-шарды» and «typosquatting (дистанция имён, резервные
имена)». The spec v0.1 fixes the honest contours (§The integrity
chain, §Attestations, §Revocation, §Mirrors, §The name norm):

- **The manifest and the signature**: LIVE — the mlog.toml identity
  fields + the pack/keygen/sign/verify chain (ADR-0218 §2); the
  battery drives the real `mlogpkg` CLI.
- **The attestations**: the RELEASE side is LIVE (the Sigstore keyless
  + SBOM + SHA256SUMS wiring — the C7 set's own roster carriers,
  already pinned by the conformance/build battery — no duplicate
  here); the PACKAGE-side per-package SLSA attestation is ABSENT —
  the live package-side attestation is the HMAC signature this
  battery pins.
- **The yank**: the machine is ABSENT (§Revocation — zero yank
  surface on main); the honest contour is the norm's LIVE half: the
  INTEGRITY CHAIN, not metadata, decides installability — a pinned
  consumer builds regardless of any yank surface (case 012), a new
  consumer without a pin is refused loudly (case 025) — the
  fail-closed default any future yank row composes with.
- **The mirrors and the JSON shards**: the machine is ABSENT (§Mirrors
  — the shard writer, the index hosting and the mirror list are the
  N3 line); the honest contour is the canonical digest document the
  shards are built from — deterministically sorted, byte-identical
  re-pack (cases 002/003) — and the mirror-agnostic byte-compare +
  MAC chain (a forged shard fails the same chain as a tampered tree).
- **The typosquatting**: the name-distance machine is ABSENT (§The
  name norm — zero name-validation surface on main); the honest
  contour is the EXACT-RESOLVE norm + the pin discipline: a near-miss
  name never resolves — it is simply not the pinned package (case
  016), and a same-name tree substitution fails the digest pin loudly
  (case 021).

## How to run

```bash
cargo test --test conformance_registry
```

The runner reads `conformance/registry/{cases,negative}/*.yaml`,
drives the reference implementation — the REAL `mlogpkg` CLI (the
signed package kernel of ADR-0218 §2 plus the №911 build integrity
gate; the binary is built on demand, the `MLOGPKG_REGISTRY` /
`MLOGPKG_ADVISORY_DB` env seam, the №475 real-filesystem posture) —
and fails loudly on the first divergence class, listing every failed
case. Each case builds its own temp fixture; the names are `c12-`
namespaced so the battery is order-independent.

## The case schema

```yaml
id: registry-008-build-digest-pin-happy   # the stable case id
spec_norm: "docs/spec/registry.md v0.1 §The integrity chain"  # the norm the case probes
op: build_pinned                          # the scenario the runner performs
name: c12-lib                             # the package/dependency name (c12- namespaced)
version: 1.0.0                            # the semantic version
dep_name: c12-lib                         # the transitive name (the chain op)
near_miss_name: c12-1ib                   # the typosquatting probe name
advisory: false                           # plant a matching advisory row (the order op)
expect:
  verdict: ok | error                     # error = the refusal is the contract
  code: "digest pin mismatch"             # a substring of the refusal text
  contains: ["Build OK", "lockfile"]      # substrings of the ok payload
  not_contains: ["advisory"]              # the refusal must NOT carry this
  digest_len: 64                          # the SHA-256 hex width
```

Ops: `pack_manifest`, `pack_twice`, `doc_form` (the canonical
document), `keygen_form`, `sign_form` (the trailer), `verify_happy`,
`verify_repack` (the idempotence), `build_pinned` (signed dep, no key
pin), `build_verify_key` (the strengthened consumer),
`build_twice_lock` (the determinism), `build_transitive` (the pin
chain), `build_pinned_only` (the yank contour's live half),
`build_exact_name` (the exact resolve over a near-miss neighbor),
`build_digest_alone` (the digest-pin-alone boundary), `resign_stable`
(the deterministic HMAC), `near_miss_name`, `tamper_source`,
`foreign_key`, `verify_no_sig`, `missing_file`, `manifest_edit`,
`key_pin_no_sig`, `key_pin_wrong_key`, `advisory_order`, `bare_version`.

## Honest scope

- The battery tests the FORMAT (the spec v0.1), not the quality of
  the implementation — the kernel's own suite lives in
  `mlogpkg/tests/naryad_910_signed_packages.rs`,
  `naryad_911_integrity_gate.rs`, `naryad_198_lockfile_determinism.rs`
  and the 529/559/826 pin family.
- The reference implementation is the real `mlogpkg` CLI (the issue's
  own anchor: the ADR-0218 registry contour over the 529/559/826
  pins). The release-side attestation wiring literals stay the C7
  set's surface (conformance/build) — not duplicated here.
- No yank machine, no name-distance machine, no shard writer, no
  mirror hosting, no per-package SLSA attestation, no remote server —
  ABSENT in v0.1 (the spec's own Honest limits, verified zero
  surface); the battery pins the spec's live surface and the norm's
  live consequences, never the plan's future forms.
- The registry refusals are mlogpkg CLI errors (the №475 trust
  domain) — no language refusal class grows from this set (№385
  frozen).
- The plan's ≥50-cases-per-set metric: this first battery records 25
  (the issue's own target); the counter grows with the niche, never
  shrinks. An external implementation passing this battery is the
  plan's year-scale N2 metric (≥1 per year) — outside this naryad.
