#!/usr/bin/env python3
"""Generate src/builtins_classification.rs + REFERENCE.md classification block.

Наряд №316 (issue #403, план v2 §16.2): SSOT-классификация builtins —
роль × метка × обратимость.

Direction of truth:
  1. The CURATED table below (this script) is the authoring surface.
  2. It emits the static Rust map `src/builtins_classification.rs` — the
     committed SSOT the compiler and tests see.
  3. The REFERENCE.md block is generated FROM the committed Rust map
     (parse back), so the doc can never drift from the code.

Rules:
  - every builtin must be classified (coverage enforced by the Rust test);
  - every name in a RISKY category must have an EXPLICIT override here —
    silent category defaults are only allowed for provably-pure categories;
  - every non-Pure role carries a one-sentence rationale.

Run from repo root: python3 scripts/gen_classification.py

Modes (Наряд №777, wave 61 — the argv is LOUDLY validated: unknown flags
are a loud refusal exit 2, never silently ignored — the silent-ignore was
the gate hole that let `--goal032 --list` (a non-canonical spelling from
the №772 report) look like a special read-only mode while silently
REGENERATING the tree):
  (no flags)  regenerate src/builtins_classification.rs + the
              REFERENCE.md block (the canonical writer run)
  --check     CI-style gate: rebuild BOTH artifacts in memory and compare
              against the tree (like gen_metrics.py --check); a drift
              prints the diffstat and exits 1; writes nothing

The emitted Rust is normalized through rustfmt when it is available
(the same canonical formatter the CI fmt gate uses), so the generator
cannot drift from the fmt gate by a rustfmt-default change (the №744
latent-drift class); without rustfmt on PATH the template is emitted
as-is with a loud warning.
"""

import re
import sys
from pathlib import Path

REPO = Path(__file__).resolve().parent.parent
REGISTRY = REPO / "src" / "builtins" / "registry.rs"
OUT_RS = REPO / "src" / "builtins_classification.rs"
REFERENCE = REPO / "REFERENCE.md"

BEGIN = "<!-- BEGIN GENERATED BUILTIN CLASSIFICATION (scripts/gen_classification.py — do not edit inside) -->"
END = "<!-- END GENERATED BUILTIN CLASSIFICATION -->"

RUST_TEMPLATE = r'''// ── Builtin classification: role × label × reversibility (Наряд №316) ──
//
// SSOT static map for ALL registered builtins (устав §11 Шаг 3, план v2
// §13.2 шаг 0.3, §16.2). Authored by scripts/gen_classification.py from
// its curated table; the REFERENCE.md classification block is generated
// FROM this map. Tests in this module enforce: coverage 100% of
// BUILTIN_REGISTRY, uniqueness, no extras, rationale on every non-Pure.
//
// Role semantics:
// - Pure   — deterministic compute on in-program values (no ingress/egress,
//            no persistent-state effect). Parsing already-present bytes is
//            Pure.
// - Source — brings data from beyond the expression boundary INTO the
//            program: external services, files, env, wall clock, entropy,
//            AND the runtime's own persistent stores (state reads carry
//            provenance).
// - Lift   — raises the clearance of its input for further flow: taint
//            sanitizers (redact/render/escape_*, the audit.rs vocabulary)
//            and one-way de-identifiers (hash_password, encrypt, digests).
// - Sink   — sends data beyond the expression boundary OUT: public
//            channels, network delivery, persistent state writes, host
//            effects.
//
// Label semantics (default_label — the clearance of data at the builtin's
// boundary by default; №316 proposal, refined by the Фаза 1 label-checker):
// - Public   — safe for public channels (sanitized outputs, stdout)
// - Internal — program/user data inside the perimeter (local files, DB,
//              persistent stores, untrusted user input)
// - Secret   — secrets and biometrics (env/secret, keys, plaintext
//              credentials, voiceprints — GDPR Art. 9)
// - Network  — data crossing the network boundary (external services)
//
// Reversibility semantics (the EFFECT, not the function):
// - Pure         — no external effect to undo (local compute)
// - Reversible   — external/persistent effect that CAN be undone
// - Irreversible — external/persistent effect that CANNOT be undone
//                  (delivery, host exec, destructive deletes)

/// Data-clearance label at the builtin boundary (№316 proposal;
/// refined by the Фаза 1 label-checker per план v2 §16.2).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Label {
    Public,
    Internal,
    Secret,
    Network,
}

impl Label {
    pub fn as_str(&self) -> &'static str {
        match self {
            Label::Public => "public",
            Label::Internal => "internal",
            Label::Secret => "secret",
            Label::Network => "network",
        }
    }
}

/// Data-flow role of a builtin (№316, устав §11 Шаг 3).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Pure,
    Source,
    Lift,
    Sink,
}

impl Role {
    pub fn as_str(&self) -> &'static str {
        match self {
            Role::Pure => "pure",
            Role::Source => "source",
            Role::Lift => "lift",
            Role::Sink => "sink",
        }
    }
}

/// Undoability of the builtin's external effect (№316).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Reversibility {
    Pure,
    Reversible,
    Irreversible,
}

impl Reversibility {
    pub fn as_str(&self) -> &'static str {
        match self {
            Reversibility::Pure => "pure",
            Reversibility::Reversible => "reversible",
            Reversibility::Irreversible => "irreversible",
        }
    }
}

/// Classification of one builtin (№316): role × default label ×
/// reversibility + one-sentence rationale for every non-Pure role.
#[derive(Debug, Clone, Copy)]
pub struct BuiltClass {
    pub role: Role,
    pub default_label: Label,
    pub reversibility: Reversibility,
    pub rationale: &'static str,
}

/// One classified registry entry.
#[derive(Debug, Clone, Copy)]
pub struct BuiltClassEntry {
    pub name: &'static str,
    pub class: BuiltClass,
}

/// Classification lookup — linear scan over a small static array; the map
/// is compile-time data, uniqueness is test-enforced.
pub fn classify(name: &str) -> Option<&'static BuiltClass> {
    BUILTIN_CLASSES
        .iter()
        .find(|e| e.name == name)
        .map(|e| &e.class)
}

/// SSOT map: имя → BuiltClass for EVERY registered builtin (№316).
pub static BUILTIN_CLASSES: &[BuiltClassEntry] = &[
{ENTRIES}
];

// ── SQL-argument positions (№831, the H-2 finding of the merged audit
//    `24fde8a`, the wave-70 dispatch) ────────────────────────────────
//
// The SQL_DYNAMIC gate's SSOT: for every builtin whose execution feeds an
// SQL template into the engine, the position of that template argument.
// The gate — `audit.rs::check_sql_dynamic`, the ONE body both contours
// consume (`mlog audit` calls it directly; the compile path rides it
// through `audit_category_a` — semantic.rs №98 and lib.rs
// enforce_compile_gates) — reads THIS table, never a name list: a new
// SQL carrier classifies itself HERE and the gate covers it by
// construction.
//
// `db_insert` is deliberately NOT in this table: its SQL is CONSTRUCTED
// internally from the table/column IDENTIFIERS (db_ops.rs), not passed
// as a template — the identifiers carry their own arm of the same gate
// (the table literal-only rule + the untrusted-structure taint refusal)
// plus the runtime `quote_identifier` hardening.
pub static SQL_ARG_POSITIONS: &[(&str, usize)] = &[
    ("query", 0),
    ("query_row", 0),
    ("query_scalar", 0),
    ("db_execute", 0),
    // №1034 (ADR-0225): the external pg lane joins the same SSOT — the
    // compile-time literal gate covers every SQL carrier by construction.
    ("pg_query", 0),
    ("pg_query_one", 0),
    ("pg_exec", 0),
    // pg_txn's SQL arrives as a LIST (its own arm in check_sql_dynamic);
    // the grant handle occupies arg 0 on the granted forms.
    ("db_execute_with_grant", 1),
    ("pg_exec_with_grant", 1),
];

/// The SQL-template position for `name`, or `None` when the builtin does
/// not take SQL (№831: the gate covers ALL classified SQL carriers — 5/5,
/// not the №544 pair).
pub fn sql_arg_position(name: &str) -> Option<usize> {
    SQL_ARG_POSITIONS
        .iter()
        .find(|(n, _)| *n == name)
        .map(|(_, pos)| *pos)
}



#[cfg(test)]
// №475: the test mods exercise the REAL filesystem for fixtures — the
// ratchet targets production I/O (see clippy.toml).
#[allow(clippy::disallowed_methods)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    /// Source-level registry names — NOT the cfg-filtered compiled registry:
    /// the classification map is complete at the source level, while
    /// BUILTIN_REGISTRY at runtime is feature-gated (video/voice/vec... are
    /// cfg'd out under default features). include_str! keeps the tests
    /// feature-independent (№316 coverage is a source-level contract).
    fn registry_source_names() -> HashSet<String> {
        let src = include_str!("builtins/registry.rs");
        let mut out = HashSet::new();
        let mut rest = src;
        while let Some(i) = rest.find("spec!(\"") {
            let after = &rest[i + 7..];
            if let Some(j) = after.find('"') {
                let line_start = rest[..i].rfind('\n').map(|p| p + 1).unwrap_or(0);
                let line_end = rest[i..].find('\n').map(|p| i + p).unwrap_or(rest.len());
                let line = &rest[line_start..line_end];
                let code = line.split("//").next().unwrap_or(line);
                if code.contains("spec!(") {
                    out.insert(after[..j].to_string());
                }
            }
            rest = &rest[i + 7..];
        }
        out
    }

    fn registry_names() -> HashSet<String> {
        registry_source_names()
    }

    /// №316 «Сделано, когда» (а): every registered builtin is classified.
    #[test]
    fn coverage_every_registered_builtin_is_classified() {
        let map: HashSet<&str> = BUILTIN_CLASSES.iter().map(|e| e.name).collect();
        let missing: Vec<String> = registry_names()
            .into_iter()
            .filter(|n| !map.contains(n.as_str()))
            .collect();
        assert!(
            missing.is_empty(),
            "builtins without classification ({}): {:?}",
            missing.len(),
            missing
        );
    }

    /// №316 «Сделано, когда» (а): the map has no extra names.
    #[test]
    fn no_extra_names() {
        let registry = registry_names();
        let extras: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .map(|e| e.name)
            .filter(|n| !registry.contains(*n))
            .collect();
        assert!(
            extras.is_empty(),
            "classified names not in registry: {:?}",
            extras
        );
    }

    /// №316 «Сделано, когда» (а): rationale on every non-Pure entry.
    #[test]
    fn rationale_on_every_non_pure() {
        let bad: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .filter(|e| e.class.role != Role::Pure && e.class.rationale.trim().is_empty())
            .map(|e| e.name)
            .collect();
        assert!(bad.is_empty(), "non-Pure without rationale: {:?}", bad);
    }

    /// №316: uniqueness of the map (one class per name).
    #[test]
    fn map_is_unique() {
        let mut seen = HashSet::new();
        let dupes: Vec<&str> = BUILTIN_CLASSES
            .iter()
            .map(|e| e.name)
            .filter(|n| !seen.insert(*n))
            .collect();
        assert!(dupes.is_empty(), "duplicate classifications: {:?}", dupes);
    }

    /// №831 (H-2): every SQL-argument position names a REGISTERED builtin
    /// that is classified in the map — the gate's SSOT cannot name a
    /// phantom function.
    #[test]
    fn sql_positions_name_registered_classified_builtins() {
        let registry = registry_names();
        let map: HashSet<&str> = BUILTIN_CLASSES.iter().map(|e| e.name).collect();
        for (name, _) in SQL_ARG_POSITIONS {
            assert!(
                registry.contains(*name),
                "SQL_ARG_POSITIONS names '{}' — not in the registry source",
                name
            );
            assert!(
                map.contains(name),
                "SQL_ARG_POSITIONS names '{}' — not classified in BUILTIN_CLASSES",
                name
            );
        }
    }

    /// №831 (H-2): the position table is unique and covers the audited
    /// SQL surface — the five SQL carriers of the merged audit (4 at arg
    /// 0, db_execute_with_grant at arg 1). A NEW SQL carrier must join
    /// THIS table (the gate consumes it) — dropping below the audited
    /// five is the H-2 regression.
    #[test]
    fn sql_positions_unique_and_complete() {
        let mut seen = HashSet::new();
        for (name, _) in SQL_ARG_POSITIONS {
            assert!(seen.insert(*name), "duplicate SQL position: {}", name);
        }
        for name in [
            "query",
            "query_row",
            "query_scalar",
            "db_execute",
            "db_execute_with_grant",
        ] {
            assert!(
                sql_arg_position(name).is_some(),
                "{} lost its SQL position — the H-2 gate regression",
                name
            );
        }
        assert_eq!(sql_arg_position("db_execute_with_grant"), Some(1));
        for name in ["query", "query_row", "query_scalar", "db_execute"] {
            assert_eq!(sql_arg_position(name), Some(0));
        }
        assert_eq!(
            sql_arg_position("db_insert"),
            None,
            "db_insert is NOT a template carrier — its identifiers carry the separate arm"
        );
        assert_eq!(sql_arg_position("format"), None);
    }

    /// №316: the named minimum classes from the issue are present.
    #[test]
    fn issue_minimum_classes() {
        let expect_sink = [
            "http_post",
            "write_file",
            "send_message",
            "print",
            "db_execute",
            "tts_send",
        ];
        for n in expect_sink {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.role, Role::Sink, "{} must be a Sink", n);
        }
        let expect_source = ["http_get", "env", "json_body", "form_data", "query_param"];
        for n in expect_source {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.role, Role::Source, "{} must be a Source", n);
        }
        for n in ["exec", "git_push", "delete_file"] {
            let c = classify(n).unwrap_or_else(|| panic!("{}", n));
            assert_eq!(c.reversibility, Reversibility::Irreversible, "{}", n);
        }
        let redact = classify("redact").unwrap();
        assert_eq!(
            redact.role,
            Role::Lift,
            "redact — taint-sanitizer lift (ADR-0136)"
        );
    }

    /// №316: Sink/Source/Lift/Pure distribution is sane (sanity counts,
    /// guards against a silent default Pure swallowing the risky surface).
    #[test]
    fn distribution_sanity() {
        let n = |r: Role| BUILTIN_CLASSES.iter().filter(|e| e.class.role == r).count();
        assert!(n(Role::Sink) >= 60, "sinks: {}", n(Role::Sink));
        assert!(n(Role::Source) >= 40, "sources: {}", n(Role::Source));
        assert!(n(Role::Lift) >= 5, "lifts: {}", n(Role::Lift));
        assert!(n(Role::Pure) >= 200, "pure: {}", n(Role::Pure));
    }

    /// №316 «Сделано, когда» (б): the REFERENCE.md classification block is
    /// regenerated from THIS map and matches it exactly (doc cannot drift).
    #[test]
    fn reference_classification_block_matches_map() {
        let manifest = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
        let path = std::path::Path::new(&manifest).join("REFERENCE.md");
        let reference = std::fs::read_to_string(&path).unwrap_or_default();
        let begin = "BEGIN GENERATED BUILTIN CLASSIFICATION";
        let end = "END GENERATED BUILTIN CLASSIFICATION";
        let (block, found) = match (reference.find(begin), reference.find(end)) {
            (Some(b), Some(e)) if b < e => (&reference[b..e], true),
            _ => ("", false),
        };
        assert!(
            found,
            "REFERENCE.md must contain the classification block markers"
        );

        let mut expected =
            String::from("| Builtin | Role | Default label | Reversibility |\n|---|---|---|---|\n");
        for e in BUILTIN_CLASSES {
            let role = e.class.role.as_str();
            let label = e.class.default_label.as_str();
            let rev = e.class.reversibility.as_str();
            if e.class.rationale.is_empty() {
                expected.push_str(&format!(
                    "| `{}` | {} | {} | {} | — |\n",
                    e.name, role, label, rev
                ));
            } else {
                expected.push_str(&format!(
                    "| `{}` | {} | {} | {} | {} |\n",
                    e.name, role, label, rev, e.class.rationale
                ));
            }
        }

        let block_rows: Vec<String> = block
            .lines()
            .filter(|l| l.starts_with("| `"))
            .map(|l| l.trim_end().to_string())
            .collect();
        let expected_rows: Vec<String> = expected
            .lines()
            .skip(2)
            .map(|l| l.trim_end().to_string())
            .collect();
        assert_eq!(
            block_rows.len(),
            expected_rows.len(),
            "REFERENCE block row count {} != map count {}",
            block_rows.len(),
            expected_rows.len()
        );
        for (got, want) in block_rows.iter().zip(expected_rows.iter()) {
            assert_eq!(got, want, "REFERENCE block row drift");
        }
    }
}
'''

# ── Curated overrides: name -> (role, label, reversibility, rationale) ──
OVERRIDES = {
    # ── io ──
    "print": ("Sink", "Public", "Irreversible", "prints to the public stdout channel — SECRET_LEAK semantics (№157), cannot be unsaid"),
    "read_file": ("Source", "Internal", "Pure", "ingests external file content into the program (input by provenance)"),
    "read_file_or": ("Source", "Internal", "Pure", "the №507 explicit-silence twin of read_file — ingests file content with the caller's default on a missing file (input by provenance; the loud branches shared with read_file)"),
    "write_file": ("Sink", "Internal", "Reversible", "writes persistent local state (undoable by file deletion)"),
    "append_file": ("Sink", "Internal", "Reversible", "appends to persistent local state (undoable by truncation)"),
    "delete_file": ("Sink", "Internal", "Irreversible", "destroys a local file with no undo path (issue minimum list)"),
    "file_exists": ("Source", "Internal", "Pure", "reads filesystem metadata (state probe)"),
    "list_dir": ("Source", "Internal", "Pure", "reads filesystem directory state"),
    "exec": ("Sink", "Internal", "Irreversible", "arbitrary host command execution — external effect on the host that cannot be undone (issue minimum list)"),
    "exec_argv": ("Sink", "Internal", "Irreversible", "argv-form of exec — same irreversible host effect"),
    "git_push": ("Sink", "Network", "Irreversible", "pushes to a remote repository — external, non-undoable effect (issue minimum list)"),
    "mcp_call": ("Source", "Network", "Pure", "ingests untrusted MCP tool output — UserInput taint by ADR-0132 D3"),
    "mcp_list_tools": ("Source", "Network", "Pure", "ingests external tool metadata over MCP (not tainted per ADR-0132, still external ingress)"),
    # №595 (Волна 30): the UTC calendar surface — now_unix reads the wall
    # clock, which is the №316 Source semantics (an explicit override, not
    # the silent default; the `time` category is not risky, so without
    # this row the generator would stamp it Pure).
    "now_unix": ("Source", "Internal", "Pure", "reads the wall clock — the epoch-seconds read carries provenance (the №316 Source semantics: wall clock); the UTC-facing twin of now()"),
    # ── web ──
    "respond": ("Sink", "Public", "Irreversible", "writes the HTTP response — public channel, cannot be unsent"),
    "respond_html": ("Sink", "Public", "Irreversible", "writes the HTTP response as HTML — public channel (escaping contract)"),
    # №565 (drift repair: the rows existed in builtins_classification.rs but
    # never made it into this curated table — the generator refused to run,
    # found by №590 when regenerating for normal_sample).
    "respond_html_status": ("Sink", "Public", "Irreversible", "№565: the explicit (status, body) HTML response — the same public-channel sink as respond_html (the explicit name is not a bypass)"),
    "respond_html_doc": ("Sink", "Public", "Irreversible", "№565: the explicit (title, body) HTML document response — the same public-channel sink as respond_html (the explicit name is not a bypass)"),
    "set_header": ("Pure", "Internal", "Pure", "the application response headers (N7, gh#1217) — a pure value transform on the HttpResponse: the allowlist (Cache-Control/ETag/Content-Type/Location/Content-Disposition), the CR/LF refusal and the static tainted-value lane are the gates; the protective headers stay the middleware's duty (N8)"),
    "form_data": ("Source", "Internal", "Pure", "ingests untrusted user form input — UserInput taint (№201 vocabulary)"),
    "json_body": ("Source", "Internal", "Pure", "ingests untrusted request body — UserInput taint"),
    "query_param": ("Source", "Internal", "Pure", "ingests untrusted request query parameter — UserInput taint"),
    "request_header": ("Source", "Internal", "Pure", "ingests the untrusted request header (N2, gh#1211) — UserInput taint"),
    "html_select": ("Source", "Internal", "Pure", "ingests untrusted HTML, returns the matched elements (N5, gh#1215, ADR-0192) — every result string (tag/text/attrs/html) carries UserInput taint"),
    "html_text": ("Source", "Internal", "Pure", "ingests untrusted HTML, returns the normalized text (N5, gh#1215, ADR-0192) — the result carries UserInput taint; script/style never contribute"),
    "html_links": ("Source", "Internal", "Pure", "ingests untrusted HTML, returns absolute http/https links (N5, gh#1215, ADR-0192) — the results carry UserInput taint; other schemes are dropped"),
    "feed_parse": ("Source", "Internal", "Pure", "ingests untrusted XML (RSS 2.0 / Atom 1.0), returns the feed items (N6, gh#1216, ADR-0192) — every result string carries UserInput taint; DTD/entities are never expanded (XXE-safe by the XML5 grammar)"),
    "sitemap_parse": ("Source", "Internal", "Pure", "ingests untrusted XML (the urlset / sitemapindex shapes), returns {loc, lastmod} entries (N6, gh#1216, ADR-0192) — the results carry UserInput taint"),
    "xml_parse": ("Source", "Internal", "Pure", "ingests untrusted XML, returns the general XmlNode tree (N6, gh#1216, ADR-0192) — the results carry UserInput taint; DTD/entities never expanded, the depth/node caps are loud"),
    "ct_eq": ("Pure", "Internal", "Pure", "constant-time string equality (N2, gh#1211) — the accumulator never short-circuits on a differing byte"),
    "request_body": ("Source", "Internal", "Pure", "alias of json_body — untrusted request body ingress"),
    "redact": ("Lift", "Public", "Pure", "taint-sanitizer — removes Secret taint (mask before sink, ADR-0136; audit.rs redact_result_taint)"),
    "escape_html": ("Lift", "Public", "Pure", "HTML-escapes its input — taint-sanitizer per audit.rs (Sanitized)"),
    "escape_js": ("Lift", "Public", "Pure", "JS-escapes its input — sanitizer family of escape_html"),
    "escape_json": ("Lift", "Public", "Pure", "JSON-escapes its input — sanitizer family of escape_html"),
    "render": ("Lift", "Public", "Pure", "template render — sanitizer for the escaped positions, conductor for the raw ones ({{{ }}} requires an Html-typed parameter, №685)"),
    "html_render": ("Lift", "Public", "Pure", "sanitizing HTML render — output is public-safe"),
    "template_render": ("Lift", "Public", "Pure", "auto-escaped template rendering — output is public-safe"),
    "http_get": ("Source", "Network", "Pure", "ingests external network data (SSRF-guarded, №130)"),
    "http_post": ("Sink", "Network", "Irreversible", "transmits program data to an external endpoint — cannot be unsent (issue minimum list)"),
    "http_post_multipart": ("Sink", "Network", "Irreversible", "multipart upload to an external endpoint — same egress as http_post"),
    "http_download": ("Source", "Network", "Reversible", "ingests remote bytes to a local file (network ingress with a disk side-effect)"),
    "require": ("Source", "Internal", "Pure", "reads and enforces request context (auth/rate precondition state)"),
    "server_path_param": ("Source", "Internal", "Pure", "ingests untrusted request path parameter — UserInput taint"),
    "web_search": ("Source", "Network", "Pure", "ingests external search results"),
    "geo_ip": ("Source", "Network", "Pure", "ingests external geolocation data"),
    "weather": ("Source", "Network", "Pure", "ingests external weather data"),
    "weather_forecast": ("Source", "Network", "Pure", "ingests external forecast data"),
    "geo_distance": ("Pure", "Public", "Pure", "pure spherical math on coordinates"),
    # ── db / event ──
    "query": ("Source", "Internal", "Pure", "reads the program's persistent DB (state input with provenance)"),
    "db_execute": ("Sink", "Internal", "Irreversible", "arbitrary SQL write against the persistent DB — destructive statements are non-undoable (issue minimum list)"),
    # №1034 (ADR-0225): the EXTERNAL Postgres lane — the same posture the
    # embedded db lane carries, the foreign-schema labels joined.
    "pg_connect": ("Sink", "Internal", "Reversible", "№1034 opens the EXTERNAL Postgres connection — the DSN env NAME leaves, the value rides the secret lane (ADR-0225 §dsn); replace-the-slot semantics"),
    "pg_query": ("Source", "Secret", "Pure", "№1034 reads the EXTERNAL Postgres — rows carry db_private + the schema-joined №1032 user labels (the whole-value posture, ADR-0225 §rows)"),
    "pg_query_one": ("Source", "Secret", "Pure", "№1034 the FIRST row of the external read lane — the same labeled posture (empty → the loud refusal, never a silent Unit)"),
    "pg_exec": ("Sink", "Internal", "Irreversible", "№1034 arbitrary SQL write against the EXTERNAL Postgres — destructive statements are non-undoable (n52; the shared sink-walk gate)"),
    "pg_exec_with_grant": ("Sink", "Internal", "Irreversible", "№1034 the granted write lane — the ledger consumption at the call; the destructive license IS the grant"),
    # №1035 (ZG-4, issue #2140, ADR-0227): the WebSocket surface — the
    # handler sources and the room sinks (the curated roles; the coverage
    # machine judges the rosters against THESE verdicts).
    "ws_message": ("Source", "Internal", "Pure", "the inbound WebSocket frame text — UserInput taint (Untrusted by construction; ADR-0227 §4)"),
    "ws_conn_id": ("Source", "Internal", "Pure", "the server-generated connection id — not attacker-controlled"),
    "ws_room": ("Source", "Internal", "Pure", "the connection's current room name — server state read"),
    "ws_join": ("Sink", "Internal", "Reversible", "the room membership write — ws_leave undoes it"),
    "ws_leave": ("Sink", "Internal", "Reversible", "clears the room membership"),
    "ws_send": ("Sink", "Public", "Irreversible", "writes the WebSocket frame to the connected peer — the own-channel egress, cannot be unsent (ADR-0227 §4)"),
    "ws_broadcast": ("Sink", "Network", "Irreversible", "writes the WebSocket frame to every connection in the room — cross-peer delivery, cannot be unsent (ADR-0227 §4)"),
    "pg_txn": ("Sink", "Internal", "Irreversible", "№1034 the transaction unit — BEGIN/COMMIT atomic, a mid-way failure rolls back; the per-element destructive scan"),
    "db_insert": ("Sink", "Internal", "Irreversible", "parameterized INSERT into the declared db (the DbAccess lane path, №409/№783; №820 registry sync) — persistent write"),
    "query_scalar": ("Source", "Internal", "Pure", "VM-native DB read — state input"),
    "query_row": ("Source", "Internal", "Pure", "VM-native DB read — state input"),
    "event_count": ("Source", "Internal", "Pure", "VM-native event-log read — state input"),
    "events_since": ("Source", "Internal", "Pure", "VM-native event-log read — state input"),
    "event_sum": ("Source", "Internal", "Pure", "VM-native event-log aggregation — state input"),
    # ── system / env ──
    "env": ("Source", "Secret", "Pure", "ingests environment secrets — Secret taint (audit.rs)"),
    # №481: the explicit-silence twin of env — same Source/Secret posture
    # (the read is still an environment ingest; the fallback firing is
    # audit-logged on stderr, the VALUE is never logged).
    "env_or": ("Source", "Secret", "Pure", "env read with an explicit silent default (the _or name carries the semantics, 481) — environment ingest, Secret taint"),
    "secret": ("Source", "Secret", "Pure", "materializes a Secret value — Secret taint (№172)"),
    "replay_snapshot": ("Source", "Internal", "Pure", "reads runtime snapshot state"),
    "policy_check": ("Source", "Internal", "Pure", "reads runtime policy state"),
    # ── crypto ──
    "hash_password": ("Lift", "Public", "Pure", "one-way de-identification of a password — output is safe for storage (argon2)"),
    "verify_password": ("Pure", "Secret", "Pure", "local credential comparison — handles secrets, no egress"),
    # №1040 (ZG-9, issue #2145, ADR-0231): the streaming POST — the
    # egress rides the №874 gate + the SSRF pinning (the http_post
    # posture); the limits are the signature.
    "http_post_stream_open": ("Sink", "Network", "Irreversible", "opens the streaming POST — the request leaves the process (the №874 gate, the SSRF pinning, redirect-none); cannot be unsent"),
    "http_post_stream_next": ("Source", "Internal", "Reversible", "reads the next chunk — the response payload is user-input taint; the byte budget is enforced per read"),
    "http_post_stream_close": ("Sink", "Internal", "Reversible", "releases the stream slot — the summary of the read bytes/chunks"),
    # №1036 (ZG-5, issue #2141, ADR-0228): the telemetry surface — the
    # confidentiality-only observability lane (the curated roles; the
    # coverage machine judges the rosters against THESE verdicts).
    "log_info": ("Sink", "Public", "Irreversible", "writes the info-level record to the process journal — a log line cannot be unsent; the labeled fields refuse [CLEARANCE] (ADR-0228 §2)"),
    "log_warn": ("Sink", "Public", "Irreversible", "writes the warn-level record to the process journal — same lane contract as log_info"),
    "log_error": ("Sink", "Public", "Irreversible", "writes the error-level record to the process journal — same lane contract as log_info"),
    "metric_counter": ("Sink", "Public", "Irreversible", "increments the process metric — the aggregate carries the delta into the journal; no decrement surface, cannot be unsent"),
    "metric_histogram": ("Sink", "Public", "Irreversible", "records one histogram observation — the value enters the aggregate and the journal; cannot be unsent"),
    "trace_span": ("Sink", "Public", "Irreversible", "records one span point in the journal — cannot be unsent; the labeled fields refuse [CLEARANCE]"),
    # №1059 (ZG-2, issue #2207, ADR-0233): the metric READ seam — the
    # perimeter data carries the reserved `internal` word (the release is
    # the explicit №1032 row); the name argument obeys the constant-name
    # rule ([TELEMETRY_NAME_TAINT]). Pure, not Reversible: a read has no
    # external effect to undo — the job_list precedent.
    "metric_get": ("Source", "Internal", "Pure", "reads the named process metric aggregate — perimeter data carrying the reserved `internal` word; the release is the explicit №1032 row (ADR-0233)"),
    "metric_list": ("Source", "Internal", "Pure", "lists this process's metric names — the same reserved-word contract, names only, no payloads"),
    # №1037 (ZG-6, issue #2142, ADR-0229): the durable job queue — the
    # persistence-lane payload gate rides sink_kind "memory".
    "job_enqueue": ("Sink", "Public", "Irreversible", "the durable enqueue — the payload persists beyond the process (sink_kind memory: the confidential labels and the UNTRUSTED integrity refuse; the №1032 rows judge the user dimension)"),
    "job_poll": ("Source", "Internal", "Reversible", "claims the oldest pending job — the read-back carries the payload that was Public-gated at the enqueue"),
    "job_ack": ("Sink", "Internal", "Reversible", "settles the claimed job — the !ok path returns it to pending until the DLQ budget exhausts"),
    "on_job": ("Sink", "Internal", "Reversible", "records the handler binding — the loud replace event; the auto-dispatch attaches to this registry"),
    "job_list": ("Source", "Internal", "Pure", "the queue snapshot — the ids/statuses/attempts, no payloads"),
    # №1058 (ZG-10, issue #2206, ADR-0234): the lease sweep — the same
    # read-back posture as job_poll (the ids feed the [JOB_ACK_STALE] proof).
    "job_reap": ("Source", "Internal", "Reversible", "the lease sweep — the expired claims return to pending ([JOB_LEASE_EXPIRED] per job); the returned ids feed the [JOB_ACK_STALE] proof"),
    "encrypt": ("Lift", "Public", "Pure", "ciphertext is safe for untrusted channels — sensitivity lifted (AES-GCM)"),
    "decrypt": ("Pure", "Secret", "Pure", "produces Secret plaintext from ciphertext (label-raising transform)"),
    "generate_key": ("Source", "Secret", "Pure", "materializes a fresh Secret from CSPRNG entropy"),
    "sha256": ("Lift", "Public", "Pure", "one-way digest — de-identifies its input (used to hash secrets)"),
    "hmac_sha256": ("Lift", "Public", "Pure", "keyed digest — de-identifies its input; the KEY position (arg0) is Private-recommended — pass the key as Secret (accepted since №807/B2, the material stays in the Zeroizing buffer)"),
    "hex_encode": ("Pure", "Public", "Pure", "deterministic byte-to-text encoding"),
    "hex_decode": ("Pure", "Public", "Pure", "deterministic text-to-byte decoding"),
    "base64_encode": ("Pure", "Public", "Pure", "deterministic encoding — transport, NOT a sanitizer"),
    "base64_decode": ("Pure", "Public", "Pure", "deterministic decoding"),
    # ── llm (role = Source per ADR-0117 untrusted output; prompt-egress dual noted) ──
    "call_llm": ("Source", "Network", "Pure", "ingests untrusted model output (LlmOutput taint, ADR-0117); DUAL: the prompt is transmitted to an external provider — №317 corpus must cover prompt-egress"),
    "call_claude": ("Source", "Network", "Pure", "ingests untrusted model output (LlmOutput taint); DUAL: prompt egress to provider"),
    "call_llm_schema": ("Source", "Network", "Pure", "ingests schema-validated (still untrusted) model output; DUAL: prompt egress"),
    "llm_usage": ("Source", "Internal", "Pure", "reads LLM usage accounting state"),
    "llm_failover_events": ("Source", "Internal", "Pure", "reads the LLM failover event ring (№1062 telemetry; process observability, never program-writable)"),
    "llm_last_finish_reason": ("Source", "Internal", "Pure", "reads the last observed LLM finish_reason (№757 truncation probe) — no provider contact"),
    "llm_stream_open": ("Source", "Network", "Pure", "opens an external SSE stream — ingests untrusted model output; DUAL: prompt egress"),
    "llm_stream_next": ("Source", "Network", "Pure", "ingests the next untrusted model chunk from the external stream"),
    "llm_stream_close": ("Sink", "Network", "Reversible", "closes the external stream (cleanup effect, no data egress)"),
    "json_validate": ("Pure", "Public", "Pure", "deterministic validation of an in-program value"),
    # ── memory / kv / session persistence ──
    "kv_set": ("Sink", "Internal", "Reversible", "persists to the program KV store (redact-before-persist per ADR-0136 applies)"),
    # №1061 (MX-001, issue #2211): the Markdown memory provider — the same
    # internal-state lanes the KV family rides, over named md sections.
    "md_context_read": ("Source", "Internal", "Pure", "reads a named section of the context markdown — state input"),
    "md_context_write": ("Sink", "Internal", "Reversible", "atomically upserts a markdown section (tmp+fsync+rename; undoable by file edit; redact-before-persist per ADR-0136 applies)"),
    "md_journal_append": ("Sink", "Internal", "Reversible", "appends to the journal markdown (append-only, fsync; undoable by file edit; redact-before-persist per ADR-0136 applies)"),
    "md_flush": ("Sink", "Internal", "Pure", "fsync barrier over the touched markdown paths — durability only, no new state"),
    "kv_get": ("Source", "Internal", "Pure", "reads the program KV store — state input"),
    "kv_delete": ("Sink", "Internal", "Irreversible", "destroys a persisted KV entry — no undo"),
    "kv_exists": ("Source", "Internal", "Pure", "reads KV store state"),
    "kv_list": ("Source", "Internal", "Pure", "reads KV store state"),
    "mem_set": ("Sink", "Internal", "Reversible", "persists to long-term memory store"),
    "mem_get": ("Source", "Internal", "Pure", "reads long-term memory store"),
    "mem_delete": ("Sink", "Internal", "Irreversible", "destroys a memory entry — no undo"),
    "memorize": ("Sink", "Internal", "Reversible", "alias of kv_set — persists to the memory store"),
    "recall_top_k": ("Source", "Internal", "Pure", "reads the backend-local memory store (top-k search; Bug #530 — registered so the VM compiles the name both backends intercept)"),
    "session_set": ("Sink", "Internal", "Reversible", "persists web session state"),
    "session_get": ("Source", "Internal", "Pure", "reads web session state"),
    "session_clear": ("Sink", "Internal", "Irreversible", "wipes session state — no undo"),
    "session_login": ("Sink", "Internal", "Reversible", "creates a session in the process-global registry and records session.create in the Action Ledger (№348, ADR-0172; credentials are NOT verified — no server user-store, loud boundary)"),
    "session_logout": ("Sink", "Internal", "Reversible", "ends the session — removes it from the registry and records session.end (SESSION_UNKNOWN on unknown/ended; №348)"),
    "session_duty_enter": ("Sink", "Internal", "Reversible", "switches the session into duty (background) mode — runtime half of the duty-profile carrier, records session.duty_enter (№348/ADR-0172; the static enforcement is №349)"),
    "session_duty_exit": ("Sink", "Internal", "Reversible", "leaves duty (background) mode, records session.duty_exit (№348/ADR-0172)"),
    "session_wake": ("Sink", "Internal", "Reversible", "enqueues a wake event with a closed source vocabulary (keyword|event|schedule — schedule strictly via the №418 cron payload-dispatch), records session.wake (№348)"),
    "session_poll_wake": ("Source", "Internal", "Pure", "dequeues the oldest wake (FIFO) — reads the session's own queue, records session.wake_delivered; Unit when empty (№348)"),
    "session_interrupt": ("Sink", "Internal", "Reversible", "enqueues a typed-priority interrupt (low|normal|high|critical), records session.interrupt (№348/ADR-0172 §4.2)"),
    "session_take_interrupt": ("Source", "Internal", "Pure", "takes the highest-priority pending interrupt (FIFO within) — the №352 preemption lever; every take is ledger-recorded so preemption loses no audit (№348)"),
    # Naryad 350: the typed Memory<K> layer (the "memory" category rows).
    "memory_open": ("Source", "Internal", "Reversible", "returns the Memory<K> container handle — the ingress of the typed-memory surface; a private open is consent-gated INSIDE (active consent for memory:<subject>, №335 — the db_execute_with_grant capability precedent); records memory.open (№350)"),
    "memory_put": ("Pure", "Public", "Pure", "writes a text entry under the container-handle capability (the handle exists only through the consent-gated memory_open — the db_execute_with_grant precedent: the №325 static clearance does not apply, the authority is enforced at runtime); private entries are AES-GCM encrypted at rest; derived-from parents must exist; the №445 opts Struct {priority?, decay_rate?, ttl_secs?} sets the activation attributes; records memory.put (№350)"),
    "memory_read": ("Source", "Internal", "Reversible", "THE AUDITED READ SINK: public returns String, private returns Secret — print refuses it and redact() (№326/ADR-0136) is the only egress; records memory.read (№350)"),
    "memory_keys": ("Source", "Internal", "Pure", "lists the container's keys (metadata only; audited) (№350)"),
    "memory_provenance": ("Source", "Internal", "Pure", "reads the derived-from parent keys of one entry — the raw material of the №351 derived graph; records memory.provenance (№350)"),
    "memory_export": ("Sink", "Internal", "Irreversible", "file-egress sink through the io sandbox — private entries REFUSE (MEMORY_REDACT_REQUIRED: №326 is the only private egress path); records memory.export (№350)"),
    # Naryad 351: the derived-graph surfaces (ADR-0173 §3.6).
    "memory_cascade_preview": ("Source", "Internal", "Pure", "computes the cascade plan READ-ONLY ({closure, blocked_by}) — the №280 dry-run discipline: preview before any grant is touched; when blocked_by is empty the would-delete set IS the closure; records memory.cascade_preview (№351/ADR-0173 §3.2)"),
    "memory_retain": ("Sink", "Internal", "Reversible", "pins the descendant closure of the key (the CASCADE retain) against cascading forgetting — a retained node inside a forget closure VETOES the whole forget (fail-closed, ADR-0173 §3.3); records memory.retain (№351)"),
    "memory_release": ("Sink", "Internal", "Reversible", "unpins the descendant closure of the key — the surgical idempotent inverse of memory_retain; records memory.release (№351/ADR-0173 §3.3)"),
    "memory_retained": ("Source", "Internal", "Pure", "lists the pinned keys of the container (sorted introspection; audited) (№351)"),
    "memory_forget_cascade": ("Sink", "Internal", "Irreversible", "THE GRANT-GATED CASCADE FORGET (ADR-0173 §3.4): the ADR-0155 linear action — GRANT_MISSING without a grant, scope memory:forget:<container_id>, grant_use consumption, the post-success irreversible.memory_forget ledger record; delete-class per №316; the delete set is the FULL descendant closure (provenance integrity by construction) and any retained node inside it vetoes the whole forget (MEMORY_RETAIN_PROTECTED)"),
    # Naryad 352: the duplex-channel surfaces (ADR-0174 §3.3).
    # №355 (registry В5 — Phase 5 «Embodied, sim-only», ADR-0159): the embodied surface.
    "device_open": ("Source", "Internal", "Reversible", "opens a SIM device handle over an `embodied-sim` registry record (the ADR-0163 SSOT; EMBODIED_BACKEND_UNKNOWN / EMBODIED_CLASS_MISMATCH otherwise — the contour is sim-only, fail-closed); the ingress of the embodied surface; records embodied.device_open (№355/ADR-0159)"),
    "bounds_attach": ("Sink", "Internal", "Reversible", "attaches (or replaces) the bounds formula on a device profile — the verbatim STL-style text stored OPAQUE (digests only outside the contour; private-by-default state, ADR-0159 §2.4.4); records embodied.bounds_attach (№355)"),
    "device_state": ("Source", "Internal", "Reversible", "reads the device introspection projection — {id, backend, bounds_present, bounds_digest}; the bounds text itself never surfaces; audited introspection (№355)"),
    "world_state": ("Source", "Secret", "Reversible", "snapshots the deterministic stage-A world state (step 0) — PRIVATE by default: the handle carries the private label (the Phase-1 lattice) and every materialization surface refuses it (WORLD_STATE_PRIVATE + audit, the №349 consistency); records embodied.world_state (№355/ADR-0159)"),
    "pose_make": ("Source", "Internal", "Reversible", "constructs a Pose handle — the numeric payload lives in the registry (the ADR-0114 opaque pattern, no geometry in Value); non-finite coordinates refuse loudly (№355)"),
    "trajectory_make": ("Source", "Internal", "Reversible", "constructs a Trajectory over Pose handles — empty and over-capacity trajectories refuse loudly (no silent truncation); a data constructor over the registry (№355)"),
    "goal_make": ("Source", "Internal", "Reversible", "declares a GoalPredicate — the verbatim text stored opaque, evaluated by the №356 monitor (not in №355) (№355)"),
    "chunk_make": ("Sink", "Internal", "Reversible", "binds a trajectory (and optional goal) to a device — WITHOUT a bounds formula the refusal is typed EMBODIED_UNBOUNDED (ADR-0159 §2.4.2: no unmonitored action, fail-closed); records embodied.chunk_make/chunk_denied (№355)"),
    "proof_seal": ("Sink", "Internal", "Reversible", "seals the signed Proof trace {hash(world), chunk, bounds, telemetry-digest, verdict, hash(sim)} — the stage-A verdict is PENDING by construction (the monitor lands with №356; no program-forged satisfied); the signature covers the canonical fields (the №343 contract); records embodied.proof_seal (№355)"),
    "proof_verify": ("Source", "Internal", "Reversible", "validates the Proof CONTRACT FIELDS only — signature integrity, verdict vocabulary, bounds/backend-pin resolution; execution/re-simulation is №356; audited introspection (records embodied.proof_verify) (№355)"),
    "duplex_open": ("Source", "Internal", "Reversible", "opens a duplex channel bound to ONE live session (№348 — SESSION_UNKNOWN otherwise, fail-closed); the priority word is the SESSION ladder (low|normal|high|critical, default normal); the ingress of the barge-in surface; records duplex.open (№352/ADR-0174 §3.3)"),
    "speak_start": ("Sink", "Internal", "Reversible", "starts the SPEAK directed flow — the barge-in engine: same-direction busy refuses (DUPLEX_BUSY), an opposite stream of rank <= incoming is PREEMPTED typed (InterruptedBy; equal wins), a higher-rank opposite refuses (DUPLEX_PREEMPT_DENIED); the text never enters the ledger (digest only); CONSENT-GATED (№428): an active `audio.speak` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.speak_denied`); records duplex.speak_start/preempt/interrupted (№352)"),
    "listen_start": ("Source", "Internal", "Reversible", "starts the LISTEN directed flow — the symmetric barge-in engine (same-direction DUPLEX_BUSY, opposite preempt typed when rank >= active, DUPLEX_PREEMPT_DENIED otherwise); CONSENT-GATED (№428): an active `audio.listen` grant is required — the refusal is typed `AUDIO_CONSENT_REQUIRED` and audited (`duplex.listen_denied`); records duplex.listen_start/preempt/interrupted (№352)"),
    "speak_stop": ("Sink", "Internal", "Reversible", "ends the active speak stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352)"),
    "listen_stop": ("Sink", "Internal", "Reversible", "ends the active listen stream — outcome Completed; an idle direction refuses loudly (DUPLEX_IDLE, fail-closed); records duplex.stop (№352)"),
    "duplex_state": ("Source", "Internal", "Pure", "reads the channel projection — both stream outcomes (metadata only, no content ever; audited introspection) (№352)"),
    # №440 (the forecasting domain): the timeseries surface over the
    # `timeseries` registry class (state: src/forecast.rs).
    "series_make": ("Source", "Internal", "Reversible", "constructs a SeriesHandle over the forecast registry — the numeric payload lives in src/forecast.rs (the ADR-0114 opaque pattern, no values in Value); the source label parses through the №322 lattice (over-tainting allowed, under-tainting impossible); the runtime's own persistent store read (provenance); records forecast.series_make (№440)"),
    "series_pull": ("Source", "Network", "Reversible", "the GRANT-GATED external series pull (№335/№390 contour): an ungrantable argument refuses BEFORE anything else; with an active grant the refusal is the documented no-source-backend gap (Устав §11 Шаг 3) — never a silent substitution; records forecast.pull_denied (№440)"),
    "forecast_next": ("Source", "Internal", "Reversible", "walks the `timeseries` degradation ladder (timesfm-2.5 -> statsforecast -> seasonal_naive) and stores the ForecastHandle with the prov block {window hash, rung/pin, degraded, horizon}; the JOINED source label transfers (LabelJoin — a forecast of a tainted series is tainted); skipped rungs are audited, never silent; records forecast.run (№440/ADR-0165)"),
    "forecast_state": ("Source", "Internal", "Pure", "reads the prov-block projection — {id, series, horizon, rung, pin, degraded, window_hash, label, note, skipped}; metadata and digests only, NO points (the device_state precedent); audited introspection (№440)"),
    "forecast_points": ("Source", "Internal", "Pure", "THE gated data projection {points, p10, p50, p90} — a tainted forecast refuses fail-closed with the typed FORECAST_TAINTED stamp + the forecast.denied ledger record (the №322/№325 lattice; the №428 posture: no silent egress AND no silent refusal) (№440)"),
    "authenticate": ("Pure", "Secret", "Pure", "credential verification — handles secrets locally, no egress (stub intent)"),
    "vec_store": ("Sink", "Internal", "Reversible", "persists embeddings into the vector store (ADR-0134)"),
    "vec_search": ("Source", "Internal", "Pure", "reads the vector store (KNN state input)"),
    # Naryad 1070: the simulated-environment search tools (the DR Tulu 2
    # tool pair over the typed-memory corpus lane) — the pure reading
    # side like memory_read/vec_search: no external effect, no egress
    # sink (the snippets land in program values); private containers are
    # refused loudly in scan_texts (SIM_PRIVATE_REFUSED).
    "sim_search": ("Source", "Internal", "Pure", "reads the memory corpus as search snippets (the simulated-environment search channel; public containers only, private refused loudly)"),
    "sim_page": ("Source", "Internal", "Pure", "reads one memory-corpus page by id (the full-document channel of the simulated environment; public containers only, unknown id is loud)"),
    # Naryad 1072: the sim_env environment harness — the build assembles
    # the reproducible environment over a PUBLIC memory container (the
    # №1070 gate rides the scan); the run loop re-enters the agent
    # pattern through the SAME engine that called it (the intercepts —
    # no new execution semantics) and grades through №1069.
    "sim_env_build": ("Source", "Internal", "Reversible", "assembles the environment (registers the process-wide env under its composition-hash id — undoable by process lifetime; the corpus rides the public-only scan gate)"),
    "sim_env_run": ("Source", "Internal", "Reversible", "runs the deterministic question → agent → grade loop over the built env (the agent re-entry rides the calling engine; the exact grader appends its №1069 trace rows)"),
    "embed": ("Pure", "Public", "Pure", "local embedding model compute on in-program text (№272/ADR-0134)"),
    "memory_decay": ("Sink", "Internal", "Reversible", "adjusts memory weights — undoable state change"),
    "memory_boost": ("Sink", "Internal", "Reversible", "adjusts memory weights — undoable state change"),
    "memory_prune": ("Sink", "Internal", "Irreversible", "destructively removes memory entries — no undo"),
    "memory_revise": ("Sink", "Internal", "Reversible", "revises memory entries — undoable state change"),
    "memory_forget": ("Sink", "Internal", "Irreversible", "destructively forgets memory (№280) — no undo"),
    "user_profile": ("Source", "Internal", "Pure", "reads persisted user profile (PII state input)"),
    "ref": ("Source", "Internal", "Pure", "creates a reference into the content store — state read"),
    "deref": ("Source", "Internal", "Pure", "reads content store state"),
    # ── graph / mtree ──
    "graph_query": ("Source", "Internal", "Pure", "reads the global memory graph — state input"),
    "graph_path": ("Source", "Internal", "Pure", "reads the global memory graph"),
    "graph_neighbors": ("Source", "Internal", "Pure", "reads the global memory graph"),
    "subgraph_extract": ("Source", "Internal", "Pure", "extracts a subgraph value from global graph state"),
    "subgraph_nodes": ("Pure", "Public", "Pure", "pure compute on a passed Subgraph value"),
    "subgraph_json": ("Pure", "Public", "Pure", "pure serialization of a passed Subgraph value"),
    # Naryad 1065 (MX-005, issue #2215): the machine-graph-v1 export — a
    # PURE text transform (the canvas graph JSON in, the .mlog flows out);
    # nothing writes, nothing executes, the parse-back is a library surface.
    "graph_compile": ("Pure", "Public", "Pure", "pure text transform — a machine graph document to mlog source"),
    # №1069 (DR-1, issue #2230): the grader-verifiers. grade_exact is a pure
    # deterministic comparison — the trace row is an in-process append, never
    # a sink. grade_rubric rides the call_llm lane: it ingests UNTRUSTED model
    # output (the LlmOutput taint, ADR-0117) exactly like call_llm does.
    "grade_exact": ("Pure", "Public", "Pure", "pure deterministic comparison — the trace row is an in-process append, never a sink"),
    "grade_rubric": ("Source", "Network", "Pure", "ingests untrusted model output (the rubric verdict rides the LlmOutput taint, ADR-0117)"),
    "trace_start": ("Sink", "Internal", "Reversible", "mutates trace state"),
    "trace_end": ("Sink", "Internal", "Reversible", "mutates trace state"),
    "mtree_summarize": ("Source", "Internal", "Pure", "reads memory-tree state"),
    "mtree_retrieve": ("Source", "Internal", "Pure", "reads memory-tree state"),
    "mtree_store": ("Sink", "Internal", "Reversible", "persists to the memory tree"),
    "mtree_stats": ("Source", "Internal", "Pure", "reads memory-tree state"),
    "mtree_forget": ("Sink", "Internal", "Irreversible", "destructively forgets memory-tree entries"),
    # ── cron ──
    "cron_add": ("Sink", "Internal", "Reversible", "persists a schedule entry (undoable by cron_remove)"),
    "cron_remove": ("Sink", "Internal", "Irreversible", "removes a schedule entry — destructive"),
    "cron_list": ("Source", "Internal", "Pure", "reads schedule state"),
    "cron_mark_fired": ("Sink", "Internal", "Reversible", "mutates schedule firing state"),
    "cron_run": ("Sink", "Internal", "Irreversible", "fires scheduled flows — downstream external effects"),
    # ── recipe / vault ──
    "recipe_save": ("Sink", "Internal", "Reversible", "persists a recipe"),
    "recipe_search": ("Source", "Internal", "Pure", "reads recipe state"),
    "recipe_list": ("Source", "Internal", "Pure", "reads recipe state"),
    "semantic_search": ("Source", "Internal", "Pure", "reads the semantic vault (KNN state input)"),
    "config_load": ("Source", "Internal", "Pure", "ingests a config file from disk"),
    "vault_validate": ("Pure", "Public", "Pure", "deterministic validation of a loaded config"),
    # ── bot (assistant persistence / human channels) ──
    "send_message": ("Sink", "Network", "Irreversible", "delivers a message to an external chat — cannot be unsent (issue minimum list)"),
    "send_photo": ("Sink", "Network", "Irreversible", "delivers a photo externally — cannot be unsent (N3)"),
    "send_document": ("Sink", "Network", "Irreversible", "delivers a document externally — cannot be unsent"),
    "edit_message_text": ("Sink", "Network", "Reversible", "edits an already-delivered external message (reversible by further edits)"),
    "answer_callback_query": ("Sink", "Network", "Irreversible", "answers an external callback query"),
    "whisper_transcribe": ("Source", "Network", "Pure", "ingests external transcription of user audio; DUAL: uploads the audio to an external STT provider (№317 corpus)"),
    "tts_generate": ("Source", "Network", "Pure", "ingests an audio artifact from an external TTS provider; DUAL: transmits the text to the provider (№317 corpus)"),
    "tts_send": ("Sink", "Network", "Irreversible", "synthesizes AND delivers audio externally — cannot be unsent (issue minimum list)"),
    "todo_add": ("Sink", "Internal", "Reversible", "persists a todo entry"),
    "todo_list": ("Source", "Internal", "Pure", "reads todo state"),
    "todo_update": ("Sink", "Internal", "Reversible", "updates todo state — undoable"),
    "goal_get": ("Source", "Internal", "Pure", "reads goal state"),
    "goal_set": ("Sink", "Internal", "Reversible", "persists goal state"),
    "goals_add": ("Sink", "Internal", "Reversible", "persists goal state"),
    "goals_list": ("Source", "Internal", "Pure", "reads goal state"),
    "goal_complete": ("Sink", "Internal", "Reversible", "updates goal state"),
    "goals_reflect": ("Sink", "Internal", "Reversible", "updates goal state"),
    "remind": ("Sink", "Internal", "Reversible", "schedules a future external delivery (the reminder itself is undoable)"),
    "remind_recurring": ("Sink", "Internal", "Reversible", "schedules recurring future deliveries"),
    "cancel_remind": ("Sink", "Internal", "Reversible", "cancels a scheduled reminder"),
    "check_reminders": ("Source", "Internal", "Pure", "reads reminder state"),
    "list_reminders": ("Source", "Internal", "Pure", "reads reminder state"),
    "get_profile": ("Source", "Internal", "Pure", "reads persisted profile (PII state input)"),
    "human_mood": ("Source", "Internal", "Pure", "reads the persisted human-state model"),
    "ask_approval": ("Sink", "Network", "Irreversible", "sends an approval request to the human — external interaction"),
    "human_create": ("Sink", "Internal", "Reversible", "persists a human profile (PII)"),
    "human_delete": ("Sink", "Internal", "Irreversible", "destroys a human profile — no undo"),
    "human_forget": ("Sink", "Internal", "Irreversible", "destructively forgets human data (GDPR erasure semantics) — no undo"),
    "human_personas": ("Source", "Internal", "Pure", "reads persisted personas"),
    "human_recall": ("Source", "Internal", "Pure", "reads persisted human data"),
    "human_remember": ("Sink", "Internal", "Reversible", "persists human data (PII)"),
    "human_respond": ("Sink", "Network", "Irreversible", "delivers a response to the human — cannot be unsent"),
    "learn_preference": ("Sink", "Internal", "Reversible", "persists a learned preference (PII)"),
    "read_file_tokens": ("Source", "Internal", "Pure", "ingests file content (token-budgeted)"),
    "skill_read": ("Source", "Internal", "Pure", "ingests APPROVED skill content through the №1067 registry gate (pending/tampered refuse loudly)"),
    "extract_entities": ("Pure", "Public", "Pure", "deterministic NER on in-program text"),
    "extract_param": ("Pure", "Public", "Pure", "deterministic parameter extraction"),
    "estimate_tokens": ("Pure", "Public", "Pure", "deterministic token estimate"),
    "compress_html": ("Pure", "Public", "Pure", "deterministic HTML compression"),
    "memory_score": ("Pure", "Public", "Pure", "deterministic scoring of passed values"),
    "fuzzy_find_best": ("Pure", "Public", "Pure", "deterministic fuzzy matching"),
    "squeeze": ("Pure", "Public", "Pure", "deterministic string compression"),
    # ── time ──
    "now": ("Source", "Public", "Pure", "wall-clock read — external (nondeterministic) input"),
    "time": ("Source", "Public", "Pure", "wall-clock read — external (nondeterministic) input"),
    "sleep": ("Sink", "Internal", "Irreversible", "temporal effect — suspends execution (no data flow)"),
    # ── reflex ──
    "reflex_train": ("Sink", "Internal", "Reversible", "persists trained weights in the Reflex registry (ADR-0114)"),
    "reflex_save": ("Sink", "Internal", "Reversible", "persists weights to SQLite (ADR-0116)"),
    "reflex_load": ("Source", "Internal", "Pure", "ingests persisted weights from SQLite"),
    "reflex_list": ("Source", "Internal", "Pure", "reads the Reflex registry state"),
    # №825 (ADR-0200): the attestation verifier — reads the certificate
    # from the persistent store (the runtime's own DB), no egress, no
    # mutation; Source × Internal × Pure per the naryad.
    "attest_verify": ("Source", "Internal", "Pure", "reads the attestation certificate from the persistent store (ADR-0200, №825)"),
    "spec_of": ("Source", "Internal", "Pure", "reads the declared attestation spec fields from the program's own spec registry (ADR-0223 §2.4, №947 — the W1/W3 line; the hash is not included — it needs the model part)"),
    # №1122 (issue #2334, wave RSI-1, ADR-0240 §2): the read-only
    # reification — the parse-time source capture rides out verbatim with
    # the PATTERN's own label (the join of its parameter annotations,
    # ADR-0154); the RSI dispatch is feature-gated (rsi-intercepts), the
    # default build refuses loudly at the fail-closed shadow row.
    "pattern_source": ("Source", "Internal", "Pure", "read-only reification of a declared learnable pattern's source — the parse-time capture rides out verbatim with the pattern's own label (ADR-0154); the RSI dispatch is feature-gated (ADR-0240 §2), the default build refuses loudly (№1122)"),
    # №1123 (issue #2335, wave RSI-1, ADR-0240 §2): the candidate compile —
    # the handle embeds the CALLER-PROVIDED candidate source (external
    # data → the №325 ingress default `public, untrusted`, the static and
    # the runtime twin rows); the audit is the full `mlog check` circuit;
    # the RSI dispatch is feature-gated, the default build refuses loudly.
    "pattern_compile": ("Source", "Internal", "Pure", "compiles a candidate pattern source inside the quarantine-sandbox posture — the full mlog check-grade audit refuses loudly ([CHECK_ID] classes), the candidate never activates (promote is №1125); the handle embeds caller-provided source (untrusted, №325 ingress default)"),

    # №1125 (issue #2337, wave RSI-1, ADR-0240 §2/§4): the atomic activation —
    # reads the runtime's own RETENTION store (the quarantine holding pen —
    # the state read carries provenance, the Source role) and publishes into
    # the pattern table. NOT the Sink role: a Sink classification would join
    # the PreEvalGate family in the DEFAULT build (the №1116 totality pin),
    # and the owner's directive keeps the default build byte-identical to
    # the pre-RSI behavior — the promote rides its OWN ratchet (the I1
    # digest binding, the I6 operator approve, the lineage chain), never
    # the generic egress gate. The rollback is a promote of the parent
    # content (Reversible — the №1118 generation chain never rewinds);
    # the RSI dispatch is feature-gated (rsi-intercepts), the default
    # build refuses loudly at the fail-closed shadow row.
    "pattern_promote": ("Source", "Internal", "Reversible", "activates a retained candidate from the runtime's own quarantine store into the pattern table — the publication rides its own ratchet (the I1 digest binding, the I6 operator approve, the attest lineage), never the generic egress gate; the rollback is a promote of the parent content (№1118/№1125)"),
    "gate_report": ("Source", "Internal", "Reversible", "reads the DECLARED gate contract (the improvement block, №1126) plus the caller's digest inputs and assembles the typed verdict Struct — a pure projection of process-own facts, no egress, no persistence, no mutation; the promote down-chain re-verifies everything independently (№1125), the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (№1125 posture)"),
    "gate_charge": ("Source", "Internal", "Reversible", "charges the improvement loop's consumption against the DECLARED gate budget (№1127, the governor): the caps are the contract's own facts, the enforcement refuses [RSI_BUDGET_ESCAPE] on the crossing, the spend rides the digest-only dt_cost contour — process-own accounting, no egress, no persistence of caller data; the honest NOT-Sink note — a Sink role would join the PreEvalGate family in the DEFAULT build and break the byte-identity directive (the №1126 gate_report posture)"),
    "reflex_predict": ("Pure", "Public", "Pure", "local model compute on passed values"),
    "reflex_metrics": ("Pure", "Public", "Pure", "local compute on a passed model handle"),
    "reflex_generate": ("Source", "Internal", "Pure", "ingests untrusted model output (LlmOutput-equivalent per №201)"),
    "reflex_bpe_save": ("Sink", "Internal", "Reversible", "persists the BPE vocab (№195)"),
    "reflex_bpe_load": ("Source", "Internal", "Pure", "ingests a persisted BPE vocab"),
    # ── vision (classification by intent; the current loud No-Go state is separate) ──
    "vision_generate": ("Sink", "Internal", "Reversible", "persists a generated artifact in the VisionRegistry (№210) — local compute, egress only at vision_export"),
    "vision_edit": ("Sink", "Internal", "Reversible", "persists an edited artifact in the VisionRegistry"),
    "vision_lora_generate": ("Sink", "Internal", "Reversible", "persists a LoRA-generated artifact in the VisionRegistry"),
    "vision_export": ("Sink", "Internal", "Reversible", "writes the signed image artifact to disk — egress point (gate VISION_UNSIGNED_EXPORT, ADR-0125)"),
    "vision_export_raw": ("Sink", "Internal", "Reversible", "explicit unsigned opt-out (ADR-0125); №320/ADR-0152: raw egress of synthetic or manifest-less artifacts is REFUSED — EU AI Act Art. 50 marking (static gate MEDIA_SYNTHETIC_UNMARKED + runtime backstop); legal only for synthetic: false"),
    "vision_fetch_weights": ("Source", "Network", "Reversible", "ingests external weights (allowlist+SSRF+SHA-pinned, №300); writes the local weight cache"),
    "vision_list": ("Source", "Internal", "Pure", "reads the VisionRegistry state"),
    "vision_save": ("Sink", "Internal", "Reversible", "persists a Vision artifact (№242)"),
    "vision_load": ("Source", "Internal", "Pure", "ingests a persisted Vision artifact"),
    "vision_lora_load": ("Source", "Internal", "Pure", "ingests a persisted LoRA adapter"),
    # ── voice ──
    "voice_enroll": ("Sink", "Secret", "Reversible", "persists a BIOMETRIC voiceprint (GDPR Art. 9 — Secret label, encrypted at rest per ADR-0145 D4)"),
    "tts_speak": ("Sink", "Internal", "Reversible", "persists a locally synthesized audio artifact (ADR-0143)"),
    "audio_export": ("Sink", "Internal", "Reversible", "writes the signed audio artifact to disk (gate AUDIO_UNSIGNED_EXPORT, ADR-0145)"),
    "voice_design": ("Sink", "Internal", "Reversible", "persists a designed voice artifact"),
    "voice_save": ("Sink", "Internal", "Reversible", "persists a Voice artifact"),
    "voice_load": ("Source", "Internal", "Pure", "ingests a persisted Voice artifact"),
    # №526 (drift repair: the rows existed in builtins_classification.rs but
    # never made it into this curated table — see the respond_html note).
    "voice_delete": ("Sink", "Internal", "Irreversible", "destructively erases a voiceprint or an audio artifact from the registry (GDPR Art. 17, №526) — no undo; the consent ledger rows survive by design (the Art. 9 consent proof, privacy.md §2.1)"),
    "voice_list": ("Source", "Internal", "Pure", "lists the held voiceprints and audio artifacts (ids + models/sizes only — the biometric bytes never enter the result, №526)"),
    # ── registry (№333/№334/№335/№336 — Волна 2 backends/perception) ──
    "backend_list": ("Source", "Public", "Pure", "reads the static backend registry metadata (name/class/weights_id/pin/license — ADR-0163) — no weights bytes exist behind the entries"),
    "backend_select": ("Source", "Internal", "Pure", "backend try-chain over the №333 registry SSOT (№336, ADR-0165): picks the first available rung or returns Degraded(t) — a typed result, never a panic, never a silent mock; every attempt is an audit event"),
    "stt_transcribe": ("Source", "Internal", "Pure", "local STT backend call (№334, whisper-turbo canon): ingests the transcript into the flow; the audio stays local (no upload — unlike whisper_transcribe); real mode requires SHA-pinned weights (PARKED №294)"),
    "omni_ask": ("Source", "Internal", "Pure", "local omni backend call (№334, nemotron canon): ingests the model answer into the flow; no network egress; real mode requires SHA-pinned weights (PARKED №294)"),
    "vision_understand": ("Source", "Internal", "Pure", "local vision-understanding backend call (№334, molmoact2 canon): ingests the answer about an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)"),
    "ocr_extract": ("Source", "Internal", "Pure", "local OCR backend call (№407, trocr-base-printed canon): ingests the text extracted from an image into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)"),
    "video_understand": ("Source", "Internal", "Pure", "video-understanding backend call (№408, qwen2.5-vl-7b-instruct canon): ingests the comprehension answer for a segment into the flow; no upload, no egress; real mode requires SHA-pinned weights (PARKED №294)"),
    "ai_vision_classify": ("Source", "Internal", "Pure", "local vision classification backend call (№1038, ADR-0232): ingests the typed top-k Classification list into the flow; no upload, no egress; the confidence threshold reads THROUGH the passport key and is fail-closed on both misses (ADR-0232 §2.2); real mode requires SHA-pinned weights (PARKED №294)"),
    "safety_review": ("Pure", "Internal", "Pure", "typed review wrap (№1038, ADR-0232 §2.3): constructs the Reviewable{payload,doubles,needs_review,note} carry the SAFETY_DOUBLES_REQUIRED invariant demands on classify-derived egress — pure compute on in-program values"),
    "verify_provenance": ("Lift", "Internal", "Pure", "the tri-state verify over the session provenance store (№1149, issue #2422, ADR-0243 §4): returns the verdict word (ok/tampered/unsigned); a non-OK verdict flags the bytes unverified_provenance in the session origin-digest registry (the db_execute use-site gate consumes) — registry state only, no egress, no external content released"),
    "consent_grant": ("Lift", "Public", "Pure", "records (subject, scope, TTL) in the consent ledger (SQLite, unsigned — the revoked-semantics store) AND journals the grant fact into the signed action ledger (consent.grant, ADR-0167 action-path; №1022) and passes the value through with the consent scope EXTENDED (semantic.rs label_source) — no personal value content in the signed chain"),
    "likeness_challenge": ("Lift", "Public", "Pure", "issues a one-time opaque likeness challenge (№387, ADR-0149 D1); registry state only, no egress"),
    "likeness_verify": ("Lift", "Public", "Pure", "consumes the challenge (linear), records the consent-ledger grant and returns the opaque LikenessToken (№387, ADR-0149 D1/D6) — process-local bookkeeping, no egress"),
    "consent_revoke": ("Lift", "Public", "Pure", "records the revocation in the consent ledger (SQLite, unsigned) AND journals the revocation fact into the signed action ledger (consent.revoke, ADR-0167; №1022) and returns the value under the QUARANTINE label — the flat cascade is lattice absorption (poison is absorbing, ADR-0154 §2.1)"),
    "quarantine_write": ("Sink", "Internal", "Reversible", "THE quarantine sink — the only legal egress for poisoned values (№325 clearance exempts it); unconditional QUARANTINE_EGRESS audit event (№326 posture)"),
    "consent_ledger_export": ("Sink", "Internal", "Reversible", "dumps the consent ledger as JSON to a sandboxed path — FILE EGRESS with an audit event (grant/TTL/revoke records never leave the process silently)"),
    # ── Naryad #393 (ADR-0167 §3.5): the Action Ledger v1 surface ──
    "ledger_count": ("Pure", "Public", "Pure", "in-process record count of the Action Ledger — a read, not egress (the consent count precedent)"),
    "ledger_head": ("Pure", "Public", "Pure", "current head hash of the Action Ledger — designed to be published out-of-band (the external anchor, ADR-0167 §7); a read, not egress"),
    "ledger_export": ("Sink", "Internal", "Reversible", "dumps the verifiable JSONL chain to a sandboxed path — FILE EGRESS with an audit event (the signed action trail never leaves the process silently, ADR-0167 §3.5)"),
    "ledger_export_intoto": ("Sink", "Internal", "Reversible", "dumps the in-toto Statement profile (ADR-0157) to a sandboxed path — FILE EGRESS, same class as ledger_export"),
    "ledger_rotate": ("Lift", "Public", "Irreversible", "appends a key-rotation record signed by the still-active key and switches to the fresh key (ADR-0167 §3.3) — the chain transition cannot be undone"),
    "ledger_snapshot": ("Lift", "Public", "Irreversible", "appends a snapshot record pinning the head (ADR-0167 §3.2) — the archive anchor is a permanent chain record"),
    # ── Naryad #1164 (issue #2470, волна W-G — G2): the incident-report producer ──
    "ledger_incident_report": ("Sink", "Internal", "Reversible", "assembles the ONE-contour incident report (the verbatim chain + the trace rows + the anchor material + the SHA-256 digest pin — ADR-0246 §2.1, №1164) over the live ledger contour and writes it to a sandboxed path — FILE EGRESS with an audit event, the ledger_export posture; the artifact bytes are fixed before the write"),
    # ── Naryad #415 (P1, security/ledger): the runtime verify hook ──
    "ledger_verify": ("Source", "Internal", "Pure", "reads an exported JSONL chain from a sandboxed path and returns the structural verification verdict (№415) — ingress of the signed trail for verification; the runtime ledger is never written and nothing egresses"),
    # №844 (ADR-0203 §2.1, wave 72 — W-B): the capability_state LIVE view —
    # a state read over the grant ledger (the runtime's own persistent
    # store → Source, provenance-carried), no external effect (Pure), the
    # record metadata is Internal. Read-only: the view consumes NOTHING.
    "capability_state": ("Source", "Internal", "Pure", "the LIVE typed view over the grant ledger record (ADR-0203 §2.1, №844) — scope/class/ttl/quota/revoked/state read AT CALL TIME; a state read carries provenance (the №316 Source semantics), the view is read-only and consumes nothing (the single consume points stay grant_use and the carrier gates)"),
    # №861 (wave 75 — W-D, ADR-0205 §3): the typed-approval consent surface —
    # the human's decision recorded as a typed mandate (issue / revoke); the
    # verify side is the approval gate composed inside authorize_call.
    "approval_issue": ("Sink", "Internal", "Reversible", "records the human's approval decision as a typed mandate (№861, ADR-0205 §3 — the in-process consent store; the verify side is the approval gate composed inside authorize_call, the refusal BEFORE the action)"),
    "approval_revoke": ("Sink", "Internal", "Reversible", "the human withdraws the consent — every live mandate over the target is marked revoked, permanent (№861, ADR-0205 §3: the consent is withdrawable by the human)"),
    # ── media (№331, ADR-0162 / №332, ADR-0164) ──
    "media_store_image": ("Lift", "Internal", "Reversible", "wraps provided bytes into an opaque Image handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop"),
    "media_store_audio": ("Lift", "Internal", "Reversible", "wraps provided bytes into an opaque Audio handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop"),
    "media_store_video_frame": ("Lift", "Internal", "Reversible", "wraps provided bytes into an opaque VideoFrame handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop"),
    "media_store_video_segment": ("Lift", "Internal", "Reversible", "wraps provided bytes into an opaque VideoSegment handle in the media store (ADR-0162) — no egress; declared sensitivity drives at-rest AES-GCM sealing and the runtime backstop"),
    "media_save": ("Sink", "Internal", "Reversible", "the ONLY sanctioned materialization of media bytes — file egress through the io sandbox; №325 sink clearance (private-egress) + runtime backstop MEDIA_SEALED_EGRESS, unsealed ONLY by the №387 LikenessToken credential (static presence + registry check; ADR-0162 §2.5 / ADR-0149 D1)"),
    "media_retain": ("Pure", "Public", "Pure", "refcount +1 on a media handle (ADR-0162 §2.4) — pure store bookkeeping, no byte movement"),
    "media_release": ("Pure", "Public", "Pure", "refcount −1 on a media handle; 0 evicts the entry (sealed bytes zeroized) — store bookkeeping, no external effect"),
    "media_meta": ("Source", "Public", "Pure", "reads media store METADATA only (kind/conf/refs/sealed/origin) — no bytes leave the store"),
    "media_source_capture": ("Source", "Internal", "Pure", "HandleSource runtime (№332/ADR-0164): captures a handle from a DECLARED origin (file-backed through the io sandbox; camera is a loud PARKED boundary) — the handle label is the origin's declared conf"),
    "media_bind_origin": ("Pure", "Public", "Pure", "ProvBind runtime (№332/ADR-0164): binds an entry's origin and joins the declared conf into the entry label (re-seals when public becomes non-public) — store bookkeeping, no byte movement"),
    "media_manifest": ("Source", "Public", "Pure", "reads the entry-level manifest facts (kind/origin/conf/synthetic/bytes_sha256 — ADR-0166 §2.4) WITHOUT materializing bytes — store metadata, no egress"),
    "media_manifest_read": ("Source", "Internal", "Pure", "ingests a provenance sidecar (<path>.manifest.json) from the sandbox (ADR-0166 §2.4): manifest content enters the flow; missing/empty/corrupt sidecars are loud refusals (№320 posture), synthetic reads conservatively true"),
    # ── video (№309, ADR-0151) ──
    "video_render": ("Sink", "Internal", "Reversible", "persists a generated video artifact in VIDEO_REGISTRY — local tiny pipeline; egress only at video_export"),
    "frame_interp": ("Sink", "Internal", "Reversible", "persists an interpolated artifact in VIDEO_REGISTRY (ADR-0151 D2)"),
    "video_extend": ("Sink", "Internal", "Reversible", "persists an extended artifact in VIDEO_REGISTRY (ADR-0151 D3)"),
    "av_mux": ("Sink", "Internal", "Reversible", "persists the A/V sidecar container in VIDEO_REGISTRY (ADR-0151 D4)"),
    "video_export": ("Sink", "Internal", "Reversible", "writes the signed .mlgv container to disk — egress point (gate VIDEO_UNSIGNED_EXPORT, ADR-0151 D5)"),
    "video_fetch_weights": ("Source", "Network", "Reversible", "intended external weights fetch (formal No-Go №294 class, ADR-0151 D7); covered by MODEL_WEIGHTS_UNSAFE"),
    # ── email ──
    "smtp_send": ("Sink", "Network", "Irreversible", "sends an email externally — cannot be unsent"),
    "smtp_send_html": ("Sink", "Network", "Irreversible", "sends an HTML email externally — cannot be unsent"),
    "imap_list": ("Source", "Network", "Pure", "ingests external mailbox listing"),
    "imap_read": ("Source", "Network", "Pure", "ingests external email content"),
    "imap_search": ("Source", "Network", "Pure", "ingests external mailbox search results"),
    "imap_mark_read": ("Sink", "Network", "Reversible", "mutates external mailbox flags (undoable by flag change)"),
    "imap_move": ("Sink", "Network", "Reversible", "moves an external email between folders (undoable by moving back)"),
    # ── calendar ──
    "cal_connect": ("Source", "Network", "Pure", "ingests external calendar connection state"),
    "cal_list": ("Source", "Network", "Pure", "ingests external calendar listings"),
    "cal_events": ("Source", "Network", "Pure", "ingests external calendar events"),
    "cal_read": ("Source", "Network", "Pure", "ingests an external calendar event"),
    "cal_create": ("Sink", "Network", "Irreversible", "creates an external calendar event — external state change"),
    "cal_update": ("Sink", "Network", "Reversible", "updates an external calendar event (undoable by update)"),
    "cal_delete": ("Sink", "Network", "Irreversible", "deletes an external calendar event — external state change"),
    "cal_freebusy": ("Source", "Network", "Pure", "ingests external free/busy data"),
    "ical_parse": ("Pure", "Public", "Pure", "deterministic iCalendar parsing of in-program text"),
    "ical_generate": ("Pure", "Public", "Pure", "deterministic iCalendar generation"),
    # ── contacts ──
    "card_connect": ("Source", "Network", "Pure", "ingests external CardDAV connection state"),
    "card_list": ("Source", "Network", "Pure", "ingests external address-book listings"),
    "card_contacts": ("Source", "Network", "Pure", "ingests external contacts (PII ingress)"),
    "card_read": ("Source", "Network", "Pure", "ingests an external contact (PII ingress)"),
    "card_create": ("Sink", "Network", "Irreversible", "creates an external contact — external state change"),
    "card_update": ("Sink", "Network", "Reversible", "updates an external contact (undoable by update)"),
    "card_delete": ("Sink", "Network", "Irreversible", "deletes an external contact — external state change"),
    "card_search": ("Source", "Network", "Pure", "ingests external contact search results"),
    "vcard_parse": ("Pure", "Public", "Pure", "deterministic vCard parsing of in-program text"),
    "vcard_generate": ("Pure", "Public", "Pure", "deterministic vCard generation"),
    # ── reflex (pure local compute) ──
    "reflex_tokenize": ("Pure", "Public", "Pure", "local BPE tokenization of in-program text"),
    "reflex_detokenize": ("Pure", "Public", "Pure", "local BPE detokenization"),
    "reflex_bpe_train": ("Pure", "Public", "Pure", "local BPE training on passed corpus (deterministic, №195)"),
    "reflex_bpe_encode": ("Pure", "Public", "Pure", "local BPE encoding"),
    "reflex_bpe_decode": ("Pure", "Public", "Pure", "local BPE decoding"),
    # ── security ──
    "canary_insert": ("Sink", "Internal", "Reversible", "plants canary markers into channels — security-instrumentation state write (№284)"),
    "canary_check": ("Source", "Internal", "Pure", "reads canary leak-detection state (№284)"),
    # ── stubs (classified by intent; VM-native per gen_reference MANUAL notes) ──
    "newline": ("Pure", "Public", "Pure", "produces a newline string (registry-only stub)"),
    "stdin": ("Source", "Internal", "Pure", "intended external stdin ingress (registry-only stub)"),
    "split_tokens": ("Pure", "Public", "Pure", "deterministic tokenization (registry-only stub)"),
    "if_eq": ("Pure", "Public", "Pure", "comparison helper (registry-only stub; `if` is an expression)"),
    "is_string_token": ("Pure", "Public", "Pure", "deterministic token check (registry-only stub)"),
    "recall": ("Source", "Internal", "Pure", "intended memory recall — state read"),
    # Naryad 445: the forgetting memory — the §10.3 front door + the ttl
    # lifetime (the canon retain(memory, ttl)).
    "memory_retain_ttl": ("Sink", "Internal", "Reversible", "the canon retain(memory, ttl) (№445): gives ONE typed entry a lifetime — past the deadline the sweep auto-forgets it (the №280 v2 deferral lifted into the typed contour); a poisoned entry refuses a new lifetime (MEMORY_POISONED); records memory.retain_ttl"),
    "forget": ("Sink", "Internal", "Irreversible", "real handler (№445) — the canon §10.3 forgetting front door: the ADR-0155 linear action (scope memory:forget:<container>, grant consumed on success only), dry_run preview → apply, the derived-from cascade → POISONED with closed sinks (MEMORY_POISONED on read/export; the recall lane skips the quarantine), the consent fail-closed gate (MEMORY_FORGET_CONSENT_REQUIRED); records memory.forget {container, targets, hashes, dry_run fact} / memory.forget.denied / irreversible.memory_forget; the legacy 1..2-arg forget(query, days?) surface is unchanged"),
    "find": ("Source", "Internal", "Pure", "intended memory search — state read"),
    "inspect": ("Source", "Internal", "Pure", "intended runtime introspection — state read"),
    # №392: the DenyEvent surface — a read of the live runtime deny event,
    # available only inside an on_deny handler (the analyzer enforces the
    # scope at compile time, the backends at runtime).
    "deny_event": ("Source", "Internal", "Pure", "№392 DenyEvent read — handler-scoped runtime state, no egress"),
    "deny_reason": ("Source", "Internal", "Pure", "№392 deny reason word — handler-scoped runtime state, no egress"),
    "conv_start": ("Sink", "Internal", "Reversible", "intended conversation state creation"),
    "conv_add": ("Sink", "Internal", "Reversible", "intended conversation state append"),
    "conv_history": ("Source", "Internal", "Pure", "intended conversation state read"),
    "conv_context": ("Source", "Internal", "Pure", "intended conversation state read"),
    "conv_end": ("Sink", "Internal", "Reversible", "intended conversation state close"),
    "resolve_skill_index": ("Source", "Internal", "Pure", "VM-native skill resolver — state read"),
    "skill_index_verify": ("Source", "Internal", "Pure", "№1073: proves the declared skill_index names against the corpus files (read-only over the read_file lane; missing names, budget breaches and empty triggers refuse loudly); №1074: the contract pass of every resolved unit (the h1 + the required sections) rides the `contract` field and the warnings, permissive"),
    "fit_to_budget": ("Pure", "Public", "Pure", "VM-native budget trimming — pure compute"),
    "map": ("Pure", "Public", "Pure", "intended mapping over values — pure compute"),
    # ── test / fluid / orchestration ──
    "assert_eq": ("Pure", "Public", "Pure", "assertion — control effect on failure, no data flow"),
    "assert_contains": ("Pure", "Public", "Pure", "assertion — control effect on failure, no data flow"),
    "confidence": ("Pure", "Public", "Pure", "fluid confidence wrapper — pure compute"),
    "budget_check": ("Pure", "Public", "Pure", "fluid budget check — pure compute"),
    "dag_phases": ("Pure", "Public", "Pure", "deterministic DAG phase computation"),
    "topo_sort": ("Pure", "Public", "Pure", "deterministic topological sort"),
}

# Categories where a silent Pure default is FORBIDDEN.
RISKY_CATEGORIES = {
    "io", "web", "db", "system", "email", "calendar", "contacts", "crypto",
    "llm", "voice", "vision", "video", "vault", "recipe", "cron", "mtree",
    "security", "memory", "bot", "reflex", "orchestration", "graph",
    "fluid", "stub", "test", "media", "registry", "session",
}
# №348: "session" joins the risky set — the session surface mutates the
# process-global registry and appends to the Action Ledger; every row
# carries a manual classification (ADR-0172).
# №337: "media" and "registry" join the risky set — their manual rows
# (№331/№333–№337) carry real rationales the Pure default would destroy
# on regeneration (found and prevented during №336/№337).


def parse_registry():
    entries = []
    seen = set()
    for line in REGISTRY.read_text(encoding="utf-8").splitlines():
        code = line.split("//")[0]
        m = re.search(r'spec!\(\s*"([^"]+)"\s*,\s*(\d+)\s*(?:,\s*(\d+))?\s*,\s*"([^"]+)"', code)
        if not m:
            continue
        name, cat = m.group(1), m.group(4)
        if name in seen:
            continue
        seen.add(name)
        entries.append((name, cat))
    return entries


def build_rust(rows):
    """Emit the classification file content (№777): template + entries,
    normalized through rustfmt when available (the №744 class guard)."""
    entry_lines = []
    for name, cat, role, label, rev, rationale in rows:
        if role == "Pure":
            entry_lines.append(
                f'    BuiltClassEntry {{ name: "{name}", class: BuiltClass {{ role: Role::Pure, '
                f'default_label: Label::{label}, reversibility: Reversibility::{rev}, rationale: "" }} }},'
            )
        else:
            lit = rationale.replace('\\', '\\\\').replace('"', '\\"')
            entry_lines.append(
                f'    BuiltClassEntry {{ name: "{name}", class: BuiltClass {{ role: Role::{role}, '
                f'default_label: Label::{label}, reversibility: Reversibility::{rev}, rationale: "{lit}" }} }},'
            )
    rust = RUST_TEMPLATE.replace("{ENTRIES}", "\n".join(entry_lines))
    import shutil
    import subprocess

    rustfmt = shutil.which("rustfmt")
    if rustfmt:
        proc = subprocess.run(
            [rustfmt, "--emit", "stdout", "--edition", "2021"],
            input=rust.encode("utf-8"),
            capture_output=True,
            timeout=120,
        )
        if proc.returncode != 0:
            print("ERROR: rustfmt normalization failed:", proc.stderr.decode("utf-8", "replace")[:500])
            sys.exit(1)
        rust = proc.stdout.decode("utf-8")
    else:
        print("WARNING: rustfmt not on PATH — emitting the template as-is (the tree may drift from the fmt gate)")
    return rust


def reference_markdown(rust_text, expected_rows):
    """Parse the entries back from the Rust map text (№777: the parse is
    fail-closed — a row-count mismatch is a loud refusal, not a partial
    block; this is what would break if a future rustfmt re-wrapped the
    entry literals)."""
    entry_re = re.compile(
        r'BuiltClassEntry \{ name: "([^"]+)", class: BuiltClass \{ role: Role::(\w+), '
        r'default_label: Label::(\w+), reversibility: Reversibility::(\w+), rationale: "([^"]*)" \} \}'
    )
    md = ["| Builtin | Role | Default label | Reversibility |", "|---|---|---|---|"]
    for m in entry_re.finditer(rust_text):
        name, role, label, rev, rationale = m.groups()
        role_s = {"Pure": "pure", "Source": "source", "Lift": "lift", "Sink": "sink"}[role]
        label_s = {"Public": "public", "Internal": "internal", "Secret": "secret", "Network": "network"}[label]
        rev_s = {"Pure": "pure", "Reversible": "reversible", "Irreversible": "irreversible"}[rev]
        if rationale:
            md.append(f"| `{name}` | {role_s} | {label_s} | {rev_s} | {rationale} |")
        else:
            md.append(f"| `{name}` | {role_s} | {label_s} | {rev_s} | — |")
    if len(md) - 2 != expected_rows:
        print(f"ERROR: parsed back {len(md) - 2} entries for {expected_rows} rows — the Rust map text is not parseable (fail-closed, №777)")
        sys.exit(1)
    return md


def reference_new_text(ref_old, md):
    """The next REFERENCE.md content (№777): in the replace path the block
    carries NO trailing newline after END — the tail after the END marker
    already starts with the newline that terminates the END line, so the
    previous `END + "\n"` form appended ONE empty line per run (the
    +1-line REFERENCE drift of the №772 honest finding)."""
    block = BEGIN + "\n\n" + "\n".join(md) + "\n\n" + END
    if BEGIN in ref_old and END in ref_old:
        head, rest = ref_old.split(BEGIN, 1)
        _, tail = rest.split(END, 1)
        return head + block + tail
    return (
        ref_old.rstrip("\n")
        + "\n\n## 7. Builtin Classification — role × label × reversibility (№316)\n\n"
        + "> Generated from `src/builtins_classification.rs` (SSOT, №316) by `scripts/gen_classification.py`. "
        + "Role: pure / source / lift / sink; label: public / internal / secret / network; reversibility of the external effect: pure / reversible / irreversible.\n\n"
        + block
        + "\n"
    )


def main():
    import argparse

    ap = argparse.ArgumentParser(
        description="Generate src/builtins_classification.rs + the REFERENCE.md classification block (№316; modes per №777)"
    )
    ap.add_argument("--check", action="store_true", help="CI-style gate: compare the rebuilt artifacts against the tree, write nothing (exit 1 on drift)")
    args = ap.parse_args()

    entries = parse_registry()
    print(f"registry names: {len(entries)}")

    rows = []
    missing_override = []
    for name, cat in entries:
        if name in OVERRIDES:
            role, label, rev, rationale = OVERRIDES[name]
        else:
            if cat in RISKY_CATEGORIES:
                missing_override.append((name, cat))
                continue
            role, label, rev, rationale = "Pure", "Public", "Pure", ""
        rows.append((name, cat, role, label, rev, rationale))

    if missing_override:
        print("ERROR: risky-category builtins without explicit classification:")
        for name, cat in missing_override:
            print(f"  {name} ({cat})")
        sys.exit(1)

    unknown = set(OVERRIDES) - {n for n, _ in entries}
    if unknown:
        print(f"ERROR: overrides for names not in registry: {sorted(unknown)}")
        sys.exit(1)

    non_pure = [(n, r, rat) for n, _, r, _, _, rat in rows if r != "Pure"]
    empty_rat = [(n, r) for n, r, rat in non_pure if not rat.strip()]
    if empty_rat:
        print(f"ERROR: non-Pure without rationale: {empty_rat}")
        sys.exit(1)

    # ── Build BOTH artifacts in memory (№777: single build path for the
    # writer run and the --check gate; the parse-back reads the in-memory
    # text, not the committed file) ──
    rust = build_rust(rows)
    md = reference_markdown(rust, len(rows))
    ref = reference_new_text(REFERENCE.read_text(encoding="utf-8"), md)

    if args.check:
        drift = []
        on_disk_rs = OUT_RS.read_text(encoding="utf-8")
        on_disk_ref = REFERENCE.read_text(encoding="utf-8")
        if rust != on_disk_rs:
            drift.append("  src/builtins_classification.rs: rebuilt != committed")
        if ref != on_disk_ref:
            drift.append("  REFERENCE.md: rebuilt != committed")
        if drift:
            print("DRIFT: gen_classification artifacts are stale (run the generator, form №590):")
            for d in drift:
                print(d)
            sys.exit(1)
        print(f"gen_classification --check: OK ({len(rows)} entries, {len(md) - 2} reference rows, no drift)")
        return

    OUT_RS.write_text(rust, encoding="utf-8")
    print(f"wrote {OUT_RS} ({len(rows)} entries, {len(non_pure)} non-Pure)")
    REFERENCE.write_text(ref, encoding="utf-8")
    print(f"updated {REFERENCE} classification block ({len(md) - 2} rows)")


if __name__ == "__main__":
    main()
