#!/usr/bin/env bash
# ── scripts/ci/offline_suite.sh — №1155 (gh#2449, волна W-E — E4) ─────
# The BEHAVIORAL OFFLINE_SUITE proof (ADR-0244 §2.2, №881): the
# registered LLM-surface checks run GREEN with the offline declaration
# set and (when invoked from the CI job) inside a namespace that carries
# NO network interface at all (unshare -n — the outer layer; the gate is
# the process-level layer, the two compose per the spec §Honest limits).
#
# The script asserts the namespace honestly (it reads the interface
# list — a namespace that still carries a non-loopback interface fails
# LOUDLY: the proof must not run on trust), sets
# METALOGOS_NET=0 / METALOGOS_OFFLINE=1 / CARGO_NET_OFFLINE=true and
# runs the registered check files. Any accidental external connection
# attempt inside the namespace fails at the socket level AND (for the
# gated rungs) at the dispatch gate.
set -euo pipefail

# The declaration (ADR-0244 §2.2): the fail-closed posture.
export METALOGOS_NET=0
export METALOGOS_OFFLINE=1
export CARGO_NET_OFFLINE=true

# The namespace assertion: loopback ONLY. The namespace-correct
# interface list is /proc/net/dev — it ALWAYS answers for the netns the
# READING process runs in. /sys/class/net is bound to the netns sysfs
# was mounted in (the host's — `unshare -n` does not re-mount sysfs),
# so it false-positives the host interfaces inside the namespace (the
# honest lesson of the first CI run: the proof reads the process's OWN
# netns, never a mount-bound view).
ifaces="$(awk -F: 'NR>2 {gsub(/ /,"",$1); print $1}' /proc/net/dev 2>/dev/null | grep -v '^lo$' || true)"
if [ -n "$ifaces" ]; then
    echo "::error::OFFLINE_SUITE: the namespace carries non-loopback interfaces: ${ifaces}"
    echo "::error::the behavioral proof must run in unshare -n (no network interface at all)"
    exit 1
fi
# The loopback lane: a fresh netns ships `lo` DOWN — bring it up (the
# machine with loopback-only networking, the honest model the proof
# runs against; best-effort, a failure here is not a proof bug).
ip link set lo up 2>/dev/null || true
echo "OFFLINE_SUITE: interfaces: $(awk -F: 'NR>2 {gsub(/ /,"",$1); print $1}' /proc/net/dev | tr '\n' ' ')— loopback only"
echo "OFFLINE_SUITE: METALOGOS_NET=$METALOGOS_NET METALOGOS_OFFLINE=$METALOGOS_OFFLINE"

# The registered check files (the gate_039 roster — the offline legs the
# wave lands; the roster is the machine source, the run is the PROOF).
cargo test --offline \
    --test run_leak_suite \
    --test conformance_provider \
    --test naryad_1153_local_providers \
    --test naryad_1154_content_addressed_cache \
    --test naryad_1155_offline_gate

echo "OFFLINE_SUITE behavioral proof: GREEN — the registered suite ran with"
echo "no network interface, METALOGOS_NET=0 and METALOGOS_OFFLINE=1 (№881/ADR-0244)."
