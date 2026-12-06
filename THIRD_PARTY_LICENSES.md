# Third-party licenses

The vendored assets this repository compiles into the binary carry
their own licenses, honored verbatim.

## Tabler Icons (vendor/icons/tabler/)

- Upstream: <https://github.com/tabler/tabler-icons> (the outline set,
  v3.31.0, fetched 06.12.2026 via cdn.jsdelivr.net).
- License: MIT — see [LICENSE-MIT](LICENSE-MIT). The path data is used
  unmodified; the stroked rendering (`stroke="currentColor"`
  `fill="none"` `stroke-width="2"`) matches the upstream icon style.
- Scope: the 44 stroked glyphs of the `svg_icon` registry (№1042).

## Simple Icons (vendor/icons/simple/)

- Upstream: <https://github.com/simple-icons/simple-icons> (v13,
  fetched 06.12.2026 via cdn.jsdelivr.net).
- License: CC0-1.0 (the brand silhouettes are released into the public
  domain). The path data is used unmodified; the filled rendering
  (`fill="currentColor"` `stroke="none"`) matches the upstream
  single-path style. Brand names and logos remain trademarks of their
  respective owners — the icons identify the technologies, no
  endorsement is implied.
- Scope: the 16 filled silhouettes of the `svg_icon` registry (№1042).

## Regeneration

The registry is rebuilt deterministically by `scripts/build-icons.py`
(the vendor directory is the source of truth; the generated Rust module
is `src/builtins/svg/icon_paths.rs`). To add an icon: drop the upstream
SVG into the matching vendor directory, add the name→file mapping in
the script, re-run it, commit both.
