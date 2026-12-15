#!/usr/bin/env python3
"""Naryad №1095 (issue #2284, волна N-1): the N2 conformance set C8 generator.

Generates conformance/replay/{cases,negative}/*.yaml — machine-readable
cases on the FORMAT of docs/spec/forensic-ledger.md v0.1 (the decision
trace + the hash chain + the replay contract; ADR-0210). The
expectations live ONLY in the cases; the runner
tests/conformance_replay.rs knows nothing outside them.

v1 — 32 cases (18 positive/boundary + 14 negative). The counter is
only-up: a case is added, never removed or merged away.

Run from the repo root:  python3 scripts/gen_n1095_cases.py
"""

import json
import os

OUT = "conformance/replay"

SP = "docs/spec/forensic-ledger.md v0.1"
SPEC = "docs/spec/forensic-ledger.md"
RUNBOOK = "docs/ledger-runbook.md"

# the 64-hex fixture digests (the ONLY payload shape a trace accepts)
D = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
E = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb"
F = "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc"

positives = []
negatives = []


def case(cases, cid, spec_norm, op, probes, verdict="ok"):
    body = {"id": cid, "spec_norm": spec_norm, "op": op, "probes": probes,
            "expect": {"verdict": verdict}}
    cases.append(body)


def yscalar(v):
    if isinstance(v, bool):
        return "true" if v else "false"
    if isinstance(v, (int, float)):
        return str(v)
    if isinstance(v, list):
        return "[" + ", ".join(yscalar(x) for x in v) + "]"
    return json.dumps(v, ensure_ascii=False)


def dump(path, body):
    lines = [f"id: {body['id']}"]
    lines.append(f"spec_norm: {yscalar(body['spec_norm'])}")
    lines.append(f"op: {body['op']}")
    if body["probes"]:
        lines.append("probes:")
        for p in body["probes"]:
            first = True
            for k, v in p.items():
                prefix = "  - " if first else "    "
                first = False
                lines.append(f"{prefix}{k}: {yscalar(v)}")
    lines.append("expect:")
    lines.append(f"  verdict: {body['expect']['verdict']}")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w", encoding="utf-8") as f:
        f.write("\n".join(lines) + "\n")


def trace_probe(decision="invoke_db_execute_with_grant", carrier="language",
                inputs=None, contract="local-roster", model="mock-1",
                provider="provider-1", grants=None, refusals=None,
                degradations=None, outputs=None, ts=1700000000):
    p = {"decision": decision, "carrier": carrier,
         "inputs": inputs if inputs is not None else [D],
         "contract_name": contract, "model_version": model,
         "provider_version": provider,
         "grants": grants if grants is not None else ["grant-1"],
         "refusals": refusals or [],
         "degradations": degradations or [],
         "outputs": outputs if outputs is not None else [E],
         "ts": ts}
    return p


# ── positives: the typed decision trace (ADR-0210 §2.1) ─────────────
TRACE_SPEC = f"{SP} §The record — the typed decision trace (ADR-0210 §2.1; digest-pinned by the canonical row)"
case(
    positives, "replay-001-trace-constructor-language",
    TRACE_SPEC + " (the №879 version line is mandatory on the language carrier)",
    "construct_trace",
    [trace_probe(),
     {"expect_digest_rederives": True}],
)
case(
    positives, "replay-002-trace-constructor-local",
    TRACE_SPEC + " (the local carrier carries no model versions by construction)",
    "construct_trace",
    [trace_probe(carrier="local", contract="", model="", provider=""),
     {"expect_digest_rederives": True}],
)
case(
    positives, "replay-003-trace-digest-determinism",
    f"{SP} §Vocabulary (the canonical row — the \\x1f-joined fields; the SHA-256 over them is the record's identity)",
    "trace_digest_determinism",
    [trace_probe(), trace_probe()],
)
case(
    positives, "replay-004-canonical-row-form",
    f"{SP} §Vocabulary (the canonical row — the fixed field order, the \\x1f separator, pure and deterministic)",
    "canonical_row_form",
    [trace_probe()],
)
case(
    positives, "replay-005-refusal-class-recorded",
    f"{SP} §The record (the refusal classes — the frozen №385 fourteen words: CLASSES recorded, never minted)",
    "construct_trace",
    [trace_probe(refusals=["SECRET_EGRESS_NETWORK", "SINK_CLEARANCE", "SINK_CLEARANCE"]),
     {"expect_refusals_sorted_deduped": ["SINK_CLEARANCE", "SECRET_EGRESS_NETWORK"]}],
)
case(
    positives, "replay-006-degradation-markers-recorded",
    f"{SP} §The record (the degradations — the Degraded(t) markers of the ladder rungs, typed, loud, inspectable)",
    "construct_trace",
    [trace_probe(degradations=["Degraded(llm-cold)"]),
     {"expect_degradations": ["Degraded(llm-cold)"]}],
)
case(
    positives, "replay-007-log-append-and-rows",
    f"{SP} §The record (the log is APPEND-ONLY — DecisionTraceLog: issuing adds, nothing deletes, a supersede is a NEW row)",
    "log_append",
    [trace_probe(decision="dec-a"), trace_probe(decision="dec-b"),
     {"expect_rows": 2, "rows_for": "dec-a", "rows_for_count": 1}],
)
case(
    positives, "replay-008-log-digest-determinism",
    f"{SP} §The record (the log digest over the row digests in append order — deterministic)",
    "log_digest_determinism",
    [trace_probe(decision="dec-a"), trace_probe(decision="dec-b")],
)

# ── positives: the replay contract — a COMPARISON, not a reproduction ─
REPLAY_SPEC = f"{SP} §The replay contract (REPLAY_MATCH — ADR-0210 §1, the R38(5) revision: the bit-for-bit claim was STRUCK)"
case(
    positives, "replay-009-replay-match-happy",
    REPLAY_SPEC + " (verify(trace, log): the inputs, the versions, the grant, the class, the output digest match — it never re-runs the model)",
    "replay_match_happy",
    [trace_probe(decision="invoke_db_execute_with_grant")],
)
case(
    positives, "replay-010-replay-gate-happy",
    f"{SP} §The replay contract (the coverage is fail-closed at the consumption site; the happy path journals NOTHING — the record-on-refusal-only posture)",
    "replay_gate_ok",
    [trace_probe(decision="invoke_db_execute_with_grant")],
)

# ── positives: the hash chain — the integrity layer ─────────────────
CHAIN_SPEC = f"{SP} §The hash chain — the integrity layer (every Ledger record chained by prev-hash, signed with Ed25519 — №393, ADR-0167)"
case(
    positives, "replay-011-ledger-chain-verify",
    CHAIN_SPEC,
    "ledger_chain_verify",
    [],
)
case(
    positives, "replay-012-ledger-head-linkage",
    CHAIN_SPEC + " (the linkage re-derived: record N.prev_hash == record N-1.hash)",
    "ledger_head_linkage",
    [],
)
case(
    positives, "replay-013-ledger-snapshot-pin",
    f"{SP} §The hash chain (the snapshot — ledger_snapshot() — pins the head at a point in time; the anchor builds on it)",
    "ledger_snapshot",
    [],
)
case(
    positives, "replay-014-ledger-args-hash",
    f"{SP} §The record (the trace rows ride the EXISTING Ledger ACTION contour — the args_hash form)",
    "ledger_args_hash",
    [{"detail": "conformance probe one"}, {"detail": "conformance probe two"}],
)
case(
    positives, "replay-015-ledger-key-id-form",
    CHAIN_SPEC + " (the key_id: 16 hex chars of SHA-256 over the signer's public key)",
    "ledger_key_id_form",
    [],
)

# ── positives: the incident-report export (the runbook §2–3) ────────
EXPORT_SPEC = f"{SP} §The incident-report export (the exported chain + the trace rows + the anchor — assembled from ONE contour, digest-pinned end to end)"
case(
    positives, "replay-016-ledger-jsonl-roundtrip",
    EXPORT_SPEC + " (ledger_export writes the verifiable chain — the JSONL stream)",
    "ledger_jsonl_roundtrip",
    [],
)
case(
    positives, "replay-017-ledger-jsonl-verdict",
    f"{SP} §The hash chain (the structural verdict — ok/fail + the position of the first fault, №415)",
    "ledger_jsonl_verdict_ok",
    [],
)
case(
    positives, "replay-018-ledger-intoto-statement",
    f"{SP} §The incident-report export (the in-toto sidecar — ADR-0157)",
    "ledger_intoto_export",
    [],
)
case(
    positives, "replay-019-verify-report-shape",
    CHAIN_SPEC + " (the VerifyReport: the schema version, the record count, the verified head, the anchored-start flag)",
    "ledger_verify_report_shape",
    [],
)
case(
    positives, "replay-020-runbook-honest-posture",
    f"{SP} §The hash chain (the one-line model, verbatim: tamper-EVIDENT, not tamper-proof — the out-of-band anchor closes the wholesale-rewrite class)",
    "static_fact",
    [
        {"file": RUNBOOK, "contains": "tamper-EVIDENT"},
        {"file": SPEC, "contains": "REPLAY_MATCH"},
        {"file": SPEC, "contains": "it never re-runs the model"},
        {"file": SPEC, "contains": "Not bit-for-bit replay"},
    ],
)

# ── negatives: the constructor refusals (fail-closed at construction) ─
CONSTRUCTOR_SPEC = f"{SP} §The refusal set (a trace without inputs → the constructor REFUSES, №892; raw payloads never enter — the privacy boundary)"
case(
    negatives, "replay-neg-001-empty-decision-refused",
    CONSTRUCTOR_SPEC, "construct_refusal",
    [{"scenario": "empty_decision", "expect_err_contains": "the decision name is empty"}],
    verdict="error",
)
case(
    negatives, "replay-neg-002-no-inputs-refused",
    CONSTRUCTOR_SPEC, "construct_refusal",
    [{"scenario": "no_inputs", "expect_err_contains": "no input digests"}],
    verdict="error",
)
case(
    negatives, "replay-neg-003-raw-payload-input-refused",
    CONSTRUCTOR_SPEC, "construct_refusal",
    [{"scenario": "raw_payload_input", "expect_err_contains": "not a SHA-256 digest"}],
    verdict="error",
)
case(
    negatives, "replay-neg-004-language-no-contract-refused",
    f"{SP} §The refusal set (a trace without versions over an LLM carrier → the constructor REFUSES, №892 — the №879 line)",
    "construct_refusal",
    [{"scenario": "language_no_contract", "expect_err_contains": "without a contract name"}],
    verdict="error",
)
case(
    negatives, "replay-neg-005-language-no-versions-refused",
    f"{SP} §The refusal set (a trace without versions over an LLM carrier → the constructor REFUSES, №892)",
    "construct_refusal",
    [{"scenario": "language_no_versions", "expect_err_contains": "names the versions it consumed"}],
    verdict="error",
)
case(
    negatives, "replay-neg-006-out-of-vocabulary-refusal-refused",
    f"{SP} §The record (the refusal classes — the frozen №385 fourteen words; the set does not grow)",
    "construct_refusal",
    [{"scenario": "bad_refusal_word", "expect_err_contains": "outside the frozen vocabulary"}],
    verdict="error",
)
case(
    negatives, "replay-neg-007-empty-grant-refused",
    f"{SP} §The record (the grant references — the typed rights identifiers, by id)",
    "construct_refusal",
    [{"scenario": "empty_grant", "expect_err_contains": "empty grant reference"}],
    verdict="error",
)

# ── negatives: the log and the replay refusals ───────────────────────
case(
    negatives, "replay-neg-008-duplicate-append-refused",
    f"{SP} §The record (the log is APPEND-ONLY — an exact duplicate is a construction error, not a row)",
    "log_duplicate_append",
    [trace_probe(decision="dec-dup")],
    verdict="error",
)
case(
    negatives, "replay-neg-009-replay-altered-claim-refused",
    f"{SP} §The refusal set (a verify against a substituted output → REFUSES — the comparison contract)",
    "replay_claim_altered",
    [trace_probe(decision="invoke_db_execute_with_grant")],
    verdict="error",
)
case(
    negatives, "replay-neg-010-replay-field-divergence-refused",
    f"{SP} §The replay contract (a claimed replay that disagrees with the record — the FIRST diverging field refuses, UNTRUSTED_EXEC_DECISION)",
    "replay_output_swap",
    [trace_probe(decision="invoke_db_execute_with_grant")],
    verdict="error",
)
case(
    negatives, "replay-neg-011-replay-unknown-decision-refused",
    f"{SP} §The replay contract (the decision name is not recorded — the fail-closed coverage refuses BEFORE the effect; №893)",
    "replay_unknown_decision",
    [trace_probe(decision="never_recorded_decision")],
    verdict="error",
)
case(
    negatives, "replay-neg-012-replay-no-outputs-refused",
    f"{SP} §The refusal set (a trace without a verifiable output — the reconciliation refuses at verify; №893 б)",
    "replay_no_outputs",
    [trace_probe(decision="outputless_decision", outputs=[])],
    verdict="error",
)
case(
    negatives, "replay-neg-013-replay-gate-no-trace-refused",
    f"{SP} §The refusal set (an irreversible decision without a live trace → refuses BEFORE the effect + the Ledger deny row — №893/№874)",
    "replay_gate_none",
    [{"decision": "untraced_irreversible"}],
    verdict="error",
)

# ── negatives: the hash-chain detection duties ───────────────────────
DETECT_SPEC = f"{SP} §The hash chain (an altered record → the chain verification REFUSES loudly; a truncated chain → the head-vs-anchor verification REFUSES; a substituted record → the per-record digest + signature REFUSE)"
case(
    negatives, "replay-neg-014-altered-record-detected",
    DETECT_SPEC, "ledger_altered_record",
    [{"expect_fault_position": 1}],
    verdict="error",
)
case(
    negatives, "replay-neg-015-truncated-chain-detected",
    DETECT_SPEC, "ledger_truncated_chain",
    [],
    verdict="error",
)
case(
    negatives, "replay-neg-016-substituted-record-detected",
    DETECT_SPEC, "ledger_substituted_record",
    [{"expect_fault_position": 2}],
    verdict="error",
)
case(
    negatives, "replay-neg-017-foreign-anchor-detected",
    f"{SP} §The hash chain (the out-of-band anchor — a self-consistent chain verified against the WRONG head refuses)",
    "ledger_foreign_anchor",
    [],
    verdict="error",
)

# ── negatives: the honest-scope boundary claims ──────────────────────
case(
    negatives, "replay-neg-018-bitforbit-claim-refused",
    f"{SP} §Honest limits (not bit-for-bit replay — №588 verbatim: the raw model output bytes are out of scope; the claim was STRUCK by the R38(5) revision)",
    "absence_claim",
    [{"file": SPEC, "forbidden": ["replays the model bit-for-bit", "bit-for-bit reproduction of model"]}],
    verdict="error",
)
case(
    negatives, "replay-neg-019-prompt-store-claim-refused",
    f"{SP} §Honest limits (not a prompt store — the inputs are digests/identifiers; the privacy boundary holds)",
    "absence_claim",
    [{"file": SPEC, "forbidden": ["raw prompts are stored in the trace", "the trace stores raw prompts"]}],
    verdict="error",
)
case(
    negatives, "replay-neg-020-parallel-store-claim-refused",
    f"{SP} §Honest limits (not a second action store — the Ledger stays the action SSOT; the trace rides its contour)",
    "absence_claim",
    [{"file": SPEC, "forbidden": ["is a second action store", "is a parallel action store", "uses a separate action store"]}],
    verdict="error",
)

# ── write everything ─────────────────────────────────────────────────
for body in positives:
    dump(os.path.join(OUT, "cases", body["id"] + ".yaml"), body)
for body in negatives:
    dump(os.path.join(OUT, "negative", body["id"] + ".yaml"), body)

print(f"positives: {len(positives)}  negatives: {len(negatives)}  total: {len(positives) + len(negatives)}")
