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

# The namespace assertion: loopback ONLY. /sys/class/net lists the
# interfaces the namespace carries — anything but `lo` is a proof bug.
ifaces="$(ls /sys/class/net 2>/dev/null | grep -v '^lo$' || true)"
if [ -n "$ifaces" ]; then
    echo "::error::OFFLINE_SUITE: the namespace carries non-loopback interfaces: ${ifaces}"
    echo "::error::the behavioral proof must run in unshare -n (no network interface at all)"
    exit 1
fi
echo "OFFLINE_SUITE: interfaces: $(ls /sys/class/net | tr '\n' ' ')— loopback only"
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
