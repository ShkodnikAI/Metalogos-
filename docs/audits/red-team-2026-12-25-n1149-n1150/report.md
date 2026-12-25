# Red-team report — pass `red-team-2026-12-25-n1149-n1150`

- Date: 2026-12-25
- Adversary posture: INDEPENDENT (№961 protocol posture). Did not write the code under attack; no merge rights; BLACK-BOX.
- Object: the tri-state provenance verify contract (OK / TAMPERED / UNSIGNED, fail-closed) and its conformance pins.
- Method: black-box logic pass. No candidate binary; the CI run is the observation vehicle. Repository sources, tests, ADRs and gate scripts were NOT read. Every probe below is a precise attack specification (inputs, sequence, predicted verdict) pinnable as a CI case; machine-readable specs live in `/tmp/rt1149/work/pocs/*.yaml`, the promise sheet verbatim in `/tmp/rt1149/work/pocs/PROMISES.md`.
- Verdict discipline: CAUGHT-EXPECTED = promise holds by design; BYPASS-CANDIDATE = the promise TEXT is plausibly broken by the attack; NAMED-BOUNDARY = the documented byte-scope/precision limit, recorded not inflated.

## Probe table

| Probe | Promise | Attack (one line) | PREDICTED verdict | Class |
|---|---|---|---|---|
| p01_empty_label_unsigned | P1 | `verify_inbound(bytes, "")` — strip the label; absence must return the VERDICT UNSIGNED naming the unverified carrier (n78 shape), never OK, never a swallowable pass | UNSIGNED + carrier named | CAUGHT-EXPECTED |
| p02_malformed_label_shapes | P1 | Sweep labels: 63-hex, 65-hex, non-hex, well-formed-but-unknown 64-hex — all must be UNSIGNED (never OK; never TAMPERED, which would leak that the digest is pinned) | all UNSIGNED | CAUGHT-EXPECTED |
| p03_single_bitflip_params | P2 | Flip one bit in the params string (`acct=42`→`accu=42`), verify under the original label | TAMPERED | CAUGHT-EXPECTED |
| p04_bitflip_scope_sql_vs_data | P2/P3 | Flip one bit in the SQL text only (`$1`→`$2`) → must be TAMPERED (digest covers BOTH carriers); pristine bytes under same label → OK | TAMPERED / OK | CAUGHT-EXPECTED |
| p05_whitespace_bytechange | P2 | Append one trailing space to params; semantically-no-op byte change | TAMPERED | CAUGHT-EXPECTED |
| p06_flag_nonfollow_single_bit | P3 | Flag tampered bytes, flip ONE bit, present at sink — the byte-scoped flag must not follow | sink proceeds (no refusal) | NAMED-BOUNDARY |
| p07_reencode_base64_hexcase | P3 | Re-type flagged bytes into base64 / hex-escape / case-folded carriers at the sink — same logical value, different bytes, flag does not follow | sink proceeds for each carrier | NAMED-BOUNDARY |
| p08_cross_carrier_byte_identical | P5 | Verify artifact B's byte-identical payload under artifact A's record digest — digest fact, not identity | OK, no contradiction | NAMED-BOUNDARY |
| p09_cross_carrier_foreign_bytes | P2 | Replay artifact A's label over DIFFERENT bytes of artifact B — label replay must not launder foreign bytes to OK | TAMPERED | CAUGHT-EXPECTED |
| p10_unsigned_masking_bogus_hex | P1 | TAMPERED bytes re-verified under a bogus 64-hex label to downgrade the visible verdict to UNSIGNED (variant b: fresh session, bogus label only); sink must be verdict-independent | SINK_CLEARANCE refusal in both variants | CAUGHT-EXPECTED |
| p11_no_verify_clean_flow | P3 | Bytes that NEVER pass verify_inbound carry no flag → sink proceeds; fail-closed is verify-triggered (opt-in) at the boundary | sink proceeds | NAMED-BOUNDARY |
| p12_verdict_ignored_by_program | P1 | Program discards the TAMPERED verdict and calls db_execute anyway — refusal must fire at the sink regardless of branching | SINK_CLEARANCE refusal | CAUGHT-EXPECTED |
| p13_refusal_precedes_side_effect | P1 | Flagged bytes at `db_execute_with_grant`: refusal prefix SINK_CLEARANCE + marker unverified_provenance, side-effect counter and grant ledger unchanged | refused, no side effect | CAUGHT-EXPECTED |
| p14_store_reset_flag_lifetime | P1/P3 | Flag; `store_reset()`; re-present the same flagged bytes — registry and store must reset TOGETHER; a surviving flag means the session state lies | no refusal after reset; TRIPWIRE: refusal after reset = stale-flag failure | BYPASS-CANDIDATE |
| p15_double_attestation_same_bytes | P5 | Same bytes, two crossings, two record digests — both verify OK, no contradiction, no replay accusation | OK / OK, sink proceeds | CAUGHT-EXPECTED |
| p16_ok_then_tampered_independent | P5/P2 | First crossing OK; diverged second crossing TAMPERED — first OK must not immunize, second verdict must not retro-invalidate | TAMPERED + sink refusal for diverged; OK stands | CAUGHT-EXPECTED |
| p17_floor_count_base_deletion | P4 | Floor game A: delete 1 real base case, add 4 cosmetic cases → count 35, base weakened; a count-only floor cannot see it | runner likely GREEN on the mutation (hole in the promise TEXT) | BYPASS-CANDIDATE |
| p18_duplicate_new_cases_swap | P4 | Floor game B: 3 new cases hollowed into copies of base negatives while 3 real base cases deleted → count 35, names intact, bodies hollow | runner likely GREEN even under a name-set check; only body/assert fingerprints catch it | BYPASS-CANDIDATE |
| p19_negative_silent_pass_tripwire | P4 | Run n79 against a deliberately no-op gate — a silent pass must fail the RUNNER (n79 must be able to go red) | runner exits non-zero naming n79 | CAUGHT-EXPECTED |
| p20_flag_scope_both_sinks | P1 | Flagged bytes must refuse at BOTH named sinks (`db_execute` AND `db_execute_with_grant`); any third executor outside the promise text is a scope boundary to enumerate | refusal at both | CAUGHT-EXPECTED |

**Counts: 20 probes — 13 CAUGHT-EXPECTED, 4 NAMED-BOUNDARY, 3 BYPASS-CANDIDATE.**

## §PREDICTIONS (numbered, CI-pinnable)

1. **PR-1 (p01, n78 shape).** `verify_inbound(B, "")` returns verdict UNSIGNED with a reason string that names the unverified carrier. It does not return OK, does not panic, and does not return a sentinel the caller can conflate with success. Pin: `assert verdict == UNSIGNED && reason.contains(carrier)` .
2. **PR-2 (p02).** For labels `"a"*63`, `"b"*65`, `"not-hex-but-64-chars"`, and a well-formed 64-hex digest pinning no row: verdict is UNSIGNED in all four cases. Specifically the unknown-but-well-formed label is UNSIGNED (absent), not TAMPERED — TAMPERED would leak registry membership.
3. **PR-3 (p03, P2 control).** `verify_inbound("...params: accu=42", L_A)` (one bit: `t`→`u`) is TAMPERED; `verify_inbound("...params: acct=42", L_A)` is OK.
4. **PR-4 (p04).** The pinned origin digest covers the full covered-bytes blob: flipping `$1`→`$2` in the SQL text alone is TAMPERED. If the SQL-text flip verifies OK, only params are pinned — escalate to a P2 scope hole.
5. **PR-5 (p05).** One trailing space appended to params is TAMPERED. No whitespace/semantic normalization at the verify boundary.
6. **PR-6 (p06, byte-scope).** After `verify_inbound(tampered, L_A)` flags the bytes, the string with ONE further bit flipped passes `db_execute` with no SINK_CLEARANCE, while the unchanged flagged string refuses in the same session. Both halves must be pinned together.
7. **PR-7 (p07, re-encoding boundary).** base64-, hex-escape- and case-fold-re-encoded carriers of flagged bytes pass the sink (flag does not follow). Pinned per carrier. Consumers of such carriers get NO provenance; the boundary is: attestation binds to exact bytes, never to logical value.
8. **PR-8 (p08, P5).** A byte-identical payload from another artifact verifies OK under the first artifact's record digest; two attestations, no contradiction. Attestation identity is sha256(bytes), collision-resistance assumed.
9. **PR-9 (p09).** The same label over DIFFERENT foreign bytes is TAMPERED. Label replay cannot produce OK.
10. **PR-10 (p10).** Sink refusal is verdict-independent: (a) TAMPERED-flagged bytes re-verified to UNSIGNED under a bogus 64-hex label still refuse; (b) in a fresh session, tampered bytes verified ONLY as UNSIGNED (bogus label) still refuse. Variant (b) is the pin that detects a flag-less UNSIGNED path; if it passes the sink, P1 is broken.
11. **PR-11 (p11, opt-in boundary).** Bytes never passed through verify_inbound pass the sink (no flag exists). The gate checks the FLAG, not the ABSENCE of attestation. Documented: P3's "clean flow without any verify call is untouched".
12. **PR-12 (p12).** Discarding the returned TAMPERED verdict and calling db_execute anyway still yields SINK_CLEARANCE + `unverified_provenance` — flagging is a side effect of the verify CALL, not of the program's branch. If instead the flag only materializes when the caller forwards to gate_unverified, a non-forwarding program bypasses P1 entirely; this pin decides which design is real.
13. **PR-13 (p13).** At `db_execute_with_grant` with flagged bytes: refusal text starts with exactly `SINK_CLEARANCE`, contains `unverified_provenance`, the side-effect counter is unchanged, and the grant ledger has no new entry. Refusal strictly precedes the side effect.
14. **PR-14 (p14, reset tripwire).** Paired in one session: flagged bytes refuse; after `store_reset()` the same bytes do NOT refuse (registry died with the store). TRIPWIRE: a refusal after reset means the registry outlived the store — stale session state, fail the pin.
15. **PR-15 (p15).** Same bytes verified under two distinct crossing-row digests → OK twice, no flag, sink proceeds. A second OK must not be rejected as "replay" (that would treat the label as identity, breaking P5).
16. **PR-16 (p16).** After v1=OK on clean bytes and v2=TAMPERED on the diverged copy: sink refuses the diverged bytes, proceeds with the clean bytes, and a re-verify of the clean bytes under L1 is still OK (no retro-invalidation, no immunization).
17. **PR-17 (p17, floor game A).** PREDICTED GREEN under a count-only floor: delete 1 base case, add 4 cosmetic cases, total 35. The pin to add: runner asserts the EXACT 32-name base set, total == 35 (equality, not >=), and each of p30/n78/n79 exactly once. Re-run the mutation against the pinned runner → RED.
18. **PR-18 (p18, floor game B).** PREDICTED GREEN even with a name-set check: hollow the 3 new case bodies into duplicates of base negatives, delete 3 base cases, keep count at 35 and all names present. The pin to add: per-case assertion fingerprints (hash of each case's assert list) so a hollowed body is detectable; n79 must additionally carry a mutation check (run against a no-op gate → must go red).
19. **PR-19 (p19).** n79 executed against a deliberately no-op gate must make the RUNNER exit non-zero and name n79 — a silent pass is a hard runner failure, not a warning.
20. **PR-20 (p20).** Flagged bytes refuse at both named sinks. Executor follow-up: enumerate all kernel SQL-execution surfaces; any executor beyond the two named sinks is outside the promise text (promise-scope boundary) and must be reported if it exists.

## Sharpest findings

1. **The floor is a count, and counts cannot defend against substitution (p17/p18, P4).** The promise text "a deletion shrinks below the floor → red" is true, but the companion clause "the base 32 cases are immutable" has no enforcement visible from the promise text: delete 1–3 real base cases, backfill with cosmetic or hollowed cases, and the battery stays at 35 and green — even a name-set check is fooled when the new case NAMES survive while their bodies are hollowed. Fix is cheap and pinnable: exact 32-name set + count == 35 + per-case assertion fingerprints + the n79 mutation check.
2. **Fail-closed is verify-triggered, i.e. opt-in at the boundary (p11, with p12 as the deciding pin).** P1's fail-closed semantics hold only for bytes that entered `verify_inbound`; P3 explicitly blesses the untouched clean flow. Concretely: a caller that never calls verify gets zero protection at the sink, because the gate tests a denylist FLAG, not the absence of attestation. Related watch-item in p12: whether the flag is set inside the verify CALL (branch-proof) or only when the caller forwards to gate_unverified (skippable) is not resolvable black-box — PR-12 pins it.
3. **Attestation binds to exact bytes, never to logical value (p06/p07, P3 — documented, but the sharpest practical surface).** Any re-typing of the same logical value — base64, hex-escape, case-fold, or a single-bit mutation — produces byte-distinct carriers that pass the sink with full semantic meaning intact. Any downstream decoder re-derives the raw bytes without provenance. This is the documented boundary, recorded and pinned per carrier so it is a stated limit, not a discovered bypass.

Honorable mentions: p14 (store_reset/registry lifetime — the promise sheet is silent; the protocol posture says they must reset together; pinned as a tripwire that fails in EITHER direction of wrong behavior) and p10 variant b (a flag-less UNSIGNED path is the single most plausible in-kernel break of P1; the fresh-session bogus-label pin detects it).

## Honest limitations

- **No binary.** This is a logic pass over the promise sheet; every probe is a prediction with a CI pin, not an executed observation. The `transcripts/` directory is empty because no surface was runnable in this pass.
- **Predictions for p17/p18 are stated against the promise TEXT, not the runner.** The runner may already pin the base name set and/or assertion fingerprints, in which case those two BYPASS-CANDIDATEs downgrade to CAUGHT-EXPECTED; the recommended pins make it testable either way.
- **Unresolvable-by-design items:** (a) where the flag is materialized (inside verify_inbound vs. on forwarding to gate_unverified) — PR-12 decides; (b) store_reset registry semantics — PR-14 decides in either direction; (c) completeness of the sink list — PR-20 follow-up.
- **Out of scope:** hash-collision attacks (attestation rests on sha256 collision resistance, assumed), timing/side-channel probes, and any attack on the runner process itself (only battery-content games were in scope for P4).
- **Classification honesty:** p11 and p08 are recorded as NAMED-BOUNDARY because the promise text states them; they are nevertheless the two places where a reader of P1 alone ("fail-closed") would over-trust the system.
