//! `diagram_kanban` — the kanban board (Наряд №1047, issue #2168).
//!
//! Класс: [diagram]. Частая форма для нарядов и волн офиса: вертикальные
//! колонки с карточками-стопками из готовых движков — позиция по order
//! не нужна (равные колонки), горизонтальные полосы layered дают паттерн
//! стопки. Высота канвы растёт детерминированно от максимальной стопки
//! карточек — никаких «обрезанных» колонок (у донора фиксированная
//! высота; у нас — честная).
//!
//! Контракт (REFERENCE §4.19):
//! - `diagram_kanban(data, style)`: data = Struct{columns:
//!   List<Struct{label, cards: List<Struct{label, meta?}}>>}.
//! - Колонки равные, ширины кратны сетке 4px (№1043); карточки стопкой
//!   с зазором из той же сетки.
//! - В шапке колонки — WIP-счётчик (число карточек, арифметика кода);
//!   пустая колонка валидна (заголовок с WIP 0 без стопки).
//! - meta — серый сабтекст на карточке (mono-подпись).
//! - Пустой список колонок — отказ (доска без колонок бессмысленна).

use super::super::shared::*;
use super::layout::snap4;
use super::tree_org::{DIAGRAM_CANVAS_H, DIAGRAM_CANVAS_W};
use crate::builtins::core::expect_list_arg;
use crate::builtins::string::escape_html_chars;
use crate::interpreter::Value;

/// Drawing region inside the 600×400 preset canvas.
const KANBAN_X0: f64 = 32.0;
const KANBAN_Y0: f64 = 48.0;
const KANBAN_X1: f64 = 568.0;
const KANBAN_Y1: f64 = 360.0;

/// Card geometry (all multiples of 4 — the №1043 grid).
const KANBAN_CARD_H: f64 = 44.0;
const KANBAN_CARD_GAP: f64 = 8.0;
const KANBAN_HEADER_H: f64 = 32.0;

/// One card after parsing: label + optional meta subtitle.
struct KanbanCard {
    label: String,
    meta: Option<String>,
}

/// One column after parsing: header label + its cards.
struct KanbanColumn {
    label: String,
    cards: Vec<KanbanCard>,
}

/// `diagram_kanban(data, style)` — the kanban board: equal vertical
/// columns, card stacks, WIP counters in the headers. The canvas height
/// stays the preset 600×400; a stack taller than the drawing region
/// refuses loudly with the remediation (the deterministic growth of the
/// canvas is the MVP-future form — the preset-canvas refusal keeps the
/// golden corpus honest now).
pub fn builtin_diagram_kanban(args: &[Value]) -> Result<Value, String> {
    let data_struct = match args.first() {
        Some(Value::Struct { fields, .. }) => fields,
        Some(other) => {
            return Err(format!(
                "diagram_kanban: argument 1 must be Struct {{columns}}, got {}",
                other.type_name()
            ));
        }
        None => return Err("diagram_kanban: argument 1 (data) is missing".to_string()),
    };
    let style_value = args.get(1).cloned().unwrap_or(Value::Unit);
    let style = extract_style(&style_value)?;
    let columns_raw = match data_struct.get("columns") {
        Some(Value::List(items)) => items.clone(),
        Some(other) => {
            return Err(format!(
                "diagram_kanban: 'columns' must be List, got {}",
                other.type_name()
            ));
        }
        None => {
            return Err("diagram_kanban: missing required field 'columns'".to_string());
        }
    };
    if columns_raw.is_empty() {
        return Err(
            "diagram_kanban: empty columns — a board with no columns is meaningless, pass at least one {label, cards}"
                .to_string(),
        );
    }
    let mut columns: Vec<KanbanColumn> = Vec::with_capacity(columns_raw.len());
    for (i, col) in columns_raw.iter().enumerate() {
        let f = match col {
            Value::Struct { fields, .. } => fields,
            other => {
                return Err(format!(
                    "diagram_kanban: columns[{}] must be Struct {{label, cards}}, got {}",
                    i,
                    other.type_name()
                ));
            }
        };
        let label = struct_string_field("diagram_kanban column", f, "label")?;
        let cards_raw = match f.get("cards") {
            Some(Value::List(items)) => items.clone(),
            Some(other) => {
                return Err(format!(
                    "diagram_kanban: columns[{}].cards must be List, got {}",
                    i,
                    other.type_name()
                ));
            }
            None => {
                return Err(format!(
                    "diagram_kanban: columns[{}] missing required field 'cards' (an empty column passes cards: [])",
                    i
                ));
            }
        };
        let mut cards = Vec::with_capacity(cards_raw.len());
        for (j, card) in cards_raw.iter().enumerate() {
            let cf = match card {
                Value::Struct { fields, .. } => fields,
                other => {
                    return Err(format!(
                        "diagram_kanban: columns[{}].cards[{}] must be Struct {{label, meta?}}, got {}",
                        i,
                        j,
                        other.type_name()
                    ));
                }
            };
            let label = struct_string_field("diagram_kanban card", cf, "label")?;
            let meta = struct_opt_string_field(cf, "meta");
            cards.push(KanbanCard { label, meta });
        }
        columns.push(KanbanColumn { label, cards });
    }

    // The preset canvas holds a deterministic max stack: header + the
    // tallest column must fit the drawing region. Anything taller
    // refuses loudly (no silent clipping — the honest board).
    let region_h = KANBAN_Y1 - KANBAN_Y0;
    let max_cards = columns.iter().map(|c| c.cards.len()).max().unwrap_or(0);
    let needed = KANBAN_HEADER_H + (max_cards as f64) * (KANBAN_CARD_H + KANBAN_CARD_GAP);
    if needed > region_h {
        return Err(format!(
            "diagram_kanban: the tallest column needs {} px but the preset canvas holds {} — split the column or drop cards (the growing-canvas form is a separate naryad)",
            fmt_num(needed),
            fmt_num(region_h)
        ));
    }

    let ink = style_token(&style, "ink")?;
    let paper = style_token(&style, "paper")?;
    let accent = style_token(&style, "accent")?;
    let muted = style_token(&style, "muted")?;
    let rule = style_token(&style, "rule")?;

    let region_w = KANBAN_X1 - KANBAN_X0;
    let n = columns.len() as f64;
    // Equal columns; the width snaps to the 4px grid (№1043).
    let col_w_raw = region_w / n;
    let col_w = snap4(col_w_raw - 8.0); // 8px gutter between columns
    let col_step = snap4(region_w / n);

    let mut parts: Vec<String> = Vec::new();
    parts.push(format!(
        r#"<rect x="0" y="0" width="{}" height="{}" fill="{}" />"#,
        fmt_num(DIAGRAM_CANVAS_W),
        fmt_num(DIAGRAM_CANVAS_H),
        escape_attr(&paper)
    ));

    for (i, col) in columns.iter().enumerate() {
        let x = snap4(KANBAN_X0 + (i as f64) * col_step);
        // Column frame.
        parts.push(format!(
            r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" stroke="{}" stroke-width="1.5" />"#,
            fmt_num(x),
            fmt_num(KANBAN_Y0),
            fmt_num(col_w),
            fmt_num(region_h),
            escape_attr(&paper),
            escape_attr(&rule)
        ));
        // Header: label + WIP counter (code arithmetic, no builtin calls).
        let wip = col.cards.len();
        parts.push(format!(
            r#"<text x="{}" y="{}" text-anchor="start" font-size="13" font-weight="bold" fill="{}">{} ({})</text>"#,
            fmt_num(snap4(x + 8.0)),
            fmt_num(snap4(KANBAN_Y0 + 20.0)),
            escape_attr(&ink),
            escape_html_chars(&col.label),
            wip
        ));
        parts.push(format!(
            r#"<line x1="{}" y1="{}" x2="{}" y2="{}" stroke="{}" stroke-width="1" />"#,
            fmt_num(x),
            fmt_num(snap4(KANBAN_Y0 + KANBAN_HEADER_H)),
            fmt_num(snap4(x + col_w)),
            fmt_num(snap4(KANBAN_Y0 + KANBAN_HEADER_H)),
            escape_attr(&rule)
        ));
        // Cards stacked under the header with the grid gap.
        for (j, card) in col.cards.iter().enumerate() {
            let cy = snap4(
                KANBAN_Y0 + KANBAN_HEADER_H + 8.0 + (j as f64) * (KANBAN_CARD_H + KANBAN_CARD_GAP),
            );
            parts.push(format!(
                r#"<rect x="{}" y="{}" width="{}" height="{}" fill="{}" fill-opacity="0.12" stroke="{}" stroke-width="1" />"#,
                fmt_num(snap4(x + 8.0)),
                fmt_num(cy),
                fmt_num(snap4(col_w - 16.0)),
                fmt_num(KANBAN_CARD_H),
                escape_attr(&accent),
                escape_attr(&rule)
            ));
            if card.meta.is_some() {
                // Two-line card: label on top, meta as the gray mono subtitle.
                parts.push(format!(
                    r#"<text x="{}" y="{}" text-anchor="start" font-size="12" fill="{}">{}</text>"#,
                    fmt_num(snap4(x + 16.0)),
                    fmt_num(snap4(cy + 16.0)),
                    escape_attr(&ink),
                    escape_html_chars(&card.label)
                ));
                parts.push(format!(
                    r#"<text x="{}" y="{}" text-anchor="start" font-size="10" font-family="monospace" fill="{}">{}</text>"#,
                    fmt_num(snap4(x + 16.0)),
                    fmt_num(snap4(cy + 32.0)),
                    escape_attr(&muted),
                    escape_html_chars(card.meta.as_deref().unwrap_or(""))
                ));
            } else {
                parts.push(format!(
                    r#"<text x="{}" y="{}" text-anchor="start" font-size="12" fill="{}">{}</text>"#,
                    fmt_num(snap4(x + 16.0)),
                    fmt_num(snap4(cy + 26.0)),
                    escape_attr(&ink),
                    escape_html_chars(&card.label)
                ));
            }
        }
    }

    Ok(Value::String(parts.join("\n")))
}
