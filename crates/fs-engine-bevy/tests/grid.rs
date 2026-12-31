//! Rows of the grid painter as a plan: the head labels, the cells of the rows as texts, the selected row marked, rows below the node
//! dropped, and a grid with no columns still draws its own area.
//!
//! Pattern: Pure rows over the plan (no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, trusted, window, with_text};
use fs_core_engine::{AiMark, Node, SlotName, SlotValue};
use fs_engine_bevy::Paint;

fn labelled(id: u64, label: &str) -> Node {
    with_text(node(id, "cell", (0, 0, 1, 1)), label)
}

fn row(id: u64, cells: &[&str], selected: bool) -> Node {
    let items = cells
        .iter()
        .enumerate()
        .map(|(at, label)| labelled(id * 100 + at as u64, label))
        .collect();
    let mut row = node(id, "row", (0, 0, 1, 1))
        .with_slot(SlotName::parse("cells").unwrap(), SlotValue::List(items));
    if selected {
        row = row.with_slot(SlotName::parse("selected").unwrap(), SlotValue::Flag(true));
    }
    row
}

fn grid(columns: &[&str], rows: Vec<Node>) -> Node {
    let heads = columns
        .iter()
        .enumerate()
        .map(|(at, label)| labelled(10 + at as u64, label))
        .collect();
    node(2, "grid", (0, 30, 200, 70))
        .with_slot(SlotName::parse("columns").unwrap(), SlotValue::List(heads))
        .with_slot(SlotName::parse("rows").unwrap(), SlotValue::List(rows))
}

fn texts(grid: Node) -> Vec<(String, i32, i32, u32)> {
    let plan = plan(&window(vec![grid], trusted(AiMark::Absent))).unwrap();
    plan.items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Text { text, .. } if text != "Tasks" => {
                Some((text.clone(), item.area.x, item.area.y, item.area.width))
            }
            _ => None,
        })
        .collect()
}

#[test]
fn the_head_and_the_cells_are_texts_in_equal_columns() {
    let found = texts(grid(
        &["Name", "Done"],
        vec![row(3, &["Write", "yes"], false)],
    ));
    assert_eq!(
        found,
        [
            ("Name".to_owned(), 0, 30, 100),
            ("Done".to_owned(), 100, 30, 100),
            ("Write".to_owned(), 0, 58, 100),
            ("yes".to_owned(), 100, 58, 100),
        ]
    );
}

#[test]
fn a_selected_row_gets_its_own_fill_and_an_unselected_one_does_not() {
    let fills = |selected| {
        let scene = window(
            vec![grid(&["A"], vec![row(3, &["x"], selected)])],
            trusted(AiMark::Absent),
        );
        plan(&scene)
            .unwrap()
            .items
            .iter()
            .filter(|item| matches!(item.paint, Paint::Fill(_)))
            .count()
    };
    assert_eq!(fills(true), fills(false) + 1);
}

#[test]
fn rows_below_the_node_are_not_drawn() {
    // the node is 70 high and a line is 28: the head and ONE row fit
    let rows = (0..5).map(|n| row(3 + n, &["r"], false)).collect();
    let found = texts(grid(&["A"], rows));
    assert_eq!(found.iter().filter(|t| t.0 == "r").count(), 1);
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
