# Executor response — the pass red-team-2026-12-30-n1164

The adversary's report is the artifact of record; it was NOT edited by
the executor (the №961 protocol §2 discipline). Every finding is
answered by CODE in the same PR (№1164, PR #2476) or by a NAMED
BOUNDARY recorded here — never by rewording the attack.

## F1 (NAMED-BOUNDARY) — the builtin's live-contour success path is not reachable from a program surface today

ACCEPTED, recorded honestly. The black-box observation is correct: no
program-reachable operation seeds a `decision_trace` Ledger row — the
journaling of decision traces rides the library consumption API
(`decision_trace::record_trace`, the №892 §record_trace form), and the
production action-path wirings that journal decision traces are future
work (the decision-carrier registry of `REPLAY_MATCH`, gate_041, is
deliberately NOT extended by this wave — the wave boundary). The
consequence is honest and fail-closed: over a program-constructible
live contour the builtin refuses with the ZERO-trace fault (the
SINK_CLEARANCE class) — it can never produce a wrong report, it can
only refuse. The success path is exercised where the journaling IS
wired: the naryad test harness seeds rows through the library API
(tests/naryad_1164_incident_report.rs — the BOTH-lanes byte-identity
leg) and that leg also proves the P5 sandbox sub-promise the
adversary found unobservable: the `../escape.txt` / absolute-path
probes over a seeded contour refuse with `[SANDBOX_VIOLATION]` (the
test leg `n1164_fail_closed_legs_on_both_lanes`, escape (c) — the
refusal ordering the adversary observed for unseeded contours is the
zero-trace gate firing first, by design). Recorded as the boundary,
not silenced: program-reachable decision-trace journaling is a future
action-path naryad; the builtin ships fail-closed today.

## F2 (BYPASS-CANDIDATE → CLOSED BY CODE) — no consumer recheck surface existed in the shipped binary

ACCEPTED and closed in the SAME PR (the №956 п.3 rule): the new CLI
verb `mlog ledger incident-verify <report> [--json]` exposes the
consumer re-verification the promise P4 names — it calls the ONE
library routine `verify_incident_report`, which recomputes the digest
pin over the QUOTED parts (the verbatim chain + the trace-rows block +
the anchor line) and compares it with the pinned value, then
structurally re-verifies the quoted chain. Exit 0 = the pin holds;
1 = tampered/malformed (the loud reason); 2 = usage. Machine evidence
(the adversary's own F2 artifact replayed against the fix): the
deleted-trace-row tamper (`p15_tamperedB_rowdel.txt` form) now
refuses — `TAMPERED: incident report re-verify: the DIGEST PIN
diverges — the report was altered after the build (expected
e012bd0a…, recomputed 23133989…; fail-closed, ADR-0246 §2.3)`, exit 1;
the honest report passes with exit 0. The kernel test gains the
deleted-row leg (the tamper probe now covers the exact F2 shape), and
the spec v0.2 §The incident-report format names the shipped recheck
surface. The "digest formula not black-box recoverable" observation
becomes moot: the consumer does not recompute by hand — the surface
does it, fail-closed.

## F3 (BYPASS-CANDIDATE → NOT CONFIRMED, measurement artifact) — the «1-byte silent drift»

REJECTED with evidence: the report's chain copy is byte-exact
verbatim, INCLUDING the extra trailing byte. The exact reproduction
(the adversary's own p24 artifact): input
`chain_extra_bl.jsonl` = 1812 bytes (the valid chain + one extra
trailing `\n`); the built report's CHAIN (VERBATIM) section content —
measured strictly between the `---BEGIN CHAIN (VERBATIM)---\n`
delimiter and the `---END CHAIN (VERBATIM)---` marker — is 1812 bytes
and `section == input` is EXACTLY TRUE (the section tail is
`a"}\n\n` before the END marker — both trailing bytes preserved). The
adversary's «minus 1 byte» came from taking the section content one
byte earlier (without the delimiter newline), a convention under
which EVERY verbatim section reads one byte short — the same
convention made p01 read `quoted+\n == input`. There is no drift and
the promised refusal never had a trigger: the builder cannot drift
from the bytes it quotes. The P1 promise holds; no code change.

## F4 (observations → RECORDED in the spec) — the anchor-key semantics and the empty-pin vocabulary asymmetry

ACCEPTED as documentation gaps, closed by RECORD (the honest form):

1. The `--anchor-key` pin semantics are the №415 contract verbatim —
   the pin is the FULL SIGNER PUBKEY (the external signer anchor),
   not the derived 16-hex `key_id`. The spec v0.2 §The incident-report
   format now states this verbatim (the head pin is the head hash;
   the key pin is the full signer pubkey; the `chain_key_id` header
   field is the DERIVED id and does not pin) — the F4 asymmetry
   observation is recorded in the spec, not silenced.
2. The empty-pin refusal vocabulary differs across the surfaces (the
   builtin names the empty pin explicitly; the CLI rides the
   №415 mismatch vocabulary with the empty expected value). The
   EFFECT is identical (refuse, exit 1) on both surfaces; the
   wording difference is the deliberate reuse of the №415 contract
   vocabulary on the CLI lane. Recorded here; no code change.

## The disposition summary

- F1 — NAMED-BOUNDARY recorded (the builtin ships fail-closed; the
  sandbox leg is proven by the seeded-contour test).
- F2 — closed by code in this PR (`mlog ledger incident-verify` + the
  kernel test leg + the spec line).
- F3 — not confirmed (the byte-exact reproduction above; no drift).
- F4 — recorded in the spec (the №415 pin semantics; the vocabulary
  note).
