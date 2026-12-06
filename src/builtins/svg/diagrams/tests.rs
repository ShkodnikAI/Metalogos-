// ── Tests for diagram builtins (extracted from former diagrams.rs) ──
//
// Наряд №169: tests moved verbatim — no logic changes. The `super::*`
// import resolves to whatever diagrams/mod.rs re-exports, which means
// all builtin_diagram_* and builtin_infographic_qa functions remain
// accessible by their original names.

#[cfg(test)]
mod tests {
    #![allow(clippy::module_inception)]
    use super::super::super::shared::extract_style;
    use super::super::super::*; // svg module re-exports
    use crate::interpreter::Value;
    use std::collections::HashMap;

    fn s(v: &str) -> Value {
        Value::String(v.to_string())
    }
    fn f(n: f64) -> Value {
        Value::Float(n)
    }

    fn style5() -> Value {
        let mut m = HashMap::new();
        m.insert("paper".to_string(), s("#ffffff"));
        m.insert("ink".to_string(), s("#2d3142"));
        m.insert("accent".to_string(), s("#eb6c36"));
        m.insert("muted".to_string(), s("#4f5d75"));
        m.insert("rule".to_string(), s("#cccccc"));
        Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: m,
        }
    }
    #[test]
    fn svg_rect_basic() {
        let out = builtin_svg_rect(&[f(10.0), f(10.0), f(100.0), f(50.0), s("#eb6c36"), s("none")])
            .unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.contains(r#"<rect"#));
                assert!(xml.contains(r#"x="10""#));
                assert!(xml.contains(r#"width="100""#));
                assert!(xml.contains(r#"height="50""#));
                assert!(xml.contains(r##"fill="#eb6c36""##));
                assert!(xml.contains(r#"stroke="none""#));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_rect_rejects_zero_dimensions() {
        let r = builtin_svg_rect(&[f(0.0), f(0.0), f(0.0), f(50.0), s("red"), s("none")]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_text_escapes_script_tag() {
        let out = builtin_svg_text(&[
            f(10.0),
            f(20.0),
            s("<script>alert(1)</script>"),
            f(14.0),
            s("#2d3142"),
            s("start"),
        ])
        .unwrap();
        match out {
            Value::String(xml) => {
                // Critical security invariant: < and > MUST be escaped
                assert!(!xml.contains("<script>"));
                assert!(xml.contains("&lt;script&gt;"));
                assert!(xml.contains("&lt;/script&gt;"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_text_escapes_quotes_and_ampersand() {
        let out = builtin_svg_text(&[
            f(10.0),
            f(20.0),
            s("test \"quoted\" & <tag>"),
            f(14.0),
            s("#000"),
            s("start"),
        ])
        .unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.contains("&amp;"));
                assert!(xml.contains("&lt;tag&gt;"));
                assert!(xml.contains("&quot;quoted&quot;"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_text_rejects_invalid_anchor() {
        let r = builtin_svg_text(&[
            f(10.0),
            f(20.0),
            s("hello"),
            f(14.0),
            s("#000"),
            s("center"),
        ]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_canvas_returns_valid_xml_skeleton() {
        let child =
            builtin_svg_rect(&[f(10.0), f(10.0), f(100.0), f(50.0), s("red"), s("none")]).unwrap();
        let out = builtin_svg_canvas(&[
            f(200.0),
            f(100.0),
            s("0 0 200 100"),
            Value::List(vec![child]),
        ])
        .unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.starts_with(r#"<svg xmlns="http://www.w3.org/2000/svg""#));
                assert!(xml.contains(r#"width="200""#));
                assert!(xml.contains(r#"height="100""#));
                assert!(xml.contains(r#"viewBox="0 0 200 100""#));
                assert!(xml.contains("<rect"));
                assert!(xml.ends_with("</svg>"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_canvas_rejects_invalid_viewbox() {
        let r = builtin_svg_canvas(&[f(200.0), f(100.0), s("0 0 200"), Value::List(vec![])]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_path_rejects_angle_brackets() {
        let r = builtin_svg_path(&[s("M 10 10 <script>"), s("none"), s("black")]);
        assert!(r.is_err());
    }

    #[test]
    fn diagram_style_returns_struct_with_5_tokens() {
        let mut fields = HashMap::new();
        fields.insert("paper".to_string(), s("#f5f5f5"));
        fields.insert("ink".to_string(), s("#2d3142"));
        fields.insert("accent".to_string(), s("#eb6c36"));
        fields.insert("muted".to_string(), s("#4f5d75"));
        fields.insert("rule".to_string(), s("rgba(45,49,66,0.12)"));
        let style_arg = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields,
        };
        let out = builtin_diagram_style(&[style_arg]).unwrap();
        match out {
            Value::Struct { type_name, fields } => {
                assert_eq!(type_name, "DiagramStyle");
                assert_eq!(fields.len(), 5);
                assert!(fields.contains_key("paper"));
                assert!(fields.contains_key("ink"));
                assert!(fields.contains_key("accent"));
                assert!(fields.contains_key("muted"));
                assert!(fields.contains_key("rule"));
            }
            _ => panic!("expected Struct"),
        }
    }

    #[test]
    fn diagram_style_rejects_missing_token() {
        let mut fields = HashMap::new();
        fields.insert("paper".to_string(), s("#f5f5f5"));
        fields.insert("ink".to_string(), s("#2d3142"));
        // missing accent, muted, rule
        let style_arg = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields,
        };
        let r = builtin_diagram_style(&[style_arg]);
        assert!(r.is_err());
    }

    #[test]
    fn chart_bar_basic_3_bars() {
        let mut fields1 = HashMap::new();
        fields1.insert("label".to_string(), s("Янв"));
        fields1.insert("value".to_string(), f(40.0));
        let item1 = Value::Struct {
            type_name: "Bar".to_string(),
            fields: fields1,
        };
        let mut fields2 = HashMap::new();
        fields2.insert("label".to_string(), s("Фев"));
        fields2.insert("value".to_string(), f(65.0));
        let item2 = Value::Struct {
            type_name: "Bar".to_string(),
            fields: fields2,
        };
        let mut fields3 = HashMap::new();
        fields3.insert("label".to_string(), s("Мар"));
        fields3.insert("value".to_string(), f(30.0));
        let item3 = Value::Struct {
            type_name: "Bar".to_string(),
            fields: fields3,
        };
        let data = Value::List(vec![item1, item2, item3]);

        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#f5f5f5"));
        style_fields.insert("ink".to_string(), s("#2d3142"));
        style_fields.insert("accent".to_string(), s("#eb6c36"));
        style_fields.insert("muted".to_string(), s("#4f5d75"));
        style_fields.insert("rule".to_string(), s("rgba(45,49,66,0.12)"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };

        let out = builtin_chart_bar(&[data, style]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.starts_with(r#"<svg "#));
                assert!(xml.ends_with("</svg>"));
                // 3 bars (each contains <rect)
                let rect_count = xml.matches("<rect").count();
                assert!(rect_count >= 4); // 3 bars + 1 background = 4
                                          // Labels present and not escaped (Cyrillic is fine in XML UTF-8)
                assert!(xml.contains("Янв"));
                assert!(xml.contains("Фев"));
                assert!(xml.contains("Мар"));
                // The tallest bar (65) should be accent-colored
                assert!(xml.contains("fill=\"#eb6c36\""));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn chart_bar_rejects_empty_data() {
        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#f00"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };
        let r = builtin_chart_bar(&[Value::List(vec![]), style]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_sketchy_filter_default_params() {
        let out = builtin_svg_sketchy_filter(&[s("sketch1")]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.contains(r#"<filter id="sketch1">"#));
                assert!(xml.contains("feTurbulence"));
                assert!(xml.contains("feDisplacementMap"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_sketchy_filter_rejects_bad_id() {
        let r = builtin_svg_sketchy_filter(&[s("id with spaces")]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_icon_known_name() {
        let out =
            builtin_svg_icon(&[s("server"), f(10.0), f(10.0), f(24.0), s("currentColor")]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.contains(r#"<svg "#));
                assert!(xml.contains(r#"x="10""#));
                assert!(xml.contains(r#"y="10""#));
                assert!(xml.contains(r#"width="24""#));
                assert!(xml.contains(r#"height="24""#));
                assert!(xml.contains(r#"stroke="currentColor""#));
                assert!(xml.contains("<path"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_icon_unknown_name_errors() {
        let r = builtin_svg_icon(&[s("nonexistent"), f(0.0), f(0.0), f(24.0), s("black")]);
        assert!(r.is_err());
    }

    #[test]
    fn svg_callout_default_intent() {
        let out = builtin_svg_callout(&[s("note"), f(10.0), f(10.0), f(100.0), f(50.0)]).unwrap();
        match out {
            Value::String(xml) => {
                // Dashed line (callout invariant)
                assert!(xml.contains(r#"stroke-dasharray="3,3""#));
                // Italic text
                assert!(xml.contains(r#"font-style="italic""#));
                // Anchor dot
                assert!(xml.contains("<circle"));
                // Text content
                assert!(xml.contains("note"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn svg_callout_escapes_text() {
        let out =
            builtin_svg_callout(&[s("<b>bold</b>"), f(10.0), f(10.0), f(100.0), f(50.0)]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(!xml.contains("<b>bold</b>"));
                assert!(xml.contains("&lt;b&gt;bold&lt;/b&gt;"));
            }
            _ => panic!("expected String"),
        }
    }

    // ── Наряд №77: color_palette + chart_donut unit tests ──

    #[test]
    fn color_palette_returns_diagram_style_struct_with_5_tokens() {
        let out = builtin_color_palette(&[s("energy"), s("light")]).unwrap();
        match out {
            Value::Struct { type_name, fields } => {
                assert_eq!(type_name, "DiagramStyle");
                assert_eq!(fields.len(), 5);
                for k in &["paper", "ink", "accent", "muted", "rule"] {
                    assert!(fields.contains_key(*k), "missing token {}", k);
                }
                // Each token must be a hex string of form #rrggbb
                for k in &["paper", "ink", "accent", "muted", "rule"] {
                    if let Some(Value::String(v)) = fields.get(*k) {
                        assert!(v.starts_with('#'), "{} should start with #", k);
                        assert_eq!(v.len(), 7, "{} should be #rrggbb (7 chars)", k);
                    }
                }
            }
            _ => panic!("expected Struct"),
        }
    }

    #[test]
    fn color_palette_rejects_unknown_intent() {
        let r = builtin_color_palette(&[s("unknown"), s("light")]);
        assert!(r.is_err());
        let err = r.unwrap_err();
        assert!(err.contains("intent"), "err: {}", err);
    }

    #[test]
    fn color_palette_rejects_unknown_mode() {
        let r = builtin_color_palette(&[s("calm"), s("neon")]);
        assert!(r.is_err());
        let err = r.unwrap_err();
        assert!(err.contains("mode"), "err: {}", err);
    }

    #[test]
    fn color_palette_light_vs_dark_produce_different_tokens() {
        let light = builtin_color_palette(&[s("authority"), s("light")]).unwrap();
        let dark = builtin_color_palette(&[s("authority"), s("dark")]).unwrap();
        if let (Value::Struct { fields: lf, .. }, Value::Struct { fields: df, .. }) = (light, dark)
        {
            // Light paper should be much lighter than dark paper.
            // Value doesn't impl PartialEq, so extract strings and compare those.
            let lp = match lf.get("paper").unwrap() {
                Value::String(v) => v.clone(),
                _ => panic!("light paper not String"),
            };
            let dp = match df.get("paper").unwrap() {
                Value::String(v) => v.clone(),
                _ => panic!("dark paper not String"),
            };
            assert_ne!(lp, dp, "light vs dark paper must differ");
            let li = match lf.get("ink").unwrap() {
                Value::String(v) => v.clone(),
                _ => panic!("light ink not String"),
            };
            let di = match df.get("ink").unwrap() {
                Value::String(v) => v.clone(),
                _ => panic!("dark ink not String"),
            };
            assert_ne!(li, di, "light vs dark ink must differ");
        }
    }

    #[test]
    fn color_palette_all_6_intents_all_2_modes_produce_valid_hex() {
        // Наряд №162: mono added to the intent set
        for intent in &["calm", "tension", "energy", "authority", "warmth", "mono"] {
            for mode in &["light", "dark"] {
                let out = builtin_color_palette(&[s(intent), s(mode)]).unwrap();
                if let Value::Struct { fields, .. } = out {
                    for k in &["paper", "ink", "accent", "muted", "rule"] {
                        if let Some(Value::String(v)) = fields.get(*k) {
                            assert!(
                                v.starts_with('#') && v.len() == 7,
                                "intent={} mode={} token={} got {:?}",
                                intent,
                                mode,
                                k,
                                v
                            );
                            // Hex digits only after #
                            let hex = &v[1..];
                            assert!(
                                hex.chars().all(|c| c.is_ascii_hexdigit()),
                                "non-hex char in {} for intent={} mode={}",
                                k,
                                intent,
                                mode
                            );
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn color_palette_mono_exact_hex_tokens() {
        // Наряд №162: hand-picked values must not drift (not HSL-derived).
        let light = builtin_color_palette(&[s("mono"), s("light")]).unwrap();
        if let Value::Struct { fields, .. } = light {
            let get = |k: &str| match fields.get(k) {
                Some(Value::String(v)) => v.clone(),
                _ => panic!("missing {}", k),
            };
            assert_eq!(get("paper"), "#F0EFEB");
            assert_eq!(get("ink"), "#1C1C1A");
            assert_eq!(get("muted"), "#8F8E88");
            assert_eq!(get("rule"), "#DEDDD6");
            // accent = ink (no chromatic accent in mono aesthetic)
            assert_eq!(get("accent"), "#1C1C1A");
        } else {
            panic!("expected Struct");
        }

        let dark = builtin_color_palette(&[s("mono"), s("dark")]).unwrap();
        if let Value::Struct { fields, .. } = dark {
            let get = |k: &str| match fields.get(k) {
                Some(Value::String(v)) => v.clone(),
                _ => panic!("missing {}", k),
            };
            assert_eq!(get("paper"), "#1C1C1A");
            assert_eq!(get("ink"), "#F0EFEB");
            assert_eq!(get("muted"), "#8F8E88");
            assert_eq!(get("rule"), "#2E2D29");
            assert_eq!(get("accent"), "#F0EFEB");
        } else {
            panic!("expected Struct");
        }
    }

    #[test]
    fn color_palette_mono_rejects_bad_mode() {
        let r = builtin_color_palette(&[s("mono"), s("neon")]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("mode"));
    }

    #[test]
    fn color_palette_result_passes_extract_style() {
        // Critical: color_palette output must be consumable by extract_style
        // (the helper used by chart_bar / chart_donut).
        let out = builtin_color_palette(&[s("warmth"), s("light")]).unwrap();
        let extracted = extract_style(&out);
        assert!(extracted.is_ok(), "extract_style failed: {:?}", extracted);
        let style = extracted.unwrap();
        assert_eq!(style.len(), 5);
        for k in &["paper", "ink", "accent", "muted", "rule"] {
            assert!(style.contains_key(*k));
        }
    }

    #[test]
    fn color_palette_result_works_with_chart_bar() {
        // End-to-end: color_palette → chart_bar (no manual diagram_style needed)
        let palette = builtin_color_palette(&[s("energy"), s("dark")]).unwrap();
        let mut item_fields = HashMap::new();
        item_fields.insert("label".to_string(), s("Q1"));
        item_fields.insert("value".to_string(), f(40.0));
        let item = Value::Struct {
            type_name: "Slice".to_string(),
            fields: item_fields,
        };
        let data = Value::List(vec![item]);
        let out = builtin_chart_bar(&[data, palette]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.starts_with("<svg "));
                assert!(xml.ends_with("</svg>"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn chart_donut_basic_3_slices() {
        let mut f1 = HashMap::new();
        f1.insert("label".to_string(), s("Alpha"));
        f1.insert("value".to_string(), f(40.0));
        let item1 = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f1,
        };
        let mut f2 = HashMap::new();
        f2.insert("label".to_string(), s("Beta"));
        f2.insert("value".to_string(), f(35.0));
        let item2 = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f2,
        };
        let mut f3 = HashMap::new();
        f3.insert("label".to_string(), s("Gamma"));
        f3.insert("value".to_string(), f(25.0));
        let item3 = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f3,
        };
        let data = Value::List(vec![item1, item2, item3]);

        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#eb6c36"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };

        let out = builtin_chart_donut(&[data, style]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.starts_with("<svg "));
                assert!(xml.ends_with("</svg>"));
                // 3 slices = 3 <path> elements (each donut slice is one path)
                let path_count = xml.matches("<path").count();
                assert_eq!(path_count, 3, "expected 3 slice paths");
                // Background rect
                assert!(xml.contains("<rect"));
                // Labels present (escaped if needed — Alpha/Beta/Gamma are safe)
                assert!(xml.contains("Alpha"));
                assert!(xml.contains("Beta"));
                assert!(xml.contains("Gamma"));
                // Center total: 40+35+25=100
                assert!(xml.contains(">100<"));
                // Legend swatches: 3 (one per slice)
                let rect_count = xml.matches("<rect").count();
                assert!(
                    rect_count >= 4,
                    "expected 4+ rects (1 bg + 3 legend swatches)"
                );
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn chart_donut_rejects_empty_data() {
        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#f00"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };
        let r = builtin_chart_donut(&[Value::List(vec![]), style]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("empty"));
    }

    #[test]
    fn chart_donut_rejects_negative_value() {
        let mut f1 = HashMap::new();
        f1.insert("label".to_string(), s("A"));
        f1.insert("value".to_string(), f(-10.0));
        let item = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f1,
        };
        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#f00"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };
        let r = builtin_chart_donut(&[Value::List(vec![item]), style]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("non-negative"));
    }

    #[test]
    fn chart_donut_escapes_label_with_script_tag() {
        // Critical security invariant: <script> in label must NOT leak raw
        let mut f1 = HashMap::new();
        f1.insert("label".to_string(), s("<script>alert(1)</script>"));
        f1.insert("value".to_string(), f(40.0));
        let item = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f1,
        };
        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#f00"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };
        let out = builtin_chart_donut(&[Value::List(vec![item]), style]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(
                    !xml.contains("<script>"),
                    "RAW <script> leaked into chart_donut output: {}",
                    xml
                );
                assert!(xml.contains("&lt;script&gt;"));
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn chart_donut_single_slice_uses_accent() {
        // One slice = whole pie = accent color
        let mut f1 = HashMap::new();
        f1.insert("label".to_string(), s("Only"));
        f1.insert("value".to_string(), f(100.0));
        let item = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f1,
        };
        let mut style_fields = HashMap::new();
        style_fields.insert("paper".to_string(), s("#fff"));
        style_fields.insert("ink".to_string(), s("#000"));
        style_fields.insert("accent".to_string(), s("#ff8800"));
        style_fields.insert("muted".to_string(), s("#888"));
        style_fields.insert("rule".to_string(), s("#ccc"));
        let style = Value::Struct {
            type_name: "DiagramStyle".to_string(),
            fields: style_fields,
        };
        let out = builtin_chart_donut(&[Value::List(vec![item]), style]).unwrap();
        match out {
            Value::String(xml) => {
                // The single slice should be filled with accent color
                assert!(
                    xml.contains(r##"fill="#ff8800""##),
                    "single slice should be accent-colored, xml: {}",
                    xml
                );
            }
            _ => panic!("expected String"),
        }
    }

    #[test]
    fn chart_donut_works_with_color_palette_output() {
        // End-to-end: color_palette → chart_donut
        let palette = builtin_color_palette(&[s("calm"), s("light")]).unwrap();
        let mut f1 = HashMap::new();
        f1.insert("label".to_string(), s("A"));
        f1.insert("value".to_string(), f(60.0));
        let item1 = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f1,
        };
        let mut f2 = HashMap::new();
        f2.insert("label".to_string(), s("B"));
        f2.insert("value".to_string(), f(40.0));
        let item2 = Value::Struct {
            type_name: "Slice".to_string(),
            fields: f2,
        };
        let out = builtin_chart_donut(&[Value::List(vec![item1, item2]), palette]).unwrap();
        match out {
            Value::String(xml) => {
                assert!(xml.starts_with("<svg "));
                assert!(xml.ends_with("</svg>"));
                assert_eq!(xml.matches("<path").count(), 2, "expected 2 slice paths");
            }
            _ => panic!("expected String"),
        }
    }

    // ── Block: 4px grid (Наряд №1043) ──
    #[test]
    fn snap4_snaps_to_nearest_multiple_of_four() {
        use crate::builtins::svg::diagrams::snap4;
        assert_eq!(snap4(0.0), 0.0);
        assert_eq!(snap4(4.0), 4.0);
        assert_eq!(snap4(5.9), 4.0); // nearest
        assert_eq!(snap4(6.0), 8.0); // .5 boundary rounds away from zero
        assert_eq!(snap4(37.3), 36.0);
        assert_eq!(snap4(-6.0), -8.0);
        assert_eq!(snap4(-5.9), -4.0);
    }

    // ── Block: infographic_qa geometry checks (Наряд №1041) ──
    #[test]
    fn infographic_qa_detects_box_overlap() {
        let svg = r##"<svg width="400" height="300"><rect x="10" y="10" width="100" height="50" fill="#4f5d75"/><rect x="60" y="30" width="100" height="50" fill="#eb6c36"/></svg>"##;
        let out = builtin_infographic_qa(&[s(svg)]).unwrap();
        match out {
            Value::Struct { fields, .. } => {
                let passed = match fields.get("passed") {
                    Some(Value::Bool(b)) => *b,
                    _ => panic!("passed"),
                };
                assert!(!passed, "overlap must fail the advisory pass");
                let warnings = match fields.get("warnings") {
                    Some(Value::List(w)) => w
                        .iter()
                        .filter_map(|v| match v {
                            Value::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>(),
                    _ => panic!("warnings"),
                };
                assert!(
                    warnings.iter().any(|w| w.contains("overlap")),
                    "warnings: {:?}",
                    warnings
                );
            }
            _ => panic!("expected Struct"),
        }
    }

    #[test]
    fn infographic_qa_detects_arrow_through_box() {
        // diagonal line from (50,260) to (350,40) pierces the box at (170,230)
        let svg = r##"<svg width="400" height="300"><rect x="20" y="20" width="60" height="40" fill="#4f5d75"/><rect x="320" y="20" width="60" height="40" fill="#4f5d75"/><rect x="170" y="230" width="80" height="60" fill="#eb6c36"/><line x1="20" y1="260" x2="380" y2="260" stroke="#000"/></svg>"##;
        let out = builtin_infographic_qa(&[s(svg)]).unwrap();
        match out {
            Value::Struct { fields, .. } => {
                let warnings = match fields.get("warnings") {
                    Some(Value::List(w)) => w
                        .iter()
                        .filter_map(|v| match v {
                            Value::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>(),
                    _ => panic!("warnings"),
                };
                assert!(
                    warnings.iter().any(|w| w.contains("arrow-through-box")),
                    "warnings: {:?}",
                    warnings
                );
            }
            _ => panic!("expected Struct"),
        }
    }

    #[test]
    fn infographic_qa_clean_geometry_passes() {
        // two disjoint boxes + an edge-attached connector: no geometry warnings
        let svg = r##"<svg width="400" height="300"><rect x="20" y="40" width="80" height="40" fill="#4f5d75"/><rect x="300" y="40" width="80" height="40" fill="#4f5d75"/><line x1="100" y1="60" x2="300" y2="60" stroke="#000"/></svg>"##;
        let out = builtin_infographic_qa(&[s(svg)]).unwrap();
        match out {
            Value::Struct { fields, .. } => {
                let warnings = match fields.get("warnings") {
                    Some(Value::List(w)) => w
                        .iter()
                        .filter_map(|v| match v {
                            Value::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .collect::<Vec<_>>(),
                    _ => panic!("warnings"),
                };
                assert!(
                    !warnings
                        .iter()
                        .any(|w| w.contains("overlap") || w.contains("arrow-through-box")),
                    "false positives: {:?}",
                    warnings
                );
                match fields.get("checks_run") {
                    Some(Value::Float(n)) => assert_eq!(*n, 5.0),
                    _ => panic!("checks_run"),
                }
            }
            _ => panic!("expected Struct"),
        }
    }

    // ── Наряд №1046 (issue #2167): diagram_treemap — squarified treemap ──
    //
    // Golden pins (deterministic output), the area-share property in the
    // snap4 tolerance, the negatives from the spec's "сделано" criteria and
    // the escape invariant shared by every text-bearing diagram.

    #[test]
    fn diagram_treemap_golden_pins_and_determinism() {
        let data = Value::List(vec![
            Value::Struct {
                type_name: "Item".to_string(),
                fields: {
                    let mut m = HashMap::new();
                    m.insert("label".to_string(), s("backend"));
                    m.insert("value".to_string(), f(60.0));
                    m
                },
            },
            Value::Struct {
                type_name: "Item".to_string(),
                fields: {
                    let mut m = HashMap::new();
                    m.insert("label".to_string(), s("frontend"));
                    m.insert("value".to_string(), f(30.0));
                    m
                },
            },
            Value::Struct {
                type_name: "Item".to_string(),
                fields: {
                    let mut m = HashMap::new();
                    m.insert("label".to_string(), s("docs"));
                    m.insert("value".to_string(), f(10.0));
                    m
                },
            },
        ]);
        let style = style5();
        let out = builtin_diagram_treemap(&[data.clone(), style.clone()]).unwrap();
        let xml = match out {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        // Deterministic: the same input renders byte-identically.
        let again = match builtin_diagram_treemap(&[data, style]).unwrap() {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert_eq!(
            xml, again,
            "treemap must be deterministic for a fixed input"
        );
        // Three cells on the paper background.
        assert_eq!(xml.matches("<rect").count(), 4, "paper + 3 cells");
        // The largest value takes the leftmost column (squarify lays the
        // first row along the shorter side of a 504×304 region — that's
        // a horizontal strip; pin the strip, not the column).
        assert!(
            xml.contains(r#"x="48""#),
            "first row starts at the region origin"
        );
        // Percent share pin: 60 of 100 total = 60.0%.
        assert!(
            xml.contains("60.0%"),
            "the largest share is labeled with its percent"
        );
        // Colors are DiagramStyle shades, not free neon.
        assert!(xml.contains("fill-opacity=\"0.85\""));
    }

    #[test]
    fn diagram_treemap_area_share_property_in_snap_tolerance() {
        // value shares 55/25/12/8 on the 504×304 region: every cell's
        // area share must match its value share within 2% absolute —
        // snap4 (№1043) moves each edge by at most 2px, and the property
        // spec pins that this stays inside the tolerance.
        let vals = [55.0_f64, 25.0, 12.0, 8.0];
        let total = 100.0;
        let mut rects: Vec<[f64; 4]> = Vec::new();
        squarify(&vals, 48.0, 48.0, 504.0, 304.0, &mut rects);
        assert_eq!(rects.len(), 4);
        let region = 504.0 * 304.0;
        for (i, r) in rects.iter().enumerate() {
            let area = r[2] * r[3];
            let expected = vals[i] / total;
            let actual = area / region;
            assert!(
                (expected - actual).abs() < 0.02,
                "cell {} area share {} vs value share {}",
                i,
                actual,
                expected
            );
        }
        // Worst-ratio sanity: a square-ish candidate beats a stretched one.
        // On an 8×4 region holding values 4+4: a row of just the first value
        // makes a perfect 4×4 square (ratio 1); dragging the second value
        // into the same row stretches both cells to 8×2 (ratio 4). The
        // greedy must prefer the square — and squarify does.
        assert!(
            treemap_worst_ratio(&[4.0], 8.0, 32.0, 4.0)
                < treemap_worst_ratio(&[4.0, 4.0], 8.0, 32.0, 4.0)
        );
    }

    #[test]
    fn diagram_treemap_rejects_nonpositive_value() {
        let mk = |v: Value| Value::Struct {
            type_name: "Item".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("label".to_string(), s("x"));
                m.insert("value".to_string(), v);
                m
            },
        };
        for v in [0.0_f64, -3.5] {
            let r = builtin_diagram_treemap(&[Value::List(vec![mk(f(v))]), style5()]);
            assert!(r.is_err(), "value {} must refuse", v);
        }
        // A missing value is a required-field error (the arity of the
        // share contract: label + value, no defaults).
        let no_value = Value::Struct {
            type_name: "Item".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("label".to_string(), s("x"));
                m
            },
        };
        assert!(builtin_diagram_treemap(&[Value::List(vec![no_value]), style5()]).is_err());
    }

    #[test]
    fn diagram_treemap_rejects_empty_data() {
        let r = builtin_diagram_treemap(&[Value::List(vec![]), style5()]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("empty data"));
    }

    #[test]
    fn diagram_treemap_escapes_label() {
        let data = Value::List(vec![Value::Struct {
            type_name: "Item".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("label".to_string(), s("<script>alert(1)</script>"));
                m.insert("value".to_string(), f(5.0));
                m
            },
        }]);
        let xml = match builtin_diagram_treemap(&[data, style5()]).unwrap() {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert!(!xml.contains("<script>"));
        assert!(xml.contains("&lt;script&gt;"));
    }

    #[test]
    fn diagram_treemap_hides_label_in_small_rect() {
        // One dominant cell + 30 slivers: the slivers fall under the
        // pinned 64×28 threshold, so the output carries exactly ONE
        // label (the dominant cell) — the REFERENCE hide rule.
        let mut items = vec![Value::Struct {
            type_name: "Item".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("label".to_string(), s("dominant"));
                m.insert("value".to_string(), f(970.0));
                m
            },
        }];
        for i in 0..30 {
            items.push(Value::Struct {
                type_name: "Item".to_string(),
                fields: {
                    let mut m = HashMap::new();
                    m.insert("label".to_string(), s(&format!("sliver-{}", i)));
                    m.insert("value".to_string(), f(1.0));
                    m
                },
            });
        }
        let xml = match builtin_diagram_treemap(&[Value::List(items), style5()]).unwrap() {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert_eq!(
            xml.matches("<text").count(),
            1,
            "only the dominant cell keeps its label"
        );
    }

    // ── Наряд №1047 (issue #2168): diagram_kanban — the kanban board ──

    fn kanban_data() -> Value {
        let card = |label: &str, meta: Option<&str>| {
            let mut m = HashMap::new();
            m.insert("label".to_string(), s(label));
            if let Some(t) = meta {
                m.insert("meta".to_string(), s(t));
            }
            Value::Struct {
                type_name: "Card".to_string(),
                fields: m,
            }
        };
        let column = |label: &str, cards: Vec<Value>| {
            let mut m = HashMap::new();
            m.insert("label".to_string(), s(label));
            m.insert("cards".to_string(), Value::List(cards));
            Value::Struct {
                type_name: "Column".to_string(),
                fields: m,
            }
        };
        Value::Struct {
            type_name: "Board".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert(
                    "columns".to_string(),
                    Value::List(vec![
                        column(
                            "todo",
                            vec![card("n-1057 spec", Some("P2")), card("n-1058 icons", None)],
                        ),
                        column("doing", vec![card("n-1046 treemap", Some("in review"))]),
                        column("done", vec![]),
                    ]),
                );
                m
            },
        }
    }

    #[test]
    fn diagram_kanban_golden_pins_and_determinism() {
        let out = builtin_diagram_kanban(&[kanban_data(), style5()]).unwrap();
        let xml = match out {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        let again = match builtin_diagram_kanban(&[kanban_data(), style5()]).unwrap() {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert_eq!(xml, again, "kanban must be deterministic for a fixed input");
        // Three equal column frames + three cards.
        assert_eq!(
            xml.matches("<rect").count(),
            1 + 3 + 3,
            "paper + 3 columns + 3 cards"
        );
        // WIP counters are code arithmetic: (2), (1), (0).
        assert!(xml.contains("todo (2)"));
        assert!(xml.contains("doing (1)"));
        assert!(
            xml.contains("done (0)"),
            "the empty column stays valid with WIP 0"
        );
        // meta renders as the gray mono subtitle.
        assert!(xml.contains("font-family=\"monospace\""));
        assert!(xml.contains("in review"));
        // Column widths snap to the 4px grid (№1043).
        for cap in xml.split(" width=\"").skip(1) {
            if let Some(w) = cap.split('"').next() {
                if let Ok(v) = w.parse::<f64>() {
                    assert_eq!(v % 4.0, 0.0, "width {} violates the 4px grid", v);
                }
            }
        }
    }

    #[test]
    fn diagram_kanban_escapes_labels_and_meta() {
        let board = Value::Struct {
            type_name: "Board".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert(
                    "columns".to_string(),
                    Value::List(vec![Value::Struct {
                        type_name: "Column".to_string(),
                        fields: {
                            let mut cm = HashMap::new();
                            cm.insert("label".to_string(), s("<b>col</b>"));
                            cm.insert(
                                "cards".to_string(),
                                Value::List(vec![Value::Struct {
                                    type_name: "Card".to_string(),
                                    fields: {
                                        let mut km = HashMap::new();
                                        km.insert("label".to_string(), s("<script>x</script>"));
                                        km.insert("meta".to_string(), s("<img>"));
                                        km
                                    },
                                }]),
                            );
                            cm
                        },
                    }]),
                );
                m
            },
        };
        let xml = match builtin_diagram_kanban(&[board, style5()]).unwrap() {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert!(!xml.contains("<script>"));
        assert!(!xml.contains("<img>"));
        assert!(!xml.contains("<b>"));
        assert!(xml.contains("&lt;script&gt;"));
    }

    #[test]
    fn diagram_kanban_rejects_empty_columns() {
        let board = Value::Struct {
            type_name: "Board".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("columns".to_string(), Value::List(vec![]));
                m
            },
        };
        let r = builtin_diagram_kanban(&[board, style5()]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("empty columns"));
    }

    #[test]
    fn diagram_kanban_rejects_overflowing_stack() {
        // 20 cards × 52px + header ≈ 1088px — the preset canvas holds
        // 312px of drawing region; the honest refusal replaces silent
        // clipping (the growing-canvas form is a separate naryad).
        let card = || Value::Struct {
            type_name: "Card".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert("label".to_string(), s("c"));
                m
            },
        };
        let board = Value::Struct {
            type_name: "Board".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert(
                    "columns".to_string(),
                    Value::List(vec![Value::Struct {
                        type_name: "Column".to_string(),
                        fields: {
                            let mut cm = HashMap::new();
                            cm.insert("label".to_string(), s("flooded"));
                            cm.insert(
                                "cards".to_string(),
                                Value::List((0..20).map(|_| card()).collect()),
                            );
                            cm
                        },
                    }]),
                );
                m
            },
        };
        let r = builtin_diagram_kanban(&[board, style5()]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("the tallest column needs"));
    }

    #[test]
    fn diagram_kanban_rejects_missing_cards_field() {
        let board = Value::Struct {
            type_name: "Board".to_string(),
            fields: {
                let mut m = HashMap::new();
                m.insert(
                    "columns".to_string(),
                    Value::List(vec![Value::Struct {
                        type_name: "Column".to_string(),
                        fields: {
                            let mut cm = HashMap::new();
                            cm.insert("label".to_string(), s("no-cards"));
                            cm
                        },
                    }]),
                );
                m
            },
        };
        let r = builtin_diagram_kanban(&[board, style5()]);
        assert!(r.is_err());
        assert!(r.unwrap_err().contains("missing required field 'cards'"));
    }

    // ── №1048 (issue #2169): diagram_wardley — the Wardley strategic map ──

    fn wardley_stages() -> Value {
        Value::List(vec![
            s("Genesis"),
            s("Custom"),
            s("Product"),
            s("Commodity"),
        ])
    }
    fn wardley_component(label: &str, x: f64, y: f64) -> Value {
        Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                ("label".to_string(), s(label)),
                ("x".to_string(), f(x)),
                ("y".to_string(), f(y)),
            ]
            .into_iter()
            .collect(),
        }
    }
    fn wardley_link(from: &str, to: &str) -> Value {
        Value::Struct {
            type_name: "Struct".to_string(),
            fields: [("from".to_string(), s(from)), ("to".to_string(), s(to))]
                .into_iter()
                .collect(),
        }
    }
    fn wardley_data_with_stages(stages: Vec<&str>) -> Value {
        Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                ("components".to_string(), Value::List(vec![])),
                ("links".to_string(), Value::List(vec![])),
                (
                    "stages".to_string(),
                    Value::List(stages.into_iter().map(s).collect()),
                ),
            ]
            .into_iter()
            .collect(),
        }
    }
    fn wardley_data_with_xy(label: &str, x: f64, y: f64) -> Value {
        Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                (
                    "components".to_string(),
                    Value::List(vec![wardley_component(label, x, y)]),
                ),
                ("links".to_string(), Value::List(vec![])),
                ("stages".to_string(), wardley_stages()),
            ]
            .into_iter()
            .collect(),
        }
    }
    fn wardley_fixture() -> Value {
        Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                (
                    "components".to_string(),
                    Value::List(vec![
                        wardley_component("Payment", 0.3, 1.0),
                        wardley_component("Bank", 0.8, 0.4),
                    ]),
                ),
                (
                    "links".to_string(),
                    Value::List(vec![wardley_link("Payment", "Bank")]),
                ),
                ("stages".to_string(), wardley_stages()),
            ]
            .into_iter()
            .collect(),
        }
    }
    /// The x/y of the text element carrying the exact label — the flip
    /// assertions need the rendered coordinates, not the source values.
    fn extract_label_x(xml: &str, needle: &str) -> f64 {
        let idx = xml.find(needle).expect("label present");
        let head = &xml[..idx];
        let seg = head.rsplit("<text").next().unwrap();
        parse_attr(seg, "x")
    }
    fn extract_label_y(xml: &str, needle: &str) -> f64 {
        let idx = xml.find(needle).expect("label present");
        let head = &xml[..idx];
        let seg = head.rsplit("<text").next().unwrap();
        parse_attr(seg, "y")
    }
    fn parse_attr(seg: &str, name: &str) -> f64 {
        let pat = format!(r#"{}=""#, name);
        let start = seg.find(&pat).expect("attr present") + pat.len();
        let rest = &seg[start..];
        let end = rest.find('"').expect("attr closed");
        rest[..end].parse().expect("numeric attr")
    }

    #[test]
    fn diagram_wardley_golden_pins_and_determinism() {
        let data = wardley_fixture();
        let a = builtin_diagram_wardley(&[data.clone(), style5()]).unwrap();
        let b = builtin_diagram_wardley(&[data, style5()]).unwrap();
        let (xml_a, xml_b) = match (&a, &b) {
            (Value::String(x), Value::String(y)) => (x.clone(), y.clone()),
            _ => panic!("expected String"),
        };
        assert_eq!(
            xml_a, xml_b,
            "the same input must render byte-identically (ADR-0102)"
        );
        let xml = xml_a;
        // The canvas preset + four stage bands + both components.
        assert!(
            xml.contains(r#"width="600" height="400""#),
            "the preset canvas"
        );
        assert_eq!(
            xml.matches(r#"fill-opacity="0.08""#).count(),
            4,
            "four stage bands"
        );
        for name in ["Genesis", "Custom", "Product", "Commodity"] {
            assert!(
                xml.contains(&format!(">{}</text>", name)),
                "stage caption {}",
                name
            );
        }
        for label in ["Payment", "Bank"] {
            assert!(
                xml.contains(&format!(">{}</text>", label)),
                "component {}",
                label
            );
        }
        // The visibility flip: Payment (y=1.0, most visible) sits ABOVE
        // Bank (y=0.4) — a smaller canvas y.
        let pay_y = extract_label_y(&xml, ">Payment</text>");
        let bank_y = extract_label_y(&xml, ">Bank</text>");
        assert!(
            pay_y < bank_y,
            "y = 1.0 must be above y = 0.4 (the flip): {} vs {}",
            pay_y,
            bank_y
        );
        // The evolution axis: Payment (x=0.3) is LEFT of Bank (x=0.8).
        let pay_x = extract_label_x(&xml, ">Payment</text>");
        let bank_x = extract_label_x(&xml, ">Bank</text>");
        assert!(pay_x < bank_x, "x = 0.3 must be left of x = 0.8");
    }

    #[test]
    fn diagram_wardley_cycle_renders_and_edges_trimmed() {
        // A→B→A: the cycle is VALID (no topological demand). Both edges
        // render as connector lines trimmed to the node boxes.
        let data = Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                (
                    "components".to_string(),
                    Value::List(vec![
                        wardley_component("A", 0.1, 0.9),
                        wardley_component("B", 0.9, 0.1),
                    ]),
                ),
                (
                    "links".to_string(),
                    Value::List(vec![wardley_link("A", "B"), wardley_link("B", "A")]),
                ),
                ("stages".to_string(), wardley_stages()),
            ]
            .into_iter()
            .collect(),
        };
        let out = builtin_diagram_wardley(&[data, style5()]).unwrap();
        let xml = match out {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert!(xml.contains(">A</text>") && xml.contains(">B</text>"));
        assert!(xml.matches("<line").count() >= 2, "both cycle edges render");
    }

    #[test]
    fn diagram_wardley_x_out_of_range_refuses_naming_the_component() {
        let data = wardley_data_with_xy("Payment", 1.4, 0.5);
        let err = builtin_diagram_wardley(&[data, style5()]).unwrap_err();
        assert!(
            err.contains("Payment"),
            "the refusal names the component: {}",
            err
        );
        assert!(err.contains(".x"), "the refusal names the field: {}", err);
        assert!(
            err.contains("[0.0, 1.0]"),
            "the refusal states the domain: {}",
            err
        );
    }

    #[test]
    fn diagram_wardley_y_out_of_range_refuses() {
        let data = wardley_data_with_xy("Payment", 0.5, -0.1);
        let err = builtin_diagram_wardley(&[data, style5()]).unwrap_err();
        assert!(
            err.contains("Payment") && err.contains(".y"),
            "got: {}",
            err
        );
    }

    #[test]
    fn diagram_wardley_stages_count_refuses() {
        let data = wardley_data_with_stages(vec!["S1", "S2", "S3"]);
        let err = builtin_diagram_wardley(&[data, style5()]).unwrap_err();
        assert!(err.contains("exactly 4"), "got: {}", err);
        let data = wardley_data_with_stages(vec!["S1", "S2", "S3", "S4", "S5"]);
        let err = builtin_diagram_wardley(&[data, style5()]).unwrap_err();
        assert!(err.contains("exactly 4"), "got: {}", err);
    }

    #[test]
    fn diagram_wardley_unknown_endpoint_refuses_naming_it() {
        let data = Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                (
                    "components".to_string(),
                    Value::List(vec![wardley_component("A", 0.5, 0.5)]),
                ),
                (
                    "links".to_string(),
                    Value::List(vec![wardley_link("A", "Ghost")]),
                ),
                ("stages".to_string(), wardley_stages()),
            ]
            .into_iter()
            .collect(),
        };
        let err = builtin_diagram_wardley(&[data, style5()]).unwrap_err();
        assert!(
            err.contains("unknown component") && err.contains("Ghost"),
            "the refusal names the missing endpoint: {}",
            err
        );
    }

    #[test]
    fn diagram_wardley_escape_invariant_label_and_stage() {
        // <script> in a component label and in a stage caption must
        // arrive escaped (the SVG_AUTO_ESCAPE_BUILTINS runtime contract).
        let data = Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                (
                    "components".to_string(),
                    Value::List(vec![wardley_component(
                        "<script>alert(1)</script>",
                        0.5,
                        0.5,
                    )]),
                ),
                ("links".to_string(), Value::List(vec![])),
                (
                    "stages".to_string(),
                    Value::List(vec![s("<script>a</script>"), s("S2"), s("S3"), s("S4")]),
                ),
            ]
            .into_iter()
            .collect(),
        };
        let out = builtin_diagram_wardley(&[data, style5()]).unwrap();
        let xml = match out {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert!(!xml.contains("<script>"), "no raw script tag: {}", xml);
        assert!(xml.contains("&lt;script&gt;"), "labels and stages escape");
    }

    #[test]
    fn diagram_wardley_empty_components_is_valid() {
        let data = Value::Struct {
            type_name: "Struct".to_string(),
            fields: [
                ("components".to_string(), Value::List(vec![])),
                ("links".to_string(), Value::List(vec![])),
                ("stages".to_string(), wardley_stages()),
            ]
            .into_iter()
            .collect(),
        };
        let out = builtin_diagram_wardley(&[data, style5()]).unwrap();
        let xml = match out {
            Value::String(x) => x,
            _ => panic!("expected String"),
        };
        assert_eq!(xml.matches(r#"fill-opacity="0.08""#).count(), 4);
    }
}
