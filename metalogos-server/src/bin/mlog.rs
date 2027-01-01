// ── METALOGOS CLI ─────────────────────────────────────────────────────
// `mlog run <file.mlog>`    — execute a .mlog program
// `mlog repl`               — interactive session with persistent state
// `mlog check <file.mlog>`  — semantic analysis without execution
// `mlog serve <file.mlog>`  — start HTTP server from mlogserver block

// №475 (issue #723): the CLI binary is the SOURCE/BYTECODE LOADER
// boundary — `mlog run/check/serve <file>` read the argv paths the USER
// named (absolute included) and `mlog build` writes the compiled artifact.
// That is the same trust domain as the compiler's import loader; the
// sandbox targets PROGRAM-RUNTIME I/O, which stays behind fs_gate.
#![allow(clippy::disallowed_methods)]

use clap::{CommandFactory, FromArgMatches, Parser};
use rustyline::error::ReadlineError;
use rustyline::DefaultEditor;
use std::fs;
use std::io::{self, BufRead, IsTerminal};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "mlog",
    about = "METALOGOS — AI-native programming language with security by design",
    version,
    propagate_version = true
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
    /// №800 (gh#1547, V3 — the C5 (b) owner decision, ADR-0197): execute
    /// on the REFERENCE backend (TW) instead of the VM. The oracle lane
    /// for comparison only — the loud banner fires; TRANSITIONAL (two
    /// release windows from the V3 landing, ADR-0197 §4.3).
    #[arg(long, global = true)]
    reference: bool,
    /// №990 (ADR-0200 W5): trace the distill lifecycle — every
    /// transition, violation, recovery evaluation and bounded
    /// auto-unfreeze emits the `[TRACE]` line (the same bytes to stderr
    /// and the audit journal). The env twin: METALOGOS_TRACE_DISTILL=1.
    #[arg(long, global = true)]
    trace_distill: bool,
}

#[derive(clap::Subcommand, Debug)]
enum Commands {
    /// Run a .mlog program (or .mbc bytecode file)
    Run {
        /// Path to .mlog source file or .mbc bytecode file
        file: PathBuf,
    },
    /// Start interactive REPL session with persistent state
    Repl,
    /// Run semantic analysis without execution
    Check {
        /// Path to .mlog source file
        file: PathBuf,
        /// Optional root .mlog file for resolving imports.
        /// When checking an isolated file (e.g. dept/utils.mlog),
        /// specify the main file so its declarations are available.
        #[arg(long)]
        root: Option<PathBuf>,
        /// №1159 (issue #2456, волна W-F, ADR-0245 §2.2): check the
        /// program under the named policy sources — comma-separated
        /// pack-file paths plus the reserved word `code` (the built-in
        /// seed matrix). The program's audited carriers must carry a
        /// verdict under EVERY jurisdiction the sources assemble: a
        /// deny refuses LOUDLY before any run (fail-closed, №845), an
        /// uncovered carrier refuses, a limit marks the row.
        #[arg(long)]
        policy: Option<String>,
    },
    /// Start HTTP server from mlogserver block (Phase 6)
    #[cfg(feature = "server")]
    Serve {
        /// Path to .mlog source file
        file: PathBuf,
        /// №1159 (ADR-0245 §2.2): the policy sources for the runtime
        /// jurisdiction gate (comma-separated pack paths + `code`) —
        /// REQUIRED WITH --region (the pair refuses apart).
        #[arg(long)]
        policy: Option<String>,
        /// №1159 (ADR-0245 §2.2): the region code the server serves
        /// under — REQUIRED WITH --policy. An unknown region refuses
        /// BEFORE the listen (fail-closed); a deny over the program's
        /// audited carriers refuses the start; the model gate reads the
        /// C4 passport registry per request.
        #[arg(long)]
        region: Option<String>,
    },
    /// №511: liveness probe — GET the built-in /health route and exit
    /// 0 (200) or 1 (anything else). NO curl needed (bookworm-slim has
    /// none): this is the container HEALTHCHECK command. The target URL
    /// defaults to the container's localhost:8080 (the example program's
    /// port) and can be overridden by the argument or METALOGOS_HEALTH_URL.
    #[cfg(feature = "server")]
    Health {
        /// Full URL of the health endpoint (default: http://127.0.0.1:8080/health)
        url: Option<String>,
    },
    /// Compile a .mlog source file to .mbc bytecode
    Compile {
        /// Path to .mlog source file
        file: PathBuf,
        /// №1161 (ADR-0245 §2.3): the policy sources (`--policy=<pack|code>,…`)
        /// the compliance declarations are generated under — REQUIRED WITH
        /// --emit-declaration (the pair rule: one without the other refuses,
        /// fail-closed)
        #[arg(long)]
        policy: Option<String>,
        /// №1161: write one compliance declaration FILE per policy source
        /// into this directory (byte-identical two runs, no wall-clock in
        /// the body) — REQUIRED WITH --policy
        #[arg(long, value_name = "DIR")]
        emit_declaration: Option<PathBuf>,
    },
    /// Run eval blocks: test learnable patterns against datasets (ADR-0050)
    Eval {
        /// Path to .mlog source file
        file: PathBuf,
    },
    /// Resume a flow from a checkpoint (ADR-0056)
    Resume {
        /// Path to .mlog source file
        file: PathBuf,
        /// Flow name to resume
        #[arg(long)]
        flow: String,
        /// Checkpoint name to resume from
        #[arg(long)]
        from: String,
    },
    /// Run test blocks: execute `test "..." { }` declarations (Наряд №120);
    /// with --docs: doc-tests on markdown files instead (Наряд №287);
    /// with --property clearance_matrix: the №1032 matrix held by PROPERTY
    /// over the policy file (№1039, ADR-0230 — the file is the policy)
    Test {
        /// Path to .mlog source file (the program; the policy with --property)
        file: Option<PathBuf>,
        /// Property harness to run over the policy file (№1039)
        #[arg(long)]
        property: Option<String>,
        /// Comma-separated label names to sweep (empty = the policy's own)
        #[arg(long)]
        labels: Option<String>,
        /// Comma-separated sink names to sweep (empty = the policy's own)
        #[arg(long)]
        sinks: Option<String>,
        /// Deterministic seed for the pair visit order (the report is
        /// reproducible per seed)
        #[arg(long, default_value_t = 1)]
        seed: u64,
        /// Only run tests whose name contains this substring
        #[arg(long)]
        filter: Option<String>,
        /// №953 (the audit 12.11): the tests run BEHIND the Category-A gates
        /// (the same set `mlog run` applies). This flag is the explicit,
        /// loud opt-out — the tests execute WITHOUT the gates.
        #[arg(long)]
        allow_unchecked: bool,
        /// Doc-tests mode (Наряд №287): execute ```mlog blocks from docs
        #[arg(long)]
        docs: bool,
        /// Doc-files/globs to scan (default: REFERENCE.md, README.md, docs/**/*.md)
        #[arg(long, value_name = "GLOB", requires = "docs")]
        docs_glob: Vec<String>,
        /// Execution backend for doc blocks (vm-compile skips are not failures)
        #[arg(long, default_value = "tw")]
        backend: String,
    },
    /// Static security analysis without execution (ADR-0057) — or the
    /// №1169 audit-evidence package surface (ADR-0247 §2.4:
    /// `mlog audit evidence build|verify`). The classic positional form
    /// stays byte-compatible; the subcommand form rides clap's
    /// subcommand-before-positional resolution (an exact subcommand name
    /// wins; a file literally named `evidence` is the documented
    /// ambiguity).
    Audit {
        /// Path to .mlog source file (the classic audit form)
        file: Option<PathBuf>,
        /// №1142 (issue #2406, волна W-C): the report format — text (the
        /// classic report) | sarif (the SARIF 2.1.0 document; the rules ride
        /// the №1141 registry, the export fails closed on an unknown rule
        /// id / a broken span). Unknown values refuse loudly.
        #[arg(long, default_value = "text")]
        format: String,
        /// №1169 (issue #2481, волна W-H, ADR-0247 §2.4): the
        /// audit-evidence package subcommands
        #[command(subcommand)]
        cmd: Option<AuditCmd>,
    },
    /// Start MCP server (Наряд №297, ADR-0132) — expose .mlog tool constructs as MCP tools
    /// Naryad #394 (ADR-0168): transports stdio (default) | http | sse;
    /// http/sse require the `server` feature and support bearer auth.
    McpServe {
        /// Path to .mlog source file
        file: PathBuf,
        /// Tool names to expose (fail-closed: required, no default exposure)
        #[arg(long, value_delimiter = ',')]
        allowlist: Vec<String>,
        /// Transport: stdio (default, identical to №297) | http | sse
        #[arg(long, default_value = "stdio")]
        transport: String,
        /// Bind address for http/sse (default 127.0.0.1:8770)
        #[arg(long)]
        bind: Option<String>,
        /// Bearer token for http/sse (else METALOGOS_MCP_AUTH_TOKEN;
        /// unauthenticated localhost-only bind is the accepted alternative —
        /// a non-loopback bind without a token is a loud WARN)
        #[arg(long)]
        auth_token: Option<String>,
    },
    /// Action Ledger v1 (Naryad #393, ADR-0167) — external verification
    /// and archival of an exported ledger file. Pure file reading: no
    /// Metalogos runtime, no interpreter, no database.
    Ledger {
        #[command(subcommand)]
        cmd: LedgerCmd,
    },
    /// №825 (ADR-0200): the Reflex attestation surface — verify a model's
    /// certificate against the CURRENT declarations WITHOUT running the
    /// program (pure parse + SQLite read; the weights bytes are hashed
    /// in place, nothing executes).
    Attest {
        #[command(subcommand)]
        cmd: AttestCmd,
    },
    /// №989 (ADR-0200 W4): the curriculum surface — propose-and-refute
    /// over the persisted teaching store of a declared learnable
    /// pattern (`distill_samples`; the quarantine is the three columns
    /// reviewed/reason/quarantined, no new table; the held-out the
    /// teacher did not generate is the refutation instrument, never
    /// training data).
    Curriculum {
        #[command(subcommand)]
        cmd: CurriculumCmd,
    },
    /// №990 (ADR-0200 W5, decision 6): the distill lifecycle surface —
    /// the operator's explicit freeze, the explicit external unfreeze
    /// (the re-frozen pattern's ONLY exit) and the read-only status.
    /// The store is a SQLite path; the last output line is always the
    /// machine-readable gate verdict.
    Distill {
        #[command(subcommand)]
        cmd: DistillCmd,
    },
    /// №957 (issue #1924, ADR-0211 §3): issue a VERIFIED human-oversight
    /// mandate OUTSIDE the program — the counted class of the approval
    /// gate. The store is host-owned (`METALOGOS_MANDATE_STORE` or
    /// `~/.metalogos/mandates.json`, on the №455 sensitive-path deny
    /// vocabulary — a program cannot read or write it), and it persists
    /// across restarts. A mandate recorded by `approval_issue` from .mlog
    /// is actor_verified=false and NEVER counts (ADR-0211 §3).
    Approve {
        /// What was approved — the carrier form `carrier:cron_run` (the
        /// human-oversight roster target, src/approval.rs HUMAN_OVERSIGHT).
        target: String,
        /// Who approved — the human actor's name (recorded verbatim).
        #[arg(long)]
        actor: String,
        /// The window in seconds (0 = no expiry — the consent-ledger
        /// convention). Default: 3600.
        #[arg(long, default_value_t = 3600)]
        ttl: u64,
    },
    /// №1182 (issue #2518, волна W-J, ADR-0249 §2.2): revoke VERIFIED
    /// human-oversight mandates over a target — the HOST revocation
    /// ritual, the companion of `mlog approve` (the machine never
    /// approves and never un-approves — the same host boundary). Marks
    /// every verified mandate over the target's digest `revoked` in the
    /// persisted store — atomically (tmp+rename, 0600), PERMANENTLY (a
    /// revoked mandate never revives, even inside its original window —
    /// the gate refuses through the existing verify() branch) and
    /// IDEMPOTENTLY (a repeat over an already-revoked target is the
    /// quiet ok, no second write). A revoke over an UNKNOWN target or a
    /// CORRUPT/UNREADABLE store refuses loudly (fail-closed, exit 1) —
    /// never a silent pass. The in-language `approval_revoke` (an .mlog
    /// builtin) keeps its in-memory scope — the classes do not cross.
    Revoke {
        /// What to withdraw — the carrier form `carrier:cron_run` (the
        /// same target binding `mlog approve` speaks).
        target: String,
    },
    /// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the READ-ONLY
    /// address of the C12 compliance kernel's verdict — `mlog
    /// compliance verify <package>` structurally parses an attestation
    /// package (the №868 v1 line format) and answers the per-row
    /// verification verdict through the SAME kernel entries
    /// (`compliance_pack::parse_row_line`, `compliance::Attestation::
    /// verify`, `compliance::canonical_row_digest` — called, never
    /// re-implemented). The surface reads and answers; it NEVER issues,
    /// revokes or rewrites a row — the map stays append-only and this
    /// command has no write path at all.
    Compliance {
        #[command(subcommand)]
        cmd: ComplianceCmd,
    },
    /// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the READ-ONLY
    /// address of the C13 provider-contract machinery's verdict —
    /// answers the deterministic contract report for a NAME from the
    /// closed roster (`provider_contract::contract_for_name` + the
    /// module's own `report()`). An unknown name refuses loudly with
    /// the module's own `LLM_PROVIDER_UNAVAILABLE` class — the frozen
    /// №385 vocabulary, never a new code.
    Contract {
        /// The provider name (the closed roster: local, anthropic,
        /// openai, ollama, colibri, llamacpp, candle)
        name: String,
    },
    /// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the READ-ONLY
    /// address of the C13 vertical-profiles machinery's verdict —
    /// answers the profile verdict over the LIVE registry through the
    /// module's own verdict function (`vertical::vertical_verdict`,
    /// `vertical::VerticalId::parse`, `vertical::vertical_registry`):
    /// the unknown id refuses with the module's `UNKNOWN_ID` class, a
    /// declared digest mismatch refuses with the module's
    /// `DIGEST_MISMATCH` class, a profile that lost part of the six
    /// mandatory contours refuses with `CONTOUR_UNVERIFIED` — the
    /// module's own refusals, called never re-implemented.
    Vertical {
        /// The profile id (the registry: payments, public-sector)
        id: String,
        /// The declared carrier digest to verify against (hex);
        /// omitted = the profile's SELF-PIN form (the live registry's
        /// own carrier digest — the self-describing pin the module's
        /// tests assert)
        #[arg(long)]
        digest: Option<String>,
    },
    /// №1067 (MX-006, issue #2220): the skill registry — the provenance
    /// (path/repo + commit + sha256), the pending → approved lifecycle,
    /// the approved-only injection gate. The same library the MCP
    /// `skill_find`/`skill_install` tools run: the programs, the MCP
    /// tools and this CLI share ONE contract. The store is host
    /// territory (`<cwd>/.metalogos/` — on the №455 deny vocabulary;
    /// `METALOGOS_SKILL_REGISTRY` overrides the JSON path).
    Skill {
        #[command(subcommand)]
        cmd: SkillCmd,
    },
    /// №1063 (issue #2213, ADR-0235, MX-003): the wave runtime — plan and
    /// report a wave over its ticket document. The same library the
    /// `wave_plan` / `wave_report` builtins run: the programs, the MCP
    /// tools and this CLI share ONE contract.
    Wave {
        #[command(subcommand)]
        cmd: WaveCmd,
    },
    /// №1065 (MX-005, issue #2215): the machine-graph-v1 export — the
    /// Стапель canvas graph to .mlog flows. The same library the
    /// `graph_compile` builtin runs: the programs, the MCP tools and this
    /// CLI share ONE contract (a PURE text transform — nothing executes).
    Graph {
        #[command(subcommand)]
        cmd: GraphCmd,
    },
    /// №1175 (issue #2496, волна W-I, ADR-0248 §2.4): the Portable
    /// Refusal Algebra consumption surface — the native evaluator of the
    /// refusal-policy format v1 (docs/spec/refusal-policy.md, №1174).
    /// The kernel is called, never re-implemented (№854); the wasm
    /// facade (№855) stays the other live consumer — the parity rides
    /// the №1176 battery and the №1178 drill.
    Sema {
        #[command(subcommand)]
        cmd: SemaCmd,
    },
}

#[derive(clap::Subcommand, Debug)]
enum CurriculumCmd {
    /// Build the curriculum for one learnable pattern: propose the
    /// teacher-generated units, refute them against the held-out set and
    /// the store's own consistency, quarantine the refuted rows (the
    /// three columns on `distill_samples` — no new table). The last
    /// output line is always the machine-readable gate verdict.
    Build {
        /// Path to .mlog source file (the learnable pattern + the
        /// `memory { persist: ... }` store)
        file: PathBuf,
        /// The learnable pattern name (default: the only declared
        /// pattern; with several — fail-closed, specify it)
        #[arg(long)]
        pattern: Option<String>,
        /// Optional path to the held-out file: one `input<TAB>output`
        /// pair per line — loaded into the store with source "held-out"
        /// before the build (the rows the teacher did NOT generate)
        #[arg(long)]
        held_out: Option<PathBuf>,
        /// The SQLite store path (default: the program's
        /// `memory { persist: ... }`)
        #[arg(long)]
        db: Option<PathBuf>,
        /// Machine-readable one-line JSON verdict ONLY (the gate line);
        /// exit codes unchanged (0 = built, 1 = refusal)
        #[arg(long)]
        json: bool,
    },
}

#[derive(clap::Subcommand, Debug)]
enum AttestCmd {
    /// Verify the attestation certificate of a declared reflex model
    /// against the CURRENT declarations in the .mlog file. Exit 0 =
    /// provenance-consistent, 1 = refusal (the loud reason is printed).
    Verify {
        /// Path to .mlog source file
        file: PathBuf,
        /// The reflex model name (default: the only declared `reflex` block;
        /// with several blocks the flag is required — fail-closed)
        #[arg(long)]
        model: Option<String>,
        /// Downgrade [ATTESTATION_STALE] to an informational verdict —
        /// LOUD: a ledger record `reflex.attest.allow-stale` is written
        /// every time the bypass is used
        #[arg(long)]
        allow_stale: bool,
        /// Machine-readable one-line JSON verdict (ok/level/spec_hash/
        /// reason/model) instead of the human lines; exit codes unchanged
        #[arg(long)]
        json: bool,
    },
    /// №1143 (issue #2407, волна W-C — C1c): the compliance bundle — build
    /// (sign + timestamp + declare) over a №868 evidence package and
    /// verify (a third party's public key). The names do not intersect the
    /// RSI Verify lane (the dedup guard of ADR-0206 §5).
    Bundle {
        #[command(subcommand)]
        command: BundleCmd,
    },
}

#[derive(clap::Subcommand, Debug)]
enum BundleCmd {
    /// Build the attest bundle over a compiled v1 evidence package: the
    /// RFC 8785 canonical JSON (the integer subset), the ed25519 signature
    /// (the 32-byte seed from METALOGOS_ATTEST_KEY — no key is a loud
    /// refusal, no fallback), the RFC 3161 timestamp (the TSA from
    /// METALOGOS_ATTEST_TSA_URL; unset = the honest unsigned marking) and
    /// the deterministic declaration.md. Exit 0 = built.
    Build {
        /// Path to the compiled v1 evidence package (the №868 text)
        package: PathBuf,
        /// The bundle output path (the JSON document)
        #[arg(long)]
        out: PathBuf,
        /// The declaration.md output path (default: declaration.md next to
        /// the bundle)
        #[arg(long)]
        declaration_out: Option<PathBuf>,
        /// №1161 (ADR-0245 §2.3): the policy sources the ADDITIVE
        /// `policy_packs` section rides from (`--policy=<pack|code>,…`);
        /// omitted = the legacy four-field payload, byte-identical
        /// (the W-C contract is untouched)
        #[arg(long)]
        policy: Option<String>,
    },
    /// Verify a bundle the way a third party does: the bundle digest, the
    /// ed25519 signature (the given key, else the embedded one), the
    /// package integrity (the digest + the row digests) and the freshness
    /// (the live rows' windows against the verification moment). Exit 0 =
    /// valid, 1 = the loud refusal.
    Verify {
        /// Path to the bundle JSON document
        bundle: PathBuf,
        /// The third party's verifying key (64 hex chars = the 32-byte
        /// ed25519 public key); omitted = the embedded bundle key
        #[arg(long)]
        key: Option<String>,
        /// Path to the declaration.md whose digest is checked against the
        /// bundle's pinned value (omitted = the digest check is skipped
        /// and the verdict says so)
        #[arg(long)]
        declaration: Option<PathBuf>,
        /// The verification moment (Unix epoch seconds; default: now)
        #[arg(long)]
        at: Option<u64>,
    },
}

/// №1169 (issue #2481, волна W-H, ADR-0247 §2.4): the audit-evidence
/// package subcommand group — `mlog audit evidence build|verify`.
#[derive(clap::Subcommand, Debug)]
enum AuditCmd {
    /// №1169 (issue #2481, волна W-H, ADR-0247 §2.4): the audit-evidence
    /// package surface — the OFFLINE build over the live tree + the
    /// CONSUMER recheck (the №1164 F2 lesson rides from day one: the
    /// build and the verify are TWO surfaces in ONE landing PR)
    Evidence {
        #[command(subcommand)]
        cmd: EvidenceCmd,
    },
    /// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the READ-ONLY
    /// address of the C9 taint machinery's verdict — prints the live
    /// №956 delivery-roster structure (the BEGIN/END bounds, the cell
    /// count, the rotation passes) and the programs-per-run counter the
    /// run really executes (cells × (1 + rotation) — the SAME counting
    /// rule `gen_metrics.py::_delivery_cells` runs, so the counter, the
    /// executed test and this surface cannot silently diverge: a moved
    /// roster without a moved counter is red here, the same way it is
    /// red in the test and in the gate). The surface READS the roster
    /// file and answers the number — it NEVER mutates state, never
    /// re-runs the analyzer, never widens the roster (the roster rule:
    /// a form lands in the SAME PR as its fix). Exit 0 = the roster is
    /// machine-readable and the counter is answered; 1 = the loud
    /// refusal (a lost marker, a lost ROTATION_PASSES, an unreadable
    /// file) — never a silent pass.
    TaintRoster {
        /// Path to the №956 roster file (the SSOT lives in the test
        /// tree; the default is the repo-relative canonical path)
        #[arg(long, default_value = "tests/naryad_956_delivery_forms.rs")]
        roster: PathBuf,
    },
}

/// №1169: the audit-evidence verbs (ADR-0247 §2.4).
#[derive(clap::Subcommand, Debug)]
enum EvidenceCmd {
    /// Build the deterministic, digest-pinned audit-evidence package over
    /// the live tree (ADR-0247 §2.1: the snapshot anchor + the machine
    /// facts quoted VERBATIM from their own SSOTs + the evidence index +
    /// the repro commands + the SHA-256 digest pin). The optional
    /// companion ed25519 bundle rides `METALOGOS_ATTEST_KEY` — unset key
    /// = the honest unsigned marking, malformed = the loud refusal.
    /// Exit 0 = built, 1 = fault (the loud reason), 2 = usage.
    Build {
        /// Write the package artifact here (the companion bundle, when a
        /// key is set, rides `<out>.audit-evidence-bundle.json`)
        #[arg(long)]
        out: PathBuf,
        /// Print the machine-readable verdict instead of the human line;
        /// exit codes unchanged (0 = built, 1 = fault)
        #[arg(long)]
        json: bool,
    },
    /// Verify a built audit-evidence package — the CONSUMER recheck (the
    /// №1164 F2 lesson; ADR-0247 §2.3: the pin is checked, not
    /// assumed): the digest pin is recomputed over the quoted parts, the
    /// snapshot anchor is checked for the resolvable form. Exit 0 = the
    /// pin holds, 1 = tampered/malformed (the loud reason), 2 = usage.
    Verify {
        /// Path to the built package
        package: PathBuf,
        /// Print the machine-readable verdict instead of the human line;
        /// exit codes unchanged (0 = ok, 1 = fault)
        #[arg(long)]
        json: bool,
    },
}

#[derive(clap::Subcommand, Debug)]
enum LedgerCmd {
    /// Verify an exported ledger JSONL file: seq continuity, prev-hash
    /// chain, record hashes, key ids, Ed25519 signatures, signer
    /// continuity across rotations, snapshot anchoring. Exit 0 = valid,
    /// 1 = INVALID (the loud reason is printed), 2 = usage error.
    Verify {
        /// Path to the exported ledger file (JSONL)
        file: PathBuf,
        /// External head anchor: fail unless the last record's hash equals this
        #[arg(long)]
        expect_head: Option<String>,
        /// External signer anchor: fail unless the chain's key equals this
        #[arg(long)]
        expect_key: Option<String>,
        /// Print the machine-readable structural verdict (one-line JSON,
        /// Naryad №415: ok/records/head_hash/distinct_keys/anchored_start/
        /// fault{record,reason}) instead of the human line; exit codes
        /// unchanged (0 = ok, 1 = fault).
        #[arg(long)]
        json: bool,
    },
    /// Archive: truncate the chain at a snapshot record (inclusive); the
    /// output starts at the anchor and is verified before it is written.
    Archive {
        /// Path to the exported ledger file (JSONL)
        file: PathBuf,
        /// Path of the archived output file
        out: PathBuf,
        /// Snapshot record seq to anchor at (the snapshot's hash is printed
        /// by `ledger_snapshot()`)
        #[arg(long)]
        at: u64,
    },
    /// №1164 (issue #2470, волна W-G — G2, ADR-0246 §2.4) — assemble
    /// the ONE-contour incident report over an EXPORTED chain file;
    /// the OFFLINE producer, no runtime (the №415 precedent). The
    /// structural verification (the №415 verdict) runs FIRST, then
    /// the assembly. Exit 0 = built; 1 = fault (the loud reason);
    /// 2 = usage. `--json` prints the machine verdict with the
    /// records, traces, head_hash, key_id and report_digest fields.
    IncidentReport {
        /// Path to the exported ledger file (JSONL)
        file: PathBuf,
        /// Write the report artifact here
        #[arg(long)]
        out: PathBuf,
        /// External head anchor pinned into the verification (the runbook
        /// §3 out-of-band form; optional)
        #[arg(long)]
        anchor_head: Option<String>,
        /// External signer anchor pinned into the verification (optional)
        #[arg(long)]
        anchor_key: Option<String>,
        /// Print the machine-readable verdict instead of the human line;
        /// exit codes unchanged (0 = built, 1 = fault).
        #[arg(long)]
        json: bool,
    },
    /// №1164 (the red-team pass red-team-2026-12-30-n1164, finding F2):
    /// the CONSUMER re-verification of a built incident report — the
    /// digest pin is CHECKED, not assumed (ADR-0246 §2.3). Recomputes
    /// the pin over the quoted parts (the verbatim chain + the trace
    /// rows + the anchor line) AND structurally re-verifies the quoted
    /// chain. Exit 0 = the pin holds; 1 = tampered/malformed (the loud
    /// reason); 2 = usage.
    IncidentVerify {
        /// Path to the built incident report
        report: PathBuf,
        /// Print the machine-readable verdict {ok, fault} instead of
        /// the human line; exit codes unchanged.
        #[arg(long)]
        json: bool,
    },
}

/// №1065 (MX-005, issue #2215): `mlog graph compile|parse`.
#[derive(clap::Subcommand, Debug)]
enum GraphCmd {
    /// Export the machine-graph-v1 document to .mlog flows: the pattern
    /// nodes become `pattern` declarations (the node id IS the pattern
    /// name), the edges become the linear `->` pipeline. Exit 0 =
    /// exported; 1 = refusal (the loud `[GRAPH_*]` reason); 2 = usage.
    Compile {
        /// Path to the machine-graph-v1 JSON document
        file: PathBuf,
        /// Write the generated .mlog here (stdout otherwise)
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Parse-back: rebuild the machine-graph-v1 document from the .mlog
    /// flows through the REAL parser — the round-trip's second arrow.
    /// Exit codes as `compile`.
    Parse {
        /// Path to the .mlog source: the pattern declarations + one flow
        file: PathBuf,
        /// Write the rebuilt graph JSON here (stdout otherwise)
        #[arg(long)]
        out: Option<PathBuf>,
    },
}

/// №1063 (issue #2213, ADR-0235): `mlog wave plan|report <tickets.json>`.
#[derive(clap::Subcommand, Debug)]
enum WaveCmd {
    /// Plan the wave: the levels (the parallel-safe batches), the ready
    /// set, the blocked tickets, the escalations, the violations. Exit
    /// 0 = planned; 1 = refusal (the loud `[WAVE_*]` reason); 3 = planned,
    /// but the wave is PAUSED — an escalation is outstanding and the
    /// owner's decision is required.
    Plan {
        /// Path to the wave document: the JSON array of tickets
        file: PathBuf,
        /// The attempt event recorded FIRST (JSON): {ticket, outcome:
        /// ok|fail|resume, cost?, evidence?, max_attempts?, budget_limit?}
        #[arg(long)]
        attempt: Option<String>,
        /// Write the UPDATED ticket document (the state carrier) here —
        /// the next call reads it. Required with --attempt unless --json.
        #[arg(long)]
        out: Option<PathBuf>,
        /// The whole plan as one-line JSON (the updated `tickets` ride in
        /// it) instead of the human summary
        #[arg(long)]
        json: bool,
    },
    /// The wave report as Markdown: the statuses, the evidence, the
    /// order, the escalations, the named violations. Exit codes as `plan`.
    Report {
        /// Path to the wave document: the JSON array of tickets
        file: PathBuf,
        /// The attempt event recorded FIRST (JSON) — requires --out
        #[arg(long)]
        attempt: Option<String>,
        /// Write the UPDATED ticket document (the state carrier) here
        #[arg(long)]
        out: Option<PathBuf>,
        /// The wave name — the report title
        #[arg(long, default_value = "wave")]
        name: String,
    },
}

/// №1067 (MX-006, issue #2220): `mlog skill add|find|approve|list|rm`.
#[derive(clap::Subcommand, Debug)]
enum SkillCmd {
    /// Install a skill pack (a directory with SKILL.md at its root, a
    /// direct SKILL.md file path, or a repo URL — git clone --depth 1).
    /// A fresh install is PENDING; it enters no context until approved.
    Add {
        /// The source: a local path or a repo URL
        source: String,
    },
    /// Search the registry by a case-insensitive substring over the
    /// name and the description (an empty query lists everything).
    Find {
        /// The search substring
        query: String,
    },
    /// The explicit operator decision: pending → approved, logged with
    /// the actor in the registry journal. Never automatic.
    Approve {
        /// The skill name (as installed)
        name: String,
        /// Who approved — the human actor's name (recorded verbatim)
        #[arg(long)]
        actor: String,
    },
    /// List every installed skill with its status and provenance.
    List,
    /// Remove the pack and the record (the journal entry stays).
    Rm {
        /// The skill name (as installed)
        name: String,
    },
}

fn main() {
    let version_long: &'static str = Box::leak(
        format!(
            "mlog {}\ngrammar rev: {}",
            env!("CARGO_PKG_VERSION"),
            metalogos::GRAMMAR_REV
        )
        .into_boxed_str(),
    );
    let cli = Cli::from_arg_matches(&Cli::command().long_version(version_long).get_matches())
        .unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });

    match cli.command {
        Commands::Run { file } => cmd_run(file, cli.reference),
        Commands::Repl => cmd_repl_stdio(cli.reference),
        Commands::Check { file, root, policy } => cmd_check(file, root, policy.as_deref()),
        #[cfg(feature = "server")]
        Commands::Serve {
            file,
            policy,
            region,
        } => cmd_serve(file, policy.as_deref(), region.as_deref()),
        Commands::Compile {
            file,
            policy,
            emit_declaration,
        } => cmd_compile(file, policy.as_deref(), emit_declaration.as_deref()),
        Commands::Eval { file } => cmd_eval(file, cli.reference),
        Commands::Test {
            file,
            filter,
            property,
            labels,
            sinks,
            seed,
            allow_unchecked,
            docs,
            docs_glob,
            backend,
        } => {
            if let Some(prop) = property {
                let f = file.clone().unwrap_or_else(|| {
                    eprintln!("error: --property requires the policy .mlog file");
                    std::process::exit(1);
                });
                if prop != "clearance_matrix" {
                    eprintln!(
                        "error: unknown property `{prop}` — the available property is `clearance_matrix` (№1039)"
                    );
                    std::process::exit(1);
                }
                let split = |v: &Option<String>| -> Vec<String> {
                    v.as_deref()
                        .map(|s| {
                            s.split(',')
                                .map(|x| x.trim().to_string())
                                .filter(|x| !x.is_empty())
                                .collect()
                        })
                        .unwrap_or_default()
                };
                cmd_test_property(&f, &split(&labels), &split(&sinks), seed);
            } else if docs {
                cmd_doc_tests(docs_glob, backend);
            } else {
                match file {
                    Some(f) => cmd_test(f, filter, allow_unchecked),
                    None => {
                        eprintln!("error: mlog test requires <file> (or --docs for doc-tests)");
                        std::process::exit(1);
                    }
                }
            }
        }
        Commands::Resume { file, flow, from } => cmd_resume(file, &flow, &from),
        Commands::Audit { file, format, cmd } => match cmd {
            Some(AuditCmd::Evidence { cmd }) => cmd_audit_evidence(cmd),
            Some(AuditCmd::TaintRoster { roster }) => cmd_audit_taint_roster(&roster),
            None => match file {
                Some(f) => cmd_audit(f, &format),
                None => {
                    eprintln!(
                        "error: mlog audit requires a .mlog file — or the \
                         audit-evidence subcommand (mlog audit evidence build|verify, \
                         №1169, ADR-0247 §2.4)"
                    );
                    std::process::exit(2);
                }
            },
        },
        Commands::McpServe {
            file,
            allowlist,
            transport,
            bind,
            auth_token,
        } => cmd_mcp_serve(file, &allowlist, &transport, bind, auth_token),
        #[cfg(feature = "server")]
        Commands::Health { url } => cmd_health(url.as_deref()),
        Commands::Ledger { cmd } => cmd_ledger(cmd),
        Commands::Sema { cmd } => cmd_sema(cmd),
        Commands::Attest { cmd } => cmd_attest(cmd),
        Commands::Curriculum { cmd } => cmd_curriculum(cmd),
        Commands::Distill { cmd } => {
            // №990: --trace-distill sets the env var — one SSOT (the
            // runtime reads METALOGOS_TRACE_DISTILL; the flag feeds it).
            if cli.trace_distill {
                std::env::set_var("METALOGOS_TRACE_DISTILL", "1");
            }
            cmd_distill(cmd);
        }
        Commands::Approve { target, actor, ttl } => cmd_approve(&target, &actor, ttl),
        Commands::Revoke { target } => cmd_revoke(&target),
        Commands::Compliance { cmd } => cmd_compliance(cmd),
        Commands::Contract { name } => cmd_contract(&name),
        Commands::Vertical { id, digest } => cmd_vertical(&id, digest.as_deref()),
        Commands::Skill { cmd } => cmd_skill(cmd),
        Commands::Wave { cmd } => cmd_wave(cmd),
        Commands::Graph { cmd } => cmd_graph(cmd),
    }
}

/// `mlog approve <target> --actor <name> [--ttl S]` — №957 (issue #1924,
/// ADR-0211 §3): the HOST issuance of a VERIFIED human-oversight mandate.
/// This is the trust anchor's ritual: the human approves OUTSIDE the
/// program, the mandate lands in the host-owned persisted store
/// (`METALOGOS_MANDATE_STORE` or `~/.metalogos/mandates.json` — on the
/// №455 sensitive-path deny vocabulary, so no `.mlog` program can read
/// or write it), and the approval gate counts ONLY this class in the
/// default mode. The store survives the restart — the mandate never
/// lived in the process.
fn cmd_approve(target: &str, actor: &str, ttl: u64) {
    match metalogos::approval::mandate_issue_verified(actor, target, ttl) {
        Ok(mandate) => {
            let store = metalogos::approval::mandate_store_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|e| format!("<unresolvable: {e}>"));
            println!(
                "approved: actor='{}' target='{}' actor_verified=true window=[{}, {}) ttl={}s",
                mandate.actor, target, mandate.granted_at, mandate.expires_at, ttl
            );
            println!("store: {store}");
            println!(
                "the counted class of the human-oversight coverage (ADR-0211 §3); \
                 revoke with the host ritual `mlog revoke {}` (№1182, ADR-0249 §2.2) — \
                 a revoked mandate never revives",
                target
            );
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// `mlog revoke <target>` — №1182 (issue #2518, волна W-J, ADR-0249
/// §2.2): the HOST revocation ritual of the VERIFIED mandate class —
/// the lifecycle companion of `mlog approve` (№957). The trust anchor
/// is the same host boundary: the human withdraws OUTSIDE the program,
/// the mandate rows land `revoked` in the host-owned persisted store
/// (`METALOGOS_MANDATE_STORE` or `~/.metalogos/mandates.json` — on the
/// №455 sensitive-path deny vocabulary, so no `.mlog` program can read
/// or write it), and the gate refuses the withdrawn mandate AT CALL
/// TIME on every later carrier call (the store semantics do not
/// change — the existing `verify()` branch).
fn cmd_revoke(target: &str) {
    match metalogos::approval::mandate_revoke_verified(target) {
        Ok(report) => {
            let store = metalogos::approval::mandate_store_path()
                .map(|p| p.display().to_string())
                .unwrap_or_else(|e| format!("<unresolvable: {e}>"));
            if report.revoked_now > 0 {
                println!(
                    "revoked: target='{}' revoked_now={} already_revoked={}",
                    report.target, report.revoked_now, report.already_revoked
                );
                println!("store: {store}");
                println!(
                    "a revoked mandate NEVER revives — not even inside its original window \
                     (ADR-0249 §2.3; the gate refuses at call time); the history stays in the \
                     store (a revocation marks, never deletes); re-issue with \
                     `mlog approve {} --actor <who> [--ttl S]` when the human consents again",
                    report.target
                );
            } else {
                // The idempotent half (ADR-0249 §2.3): the quiet ok —
                // nothing to mark, no second write, exit 0.
                println!(
                    "revoked (idempotent): target='{}' — no live mandates to mark \
                     (already_revoked={}); the store is unchanged",
                    report.target, report.already_revoked
                );
                println!("store: {store}");
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the C12/C13 user
/// surfaces — `mlog compliance verify`, `mlog contract <name>`, `mlog
/// vertical <id>`. Every one READS the module's verdict and answers
/// it; none has a write path, none widens a roster, none mints a
/// refusal class (the frozen №385 vocabulary — the refusals are the
/// modules' own).
/// №1187 verbs of `mlog compliance` (ADR-0250 §2.2).
#[derive(clap::Subcommand, Debug)]
enum ComplianceCmd {
    /// Verify an attestation package (the №868 v1 line format) — the
    /// CONSUMER's verification date is the consumer's own clock (the
    /// package carries no wall clock, ADR-0206 §3). Exit 0 = every row
    /// structurally parses and every row digest re-verifies against
    /// the canonical serialization; 1 = the loud refusal (an
    /// unreadable file, a malformed row, a digest that does not
    /// re-verify — never a silent pass). The per-row LIVE/EXPIRED/
    /// REVOKED tally is the ANSWER to the consumer's question, not a
    /// verdict on the package's honesty — a row that aged out of its
    /// window at the consumer's clock is reported, not refused.
    Verify {
        /// Path to the package file (the v1 attestation-map export)
        package: PathBuf,
        /// The verification date (unix epoch seconds); omitted = the
        /// process's own clock (the consumer's verification date)
        #[arg(long)]
        now: Option<u64>,
        /// Print ONLY the machine-readable tally line
        #[arg(long)]
        json: bool,
    },
}

fn cmd_compliance(cmd: ComplianceCmd) {
    match cmd {
        ComplianceCmd::Verify { package, now, json } => cmd_compliance_verify(&package, now, json),
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): `mlog compliance
/// verify <package>` — the C12 user surface. Reads the package
/// through the №868 parser (`compliance_pack::parse_row_line`),
/// re-verifies every row digest through the kernel's canonical
/// serialization (`compliance::canonical_row_digest`) and answers the
/// per-row verification verdict through the kernel's own `verify`
/// (`compliance::Attestation::verify` — the W-C algebra verdict, the
/// frozen `IRREVERSIBLE_NO_GRANT` cause). READ-ONLY: no write path
/// exists in this command.
fn cmd_compliance_verify(package: &PathBuf, now: Option<u64>, json: bool) {
    let text = match std::fs::read_to_string(package) {
        Ok(t) => t,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", package, e);
            std::process::exit(1);
        }
    };
    let now: u64 = match now {
        Some(n) => n,
        None => match std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            Ok(d) => d.as_secs(),
            Err(e) => {
                eprintln!("error: the consumer clock is before the epoch: {e}");
                std::process::exit(1);
            }
        },
    };
    let mut rows = 0usize;
    let mut digest_ok = 0usize;
    let mut live = 0usize;
    let mut expired = 0usize;
    let mut revoked = 0usize;
    for (idx, line) in text.lines().enumerate() {
        if !line.starts_with("row ") {
            continue;
        }
        let att: metalogos::compliance::Attestation =
            match metalogos::compliance_pack::parse_row_line(line) {
                Ok(a) => a,
                Err(e) => {
                    eprintln!(
                        "error: malformed package row at line {}: {e} — never a silent pass",
                        idx + 1
                    );
                    std::process::exit(1);
                }
            };
        rows += 1;
        // The digest integrity: the pinned row digest must re-verify
        // over the canonical serialization (the №868 §2.4 contract).
        if metalogos::compliance::canonical_row_digest(&att) == att.row_digest {
            digest_ok += 1;
        } else {
            eprintln!(
                "error: row digest does NOT re-verify at line {} ({}…) — the claim bytes \
                 moved under a pinned digest",
                idx + 1,
                &att.row_digest[..12.min(att.row_digest.len())]
            );
            std::process::exit(1);
        }
        // The kernel's own verdict at the consumer's clock.
        let verdict = att.verify(now);
        if att.revoked {
            revoked += 1;
        } else if verdict.is_deny() {
            expired += 1;
        } else {
            live += 1;
        }
        if !json {
            println!(
                "row {}… status={} verdict={} (code={:?}) window=[{}, {})",
                &att.row_digest[..12.min(att.row_digest.len())],
                if att.revoked {
                    "revoked"
                } else if verdict.is_deny() {
                    "expired"
                } else {
                    "live"
                },
                match &verdict {
                    metalogos::refusal_algebra::Verdict::Allow => "allow".to_string(),
                    metalogos::refusal_algebra::Verdict::Deny { code, .. } => {
                        format!("deny({code})")
                    }
                },
                verdict.code(),
                att.issued_at,
                att.expires_at
            );
        }
    }
    if rows == 0 {
        eprintln!(
            "error: the package carries ZERO structural rows — a corrupted or \
             placeholder package is never a silent pass"
        );
        std::process::exit(1);
    }
    if json {
        println!(
            "{{\"rows\":{rows},\"digest_ok\":{digest_ok},\"live_at_now\":{live},\
             \"expired\":{expired},\"revoked\":{revoked},\"now\":{now}}}"
        );
    } else {
        println!(
            "compliance verify: rows={rows} digest_ok={digest_ok} live_at_now={live} \
             expired={expired} revoked={revoked} (the consumer's verification date now={now}; \
             a row that aged out is REPORTED, the map is untouched — read-only)"
        );
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): `mlog contract
/// <name>` — the C13 INSTITUTIONAL_READY machinery's user surface.
/// Calls `provider_contract::contract_for_name` (the closed roster —
/// an unknown name refuses with the module's own
/// `LLM_PROVIDER_UNAVAILABLE` class) and answers the module's own
/// deterministic `report()`. READ-ONLY: no state, no network, no
/// mutation — the contract report is a pure value.
fn cmd_contract(name: &str) {
    match metalogos::provider_contract::contract_for_name(name) {
        Ok(contract) => {
            println!("{}", contract.report());
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): `mlog vertical <id>
/// [--digest <hex>]` — the C13 VERTICAL_PROFILES machinery's user
/// surface. Calls the module's OWN verdict function
/// (`vertical::vertical_verdict`) over the LIVE registry: the unknown
/// id and the digest mismatch refuse with the module's own classes
/// (`vertical: unknown vertical id`, `vertical: vertical digest pin
/// mismatch`), the full-six contour check rides the same function.
/// The omitted digest = the SELF-PIN form: the live registry's own
/// carrier digest is declared back to the module (the
/// self-describing pin the module's tests assert). READ-ONLY: no
/// write path, no default attach.
fn cmd_vertical(id: &str, digest: Option<&str>) {
    let vid = match metalogos::vertical::VerticalId::parse(id) {
        Ok(v) => v,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    let profile = metalogos::vertical::vertical_registry()
        .iter()
        .find(|p| p.id == vid)
        .cloned()
        .ok_or_else(|| {
            format!("vertical: unknown vertical id '{id}' — not in the live registry (ADR-0220 §2)")
        });
    let profile = match profile {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    };
    // The declared digest: the caller's hex, or the self-pin form.
    let declared = digest
        .map(|s| s.to_string())
        .unwrap_or_else(|| profile.carrier_digest.clone());
    let declaration = metalogos::vertical::VerticalDeclaration {
        id: profile.id.as_str().to_string(),
        digest: declared.clone(),
    };
    match metalogos::vertical::vertical_verdict(Some(&declaration)) {
        Ok(Some(p)) => {
            let contours: Vec<&str> = p.mandatory_contours.iter().map(|c| c.name()).collect();
            println!("vertical verdict: ok — profile '{}'", p.id.as_str());
            println!("  carrier_digest: {}", p.carrier_digest);
            println!(
                "  mandatory_contours: {} (the full six: {})",
                contours.len(),
                contours.join(", ")
            );
            if digest.is_none() {
                println!("  pin form: self (the live registry's own carrier digest)");
            } else {
                println!("  pin form: declared digest re-verified by the module's verdict");
            }
        }
        Ok(None) => {
            // Unreachable over a named id (the None leg is the no-
            // declaration negative control) — but the match must be
            // total: the loud naming stays honest.
            eprintln!("error: the module answered no verdict for '{id}'");
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): `mlog audit
/// taint-roster` — the C9 user surface. Prints the live №956
/// delivery-roster structure and the programs-per-run counter the run
/// really executes. The counting rule is the SAME one
/// `gen_metrics.py::_delivery_cells` runs (the `(`-tuple openings at
/// depth 1 between the BEGIN/END markers × (1 + ROTATION_PASSES)), so
/// the counter, the executed test and this surface cannot silently
/// diverge — a moved roster without a moved counter is red HERE, the
/// same way it is red in the test and in the gate. READ-ONLY: the
/// roster is read, never widened (a form lands in the SAME PR as its
/// fix — the №956 roster rule).
fn cmd_audit_taint_roster(roster: &PathBuf) {
    let text = match std::fs::read_to_string(roster) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "error: cannot read the №956 roster file {:?}: {} — the roster SSOT \
                 lives in the repo test tree (run from the repo root or pass --roster)",
                roster, e
            );
            std::process::exit(1);
        }
    };
    let begin = match text.find("№956 delivery roster BEGIN") {
        Some(b) => b,
        None => {
            eprintln!(
                "error: the №956 delivery roster marker BEGIN is lost from {:?} — \
                 the roster is the machine source of the executed-programs fact",
                roster
            );
            std::process::exit(1);
        }
    };
    let rel_end = match text[begin..].find("№956 delivery roster END") {
        Some(e) => e,
        None => {
            eprintln!(
                "error: the №956 delivery roster marker END is lost from {:?} — \
                 the roster is the machine source of the executed-programs fact",
                roster
            );
            std::process::exit(1);
        }
    };
    let section = &text[begin..begin + rel_end];
    // The SAME counting rule as gen_metrics.py::_delivery_cells: the
    // `(` tuple openings at depth 1 (rustfmt may wrap the fields, the
    // opening line form is stable).
    let cells = section.matches("\n    (\n").count();
    if cells == 0 {
        eprintln!(
            "error: the №956 roster section carries ZERO cells — a lost roster \
             cannot silently read as an empty run"
        );
        std::process::exit(1);
    }
    let rotation = match text.find("pub const ROTATION_PASSES: usize = ") {
        Some(i) => {
            let rest = &text[i + "pub const ROTATION_PASSES: usize = ".len()..];
            match rest
                .split(';')
                .next()
                .and_then(|v| v.trim().parse::<usize>().ok())
            {
                Some(r) => r,
                None => {
                    eprintln!(
                        "error: ROTATION_PASSES does not parse in {:?} — the counter \
                         cannot answer without the declared rotation",
                        roster
                    );
                    std::process::exit(1);
                }
            }
        }
        None => {
            eprintln!(
                "error: ROTATION_PASSES is lost from {:?} — the counter cannot \
                 answer without the declared rotation",
                roster
            );
            std::process::exit(1);
        }
    };
    let programs = cells * (1 + rotation);
    println!(
        "taint-roster: roster={:?} begin_marker=yes end_marker=yes cells={cells} \
         rotation_passes={rotation} programs_per_run={programs}",
        roster.display()
    );
    println!(
        "the counter and the run must not diverge — the SAME number the №956 \
         executed test asserts and gen_metrics counts"
    );
}

/// №1067 (issue #2220): the `mlog skill` subcommands — the CLI face of
/// the skill registry (src/skills.rs). Every command runs in the host
/// seam and renders the record the SAME way the MCP `skill_find` /
/// `skill_install` tools do (one contract, three faces).
fn cmd_skill(cmd: SkillCmd) {
    match cmd {
        SkillCmd::Add { source } => match metalogos::skills::skill_add(&source, "cli") {
            Ok((record, store)) => {
                println!("skill: {}", record.name);
                println!("status: {}", record.status);
                println!("sha256: {}", record.sha256);
                match record.provenance.kind.as_str() {
                    "repo" => println!(
                        "provenance: repo {} @ {}",
                        record.provenance.origin,
                        record.provenance.commit.as_deref().unwrap_or("-")
                    ),
                    _ => println!("provenance: path {}", record.provenance.origin),
                }
                println!("store: {}", store.display());
                println!(
                    "the skill is PENDING — it enters no context until `mlog skill approve {} --actor <name>`",
                    record.name
                );
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        SkillCmd::Find { query } => match metalogos::skills::skill_find(&query) {
            Ok(records) => {
                if records.is_empty() {
                    println!("no skills match {:?}", query);
                } else {
                    for r in &records {
                        println!(
                            "{} [{}] {}",
                            r.name,
                            r.status,
                            if r.description.is_empty() {
                                "-"
                            } else {
                                &r.description
                            }
                        );
                        println!(
                            "  sha256 {} channel {} {}",
                            &r.sha256[..12],
                            r.channel,
                            match r.provenance.kind.as_str() {
                                "repo" => format!(
                                    "repo {} @ {}",
                                    r.provenance.origin,
                                    r.provenance.commit.as_deref().unwrap_or("-")
                                ),
                                _ => format!("path {}", r.provenance.origin),
                            }
                        );
                    }
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        SkillCmd::Approve { name, actor } => {
            match metalogos::skills::skill_approve(&name, &actor) {
                Ok((record, store)) => {
                    println!(
                        "approved: skill='{}' actor='{}' status={}",
                        record.name, actor, record.status
                    );
                    println!("store: {}", store.display());
                    println!("the decision is logged in the registry journal (append-only)");
                }
                Err(e) => {
                    eprintln!("error: {e}");
                    std::process::exit(1);
                }
            }
        }
        SkillCmd::List => match metalogos::skills::skill_find("") {
            Ok(records) => {
                if records.is_empty() {
                    println!("the registry is empty (install with `mlog skill add <path|repo>`)");
                } else {
                    for r in &records {
                        println!(
                            "{} [{}] {} sha256 {}",
                            r.name,
                            r.status,
                            r.channel,
                            &r.sha256[..12]
                        );
                    }
                }
            }
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
        SkillCmd::Rm { name } => match metalogos::skills::skill_remove(&name) {
            Ok(_) => println!("removed: {name} (the pack and the record; the journal entry stays)"),
            Err(e) => {
                eprintln!("error: {e}");
                std::process::exit(1);
            }
        },
    }
}

/// Read the file at `path` or exit 1 (the loader boundary: the argv
/// trust domain — the №475 rule the wave CLI already follows).
fn graph_read(file: &PathBuf, what: &str) -> String {
    match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot read the {} {:?}: {}", what, file, e);
            std::process::exit(1);
        }
    }
}

/// Write the result to `out` or stdout; exit 0.
fn graph_emit_or_print(text: &str, out: Option<&PathBuf>) {
    match out {
        Some(path) => {
            if let Err(e) = fs::write(path, text) {
                eprintln!("error: cannot write {:?}: {}", path, e);
                std::process::exit(1);
            }
            println!("written {}", path.display());
        }
        None => print!("{}", text),
    }
}

/// №1065 (issue #2215): `mlog graph compile|parse` — the thinnest of the
/// three surfaces (the CLI reads the documents the USER named, runs the
/// same library the `graph_compile` builtin runs and prints. No runtime,
/// no interpreter. Exit 0 = done, 1 = the loud `[GRAPH_*]` refusal,
/// 2 = usage.
fn cmd_graph(cmd: GraphCmd) {
    let run = |text: String, f: fn(&str) -> Result<String, String>| match f(&text) {
        Ok(out) => out,
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    };
    match cmd {
        GraphCmd::Compile { file, out } => {
            let text = graph_read(&file, "machine-graph-v1 document");
            let generated = run(text, metalogos::graph_compile::graph_compile_text);
            graph_emit_or_print(&generated, out.as_ref());
        }
        GraphCmd::Parse { file, out } => {
            let text = graph_read(&file, ".mlog source");
            let rebuilt = run(text, metalogos::graph_compile::graph_parse_text);
            graph_emit_or_print(&(rebuilt + "\n"), out.as_ref());
        }
    }
}

/// №1063 (issue #2213, ADR-0235): `mlog wave plan|report <tickets.json>`.
/// The thinnest of the three surfaces: the CLI reads the ticket document
/// the USER named (the argv trust domain — the №475 loader boundary),
/// runs the same library the builtins run and prints. No runtime, no
/// interpreter. Exit 0 = planned, 1 = refusal (the loud `[WAVE_*]`
/// reason), 2 = usage, 3 = planned, but the wave is PAUSED.
fn cmd_wave(cmd: WaveCmd) {
    match cmd {
        WaveCmd::Plan {
            file,
            attempt,
            out,
            json,
        } => {
            // A recorded attempt changes the document: it must land
            // somewhere the next call can read, or it is silently lost.
            if attempt.is_some() && out.is_none() && !json {
                eprintln!(
                    "error: --attempt changes the ticket document — name where the updated carrier goes: --out <file> (or --json; the plan carries `tickets`)"
                );
                std::process::exit(2);
            }
            let plan = wave_plan_of(&file, attempt.as_deref());
            if json {
                // No fallback value: a plan that does not serialize is a
                // loud failure, never a plausible-looking stand-in.
                match serde_json::to_string(&plan) {
                    Ok(text) => println!("{}", text),
                    Err(e) => {
                        eprintln!("error: the plan does not serialize: {}", e);
                        std::process::exit(1);
                    }
                }
            } else {
                print!("{}", plan.summary());
            }
            wave_write_carrier(&plan, out.as_ref());
            wave_exit(&plan);
        }
        WaveCmd::Report {
            file,
            attempt,
            out,
            name,
        } => {
            if attempt.is_some() && out.is_none() {
                eprintln!(
                    "error: --attempt changes the ticket document — name where the updated carrier goes: --out <file>"
                );
                std::process::exit(2);
            }
            let plan = wave_plan_of(&file, attempt.as_deref());
            print!("{}", metalogos::waves::render_markdown(&plan, &name));
            wave_write_carrier(&plan, out.as_ref());
            wave_exit(&plan);
        }
    }
}

/// Read the document, record the optional attempt, plan — or exit 1 with
/// the loud reason. The order is the builtin's: a document that does not
/// parse refuses before the event is judged.
fn wave_plan_of(file: &PathBuf, attempt: Option<&str>) -> metalogos::waves::WavePlan {
    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };
    let run = || -> Result<metalogos::waves::WavePlan, String> {
        let document = metalogos::waves::WaveDocument::from_json_str(&text)?;
        let event = match attempt {
            Some(raw) => {
                let value: serde_json::Value = serde_json::from_str(raw).map_err(|e| {
                    metalogos::interpreter::values::coded_error(
                        metalogos::interpreter::values::CODE_WAVE_CONTRACT,
                        format!("--attempt is not JSON: {}", e),
                    )
                })?;
                Some(metalogos::waves::WaveAttempt::from_json_value(&value)?)
            }
            None => None,
        };
        document.plan_with_attempt(event.as_ref())
    };
    match run() {
        Ok(plan) => plan,
        Err(reason) => {
            eprintln!("error: {}", reason);
            std::process::exit(1);
        }
    }
}

/// `--out`: the updated ticket document — the state carrier the next
/// call reads. Written only after the plan succeeded.
fn wave_write_carrier(plan: &metalogos::waves::WavePlan, out: Option<&PathBuf>) {
    if let Some(path) = out {
        // A carrier that does not serialize is NOT written: the stand-in
        // here would be an EMPTY wave over the user's document.
        let mut text = match serde_json::to_string_pretty(&plan.tickets) {
            Ok(text) => text,
            Err(e) => {
                eprintln!("error: the ticket document does not serialize: {}", e);
                std::process::exit(1);
            }
        };
        text.push('\n');
        if let Err(e) = fs::write(path, text) {
            eprintln!("error: cannot write {:?}: {}", path, e);
            std::process::exit(1);
        }
    }
}

/// The paused wave is its own exit code: the plan succeeded, but what
/// the wave waits for now is the owner's decision.
fn wave_exit(plan: &metalogos::waves::WavePlan) {
    if plan.verdict == metalogos::waves::VERDICT_PAUSED {
        std::process::exit(3);
    }
}

/// `mlog health [url]` (№511) — the liveness probe WITHOUT curl: the
/// container HEALTHCHECK command. GETs the built-in `/health` route
/// (200 "ok", no side effects) and exits 0 on 200, 1 on anything else
/// (loud one-line reason on stderr). The URL ladder: the argument →
/// `METALOGOS_HEALTH_URL` → `http://127.0.0.1:8080/health` (the shipped
/// example program's port). A 5s timeout — a probe must fail fast, not
/// hang the orchestrator.
#[cfg(feature = "server")]
fn cmd_health(url: Option<&str>) {
    let target = url
        .map(|s| s.to_string())
        .or_else(|| std::env::var("METALOGOS_HEALTH_URL").ok())
        .unwrap_or_else(|| "http://127.0.0.1:8080/health".to_string());

    let client = match reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(5))
        .connect_timeout(std::time::Duration::from_secs(3))
        .build()
    {
        Ok(c) => c,
        Err(e) => {
            eprintln!("[health] client build failed: {}", e);
            std::process::exit(1);
        }
    };

    match client.get(&target).send() {
        Ok(resp) if resp.status().as_u16() == 200 => {
            println!("ok");
        }
        Ok(resp) => {
            eprintln!(
                "[health] {}: status {} (expected 200)",
                target,
                resp.status()
            );
            std::process::exit(1);
        }
        Err(e) => {
            eprintln!("[health] {}: unreachable: {}", target, e);
            std::process::exit(1);
        }
    }
}

// ── №1175 (issue #2496, волна W-I, ADR-0248 §2.4): `mlog sema policy` ─
// the NATIVE evaluator of the refusal-policy FORMAT v1
// (docs/spec/refusal-policy.md, №1174) — the second live consumption
// surface of the Portable Refusal Algebra next to the wasm facade
// (№855). The kernel is CALLED, never re-implemented: the same
// `metalogos::refusal_algebra` SSOT (№854) the facade compiles verbatim
// through the `#[path]` seam. The document is validated BEFORE the
// evaluation (the fail-closed table, ADR-0248 §2.5): a malformed input
// refuses LOUDLY with the verdict class `error` and the violated norm's
// SPEC SECTION — the silent pass the v1 contract closes. The report is
// the CANONICAL form (ADR-0248 §2.2 — the JCS discipline, RFC 8785:
// sorted object keys, no insignificant whitespace; serde_json's default
// object map sorts, `to_string` is compact) — the cross-consumer
// byte-identity oracle of №1176/№1178.

#[derive(clap::Subcommand, Debug)]
enum SemaCmd {
    /// Evaluate a refusal-policy FILE through the SAME Portable Refusal
    /// Algebra kernel (src/refusal_algebra.rs, №854 — called, never
    /// re-implemented) — the native evaluator of
    /// docs/spec/refusal-policy.md v0.1 (ADR-0248 §2.4). Exit 0 = every
    /// row ok, 1 = refusal (a malformed input or an expect mismatch —
    /// the fail-closed table names the violated norm's SPEC SECTION),
    /// 2 = usage.
    Policy {
        /// Path to the refusal-policy JSON file (format v1)
        file: PathBuf,
        /// Print ONLY the canonical report JSON on stdout (the
        /// cross-consumer byte-identity artifact of №1176/№1178)
        #[arg(long)]
        json: bool,
    },
    /// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): the READ-ONLY
    /// address of the C6 semantic-types machinery's verdict — parses
    /// the file's declarations and answers the stage-1 type-warnings
    /// list (the SEMA_EXTERNAL machinery's own analyzer, called — never
    /// re-implemented, never re-judged: the surface reads the verdict,
    /// it does not change what the analyzer refuses). Exit 0 = the
    /// verdict is answered (clean or warned — the warnings are the
    /// verdict, not an error of this surface); 1 = the loud refusal (an
    /// unreadable file, a parse error named) — never a silent pass.
    Types {
        /// Path to the .mlog source file
        file: PathBuf,
    },
}

fn cmd_sema(cmd: SemaCmd) {
    match cmd {
        SemaCmd::Policy { file, json } => cmd_sema_policy(&file, json),
        SemaCmd::Types { file } => cmd_sema_types(&file),
    }
}

/// №1187 (issue #2529, волна W-AK, ADR-0250 §2.2): `mlog sema types
/// <file>` — the C6 user surface. Parses the file through the SAME
/// parser the check path uses (`metalogos::parser::parse`) and answers
/// the stage-1 semantic-type warnings through the SAME analyzer entry
/// (`metalogos::semantic_types::stage1_warnings`). READ-ONLY: no
/// state, no policy, no floor is touched — the surface reads the
/// verdict and answers it. A parse error refuses loudly (the parse
/// error is the analyzer's own verdict, named).
fn cmd_sema_types(file: &PathBuf) {
    let source = match std::fs::read_to_string(file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };
    let declarations = match metalogos::parser::parse(&source) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: parse error: {}", e);
            std::process::exit(1);
        }
    };
    let warnings: Vec<String> = metalogos::semantic_types::stage1_warnings(&declarations)
        .into_iter()
        .map(|w| w.message)
        .collect();
    println!(
        "sema-types: {} stage-1 warnings over {} declarations",
        warnings.len(),
        declarations.len()
    );
    for w in &warnings {
        println!("  warning: {}", w);
    }
    if warnings.is_empty() {
        println!("sema-types: clean — the stage-1 inference answers no warnings");
    }
}

/// The PURE seam (also the unit-test surface): policy bytes in →
/// `Ok((canonical report JSON, all_rows_ok))` or the loud refusal naming
/// the violated norm's spec section. The closed vocabularies and the
/// kernel semantics are the ones of docs/spec/refusal-policy.md v0.1 —
/// `join` folds the MORE severe cause, `meet` the LESS severe,
/// `verdict` is the plain fold, an EMPTY reasons list is `allow` (the
/// №855 facade contract verbatim, `refusal-wasm/src/lib.rs`).
fn sema_policy_eval(bytes: &[u8]) -> Result<(String, bool), String> {
    use metalogos::refusal_algebra::{join, meet, Reason};

    const SPEC_DOC: &str = "§The policy document (format v1)";
    const SPEC_VOCAB: &str = "§The policy document (format v1) — the frozen vocabulary";

    let value: serde_json::Value = serde_json::from_slice(bytes)
        .map_err(|e| format!("{SPEC_DOC}: the policy document is not parseable JSON ({e})"))?;
    let obj = value
        .as_object()
        .ok_or_else(|| format!("{SPEC_DOC}: the policy document must be a JSON object"))?;
    let mut keys = obj.keys();
    match keys.next() {
        Some(k) if k == "requests" && keys.next().is_none() => {}
        _ => {
            return Err(format!(
                "{SPEC_DOC}: the document carries no `requests` array or a \
                 top-level field beyond it"
            ))
        }
    }
    let requests = obj["requests"]
        .as_array()
        .ok_or_else(|| format!("{SPEC_DOC}: `requests` is missing or is not an array"))?;
    if requests.is_empty() {
        return Err(format!(
            "{SPEC_DOC}: the policy carries no requests (the №856 consumer \
             refuses the empty document)"
        ));
    }
    let mut rows: Vec<serde_json::Value> = Vec::with_capacity(requests.len());
    let mut deny_codes: Vec<Reason> = Vec::new();
    for req in requests {
        let robj = req
            .as_object()
            .ok_or_else(|| format!("{SPEC_DOC}: a request is not a JSON object"))?;
        for key in robj.keys() {
            if !matches!(
                key.as_str(),
                "name" | "op" | "reasons" | "expect" | "expect_code"
            ) {
                return Err(format!(
                    "{SPEC_DOC}: a request carries a key beyond the closed five ({key})"
                ));
            }
        }
        let op = robj
            .get("op")
            .and_then(|v| v.as_str())
            .ok_or_else(|| format!("{SPEC_DOC}: a request is missing the `op` string"))?;
        if !matches!(op, "join" | "meet" | "verdict") {
            return Err(format!(
                "{SPEC_DOC}: the op `{op}` is outside the closed join|meet|verdict set"
            ));
        }
        let name = match robj.get("name") {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => match v.as_str() {
                Some(s) => Some(s.to_string()),
                None => return Err(format!("{SPEC_DOC}: the `name` must be a string")),
            },
        };
        let reasons_json = robj
            .get("reasons")
            .and_then(|v| v.as_array())
            .ok_or_else(|| format!("{SPEC_DOC}: a request is missing the `reasons` array"))?;
        let mut reasons: Vec<Reason> = Vec::with_capacity(reasons_json.len());
        for word in reasons_json {
            let s = word
                .as_str()
                .ok_or_else(|| format!("{SPEC_VOCAB}: a reasons entry is not a string"))?;
            let parsed = Reason::parse(s).ok_or_else(|| {
                format!(
                    "{SPEC_VOCAB}: `{s}` is outside the frozen 14-word vocabulary \
                     (№392 — no new codes, ADR-0204 §6)"
                )
            })?;
            reasons.push(parsed);
        }
        let expect = match robj.get("expect") {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => {
                let s = v
                    .as_str()
                    .ok_or_else(|| format!("{SPEC_DOC}: the `expect` must be a string"))?;
                if !matches!(s, "deny" | "allow" | "error") {
                    return Err(format!(
                        "{SPEC_DOC}: the expect `{s}` is outside the closed \
                         deny|allow|error set"
                    ));
                }
                Some(s.to_string())
            }
        };
        let expect_code = match robj.get("expect_code") {
            None | Some(serde_json::Value::Null) => None,
            Some(v) => {
                let s = v
                    .as_str()
                    .ok_or_else(|| format!("{SPEC_DOC}: the `expect_code` must be a string"))?;
                Reason::parse(s).ok_or_else(|| {
                    format!(
                        "{SPEC_VOCAB}: the expect_code `{s}` is outside the \
                         frozen 14-word vocabulary"
                    )
                })?;
                Some(s.to_string())
            }
        };
        // The kernel semantics (the №855 facade contract verbatim): the
        // fold over the asserted causes; an empty list is `allow`.
        let verdict: &str;
        let code: Option<String>;
        match reasons.first() {
            None => {
                verdict = "allow";
                code = None;
            }
            Some(first) => {
                let folded = reasons[1..].iter().fold(*first, |acc, r| {
                    if op == "meet" {
                        meet(acc, *r)
                    } else {
                        join(acc, *r)
                    }
                });
                verdict = "deny";
                code = Some(folded.word().to_string());
            }
        }
        let mut ok = true;
        if let Some(exp) = &expect {
            if exp != verdict {
                ok = false;
            }
        }
        if let Some(exp_code) = &expect_code {
            if Some(exp_code.as_str()) != code.as_deref() {
                ok = false;
            }
        }
        if verdict == "deny" {
            if let Some(c) = &code {
                deny_codes.push(Reason::parse(c).expect("the folded code is a frozen word"));
            }
        }
        let name = name.unwrap_or_else(|| {
            format!(
                "{}({})",
                op,
                reasons
                    .iter()
                    .copied()
                    .map(Reason::word)
                    .collect::<Vec<_>>()
                    .join(",")
            )
        });
        rows.push(serde_json::json!({
            "code": code,
            "expect": expect,
            "expect_code": expect_code,
            "name": name,
            "ok": ok,
            "op": op,
            "reasons": reasons.iter().copied().map(Reason::word).collect::<Vec<_>>(),
            "verdict": verdict,
        }));
    }
    let (aggregate_verdict, aggregate_code): (&str, Option<String>) = if deny_codes.is_empty() {
        ("allow", None)
    } else {
        // The aggregate code is the ALGEBRA's join over the deny causes —
        // never a local ranking in the consumer (the №856 discipline).
        let joined = deny_codes
            .into_iter()
            .reduce(join)
            .expect("the deny list is non-empty");
        ("deny", Some(joined.word().to_string()))
    };
    let report = serde_json::json!({
        "aggregate": {"code": aggregate_code, "verdict": aggregate_verdict},
        "format": "refusal-policy-v1",
        "rows": rows,
    });
    let all_ok = rows
        .iter()
        .all(|r| r["ok"] == serde_json::Value::Bool(true));
    Ok((report.to_string(), all_ok))
}

fn cmd_sema_policy(file: &PathBuf, json: bool) {
    let bytes = match fs::read(file) {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: the policy file {file:?} is not readable: {e}");
            std::process::exit(1);
        }
    };
    match sema_policy_eval(&bytes) {
        Err(refusal) => {
            eprintln!("error: {refusal}");
            std::process::exit(1);
        }
        Ok((report, all_ok)) => {
            if json {
                // The machine mode: ONLY the canonical report on stdout —
                // the byte-identity oracle of №1176/№1178.
                println!("{report}");
            } else {
                // The human mode: the per-row lines (the consume.mjs
                // form) + the aggregate, then the canonical report.
                let value: serde_json::Value =
                    serde_json::from_str(&report).expect("the canonical report re-parses");
                for row in value["rows"].as_array().expect("rows is an array") {
                    let name = row["name"].as_str().unwrap_or_default();
                    let verdict = row["verdict"].as_str().unwrap_or_default();
                    let code = row["code"].as_str().unwrap_or_default();
                    let mark = if row["ok"] == serde_json::Value::Bool(true) {
                        "ok"
                    } else {
                        "MISMATCH"
                    };
                    if code.is_empty() {
                        println!("policy {mark}: {name} -> {verdict}");
                    } else {
                        println!("policy {mark}: {name} -> {verdict} ({code})");
                    }
                }
                let agg_verdict = value["aggregate"]["verdict"].as_str().unwrap_or_default();
                let agg_code = value["aggregate"]["code"].as_str().unwrap_or_default();
                if agg_code.is_empty() {
                    println!("policy aggregate: {agg_verdict}");
                } else {
                    println!("policy aggregate: {agg_verdict} ({agg_code})");
                }
                println!("{report}");
            }
            if all_ok {
                std::process::exit(0);
            }
            eprintln!(
                "error: the expect contract failed on at least one row \
                 (ADR-0248 §2.3 — the loud refusal of the step)"
            );
            std::process::exit(1);
        }
    }
}

/// `mlog ledger verify|archive` — the external Action Ledger verifier
/// (Naryad #393, ADR-0167 §3.6). No runtime: reads the file, checks the
/// chain, prints a loud verdict.
fn cmd_ledger(cmd: LedgerCmd) {
    match cmd {
        LedgerCmd::Verify {
            file,
            expect_head,
            expect_key,
            json,
        } => {
            if json {
                // №415: the machine-readable structural verdict — the
                // external verifier's parseable surface (same checks, same
                // exit-code contract as the human line).
                let verdict = metalogos::ledger::ledger_verify(
                    metalogos::ledger::LedgerVerifySource::File(&file),
                    expect_head.as_deref(),
                    expect_key.as_deref(),
                );
                println!(
                    "{}",
                    serde_json::to_string(&verdict)
                        .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                );
                if !verdict.ok {
                    std::process::exit(1);
                }
            } else {
                match metalogos::ledger::verify_file(
                    &file,
                    expect_head.as_deref(),
                    expect_key.as_deref(),
                ) {
                    Ok(report) => {
                        println!(
                            "VALID: {} records, head {} ({} distinct key(s), anchored start: {}) — schema v{}",
                            report.records,
                            report.head_hash,
                            report.distinct_keys,
                            report.anchored_start,
                            report.schema_version,
                        );
                    }
                    Err(e) => {
                        eprintln!("INVALID: {}", e);
                        std::process::exit(1);
                    }
                }
            }
        }
        LedgerCmd::Archive { file, out, at } => {
            match metalogos::ledger::archive_file(&file, &out, at) {
                Ok(report) => {
                    println!(
                        "ARCHIVED: {} records anchored at snapshot seq {} (head {}) → {}",
                        report.records,
                        at,
                        report.head_hash,
                        out.display(),
                    );
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
        LedgerCmd::IncidentReport {
            file,
            out,
            anchor_head,
            anchor_key,
            json,
        } => cmd_ledger_incident_report(file, out, anchor_head, anchor_key, json),
        LedgerCmd::IncidentVerify { report, json } => cmd_ledger_incident_verify(report, json),
    }
}

/// №1164 (the red-team pass finding F2): the consumer surface of the
/// digest-pin recheck (ADR-0246 §2.3) — the ONE library routine
/// `verify_incident_report` recomputes the pin over the QUOTED parts
/// and structurally re-verifies the quoted chain. Exit 0 = the pin
/// holds; 1 = the loud reason (tampered or malformed); 2 = usage.
fn cmd_ledger_incident_verify(report: PathBuf, json: bool) {
    let content = match std::fs::read_to_string(&report) {
        Ok(c) => c,
        Err(e) => {
            if json {
                println!(
                    "{{\"ok\":false,\"fault\":\"cannot read the report {}: {}\"}}",
                    report.display(),
                    e
                );
            } else {
                eprintln!("error: cannot read the report {}: {}", report.display(), e);
            }
            std::process::exit(1);
        }
    };
    match metalogos::incident_report::verify_incident_report(&content) {
        Ok(()) => {
            if json {
                println!("{{\"ok\":true}}");
            } else {
                println!(
                    "PIN OK: the digest pin matches the quoted parts and the quoted chain verifies — {}",
                    report.display()
                );
            }
        }
        Err(e) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(
                        &metalogos::incident_report::IncidentReportVerdict::from_fault(&e)
                    )
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                );
            } else {
                eprintln!("TAMPERED: {}", e);
            }
            std::process::exit(1);
        }
    }
}

/// №1164 (issue #2470): the OFFLINE incident-report producer over an
/// exported chain file — the structural verification (the №415 verdict)
/// runs FIRST, then the assembly (the ONE library routine the builtin
/// shares — ADR-0246 §2.4). Exit 0 = built, 1 = fault, 2 = usage.
fn cmd_ledger_incident_report(
    file: PathBuf,
    out: PathBuf,
    anchor_head: Option<String>,
    anchor_key: Option<String>,
    json: bool,
) {
    let chain =
        match std::fs::read_to_string(&file) {
            Ok(c) => c,
            Err(e) => {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string(
                            &metalogos::incident_report::IncidentReportVerdict::from_fault(
                                &format!("cannot read the chain {}: {}", file.display(), e)
                            )
                        )
                        .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                    );
                } else {
                    eprintln!("error: cannot read the chain {}: {}", file.display(), e);
                }
                std::process::exit(1);
            }
        };
    match metalogos::incident_report::build_incident_report(
        &chain,
        anchor_head.as_deref(),
        anchor_key.as_deref(),
    ) {
        Ok(report) => {
            if let Err(e) = std::fs::write(&out, report.report.as_bytes()) {
                if json {
                    println!(
                        "{}",
                        serde_json::to_string(
                            &metalogos::incident_report::IncidentReportVerdict::from_fault(
                                &format!("cannot write the report {}: {}", out.display(), e)
                            )
                        )
                        .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                    );
                } else {
                    eprintln!("error: cannot write the report {}: {}", out.display(), e);
                }
                std::process::exit(1);
            }
            if json {
                println!(
                    "{}",
                    serde_json::to_string(
                        &metalogos::incident_report::IncidentReportVerdict::from_ok(&report)
                    )
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                );
            } else {
                println!(
                    "REPORT: {} records, {} trace row(s), head {} (key {}) — digest {} → {}",
                    report.records,
                    report.traces,
                    report.head_hash,
                    report.key_id,
                    report.report_digest,
                    out.display(),
                );
            }
        }
        Err(e) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(
                        &metalogos::incident_report::IncidentReportVerdict::from_fault(&e)
                    )
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                );
            } else {
                eprintln!("FAULT: {}", e);
            }
            std::process::exit(1);
        }
    }
}

/// №1169 (issue #2481, волна W-H, ADR-0247 §2.4): the audit-evidence
/// dispatch — the OFFLINE producer and the CONSUMER recheck share the
/// ONE library routine (`metalogos::audit_evidence` — the surfaces
/// cannot drift apart byte-wise).
fn cmd_audit_evidence(cmd: EvidenceCmd) {
    match cmd {
        EvidenceCmd::Build { out, json } => cmd_audit_evidence_build(out, json),
        EvidenceCmd::Verify { package, json } => cmd_audit_evidence_verify(package, json),
    }
}

/// The audit-evidence fault path (the №415 posture: the machine verdict
/// carries the SAME facts the human line prints).
fn audit_evidence_fault(msg: &str, json: bool) -> ! {
    if json {
        println!(
            "{}",
            serde_json::to_string(
                &metalogos::audit_evidence::AuditEvidenceVerdict::from_fault(msg)
            )
            .unwrap_or_else(|_| "{\"ok\":false}".to_string())
        );
    } else {
        eprintln!("FAULT: {msg}");
    }
    std::process::exit(1);
}

/// №1169: `mlog audit evidence build --out <path> [--json]` — the
/// OFFLINE builder over the live tree (ADR-0247 §2.4; the №415/№1164
/// precedent). The snapshot anchor resolves from `git rev-parse HEAD`
/// FIRST (an unanchored package refuses BEFORE the assembly), the
/// machine facts are quoted VERBATIM from their own SSOTs, the evidence
/// index is the fixed selection + the red-team series (sorted), the
/// digest pin closes the assembly. The optional companion ed25519
/// bundle rides `METALOGOS_ATTEST_KEY`: unset = the honest unsigned
/// marking, malformed = the loud refusal (the №1134 posture).
fn cmd_audit_evidence_build(out: PathBuf, json: bool) {
    use metalogos::audit_evidence::{self, INDEX_FIXED};
    let cwd = std::env::current_dir().unwrap_or_default();
    let sha = match std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
    {
        Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).trim().to_string(),
        _ => audit_evidence_fault(
            &format!(
                "audit evidence: the snapshot anchor does not resolve — git rev-parse \
                 HEAD failed in {:?}; run the build from the Metalogos tree checkout \
                 (an unanchored package is not evidence — SINK_CLEARANCE, fail-closed, \
                 ADR-0247 §2.3)",
                cwd
            ),
            json,
        ),
    };
    let version = env!("CARGO_PKG_VERSION").to_string();
    let grammar_rev = metalogos::GRAMMAR_REV.to_string();
    // The anchor and the SSOTs come from the SAME tree root (the №1170
    // red-team round F1): git discovery walks UP the directory tree — a
    // tree without a repo of its own would silently anchor to an
    // ANCESTOR repository's HEAD; the build refuses unless the cwd IS
    // the git toplevel (the №1172 drill builds at the root — the
    // canonical form).
    let toplevel = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| std::path::PathBuf::from(String::from_utf8_lossy(&o.stdout).trim()))
        .and_then(|p| std::fs::canonicalize(p).ok());
    let cwd_canonical = std::fs::canonicalize(&cwd).ok();
    if toplevel.as_ref() != cwd_canonical.as_ref() {
        audit_evidence_fault(
            &format!(
                "audit evidence: the snapshot anchor does not describe THIS tree — \
                 git resolved the repo root to {:?} while the build runs in {:?}; the \
                 anchor and the SSOTs must come from the SAME root — run the build \
                 at the checkout root (the walk-up anchor is a foreign anchor; \
                 SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)",
                toplevel, cwd
            ),
            json,
        );
    }
    let metrics_ssot = match fs::read_to_string("docs/metrics.md") {
        Ok(s) => s,
        Err(e) => audit_evidence_fault(
            &format!(
                "audit evidence: cannot read the metrics SSOT docs/metrics.md from \
                 {:?}: {} (the machine facts are quoted VERBATIM — no SSOT, no \
                 package; SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)",
                cwd, e
            ),
            json,
        ),
    };
    let property_ssot = match fs::read_to_string("conformance/property/README.md") {
        Ok(s) => s,
        Err(e) => audit_evidence_fault(
            &format!(
                "audit evidence: cannot read the property-set floor SSOT \
                 conformance/property/README.md from {:?}: {} (SINK_CLEARANCE, \
                 fail-closed, ADR-0247 §2.3)",
                cwd, e
            ),
            json,
        ),
    };
    // The evidence index (part 3): the fixed selection + the red-team
    // series (the docs/audits entries named red-team-*, sorted — the
    // read_dir order never rides the artifact). Every entry must exist
    // (an index pointing at nothing is a lie — ADR-0247 §2.3).
    let mut index: Vec<String> = Vec::new();
    for fixed in INDEX_FIXED {
        if !fs::exists(fixed).unwrap_or(false) {
            audit_evidence_fault(
                &format!(
                    "audit evidence: the evidence-index entry «{}» is MISSING from \
                     the tree — an index pointing at nothing is a lie (SINK_CLEARANCE, \
                     fail-closed, ADR-0247 §2.3)",
                    fixed
                ),
                json,
            );
        }
        index.push(fixed.to_string());
    }
    let mut series: Vec<String> = match fs::read_dir("docs/audits") {
        Ok(rd) => rd
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .filter(|n| n.starts_with("red-team-"))
            .map(|n| format!("docs/audits/{n}"))
            .collect(),
        Err(e) => audit_evidence_fault(
            &format!(
                "audit evidence: cannot enumerate the red-team series under \
                 docs/audits in {:?}: {} (SINK_CLEARANCE, fail-closed, ADR-0247 §2.3)",
                cwd, e
            ),
            json,
        ),
    };
    series.sort();
    if series.is_empty() {
        audit_evidence_fault(
            "audit evidence: the red-team series is EMPTY under docs/audits — the \
             RFP scope carries it, an index without it is a lie (SINK_CLEARANCE, \
             fail-closed, ADR-0247 §2.3)",
            json,
        );
    }
    index.extend(series);
    // The optional signature: the №1134 posture — unset is the HONEST
    // unsigned marking, a malformed key refuses loudly.
    let seed_hex = std::env::var("METALOGOS_ATTEST_KEY").unwrap_or_default();
    let trimmed = seed_hex.trim();
    let seed: Option<[u8; 32]> = if trimmed.is_empty() {
        None
    } else {
        match hex::decode(trimmed) {
            Ok(raw) if raw.len() == 32 => Some(raw.try_into().expect("32 bytes")),
            Ok(raw) => audit_evidence_fault(
                &format!(
                    "audit evidence: METALOGOS_ATTEST_KEY must carry exactly 32 bytes \
                     (64 hex chars), got {} bytes (the №1134 posture — malformed is a \
                     loud refusal, never a silent fallback)",
                    raw.len()
                ),
                json,
            ),
            Err(e) => audit_evidence_fault(
                &format!(
                    "audit evidence: METALOGOS_ATTEST_KEY is not hex: {} (the №1134 \
                     posture — malformed is a loud refusal, never a silent fallback)",
                    e
                ),
                json,
            ),
        }
    };
    let signed = seed.is_some();
    let probe = |p: &str| fs::exists(p).unwrap_or(false);
    let package = match audit_evidence::build_package(
        &sha,
        &version,
        &grammar_rev,
        &metrics_ssot,
        &property_ssot,
        &index,
        &probe,
        signed,
    ) {
        Ok(p) => p,
        Err(e) => audit_evidence_fault(&e, json),
    };
    if let Err(e) = fs::write(&out, package.package.as_bytes()) {
        audit_evidence_fault(
            &format!(
                "audit evidence: cannot write the package {}: {}",
                out.display(),
                e
            ),
            json,
        );
    }
    let mut bundle_note = String::new();
    if let Some(seed) = seed {
        let bundle_path = format!("{}.audit-evidence-bundle.json", out.display());
        match audit_evidence::evidence_bundle(&package.package_digest, &seed) {
            Ok((bundle_text, bundle_digest)) => {
                if let Err(e) = fs::write(&bundle_path, bundle_text.as_bytes()) {
                    audit_evidence_fault(
                        &format!(
                            "audit evidence: cannot write the companion bundle {}: {}",
                            bundle_path, e
                        ),
                        json,
                    );
                }
                bundle_note = format!(" — bundle: {bundle_path} (digest {bundle_digest})");
            }
            Err(e) => audit_evidence_fault(&e, json),
        }
    }
    if json {
        println!(
            "{}",
            serde_json::to_string(&audit_evidence::AuditEvidenceVerdict::from_ok(&package))
                .unwrap_or_else(|_| "{\"ok\":false}".to_string())
        );
    } else {
        println!(
            "EVIDENCE PACKAGE: {} fact row(s), {} index entries, anchor {} (v{}, grammar {}) — digest {} → {}{}",
            package.facts.len(),
            package.index.len(),
            &package.commit_sha[..8.min(package.commit_sha.len())],
            package.version,
            package.grammar_rev,
            package.package_digest,
            out.display(),
            bundle_note,
        );
    }
}

/// №1169: `mlog audit evidence verify <package> [--json]` — the CONSUMER
/// recheck (the №1164 F2 lesson; ADR-0247 §2.3: the pin is checked, not
/// assumed). Exit 0 = the pin holds, 1 = the loud reason, 2 = usage.
fn cmd_audit_evidence_verify(package: PathBuf, json: bool) {
    let text = match fs::read_to_string(&package) {
        Ok(t) => t,
        Err(e) => audit_evidence_fault(
            &format!(
                "audit evidence: cannot read the package {}: {}",
                package.display(),
                e
            ),
            json,
        ),
    };
    match metalogos::audit_evidence::verify_package(&text) {
        Ok(p) => {
            if json {
                println!(
                    "{}",
                    serde_json::to_string(
                        &metalogos::audit_evidence::AuditEvidenceVerdict::from_ok(&p)
                    )
                    .unwrap_or_else(|_| "{\"ok\":false}".to_string())
                );
            } else {
                println!(
                    "VERIFY OK: the pin {} holds — anchor {} (v{}, grammar {}), {} fact row(s), {} index entries, {} repro commands",
                    p.package_digest,
                    &p.commit_sha[..8.min(p.commit_sha.len())],
                    p.version,
                    p.grammar_rev,
                    p.facts.len(),
                    p.index.len(),
                    p.repro.len(),
                );
            }
        }
        Err(e) => audit_evidence_fault(&e, json),
    }
}

/// №825 (ADR-0200): `mlog attest verify <file.mlog> [--model=Name]
/// [--allow-stale] [--json]` — the attestation CLI. Pure parse + SQLite
/// read: the program is NOT executed (the declarations only), the stored
/// weights BLOB is hashed in place. Exit 0 = provenance-consistent,
/// 1 = refusal (the loud reason, human or JSON).
fn cmd_attest(cmd: AttestCmd) {
    match cmd {
        // №1143: the compliance bundle lane — a separate layer, the RSI
        // Verify lane below is byte-untouched (the dedup guard of
        // ADR-0206 §5).
        AttestCmd::Bundle { command } => cmd_attest_bundle(command),
        AttestCmd::Verify {
            file,
            model,
            allow_stale,
            json,
        } => cmd_attest_verify(file, model, allow_stale, json),
    }
}

/// The RSI verify lane (№989 / ADR-0200 W4) — the body moved verbatim
/// under the new match arm; zero semantics change.
fn cmd_attest_verify(file: PathBuf, model: Option<String>, allow_stale: bool, json: bool) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    let declarations = match metalogos::parser::parse(&source) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: parse: {}", e);
            std::process::exit(1);
        }
    };

    // The declared reflex (Dense) models — the attestable surface.
    let mut reflex_decls: Vec<&metalogos::ast::ReflexDecl> = Vec::new();
    let mut learnables: Vec<&metalogos::ast::LearnablePatternDecl> = Vec::new();
    let mut persist_path: Option<String> = None;
    for decl in &declarations {
        match decl {
            metalogos::ast::Declaration::Reflex(r) => reflex_decls.push(r),
            metalogos::ast::Declaration::LearnablePattern(lp) => learnables.push(lp),
            metalogos::ast::Declaration::Memory(m) => {
                if let Some(p) = &m.persist {
                    persist_path = Some(p.clone());
                }
            }
            _ => {}
        }
    }

    if reflex_decls.is_empty() {
        eprintln!(
            "error: no `reflex` declaration in {:?} — nothing to attest",
            file
        );
        std::process::exit(1);
    }

    // Model selection: the flag wins; with exactly one declared reflex
    // block it is the honest default; several blocks without the flag —
    // fail-closed (never guess).
    let decl = match &model {
        Some(name) => reflex_decls
            .iter()
            .find(|r| &r.name == name)
            .ok_or_else(|| {
                format!(
                    "no `reflex {} {{ ... }}` block in {:?} (declared: {:?})",
                    name,
                    file,
                    reflex_decls
                        .iter()
                        .map(|r| r.name.as_str())
                        .collect::<Vec<_>>()
                )
            })
            .unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }),
        None if reflex_decls.len() == 1 => reflex_decls[0],
        None => {
            eprintln!(
                "error: {} reflex blocks declared — specify --model (fail-closed, no guessing)",
                reflex_decls.len()
            );
            std::process::exit(1);
        }
    };

    // The persist path: the same SQLite file `memory { persist: ... }`
    // configures — no certificate, no verdict.
    let Some(db_path) = &persist_path else {
        eprintln!(
            "error: no `memory {{ persist: \"...\" }}` in {:?} — the certificate lives in the program's SQLite file",
            file
        );
        std::process::exit(1);
    };

    // The canonical layer descriptors — the SAME form the runtime builds
    // from the live model (type name + running dims; the activation is
    // deliberately excluded, see nn::attest::layer_descriptors).
    let mut layers_desc: Vec<String> = Vec::new();
    let mut running = decl.input_dim;
    for spec in &decl.layers {
        match spec.args.first().and_then(|a| a.parse::<usize>().ok()) {
            Some(out) => {
                layers_desc.push(format!("{}({},{})", spec.name, running, out));
                running = out;
            }
            None => {
                eprintln!(
                    "error: layer '{}' in model '{}': the first argument must be the output dimension",
                    spec.name, decl.name
                );
                std::process::exit(1);
            }
        }
    }

    // The distilling pattern's spec facts (the CLI has no runtime state —
    // the examples lane is the DB's distill_samples when it exists).
    let spec = learnables
        .iter()
        .find(|lp| {
            lp.distill_to
                .as_ref()
                .map(|n| n == &decl.name)
                .unwrap_or(false)
        })
        .map(|lp| metalogos::nn::attest::AttestSpecInput {
            pattern_name: Some(lp.name.clone()),
            prompt: Some(lp.prompt.clone()),
            distill_after: Some(lp.distill_after),
            fallback_if: lp.fallback_if.as_ref().map(|(op, v)| {
                (
                    metalogos::builtins::attest::compare_op_word(op).to_string(),
                    *v,
                )
            }),
            min_accuracy: Some(lp.distill_min_accuracy.unwrap_or(0.85)),
            margin: Some(lp.distill_margin.unwrap_or(0.05)),
        })
        .unwrap_or_default();

    let canonical = metalogos::nn::attest::canonical_spec_from_parts(
        &decl.name,
        decl.input_dim,
        &decl.labels,
        decl.seed,
        &layers_desc,
        &spec,
    );
    let s_hash = metalogos::vision::provenance::sha256_hex(canonical.as_bytes());

    #[allow(clippy::disallowed_methods)]
    let conn = match rusqlite::Connection::open(db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: cannot open db '{}': {}", db_path, e);
            std::process::exit(1);
        }
    };

    let policy = metalogos::nn::attest::AttestPolicy {
        strict: false, // the CLI verifies; the strict gate is the load path
        allow_stale,
    };
    match metalogos::nn::attest::verify_from_db_only(&conn, &decl.name, &canonical, &s_hash, policy)
    {
        Ok(report) => {
            if json {
                println!(
                    "{}",
                    serde_json::json!({
                        "ok": report.ok,
                        "level": report.level,
                        "spec_hash": report.spec_hash,
                        "reason": report.reason,
                        "model": report.model,
                    })
                );
            } else {
                println!("model: {}", report.model);
                println!("ok: {}", report.ok);
                println!("level: {}", report.level);
                if !report.reason.is_empty() {
                    println!("reason: {}", report.reason);
                }
            }
            if !report.ok {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// №1143 (issue #2407, волна W-C — C1c): the compliance bundle CLI — the
/// IO layer over the pure `metalogos::attest_bundle` kernel. The build
/// reads the seed from METALOGOS_ATTEST_KEY (a 64-hex-char 32-byte
/// ed25519 seed; no key is a loud refusal, no fallback — the №1137 env
/// form) and attempts the RFC 3161 timestamp when
/// METALOGOS_ATTEST_TSA_URL is set (unset = the honest unsigned marking).
/// The verify runs the full third-party chain and prints the verdict;
/// exit 0 = valid, 1 = the loud refusal.
fn cmd_attest_bundle(command: BundleCmd) {
    match command {
        BundleCmd::Build {
            package,
            out,
            declaration_out,
            policy,
        } => {
            let package_text = match fs::read_to_string(&package) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: cannot read {:?}: {}", package, e);
                    std::process::exit(1);
                }
            };

            // The signing seed — the №1137 env form: no key = the loud
            // refusal, no fallback, no generated-on-the-fly key.
            let seed_hex = std::env::var("METALOGOS_ATTEST_KEY").unwrap_or_default();
            if seed_hex.trim().is_empty() {
                eprintln!(
                    "error: METALOGOS_ATTEST_KEY is not set — the signing seed is required (a 64-hex-char 32-byte ed25519 seed); the bundle is not built (fail-closed, no fallback)"
                );
                std::process::exit(1);
            }
            let seed_bytes: [u8; 32] = match hex::decode(seed_hex.trim()) {
                Ok(raw) if raw.len() == 32 => raw.try_into().expect("32 bytes"),
                Ok(raw) => {
                    eprintln!(
                        "error: METALOGOS_ATTEST_KEY must carry exactly 32 bytes (64 hex chars), got {}",
                        raw.len()
                    );
                    std::process::exit(1);
                }
                Err(e) => {
                    eprintln!("error: METALOGOS_ATTEST_KEY is not hex: {}", e);
                    std::process::exit(1);
                }
            };
            // The declaration is derived from the REAL package facts (the
            // digest-pinned template) — the pack's public API computes
            // them before the single bundle_payload build.
            let package_digest = match metalogos::compliance_pack::package_digest_of(&package_text)
            {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            };
            let rows_total = metalogos::compliance_pack::count_raw_rows(&package_text);
            let rows_live = metalogos::compliance_pack::count_live_rows(&package_text);
            let declaration_text =
                metalogos::attest_bundle::declaration_for(&package_digest, rows_total, rows_live);
            // №1161 (ADR-0245 §2.3): the ADDITIVE `policy_packs` section —
            // the sources resolve and load HERE (a bad pack refuses the
            // bundle build, fail-closed); omitted → the legacy payload.
            let pack_entries = match policy {
                Some(spec) => {
                    let sources = resolve_policy_sources(&spec);
                    Some(
                        metalogos::attest_bundle::policy_packs::build_entries(&sources)
                            .unwrap_or_else(|e| {
                                eprintln!("error: [attest bundle] {e}");
                                std::process::exit(1);
                            }),
                    )
                }
                None => None,
            };
            let parts = match &pack_entries {
                Some(entries) => metalogos::attest_bundle::bundle_payload_with_policy_packs(
                    &package_text,
                    &declaration_text,
                    entries,
                ),
                None => metalogos::attest_bundle::bundle_payload(&package_text, &declaration_text),
            }
            .unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                std::process::exit(1);
            });

            let (public_key_hex, signature_hex) =
                metalogos::attest_bundle::sign_canonical_with_seed(&parts.canonical, &seed_bytes);

            // The RFC 3161 timestamp: only when the TSA is configured. No
            // network in the kernel — this request is the CLI's act; an
            // unset URL is the honest unsigned marking (loud on stderr).
            let timestamp_block = match std::env::var("METALOGOS_ATTEST_TSA_URL") {
                Ok(url) if !url.trim().is_empty() => {
                    use sha2::Digest;
                    let hash = sha2::Sha256::digest(parts.canonical.as_bytes());
                    match attest_bundle_tsa_request(url.trim(), &hash.into()) {
                        Ok(token_base64) => {
                            println!(
                                "timestamp: RFC 3161 token acquired from {} ({} B)",
                                url.trim(),
                                token_base64.len()
                            );
                            serde_json::json!({
                                "mode": "rfc3161",
                                "tsa": url.trim(),
                                "token": token_base64,
                            })
                        }
                        Err(e) => {
                            eprintln!(
                                "warning: the RFC 3161 request to {} refused: {} — the bundle ships with the honest unsigned marking",
                                url.trim(),
                                e
                            );
                            serde_json::json!({
                                "mode": "unsigned",
                                "note": "the TSA request was configured and refused — see stderr",
                            })
                        }
                    }
                }
                _ => {
                    eprintln!(
                        "warning: METALOGOS_ATTEST_TSA_URL is not set — the bundle ships with the honest unsigned marking (no RFC 3161 timestamp)"
                    );
                    serde_json::json!({
                        "mode": "unsigned",
                        "note": "no TSA configured (METALOGOS_ATTEST_TSA_URL unset)",
                    })
                }
            };

            let document = match metalogos::attest_bundle::assemble_bundle(
                &parts.payload,
                &public_key_hex,
                &signature_hex,
                &timestamp_block,
            ) {
                Ok(d) => d,
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            };
            if let Err(e) = fs::write(&out, &document) {
                eprintln!("error: cannot write {:?}: {}", out, e);
                std::process::exit(1);
            }
            let declaration_path = declaration_out.unwrap_or_else(|| {
                out.with_file_name(
                    out.file_name()
                        .map(|n| format!("{}.declaration.md", n.to_string_lossy()))
                        .unwrap_or_else(|| "declaration.md".to_string()),
                )
            });
            if let Err(e) = fs::write(&declaration_path, &declaration_text) {
                eprintln!("error: cannot write {:?}: {}", declaration_path, e);
                std::process::exit(1);
            }
            // №1148 (волна W-D, ADR-0243 §2): the code-channel companion —
            // the provenance trailer block as `<out>.provenance.txt`
            // (spec v0.2 §Code trailers: the closed vocabulary; the fields
            // the artifact actually carries: AI-Policy — the evidence
            // package digest the bundle was built over, AI-Attestation —
            // the signed bundle digest). Additive: the bundle and the
            // declaration bytes are untouched (the digest-pinned surfaces
            // — the determinism job's diff stays the bundle only).
            let trailer_path = out.with_file_name(
                out.file_name()
                    .map(|n| format!("{}.provenance.txt", n.to_string_lossy()))
                    .unwrap_or_else(|| "provenance.txt".to_string()),
            );
            let trailer_text = metalogos::provenance::trailer_lines(
                None,
                None,
                None,
                Some(&parts.package_digest),
                Some(&parts.bundle_digest),
            )
            .unwrap_or_else(|e| {
                eprintln!("error: {}", e);
                std::process::exit(1);
            });
            if let Err(e) = fs::write(&trailer_path, trailer_text.as_bytes()) {
                eprintln!("error: cannot write {:?}: {}", trailer_path, e);
                std::process::exit(1);
            }
            println!(
                "bundle built: {} (package_digest {}, rows_total {}, rows_live {})",
                parts.bundle_digest, parts.package_digest, parts.rows_total, parts.rows_live
            );
            println!("declaration: {:?}", declaration_path);
            println!("trailers: {:?}", trailer_path);
        }
        BundleCmd::Verify {
            bundle,
            key,
            declaration,
            at,
        } => {
            let document_text = match fs::read_to_string(&bundle) {
                Ok(s) => s,
                Err(e) => {
                    eprintln!("error: cannot read {:?}: {}", bundle, e);
                    std::process::exit(1);
                }
            };
            let declaration_text = match &declaration {
                Some(path) => match fs::read_to_string(path) {
                    Ok(s) => Some(s),
                    Err(e) => {
                        eprintln!("error: cannot read {:?}: {}", path, e);
                        std::process::exit(1);
                    }
                },
                None => None,
            };
            let at_epoch = at.unwrap_or_else(|| {
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .map(|d| d.as_secs())
                    .unwrap_or(0)
            });
            match metalogos::attest_bundle::verify_bundle(
                &document_text,
                key.as_deref(),
                declaration_text.as_deref(),
                at_epoch,
            ) {
                Ok(verdict) => {
                    println!("bundle: VALID (exit 0)");
                    println!("  bundle_digest: {}", verdict.bundle_digest);
                    println!("  package_digest: {}", verdict.package_digest);
                    println!(
                        "  rows: {} total, {} live, {} covering the verification moment {}",
                        verdict.rows_total, verdict.rows_live, verdict.rows_covered_at, at_epoch
                    );
                    println!(
                        "  signature: ed25519 verified with {} ({})",
                        verdict.verified_with,
                        if key.is_some() {
                            "the THIRD-PARTY key"
                        } else {
                            "the embedded key"
                        }
                    );
                    println!("  timestamp: {}", verdict.timestamp_mode);
                    println!(
                        "  declaration: {}",
                        if verdict.declaration_checked {
                            "digest checked"
                        } else {
                            "NOT checked (no --declaration given)"
                        }
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("error: {}", e);
                    std::process::exit(1);
                }
            }
        }
    }
}

/// The RFC 3161 request over HTTP(S) — the CLI's act (the kernel stays
/// pure). The request is the DER TimeStampReq (Content-Type
/// application/timestamp-query); the reply must be
/// application/timestamp-reply (the DER TimeStampResp) — the token rides
/// the bundle verbatim after the loud status parse.
fn attest_bundle_tsa_request(tsa_url: &str, canonical_hash: &[u8; 32]) -> Result<String, String> {
    let request = metalogos::attest_bundle::timestamp::build_timestamp_request(canonical_hash);
    let client = reqwest::blocking::Client::builder()
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(|e| format!("the HTTP client refused: {e}"))?;
    let response = client
        .post(tsa_url)
        .header("Content-Type", "application/timestamp-query")
        .header("Accept", "application/timestamp-reply")
        .body(request)
        .send()
        .map_err(|e| format!("the TSA request failed: {e}"))?;
    let status = response.status();
    let reply = response
        .bytes()
        .map_err(|e| format!("the TSA reply read failed: {e}"))?;
    if !status.is_success() {
        return Err(format!("the TSA answered HTTP {}", status));
    }
    let token = metalogos::attest_bundle::timestamp::parse_timestamp_response(&reply)?;
    Ok(metalogos::attest_bundle::timestamp::token_to_base64(&token))
}

/// №989 (ADR-0200 W4): the curriculum build over the persisted teaching
/// store. Propose the teacher-generated units (`distill_samples`, source
/// `llm-response`), refute them against the held-out set (source
/// `held-out`) and the store's own consistency, quarantine the refuted
/// rows in place (the three columns — no new table). The last output
/// line is always the machine-readable gate verdict; exit 0 = built,
/// 1 = refusal (the crossing / the store error).
fn cmd_curriculum(cmd: CurriculumCmd) {
    let CurriculumCmd::Build {
        file,
        pattern,
        held_out,
        db,
        json,
    } = cmd;

    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };
    let declarations = match metalogos::parser::parse(&source) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: parse: {}", e);
            std::process::exit(1);
        }
    };

    let mut pattern_decls: Vec<&metalogos::ast::LearnablePatternDecl> = Vec::new();
    let mut persist_path: Option<String> = None;
    for decl in &declarations {
        match decl {
            metalogos::ast::Declaration::LearnablePattern(lp) => pattern_decls.push(lp),
            metalogos::ast::Declaration::Memory(m) => {
                if let Some(p) = &m.persist {
                    persist_path = Some(p.clone());
                }
            }
            _ => {}
        }
    }
    if pattern_decls.is_empty() {
        eprintln!(
            "error: no learnable pattern in {:?} — nothing to build a curriculum for",
            file
        );
        std::process::exit(1);
    }
    let pattern_name: String = match &pattern {
        Some(name) => match pattern_decls.iter().find(|lp| &lp.name == name) {
            Some(_) => name.clone(),
            None => {
                eprintln!(
                    "error: no learnable pattern '{}' in {:?} (declared: {:?})",
                    name,
                    file,
                    pattern_decls
                        .iter()
                        .map(|lp| lp.name.as_str())
                        .collect::<Vec<_>>()
                );
                std::process::exit(1);
            }
        },
        None if pattern_decls.len() == 1 => pattern_decls[0].name.clone(),
        None => {
            eprintln!(
                "error: {} learnable patterns declared — specify --pattern (fail-closed, no guessing)",
                pattern_decls.len()
            );
            std::process::exit(1);
        }
    };

    let db_path = match (&db, &persist_path) {
        (Some(p), _) => p.to_string_lossy().to_string(),
        (None, Some(p)) => p.clone(),
        (None, None) => {
            eprintln!(
                "error: no `memory {{ persist: \"...\" }}` in {:?} and no --db — the teaching store must live somewhere",
                file
            );
            std::process::exit(1);
        }
    };

    #[allow(clippy::disallowed_methods)]
    let conn = match rusqlite::Connection::open(&db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: cannot open db '{}': {}", db_path, e);
            std::process::exit(1);
        }
    };
    if let Err(e) = metalogos::distill_hub::ensure_distill_store(&conn) {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }

    // №990 (ADR-0200 W5): the build is a distill move — a Frozen pattern
    // refuses (the bounded auto-unfreeze rides the attempt, decision 6).
    {
        let audit_ref = |line: String| {
            eprintln!("{}", line);
        };
        if let Err(e) = metalogos::distill_hub::lifecycle_gate(
            &conn,
            &pattern_name,
            metalogos::distill_hub::distill_now_secs(),
            &audit_ref,
        ) {
            if json {
                println!(
                    "{{\"gate\":\"curriculum-build\",\"ok\":false,\"pattern\":\"{}\",\"reason\":\"{}\"}}",
                    pattern_name, e
                );
            } else {
                eprintln!("error: {}", e);
            }
            std::process::exit(1);
        }
    }

    // The held-out load: the rows the teacher did NOT generate enter the
    // store with source "held-out" BEFORE the build — the refutation
    // instrument, never training data. One `input<TAB>output` pair per
    // line; blank lines skip; a malformed line is a loud usage error.
    let mut held_loaded = 0usize;
    if let Some(hp) = &held_out {
        let text = match fs::read_to_string(hp) {
            Ok(t) => t,
            Err(e) => {
                eprintln!("error: cannot read held-out file {:?}: {}", hp, e);
                std::process::exit(1);
            }
        };
        let now = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs() as i64)
            .unwrap_or(0);
        for (ln, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            let Some((input, output)) = line.split_once('\t') else {
                eprintln!(
                    "error: held-out line {} is not input<TAB>output: {:?}",
                    ln + 1,
                    line
                );
                std::process::exit(1);
            };
            if let Err(e) = conn.execute(
                "INSERT INTO distill_samples \
                 (pattern_name, input, output, source, created_at, reviewed, reason, quarantined) \
                 VALUES (?1, ?2, ?3, 'held-out', ?4, 0, NULL, 0)",
                rusqlite::params![pattern_name, input.trim(), output.trim(), now],
            ) {
                eprintln!("error: held-out insert (line {}): {}", ln + 1, e);
                std::process::exit(1);
            }
            held_loaded += 1;
        }
    }

    // The audit sink: the journal lines to stderr (the CLI lane's audit
    // journal — the same [AUDIT] form the hub prints).
    let mut audit = |line: String| {
        eprintln!("{}", line);
    };

    match metalogos::distill_hub::curriculum_build(&conn, &pattern_name, &mut audit) {
        Ok(v) => {
            if json {
                println!("{}", v.gate_line());
            } else {
                if held_loaded > 0 {
                    println!("held-out loaded: {}", held_loaded);
                }
                println!("pattern: {}", v.pattern);
                println!(
                    "proposed: {} survived: {} quarantined: {} held_out: {}",
                    v.proposed, v.survived, v.quarantined, v.held_out
                );
                for id in &v.quarantine_ids {
                    println!("quarantined: {}", id);
                }
                println!("filter: {}", v.filter_word);
                println!("{}", v.gate_line());
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// №990 (ADR-0200 W5, decision 6): the distill lifecycle subcommands —
/// `mlog distill freeze|unfreeze|status --pattern <P> --db <FILE>`.
/// The explicit unfreeze is decision 6's external command (the ONLY
/// exit for a pattern re-frozen within the cooldown window). Every op
/// ledger-records (except the read-only status) and prints the
/// machine-readable gate verdict as the last line.
#[derive(clap::Subcommand, Debug)]
enum DistillCmd {
    /// Freeze the pattern's distill lane (explicit operator command;
    /// ledger `distill.freeze`, source operator; serving continues).
    Freeze {
        /// The learnable pattern name
        #[arg(long)]
        pattern: String,
        /// The SQLite store path (the `distill_states` table lives here)
        #[arg(long)]
        db: PathBuf,
        /// The freeze reason (ledger-recorded verbatim)
        #[arg(long, default_value = "explicit operator freeze")]
        reason: String,
        /// Machine-readable one-line JSON verdict ONLY
        #[arg(long)]
        json: bool,
    },
    /// Unfreeze the pattern (the explicit external command — decision
    /// 6: the re-frozen pattern stays frozen until this; ledger
    /// `distill.unfreeze`, clears the re-freeze lock).
    Unfreeze {
        #[arg(long)]
        pattern: String,
        #[arg(long)]
        db: PathBuf,
        #[arg(long, default_value = "explicit external unfreeze (decision 6)")]
        reason: String,
        #[arg(long)]
        json: bool,
    },
    /// Read-only status: the phase, the violation ring, the recovery
    /// checks and the auto-unfreeze eligibility. NO transition happens
    /// (the bounded auto-unfreeze fires on distill-move attempts, not
    /// on reads).
    Status {
        #[arg(long)]
        pattern: String,
        #[arg(long)]
        db: PathBuf,
        #[arg(long)]
        json: bool,
    },
    /// Enable the differential (measured-calibration) mode for the
    /// pattern (ADR-0200 W6, №994). The gate refuses `unfiltered`
    /// (decision 5's dominance: the data filter word `none`) with the
    /// machine code `[ATTESTATION_ENABLEMENT_UNFILTERED]`; a filtered
    /// pattern's `eval.calibration` flips from the literal
    /// "uncalibrated" to the measured E3 value through the №530-atomic
    /// transaction. The inputs are ONLY the recorded E3/E4 artifacts
    /// (`docs/research/`); a missing number is null-with-reason, never
    /// silent. The refusal and the flip ride `--trace-distill` (the
    /// same bytes to stderr and the audit journal). The verify path is
    /// untouched (the W1 never-cut lane).
    EnableDifferential {
        /// The learnable pattern name (the attestation model name)
        #[arg(long)]
        pattern: String,
        /// The SQLite store path (the `reflex_attestation` row lives
        /// here)
        #[arg(long)]
        db: PathBuf,
        /// The directory with the recorded E3/E4 artifacts
        #[arg(long, default_value = "docs/research")]
        research_dir: PathBuf,
        /// Machine-readable one-line JSON verdict ONLY
        #[arg(long)]
        json: bool,
    },
}

fn cmd_distill(cmd: DistillCmd) {
    let (op, pattern, db_path, reason, json) = match cmd {
        DistillCmd::EnableDifferential {
            pattern,
            db,
            research_dir,
            json,
        } => {
            cmd_enable_differential(pattern, db, research_dir, json);
            return;
        }
        DistillCmd::Freeze {
            pattern,
            db,
            reason,
            json,
        } => ("freeze", pattern, db, reason, json),
        DistillCmd::Unfreeze {
            pattern,
            db,
            reason,
            json,
        } => ("unfreeze", pattern, db, reason, json),
        DistillCmd::Status { pattern, db, json } => (
            "status",
            pattern,
            db,
            "status (read-only)".to_string(),
            json,
        ),
    };

    #[allow(clippy::disallowed_methods)]
    let conn = match rusqlite::Connection::open(&db_path) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: cannot open db '{}': {}", db_path.display(), e);
            std::process::exit(1);
        }
    };
    if let Err(e) = metalogos::distill_hub::ensure_distill_store(&conn) {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }

    // The audit sink: the journal lines to stderr (the CLI lane's audit
    // journal — the same [AUDIT]/[TRACE] form the hub prints).
    let audit = |line: String| {
        eprintln!("{}", line);
    };
    let now = metalogos::distill_hub::distill_now_secs();

    let result = match op {
        "freeze" => metalogos::distill_hub::freeze_explicit(&conn, &pattern, &reason, now, &audit),
        "unfreeze" => {
            metalogos::distill_hub::unfreeze_explicit(&conn, &pattern, &reason, now, &audit)
        }
        _ => metalogos::distill_hub::lifecycle_status(&conn, &pattern, now),
    };

    match result {
        Ok(v) => {
            if json {
                println!("{}", v.gate_line());
            } else {
                println!("pattern: {}", v.pattern);
                println!("op: {}", v.op);
                println!("phase: {}", v.phase.as_str());
                println!("reason: {}", v.reason);
                for (k, ok) in &v.recovery {
                    println!("recovery: {} = {}", k, ok);
                }
                println!("auto-unfreeze allowed: {}", v.auto_unfreeze_allowed);
                println!("{}", v.gate_line());
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// №800: the backend detector — the TEST HOOK the naryad names ("детектор
/// бэкенда в выводе диагностики или через тестовый хук"). With
/// METALOGOS_BACKEND_ECHO=1 run/eval/repl print the executor to stderr
/// ("[backend: vm]" / "[backend: reference-tw]"); SILENT by default — no
/// UX noise, the honest detector is one env var away.
fn backend_echo(tag: &str) {
    if std::env::var("METALOGOS_BACKEND_ECHO")
        .map(|v| v == "1" || v == "true")
        .unwrap_or(false)
    {
        eprintln!("[backend: {tag}]");
    }
}

/// №994 (ADR-0200 W6): the differential enablement CLI lane — the gate
/// line is the last output line (the same convention as the lifecycle
/// ops); the refusal exits 1 with the machine code on stderr.
fn cmd_enable_differential(pattern: String, db: PathBuf, research_dir: PathBuf, json: bool) {
    #[allow(clippy::disallowed_methods)]
    let mut conn = match rusqlite::Connection::open(&db) {
        Ok(c) => c,
        Err(e) => {
            eprintln!("error: cannot open db '{}': {}", db.display(), e);
            std::process::exit(1);
        }
    };
    if let Err(e) = metalogos::distill_hub::ensure_distill_store(&conn) {
        eprintln!("error: {}", e);
        std::process::exit(1);
    }

    // The audit sink: the journal lines to stderr (the CLI lane's audit
    // journal — the same [AUDIT]/[TRACE] form the hub prints).
    let audit = |line: String| {
        eprintln!("{}", line);
    };
    let now = metalogos::distill_hub::distill_now_secs();

    let result = metalogos::distill_hub::enable_differential(
        &mut conn,
        &pattern,
        &research_dir,
        now,
        &audit,
    );

    match result {
        Ok(v) => {
            if json {
                println!("{}", v.gate_line());
            } else {
                println!("pattern: {}", v.pattern);
                println!("level: {}", v.level);
                println!("flipped: {}", v.flipped);
                println!(
                    "calibration_ece: {}",
                    v.calibration_ece
                        .map(|x| x.to_string())
                        .unwrap_or_else(|| "null".into())
                );
                println!("calibration_reason: {}", v.calibration_reason);
                println!(
                    "baseline_agreement: {}",
                    v.baseline_agreement
                        .map(|x| x.to_string())
                        .unwrap_or_else(|| "null".into())
                );
                println!("baseline_reason: {}", v.baseline_reason);
                println!("reason: {}", v.reason);
                println!("{}", v.gate_line());
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// №800: the ADR-0197 banner for the --reference lane (the oracle escape
/// hatch announces itself — a silent TW run would be a lie about which
/// executor answered).
fn reference_banner() {
    eprintln!(
        "mlog: reference backend (TW) — for comparison only (transitional per ADR-0197; the VM is the executor)"
    );
}

/// `mlog run <file>` — parse + execute (or deserialize + VM run for .mbc).
/// №800: the default lane executes on the VM (the single user-command
/// executor, ADR-0197) — the same executor `serve` and `mcp-serve` use;
/// `--reference` keeps the TW oracle reachable for comparison.
fn cmd_run(file: PathBuf, reference: bool) {
    // Detect .mbc extension → bytecode path (the VM by construction —
    // the TW oracle consumes SOURCE; a --reference on .mbc refuses loud
    // instead of silently answering from the wrong executor).
    if file.extension().map(|e| e == "mbc").unwrap_or(false) {
        if reference {
            eprintln!(
                "error: --reference cannot run .mbc bytecode — the TW reference oracle consumes .mlog source (use `mlog run <file.mlog> --reference`)"
            );
            std::process::exit(1);
        }
        backend_echo("vm");
        cmd_run_bytecode(file);
        return;
    }

    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    if reference {
        backend_echo("reference-tw");
        reference_banner();
    } else {
        backend_echo("vm");
    }

    // Наряд №197: run the interpreter in a thread with a large stack so that
    // deeply-recursive Metalogos patterns (e.g. self-host/parser.mlog parsing
    // itself) do not overflow the default 8MB main-thread stack. The interpreter's
    // pattern-call mechanism is recursive on the Rust side: each Metalogos
    // pattern invocation pushes frames for eval_statements → invoke_pattern_with_hooks
    // → eval_statements → ... For parser.mlog's nested if-else expressions,
    // this can recurse 100+ levels deep. 256MB is a safe upper bound that
    // still fits within typical container memory limits.
    // №782 (audit-23.10 A3): the VM path mirrors the TW form — the native
    // CallPattern recursion runs on the same 256 MB thread so the depth CAP
    // (the loud `[CALL_DEPTH_EXCEEDED]`) is what stops runaway recursion in
    // every build profile.
    let source_for_thread = source.clone();
    let handle = if reference {
        // [TW-ORACLE] №808: the `--reference` lane — the oracle escape
        // hatch (ADR-0197; transitional; the VM arm is the executor).
        std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(move || metalogos::run_program(&source_for_thread))
            .expect("failed to spawn interpreter thread")
    } else {
        std::thread::Builder::new()
            .stack_size(256 * 1024 * 1024)
            .spawn(move || metalogos::run_program_on_vm(&source_for_thread))
            .expect("failed to spawn VM thread")
    };

    match handle.join() {
        Ok(Ok(output)) => {
            if let Some(result) = output {
                println!("{}", result);
            }
        }
        Ok(Err(e)) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        Err(_) => {
            eprintln!("error: interpreter thread panicked");
            std::process::exit(1);
        }
    }
}

/// `mlog run <file.mbc>` — deserialize bytecode and run on VM
fn cmd_run_bytecode(file: PathBuf) {
    let data = match fs::read(&file) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    let program = match metalogos::bytecode::Program::deserialize(&data) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: failed to deserialize {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    // №782 (audit-23.10 A3): the VM path mirrors the TW form (№197) — the
    // native CallPattern recursion runs on a 256 MB thread so the depth
    // CAP (the loud `[CALL_DEPTH_EXCEEDED]`) is what stops runaway
    // recursion, not the stack guard page (in the debug profile the
    // unoptimized execute_code frames exhaust the 8 MB main-thread stack
    // BEFORE the default cap is reached).
    let handle = std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || metalogos::run_bytecode(program))
        .expect("failed to spawn VM thread");

    match handle.join() {
        Ok(Ok(output)) => {
            if let Some(result) = output {
                println!("{}", result);
            }
        }
        Ok(Err(e)) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        Err(_) => {
            eprintln!("error: VM thread panicked");
            std::process::exit(1);
        }
    }
}

/// `mlog compile <file.mlog>` — parse, compile to bytecode, write .mbc
fn cmd_compile(file: PathBuf, policy: Option<&str>, emit_declaration: Option<&std::path::Path>) {
    // №1161 (ADR-0245 §2.3): the pair rule fires BEFORE anything runs —
    // a half-wired form refuses at the argv boundary (fail-closed).
    if let Err(e) =
        metalogos::policy_pack::check_emit_pair(policy.is_some(), emit_declaration.is_some())
    {
        eprintln!("error: {e}");
        std::process::exit(1);
    }
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    // №535 (pinned by naryad_535 compile pins): the compile-mode import
    // caveat — the CWD-anchored resolution applies here; the warning
    // precedes any loud import error. №800: the warning lives on the
    // `mlog compile` lane only (the run lane's import gate is the №523
    // static resolution — a "cannot be resolved" line there would lie
    // about a working import).
    for line in source.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("import ") {
            let path = rest
                .split_whitespace()
                .next()
                .unwrap_or_default()
                .trim_end_matches(';')
                .to_string();
            if !path.is_empty() {
                eprintln!(
                    "warning: import '{}' cannot be resolved in compile mode (use `mlog serve` instead)",
                    path
                );
            }
        }
    }

    let program = match metalogos::compile_program(&source) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    };

    let bytecode = match program.serialize() {
        Ok(b) => b,
        Err(e) => {
            eprintln!("error: serialization failed: {}", e);
            std::process::exit(1);
        }
    };

    // №1161: the declarations build BEFORE any file write — a refused
    // declaration (a bad pack, a secret in a field) leaves NO artifacts.
    let declarations = policy.map(|spec| {
        let sources = resolve_policy_sources(spec);
        metalogos::attest_bundle::policy_packs::build_entries(&sources).unwrap_or_else(|e| {
            eprintln!("error: [emit-declaration] {e}");
            std::process::exit(1);
        })
    });

    // Write to same filename with .mbc extension
    let mbc_path = file.with_extension("mbc");
    match fs::write(&mbc_path, &bytecode) {
        Ok(_) => {
            println!(
                "Compiled {} -> {} ({} bytes)",
                file.display(),
                mbc_path.display(),
                bytecode.len()
            );
        }
        Err(e) => {
            eprintln!("error: cannot write {:?}: {}", mbc_path, e);
            std::process::exit(1);
        }
    }

    // №1161 (ADR-0245 §2.3): one declaration FILE per policy source, into
    // the --emit-declaration directory; the file name derives from the
    // source string (a collision refuses — fail-closed, never a silent
    // overwrite of a different source's declaration).
    if let (Some(dir), Some(entries)) = (emit_declaration, declarations) {
        if let Err(e) = fs::create_dir_all(dir) {
            eprintln!(
                "error: cannot create the declaration directory {:?}: {}",
                dir, e
            );
            std::process::exit(1);
        }
        let mut seen: Vec<String> = Vec::new();
        for entry in &entries {
            let stem: String = entry
                .source
                .chars()
                .map(|c| {
                    if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-') {
                        c
                    } else {
                        '_'
                    }
                })
                .collect();
            let file_name = format!("{stem}.declaration.json");
            if seen.iter().any(|s| s == &file_name) {
                eprintln!(
                    "error: [emit-declaration] the file name {} collides with another source's declaration — the write refuses (fail-closed)",
                    file_name
                );
                std::process::exit(1);
            }
            seen.push(file_name.clone());
            let text = metalogos::attest_bundle::policy_packs::declaration_json(entry)
                .unwrap_or_else(|e| {
                    eprintln!("error: [emit-declaration] {e}");
                    std::process::exit(1);
                });
            let path = dir.join(&file_name);
            match fs::write(&path, text.as_bytes()) {
                Ok(_) => println!(
                    "[declaration] {} -> {} (pack digest {})",
                    entry.source,
                    path.display(),
                    entry.pack_digest
                ),
                Err(e) => {
                    eprintln!("error: cannot write {:?}: {}", path, e);
                    std::process::exit(1);
                }
            }
        }
    }
}

/// `mlog eval <file>` — parse + execute declarations + run eval blocks (ADR-0050).
/// №800: the default lane executes on the VM (the declarations build the
/// learnable/adapt state ON the VM; the harness scores through the same
/// `call_llm` path a user call takes); `--reference` keeps the TW oracle
/// reachable for comparison.
fn cmd_eval(file: PathBuf, reference: bool) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    if reference {
        backend_echo("reference-tw");
        reference_banner();
    } else {
        backend_echo("vm");
    }

    // The №197/№782 big-stack thread form — the compile and the pattern
    // recursion must not overflow in the debug profile.
    let handle = std::thread::Builder::new()
        .stack_size(256 * 1024 * 1024)
        .spawn(move || {
            if reference {
                // [TW-ORACLE] №808: the `--reference` eval lane (ADR-0197).
                metalogos::eval_program(&source)
            } else {
                metalogos::eval_program_on_vm(&source)
            }
        })
        .expect("failed to spawn eval thread");

    match handle.join() {
        Ok(Ok(results)) => {
            let mut any_failed = false;
            for result in &results {
                println!("{}", result.format_report());
                println!();
                if !result.passed {
                    any_failed = true;
                }
            }
            if any_failed {
                std::process::exit(1);
            }
        }
        Ok(Err(e)) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        Err(_) => {
            eprintln!("error: eval thread panicked");
            std::process::exit(1);
        }
    }
}

/// `mlog test --docs [GLOB...]` — doc-tests on markdown docs (Наряд №287).
fn cmd_doc_tests(globs: Vec<String>, backend: String) {
    let root = std::env::current_dir().unwrap_or_else(|_| std::path::PathBuf::from("."));
    let files = metalogos::doc_tests::resolve_doc_files(&root, &globs);
    if files.is_empty() {
        eprintln!("doc-tests: no markdown files matched");
        std::process::exit(1);
    }
    let backend = match backend.as_str() {
        "tw" => metalogos::doc_tests::DocBackend::Tw,
        "vm" => metalogos::doc_tests::DocBackend::Vm,
        other => {
            eprintln!("error: unknown --backend '{other}' (allowed: tw, vm)");
            std::process::exit(1);
        }
    };
    match metalogos::doc_tests::run_doc_tests(&files, backend, &root) {
        Ok(report) => {
            for f in &report.failures {
                eprintln!("FAIL {f}");
            }
            eprintln!("{}", report.summary());
            if !report.failures.is_empty() {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {e}");
            std::process::exit(1);
        }
    }
}

/// `mlog test <file> [--filter=name]` — run test blocks (Наряд №120)
/// №1039 (ZG-8, ADR-0230): the clearance-matrix property harness — the
/// №1032 matrix held by PROPERTY over the policy file; the mismatch prints
/// the minimal counterexample and exits 1 (the mutation breaks the run).
fn cmd_test_property(path: &PathBuf, labels: &[String], sinks: &[String], seed: u64) {
    let source = std::fs::read_to_string(path).unwrap_or_else(|e| {
        eprintln!("error: cannot read {}: {e}", path.display());
        std::process::exit(1);
    });
    let report = metalogos::property::run_clearance_matrix_property(&source, labels, sinks, seed)
        .unwrap_or_else(|e| {
            eprintln!("error: the property harness failed: {e}");
            std::process::exit(1);
        });
    println!(
        "clearance_matrix property (№1039): pairs={} refused-confirmed={} allowed-confirmed={} skipped={} seed={}",
        report.pairs_total, report.refusals_confirmed, report.allows_confirmed, report.skipped, seed
    );
    println!("  order: {:?}", report.order);
    if metalogos::property::property_holds(&report) {
        println!("  VERDICT: HOLD — the matrix is total and faithful on its own vocabulary");
    } else {
        for c in &report.counterexamples {
            eprintln!(
                "  COUNTEREXAMPLE: ({}, {}) declared={} machine={}\n    {}\n    program:\n{}",
                c.label, c.sink, c.declared, c.machine, c.machine_error, c.program
            );
        }
        eprintln!(
            "  VERDICT: BROKEN — {} counterexample(s); the policy mutation breaks the run (the wave contract)",
            report.counterexamples.len()
        );
        std::process::exit(1);
    }
}

fn cmd_test(file: PathBuf, filter: Option<String>, allow_unchecked: bool) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    let base_dir = file
        .parent()
        .unwrap_or_else(|| std::path::Path::new("."))
        .to_path_buf();
    // №953 (the audit 12.11, H-1): the tests run BEHIND the Category-A
    // gates by default; `--allow-unchecked` is the explicit, LOUD opt-out
    // (the banner fires on every run — silent bypasses are the defect
    // class this naryad closes).
    let run = if allow_unchecked {
        eprintln!(
            "⚠  UNCHECKED MODE: --allow-unchecked — the Category-A security gates are OFF for this test run (№953); the tests execute code the gates would refuse"
        );
        metalogos::test_program_with_dir_unchecked(&source, base_dir)
    } else {
        metalogos::test_program_with_dir(&source, base_dir)
    };
    match run {
        Ok(results) => {
            let filtered: Vec<_> = match &filter {
                Some(f) => results.into_iter().filter(|r| r.name.contains(f)).collect(),
                None => results,
            };
            let mut passed = 0usize;
            let mut failed = 0usize;
            for result in &filtered {
                println!("{}", result.format_line());
                if result.passed {
                    passed += 1;
                } else {
                    failed += 1;
                }
            }
            eprintln!("\n{}/{} tests passed", passed, passed + failed);
            if failed > 0 {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// `mlog resume <file> --flow=Name --from=checkpoint` — resume flow from checkpoint (ADR-0056)
fn cmd_resume(file: PathBuf, flow_name: &str, checkpoint_name: &str) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    match metalogos::resume_program(&source, flow_name, checkpoint_name) {
        Ok(output) => {
            if let Some(result) = output {
                println!("{}", result);
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// `mlog audit <file>` — static security analysis without execution (ADR-0057)
fn cmd_audit(file: PathBuf, format: &str) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    match metalogos::audit_program(&source) {
        Ok(result) => {
            match format {
                "text" => println!("{}", result.format()),
                // №1142: the SARIF 2.1.0 export — the fail-closed refusal
                // rides the same loud error path as the audit itself; the
                // exit code semantics stay with the audit verdict.
                "sarif" => match metalogos::audit_export::audit_to_sarif_string(
                    &result,
                    &file.to_string_lossy(),
                    source.lines().count(),
                ) {
                    Ok(document) => println!("{}", document),
                    Err(e) => {
                        eprintln!("error: {}", e);
                        std::process::exit(1);
                    }
                },
                other => {
                    eprintln!("error: unknown audit format {:?} (text | sarif)", other);
                    std::process::exit(1);
                }
            }
            std::process::exit(result.exit_code());
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
}

/// `mlog mcp-serve <file> --allowlist tool1,tool2 [--transport stdio|http|sse]
/// [--bind addr:port] [--auth-token TOKEN]` — expose tool constructs as MCP
/// tools. Fail-closed: --allowlist is required (no tools exposed by default).
/// Transports (Naryad #394, ADR-0168): stdio — JSON-RPC over stdin/stdout
/// (identical to №297); http — JSON-RPC over HTTP POST /mcp; sse — the MCP
/// HTTP+SSE transport (GET /sse + POST /mcp). http/sse require the `server`
/// feature (default builds have it); bearer auth via --auth-token or
/// METALOGOS_MCP_AUTH_TOKEN, else localhost-only bind (loud WARN otherwise).
fn cmd_mcp_serve(
    file: PathBuf,
    allowlist: &[String],
    transport: &str,
    bind: Option<String>,
    auth_token: Option<String>,
) {
    // №477 (gh#725): the inversion of the execution-context default — the
    // №457 serve posture extended to the MCP server entrypoint. `mlog
    // mcp-serve` (http/sse) is the same network server executing user code
    // as `mlog serve`: from this point every UNMARKED thread is
    // ServeRoute (env() №259-gated, exec() №253-gated), so background
    // tasks, resource handlers and future MCP entry points fail LOUD
    // instead of silently keeping process rights. The tool-call path keeps
    // its explicit `ServeRouteExecGuard` (№401, `execute_tool_method`) —
    // stdio does not degrade; the tool-registration zone keeps the process
    // context via `TopLevelRegistrationGuard` (inside `McpServer::new`).
    metalogos::builtins::set_process_mode(metalogos::builtins::ProcessMode::Serve);
    eprintln!(
        "[mcp-serve] exec context: strict-by-default (Naryad #457 + #477) — unmarked threads are serve-route; tool calls keep their explicit guard, top-level registration keeps the process context"
    );

    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };
    let declarations = match metalogos::parser::parse(&source) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("error: parse error: {}", e);
            std::process::exit(1);
        }
    };

    // ── Transport dispatch (Naryad #394, ADR-0168) ──
    if transport == "stdio" {
        // The default transport: unchanged behavior (no auth surface —
        // the process boundary IS the boundary).
        if bind.is_some() || auth_token.is_some() {
            eprintln!(
                "[mcp-serve] note: --bind/--auth-token apply to http/sse only; ignoring for stdio"
            );
        }
        if let Err(e) =
            metalogos_server::mcp_server::run_mcp_server(&declarations, &source, allowlist)
        {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
        return;
    }
    if transport != "http" && transport != "sse" {
        eprintln!(
            "error: unknown --transport '{}' (allowed: stdio, http, sse)",
            transport
        );
        std::process::exit(2);
    }

    // ── Auth resolution (Naryad #394 §4): explicit flag > env > none ──
    let token = auth_token
        .or_else(|| std::env::var("METALOGOS_MCP_AUTH_TOKEN").ok())
        .filter(|t| !t.trim().is_empty());
    let auth = match token {
        Some(t) => metalogos_server::mcp_server::McpAuth::Bearer(t),
        None => metalogos_server::mcp_server::McpAuth::OpenLocal,
    };
    let bind_addr = bind.unwrap_or_else(|| "127.0.0.1:8770".to_string());

    #[cfg(feature = "server")]
    {
        if let Err(e) = metalogos_server::mcp_server::run_mcp_server_network(
            &declarations,
            &source,
            allowlist,
            transport,
            &bind_addr,
            &auth,
        ) {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }
    #[cfg(not(feature = "server"))]
    {
        let _ = (bind_addr, auth);
        eprintln!(
            "error: mcp-serve --transport {} requires the 'server' feature \
             (this binary was built without it; stdio transport is available)",
            transport
        );
        std::process::exit(2);
    }
}

/// `mlog check <file> [--root <main.mlog>]` — parse + semantic analysis, no execution.
/// When --root is provided, imports in `file` are resolved against the
/// declarations in the root file (same as `mlog serve` would do).
fn cmd_check(file: PathBuf, root: Option<PathBuf>, policy: Option<&str>) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    // №1159 (issue #2456, волна W-F, ADR-0245 §2.2): the policy sources
    // assemble BEFORE any pass — a broken pack or an unknown jurisdiction
    // code refuses HERE (the load-site refusals), not after the analysis.
    let policy_gate = policy.map(resolve_policy_sources);

    match metalogos::check_program_with_root(&source, root.as_deref()) {
        Ok(result) => {
            println!("{}", result.format());
            if !result.is_ok() {
                std::process::exit(1);
            }
        }
        Err(e) => {
            eprintln!("error: {}", e);
            std::process::exit(1);
        }
    }

    // the policy gate runs AFTER the semantic verdict is ok — the check
    // reports the semantic state first, then the jurisdiction verdicts;
    // any deny/uncovered refusal exits 1 (fail-closed).
    if let Some(sources) = policy_gate {
        let (matrix, digests) =
            metalogos::policy_pack::assemble_matrix(&sources).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1);
            });
        let carriers = metalogos::policy_pack::program_carriers(&source).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(1);
        });
        eprintln!("[policy] sources: {}", digests.join(", "));
        let rows =
            metalogos::policy_pack::policy_check_program(&matrix, &carriers).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1);
            });
        for row in &rows {
            println!(
                "[policy] {} {} {}",
                row.jurisdiction, row.carrier, row.effect
            );
        }
        println!(
            "[policy] verdict: PASS — {} carrier verdict(s) under {} jurisdiction(s)",
            rows.len(),
            matrix.jurisdictions().len()
        );
    }
}

/// №1159 (ADR-0245 §2.2): resolve the `--policy=<…>` list — parse the
/// words, read every pack file at the CLI loader boundary (the №475
/// trust domain: the binary reads the argv paths the user named), and
/// attach the texts. Any failure is a loud exit 1.
fn resolve_policy_sources(spec: &str) -> Vec<metalogos::policy_pack::PolicySource> {
    let mut list = metalogos::policy_pack::parse_policy_list(spec).unwrap_or_else(|e| {
        eprintln!("error: {e}");
        std::process::exit(1);
    });
    for src in &mut list {
        if let metalogos::policy_pack::PolicySource::Pack { name, text } = src {
            let path: &str = name;
            let content = fs::read_to_string(path).unwrap_or_else(|e| {
                eprintln!("error: cannot read the policy pack {path:?}: {e}");
                std::process::exit(1);
            });
            *text = content;
        }
    }
    list
}

/// `mlog serve <file>` — parse + start HTTP server
#[cfg(feature = "server")]
fn cmd_serve(file: PathBuf, policy: Option<&str>, region: Option<&str>) {
    let source = match fs::read_to_string(&file) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("error: cannot read {:?}: {}", file, e);
            std::process::exit(1);
        }
    };

    // №1159 (issue #2456, волна W-F, ADR-0245 §2.2): the runtime
    // jurisdiction gate — --policy and --region are a PAIR (one without
    // the other refuses, fail-closed); the whole gate compiles and
    // verifies BEFORE the listen: an unknown region refuses here, a
    // deny over the program's audited carriers refuses the START, an
    // uncovered carrier refuses the START (the №845 form — the service
    // never launches under a policy that does not cover its effects);
    // the model gate reads the C4 passport registry per request.
    if policy.is_some() != region.is_some() {
        eprintln!(
            "error: --policy and --region are a pair — one without the other refuses (fail-closed)"
        );
        std::process::exit(1);
    }
    if let (Some(spec), Some(region)) = (policy, region) {
        let sources = resolve_policy_sources(spec);
        let (matrix, digests) =
            metalogos::policy_pack::assemble_matrix(&sources).unwrap_or_else(|e| {
                eprintln!("error: {e}");
                std::process::exit(1);
            });
        let carriers = metalogos::policy_pack::program_carriers(&source).unwrap_or_else(|e| {
            eprintln!("error: {e}");
            std::process::exit(1);
        });
        let rows =
            metalogos::policy_pack::policy_check_program(&matrix, &carriers).unwrap_or_else(|e| {
                eprintln!("error: [serve] the jurisdiction gate refuses the start: {e}");
                std::process::exit(1);
            });
        let gate = metalogos::jurisdiction::ServeModelGate::compile(&matrix, region)
            .unwrap_or_else(|e| {
                eprintln!("error: [serve] the jurisdiction gate refuses the start: {e}");
                std::process::exit(1);
            });
        metalogos::jurisdiction::install_serve_model_gate(gate).unwrap_or_else(|e| {
            eprintln!("error: [serve] {e}");
            std::process::exit(1);
        });
        eprintln!(
            "[serve] jurisdiction gate: region={region} sources={} carrier-verdicts={}",
            digests.join(", "),
            rows.len()
        );
        for row in &rows {
            eprintln!(
                "[serve] policy {} {} {}",
                row.jurisdiction, row.carrier, row.effect
            );
        }
    }

    // Наряд №457: инверсия умолчания контекста исполнения — в serve всё,
    // что явно не помечено (роуты, тики cron/webhook, MCP-инструменты,
    // фоновые задачи), живёт в строгом ServeRoute-контексте: env() требует
    // METALOGOS_SERVE_ALLOW_ENV/allowlist (№259), exec() —
    // METALOGOS_SERVE_ALLOW_EXEC (№253). Исключение — явная top-level зона
    // регистрации (TopLevelRegistrationGuard в run_server). Забытая пометка
    // у новой точки запуска = громкий отказ, а не молчаливые процессные
    // права. Режим ставится ДО построения роутов.
    metalogos::builtins::set_process_mode(metalogos::builtins::ProcessMode::Serve);
    eprintln!(
        "[serve] exec context: strict-by-default (Naryad #457) — unmarked threads are serve-route; top-level registration keeps the process context"
    );

    // Use tokio runtime for async server
    // ADR-0096: block_in_place on single-core serializes requests.
    // Default to max(4, available_parallelism) workers.
    let workers = std::env::var("METALOGOS_WORKERS")
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or_else(|| {
            std::cmp::max(
                4,
                std::thread::available_parallelism()
                    .map(|n| n.get())
                    .unwrap_or(4),
            )
        });

    if let Ok(raw) = std::env::var("METALOGOS_WORKERS") {
        if raw.parse::<usize>().is_err() {
            eprintln!(
                "warning: METALOGOS_WORKERS='{}' is not a valid number, using default ({})",
                raw, workers
            );
        }
    }

    eprintln!("[mlog serve] tokio runtime: {} worker thread(s)", workers);

    // --- Loud warnings for dangerous opt-out env vars ---
    let mut danger_flags: Vec<&str> = Vec::new();
    if std::env::var("METALOGOS_ALLOW_EXEC").unwrap_or_default() == "1" {
        danger_flags.push("METALOGOS_ALLOW_EXEC=1");
    }
    if std::env::var("METALOGOS_SERVE_ALLOW_EXEC").unwrap_or_default() == "1" {
        danger_flags.push("METALOGOS_SERVE_ALLOW_EXEC=1");
    }
    if std::env::var("METALOGOS_HTTP_ALLOW_PRIVATE").unwrap_or_default() == "1" {
        danger_flags.push("METALOGOS_HTTP_ALLOW_PRIVATE=1");
    }
    // Наряд №259: env-эскейп-хэтчи serve-контекста ослабляют дефолтный
    // deny — тоже громкие danger-флаги.
    if std::env::var("METALOGOS_SERVE_ALLOW_ENV").unwrap_or_default() == "1" {
        danger_flags.push("METALOGOS_SERVE_ALLOW_ENV=1");
    }
    if !std::env::var("METALOGOS_ENV_ALLOWLIST")
        .unwrap_or_default()
        .trim()
        .is_empty()
    {
        danger_flags.push("METALOGOS_ENV_ALLOWLIST (route env allowlist set)");
    }
    // Наряд №454: an explicitly enabled LLM mock in serve is a danger flag —
    // every LLM call answers with deterministic mock text instead of a model.
    let llm_mock_active = metalogos::llm::mock_llm_requested();
    if llm_mock_active {
        danger_flags.push("METALOGOS_MOCK_LLM=1 (mock responses)");
    }
    if !danger_flags.is_empty() {
        eprintln!();
        eprintln!("  WARNING: security protections are DISABLED by:");
        for flag in &danger_flags {
            eprintln!("    - {}", flag);
        }
        eprintln!("  Use only in trusted development environments.");
        eprintln!();
    }

    // Наряд №253 (Вариант А): состояние exec-гейта тел роутов — громко, при старте serve.
    // Тела роутов смотрят ТОЛЬКО на METALOGOS_SERVE_ALLOW_EXEC (замена, не AND).
    let route_exec_enabled = std::env::var("METALOGOS_SERVE_ALLOW_EXEC").unwrap_or_default() == "1";
    eprintln!(
        "[serve] route exec: {}",
        if route_exec_enabled {
            "ENABLED (METALOGOS_SERVE_ALLOW_EXEC=1)"
        } else {
            "denied (set METALOGOS_SERVE_ALLOW_EXEC=1 to allow exec() in route bodies)"
        }
    );

    // Наряд №259: состояние env-гейта тел роутов — громко, при старте serve
    // (лекало route exec выше). Тела роутов смотрят на METALOGOS_SERVE_ALLOW_ENV=1
    // (разрешить всё) ИЛИ на METALOGOS_ENV_ALLOWLIST (точечные имена);
    // без них env() в роутах отказан с ENV_NOT_PERMITTED.
    let route_env_all = std::env::var("METALOGOS_SERVE_ALLOW_ENV").unwrap_or_default() == "1";
    let route_env_allowlist = std::env::var("METALOGOS_ENV_ALLOWLIST").unwrap_or_default();
    let route_env_state = if route_env_all {
        "ENABLED — all variables (METALOGOS_SERVE_ALLOW_ENV=1)".to_string()
    } else if route_env_allowlist.trim().is_empty() {
        "denied (set METALOGOS_SERVE_ALLOW_ENV=1 to allow all env() reads in route bodies, or METALOGOS_ENV_ALLOWLIST=\"NAME1,NAME2\" for specific variables)"
            .to_string()
    } else {
        format!("allowlist: {}", route_env_allowlist)
    };
    eprintln!("[serve] route env: {}", route_env_state);

    // Наряд №454: LLM-заглушка — громко, при старте serve (лекало route
    // env/exec-строк выше). По умолчанию (без METALOGOS_MOCK_LLM) работает
    // реальный бэкенд и эта строка молчит; строка появляется ТОЛЬКО при
    // явной активации заглушки, чтобы оператор не принял mock-ответы за
    // ответы модели.
    if llm_mock_active {
        eprintln!(
            "[serve] LLM MOCK MODE ACTIVE (METALOGOS_MOCK_LLM) — every LLM call returns a deterministic mock marker, NOT a model answer"
        );
    } else if !metalogos::llm::external_llm_declared() {
        // №898: the unconfigured posture is loud at the serve startup
        // too (the №454 лекало above): a program calling call_llm
        // under this server will REFUSE at the first call — the
        // operator sees the refusal class before the first request.
        eprintln!(
            "[serve] LLM UNCONFIGURED — every LLM call will refuse at the first call (№898). Configure one of: METALOGOS_LLM_PROVIDER (+ METALOGOS_API_KEY), METALOGOS_OPENAI_BASE_URL, an llm {{ providers: [...] }} block in the program — or opt in explicitly to the deterministic offline mock with METALOGOS_MOCK_LLM=1. The /health x-llm-mode header carries: unconfigured"
        );
    }

    let rt = tokio::runtime::Builder::new_multi_thread()
        .worker_threads(workers)
        .enable_all()
        // №782 (audit-23.10 A3): the blocking-pool thread stack — the route
        // bodies execute inside spawn_blocking; the default 2 MiB stack left
        // only ~64 debug-profile / ~1000 release-profile native-recursion
        // frames before the overflow (the overflow is an ABORT of the whole
        // serve process, not a catchable panic). The depth CAP
        // (METALOGOS_VM_MAX_DEPTH, default 512) is the loud contract; the
        // larger stack is the insurance the cap's refusal needs to REACH
        // the caller in every build profile.
        .thread_stack_size(8 * 1024 * 1024)
        .build()
        .unwrap_or_else(|e| {
            eprintln!("error: cannot create tokio runtime: {}", e);
            std::process::exit(1);
        });

    rt.block_on(async {
        match metalogos_server::server::run_server(&source).await {
            Ok(()) => {}
            Err(e) => {
                eprintln!("error: {}", e);
                std::process::exit(1);
            }
        }
    });
}

/// `mlog repl` — interactive session with persistent state.
///
/// №800: the DEFAULT backend is the VM — the `VmRepl` session (the
/// persistent Vm carries globals/patterns/learnables/memory across
/// inputs, the session chunks compile against the live tables).
/// `--reference` keeps the TW lane (the long-lived Interpreter) reachable
/// for comparison. Uses rustyline for line editing with history when
/// stdin is a tty. When stdin is piped (non-tty), reads lines from stdin
/// silently (used by integration tests feeding 3 lines via pipe).
///
/// The REPL surface is backend-agnostic: both sessions answer the same
/// `feed_line` contract (the mutate log prepends the flow output). The
/// large sessions sit behind `Box` (the clippy large_enum_variant form —
/// the REPL holds exactly one session at a time).
enum ReplBackend {
    /// The TW reference oracle lane (--reference, ADR-0197).
    Reference(Box<metalogos::interpreter::Interpreter>),
    /// The VM executor lane (the default).
    Vm(Box<metalogos::VmRepl>),
}

fn repl_feed(backend: &mut ReplBackend, line: &str) -> Result<Option<String>, String> {
    match backend {
        ReplBackend::Reference(interp) => metalogos::feed_line(interp, line),
        ReplBackend::Vm(session) => session.feed_line(line),
    }
}

fn cmd_repl_stdio(reference: bool) {
    if reference {
        backend_echo("reference-tw");
        reference_banner();
        let mut backend =
            ReplBackend::Reference(Box::new(metalogos::interpreter::Interpreter::new()));
        repl_loop(&mut backend);
    } else {
        backend_echo("vm");
        let mut backend = ReplBackend::Vm(Box::new(metalogos::VmRepl::new()));
        repl_loop(&mut backend);
    }
}

/// The shared loop driver — stdin routing only; the backend sits behind
/// `repl_feed` (the executor is invisible to the I/O plumbing).
fn repl_loop(backend: &mut ReplBackend) {
    if stdin_is_piped() {
        // Non-interactive (piped stdin): read lines and eval each
        cmd_repl_piped(backend);
    } else {
        // Interactive tty: use rustyline with history and readline
        cmd_repl_interactive(backend);
    }
}

/// Piped stdin mode: read lines, evaluate, print results. Used by tests.
fn cmd_repl_piped(backend: &mut ReplBackend) {
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        match line {
            Ok(input) => {
                let trimmed = input.trim();
                if trimmed.is_empty() {
                    continue;
                }
                if trimmed == "exit" || trimmed == "quit" {
                    break;
                }
                match repl_feed(backend, trimmed) {
                    Ok(Some(output)) => println!("{}", output),
                    Ok(None) => {} // Declaration processed, no output
                    Err(e) => eprintln!("error: {}", e),
                }
            }
            Err(_) => break, // EOF
        }
    }
}

/// Interactive tty mode: rustyline with history, prompt, readline.
fn cmd_repl_interactive(backend: &mut ReplBackend) {
    println!("METALOGOS REPL v{}", env!("CARGO_PKG_VERSION"));
    println!("Type declarations. Use 'exit' or 'quit' to leave.");
    println!();

    let mut rl = DefaultEditor::new().unwrap_or_else(|e| {
        eprintln!("error: cannot init readline: {}", e);
        std::process::exit(1);
    });

    // Load history from ~/.mlog_history
    let history_path = dirs_home().join(".mlog_history");
    if history_path.exists() {
        let _ = rl.load_history(&history_path);
    }

    loop {
        let line = match rl.readline("mlog> ") {
            Ok(line) => line,
            Err(ReadlineError::Interrupted) => continue,
            Err(ReadlineError::Eof) => break,
            Err(e) => {
                eprintln!("error: {}", e);
                break;
            }
        };

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        if trimmed == "exit" || trimmed == "quit" {
            break;
        }

        // Add to history
        let _ = rl.add_history_entry(trimmed);

        match repl_feed(backend, trimmed) {
            Ok(Some(output)) => println!("=> {}", output),
            Ok(None) => {} // Declaration processed silently
            Err(e) => eprintln!("error: {}", e),
        }
    }

    // Save history
    let _ = rl.save_history(&history_path);
    println!("Bye.");
}

/// Get the user's home directory.
fn dirs_home() -> std::path::PathBuf {
    std::env::var("HOME")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|_| {
            std::env::var("USERPROFILE")
                .map(std::path::PathBuf::from)
                .unwrap_or_else(|_| std::path::PathBuf::from("."))
        })
}

/// Check if stdin is a terminal (tty).
/// Returns true if stdin is piped/redirected (non-interactive).
fn stdin_is_piped() -> bool {
    if std::env::var("METALOGOS_FORCE_PIPE")
        .map(|v| v == "1" || v == "true")
        .unwrap_or(false)
    {
        return true;
    }
    // `IsTerminal` is stable since Rust 1.70 and works on all platforms,
    // so no `#[cfg(unix)]` branching or `unsafe libc::isatty` is needed.
    !std::io::stdin().is_terminal()
}
