# Package Registry — the Signed Package Format and the Name Norm (niche C12)

**Status: Proposed standard — ниша C12, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): the
format of the package registry — the manifest, the digest/signature
integrity chain, the consumer pins, the advisory pass, the revocation
(yank) form, the mirror protocol, the static-index shards and the
name norm — plus the refusal set and the machine fact that pins the
chain. The machine content is live on main: the signed-package
kernel (`mlogpkg pack/keygen/sign/verify` — ADR-0218 §4, the
`mlogpkg/src/main.rs` crate over the ADR-0019 charter), the
consumer-side integrity gate (№911 — the digest pin and the
`[registry]` verification-key pin, the build order), the machine fact
REPRO_BITFORBIT 10000 bp (the pair 11/11 — the explicit roster
`scripts/ci/gate_043_goals.txt`, only-up, each row a quoted wiring
literal + the alive composition site; №912/№841), and the pins
(`mlogpkg/tests/naryad_910_signed_packages.rs`,
`mlogpkg/tests/naryad_911_integrity_gate.rs`,
`mlogpkg/tests/naryad_198_lockfile_determinism.rs`). The ADR record is
[ADR-0218](../adr/0218-reproducible-build-signed-registry.md) over the
charter [ADR-0019](../adr/0019-mlogpkg.md).

This page REFERENCES the frozen contracts, it never redefines them:
the registry refusals stay mlogpkg CLI errors (№475 — the mlogpkg
trust domain, argv/config-driven; they are NOT new language refusal
classes and the frozen №385 vocabulary does not grow), and the
Ledger/DSSE contour (ADR-0167) journals nothing on the package path —
a CLI is not the runtime executor; tamper events are loud CLI
refusals, not Ledger rows (ADR-0218 §3).

## The registry layout — the local store, the charter's posture

The registry is the LOCAL store `~/.mlog/registry/<pkg-name>/`
(ADR-0019 §4): each package directory carries its own `mlog.toml`
manifest and the source files; there is no remote server — packages
are installed by copying, and a publish/fetch server is a future
phase (the charter's own words). The layout is what the integrity
chain guards: every consumer-side verification re-derives the digest
document FROM THE REGISTRY TREE, so a tampered tree cannot pass the
pin (the №911 gate).

## The manifest — the package identity

The manifest is `mlog.toml` (the ADR-0019 §2 format, mirroring
`Cargo.toml` for familiarity):

| Field | Meaning | Anchor |
|---|---|---|
| `package.name` | the project identifier (the registry directory name) | ADR-0019 §2 |
| `package.version` | the semantic version | ADR-0019 §2 |
| `package.edition` | the language edition (default `2024`) | ADR-0019 §2 |
| `dependencies.<pkg>` | the version constraint, OR the pinned form `{ version = "…", digest = "<64 hex>" }` | №911/№828 — the digest pin |

The lockfile is deterministically sorted (the №198
`lockfile_determinism` carrier — two builds produce the byte-identical
lock), so the resolved set is comparable across machines.

## The integrity chain — digest + signature (the №828 pin-the-digest form)

- **`mlogpkg pack`** — builds the canonical digest document of the
  package tree: JSON, sorted keys, LF, no timestamps; a re-pack of the
  same tree is BYTE-IDENTICAL (the `pack_twice_byte_identity` roster
  carrier). The package digest is sha256 over the document's bytes.
- **`mlogpkg keygen`** — a 32-byte key from `/dev/urandom`, hex,
  written `0600` (unix).
- **`mlogpkg sign --key`** — HMAC-SHA256 over the 32 digest bytes
  (`hmac` + `sha2` already in the workspace graph — the supply-chain
  surface grew by ZERO Cargo.lock entries, ADR-0218 §6). The signature
  trailer is EXCLUDED from the hashed document — a signature never
  signs itself.
- **`mlogpkg verify --key`** — fail-closed by construction: re-derives
  the document from the tree, compares BYTE-FOR-BYTE, recomputes the
  MAC in constant time; every divergence names itself.
- **The consumer pins (№911):** the dependency contract grows the
  digest pin (`[dependencies] pkg = { version = "…", digest = "…" }`)
  and the verification-key pin (`mlog.toml [registry] verify_key` —
  when set, EVERY dependency must carry a VERIFIED signature; the
  digest pin alone no longer satisfies the integrity pass).
- **The build order (№911, every refusal BEFORE the effect — the
  №845 form):** resolve → re-derive the digest document from the
  registry tree → byte-compare with the pin → verify the signature
  when the tree carries one and a key is pinned → consult the advisory
  DB (№198) STRICTLY AFTER the integrity pass → write the lock → run
  the semantic check.
- **The machine fact:** REPRO_BITFORBIT 10000 bp — the verified
  roster carriers / all roster carriers × 10000 bp (№912); the roster
  is the explicit `gate_043_goals.txt` (11 carriers: the pack-twice
  identity, the sign/verify happy path, the source-tamper and
  foreign-key refusals, the lockfile determinism, the pinned build,
  the tamper-before-semantic-check refusal, the advisory-after-integrity
  order, and the three release-chain wiring literals — the SHA256SUMS
  attach, the CycloneDX SBOM for-exactly-that-binary, the Sigstore
  keyless attestation). The roster NEVER shrinks to pass (the №476
  no-shelter rule in its registry face); the floor is only-up.

## The refusal set (the mlogpkg CLI, the №475 trust domain)

| Violation | Verdict | Anchor |
|---|---|---|
| a flipped source byte (the tree↔document byte comparison fails) | the named CLI refusal — fail-closed | `test_n910_verify_detects_source_tamper` |
| a foreign verification key (the MAC does not match) | the named CLI refusal | `test_n910_verify_detects_foreign_key` |
| a stripped signature with `verify_key` pinned | the named CLI refusal — the digest pin alone does not satisfy | №911 |
| a manifest edit after the digest was pinned | the named CLI refusal (the re-derived document diverges) | №910/№828 |
| a tampered registry tree at build | the refusal BEFORE the semantic check | `n911_tampered_registry_refuses_before_semantic_check` |
| the advisory DB consulted before the integrity pass | the order violation is the refusal class itself — integrity FIRST | `n911_advisory_consult_rides_after_integrity` |
| the happy path | journals nothing — no event, no noise | №911 (the ADR-0218 §4.2 wording) |

No language refusal class grows from this spec (№475/№385); the
vocabulary lives in the CLI error surface.

## Revocation — the yank form (the norm; the machine ABSENT)

**The norm this spec fixes:** a yank is a registry METADATA row
marking a package version non-installable for NEW consumers — never a
deletion (the loud-bookkeeping posture: the row stays, the fact
stays). An already-pinned consumer (a digest pin in `mlog.toml`) is
NOT affected by a yank — the pin is the consumer's own vouch, and the
integrity chain, not the metadata, decides installability. **The
machine on main: ABSENT — вне спеки v0.1** (verified: zero yank
surface in the mlogpkg crate); the N2 set (№1099,
`conformance/registry/` — 25 cases, including the typosquatting
cases) versions against the norm.

## Attestations — the SLSA dictionary (the release side is LIVE)

The RELEASE side carries the live attestations: SLSA build-provenance
and SBOM attestations signed through GitHub's Sigstore keyless
integration — «no human-held signing key» (`.github/workflows/
release.yml:14`; the roster carriers `release_sha256sums_attach`,
`release_sbom_for_that_binary`, `release_sigstore_keyless`). The
PACKAGE side (a per-package provenance attestation beyond the
HMAC signature) is **ABSENT — вне спеки v0.1**; this spec claims no
SLSA conformance — SLSA is the vocabulary, the level is the target
(the C7 spec carries the same posture).

## The name norm — typosquatting (the norm; the machine ABSENT)

**The norm this spec fixes:** a registry name resolves EXACTLY — a
consumer resolves the pinned name verbatim, never a near-miss; the
defense of v0.1 IS the pin discipline (the digest pin + the
verification-key pin make a name substitution fail the integrity
chain loudly). The name-distance/reserved-name machinery (the
typosquatting defense practice: the edit distance, the reserved
prefixes, the popular-name armor) is **ABSENT — вне спеки v0.1**
(verified: zero name-validation surface in `cmd_init`/`cmd_add` on
main); the N2 set carries the typosquatting cases per the plan.

## Mirrors and the static index — the shard protocol (the norm; the machine ABSENT)

**The norm this spec fixes:** the static index is a set of
JSON shards — an append-only, deterministically sorted map
(package → versions → `{digest, signature}`), servable by ANY mirror;
the mirror serves the SAME digest-pinned shards and gains NO trust of
its own — the trust stays the consumer's pinned verification key (a
mirror can withhold, never forge; a forged shard fails the same
byte-compare + MAC chain as a tampered tree). The shard writer, the
index hosting and the mirror list are the N3 line — **ABSENT — вне
спеки v0.1**; the TUF/mirror practice (threshold metadata, key
rotation, mirror quorum) is the REFERENCE DICTIONARY only — no
threshold/quorum machine is claimed.

## Vocabulary

- **registry** — the local package store `~/.mlog/registry/<pkg-name>/`
  (ADR-0019 §4); no remote server on main.
- **manifest** — the `mlog.toml` of a package: the identity fields +
  the dependency map (constraint or the pinned form).
- **canonical digest document** — the deterministic JSON over the
  package tree; the digest is its sha256; re-pack is byte-identical.
- **digest pin** — the consumer's `digest = "<64 hex>"` dependency
  entry (№911/№828).
- **verification-key pin** — the `[registry] verify_key` entry; when
  set, every dependency must carry a VERIFIED signature.
- **advisory DB** — the manually-maintained local vulnerability file
  (№198; the header states the limits), consulted strictly AFTER the
  integrity pass.
- **yank** — the revocation metadata row: non-installable for new
  consumers, never a deletion; pinned consumers unaffected.
- **shard** — the append-only, deterministically sorted JSON slice of
  the index; mirror-servable, mirror-untrusted.
- **typosquatting** — the near-miss name substitution; defended in
  v0.1 by the pin discipline, the distance machine is outside.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| digest pin + verification-key pin | the digest-pinning practice (the lockfile + checksum discipline of the native package managers) | the №828/№911 form: the pin is the vouch, the chain is the check; NOT a claim of conformance to any manager |
| the release attestations | SLSA provenance/attestation vocabulary, Sigstore keyless | the LIVE release wiring (release.yml) uses the vocabulary; the level is a target, no conformance claim |
| yank | the registry revocation practice (crates.io/cargo yank semantics) | the norm matches the dictionary shape (new consumers blocked, existing pins unaffected); the machine is ABSENT on main |
| mirror + shard | TUF (the target-metadata dictionary), the static-registry mirror practice | the REFERENCE DICTIONARY only: the mirror gains no trust, the shards are digest-pinned; no threshold/quorum machine |
| typosquatting | the name-squatting defense practice (name distance, reserved names) | the practice names the threat; the v0.1 defense is the pin, the distance machine is ABSENT |
| advisory DB | RustSec/OSV advisory databases (the dictionary shape) | the local manual file (№198) carries the same record shape; freshness is honest-manual |

## Honest limits

- **Not a remote registry.** No publish/fetch server, no upload API,
  no account system — the local store only (ADR-0019 §4). The hosting
  and its infrastructure are the N5 contour — the spec fixes the
  FORMAT and the POLICY, never an operator.
- **Not authenticity.** The pinned-digest / pinned-key model is an
  integrity chain, not a PKI trust web: whoever pins the digest
  vouches for it; a compromised producer machine that pins a tampered
  digest defeats the pin — the defense is the pinned VERIFICATION key
  + the signature (the ADR-0218 §5 wording carried verbatim).
- **The yank/mirror/shard/name-distance machines are ABSENT.** The
  norms above are the spec's; no machine on main implements them
  (verified zero-surface); the N2/N3 sets own the machines. Nothing
  «planned» is claimed as present.
- **The advisory DB is manual.** The №198 header states the limits —
  the freshness is a manual process, and the spec does not dress it as
  a service.
- **The trust domain is the CLI (№475).** No language refusal class
  grows; the grammar, the builtin registry and the goldens are a zero
  diff on this spec's lane.
- **Not the external audit.** No external institutional audit is
  procured by this spec; the kamerton form (№618) stays the
  owner-forwarded external re-verification channel (the C7 spec's
  ≤10-command instruction).
