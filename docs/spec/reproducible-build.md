# Reproducible Build — the Registry Package Path and the Release Digest Chain (niche C7)

**Status: Proposed standard — ниша C7, формат v0.1 (2026-12-12).**
This page is the N1 niche spec of the strategy plan (the
«publish the definition before everyone else» step; ADR-0201): what
«reproducible» MEANS for a Metalogos release — the honest scope, the
machine-checked definition, and the ≤10-command verification
instruction written out of the live release contour. The machine
content is live on main: the signed package path (`mlogpkg pack` /
`sign` / `verify` / `keygen` — the canonical digest document and the
HMAC pin of ADR-0218 §2.2), the release workflow
(`.github/workflows/release.yml` — the binary, the CycloneDX 1.5
SBOM, the SLSA build-provenance + SBOM attestations through
GitHub's Sigstore keyless integration, `SHA256SUMS`, `BUILD-INFO.txt`),
the kamerton external verification precedent (№618), and the roster
registry `scripts/ci/gate_043_goals.txt`. The ADR record is
[ADR-0218](../adr/0218-reproducible-build-signed-registry.md); the
machine fact is `REPRO_BITFORBIT` 10000 bp (11/11 — №912, the floor
10000, only-up).

## The definition — the verified share of an explicit roster

**REPRO_BITFORBIT := (the verified roster carriers / all roster
carriers) × 10000 bp** (ADR-0218 §2). A CARRIER is a live, CI-checked
chain «re-derive → compare byte-for-byte → refuse on divergence»:

- the pack-twice byte identity of a package's canonical digest
  document (JSON, sorted keys, LF, no timestamps);
- the lockfile determinism (the live №198 test);
- the digest-verify tamper refusals;
- the release-workflow wiring literals (the SHA256SUMS recompute, the
  SBOM for-exactly-that-binary binding, the Sigstore keyless
  attestation) — quoted from the live wiring source, checked, never
  declared.

The roster is the explicit registry (`gate_043_goals.txt` — the
№862/№894 form): each row carries the quoted literal and the alive
composition site. Live: 11/11.

**The honest scope boundary (R38(8), verbatim):** «C7 — жёстко по
триггеру (первый гос/банк пилот; Nix не открывать раньше)». The
bit-for-bit TOOLCHAIN lane (and Nix) opens only at the first gov/bank
pilot; before the trigger the fact's scope is the registry package
path plus the release digest chain. A future widening of the roster
can only raise the numerator together with the denominator — the
floor never falls (the №841 form).

## The registry package path — the signed digest document

`mlogpkg pack` builds the canonical digest document of the package
tree; the package digest is the SHA-256 of its bytes; `sign` is
HMAC-SHA256 over the 32 digest bytes; `verify` re-derives the
document from the tree, compares BYTE-FOR-BYTE, and recomputes the
MAC in constant time (ADR-0218 §2.2). The trust anchor of this
phase is the explicit verification-key pin in `mlog.toml
[registry]`; PKI / Web-of-Trust is out of phase (§5 of the ADR).
The refusals are mlogpkg CLI errors (the №475 trust domain) — NOT
new language refusal classes; the frozen №385 vocabulary does not
grow.

## The release digest chain — the live contour

The publication workflow (`release: published`) builds the tagged
commit with `cargo build --release --locked -p metalogos-server
--bin mlog`, records the exact toolchain (`rustc -Vv`, `cargo -V`,
the runner image, the source commit, the tag, the prerelease flag)
into `BUILD-INFO.txt`, generates the CycloneDX 1.5 SBOM for exactly
that binary, signs the two attestations (build provenance + SBOM)
through the Sigstore keyless integration («no human-held signing
key»), and attaches binary + SBOM + `BUILD-INFO.txt` +
`SHA256SUMS` to the release.

## The verification instruction — ≤10 commands, from the live contour

For a published release `vX.Y.Z` (the owner's publication act — the
machine decorates a release the owner already published):

```
1  gh release download vX.Y.Z --repo ShkodnikAI/Metalogos- \
     -p 'SHA256SUMS' -p 'mlog-linux-x86_64' \
     -p 'mlog-linux-x86_64.cdx.json' -p 'BUILD-INFO.txt'
2  sha256sum -c SHA256SUMS                                   # the three digests
3  grep -E 'prerelease|source commit' BUILD-INFO.txt         # the release class + the tree
4  gh attestation verify mlog-linux-x86_64 --repo ShkodnikAI/Metalogos-
5  jq -e '.bomFormat=="CycloneDX" and .specVersion=="1.5"' mlog-linux-x86_64.cdx.json
6  git clone https://github.com/ShkodnikAI/Metalogos-.git && cd Metalogos-
7  git checkout $(grep 'source commit' ../BUILD-INFO.txt | cut -d' ' -f3)
8  rustup install $(grep 'host:' ../BUILD-INFO.txt | head -1 | cut -d: -f2 | xargs) # the pinned toolchain
9  cargo build --release --locked -p metalogos-server --bin mlog
10 sha256sum target/release/mlog                             # compare against SHA256SUMS
```

Commands 1–5 verify the PUBLISHED chain (digests, attestations, SBOM)
against the live API; 6–10 re-derive the binary from the recorded
tree. The bit-identity of step 10 holds on the recorded runner
family (`BUILD-INFO.txt` names it) — the kamerton precedent (№618)
is the proven external re-verification form; a different
linker/glibc generation can shift bytes (the honest residue —
`BUILD-INFO.txt` states the runner image exactly so the verifier
knows). The release checklist's own step 6 pins the
`gh attestation verify` spot-check form
(docs/release-checklist.md).

## The refusal set (format → verdict)

| Violation | Verdict | Anchor |
|---|---|---|
| the pack-twice byte identity diverges | the pack REFUSES (the carrier chain reddens CI) | ADR-0218 §2.1 |
| a tampered package tree (the re-derived digest document ≠ the recorded one) | `verify` REFUSES byte-for-byte | ADR-0218 §2.2 |
| the MAC comparison fails | the constant-time REFUSAL | ADR-0218 §2.2 |
| a release asset digest mismatch at download | `sha256sum -c` FAILS (the verifier's exit ≠ 0 — loud, never ignored) | the live contour |
| the attestation absent/invalid | `gh attestation verify` FAILS | the release checklist step 6 |

The registry refusals stay mlogpkg CLI errors — the №475 trust
domain; the language surface (grammar, builtins, goldens) is a zero
diff.

## Vocabulary

- **carrier** — one live re-derive → compare → refuse chain of the
  roster.
- **the canonical digest document** — the sorted-key JSON, LF, no
  timestamps: the package's reproducible form.
- **the digest chain** — SHA256SUMS (the digests) + the attestations
  (the Sigstore keyless provenance) + BUILD-INFO (the toolchain
  record): what makes a release checkable.
- **the bit-for-bit scope** — the registry package path + the release
  digest chain (the toolchain lane waits for the trigger).
- **the roster** — `gate_043_goals.txt`: the explicit carrier list
  with the quoted wiring literals.

## The external correspondence table

| This spec's term | External reference | The correspondence |
|---|---|---|
| the canonical document (no timestamps, sorted keys) | reproducible-builds.org (the SOURCE_DATE_EPOCH dictionary) | the engineering vocabulary of the canonical form; this spec claims no r-b.org badge |
| the attestations | SLSA provenance | the level named as the TARGET (the Sigstore keyless provenance of the release contour); NO SLSA conformance claims are made |
| the external re-verification (kamerton №618) | the transparency-log practice (Rekor) | the anchoring DICTIONARY — the public attestation log behind the keyless signing; the spec claims no Rekor conformance |

## Honest limits

- **The bit-for-bit toolchain lane (Nix) is behind the trigger** —
  the R38(8) owner gate (the first gov/bank pilot); nothing in this
  spec opens it.
- **«Verified by a third party» is the N4 metric**, not this spec's —
  the instruction above is machine-checkable; the executed external
  pass (the kamerton №618 form) is the audit contour's artifact.
- **The runners and the signing infrastructure are outside** — the
  spec records what the contour does (the toolchain into
  BUILD-INFO), not where it runs.
- **PKI / Web-of-Trust is out of phase** (the ADR §5 boundary): the
  explicit key pin in `mlog.toml [registry]` is the phase's honest
  trust anchor.
- **No conformance claims** to any external standard (SLSA, r-b.org,
  Rekor) — the correspondences above are dictionaries.
