//! Rows of the field mark of the plan: the caret and the selection are asked for exactly one focused input form field, for none else,
//! and two focused fields give no mark at all (a window has one keyboard focus).
//!
//! Pattern: Pure rows over the plan (no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, trusted, window};
use fs_core_engine::{
    AiMark, DisplayText, Node, NodeId, NodeState, SlotName, SlotValue, StateFlag,
};
use fs_engine_bevy::{FIELD_MARKS_MAX, FieldMark};

fn field(id: u64, y: i32, focused: bool, slots: Vec<(&str, SlotValue)>) -> Node {
    let mut base = node(id, "form-field", (0, y, 200, 80));
    if focused {
        base = base.with_state(NodeState::default().with(StateFlag::Focused));
    }
    slots.into_iter().fold(base, |n, (name, value)| {
        n.with_slot(SlotName::parse(name).unwrap(), value)
    })
}

fn text(value: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(value).unwrap())
}

fn marks(fields: Vec<Node>) -> Vec<FieldMark> {
    plan(&window(fields, trusted(AiMark::Absent)))
        .unwrap()
        .fields
}

#[test]
fn a_focused_input_field_asks_for_one_mark_inside_its_box() {
    let found = marks(vec![field(2, 30, true, vec![("value", text("Ada"))])]);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].node, NodeId::new(2));
    // the value line is the second of 24 pixels, inset by two
    assert_eq!(
        (
            found[0].text_area.x,
            found[0].text_area.y,
            found[0].text_area.width,
            found[0].text_area.height
        ),
        (2, 30 + 24 + 2, 196, 20)
    );
    assert!(!found[0].masked);
}

#[test]
fn an_unfocused_field_and_a_display_field_ask_for_none() {
    assert_eq!(
        marks(vec![field(2, 30, false, vec![("value", text("Ada"))])]),
        Vec::new()
    );
    let display = field(
        2,
        30,
        true,
        vec![("value", text("Ada")), ("display", SlotValue::Flag(true))],
    );
    assert_eq!(marks(vec![display]), Vec::new());
}

#[test]
fn a_secret_field_is_marked_as_masked() {
    let found = marks(vec![field(2, 30, true, vec![("value", SlotValue::Masked)])]);
    assert_eq!(found.len(), 1);
    assert!(found[0].masked);
}

#[test]
fn two_focused_fields_give_no_mark_at_all() {
    let found = marks(vec![
        field(2, 30, true, vec![("value", text("Ada"))]),
        field(3, 130, true, vec![("value", text("Bob"))]),
    ]);
    assert_eq!(found, Vec::new());
    assert_eq!(FIELD_MARKS_MAX, 1);
}

#[test]
fn the_default_caret_has_a_strong_contrast_against_the_input_box() {
    let palette = fs_engine_bevy::Palette::default();
    let luminance = |color: fs_engine_bevy::Rgba| {
        let [r, g, b, _] = color.0;
        (u32::from(r) * 299 + u32::from(g) * 587 + u32::from(b) * 114) / 1000
    };
    let (caret, fill) = (luminance(palette.caret), luminance(palette.input));
    assert!(
        caret.abs_diff(fill) >= 128,
        "caret {caret}, input box {fill}"
    );
}
