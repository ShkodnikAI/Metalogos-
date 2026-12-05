//! `diagram_treemap` — squarified treemap (Наряд №1046, issue #2167).
//!
//! Класс: [diagram]. Компактный показ долей иерархии: sorted-desc
//! squarified layout (Bruls, Huizing, van Wijk) on the preset canvas.
//! MVP — один уровень вложенности (nested treemap — отдельным нарядом
//! при спросе), детерминированно при фиксированной сортировке входа.
//!
//! Контракт (REFERENCE §4.19):
//! - `diagram_treemap(data, style)`: data = List<Struct{label, value}>;
//!   value — required Float > 0; пустой список и сумма ≤ 0 — ошибки.
//! - Сетка 4px (№1043): snap4 применяется ПОСЛЕ расчёта пропорций —
//!   площадь искажается в допуске, который проверяет property-тест.
//! - Цвет — оттенок DiagramStyle по доле значения: accent у максимума,
//!   muted у минимума (линейная интерполяция каналов), не свободный
//!   S>60% (дисциплина насыщенности из infographic_qa).
//! - Подпись + доля в процентах живут внутри прямоугольника и прячутся,
//!   если прямоугольник меньше TREEMAP_LABEL_MIN_W × TREEMAP_LABEL_MIN_H.

use super::super::shared::*;
use super::layout::snap4;
use super::tree_org::{DIAGRAM_CANVAS_H, DIAGRAM_CANVAS_W};
use crate::builtins::core::expect_list_arg;
use crate::builtins::string::escape_html_chars;
use crate::interpreter::Value;

/// Drawing region inside the 600×400 preset canvas: margins leave room
/// for the canvas frame on every side (same discipline as the other
/// diagram groups — no content glued to the canvas edge).
const TREEMAP_X0: f64 = 48.0;
const TREEMAP_Y0: f64 = 48.0;
const TREEMAP_X1: f64 = 552.0;
const TREEMAP_Y1: f64 = 352.0;

/// A label (its first line) hides when the rect is narrower than this —
/// the pinned REFERENCE threshold, see the property test companion.
const TREEMAP_LABEL_MIN_W: f64 = 64.0;
/// A label hides when the rect is shorter than this (no 14px text in a
/// 20px-tall strip).
const TREEMAP_LABEL_MIN_H: f64 = 28.0;

/// One treemap cell after parsing: label + positive value.
struct TreemapItem {
    label: String,
    value: f64,
}

/// Linear interpolation between two hex colors, channel-wise. Both
/// inputs are the DiagramStyle tokens (#rrggbb), so parsing is strict —
/// a malformed token is a style-contract error, not a silent fallback.
fn lerp_hex(a: &str, b: &str, t: f64) -> Result<String, String> {
    let parse = |c: &str| -> Result<[f64; 3], String> {
        let hex = c
            .strip_prefix('#')
            .ok_or_else(|| format!("diagram_treemap: style color {:?} is not #rrggbb", c))?;
        if hex.len() != 6 {
            return Err(format!(
                "diagram_treemap: style color {:?} is not #rrggbb",
                c
            ));
        }
        let mut out = [0.0_f64; 3];
        for (i, ch) in out.iter_mut().enumerate() {
            *ch = u8::from_str_radix(&hex[i * 2..i * 2 + 2], 16)
                .map_err(|_| format!("diagram_treemap: style color {:?} is not #rrggbb", c))?
                as f64;
        }
        Ok(out)
    };
    let ca = parse(a)?;
    let cb = parse(b)?;
    let tt = t.clamp(0.0, 1.0);
    let mixed: [f64; 3] = [
        ca[0] + (cb[0] - ca[0]) * tt,
        ca[1] + (cb[1] - ca[1]) * tt,
        ca[2] + (cb[2] - ca[2]) * tt,
    ];
    Ok(format!(
        "#{:02x}{:02x}{:02x}",
        mixed[0].round() as u8,
        mixed[1].round() as u8,
        mixed[2].round() as u8
    ))
}

/// Worst aspect ratio of a candidate row laid along a side of length
/// `side` (the classic Bruls worst-case): the row's area is its value
/// share of the rect, the strip thickness is `row_area / side`, each
/// item's length along the strip is `item_area / thickness`; the ratio
/// is max(len/thickness, thickness/len).
pub(crate) fn treemap_worst_ratio(row: &[f64], sum_all: f64, rect_area: f64, side: f64) -> f64 {
    if sum_all <= 0.0 || rect_area <= 0.0 || side <= 0.0 || row.is_empty() {
        return f64::INFINITY;
    }
    let row_area = row.iter().sum::<f64>() / sum_all * rect_area;
    let thickness = row_area / side;
    let mut worst = 0.0_f64;
    for &v in row {
        let area = v / sum_all * rect_area;
        let len = area / thickness;
        let ratio = if len >= thickness {
            len / thickness
        } else {
            thickness / len
        };
        worst = worst.max(ratio);
    }
    worst
}

/// Squarified layout: recursively place rows along the shorter side of
/// the remaining rect, greedily growing each row while the worst aspect
/// ratio improves. Deterministic: input must be pre-sorted descending,
/// ties keep the input order (stable partition by value only).
pub(crate) fn squarify(values: &[f64], x: f64, y: f64, w: f64, h: f64, out: &mut Vec<[f64; 4]>) {
    if values.is_empty() {
        return;
    }
    if values.len() == 1 || w <= 0.0 || h <= 0.0 {
        out.push([x, y, w, h]);
        return;
    }
    let side = w.min(h);
    let area = w * h;
    let sum_all: f64 = values.iter().sum();
    let mut row: Vec<f64> = vec![values[0]];
    let mut taken: usize = 1;
    let mut best = treemap_worst_ratio(&row, sum_all, area, side);
    while taken < values.len() {
        let mut cand = row.clone();
        cand.push(values[taken]);
        let r = treemap_worst_ratio(&cand, sum_all, area, side);
        if r <= best {
            row = cand;
            best = r;
            taken += 1;
        } else {
            break;
        }
    }
    let total: f64 = row.iter().sum();
    if w >= h {
        // Row is a vertical column on the left of the remaining rect.
        let col_w = total / sum_all * w;
        let mut cy = y;
        for &v in &row {
            let ih = v / total * h;
            out.push([x, cy, col_w, ih]);
            cy += ih;
        }
        squarify(&values[taken..], x + col_w, y, w - col_w, h, out);
    } else {
        // Row is a horizontal strip on top of the remaining rect.
        let row_h = total / sum_all * h;
        let mut cx = x;
        for &v in &row {
            let iw = v / total * w;
            out.push([cx, y, iw, row_h]);
            cx += iw;
        }
        squarify(&values[taken..], x, y + row_h, w, h - row_h, out);
    }
}

/// `diagram_treemap(data, style)` — squarified treemap of value shares.
/// data = List<Struct{label, value}>; value is a required positive
/// Float. The output is deterministic for a fixed input: stable sort
/// descending by value, squarify, snap4 after the proportions, colors
/// lerped muted→accent by value share.
pub fn builtin_diagram_treemap(args: &[Value]) -> Result<Value, String> {
    let data = expect_list_arg("diagram_treemap", args, 0)?;
    let style_value = args.get(1).cloned().unwrap_or(Value::Unit);
    let style = extract_style(&style_value)?;
    if data.is_empty() {
        return Err(
            "diagram_treemap: empty data — a treemap of no cells is meaningless, pass at least one {label, value}"
                .to_string(),
        );
    }
    let mut items: Vec<TreemapItem> = Vec::with_capacity(data.len());
    for (i, item) in data.iter().enumerate() {
        let f = match item {
            Value::Struct { fields, .. } => fields,
            other => {
                return Err(format!(
                    "diagram_treemap: data[{}] must be Struct {{label, value}}, got {}",
                    i,
                    other.type_name()
                ));
            }
        };
        let label = struct_string_field("diagram_treemap item", f, "label")?;
        let value = struct_float_field("diagram_treemap item", f, "value")?;
        if value <= 0.0 {
            return Err(format!(
                "diagram_treemap: data[{}].value must be > 0 (a non-positive share has no area), got {}",
                i, value
            ));
        }
        items.push(TreemapItem { label, value });
    }
    let sum: f64 = items.iter().map(|it| it.value).sum();
    if sum <= 0.0 {
        return Err(
            "diagram_treemap: the value sum must be > 0 — no positive share to divide the canvas by"
                .to_string(),
        );
    }

    // Deterministic order: stable sort descending by value — equal
    // values keep the input order (the property test relies on this).
    let mut order: Vec<usize> = (0..items.len()).collect();
    order.sort_by(|&a, &b| {
        items[b]
            .value
            .partial_cmp(&items[a].value)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let sorted_values: Vec<f64> = order.iter().map(|&i| items[i].value).collect();

    let region_w = TREEMAP_X1 - TREEMAP_X0;
    let region_h = TREEMAP_Y1 - TREEMAP_Y0;
    let mut raw: Vec<[f64; 4]> = Vec::with_capacity(items.len());
    squarify(
        &sorted_values,
        TREEMAP_X0,
        TREEMAP_Y0,
        region_w,
        region_h,
        &mut raw,
    );

    // Grid snap (№1043) AFTER the proportions; coordinates stay inside
    // the region because snap4 rounds toward the nearest multiple of 4.
    let cells: Vec<[f64; 4]> = raw
        .iter()
        .map(|c| [snap4(c[0]), snap4(c[1]), snap4(c[2]), snap4(c[3])])
        .collect();

    // Colors by share: accent at the max value, muted at the min, linear
    // in between (t = 0..1 by value, not by rank — the share IS the
    // message). NaN-safe: all values are finite positives here.
    let ink = style_token(&style, "ink")?;
    let paper = style_token(&style, "paper")?;
    let accent = style_token(&style, "accent")?;
    let muted = style_token(&style, "muted")?;
    let v_min = sorted_values.iter().cloned().fold(f64::INFINITY, f64::min);
    let v_max = sorted_values
        .iter()
        .cloned()
        .fold(f64::NEG_INFINITY, f64::max);
    let span = (v_max - v_min).max(1.0e-12);

    let mut parts: Vec<String> = Vec::new();
    parts.push(format!(
        r#"<rect x="0" y="0" width="{}" height="{}" fill="{}" />"#,
        fmt_num(DIAGRAM_CANVAS_W),
        fmt_num(DIAGRAM_CANVAS_H),
        escape_attr(&paper)
    ));

    for (rank, cell) in cells.iter().enumerate() {
        let item = &items[order[rank]];
        let [x, y, w, h] = *cell;
        let t = (item.value - v_min) / span;
        let fill = lerp_hex(&muted, &accent, t)?;
        parts.push(format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" fill-opacity="0.85" stroke="{}" stroke-width="1.5" />"#,
            fmt_num(x),
            fmt_num(y),
            fmt_num(w),
            fmt_num(h),
            escape_attr(&fill),
            escape_attr(&paper)
        ));
        // Label + optional percent share, hidden in too-small rects —
        // the pinned REFERENCE threshold (see the constants above).
        if w >= TREEMAP_LABEL_MIN_W && h >= TREEMAP_LABEL_MIN_H {
            let share_pct = item.value / sum * 100.0;
            let pct = format!("{:.1}%", share_pct);
            let lines = format!("{} ({})", escape_html_chars(&item.label), pct);
            let cx = x + w / 2.0;
            let cy = y + h / 2.0 + 4.0;
            parts.push(format!(
                r#"<text x="{}" y="{}" text-anchor="middle" font-size="12" fill="{}">{}</text>"#,
                fmt_num(snap4(cx)),
                fmt_num(snap4(cy)),
                escape_attr(&ink),
                lines
            ));
        }
    }

    Ok(Value::String(parts.join("\n")))
}
