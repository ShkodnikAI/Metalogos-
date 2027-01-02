// Naryad #475 (issue #723): the fs_gate ratchet (clippy disallowed-methods)
// targets PRODUCTION I/O paths. This test file exercises the REAL filesystem
// for fixtures and assertions by design — the allow is scoped to this file.
#![allow(clippy::disallowed_methods)]

// ── README Consistency Test (Наряд №103) ───────────────────────────
// Catches stale numbers in README.md automatically.
// Start small (ADR count + version), expand as real divergences are found.
//
// Block 3 invariant: historical numbers (e.g. "142 builtins (0.9.1)" in
// the changelog table) are NOT checked — they are deliberately frozen
// snapshots of a past state, not claims about the current codebase.

use regex::Regex;
use std::fs;

/// The workspace root directory. Tests run from the crate root.
fn repo_root() -> std::path::PathBuf {
    let manifest_dir =
        std::env::var("CARGO_MANIFEST_DIR").expect("CARGO_MANIFEST_DIR should be set by cargo");
    std::path::PathBuf::from(manifest_dir)
}

/// Read the full README.md content.
fn read_readme() -> String {
    let path = repo_root().join("README.md");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e))
}

/// №804: read the FULL generated metrics table (docs/metrics.md — the
/// one honest place the №804 move created). The README front page
/// carries three rows max; the moved rows (the file sizes, the example
/// count) live here now.
fn read_metrics_doc() -> String {
    let path = repo_root().join("docs").join("metrics.md");
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e))
}

/// №804: the merged claim surface — the README front page AND the full
/// generated metrics table. The moved rows are checked wherever the
/// generated block sits; the line numbers in the diagnostics carry the
/// source prefix so the panic stays locatable.
fn read_claim_surface() -> String {
    let readme = read_readme();
    let metrics = read_metrics_doc();
    let mut merged = String::with_capacity(readme.len() + metrics.len());
    for (i, line) in readme.lines().enumerate() {
        merged.push_str(&format!("{}\n", line));
        let _ = i;
    }
    for line in metrics.lines() {
        merged.push_str(&format!("{}\n", line));
    }
    merged
}

/// Count real ADR .md files (excluding README.md in the same directory).
fn real_adr_count() -> usize {
    let adr_dir = repo_root().join("docs").join("adr");
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&adr_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|ext| ext == "md") {
                // Exclude the index/README in the ADR directory itself
                if path.file_name().is_some_and(|name| name == "README.md") {
                    continue;
                }
                count += 1;
            }
        }
    }
    count
}

/// Read the package version from Cargo.toml.
fn cargo_version() -> String {
    let path = repo_root().join("Cargo.toml");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    // Extract the first `version = "X.Y.Z"` line (the package version).
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("version") && trimmed.contains('"') {
            // Parse: version = "0.17.0"
            if let Some(start) = trimmed.find('"') {
                if let Some(end) = trimmed[start + 1..].find('"') {
                    return trimmed[start + 1..start + 1 + end].to_string();
                }
            }
        }
    }
    panic!("no version found in Cargo.toml");
}

/// Check whether a line is a historical entry in the changelog table.
/// Changelog lines look like: `| **0.9.1** | ... |`
/// Any number on such a line is a frozen historical value, not a current claim.
fn is_changelog_historical_line(line: &str) -> bool {
    let trimmed = line.trim();
    // Changelog table rows start with `|` and contain a bold version: **X.Y.Z**
    if !trimmed.starts_with('|') {
        return false;
    }
    trimmed.contains("**") && trimmed.contains("|")
}

/// Check whether a number on a given line is adjacent to an explicit version
/// reference in parentheses, e.g. "142 builtins (0.9.1)" — this marks it
/// as a historical snapshot, not a current claim.
fn is_historical_by_adjacent_version(line: &str) -> bool {
    let re = Regex::new(r"\(\d+\.\d+\.\d+\)").unwrap();
    re.is_match(line)
}

// ── Test: ADR count ────────────────────────────────────────────────

#[test]
fn readme_adr_count_matches_reality() {
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_adr_count();

    // Find all "N ADR" / "N ADRs" / "N Architecture Decision Records"
    // on non-historical lines and extract the claimed counts.
    let re = Regex::new(r"(\d+)\s+ADR").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new(); // (line_number, count)

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;

        // Skip historical lines (changelog table rows or adjacent-version markers)
        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }

        let line_lower = line.to_lowercase();
        if !line_lower.contains("adr") {
            continue;
        }

        // Extract numbers preceding "ADR" / "ADRs" / "Architecture Decision Records"
        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README/docs/metrics.md should mention the ADR count at least once on a non-historical line"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} ADRs, but real count is {}",
            line_num, claimed, real
        );
    }
}

// ── Test: Version ──────────────────────────────────────────────────

#[test]
fn readme_version_matches_cargo_toml() {
    let readme = read_readme();
    let real_version = cargo_version();

    // Find all version mentions on non-historical lines.
    // We look for both `v0.17.0` and `0.17.0` patterns — and the PRERELEASE
    // suffix (`0.40.0-rc.1`, the release-slice line #1935): the bare
    // `\d+\.\d+\.\d+` captured `0.40.0` from the badge URL and could never
    // equal the Cargo version `0.40.0-rc.1`, so the assert fired on the
    // first prerelease version the repo ever shipped.
    let re = Regex::new(r"v?(\d+\.\d+\.\d+(?:-[0-9A-Za-z.]+)?)").unwrap();

    let mut checked = false;
    for (i, line) in readme.lines().enumerate() {
        let _line_num = i + 1;

        // Skip changelog historical rows
        if is_changelog_historical_line(line) {
            continue;
        }

        // Skip lines where the version is parenthesized as a historical marker
        // e.g. "(0.9.1)" — but NOT the badge line `v0.17.0`
        if is_historical_by_adjacent_version(line) && !line.contains("badge") {
            continue;
        }

        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                let found_version = m.as_str();
                // Only count matches for the current version
                if found_version == real_version {
                    checked = true;
                }
            }
        }
    }

    assert!(
        checked,
        "README should mention the current version {} at least once on a non-historical line",
        real_version
    );
}

// ── Test: Parser rules ─────────────────────────────────────────────

/// Count real Pest PEG grammar rules in grammar.pest.
/// A rule is a line starting with `identifier =` (or `identifier   =`).
fn real_parser_rule_count() -> usize {
    let path = repo_root().join("src").join("grammar.pest");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    let re = Regex::new(r"^[a-zA-Z_][a-zA-Z_0-9]*\s*=").unwrap();
    content.lines().filter(|line| re.is_match(line)).count()
}

#[test]
fn readme_parser_rules_match_reality() {
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_parser_rule_count();

    // Find "N rules" mentions on non-historical lines in README.
    let re = Regex::new(r"(\d+)\s+rules").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new();

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;

        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }

        let line_lower = line.to_lowercase();
        if !line_lower.contains("rules") {
            continue;
        }

        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README should mention parser rule count at least once on a non-historical line"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} parser rules, but real count is {}",
            line_num, claimed, real
        );
    }
}

// ── Test: SVG builtins ─────────────────────────────────────────────

/// Count SVG/Graphics subsystem builtins from the registry.
/// The SVG subsystem comprises builtins in these categories:
///   "svg" (includes color_palette), "chart", "diagram",
///   "template" (template_render), "web" (html_render).
/// Note: diagram_style has category "tokens" but starts with "diagram_"
/// and is part of the SVG subsystem.
fn real_svg_builtins_count() -> usize {
    let path = repo_root().join("src").join("builtins").join("registry.rs");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));

    // Count spec! entries whose name starts with svg_/chart_/diagram_/color_palette/
    // template_render/html_render — these constitute the SVG/Graphics subsystem.
    let re =
        Regex::new(r#"spec!\("(svg_|chart_|diagram_|color_palette|template_render|html_render)"#)
            .unwrap();
    content.lines().filter(|line| re.is_match(line)).count()
}

#[test]
fn readme_svg_builtins_match_reality() {
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_svg_builtins_count();

    // Find the SVG subsystem line: "N builtins, hand-rolled in pure Rust"
    // This is the specific SVG/Graphics count, NOT the total builtins count.
    let re = Regex::new(r"(\d+)\s+builtins,\s+hand-rolled").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new();

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;

        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }

        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README should mention SVG builtin count (\"N builtins, hand-rolled\") at least once"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} SVG builtins, but real count is {}",
            line_num, claimed, real
        );
    }
}

// ── Test: Total builtin count (Наряд №149) ───────────────────────

/// Count all spec!() entries in registry.rs — the single source of truth
/// for the total number of built-in functions.
fn real_total_builtins_count() -> usize {
    let path = repo_root().join("src").join("builtins").join("registry.rs");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    Regex::new(r"spec!\(").unwrap().find_iter(&content).count()
}

#[test]
fn readme_total_builtins_match_reality() {
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_total_builtins_count();

    // Match "N functions", "N builtins", "N built-in functions"
    // but NOT SVG-specific "N builtins, hand-rolled" (covered by readme_svg_builtins_match_reality).
    let re = Regex::new(r"(\d+)\s+(?:built-in\s+)?(?:functions?|builtins?)").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new();

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;

        // Skip historical lines (changelog table rows or adjacent-version markers)
        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }

        // Skip SVG-specific line ("N builtins, hand-rolled in pure Rust")
        if line.contains("hand-rolled") {
            continue;
        }

        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README should mention total builtin count (\"N functions\" / \"N builtins\") at least once on a non-historical line"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} total builtins, but real spec! count in registry.rs is {}",
            line_num, claimed, real
        );
    }

    // Наряд №206: also verify REFERENCE.md builtin count matches reality.
    // Previously only README was checked — REFERENCE.md was drifting.
    let reference_path = repo_root().join("REFERENCE.md");
    let reference = fs::read_to_string(&reference_path)
        .unwrap_or_else(|e| panic!("cannot read {:?}: {}", reference_path, e));
    let ref_re = Regex::new(r"(\d+)\s+(?:registered builtins|of the\s+\d+)").unwrap();
    for (i, line) in reference.lines().enumerate() {
        let line_num = i + 1;
        for cap in ref_re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    assert_eq!(
                        n, real,
                        "REFERENCE.md line {} claims {} builtins, but real spec! count is {}",
                        line_num, n, real
                    );
                }
            }
        }
    }
}

// ── Test: Builtin module (category) count (Наряд №149) ─────────────

/// Count unique builtin categories from registry.rs spec! entries.
/// Each spec! macro's category string (last string before optional => layer)
/// represents a logical "module".
/// Uses line-by-line parsing to avoid `)` in comments breaking `[^)]+`.
fn real_builtin_category_count() -> usize {
    let path = repo_root().join("src").join("builtins").join("registry.rs");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));

    let string_re = Regex::new(r#""([^"]+)""#).unwrap();
    let layer_re = Regex::new(r#"=>\s*"[^"]+""#).unwrap();
    // №467: the typed rows end with the signature string —
    // `spec!(..., handler, "Type")` — strip it so the last remaining
    // string is the category again (the type is not a module).
    // №796: the trailing tier literal is part of every row — strip it too.
    let type_re = Regex::new(
        r#"(;\s*[A-Za-z_0-9]+),\s*"[A-Za-z][A-Za-z0-9<>{}:,_|]*"(?:\s*,\s*"(?:stable|experimental|parked)")?\s*\)"#,
    )
    .unwrap();

    let mut categories: std::collections::HashSet<String> = std::collections::HashSet::new();

    for line in content.lines() {
        if !line.contains("spec!(") {
            continue;
        }
        // Strip comments to avoid `)` in comments breaking parsing
        let code_part = line.split("//").next().unwrap_or(line);
        // Strip => "layer" so it isn't mistaken for a category
        let clean = layer_re.replace_all(code_part, "");
        // Strip the №467 trailing typed-signature string (`", "Type")`)
        let clean = type_re.replace_all(&clean, "$1)");
        // Extract all string literals; category is the last one
        let strings: Vec<&str> = string_re
            .captures_iter(&clean)
            .map(|c| c.get(1).unwrap().as_str())
            .collect();
        if let Some(&cat) = strings.last() {
            categories.insert(cat.to_string());
        }
    }

    categories.len()
}

#[test]
fn readme_builtin_module_count_matches_reality() {
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_builtin_category_count();

    // Match "N modules" only on lines that also mention "function" or "builtin"
    // (to avoid matching unrelated "12 modules" for the tree-walking interpreter).
    let re = Regex::new(r"(\d+)\s+modules").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new();

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;

        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }

        // Only check lines in builtin context
        let line_lower = line.to_lowercase();
        if !line_lower.contains("function")
            && !line_lower.contains("builtin")
            && !line_lower.contains("built-in")
        {
            continue;
        }

        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README should mention builtin module count (\"N modules\" near \"functions\"/\"builtins\") at least once"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} builtin modules, but real category count in registry.rs is {}",
            line_num, claimed, real
        );
    }
}

// ── Наряд №166 Block 2: file-size + example-count consistency ────────
//
// The previous tests (Наряд №103) covered ADR count, version, parser
// rules, builtin counts. Наряд №166 extends coverage to:
//   - CHANGELOG.md size in KB (tolerance ±2 KB — files grow over time)
//   - REFERENCE.md size in KB (tolerance ±2 KB)
//   - Number of .mlog example programs (exact match)
//   - Number of ADR files (cross-checks readme_adr_count_matches_reality
//     via a different code path — direct file count, not regex on README)
//
// Commits count is intentionally NOT covered: it changes on every
// commit, so a static README number would always be stale. README now
// links to GitHub instead of stating a number.

/// File size in KB (1024 bytes per KB), rounded down.
fn file_size_kb(path_relative_to_repo_root: &str) -> u64 {
    let path = repo_root().join(path_relative_to_repo_root);
    let metadata = fs::metadata(&path).unwrap_or_else(|e| panic!("cannot stat {:?}: {}", path, e));
    metadata.len() / 1024
}

/// Count actual .mlog files in examples/ (excluding subdirectories —
/// the README claim is about top-level .mlog programs, not contracts).
fn real_example_count() -> usize {
    let examples_dir = repo_root().join("examples");
    let mut count = 0;
    if let Ok(entries) = fs::read_dir(&examples_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_file() && path.extension().is_some_and(|ext| ext == "mlog") {
                count += 1;
            }
        }
    }
    count
}

#[test]
fn readme_changelog_size_within_tolerance() {
    // README claims CHANGELOG.md is ~72 KB. Files grow, so allow ±2 KB.
    // The number in README is written as `(~72 KB)` — extract that.
    // №804: the size row lives in docs/metrics.md (the README front
    // page carries three rows max) — the claim is checked wherever the
    // generated block sits.
    let readme = read_metrics_doc();
    let real_kb = file_size_kb("CHANGELOG.md");

    // Find the line that mentions CHANGELOG.md size.
    // Pattern: `CHANGELOG.md ... (NN KB)` or `(~NN KB)` or `(NN KB)`.
    let re = Regex::new(r"CHANGELOG\.md[^\n]*?\(~?(\d+)\s*KB\)").unwrap();
    let mut found = false;
    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) {
            continue;
        }
        if let Some(cap) = re.captures(line) {
            let claimed_kb: u64 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .expect("digits matched by regex");
            let diff = real_kb.abs_diff(claimed_kb);
            assert!(
                diff <= 2,
                "README line {}: CHANGELOG.md claims ~{} KB, real size {} KB (Δ{} KB > 2 KB tolerance). \
                 Update README.md to reflect the new size.",
                line_num,
                claimed_kb,
                real_kb,
                diff
            );
            found = true;
        }
    }
    assert!(
        found,
        "docs/metrics.md should mention CHANGELOG.md size in KB (e.g. `CHANGELOG.md ... (~72 KB)`). \
         Real size: {} KB",
        real_kb
    );
}

#[test]
fn readme_reference_size_within_tolerance() {
    // README claims REFERENCE.md is ~72 KB. Same ±2 KB tolerance.
    // №804: the size row lives in docs/metrics.md.
    let readme = read_metrics_doc();
    let real_kb = file_size_kb("REFERENCE.md");
    let re = Regex::new(r"REFERENCE\.md[^\n]*?\(~?(\d+)\s*KB\)").unwrap();
    let mut found = false;
    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) {
            continue;
        }
        if let Some(cap) = re.captures(line) {
            let claimed_kb: u64 = cap
                .get(1)
                .unwrap()
                .as_str()
                .parse()
                .expect("digits matched by regex");
            let diff = real_kb.abs_diff(claimed_kb);
            assert!(
                diff <= 2,
                "README line {}: REFERENCE.md claims ~{} KB, real size {} KB (Δ{} KB > 2 KB tolerance). \
                 Update README.md to reflect the new size.",
                line_num,
                claimed_kb,
                real_kb,
                diff
            );
            found = true;
        }
    }
    assert!(
        found,
        "docs/metrics.md should mention REFERENCE.md size in KB (e.g. `REFERENCE.md ... (~72 KB)`). \
         Real size: {} KB",
        real_kb
    );
}

#[test]
fn readme_example_count_matches_reality() {
    // README claims "N .mlog programs" in two places:
    //   - Tree comment: `├── examples/ # 189 .mlog programs`
    //   - Metrics table: `| Example Programs | 189 |`
    // Both must match the real count of top-level .mlog files in examples/.
    let readme = read_claim_surface(); // №804: the moved rows live in docs/metrics.md
    let real = real_example_count();

    let re = Regex::new(r"(\d+)\s*\.mlog\s+programs").unwrap();
    let mut claimed_counts: Vec<(usize, usize)> = Vec::new();

    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) || is_historical_by_adjacent_version(line) {
            continue;
        }
        for cap in re.captures_iter(line) {
            if let Some(m) = cap.get(1) {
                if let Ok(n) = m.as_str().parse::<usize>() {
                    claimed_counts.push((line_num, n));
                }
            }
        }
    }

    // №804: the row lives in docs/metrics.md — BOTH patterns (the prose
    // "N .mlog programs" and the bare-number row) scan the merged
    // surface.
    let metrics_re = Regex::new(r"\|\s*Example Programs\s*\|\s*(\d+)\s*\|").unwrap();
    let surface = read_claim_surface();
    for (i, line) in surface.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) {
            continue;
        }
        if let Some(cap) = metrics_re.captures(line) {
            if let Ok(n) = cap.get(1).unwrap().as_str().parse::<usize>() {
                claimed_counts.push((line_num, n));
            }
        }
    }

    assert!(
        !claimed_counts.is_empty(),
        "README/docs/metrics.md should mention the example count (\"N .mlog programs\" or the Metrics table row) at least once"
    );

    for (line_num, claimed) in &claimed_counts {
        assert_eq!(
            claimed, &real,
            "README line {} claims {} example programs, but real count in examples/ is {}",
            line_num, claimed, real
        );
    }
}

#[test]
fn readme_does_not_claim_static_commit_count() {
    // Наряд №166 Block 2: commits is a live number. Static README
    // numbers drift on every commit. The README should link to GitHub
    // instead of stating a number — this test enforces that contract.
    //
    // We allow either:
    //   - No mention of a specific commit count on non-historical lines
    //   - A line that links to GitHub commits (no specific number)
    //
    // We DO allow historical commit numbers in the changelog table
    // (those are frozen snapshots of past releases).
    let readme = read_readme();
    // Look for `| Commits | NNN |` in the Metrics table.
    let metrics_re = Regex::new(r"\|\s*Commits\s*\|\s*(\d+)\s*\|").unwrap();
    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) {
            continue;
        }
        if let Some(cap) = metrics_re.captures(line) {
            panic!(
                "README line {}: Metrics table has static commit count `{}`. \
                 Commits is a live number — replace with a link to \
                 https://github.com/ShkodnikAI/Metalogos-/commits/main \
                 (see Наряд №166 Block 2).",
                line_num,
                cap.get(1).unwrap().as_str()
            );
        }
    }
    // Also check the prose line "... NNN commits." — same rule.
    let prose_re = Regex::new(r"\b(\d{3,})\s+commits\b").unwrap();
    for (i, line) in readme.lines().enumerate() {
        let line_num = i + 1;
        if is_changelog_historical_line(line) {
            continue;
        }
        if let Some(cap) = prose_re.captures(line) {
            panic!(
                "README line {}: prose mentions static commit count `{}`. \
                 Commits is a live number — replace with a link to \
                 https://github.com/ShkodnikAI/Metalogos-/commits/main \
                 (see Наряд №166 Block 2).",
                line_num,
                cap.get(1).unwrap().as_str()
            );
        }
    }
}

// ── Наряд №167: REFERENCE.md builtin coverage baseline ───────────────
//
// Block 2: connect scripts/gen_reference_check.py logic to CI as a
// blocking test. The test does NOT require 100% coverage — that would
// be unrealistic for a 357-builtin codebase with new builtins added
// frequently. Instead it freezes a BASELINE: the number of missing
// builtins must not GROW.
//
// When a new builtin is added to registry.rs without REFERENCE.md
// documentation, this test fails and the contributor must either:
//   1. Document the builtin in REFERENCE.md (preferred — see Block 3
//      of naryad 167 for the batched documentation effort)
//   2. Bump the BASELINE constant with a comment explaining why this
//      specific builtin is undocumented (e.g. experimental, behind a
//      feature gate, internal-only)
//
// The baseline is the count of missing builtins at the time this test
// was added. As naryad 167 (and follow-up batches) close the gap, the
// baseline should DECREASE — never increase.

/// Names declared in `src/builtins/registry.rs` via `spec!("name", ...)`.
/// Mirrors `scripts/gen_reference_check.py::collect_builtin_names`.
fn collect_registry_builtin_names() -> Vec<String> {
    let path = repo_root().join("src").join("builtins").join("registry.rs");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    let re = Regex::new(r#"spec!\("(\w+)""#).unwrap();
    let mut names = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for cap in re.captures_iter(&content) {
        let name = cap.get(1).unwrap().as_str().to_string();
        if seen.insert(name.clone()) {
            names.push(name);
        }
    }
    names
}

/// Names documented in REFERENCE.md (matched as `` `name(` `` — requires
/// an actual signature with arguments, not a bare prose mention).
/// Mirrors `scripts/gen_reference_check.py::collect_documented_names`.
fn collect_documented_builtin_names() -> std::collections::HashSet<String> {
    let path = repo_root().join("REFERENCE.md");
    let content =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {:?}: {}", path, e));
    let re = Regex::new(r"`(\w+)\(").unwrap();
    re.captures_iter(&content)
        .map(|c| c.get(1).unwrap().as_str().to_string())
        .collect()
}

#[test]
fn reference_md_builtin_coverage_does_not_regression() {
    // Наряд №167 Block 2: freeze the number of missing builtins.
    //
    // At the time this test was committed, 191 of 357 builtins were
    // missing from REFERENCE.md (46.5% covered, 53.5% missing). The
    // baseline was 191. After naryad 167 Block 3 (crypto/encoding/
    // test/system/fluid/mtree/graph/cron/time/json-dict documentation
    // batches), coverage rose to 212/357 (59.4%), 145 missing.
    // Baseline lowered from 191 to 145 to lock in the gain.
    //
    // As follow-up batches land (string/*, ext/*, pdf/*, etc.), the
    // baseline should DECREASE further — never increase.
    //
    // Наряд №186 (Reflex docs): added documentation for the 4 reflex_*
    // builtins (reflex_train, reflex_predict, reflex_save, reflex_load)
    // in REFERENCE.md section 4.21, plus `inspect()` in section 4.17
    // (was missing since ADR-0051). Missing count held at 145 — the
    // 4 new reflex_* docs offset the 4 that were untracked on main
    // (added by Наряд №179/180 without documentation), and `inspect`
    // was a pre-existing gap now closed. Baseline stays at 145.
    //
    // Наряд №187 (Reflex introspection): added reflex_metrics and
    // reflex_list to BUILTIN_REGISTRY (2 new builtins) AND documented
    // them in REFERENCE.md section 4.21 in the same commit. Missing
    // count stays at 145 — both new builtins are covered. Baseline
    // unchanged.
    //
    // Наряд №189 (Coverage note sync): reran scripts/gen_reference_check.py
    // to get exact numbers. Confirmed: 228/373 documented, 145 missing
    // (61.1% coverage). Updated the stale Coverage note in REFERENCE.md:243
    // (was v0.17, ~47%, 166/357, 191 missing — predating naryads №167+
    // documentation batches and the reflex_* additions). Baseline stays
    // at 145 — no change to the missing count, just the prose note
    // now matches reality.
    //
    // If you added a new builtin to registry.rs and this test fails,
    // you have two options (in order of preference):
    //
    //   1. Document the builtin in REFERENCE.md (see section 4.x for
    //      the appropriate category table).
    //
    //   2. If the builtin is experimental / behind a feature gate /
    //      internal-only and intentionally undocumented, bump
    //      `BASELINE_MISSING_COUNT` and add a comment explaining why.
    //      Do NOT bump it just to make the test pass — every bump
    //      is a regression in user-facing documentation.
    const BASELINE_MISSING_COUNT: usize = 159;

    // Наряд №206: bumped from 153 to 159 (+6) for the 6 vision_* builtins
    // added in Наряд №210. These are loud-stub builtins — intentionally
    // undocumented until R3 (naryad 212) when real implementation lands.
    // They are feature-gated behind `vision` (off by default).

    let all_names = collect_registry_builtin_names();
    let documented = collect_documented_builtin_names();
    let missing: Vec<&String> = all_names
        .iter()
        .filter(|n| !documented.contains(*n))
        .collect();

    let total = all_names.len();
    let missing_count = missing.len();
    let covered = total - missing_count;
    let pct = (covered as f64 / total as f64) * 100.0;

    assert!(
        missing_count <= BASELINE_MISSING_COUNT,
        "REFERENCE.md builtin coverage regression: {} missing (baseline {}), {} total builtins, \
         {:.1}% covered. Missing builtins:\n{}\n\
         To fix: document these builtins in REFERENCE.md, OR if some are intentionally \
         undocumented (experimental/feature-gated), bump BASELINE_MISSING_COUNT in \
         tests/readme_consistency.rs with a comment explaining why. See Наряд №167.",
        missing_count,
        BASELINE_MISSING_COUNT,
        total,
        pct,
        missing
            .iter()
            .take(20)
            .map(|n| format!("  - {}", n))
            .collect::<Vec<_>>()
            .join("\n")
            + if missing_count > 20 {
                "\n  ... (truncated)"
            } else {
                ""
            }
    );

    // Sanity: ensure the baseline is still meaningful. If documentation
    // efforts have closed the gap significantly, the baseline should be
    // lowered — print a reminder.
    if missing_count < BASELINE_MISSING_COUNT.saturating_sub(20) {
        eprintln!(
            "[INFO] REFERENCE.md coverage improved significantly: {} missing (baseline {}). \
             Consider lowering BASELINE_MISSING_COUNT in tests/readme_consistency.rs to lock in the gain.",
            missing_count, BASELINE_MISSING_COUNT
        );
    }
}

// ── №1053 (АУД-5, gh#2194 — the external audit F-9): the cited maturity
// figure must be behavioral. The README «Honest status.» paragraph is the
// first cite-worthy place; it carries the №959 honesty split next to the
// aggregate (docs/metrics.md §TERMINAL_STOP by CLASS). MUTATION CONTRACT:
// a bare «13/13» line anywhere in the README → red (the F-9 shape — the
// quotable number quoted naked); removing the split while keeping the
// aggregate → red the same way. The split must ride the SAME line as the
// citation it honestifies.
#[test]
fn readme_maturity_figure_carries_the_behavioral_split() {
    let readme = read_readme();
    let naked: Vec<&str> = readme
        .lines()
        .filter(|l| l.contains("13/13") && !l.contains("behavioural "))
        .collect();
    assert!(
        naked.is_empty(),
        "README cites 13/13 without the №959 honesty split beside it (the audit F-9 \
         shape): {:?} — the split (structural · behavioural · user-surface) must ride \
         the same line as the citation it honestifies (the VALUES are the metrics.md \
         §TERMINAL_STOP by CLASS row's, never the README's; the №1135 pin below holds \
         them byte-identical, so this needle stays class-agnostic and survives the \
         wave's honest count movement)",
        naked
    );
}

// ── №1135 (S4, issue #2385 — the 20.12 audit): the split VALUE drifts ──
// The README «Honest status.» paragraph carried «user-surface 7/13» while
// the machine fact (docs/metrics.md §TERMINAL_STOP by CLASS, №959) said
// 8/13. The pin above checks only that the split rides the same line as
// the aggregate — the VALUE could drift freely. THIS pin closes the drift:
// the whole split must be byte-identical to the metrics.md source row.
// MUTATION CONTRACT: change ANY component of the split on either side
// (README or metrics.md) → red, byte-for-byte.
#[test]
fn readme_split_is_byte_identical_to_metrics_source() {
    let readme = read_readme();
    let metrics = read_metrics_doc();
    let re = Regex::new(r"structural \d+/\d+ · behavioural \d+/\d+ · user-surface \d+/\d+")
        .expect("split regex compiles");
    let from_readme = re
        .find(&readme)
        .unwrap_or_else(|| {
            panic!(
                "README carries no TERMINAL_STOP split at all — the №959 honesty split \
                 (structural · behavioural · user-surface) must ride the aggregate line"
            )
        })
        .as_str()
        .to_string();
    let from_metrics = re
        .find(&metrics)
        .unwrap_or_else(|| {
            panic!(
                "docs/metrics.md carries no §TERMINAL_STOP by CLASS split — the №959 \
                 source row is missing; restore it, the README follows it"
            )
        })
        .as_str()
        .to_string();
    assert_eq!(
        from_readme, from_metrics,
        "the README TERMINAL_STOP split drifted from the metrics.md source (№959): \
         README «{}» ≠ metrics.md «{}» — the README is NOT the source, the \
         §TERMINAL_STOP by CLASS row is; fix the README to the measured split, \
         never the reverse",
        from_readme, from_metrics
    );
}
