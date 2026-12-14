#!/usr/bin/env python3
"""Generate the 100%-coverage builtin index for REFERENCE.md (Наряд №270).

SSOT is `BUILTIN_REGISTRY` (src/builtins/registry.rs, the `spec!` macros).
For every registered builtin the script emits one row into the generated
index section of REFERENCE.md:

  - name and category come straight from the registry;
  - arity (min/max) follows the ADR-0095 convention:
    `spec!("n", 0, "cat")` = variadic; `spec!("n", N, "cat")` = exactly N;
    `spec!("n", N, M, "cat")` = range N..=M;
  - the description is taken from the EXISTING curated REFERENCE rows when
    the builtin is already documented there; otherwise from the handler's
    `///` doc comment; otherwise an explicit `TODO(doc)` marker (never
    silence).

The generated block sits between explicit markers and is regenerated
in place — the curated manual sections (REFERENCE §1–§5) are untouched.

Run from the repo root:
    python3 scripts/gen_reference.py [--check]

    --check   exit 1 if regeneration would change the file (CI-style gate)
"""

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent

REGISTRY = REPO / "src" / "builtins" / "registry.rs"
REFERENCE = REPO / "REFERENCE.md"
BUILTINS_DIR = REPO / "src" / "builtins"

BEGIN = "<!-- BEGIN GENERATED BUILTIN INDEX (scripts/gen_reference.py — do not edit inside) -->"
END = "<!-- END GENERATED BUILTIN INDEX -->"

SPEC_RE = re.compile(r'spec!\(\s*"([^"]+)"\s*,\s*(\d+)\s*(?:,\s*(\d+))?\s*,\s*"([^"]+)"')
HANDLER_RE = re.compile(r';\s*([A-Za-z0-9_]+)\s*(?:,\s*"[A-Za-z][A-Za-z0-9<>{}:,_|]*")?(?:,\s*"(?:stable|experimental|parked)")?\s*\)?\s*,?\s*$')  # №467: the typed tail `, "Type"` is optional; №796: the trailing tier literal
FN_RE = re.compile(r"(?:pub(?:\(crate\))?\s+)?fn\s+([a-z0-9_]+)\s*\(")
DOC_RE = re.compile(r"^\s*///\s?(.*)$")
ROW_NAME_RE = re.compile(r"^\|\s*`([a-z_][a-z0-9_]*)\(")
TODO = "TODO(doc)"

# Registry entries with NO host handler. Two verified classes (Наряд №270
# fact-check against src/vm.rs): (a) VM-native builtins — the VM implements
# them in its own call_builtin (vm.rs); the registry entry exists so VM
# bytecode arity validation and the index stay complete; (b) true stubs —
# no handler anywhere, calling the name errors on both backends.
MANUAL_DESCRIPTIONS = {
    # №1034: the doc extractor picks the nearest preceding /// block, and
    # reset_quarantine_seq sits between the handler and its own doc — the
    # manual form pins the committed text (the test demands zero TODO rows).
    "quarantine_write": "`quarantine_write(value, reason?)` — the quarantine sink: the ONLY legal egress for a poisoned value. Returns the audit-event text (the program-visible half of the event; the static half is the QUARANTINE_EGRESS audit finding + stderr line, №326 posture).",
    # №415 drive-by: the reminder stubs' handlers are `cron_wrapped!` macro
    # aliases (`n_stamped` etc. in src/builtins/cron.rs), so the handler-doc
    # scan cannot resolve them and regeneration degraded the rows to
    # TODO(doc) (the pre-existing hand-maintained texts preserved verbatim).
    "remind": "`remind(message, timestamp, data?)` — one-time reminder. Returns ID.",
    "remind_recurring": "`remind_recurring(message, interval_seconds, data?)` — recurring reminder. Returns ID.",
    "cancel_remind": "`cancel_remind(id)` — cancel reminder. Returns \"ok\" or \"not_found\".",
    "check_reminders": "`check_reminders()` — get due reminders. One-shot deactivated; recurring advanced.",
    "list_reminders": "`list_reminders()` — list all active reminders.",
    "recall": "Memory recall — the front door of memory (№442): the store lane (hybrid BM25+vector RRF on the TW; the VM-native twin) plus the typed lane; a query that names gated private memory (a private container's key, no active consent grant) refuses fail-closed (MEMORY_RECALL_CONSENT_REQUIRED — the refusal is a memory.recall.denied record); typed-lane hits carry the [MEM] provenance suffix (container/subject/label/time/taint); every call records memory.recall {query hash, containers, hits, consent fact}.",
    "memory_retain_ttl": "The canon retain(memory, ttl) (№445): `memory_retain_ttl(handle, key, ttl_secs)` — gives ONE typed entry a lifetime; past the deadline the sweep auto-forgets it on the next read/keys/recall touch (the №280 v2 deferral lifted into the typed contour; the expiry is recorded as memory.ttl_expired {container, keys, hashes}). A repeat call MOVES the deadline. A POISONED entry refuses a new lifetime (MEMORY_POISONED). Records memory.retain_ttl. The deletion pin (memory_retain) and the TTL are independent.",
    # №1036 (ZG-5, ADR-0228): the telemetry surface — the handlers live in
    # src/builtins/telemetry.rs; the descriptions mirror the source docs.
    "log_info": "`log_info(msg, fields?)` — the info-level structured record (№1036, ADR-0228): the message and the optional Struct field map go to the process journal. The confidentiality-only lane: the labeled values refuse [CLEARANCE] — no implicit redact; the untrusted values pass (logging request data is the primary use). Returns Unit.",
    "log_warn": "`log_warn(msg, fields?)` — the warn-level structured record (№1036, ADR-0228): the same lane contract as log_info. Returns Unit.",
    "log_error": "`log_error(msg, fields?)` — the error-level structured record (№1036, ADR-0228): the same lane contract as log_info. Returns Unit.",
    "metric_counter": "`metric_counter(name, delta?)` — increments the named process counter (№1036, ADR-0228): the delta defaults to 1.0, must be finite; returns the NEW total (the honest read-back). The aggregate (count, sum) lives in the process registry.",
    "metric_histogram": "`metric_histogram(name, value)` — records ONE observation into the named aggregate (№1036, ADR-0228): the process keeps (count, sum, min, max); the value must be finite. Returns Unit.",
    "trace_span": "`trace_span(name, fields?)` — records ONE span-start point (№1036, ADR-0228): the name and the optional Struct field map go to the journal. No open/close pairing in the wave's scope — the point-record semantics are documented in ADR-0228 §5. Returns Unit.",
    # №1033: the quarantine_write handler's /// doc sits above the
    # `static QRT_SEQ` (the seq-reset fn follows), so the handler-doc
    # scan cannot resolve it — the manual description mirrors the source
    # doc verbatim in meaning.
    "quarantine_write": "`quarantine_write(value, reason?)` — the quarantine sink: the ONLY legal egress for a poisoned value. Returns a machine id of the program-visible half of the event (deterministic, reset per program run on both backends — the golden-pair crosscheck requires it); the reason goes to the audit journal on stderr (№326 unconditional event), not into the return (№983).",
    "deny_event": "№392 DenyEvent — returns the typed deny event (`reason`, `sink`, `class`, `argument`, `label`, `line`, `human`) for the refusal being handled. Handler-scoped: intercepted by name inside `src/vm.rs` and `src/interpreter/execution.rs` (no host handler); outside an on_deny body it is a compile error and a loud runtime error.",
    "deny_reason": "№392 deny reason word — returns the `reason` string of the live DenyEvent (same vocabulary the audit check_ids use). Handler-scoped like deny_event; a match over it inside on_deny is checked for exhaustiveness.",
    "forget": "The forgetting front door (№445, the canon §10.3): `forget(handle, key, grant, dry_run?)` — the ADR-0155 linear action over the typed Memory<K> lane with the fail-closed refusal ladder: the consent gate (a private container requires the active memory:<subject> consent — MEMORY_FORGET_CONSENT_REQUIRED + a memory.forget.denied record), the grant ladder (GRANT_MISSING / GRANT_INACTIVE / GRANT_SCOPE_MISMATCH — scope memory:forget:<container>; the grant is consumed on SUCCESS only), the retained VETO (MEMORY_RETAIN_PROTECTED). dry_run=true returns the preview {dry_run, container, root, deleted: [], poisoned: [...], batch_id} — no state change, no grant consumption (the №280 preview discipline); apply deletes the ROOT (soft — the ledger carries the content digests) and POISONS every derived entry: a poisoned survivor stays in the container but cannot materialize into any sink — memory_read/memory_export refuse with MEMORY_POISONED and the recall lane skips the quarantine. Ledger: memory.forget {container, targets, hashes, dry_run fact} + irreversible.memory_forget on apply. The legacy 1..2-argument forget(query, days?) surface is unchanged (№72).",
    "find": "VM-native entity-store query (handled inside `src/vm.rs`, no host handler): scans globals for Struct values matching (type, field, operator, threshold).",
    "conv_start": "VM-native conversation context (handled inside `src/vm.rs`, no host handler): opens a conversation by id.",
    "conv_add": "VM-native conversation context (handled inside `src/vm.rs`, no host handler): appends a message to the conversation.",
    "conv_history": "VM-native conversation context (handled inside `src/vm.rs`, no host handler): returns the conversation message history.",
    "conv_context": "VM-native conversation context (handled inside `src/vm.rs`, no host handler): returns the compacted conversation context window.",
    "conv_end": "VM-native conversation context (handled inside `src/vm.rs`, no host handler): closes the conversation.",
    "event_count": "VM-native event analytics (handled inside `src/vm.rs`, no host handler): counts events in the event log, optionally filtered by type. (The registry's old \"planned, no handler\" comment is stale — the VM implements it.)",
    "events_since": "VM-native event analytics (handled inside `src/vm.rs`, no host handler): lists events since a sequence/timestamp marker.",
    "event_sum": "VM-native event analytics (handled inside `src/vm.rs`, no host handler): sums a numeric field across events of a type.",
    "query_scalar": "VM-native DB helper (handled inside `src/vm.rs`, no host handler): executes an SQL query and returns the first column of the first row as a scalar.",
    "query_row": "VM-native DB helper (handled inside `src/vm.rs`, no host handler): executes an SQL query and returns the first row as a Dict.",
    "resolve_skill_index": "VM-native skill resolver (handled inside `src/vm.rs`, no host handler): resolves a skill index entry for the VM execution path.",
    "fit_to_budget": "VM-native fluid-budget helper (handled inside `src/vm.rs`, no host handler): trims a List of items to fit a token budget.",
    # №1073 (wave AN-1, issue #2241): the live skill-index verifier — the
    # shared dispatch lives in src/builtins/skill_verify.rs (intercepted on
    # both lanes BEFORE the registry row, so the doc-scan never sees a
    # handler fn — the same convention as the VM-native entries above).
    "skill_index_verify": "№1073 (issue #2241) LIVE: `skill_index_verify(corpus_dir)` proves the program's `skill_index` declarations against the REAL corpus — every tier name (always skills + when_matches rules) must resolve to `<corpus_dir>/<name>.md` in the read sandbox (№131), the per-index chars/4 token estimate (the documented heuristic, LIM-SKV-1) must fit the declared `budget`, `when_matches` rules must carry non-empty triggers; a name in more than one tier is a warning, not a refusal. Returns the report Struct `{ok, checked, missing, over_budget, warnings}`. The typed refusals `[SKILLV_NO_CORPUS]` / `[SKILLV_NAME]` / `[SKILLV_MISSING]` / `[SKILLV_TRIGGER]` / `[SKILLV_BUDGET]` are branchable in `try` (the №1065 form). ONE shared dispatch on TW and VM (skill_verify.rs — parity by construction); the registry row is the fail-closed anchor (the №748 posture).",
    # №1035 (ZG-4, ADR-0227): the WebSocket surface — the handlers live in
    # src/serve/ws.rs over the process-ambient event window (outside the
    # builtins-module doc-scan), so the descriptions ride the manual map
    # (the same convention as the VM-native entries).
    "ws_message": "`ws_message()` — the inbound WebSocket frame text in `on_ws_message` (№1035, ADR-0227): the UserInput-tainted source (the same integrity lane as json_body/query_param) — the frame must never drive an exec decision (n49). Outside the on_ws_message handler it is a loud typed refusal (WS_NO_CONTEXT).",
    "ws_conn_id": "`ws_conn_id()` — the server-generated connection id in the WS handler context (№1035, ADR-0227): stable for the connection's lifetime; the handlers key their bookkeeping on it. Outside the on_ws_* handlers it is a loud typed refusal.",
    "ws_room": "`ws_room()` — the current connection's room name (№1035, ADR-0227): the empty string when the connection has joined none (the honest empty read, not an error). Single-membership design: a connection holds ONE room.",
    "ws_join": "`ws_join(room)` — attach the current connection to the room (№1035, ADR-0227): the room is created on the first join; the single-membership semantics — joining a second room implicitly leaves the first. Returns true.",
    "ws_leave": "`ws_leave()` — detach the current connection from every room (№1035, ADR-0227). Returns Unit; the close handler runs it implicitly too.",
    "ws_send": "`ws_send(text)` — one text frame to the CURRENT connection (№1035, ADR-0227): the own-channel egress (BASELINE_STANDARD, the respond posture). The bounded queue: a full queue refuses loudly Degraded(ws_send: backpressure) + the [WS_BACKPRESSURE] audit event — the slow consumer is named, never absorbed.",
    "ws_broadcast": "`ws_broadcast(room, text)` — one text frame to EVERY connection in the room (№1035, ADR-0227): the cross-peer delivery lane (PROFILE_PERMIT_SHARP — the covering grant or the profile permit is the enforcement site). ALL-OR-NOTHING: a capacity failure on any target refuses the whole broadcast with the loud Degraded(ws_broadcast: backpressure) — a partial delivery is a silent partial delivery, forbidden.",
    "newline": "Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness).",
    "stdin": "Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness).",
    "split_tokens": "Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness).",
    "if_eq": "Registry-only stub — no handler on TW or VM; calling the name errors on both backends (the language's `if` comparison is an expression, not a builtin).",
    "is_string_token": "Registry-only stub — no handler on TW or VM; calling the name errors on both backends (entry kept for registry/opcode indexing completeness).",
    # №1065: the graph_compile handler carries no /// doc in src/graph_compile.rs
    # (the module header documents the contract; the §4.26 row pins the text).
    "graph_compile": "`graph_compile(spec)` — the machine-graph export (ADR-0236 + ADR-0238): two dialects on one Pure transform — the core `machine-graph-v1` (pattern nodes whose id IS the pattern name, the canonical `source`/`output` terminals, ONE linear chain) and the canvas dialect `1.0.0` (the Stapel canvas schema: the kebab `node-*` ids mapped reversibly to the pattern names, the closed nine-role roster, `position`/`data.{config,label}` carried back via the structural canvas header, branching → one flow per entry→terminal path, `input_type` String|Int|Float|Bool) — into the .mlog flows text that passes `mlog check` verbatim; the parse-back (`graph_parse_text`) restores the document, the editor fields included. Refusals: `[GRAPH_ID]` names the id, `[GRAPH_SHAPE]` names the node, `[GRAPH_BODY]`, `[GRAPH_VALUE]`, `[GRAPH_TYPE]`, `[GRAPH_VERSION]`. Pure: a text transform, no sink.",
}


TIER_RE = re.compile(r',\s*"(stable|experimental|parked)"\s*\)')
TIER_VOCABULARY = ("stable", "experimental", "parked")


def collect_registry():
    """(name, min, max, category, handler|None, tier) per spec! line, in file order.

    №796: every registration carries an explicit maturity tier (the macro
    grammar REQUIRES the trailing literal — a row without one is a compile
    error); this reader re-validates the vocabulary loudly (a tier outside
    the owner's three-word set is exit 2, never silence)."""
    entries = []
    for line in REGISTRY.read_text(encoding="utf-8").splitlines():
        code = line.split("//")[0]
        m = SPEC_RE.search(code)
        if not m:
            continue
        name, lo, hi, cat = m.group(1), int(m.group(2)), m.group(3), m.group(4)
        hi = int(hi) if hi is not None else lo
        hm = HANDLER_RE.search(code)
        tm = TIER_RE.search(code)
        if not tm:
            raise SystemExit(
                f"gen_reference: registry row `{name}` carries NO tier (№796 gate) — exit 2"
            )
        entries.append((name, lo, hi, cat, hm.group(1) if hm else None, tm.group(1)))
    return entries


def collect_handler_docs():
    """handler fn name -> raw /// lines.

    Наряд №309: the scan covers src/builtins/*.rs AND the three generative
    pillar modules (src/vision, src/voice, src/video) — their builtins'
    handlers live there (e.g. `builtin_video_render` in src/video/mod.rs,
    `builtin_tts_speak_stub` in src/voice/mod.rs). This closes the
    reference-generator pitfall where feature-gated pillar builtins always
    degraded to TODO(doc) on regeneration (the video/voice rows in the
    generated block were drifting from what the generator would emit).
    """
    docs = {}
    scan_dirs = [BUILTINS_DIR] + [
        REPO / "src" / pillar for pillar in ("vision", "voice", "video")
    ]
    seen_files = set()
    for d in scan_dirs:
        for f in sorted(d.rglob("*.rs")):
            if f.name == "registry.rs" or f in seen_files:
                continue
            seen_files.add(f)
            pending = []
            for ln in f.read_text(encoding="utf-8").splitlines():
                m = DOC_RE.match(ln)
                if m:
                    pending.append(m.group(1).strip())
                    continue
                fm = FN_RE.search(ln)
                if fm:
                    name = fm.group(1)
                    if name not in docs and pending:
                        docs[name] = list(pending)
                    pending = []
                    continue
                if ln.strip() and not ln.strip().startswith("//") and not ln.strip().startswith("#"):
                    # attribute lines (# [cfg]...) between doc and fn are fine —
                    # only real code clears the pending doc buffer
                    pending = []
    return docs


def collect_curated_rows():
    """builtin name -> (signature, description) from the CURATED reference
    (lines OUTSIDE the generated block — the block's own rows must not feed
    back into the next generation)."""
    rows = {}
    inside_generated = False
    for ln in REFERENCE.read_text(encoding="utf-8").splitlines():
        if ln.strip() == BEGIN:
            inside_generated = True
            continue
        if ln.strip() == END:
            inside_generated = False
            continue
        if inside_generated or not ln.startswith("|"):
            continue
        m = ROW_NAME_RE.match(ln)
        if not m:
            continue
        name = m.group(1)
        # №784: split on UNESCAPED pipes only — the curated cells carry
        # Markdown-escaped unions (`String\|String`) and the naive
        # `split("|")` cut them mid-cell, mangling the harvested signature
        # AND swapping the description for the return-type column (the
        # authenticate row rode that mangle into the generated index).
        cells = [c.strip() for c in re.split(r'(?<!\\)\|', ln.strip().strip("|"))]
        if len(cells) < 4 or name in rows:
            continue
        rows[name] = (cells[1], cells[3])
    return rows


def clean_doc(lines):
    """Raw doc lines -> one-paragraph description (Usage: prefix stripped)."""
    out = []
    for ln in lines:
        if not ln:
            if out:
                break
            continue
        if ln.startswith("#") or ln.startswith("```") or ln.startswith("- "):
            break
        out.append(ln)
    text = " ".join(out).strip()
    text = re.sub(r"^Usage:\s*", "", text)
    return text


def esc_cell(text):
    """Escape raw pipes for a Markdown table cell — IDEMPOTENT (№784).

    An already-escaped `\\|` (the curated union spellings) must survive
    verbatim; re-escaping it produced `\\\\|` (a literal backslash followed
    by a CELL SEPARATOR) and broke the row again on the render side."""
    return re.sub(r'(?<!\\)\|', r'\\|', text)


def arity_text(lo, hi):
    if lo == 0 and hi == 0:
        return "variadic"
    if lo == hi:
        return str(lo)
    return f"{lo}..{hi}"


def split_generated(text):
    if BEGIN in text and END in text:
        head, rest = text.split(BEGIN, 1)
        _, tail = rest.split(END, 1)
        return head, tail
    return text, None


def render(entries, curated, docs):
    handler_of = {name: handler for name, _, _, _, handler, _ in entries}
    tier_of = {name: tier for name, _, _, _, _, tier in entries}
    for name, tier in tier_of.items():
        if tier not in TIER_VOCABULARY:
            raise SystemExit(
                f"gen_reference: `{name}` carries tier `{tier}` outside the vocabulary {TIER_VOCABULARY} — exit 2"
            )
    # №809 (the C3-a T3 owner decision): the index reads by MATURITY LEVEL —
    # the stable tier is the primary reference, experimental is the opt-in
    # tier, parked is the appendix (the №799 SSOT carries the name/basis).
    # The layout changed; the COVERAGE contract did not: every registered
    # builtin still gets exactly one row (the reference_documents_every_
    # registered_builtin pin is untouched), and the tier counts in the
    # headline + the tier headers are pinned by tests/reference_consistency.rs
    # (a row under the wrong tier = a wrong count = a red pin).
    tiers: dict = {}
    for name, lo, hi, cat, _, tier in entries:
        tiers.setdefault(tier, {}).setdefault(cat, []).append((name, lo, hi))
    tier_counts = {
        t: sum(len(rows) for rows in tiers.get(t, {}).values())
        for t in TIER_VOCABULARY
    }
    TIER_TITLES = {
        "stable": "the primary reference",
        "experimental": "the opt-in tier (present, maturing, may change)",
        "parked": "the appendix (parked behind features — the №799 SSOT carries the name/basis)",
    }

    md = [BEGIN, ""]
    md.append(
        f"## 6. Builtin Index — {len(entries)} registered builtins — "
        f"the three maturity tiers: stable {tier_counts['stable']} / "
        f"experimental {tier_counts['experimental']} / "
        f"parked {tier_counts['parked']} (№809: the C3(a) levels)"
    )
    md.append("")
    md.append(
        "> Generated from `BUILTIN_REGISTRY` (`src/builtins/registry.rs`) by "
        "`scripts/gen_reference.py` — the SSOT per `AGENTS.md` §5. Arity follows "
        "ADR-0095 (`variadic` = any count). Descriptions are imported from the "
        "curated sections above when present, otherwise from the handler's doc "
        "comment; `TODO(doc)` marks a description nobody has written yet — "
        "`tests/reference_consistency.rs` keeps the NAMES at 100%, humans keep "
        "the prose honest. The sections read by MATURITY TIER (№809): the "
        "`stable` tier is the primary reference; `experimental` and `parked` "
        "are explicitly separated so a reader never mistakes a gated builtin "
        "for an always-available one."
    )
    todo = 0
    for tier in TIER_VOCABULARY:
        cats = tiers.get(tier, {})
        md.append("")
        md.append(f"### Tier `{tier}` — {TIER_TITLES[tier]} ({tier_counts[tier]})")
        md.append("")
        for cat in sorted(cats):
            rows = cats[cat]
            md.append(f"#### `{cat}` — {len(rows)} builtin(s)")
            md.append("")
            md.append("| Builtin | Arity | Signature (curated) | Description | Tier |")
            md.append("|---|---|---|---|---|")
            for name, lo, hi in sorted(rows):
                sig, desc = curated.get(name, ("", ""))
                if not desc and name in MANUAL_DESCRIPTIONS:
                    desc = MANUAL_DESCRIPTIONS[name]
                if not desc:
                    h = handler_of.get(name)
                    if h and h in docs:
                        desc = clean_doc(docs[h])
                if not desc:
                    desc = TODO
                    todo += 1
                md.append(
                    f"| `{name}(...)` | {arity_text(lo, hi)} "
                    f"| {esc_cell(sig or '—')} | {esc_cell(desc)} | {tier_of[name]} |"
                )
            md.append("")
    md.append(END)
    return "\n".join(md), todo


def main():
    check_only = "--check" in sys.argv

    entries = collect_registry()
    curated = collect_curated_rows()
    docs = collect_handler_docs()

    text = REFERENCE.read_text(encoding="utf-8")
    head, tail = split_generated(text)
    block, todo = render(entries, curated, docs)

    if tail is None:
        new_text = text.rstrip("\n") + "\n\n" + block + "\n"
    else:
        new_text = head + block + tail

    if check_only:
        if new_text == text:
            print("OK: generated index is up to date")
            return 0
        print("STALE: generated index does not match the registry — run scripts/gen_reference.py")
        return 1

    REFERENCE.write_text(new_text, encoding="utf-8")
    doc_filled = len(entries) - len(curated) - todo
    print(
        f"registry: {len(entries)} builtins | curated rows matched: {len(curated)} | "
        f"doc-comment filled: {doc_filled} | TODO(doc) left: {todo}"
    )
    print("REFERENCE.md regenerated (curated sections untouched)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
