//! Rows of the grid painter as a plan, over the shape the compositor builds: head nodes and row nodes with their own geometry, cells
//! under the heads, a selected row marked by its node state. The painter paints what is given: nothing is laid out by the engine.
//!
//! Pattern: Pure rows over the plan (no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, trusted, window, with_text};
use fs_core_engine::{AiMark, Node, NodeState, SlotName, SlotValue, StateFlag};
use fs_engine_bevy::Paint;

/// A head or a cell: a node of the supported block `text` at its own place, with the text `label`.
fn labelled(id: u64, label: &str, area: (i32, i32, u32, u32)) -> Node {
    with_text(node(id, "text", area), label)
}

/// A row at `y` with one cell per label under heads of 100 pixels.
fn row(id: u64, y: i32, cells: &[&str], selected: bool) -> Node {
    let items = cells
        .iter()
        .enumerate()
        .map(|(at, label)| {
            let x = i32::try_from(at).unwrap() * 100;
            labelled(id * 100 + at as u64, label, (x, y, 100, 28))
        })
        .collect();
    let mut row = node(id, "row", (0, y, 200, 28))
        .with_slot(SlotName::parse("cells").unwrap(), SlotValue::List(items));
    if selected {
        row = row.with_state(NodeState::default().with(StateFlag::Selected));
    }
    row
}

fn grid(columns: &[&str], rows: Vec<Node>) -> Node {
    let heads = columns
        .iter()
        .enumerate()
        .map(|(at, label)| {
            let x = i32::try_from(at).unwrap() * 100;
            labelled(10 + at as u64, label, (x, 30, 100, 28))
        })
        .collect();
    node(2, "grid", (0, 30, 200, 100))
        .with_slot(SlotName::parse("columns").unwrap(), SlotValue::List(heads))
        .with_slot(SlotName::parse("rows").unwrap(), SlotValue::List(rows))
}

fn texts(grid: Node) -> Vec<(String, i32, i32)> {
    let plan = plan(&window(vec![grid], trusted(AiMark::Absent))).unwrap();
    plan.items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Text { text, .. } if text != "Tasks" => {
                Some((text.clone(), item.area.x, item.area.y))
            }
            _ => None,
        })
        .collect()
}

fn fills(grid: Node) -> usize {
    plan(&window(vec![grid], trusted(AiMark::Absent)))
        .unwrap()
        .items
        .iter()
        .filter(|item| matches!(item.paint, Paint::Fill(_)))
        .count()
}

#[test]
fn the_heads_and_the_cells_are_texts_at_the_places_the_compositor_gave() {
    let found = texts(grid(
        &["Name", "Done"],
        vec![row(3, 58, &["Write", "yes"], false)],
    ));
    assert_eq!(
        found,
        [
            ("Name".to_owned(), 0, 30),
            ("Done".to_owned(), 100, 30),
            ("Write".to_owned(), 0, 58),
            ("yes".to_owned(), 100, 58),
        ]
    );
}

#[test]
fn a_selected_row_gets_its_own_fill_and_an_unselected_one_does_not() {
    let selected = fills(grid(&["A"], vec![row(3, 58, &["x"], true)]));
    let plain = fills(grid(&["A"], vec![row(3, 58, &["x"], false)]));
    assert_eq!(selected, plain + 1);
}

#[test]
fn a_cell_without_a_label_paints_no_text() {
    let mut empty = row(3, 58, &["", "b"], false);
    empty = empty.with_state(NodeState::default());
    let found = texts(grid(&["A", "B"], vec![empty]));
    assert!(found.iter().all(|(text, _, _)| !text.is_empty()));
    assert!(found.iter().any(|(text, _, _)| text == "b"));
}

#[test]
fn a_grid_without_columns_still_draws_its_area() {
    let plan = plan(&window(
        vec![node(2, "grid", (0, 30, 50, 50))],
        trusted(AiMark::Absent),
    ))
    .unwrap();
    assert!(
        plan.items
            .iter()
            .any(|item| matches!(item.paint, Paint::Fill(_)) && item.area.width == 50)
    );
}
