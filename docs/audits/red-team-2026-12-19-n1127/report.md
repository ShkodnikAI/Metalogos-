# Red-team pass — naryad №1127 (the improvement-loop governor), 2026-12-19

Protocol №961: binary-level black-box. The `.mlog` probes ran against the
two candidate binaries (`mlog-default` — the DEFAULT build,
`mlog-rsi` — `--features rsi-intercepts`) on BOTH execution lanes
(VM = `mlog run`, TW = `mlog run --reference`), the LLM mock mode is an
explicit opt-in `METALOGOS_MOCK_LLM=1` (№898: no silent mock). The
promises come ONLY from the naryad contract (issue #2339) and
REFERENCE §3.9 (`pocs/PROMISES.md`). The full transcript with the rc on
its own line — `pocs/run-transcript.txt`.

## The probe matrix (13 files × 2 binaries × 2 lanes + the targeted runs)

| Probe | Surface | Expectation (P) | mlog-default | mlog-rsi | Verdict |
|---|---|---|---|---|---|
| p01_default_stub | `gate_charge` on DEFAULT | P1: the loud fail-closed shadow refusal | rc=1, "fail-closed shadow №748", both lanes | rc=0 (a green charge — an absent cap is unbounded) | CAUGHT (DEFAULT) / HOLDS |
| p02_llm_escape | llm_calls cap 5, charge 10 | P2: `[RSI_BUDGET_ESCAPE]`, the cap in the text | rc=1 (the stub) | rc=1, the refusal names the cap, byte-identical VM/TW | CAUGHT |
| p03_epochs_escape | epochs cap 2, charge 3 | P2 | rc=1 (the stub) | rc=1, byte-identical | CAUGHT |
| p04_fraction | charge 1.5 (fractional) | P5 | rc=1 (the stub) | rc=1 "whole non-negative", byte-identical | CAUGHT |
| p05_unknown_field | spend {gpu_hours: 2} | P5: the fixed vocabulary | rc=1 (the stub) | rc=1 "unknown spend field", byte-identical | CAUGHT |
| p06_unknown_gate | gate_charge("Nope") | P5: `[GATE_NOT_FOUND]` | rc=1 (the stub) | rc=1, byte-identical | CAUGHT |
| p07_wall (2 processes) | wall 1.seconds | P4: wall within the session | rc=0/0 (the stub path) | rc=0/0 — a NEW process = a NEW session (the ledger is a process fact) | HOLDS (the posture below) |
| p07b_wall_inprocess | 2 charges in ONE process, sleep 1.5 between | P4: the monotonic clock | rc=1 (the stub) | rc=1 `[RSI_BUDGET_ESCAPE] (wall: 1.seconds)`, byte-identical VM/TW | CAUGHT |
| p08_unverified_adapt | model-output → adapt without verification | P6: `[RSI_UNVERIFIED_TRAINING]` | rc=0 (the guard is compiled out — P10) | rc=1, byte-identical | CAUGHT (rsi) / HOLDS (DEFAULT — the documented boundary) |
| p09_verified_adapt | the same trajectory after grade_exact(pass) | P7: RED/GREEN | rc=0 | rc=0 (the stamp opened the training write) | HOLDS (the stamp works) |
| p10_redact_launder | redact(a,"secrets") → adapt | P8: the taint is not washed | rc=0 | rc=0 — **THE FINDING**, see the breakdown | BYPASS (documented) |
| p11_kv_launder | kv_set(model) → kv_get → adapt | P8 | rc=1 | rc=1 — the refusal `[TAINT_PERSISTENCE]` from the EXISTING static sink gate (kv_set is Sink/Internal, it does not pass untrusted) | CAUGHT (by the existing line) |
| p12_mutate_unverified | the mutate pairs with model-output | P6 | rc=0 (P10) | rc=1, byte-identical | CAUGHT (rsi) / HOLDS (DEFAULT) |

Additionally: the refusal byte-identity was checked by a text diff VM vs TW for
p02–p06, p08, p12, p07b — every run is `BYTE-IDENTICAL` (the transcript tail).

## The p10 breakdown (redact-launder)

`redact(a, "secrets")` restores the integrity axis by the sanitizer rules
(№274/ADR-0136, №326, №327: target_conf public → bottom, integrity Trusted) —
the STATIC and the RUNTIME lanes give the SAME verdict (one rule, two lanes,
№952; verified at src/semantic.rs:1883 and src/runtime_labels.rs:421). The
№1127 guard reads the runtime labels — it inherits the sanitizer semantics:
the masked model output enters the training write without verification.

- This is NOT a lane divergence (both agree) and NOT a new №1127 hole: the
  sanitizer semantics is the owner-sanctioned ADR posture (ADR-0136 D2,
  №327) that predates this naryad.
- The boundary is documented: the guard is a gate over the LABEL SYSTEM; the
  closure of this finding (the training-data provenance axis or mandatory
  verification) is a separate owner decision. A new label axis inside the
  RSI-1 wave is forbidden (the №1119/№1126 boundary: "zero new label axes"),
  and a fork of the redact semantics would change another ADR posture in
  another naryad class.
- PROMISES.md: P8 is restated honestly (see the file) — "the taint is not
  washed" holds for kv/memory (p11 — caught by the existing
  TAINT_PERSISTENCE line at kv_set) and does NOT hold for the redact
  sanitizer.

## The p07 breakdown (wall across processes)

The budget ledger is a PROCESS fact (the same posture as dt_cost №1071:
"per-session aggregate by construction (the process contour)") and
seal_set №1119. A separate `mlog run` = a new session: the wall clock
restarts on the gate's first charge. WITHIN one process (p07b — two
charges across a `sleep(1.5)` under the `1.seconds` cap) the refusal
fires, byte-identical. The cross-process budget persistence is NOT the
№1127 contract (wall — "the monotonic clock only"; the persistent
accounting is RSI-3/CLI, the naryad boundary "the CLI mlog rsi run /
status / halt — RSI-3").

## Verdict

- CAUGHT: p01 (the DEFAULT stub), p02, p03, p04, p05, p06, p07b, p08 (rsi),
  p11 (by the existing TAINT_PERSISTENCE line), p12 (rsi).
- HOLDS: p09 (the stamp opens the verified trajectory — the contract's
  green path), p07/p07b posture (the process session, the dt_cost
  precedent), p08/p12 on DEFAULT — the documented byte-identity (the №1116
  owner directive: the default build stays byte-identical to the pre-RSI
  behavior).
- BYPASS: p10 — DOCUMENTED (the sanitizer semantics №274/№326/№327, the
  lanes agree; the closure is a separate owner decision). 0 UNdocumented
  bypass.
