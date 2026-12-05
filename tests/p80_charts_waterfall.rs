// ── Наряд №1045: Integration tests for chart_waterfall ──────────────
//
// Modeled on tests/p79_charts.rs. Tests the FULL pipeline for the new
// chart builtin:
//   .mlog source → interpreter (TW) → SVG output → XML validation
//   .mlog source → compiler → VM → SVG output → XML validation
//   TW vs VM output must match byte-for-byte (crosscheck invariant).
//
// Coverage:
//   - Returns valid SVG document
//   - Output is deterministic (golden invariant, double run)
//   - Running-sum arithmetic INDEPENDENTLY verified against hand-computed
//     geometry: start 100, delta +50, delta -30, total → the total bar
//     spans 0..120 (pinned via its exact <rect> and its ">120</text>"
//     value label); the negative delta bar spans 150..120 (pinned via
//     its exact <rect> with the darkened accent shade)
//   - Negative-delta shade: accent #eb6c36 → HSL lightness × 0.6 →
//     #9e3a10 (hand-derived; see REPORT for the arithmetic)
//   - Connectors at the running-sum level (pinned x1/y1/x2/y2 exactly:
//     level 100 → y=140, level 150 → y=40 on the 0..150 scale)
//   - Negatives: unknown kind / total-before-any-data / empty list
//   - Runtime escapes <script> in user-supplied labels (defense-in-depth)
//   - AST lint WARNS on <script> in a chart_waterfall label literal
//     (requires the SVG_AUTO_ESCAPE_BUILTINS + scan_chart_labels
//     registration — see INTEGRATION.md items (b) and (b2))
//   - TW output == VM output (backend parity)
//
// Security lint coverage note: the AST-level scan_chart_labels matrix for
// the OTHER chart_* builtins lives in tests/svg_security_lint.rs; the
// chart_waterfall-specific warning test below covers the new registration.

// ── Helper: eval a single expression via TW (tree-walking interpreter) ──

fn eval_expr(src: &str) -> String {
    let full = format!(
        "pattern __eval(input: String) -> String {{ return {} }}\nflow Main {{ input: String = \"x\" -> __eval -> output<public, untrusted> }}",
        src
    );
    match metalogos::run_program(&full) {
        Ok(Some(s)) => s,
        Ok(None) => panic!("eval returned None for source: {}", src),
        Err(e) => panic!("eval failed for source: {}\nerror: {}", src, e),
    }
}

fn eval_err(src: &str) -> String {
    match metalogos::run_program(src) {
        Ok(_) => panic!("expected error, got Ok: {}", src),
        Err(e) => e,
    }
}

/// Compile + run via the bytecode VM (mirrors crosscheck_backends.rs).
fn eval_vm(src: &str) -> Result<Option<String>, String> {
    let declarations = metalogos::parser::parse(src).map_err(|e| format!("parse error: {}", e))?;
    let mut comp = metalogos::compiler::Compiler::with_std_root(std::path::PathBuf::from("."));
    let program = comp.compile(declarations)?;
    let mut vm = metalogos::vm::Vm::new();
    vm.run(program)
}

/// Wrap an expression in a pattern+flow program.
fn wrap(src: &str) -> String {
    format!(
        "pattern __eval(input: String) -> String {{ return {} }}\nflow Main {{ input: String = \"x\" -> __eval -> output<public, untrusted> }}",
        src
    )
}

// ── Block 1: valid output + geometry pins ────────────────────────────

#[test]
fn chart_waterfall_returns_valid_svg() {
    // start 100 → delta +50 → total: running sum 100 → 150, total bar 0..150
    let xml = eval_expr(
        r##"chart_waterfall([{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 50.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(xml.starts_with("<svg "));
    assert!(xml.ends_with("</svg>"));
    // 1 background rect + 3 bars = 4 <rect> elements
    assert_eq!(
        xml.matches("<rect").count(),
        4,
        "expected 4 <rect> elements (bg + 3 bars), got: {}",
        xml
    );
    // 4 grid-4 lines + 2 axes + 2 connectors (start→delta, delta→total)
    // = 8 <line> elements
    assert_eq!(
        xml.matches("<line").count(),
        8,
        "expected 8 <line> elements (4 grid + 2 axes + 2 connectors), got: {}",
        xml
    );
    // Start bar: ink; value 100 on the 0..150 scale → y 40..340 (h 300)
    assert!(xml.contains(r##"<rect x="90" y="140" width="146.667" height="200" fill="#000" />"##));
    // Delta bar: accent; 100→150 → y 40..140 (h 100)
    assert!(xml
        .contains(r##"<rect x="256.667" y="40" width="146.667" height="100" fill="#eb6c36" />"##));
    // Total bar: muted; 0→150 → y 40..340 (h 300)
    assert!(xml
        .contains(r##"<rect x="423.333" y="40" width="146.667" height="300" fill="#4f5d75" />"##));
    // All three labels render
    assert!(xml.contains("Start"));
    assert!(xml.contains("Up"));
    assert!(xml.contains("Total"));
}

#[test]
fn chart_waterfall_deterministic_output() {
    let src = wrap(
        r##"chart_waterfall([{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 50.0, kind: "delta"}, {label: "Down", value: -30.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    let out1 = metalogos::run_program(&src).unwrap().unwrap();
    let out2 = metalogos::run_program(&src).unwrap().unwrap();
    assert_eq!(out1, out2, "chart_waterfall output must be deterministic");
}

/// Hand-computed fixture (start 100, delta +50, delta -30, total):
///   running sum: 100 → 150 → 120; bars: [0,100] [100,150] [120,150] [0,120]
///   Y scale: global range 0..150 → scale_y(v) = 340 - v/150*300
///     scale_y(100)=140  scale_y(150)=40  scale_y(120)=100  scale_y(0)=340
///   4 bars → bar_w = 500/4 - 20 = 105; x_left(i) = 80 + i*125 + 10
///     → 90 / 215 / 340 / 465
#[test]
fn chart_waterfall_running_sum_arithmetic_independently_verified() {
    let xml = eval_expr(
        r##"chart_waterfall([{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 50.0, kind: "delta"}, {label: "Down", value: -30.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(xml.starts_with("<svg "));
    assert!(xml.ends_with("</svg>"));
    // 1 bg + 4 bars = 5 rects; 4 grid + 2 axes + 3 connectors = 9 lines
    assert_eq!(xml.matches("<rect").count(), 5);
    assert_eq!(xml.matches("<line").count(), 9);
    // Value labels pin the arithmetic: 100 (start), 50 (delta), -30
    // (delta), 120 (total = 100 + 50 - 30 — code arithmetic, ADR-0102).
    assert!(
        xml.contains(">100</text>"),
        "start value label missing: {}",
        xml
    );
    assert!(
        xml.contains(">50</text>"),
        "delta value label missing: {}",
        xml
    );
    assert!(
        xml.contains(">-30</text>"),
        "negative delta label missing: {}",
        xml
    );
    assert!(
        xml.contains(">120</text>"),
        "total value label must print the running sum 100+50-30=120: {}",
        xml
    );
    // Negative delta bar: 150→120 → y 40..100 (h 60), darkened accent.
    // #eb6c36 → HSL(17.9, 0.819, 0.5667) → L×0.6 → #9e3a10 (hand-derived).
    assert!(xml.contains(r##"<rect x="340" y="40" width="105" height="60" fill="#9e3a10" />"##));
    // Total bar: 0→120 → y 100..340 (h 240), muted.
    assert!(xml.contains(r##"<rect x="465" y="100" width="105" height="240" fill="#4f5d75" />"##));
}

#[test]
fn chart_waterfall_connectors_at_running_sum_level() {
    // Same 0..150 scale as chart_waterfall_returns_valid_svg:
    //   connector 1 after the start bar: level 100 → y = 340-100/150*300 = 140,
    //     x from start right edge 236.667 to delta left edge 256.667
    //   connector 2 after the delta bar: level 150 → y = 40,
    //     x from delta right edge 403.333 to total left edge 423.333
    let xml = eval_expr(
        r##"chart_waterfall([{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 50.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(
        xml.contains(r#"x1="236.667" y1="140" x2="256.667" y2="140""#),
        "connector at running-sum level 100 (y=140) missing: {}",
        xml
    );
    assert!(
        xml.contains(r#"x1="403.333" y1="40" x2="423.333" y2="40""#),
        "connector at running-sum level 150 (y=40) missing: {}",
        xml
    );
}

#[test]
fn chart_waterfall_negative_delta_uses_darkened_accent() {
    // start 10 → delta -4: the down bar must NOT carry the plain accent;
    // it carries the deterministic darkened shade (#eb6c36 → #9e3a10,
    // HSL lightness × 0.6, hue/saturation preserved).
    let xml = eval_expr(
        r##"chart_waterfall([{label: "Open", value: 10.0, kind: "start"}, {label: "Fee", value: -4.0, kind: "delta"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(xml.starts_with("<svg "));
    assert!(
        xml.contains("#9e3a10"),
        "darkened accent shade #9e3a10 missing from output: {}",
        xml
    );
    // No positive delta in this chart → the plain accent must appear
    // NOWHERE as a fill (ink/muted/rule/paper are the only other colors).
    assert!(
        !xml.contains(r##"fill="#eb6c36""##),
        "plain accent must not fill any bar when all deltas are negative: {}",
        xml
    );
    // Down bar: 10→6 → y 40..160 (h 120) at x=340 (bar_w=230)
    assert!(xml.contains(r##"<rect x="340" y="40" width="230" height="120" fill="#9e3a10" />"##));
}

#[test]
fn chart_waterfall_leading_delta_runs_from_zero() {
    // No `start` at all: a leading delta runs from 0 (only `total`
    // requires prior data). Documented semantics — pinned here.
    let xml = eval_expr(
        r##"chart_waterfall([{label: "A", value: 10.0, kind: "delta"}, {label: "B", value: 20.0, kind: "delta"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(xml.starts_with("<svg "));
    assert!(xml.ends_with("</svg>"));
    assert!(xml.contains(">10</text>"));
    assert!(xml.contains(">20</text>"));
}

#[test]
fn chart_waterfall_start_resets_running_sum() {
    // A mid-list `start` RESTATES the running sum: 100 → +50 → start 30
    // → total prints 30 (not 180). No connector flows INTO the reset
    // point, so lines = 4 grid + 2 axes + 2 connectors = 8 (not 9).
    // (The grid-4 scale label "150" is legitimate here — the delta bar
    // top at 150 still drives the global Y range.)
    let xml = eval_expr(
        r##"chart_waterfall([{label: "A", value: 100.0, kind: "start"}, {label: "B", value: 50.0, kind: "delta"}, {label: "C", value: 30.0, kind: "start"}, {label: "T", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    assert!(
        xml.contains(">30</text>"),
        "reset start bar label missing: {}",
        xml
    );
    assert!(
        !xml.contains(">180</text>"),
        "a cumulative running sum leaked into a bar label: {}",
        xml
    );
    assert_eq!(
        xml.matches("<line").count(),
        8,
        "expected 8 lines (4 grid + 2 axes + 2 connectors — none into the reset start), got: {}",
        xml
    );
}

// ── Block 2: backend parity + composition ────────────────────────────

#[test]
fn chart_waterfall_tw_vm_crosscheck() {
    let src = wrap(
        r##"chart_waterfall([{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 50.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#eb6c36", muted: "#4f5d75", rule: "#ccc"}))"##,
    );
    let tw = metalogos::run_program(&src).unwrap().unwrap();
    let vm = eval_vm(&src).unwrap().unwrap_or_default();
    assert_eq!(
        tw.trim_end(),
        vm.trim_end(),
        "chart_waterfall TW vs VM output mismatch"
    );
}

#[test]
fn color_palette_composes_with_chart_waterfall() {
    // color_palette returns DiagramStyle — must be consumable by
    // chart_waterfall without adapter (same invariant as p77/p78/p79).
    let src = r##"pattern __comp(input: String) -> String {
        let p = color_palette("calm", "light")
        let wf = [{label: "Start", value: 100.0, kind: "start"}, {label: "Up", value: 40.0, kind: "delta"}, {label: "Total", value: 0.0, kind: "total"}]
        return chart_waterfall(wf, p)
    }
    flow Main { input: String = "x" -> __comp -> output }"##;
    let out = metalogos::run_program(src).unwrap().unwrap();
    assert_eq!(out.matches("<svg ").count(), 1);
    assert_eq!(out.matches("</svg>").count(), 1);
}

// ── Block 3: negative tests ──────────────────────────────────────────

#[test]
fn chart_waterfall_rejects_unknown_kind() {
    let err = eval_err(
        r##"pattern __t(input: String) -> String {
            return chart_waterfall([{label: "A", value: 1.0, kind: "explode"}], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))
        }
        flow Main { input: String = "x" -> __t -> output }"##,
    );
    assert!(
        err.contains("kind") && err.contains("explode"),
        "expected unknown-kind error naming the offending value, got: {}",
        err
    );
}

#[test]
fn chart_waterfall_rejects_total_before_any_data() {
    // A `total` first — no running sum exists under it (order is
    // significant): loud error, never a silent guess.
    let err = eval_err(
        r##"pattern __t(input: String) -> String {
            return chart_waterfall([{label: "T", value: 0.0, kind: "total"}], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))
        }
        flow Main { input: String = "x" -> __t -> output }"##,
    );
    assert!(
        err.contains("no running sum"),
        "expected total-before-data error, got: {}",
        err
    );
}

#[test]
fn chart_waterfall_rejects_empty_data() {
    let err = eval_err(
        r##"pattern __t(input: String) -> String {
            return chart_waterfall([], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))
        }
        flow Main { input: String = "x" -> __t -> output }"##,
    );
    assert!(
        err.contains("empty"),
        "expected empty-data error, got: {}",
        err
    );
}

#[test]
fn chart_waterfall_rejects_missing_kind_field() {
    let err = eval_err(
        r##"pattern __t(input: String) -> String {
            return chart_waterfall([{label: "A", value: 1.0}], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))
        }
        flow Main { input: String = "x" -> __t -> output }"##,
    );
    assert!(
        err.contains("kind"),
        "expected missing-kind error, got: {}",
        err
    );
}

// ── Block 4: security ────────────────────────────────────────────────

#[test]
fn chart_waterfall_security_script_in_label_escaped() {
    // <script> in a bar label — must be escaped at runtime (defense in
    // depth; chart_waterfall relies on the runtime escaping, the builtin
    // does NOT hand-escape structurally).
    let xml = eval_expr(
        r##"chart_waterfall([{label: "<script>alert(1)</script>", value: 5.0, kind: "start"}], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))"##,
    );
    assert!(
        !xml.contains("<script>"),
        "RAW <script> leaked into chart_waterfall output: {}",
        xml
    );
    assert!(xml.contains("&lt;script&gt;"));
}

#[test]
fn chart_waterfall_lint_warns_on_script_label_literal() {
    // chart_waterfall is registered in SVG_AUTO_ESCAPE_BUILTINS and its
    // List<Struct{label, ...}> shape is covered by scan_chart_labels —
    // a <script> payload in a label LITERAL must produce a security
    // WARNING at check time (suspicious but runtime-safe).
    let src = r##"pattern __t(input: String) -> String {
        return chart_waterfall([{label: "<script>x</script>", value: 5.0, kind: "start"}], diagram_style({paper: "#fff", ink: "#000", accent: "#f00", muted: "#888", rule: "#ccc"}))
    }
    flow Main { input: String = "x" -> __t -> output }"##;
    let r = metalogos::check_program(src).unwrap();
    let sec_findings: Vec<&str> = r
        .warnings
        .iter()
        .filter(|m| m.message.contains("security:") && m.message.contains("chart_waterfall"))
        .map(|s| s.message.as_str())
        .collect();
    assert!(
        !sec_findings.is_empty(),
        "expected a security warning for <script> in a chart_waterfall label literal, got: {:?}",
        sec_findings
    );
}
