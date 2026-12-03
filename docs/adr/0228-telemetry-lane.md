# ADR-0228: the telemetry surface — the confidentiality-only observability lane

**Status:** Accepted (executed within naryad №1036, gh#2141, ZG-5 out-of-queue, P1 — the ZAGRIBALKA ZG-5 wave: observability must not carry PII/exact_geo; the leak becomes a compile failure)
**Date:** 2026-12-03
**Naryad:** №1036 (issue #2141)
**Depends on:** №1032 (the user-clearance matrix — the `policy { sink log_* …; }` rows judge the user labels), №951/№952 (the delivery-vs-decision integrity reasoning and the runtime value-label gate the log sinks ride), ADR-0136 D2 (redact stays EXPLICIT-only — the no-implicit-redact rule)
**Blocks:** the ZG wave's observability surfaces (the language-side log/metric/trace lane)

## 1. Context

The ZG-5 wave claimed the observability gap. The dispatcher's re-verification (main 335de02) corrected the claim: the log/metric/trace builtins are ABSENT ENTIRELY (log_info/log_warn/log_error/metric_counter/trace_span — 0 matches in the registry and the classification; not "paths without clearance" but a missing surface). The redact surface exists (src/secret_label.rs — ADR-0136 D2, explicit-only). The gap is real: a language with NO observability lane pushes programs toward print() — the untyped, ungated egress.

## 2. Decision

The telemetry surface is a first-class sink family with a STRUCTURAL confidentiality gate:

- **log_info / log_warn / log_error(msg, fields?)** — the structured records: the message plus the optional Struct field map. The field LABELS ride the struct values into the sink gate — the same whole-value join every other sink uses.
- **metric_counter(name, delta?)** — the process counter; returns the NEW total (the honest read-back). **metric_histogram(name, value)** — one observation into (count, sum, min, max). **trace_span(name, fields?)** — one span-start point.
- **sink_kind "log"** — the CONFIDENTIALITY-ONLY gate (the №951 delivery reasoning): the UNTRUSTED integrity PASSES (logging the request data is the lane's primary use), the confidential labels REFUSE — `[SINK_CLEARANCE]` for Secret/private values (no policy rows needed — the structural gate), `[CLEARANCE] L -> log_*` for the №1032 user labels under the program's policy rows.
- **NO implicit redact** — the wave's hard line: a labeled value either passes (Public) or refuses loudly. A silent mask would LAUNDER the leak (the value lands in the journal with the label stripped — worse than the refusal). ADR-0136 D2 stays explicit-only.
- The fields argument is a Struct or nothing — the lane does not guess shapes (`TELEMETRY_ARG` on anything else; NaN/Inf deltas refuse).

## 3. The wiring (the №1035 playbook)

Six builtins are PLAIN registry handlers (`src/builtins/telemetry.rs`): Role::Sink + Irreversible in the classification SSOT, the BASELINE_STANDARD roster (the own-journal class — the print posture), the standard dispatch path applies the arity gate, the value-label gates (№952), the №1032 user-policy rows, the №845 capability decision and the on_deny protocol uniformly on BOTH backends. No interception, no parallel copies.

## 4. The journal and the aggregates

The records ride the process journal — the stderr `[LOG]`/`[METRIC]`/`[TRACE][audit-event]` lines (the same observable channel as every audit event). The metric aggregates live in the process-static registry (BTreeMap name → (count, sum, min, max)) — the WRITE surface per the wave; the process-global semantics are honest and documented: the aggregates accumulate across the lanes in one process (the golden test pins the TW run + the VM run continuing ONE aggregate).

## 5. The honest boundaries

1. **The read surface** — the language stays write-only per the wave (no metric_get); the operator read surface (the /health extension or the export builtin) is the owner's separate measured decision. The tests use the `metric_snapshot` test seam.
2. **The trace pairing** — trace_span is a POINT record; no open/close pairing in the wave's scope (a paired span lane is the owner's separate decision).
3. **The destination** — the journal is the stderr event stream; a file/network log shipper is the operator's deployment concern (the same posture as the audit events).

## 6. The uniform-walk rule

The telemetry builtins need NO walker changes: the sinks are classified, and the Category-A sink walk + the runtime twins see them through the classification SSOT (the n50 negative rides the corpus contract: `examples/leak/n50_log_exact_geo` — the exact_geo field under the `policy { sink log_info denies exact_geo; }` row refuses at compile on both lanes).
