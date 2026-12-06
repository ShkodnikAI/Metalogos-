#!/usr/bin/env python3
"""Naryad №1042 (issue #2163): the icon-registry generator.

Reads the vendored original SVG files (vendor/icons/tabler/*.svg —
Tabler Icons, MIT; vendor/icons/simple/*.svg — Simple Icons, CC0) and
regenerates src/builtins/svg/icon_paths.rs deterministically: the same
vendor directory always produces the same Rust module.

- Tabler outline icons are STROKED: rendered with stroke="currentColor"
  fill="none" stroke-width="2" (the 10 starter icons' style).
- Simple Icons brand silhouettes are FILLED: rendered with
  fill="currentColor" stroke="none" (their native single-path style).

The vendor directory is the single source of truth: to add an icon,
drop its SVG into vendor/icons/<set>/, add the name→file mapping to
NAME_MAP below, run this script, commit both. The legacy 10 paths are
carried verbatim (they were sourced from Tabler before the generator
existed; their vendor originals were lost to history, so they are
pinned here as the record).

Usage: python3 scripts/build-icons.py
"""
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
VENDOR_TABLER = os.path.join(ROOT, "vendor", "icons", "tabler")
VENDOR_SIMPLE = os.path.join(ROOT, "vendor", "icons", "simple")
OUT = os.path.join(ROOT, "src", "builtins", "svg", "icon_paths.rs")

# The name→(set, file) mapping. The name is the public svg_icon /
# diagram_architecture `icon` vocabulary; the file is the vendored
# original. Keys MUST stay sorted (the generator emits a sorted table).
NAME_MAP = {
    # ── the legacy 10 (paths pinned verbatim, source: Tabler MIT) ──
    "server": ("legacy", None),
    "laptop": ("legacy", None),
    "phone": ("legacy", None),
    "database": ("legacy", None),
    "cloud": ("legacy", None),
    "arrow-right": ("legacy", None),
    "check": ("legacy", None),
    "warning": ("legacy", None),
    "user": ("legacy", None),
    "document": ("legacy", None),
    # ── Tabler Icons (MIT), outline set — renamed where the public
    #    name differs from the upstream file name ──
    "api": ("tabler", "api"),
    "payment": ("tabler", "cash"),
    "email": ("tabler", "mail"),
    "search": ("tabler", "search"),
    "desktop": ("tabler", "device-desktop"),
    "mobile": ("tabler", "device-mobile"),
    "tablet": ("tabler", "device-tablet"),
    "layers": ("tabler", "stack-2"),
    "branch": ("tabler", "git-branch"),
    "git-fork": ("tabler", "git-fork"),
    "terminal": ("tabler", "terminal-2"),
    "chart": ("tabler", "chart-bar"),
    "lock": ("tabler", "lock"),
    "key": ("tabler", "key"),
    "globe": ("tabler", "globe"),
    "browser": ("tabler", "browser"),
    "file": ("tabler", "file"),
    "folder": ("tabler", "folder"),
    "settings": ("tabler", "settings"),
    "filter": ("tabler", "filter"),
    "clock": ("tabler", "clock"),
    "calendar": ("tabler", "calendar"),
    "cpu": ("tabler", "cpu"),
    "network": ("tabler", "network"),
    "shield": ("tabler", "shield"),
    "shield-lock": ("tabler", "shield-lock"),
    "database-export": ("tabler", "database-export"),
    "database-import": ("tabler", "database-import"),
    "robot": ("tabler", "robot"),
    "brain": ("tabler", "brain"),
    "link": ("tabler", "link"),
    "external-link": ("tabler", "external-link"),
    "download": ("tabler", "download"),
    "upload": ("tabler", "upload"),
    # ── Simple Icons (CC0) — the brand silhouettes, filled rendering ──
    "docker": ("simple", "docker"),
    "kubernetes": ("simple", "kubernetes"),
    "python": ("simple", "python"),
    "rust": ("simple", "rust"),
    "mysql": ("simple", "mysql"),
    "postgresql": ("simple", "postgresql"),
    "redis": ("simple", "redis"),
    "nginx": ("simple", "nginx"),
    "kafka": ("simple", "apachekafka"),
    "elasticsearch": ("simple", "elasticsearch"),
    "grafana": ("simple", "grafana"),
    "prometheus": ("simple", "prometheus"),
    "react": ("simple", "react"),
    "node": ("simple", "nodedotjs"),
    "github": ("simple", "github"),
    "linux": ("simple", "linux"),
}

# The legacy 10 path strings, carried verbatim from primitives.rs
# (the pre-generator record; source: Tabler Icons, MIT).
LEGACY_PATHS = {
    "server": "M3 4m0 3 0 8a1 1 0 0 0 1 1h16a1 1 0 0 0 1 -1v-8a1 1 0 0 0 -1 -1h-16a1 1 0 0 0 -1 1zm0 -3.5m0 1a1 1 0 0 1 1 -1h16a1 1 0 0 1 1 1v0a1 1 0 0 1 -1 1h-16a1 1 0 0 1 -1 -1zm7 4.5l0 .01m-7 4l0 .01m7 0l0 .01",
    "laptop": "M3 19h18M5 6m0 1a1 1 0 0 1 1 -1h12a1 1 0 0 1 1 1v8a1 1 0 0 1 -1 1h-12a1 1 0 0 1 -1 -1zm3 12h8",
    "phone": "M5 4m0 2a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2zm6 1l2 0",
    "database": "M4 6m0 3a8 3 0 1 0 16 0a8 3 0 1 0 -16 0M4 6v6a8 3 0 0 0 16 0v-6M4 12v6a8 3 0 0 0 16 0v-6",
    "cloud": "M7 18a4 4 0 0 1 0 -8a6 6 0 0 1 11.5 1.5a3.5 3.5 0 0 1 -.5 6.5z",
    "arrow-right": "M5 12l14 0m-4 -4l4 4l-4 4",
    "check": "M5 12l5 5l9 -10",
    "warning": "M12 9v4m0 4l0 .01M10.285 3.875l-7.285 12.625a1 1 0 0 0 .86 1.5h14.29a1 1 0 0 0 .86 -1.5l-7.285 -12.625a1 1 0 0 0 -1.72 0z",
    "user": "M12 7m-4 0a4 4 0 1 0 8 0a4 4 0 1 0 -8 0M5.5 21a6.5 6.5 0 0 1 13 0",
    "document": "M14 3v4a1 1 0 0 0 1 1h4M5 3m0 2a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2zm5 8h4m-4 4h4",
}

# One d attribute per SVG file: Tabler outline icons may carry several
# <path> elements — they are joined with a space (the legacy style).
PATH_RE = re.compile(r'<path[^>]*\bd="([^"]+)"')


def read_paths(directory: str, stem: str) -> str:
    fp = os.path.join(directory, stem + ".svg")
    if not os.path.exists(fp):
        sys.exit(f"build-icons: the vendor file is missing: {fp} — add it, then re-run")
    text = open(fp, encoding="utf-8").read()
    paths = PATH_RE.findall(text)
    if not paths:
        sys.exit(f"build-icons: no path data found in {fp}")
    return " ".join(paths)


def main() -> None:
    rows = []  # (name, d, filled)
    for name in sorted(NAME_MAP):
        set_name, stem = NAME_MAP[name]
        if set_name == "legacy":
            rows.append((name, LEGACY_PATHS[name], False))
        elif set_name == "tabler":
            rows.append((name, read_paths(VENDOR_TABLER, stem), False))
        else:
            rows.append((name, read_paths(VENDOR_SIMPLE, stem), True))
    n_stroke = sum(1 for _, _, f in rows if not f)
    n_fill = len(rows) - n_stroke

    lines = []
    lines.append("//! AUTO-GENERATED by scripts/build-icons.py — DO NOT EDIT BY HAND.")
    lines.append("//! The vendor directory (vendor/icons/) is the source of truth:")
    lines.append("//! edit the mapping there, re-run the generator, commit both.")
    lines.append("//!")
    lines.append("//! Naryad №1042 (issue #2163): the iconoteka extended 10 → {} names:".format(len(rows)))
    lines.append("//! {} stroked from Tabler Icons (MIT, outline set) and {} brand".format(n_stroke, n_fill))
    lines.append("//! silhouettes from Simple Icons (CC0), both through currentColor.")
    lines.append("")
    lines.append("/// One icon glyph: the path data plus the rendering style (a Tabler")
    lines.append("/// outline glyph is STROKED, a Simple Icons silhouette is FILLED).")
    lines.append("pub(crate) struct IconGlyph {")
    lines.append("    pub d: &'static str,")
    lines.append("    pub filled: bool,")
    lines.append("}")
    lines.append("")
    lines.append("/// The sorted icon-name → glyph table (the registry itself).")
    lines.append("static ICON_GLYPHS: &[(&str, &str, bool)] = &[")
    for name, d, filled in rows:
        lines.append('    ("{}", "{}", {}),'.format(name, d, "true" if filled else "false"))
    lines.append("];")
    lines.append("")
    lines.append("/// The sorted icon-name vocabulary (drives the refusal messages).")
    lines.append("pub(crate) static ICON_NAMES: &[&str] = &[")
    for name, _, _ in rows:
        lines.append('    "{}",'.format(name))
    lines.append("];")
    lines.append("")
    lines.append("/// Map icon name to its glyph. Returns None for unknown names.")
    lines.append("pub(crate) fn icon_glyph(name: &str) -> Option<IconGlyph> {")
    lines.append("    let idx = ICON_GLYPHS.binary_search_by(|(n, _, _)| (*n).cmp(name)).ok()?;")
    lines.append("    let (d, filled) = (ICON_GLYPHS[idx].1, ICON_GLYPHS[idx].2);")
    lines.append("    Some(IconGlyph { d, filled })")
    lines.append("}")
    lines.append("")
    lines.append("/// The `Available: ...` refusal payload (the full sorted vocabulary).")
    lines.append("pub(crate) fn icon_names_message() -> String {")
    lines.append("    ICON_NAMES.join(\", \")")
    lines.append("}")
    content = "\n".join(lines) + "\n"
    open(OUT, "w", encoding="utf-8").write(content)
    print(f"icon_paths.rs: {len(rows)} icons ({n_stroke} stroked, {n_fill} filled)")


if __name__ == "__main__":
    main()
