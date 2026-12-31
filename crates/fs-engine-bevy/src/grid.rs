//! The painter of the block `grid` (and `table`), read only. The compositor already places every part: the grid node carries `columns`
//! (a list of head nodes with their geometry and the text `label`) and `rows` (a list of row nodes with their geometry, the list `cells`
//! of cell nodes, and the state flag `selected` on a selected row). The plan walks every node of the scene, the nodes of those lists
//! too, and draws the label of each at its geometry; this planner adds what no node draws by itself: the area of the grid, a fill under
//! each head and a fill under a selected row. No layout of its own.
//!
//! Pattern: Builder (a pure function from a node to the fills it adds; no GPU, so the rows test it as a plan).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, StateFlag};

use crate::mapping::area_of;
use crate::palette::Palette;
use crate::plan::{Area, Paint};
use crate::slots::{list_of, text_of};

/// The most columns the painter reads (more are not drawn: a bound, so a scene cannot ask for unbounded items).
pub(crate) const GRID_COLUMNS_MAX: usize = 64;
/// The most rows the painter reads.
pub(crate) const GRID_ROWS_MAX: usize = 512;

/// The width of the mark of a sorted head.
const SORT_MARK_WIDTH: u32 = 16;
/// The width of the bar that shows the row under the keyboard.
const FOCUS_BAR_WIDTH: u32 = 3;

/// The wanted paints of a grid node: its own area first, then a fill under each head (and the mark of a sorted head), then the fills of
/// the rows: selected, hovered, and a bar at the left edge of the row under the keyboard (a shape, so the mark is never colour alone).
pub(crate) fn grid_paints(node: &Node, area: Area, palette: &Palette) -> Vec<(Area, Paint)> {
    let mut paints = vec![(area, Paint::Fill(palette.area))];
    for head in list_of(node, "columns").iter().take(GRID_COLUMNS_MAX) {
        let place = area_of(head.geometry);
        paints.push((place, Paint::Fill(palette.head)));
        if let Some(mark) = sort_mark(head) {
            let width = SORT_MARK_WIDTH.min(place.width);
            let x = place
                .x
                .saturating_add(i32::try_from(place.width - width).unwrap_or(0));
            paints.push((
                Area { x, width, ..place },
                Paint::Text {
                    text: mark.to_owned(),
                    color: palette.text,
                    size: palette.text_size,
                },
            ));
        }
    }
    for row in list_of(node, "rows").iter().take(GRID_ROWS_MAX) {
        let place = area_of(row.geometry);
        if row.state.has(StateFlag::Selected) {
            paints.push((place, Paint::Fill(palette.selected)));
        } else if row.state.has(StateFlag::Hovered) {
            paints.push((place, Paint::Fill(palette.hover)));
        }
        if row.state.has(StateFlag::Focused) {
            let width = FOCUS_BAR_WIDTH.min(place.width);
            paints.push((Area { width, ..place }, Paint::Fill(palette.focus)));
        }
    }
    paints
}

/// The mark of a sorted head: up for ascending, down for descending (the text slot `order`); an unsorted head has none.
fn sort_mark(head: &Node) -> Option<&'static str> {
    match text_of(head, "order").as_deref() {
        Some("ascending") => Some("\u{25b2}"),
        Some("descending") => Some("\u{25bc}"),
        _ => None,
    }
}
