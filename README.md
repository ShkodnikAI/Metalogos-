<div align="center">

<img src="logo.jpg" alt="Metalogos" width="220"/>

# METALOGOS

**A language for AI agents where data cannot reach actions it is not cleared for: secret leaks, injection and unauthorized irreversible actions are rejected before the program runs.** On v0.39.1 the guarantee held **within a single pattern** only: a data flow crossing a call into a user-defined pattern was NOT tracked. №950 closes that boundary for the label lattice — a pattern's return label carries the sources evaluated inside its body, and each argument is checked against the clearance the callee's parameter requires, at any call depth, for patterns and tool methods alike. What is still NOT caught is tabulated row by row, with minimal examples and the fixing naryads, in [docs/threat-model.md §The inter-pattern boundary](docs/threat-model.md#the-inter-pattern-boundary-948--the-audit-1211-table) (the audit 12.11, №948; B5–B8 → №951, B12 → №952; the audit's other four classes, №953–№955 and №958, landed in 0.39.1). The irreversible-actions refusal is a static gate pinned by the BLOCKING leak suite (`[IRREVERSIBLE_NO_GRANT]` — [examples/leak/n18_db_drop_no_grant.error](examples/leak/n18_db_drop_no_grant.error)). Written in Rust.

[![Rust](https://img.shields.io/badge/rust-1.93.1-orange.svg)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/v0.43.1-blue.svg)](https://github.com/ShkodnikAI/Metalogos-/releases)
[![License](https://img.shields.io/badge/license-MIT%2FApache--2.0%20%2B%20restrictions-green.svg)](#license)
[![CI](https://github.com/ShkodnikAI/Metalogos-/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/ShkodnikAI/Metalogos-/actions/workflows/ci.yml) — the real workflow status (67 blocking jobs on every push and PR; light/dark adaptive)
[![Open Collective](https://img.shields.io/opencollective/all/metalogos?label=Backers&logo=open-collective&color=7fadf2)](https://opencollective.com/metalogos)

</div>

<div align="center">

<a href="https://youtube.com/shorts/Y8IFieOZQLo?feature=shared"><img src="https://img.youtube.com/vi/Y8IFieOZQLo/hqdefault.jpg" alt="Metalogos Presentation" width="400"/></a>

<sub>Short, Aug 12 2026 — visual pitch, not the security contract; see <a href="docs/limitations.md">Known boundaries</a> for what's actually guaranteed.</sub>

</div>

## What is Metalogos

Metalogos (mlog) is an open source programming language for developers of AI agents and LLM applications: an agent's tools — LLM calls, memory, learning, adaptation — are first-class language constructs, and the data-flow rules around them (secret opacity, taint tracking, injection prevention, irreversible-action grants) are enforced at compile time, before the program runs. If you wire LLMs into real products and need the guarantee that a leaked secret, an injected prompt or an unauthorized destructive action cannot ship, that is the language's job, not a code-review checklist.

## Quick Start

**Try without building.** The [releases](https://github.com/ShkodnikAI/Metalogos-/releases) carry a prebuilt Linux x86_64 `mlog` binary with a `SHA256SUMS` manifest and build info attached. The first command is the security promise, demonstrated:

```bash
git clone https://github.com/ShkodnikAI/Metalogos-.git && cd Metalogos-
curl -LO https://github.com/ShkodnikAI/Metalogos-/releases/latest/download/mlog-linux-x86_64
sha256sum mlog-linux-x86_64        # compare with SHA256SUMS attached to the release
chmod +x mlog-linux-x86_64
./mlog-linux-x86_64 check examples/leak/n02_secret_respond.mlog
# → refused: [SECRET_LEAK] — an env secret cannot reach the HTTP response
```

**Build from source** — Rust **1.93.1+** (the verified MSRV of the locked tree, recorded next to `rust-version` in `Cargo.toml`; an older toolchain refuses with a clear resolver error):

```bash
cargo build --release
./target/release/mlog run examples/m1_hello.mlog
```

Every subcommand: [Quick Start — the Full CLI Tour](docs/book/src/quickstart.md).
Upgrading an existing program across versions (0.34 → 0.38: the capability sharp set, the `cron_run` mandate, the model passport): [docs/upgrade.md](docs/upgrade.md).

## A Taste

An agent reads a token from the environment and answers an HTTP request. The naive version — the secret straight into the response:

```mlog
// examples/leak/n02_secret_respond.mlog
pattern Send(data: String) -> String {
  let _ = respond("200 OK", env("MLOG_LEAK_SUITE_TOKEN"))
  return "sent"
}
```

`mlog check` (the release binary, v0.33.2) refuses before the program runs:

```text
$ mlog check examples/leak/n02_secret_respond.mlog
2 errors:
  1: строка 1: [SECRET_LEAK] secret may be leaked — env() value passed to respond()
  2: [PII_EGRESS_OUTPUT] sink clearance violated: … failed threshold: private-egress

(Both refusal lines are quoted from the real run; the second line's full text names the sink-clearance rule and the bridge table — reproduce it with the command above. The README carries no generated naryad numbers — the №676 D1 gate; the refusal output itself is re-printed by `mlog check` verbatim.)
```

The fixed version — the secret is REDACTED before the sink — passes:

```mlog
pattern Send(data: String) -> String {
  let _ = respond("200 OK", redact(env("MLOG_LEAK_SUITE_TOKEN"), "secrets"))
  return "sent"
}
```

```text
$ mlog check fixed.mlog
OK: no issues found.
```

The full tour with the VM/TW parity explanation lives in the [tutorial](docs/book/src/tutorial.md); the whole refusal lattice is the [leak suite](examples/leak/) — every negative below is a program that fails `mlog check`, every positive is one that passes.

## Three Core Ideas

1. **Security contexts are strict by default.** In `mlog serve` every unmarked thread runs in the serve-route context: `env()` denied without an allowlist, `exec()` behind the server flag, sensitive file paths refused outright — a forgotten permission is a loud denial, never silent process rights.
2. **Labels and provenance, end to end.** Values carry classification labels; sources are tainted (`env`, user input, LLM output, MCP tool data); sinks check clearance at compile time and in the VM. A secret reaching `respond()` is a compile error, not a code-review finding.
3. **Degraded means loud.** AI subsystems degrade — backends fall down ladders, learnables fall back to patterns — and every degradation is a typed, audible event (`Degraded(t)`). Silent quality loss is treated as a defect.

## What it stops

Each line is a refusal class with its pinned negative — a program in the BLOCKING leak suite that fails `mlog check` on both execution backends. **The refusal classes are intraprocedural**: they fire when the source and the sink share one pattern. A source that crosses a user-pattern call boundary (a helper returning `env()`, a parameter passed into a pattern with a sink inside) is not tracked on v0.39.1 until №950–№952 — see [the boundary table](docs/threat-model.md#the-inter-pattern-boundary-948--the-audit-1211-table) and the [security advisory](docs/security/advisory-2026-11-12.md):

- **Secrets reaching sinks** — `env()` into `respond()`/`http_post`/`exec`/VCS: [`SECRET_LEAK`](examples/leak/n02_secret_respond.error) · [`SECRET_EGRESS_NETWORK`](examples/leak/n26_private_url_http_post.error) · [`SECRET_TO_EXEC`](examples/leak/n28_secret_exec.error)
- **SQL injection** — request parameters or network data concatenated into SQL: [`SQL_DYNAMIC`](examples/leak/n19_db_concat_query_param.error)
- **Unsanitized LLM / request output into HTML** — prompt injection becoming XSS: [`HTML_INJECTION`](examples/leak/n07_llm_respond_raw.error)
- **Irreversible actions without the owner grant** — `DROP`/destructive ops: [`IRREVERSIBLE_NO_GRANT`](examples/leak/n18_db_drop_no_grant.error)
- **`exec` and `env` denied by default** — network data steering a command; the serve context denies `env()` without an allowlist: [`UNTRUSTED_EXEC_DECISION`](examples/leak/n15_http_get_exec.error)

## What's Inside

| Capability | In one line |
|---|---|
| AI as language, not library | a learnable pattern is a construct — calling an LLM is indistinguishable from calling a function |
| Security by design | non-literal SQL, plaintext secrets reaching sinks, and unsanitized LLM output are compile-time refusals; `exec`/`env`/MCP are denied by default |
| Dual execution backend | a tree-walking interpreter and a bytecode VM, checked for output parity on every CI run |
| Typed semantic memory | hierarchical typed records, FTS5 BM25 + cosine similarity, fused with Reciprocal Rank Fusion |
| Self-modification | `adapt` mutates its own patterns under a sandbox, with rollback driven by measured accuracy |
| Local model provenance | every saved reflex model carries a signed, **tamper-evident** attestation certificate (ADR-0200); `mlog attest verify` checks provenance and consistency against the live declarations — never quality; the distill lifecycle freezes patterns whose certificates drifted |
| One-binary toolchain | run / serve / mcp-serve / compile / repl / check / audit / eval in a single binary |

**Honest status.** The language core — parser, both backends, audit, serve — is the worked, tested surface; Vision has never been validated against real model weights (a hardware-bound No-Go) and Voice's generative tier is a scaffold; there is no independent security audit. The maintained, per-feature truth lives in [docs/limitations.md](docs/limitations.md) and [docs/REALITY.md](docs/REALITY.md); the deep dive behind the table is [docs/newcomer-contract.md](docs/newcomer-contract.md). The TERMINAL_STOP maturity figure is **13/13** (the W-T aggregate over the live capability slots, [docs/metrics.md](docs/metrics.md)): **structural 13/13 · behavioural 13/13 · user-surface 13/13** — a structural fact counts an anchor in the tree, a behavioural one is a number an executed test asserts against the fact itself; the aggregate counts the structural verdicts (the §TERMINAL_STOP by CLASS split in [docs/metrics.md](docs/metrics.md), №959; the ADR-0221 §2.4 amendment moves the 1.0 gate onto the behavioural count).

## Documentation

| Document | What it holds |
| --- | --- |
| [docs/book](docs/book/src/tutorial.md) | Tutorial, syntax reference, stdlib, overview, architecture, features, dev guide |
| [docs/newcomer-contract.md](docs/newcomer-contract.md) | The deep dive behind "What's Inside" — walkthroughs, check tables, boundaries |
| [REFERENCE.md](REFERENCE.md) | Full builtin reference — 100% of the registry |
| [docs/limitations.md](docs/limitations.md) | The honest boundaries — enforced, not aspirational |
| [docs/threat-model.md](docs/threat-model.md) | The security model: checks, gates, audit classes |
| [docs/privacy.md](docs/privacy.md) | The engineering privacy policy — what is stored, where, how it is deleted |
| [docs/upgrade.md](docs/upgrade.md) | The migration recipes between the versions (0.34 → 0.38) |
| [docs/compliance/attestation-map-v1.txt](docs/compliance/attestation-map-v1.txt) | The compliance evidence package (ADR-0206): the digest-pinned attestation map an external auditor consumes without lifting the runtime |
| [CHANGELOG.md](CHANGELOG.md) | Every wave, every change |
| [SECURITY.md](SECURITY.md) | How to report vulnerabilities |
| [docs/feature-gates.md](docs/feature-gates.md) | The feature-flag surface and the heavy tier per gate |
| [docs/AI_USAGE.md](docs/AI_USAGE.md) | How generative AI is used in this project's development |

## Metrics (generated; the full table in [docs/metrics.md](docs/metrics.md) — validated by `scripts/gen_metrics.py --check` + `tests/readme_consistency.rs`)

<!-- BEGIN GENERATED METRICS (scripts/gen_metrics.py — do not edit inside) -->
| Metric | Value (generated — do not hand-edit) |
| ------ | ------------------------------------- |
| Version | 0.43.1 |
| Leak Suite | 86 negatives / 37 positives (the BLOCKING gate) |
| Full metrics | [docs/metrics.md](docs/metrics.md) — the generated table |
<!-- END GENERATED METRICS -->

## Consuming the compliance evidence package (for external auditors)

The repository compiles its own compliance attestation map into a
deterministic, digest-pinned package: [docs/compliance/attestation-map-v1.txt](docs/compliance/attestation-map-v1.txt)
(ADR-0206 — the claim → evidence-digest → verifier → freshness-window
rows over the toolchain's own records). What an auditor does with it —
no runtime needed:

1. **Integrity.** Every `row` line carries the SHA-256 of its claim
   fields; re-deriving the digest from the line's own fields must
   match (the machine check: `compliance_pack::verify_row_digests` —
   an edited package refuses).
2. **Evidence.** Every row names its evidence as
   `evidence=<kind>:<reference>@<sha256>` — recompute the SHA-256 of
   the referenced file and compare with the pin (a mismatch is a loud
   failure, never «compliant»).
3. **Freshness.** Each row carries `window=<issued>-<expires>` (unix
   seconds; `9223372036854775807` = no window). Compare against YOUR
   verification date — the package carries no wall clock by design.
4. **Re-run the verifier.** Each row names the check (`verifier=…`) a
   third party can re-run (the gate reads, the golden suites, the
   parity pins).

The package is compiled by the deterministic compiler (two runs of the
same inputs are byte-identical; the header `package_digest` covers the
row block). It aggregates the existing traces — the Action Ledger, the
typed mandates, the passports, the capability rosters, the gateway
policy — and creates no new rights, no new refusal vocabulary and no
legal claims (the honest limits of ADR-0206 §5).

## The Newcomer Contract (2-minute read)

The full six-claim walkthrough lives in **[docs/newcomer-contract.md](docs/newcomer-contract.md)** — the gate semantics and the exact boundaries of every claim. The two machine-pinned claims stay here:

### 3. Dual Execution Backend

Tree-walking interpreter (full language) + bytecode VM. All VM Stage 1 gaps are **CLOSED** ([ADR-0141](docs/adr/0141-vm-production-readiness.md) Stage 1; the maintained truth in [docs/limitations.md](docs/limitations.md)); programs both backends can run are checked by `crosscheck_backends` for TW↔VM output parity. `mlog serve` ships **the VM by default** ([ADR-0171](docs/adr/0171-serve-default-flip-vm.md)); the tree-walking interpreter remains the guaranteed full-language opt-out via `METALOGOS_SERVE_BACKEND=interpreter`.

### 5. Self-Modification with Sandbox and Rollback

The `adapt` statement modifies its own patterns at runtime — sandboxed, with automatic rollback driven by measured accuracy; the quality metric is **REAL in real mode**. The 0.95 stub remains ONLY in mock mode (`METALOGOS_MOCK_LLM=1|true`) — it exercises the rollback mechanism, it is not a quality signal. Details: [the deep dive](docs/newcomer-contract.md) and [docs/limitations.md](docs/limitations.md).

## Project Links

- **Roadmap and status** — [docs/PLAN-SUMMARY.md](docs/PLAN-SUMMARY.md) and [docs/REALITY.md](docs/REALITY.md), plus the ADR index ([docs/adr/](docs/adr/))
- **Version history (selected milestones)** — [docs/book/src/dev-guide.md](docs/book/src/dev-guide.md)
- **Prior art and influences** — [docs/book/src/overview.md](docs/book/src/overview.md)

## Support the Project

Metalogos is developed by a solo developer — your support keeps the project alive and growing. Transparent funding on Open Collective: see exactly where every dollar goes — [opencollective.com/metalogos](https://opencollective.com/metalogos).

Direct cryptocurrency support (from anywhere, regardless of banking restrictions): **USDT (TRC-20, Tron)** — `TU6adaaFxJdmvXRT8fhu9w3NQJeNueUyJk`, QR: <img src="assets/qr_wallet.jpg" width="120">.

## License

Licensed under either [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE) at your option, together with the [additional use restrictions](LICENSE-RESTRICTIONS.md) — the Metalogos language (the grammar, the standard library, the toolchain, the `.mlog` artifacts) may NOT be used by Anthropic (see [LICENSE-RESTRICTIONS.md](LICENSE-RESTRICTIONS.md)).

*Built with Rust. Designed by AI. For AI.*
