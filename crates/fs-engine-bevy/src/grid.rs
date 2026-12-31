//! The painter of the block `grid` (and `table`), read only. The compositor already places every part: the grid node carries `columns`
//! (a list of head nodes, each with its geometry and the text `label`) and `rows` (a list of row nodes with their geometry, the list
//! `cells` of cell nodes with their geometry and the text `label`, and the state flag `selected` on a selected row). The painter paints
//! what is given: a fill under each head, the labels, a fill under a selected row, the texts of the cells. No layout of its own.
//!
//! Pattern: Builder (a pure function from a node to the cells it paints; no GPU, so the rows test it as a plan).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue, StateFlag};

use crate::mapping::area_of;
use crate::palette::Palette;
use crate::plan::{Area, Paint};

/// The most columns the painter reads (more are not drawn: a bound, so a scene cannot ask for unbounded items).
pub(crate) const GRID_COLUMNS_MAX: usize = 64;
/// The most rows the painter reads.
pub(crate) const GRID_ROWS_MAX: usize = 512;

/// The wanted paints of a grid node: its own area first, then the heads, then the rows, each with the area it sits in.
pub(crate) fn grid_paints(node: &Node, area: Area, palette: &Palette) -> Vec<(Area, Paint)> {
    let mut paints = vec![(area, Paint::Fill(palette.area))];
    for head in list_of(node, "columns").iter().take(GRID_COLUMNS_MAX) {
        paints.push((area_of(head.geometry), Paint::Fill(palette.head)));
        push_text(&mut paints, head, palette);
    }
    for row in list_of(node, "rows").iter().take(GRID_ROWS_MAX) {
        if row.state.has(StateFlag::Selected) {
            paints.push((area_of(row.geometry), Paint::Fill(palette.selected)));
        }
        for cell in list_of(row, "cells").iter().take(GRID_COLUMNS_MAX) {
            push_text(&mut paints, cell, palette);
        }
    }
    paints
}

/// The label of a node as a text in its own area; an empty or missing label paints nothing.
fn push_text(paints: &mut Vec<(Area, Paint)>, node: &Node, palette: &Palette) {
    if let Some(text) = text_of(node, "label").filter(|t| !t.is_empty()) {
        paints.push((
            area_of(node.geometry),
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
