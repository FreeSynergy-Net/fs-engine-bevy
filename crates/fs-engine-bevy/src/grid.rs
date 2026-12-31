//! The painter of the block `grid` (and `table`), read only: a head row with the labels of the columns and one row per row node, the
//! cells as texts, a selected row marked by its own fill. The node carries the slot `columns` (a list of nodes, each with the text `label`)
//! and `rows` (a list of nodes, each with the list `cells` of nodes with the text `label`, and the flag `selected`). Widths are equal
//! shares of the node (the `width` and `share` numbers of a column are a card); rows below the node are not drawn.
//!
//! Pattern: Builder (a pure function from a node to the cells it paints; no GPU, so the rows test it as a plan).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

use crate::palette::Palette;
use crate::plan::{Area, Paint};

/// The most columns and rows the painter reads (more are not drawn: a bound, so a scene cannot ask for unbounded items).
pub(crate) const GRID_COLUMNS_MAX: usize = 64;
/// The most rows the painter reads.
pub(crate) const GRID_ROWS_MAX: usize = 512;

/// The wanted paints of a grid node: its own area first, then the head, then the rows, each with the area it sits in.
pub(crate) fn grid_paints(node: &Node, area: Area, palette: &Palette) -> Vec<(Area, Paint)> {
    let columns = list_of(node, "columns");
    let rows = list_of(node, "rows");
    let count = columns.len().clamp(1, GRID_COLUMNS_MAX);
    let height = row_height(palette);
    let mut paints = vec![(area, Paint::Fill(palette.area))];
    let line = |index: usize| area_line(area, index, height);
    paints.push((line(0), Paint::Fill(palette.head)));
    cells(
        &mut paints,
        line(0),
        columns.iter().map(|c| text_of(c, "label")),
        count,
        palette,
    );
    for (at, row) in rows.iter().take(GRID_ROWS_MAX).enumerate() {
        let place = line(at + 1);
        if place.y + i32::try_from(place.height).unwrap_or(0)
            > area.y + i32::try_from(area.height).unwrap_or(0)
        {
            break;
        }
        if flag_of(row, "selected") {
            paints.push((place, Paint::Fill(palette.selected)));
        }
        let texts = list_of(row, "cells").iter().map(|c| text_of(c, "label"));
        cells(&mut paints, place, texts, count, palette);
    }
    paints
}

/// The height of a row: twice the text size, so a line has air above and below.
fn row_height(palette: &Palette) -> u32 {
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let height = (palette.text_size * 2.0).max(1.0) as u32;
    height
}

/// The line `index` of the grid (0 = the head): the full width of the grid, one row high.
fn area_line(area: Area, index: usize, height: u32) -> Area {
    let offset = u32::try_from(index)
        .unwrap_or(u32::MAX)
        .saturating_mul(height);
    Area {
        x: area.x,
        y: area
            .y
            .saturating_add(i32::try_from(offset).unwrap_or(i32::MAX)),
        width: area.width,
        height,
    }
}

/// The texts of one line as cells of equal width (the last takes the rest); an empty or missing text paints nothing.
fn cells(
    paints: &mut Vec<(Area, Paint)>,
    line: Area,
    texts: impl Iterator<Item = Option<String>>,
    count: usize,
    palette: &Palette,
) {
    let share = line.width / u32::try_from(count).unwrap_or(1).max(1);
    for (at, text) in texts.take(count).enumerate() {
        let Some(text) = text.filter(|t| !t.is_empty()) else {
            continue;
        };
        let index = u32::try_from(at).unwrap_or(0);
        let x = line
            .x
            .saturating_add(i32::try_from(share.saturating_mul(index)).unwrap_or(0));
        let width = if at + 1 == count {
            line.width - share * index
        } else {
            share
        };
        paints.push((
            Area { x, width, ..line },
            Paint::Text {
                text,
                color: palette.text,
                size: palette.text_size,
            },
        ));
    }
}

fn slot<'a>(node: &'a Node, name: &str) -> Option<&'a SlotValue> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == name)
        .map(|s| &s.value)
}

fn list_of<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match slot(node, name) {
        Some(SlotValue::List(items)) => items,
        _ => &[],
    }
}

fn text_of(node: &Node, name: &str) -> Option<String> {
    match slot(node, name) {
        Some(SlotValue::Text(text)) => Some(text.as_str().to_owned()),
        Some(SlotValue::Masked) => Some("\u{2022}\u{2022}\u{2022}\u{2022}".to_owned()),
        _ => None,
    }
}

fn flag_of(node: &Node, name: &str) -> bool {
    matches!(slot(node, name), Some(SlotValue::Flag(true)))
}
