//! `diagram_wardley` — the Wardley strategic map (Наряд №1048, issue #2169).
//!
//! Класс: [diagram]. Союз двух готовых половин движков: оси + узлы
//! квадранта (layered.rs) и рёбра графа (dataflow.rs) с подрезкой
//! концов к границе узла (box_edge_point, layout.rs). Никакой новой
//! раскладки — геометрия это чистое отображение координат.
//!
//! Контракт (REFERENCE §4.19):
//! - `diagram_wardley(data, style)`: data = Struct{components,
//!   links, stages}; components = List<Struct{label, x, y}>; x, y ∈
//!   [0.0, 1.0] — x это эволюция (0 = genesis слева, 1 = commodity
//!   справа), y это видимость (1 = самая видимая, сверху — канвасный
//!   y перевёрнут). links = List<Struct{from, to}> — ссылки на label
//!   компонентов; stages = List<String>, ровно 4 строки.
//! - Отказы громко: x/y вне единичного квадрата, stages не ровно 4,
//!   неизвестный endpoint ссылки (в отказе имя компонента). Циклы
//!   ссылок ВАЛИДНЫ (дисциплина dataflow/state — топологического
//!   требования нет; A→B→A рендерится, тест пиннит).
//! - Детерминизм: компоненты рендерятся в порядке входа, ссылки тоже;
//!   сетка 4px (№1043) — snap4 ПОСЛЕ координат.
//! - Безопасность: имя в SVG_AUTO_ESCAPE_BUILTINS; labels компонентов
//!   и stages идут через escape_html_chars.

use super::super::shared::*;
use super::layout::{box_edge_point, snap4};
use super::tree_org::{DIAGRAM_CANVAS_H, DIAGRAM_CANVAS_W};
use crate::builtins::string::escape_html_chars;
use crate::interpreter::Value;

/// Drawing region inside the 600×400 preset canvas (same margins
/// discipline as treemap — no content glued to the canvas edge).
const WARDLEY_X0: f64 = 48.0;
const WARDLEY_Y0: f64 = 48.0;
const WARDLEY_X1: f64 = 552.0;
const WARDLEY_Y1: f64 = 352.0;

/// The evolution-stage node box: 96×28 (both multiples of 4 — the
/// №1043 grid discipline; the same proportions as the graph nodes).
const WARDLEY_NODE_W: f64 = 96.0;
const WARDLEY_NODE_H: f64 = 28.0;

/// One component after parsing: label + normalized (x, y).
struct WardleyComponent {
    label: String,
    x: f64,
    y: f64,
}

/// `diagram_wardley(data, style)` — the Wardley strategic map: four
/// evolution-stage bands, the visibility axis (y flipped — y = 1 is
/// the most visible, drawn at the top), components at their (x, y),
/// links trimmed to the node edges (box_edge_point) with the shared
/// connector arrow. No momentum/evolution arrows in the MVP (a
/// separate naryad on demand).
pub fn builtin_diagram_wardley(args: &[Value]) -> Result<Value, String> {
    let data_struct = match args.first() {
        Some(Value::Struct { fields, .. }) => fields,
        Some(other) => {
            return Err(format!(
                "diagram_wardley: argument 1 must be Struct {{components, links, stages}}, got {}",
                other.type_name()
            ));
        }
        None => return Err("diagram_wardley: argument 1 (data) is missing".to_string()),
    };
    let style_value = args.get(1).cloned().unwrap_or(Value::Unit);
    let style = extract_style(&style_value)?;

    // components: List<Struct{label, x, y}> — required, may be empty
    // (a map with zero components renders the bare stage bands; that
    // is a valid "the landscape is empty" picture, like the kanban
    // empty column).
    let components_raw = match data_struct.get("components") {
        Some(Value::List(items)) => items.clone(),
        Some(other) => {
            return Err(format!(
                "diagram_wardley: 'components' must be List, got {}",
                other.type_name()
            ));
        }
        None => return Err("diagram_wardley: missing required field 'components'".to_string()),
    };
    let mut components: Vec<WardleyComponent> = Vec::with_capacity(components_raw.len());
    let mut label_set: std::collections::HashSet<String> = std::collections::HashSet::new();
    for (i, item) in components_raw.iter().enumerate() {
        let f = match item {
            Value::Struct { fields, .. } => fields,
            other => {
                return Err(format!(
                    "diagram_wardley: components[{}] must be Struct {{label, x, y}}, got {}",
                    i,
                    other.type_name()
                ));
            }
        };
        let label = struct_string_field("diagram_wardley component", f, "label")?;
        let x = struct_float_field("diagram_wardley component", f, "x")?;
        let y = struct_float_field("diagram_wardley component", f, "y")?;
        if !(0.0..=1.0).contains(&x) {
            return Err(format!(
                "diagram_wardley: components[{}] (\"{}\") .x must be in [0.0, 1.0] (0 = genesis, 1 = commodity), got {}",
                i, label, x
            ));
        }
        if !(0.0..=1.0).contains(&y) {
            return Err(format!(
                "diagram_wardley: components[{}] (\"{}\") .y must be in [0.0, 1.0] (y = 1 is the most visible), got {}",
                i, label, y
            ));
        }
        if !label_set.insert(label.clone()) {
            return Err(format!(
                "diagram_wardley: duplicate component label \"{}\" — links reference labels by name, duplicates are ambiguous",
                label
            ));
        }
        components.push(WardleyComponent { label, x, y });
    }

    // links: List<Struct{from, to}> — references into the component
    // labels; an unknown endpoint refuses loudly naming the component.
    let links_raw = match data_struct.get("links") {
        Some(Value::List(items)) => items.clone(),
        Some(other) => {
            return Err(format!(
                "diagram_wardley: 'links' must be List, got {}",
                other.type_name()
            ));
        }
        None => return Err("diagram_wardley: missing required field 'links'".to_string()),
    };
    let mut links: Vec<(usize, usize)> = Vec::with_capacity(links_raw.len());
    for (i, item) in links_raw.iter().enumerate() {
        let f = match item {
            Value::Struct { fields, .. } => fields,
            other => {
                return Err(format!(
                    "diagram_wardley: links[{}] must be Struct {{from, to}}, got {}",
                    i,
                    other.type_name()
                ));
            }
        };
        let from = struct_string_field("diagram_wardley link", f, "from")?;
        let to = struct_string_field("diagram_wardley link", f, "to")?;
        let find = |name: &str, field: &str| -> Result<usize, String> {
            components
                .iter()
                .position(|c| c.label == name)
                .ok_or_else(|| {
                    format!(
                        "diagram_wardley: links[{}].{} references unknown component \"{}\" — a link endpoint must be a component label",
                        i, field, name
                    )
                })
        };
        let a = find(&from, "from")?;
        let b = find(&to, "to")?;
        // Cycles are VALID (the dataflow/state discipline): no
        // topological order is demanded of a Wardley map.
        links.push((a, b));
    }

    // stages: List<String>, exactly 4 — the evolution axis captions
    // (genesis, custom, product, commodity by convention, but the
    // strings are the caller's).
    let stages_raw = match data_struct.get("stages") {
        Some(Value::List(items)) => items.clone(),
        Some(other) => {
            return Err(format!(
                "diagram_wardley: 'stages' must be List, got {}",
                other.type_name()
            ));
        }
        None => return Err("diagram_wardley: missing required field 'stages'".to_string()),
    };
    let mut stages: Vec<String> = Vec::with_capacity(stages_raw.len());
    for (i, s) in stages_raw.iter().enumerate() {
        match s {
            Value::String(v) => stages.push(v.clone()),
            other => {
                return Err(format!(
                    "diagram_wardley: stages[{}] must be String, got {}",
                    i,
                    other.type_name()
                ));
            }
        }
    }
    if stages.len() != 4 {
        return Err(format!(
            "diagram_wardley: stages must be exactly 4 strings (the four evolution stages), got {}",
            stages.len()
        ));
    }

    // Colors: the same strict-token discipline as treemap (a malformed
    // token is a style-contract error, not a silent fallback).
    let ink = style_token(&style, "ink")?;
    let paper = style_token(&style, "paper")?;
    let muted = style_token(&style, "muted")?;
    let rule = style_token(&style, "rule")?;

    let region_w = WARDLEY_X1 - WARDLEY_X0;
    let region_h = WARDLEY_Y1 - WARDLEY_Y0;

    // Map the normalized coordinates onto the canvas. x grows right
    // (genesis → commodity); y grows UP (visibility), so the canvas y
    // is flipped: canvas_y = Y1 - y * region_h.
    let node_xy = |c: &WardleyComponent| -> (f64, f64) {
        let cx = WARDLEY_X0 + c.x * region_w;
        let cy = WARDLEY_Y1 - c.y * region_h;
        (snap4(cx), snap4(cy))
    };

    let mut parts: Vec<String> = Vec::new();
    parts.push(format!(
        r#"<rect x="0" y="0" width="{}" height="{}" fill="{}" />"#,
        fmt_num(DIAGRAM_CANVAS_W),
        fmt_num(DIAGRAM_CANVAS_H),
        escape_attr(&paper)
    ));

    // Four evolution-stage bands: equal widths across the region
    // (region_w = 504 → 126 per band, a multiple of 4 — the №1043
    // grid holds without snapping). Muted fill, rule-colored caption
    // centered at the band top.
    let band_w = region_w / 4.0;
    for (i, stage) in stages.iter().enumerate() {
        let bx = WARDLEY_X0 + band_w * i as f64;
        parts.push(format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" fill-opacity="0.08" />"#,
            fmt_num(bx),
            fmt_num(WARDLEY_Y0),
            fmt_num(band_w),
            fmt_num(region_h),
            escape_attr(&muted)
        ));
        parts.push(format!(
            r#"<text x="{}" y="{}" text-anchor="middle" font-size="12" fill="{}">{}</text>"#,
            fmt_num(snap4(bx + band_w / 2.0)),
            fmt_num(snap4(WARDLEY_Y0 + 20.0)),
            escape_attr(&rule),
            escape_html_chars(stage)
        ));
    }

    // Links first (under the nodes): center-to-center trimmed to the
    // node edges by the shared box_edge_point, drawn by the shared
    // draw_connector (the same arrowhead as data_flow).
    for (a, b) in &links {
        let (ax, ay) = node_xy(&components[*a]);
        let (bx, by) = node_xy(&components[*b]);
        let (sx, sy) = box_edge_point(ax, ay, bx, by, WARDLEY_NODE_W, WARDLEY_NODE_H);
        let (ex, ey) = box_edge_point(bx, by, ax, ay, WARDLEY_NODE_W, WARDLEY_NODE_H);
        parts.push(draw_connector(sx, sy, ex, ey, &style));
    }

    // Nodes: paper fill, ink border, the label centered (escaped).
    // The label shows at the node center; nodes are never smaller than
    // the label threshold (96×28 ≥ 64×28) — no hiding rule here.
    for c in &components {
        let (cx, cy) = node_xy(c);
        let x = snap4(cx - WARDLEY_NODE_W / 2.0);
        let y = snap4(cy - WARDLEY_NODE_H / 2.0);
        parts.push(format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1.5" />"#,
            fmt_num(x),
            fmt_num(y),
            fmt_num(WARDLEY_NODE_W),
            fmt_num(WARDLEY_NODE_H),
            escape_attr(&paper),
            escape_attr(&ink)
        ));
        parts.push(format!(
            r#"<text x="{}" y="{}" text-anchor="middle" font-size="12" fill="{}">{}</text>"#,
            fmt_num(cx),
            fmt_num(cy + 4.0),
            escape_attr(&ink),
            escape_html_chars(&c.label)
        ));
    }

    Ok(Value::String(parts.join("\n")))
}
