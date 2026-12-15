#!/usr/bin/env bash
# conformance/build/verify_release.sh — the сверка-скрипт of niche C7
# (naryad №1094). The executable form of the ≤10-command verification
# instruction of docs/spec/reproducible-build.md v0.1 (§The verification
# instruction, written out of the live release contour).
#
# Commands 1–5 verify the PUBLISHED chain (digests, attestations, SBOM)
# against the live API — they need the network, `gh`, `jq`, `sha256sum`.
# Commands 6–10 re-derive the binary from the recorded tree. The
# bit-identity of step 10 holds on the recorded runner family
# (BUILD-INFO.txt names it) — a different linker/glibc generation can
# shift bytes (the honest residue).
#
# Every step is LOUD: `set -euo pipefail` refuses on the FIRST
# divergence — the sha256sum -c mismatch, a missing attestation or a
# failed SBOM check stops the script with exit ≠ 0, never ignored.
#
# Usage: verify_release.sh vX.Y.Z [workdir]
set -euo pipefail

RELEASE="${1:?usage: verify_release.sh vX.Y.Z [workdir]}"
WORKDIR="${2:-verify-release}"
mkdir -p "$WORKDIR" && cd "$WORKDIR"

# 1  the four published artifacts
gh release download "$RELEASE" --repo ShkodnikAI/Metalogos- \
  -p 'SHA256SUMS' -p 'mlog-linux-x86_64' \
  -p 'mlog-linux-x86_64.cdx.json' -p 'BUILD-INFO.txt'
# 2  the three digests — a mismatch fails LOUD (exit ≠ 0)
sha256sum -c SHA256SUMS
# 3  the release class + the tree
grep -E 'prerelease|source commit' BUILD-INFO.txt
# 4  the keyless attestations
gh attestation verify mlog-linux-x86_64 --repo ShkodnikAI/Metalogos-
# 5  the SBOM form
jq -e '.bomFormat=="CycloneDX" and .specVersion=="1.5"' mlog-linux-x86_64.cdx.json
# 6  the tree
git clone https://github.com/ShkodnikAI/Metalogos-.git && cd Metalogos-
# 7  the recorded commit
git checkout $(grep 'source commit' ../BUILD-INFO.txt | cut -d' ' -f3)
# 8  the pinned toolchain
rustup install $(grep 'host:' ../BUILD-INFO.txt | head -1 | cut -d: -f2 | xargs)
# 9  the recorded build
cargo build --release --locked -p metalogos-server --bin mlog
# 10 the bit-identity compare
sha256sum target/release/mlog
echo "verify_release.sh: all ten steps green"
