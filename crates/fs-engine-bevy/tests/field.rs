//! Rows of the form field painter as a plan: the label on the first line, the value in an input box on the second, the hint on the third,
//! a secret as four dots, a display row without a box, and a node that is too low drops the lines that do not fit.
//!
//! Pattern: Pure rows over the plan (no GPU).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{node, plan, trusted, window};
use fs_core_engine::{AiMark, DisplayText, Node, SlotName, SlotValue};
use fs_engine_bevy::Paint;

fn text(name: &str, value: &str) -> (SlotName, SlotValue) {
    (
        SlotName::parse(name).unwrap(),
        SlotValue::Text(DisplayText::new(value).unwrap()),
    )
}

fn field(height: u32, slots: Vec<(SlotName, SlotValue)>) -> Node {
    slots.into_iter().fold(
        node(2, "form-field", (0, 30, 200, height)),
        |n, (name, value)| n.with_slot(name, value),
    )
}

fn texts(field: Node) -> Vec<(String, i32)> {
    plan(&window(vec![field], trusted(AiMark::Absent)))
        .unwrap()
        .items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Text { text, .. } if text != "Tasks" => Some((text.clone(), item.area.y)),
            _ => None,
        })
        .collect()
}

fn fills(field: Node) -> usize {
    plan(&window(vec![field], trusted(AiMark::Absent)))
        .unwrap()
        .items
        .iter()
        .filter(|item| matches!(item.paint, Paint::Fill(_)))
        .count()
}

#[test]
fn label_value_and_hint_sit_on_three_lines() {
    let found = texts(field(
        80,
        vec![
            text("label", "Name"),
            text("value", "Ada"),
            text("hint", "full name"),
        ],
    ));
    // the value sits two pixels inside its line (the input box inset)
    assert_eq!(
        found,
        [
            ("Name".to_owned(), 30),
            ("Ada".to_owned(), 56),
            ("full name".to_owned(), 78),
        ]
    );
}

#[test]
fn a_secret_value_is_four_dots_and_the_hint_is_dropped_when_the_node_is_too_low() {
    let secret = node(2, "form-field", (0, 30, 200, 50))
        .with_slot(
            SlotName::parse("label").unwrap(),
            SlotValue::Text(DisplayText::new("Key").unwrap()),
        )
        .with_slot(SlotName::parse("value").unwrap(), SlotValue::Masked)
        .with_slot(
            SlotName::parse("hint").unwrap(),
            SlotValue::Text(DisplayText::new("never shown").unwrap()),
        );
    let found = texts(secret);
    let shown: Vec<&str> = found.iter().map(|(text, _)| text.as_str()).collect();
    assert_eq!(shown, ["Key", "\u{2022}\u{2022}\u{2022}\u{2022}"]);
}

#[test]
fn a_display_row_has_no_input_box() {
    let plain = fills(field(80, vec![text("label", "Name"), text("value", "Ada")]));
    let display = fills(field(
        80,
        vec![
            text("label", "Name"),
            text("value", "Ada"),
            (SlotName::parse("display").unwrap(), SlotValue::Flag(true)),
        ],
    ));
    assert_eq!(plain, display + 1);
}

fn text_colors(field: Node) -> Vec<(String, fs_engine_bevy::Rgba)> {
    plan(&window(vec![field], trusted(AiMark::Absent)))
        .unwrap()
        .items
        .iter()
        .filter_map(|item| match &item.paint {
            Paint::Text { text, color, .. } if text != "Tasks" => Some((text.clone(), *color)),
            _ => None,
        })
        .collect()
}

#[test]
fn a_problem_takes_the_place_of_the_hint_in_its_color_and_the_box_gets_a_border() {
    let palette = fs_engine_bevy::Palette::default();
    let slots = |with_problem: bool| {
        let mut slots = vec![
            text("label", "Mail"),
            text("value", "ab"),
            text("hint", "an address"),
        ];
        if with_problem {
            slots.push(text("problem", "a mail address needs an at sign"));
        }
        slots
    };
    let plain = fills(field(72, slots(false)));
    assert_eq!(fills(field(72, slots(true))), plain + 1);
    let colors = text_colors(field(72, slots(true)));
    assert!(
        colors
            .iter()
            .any(|(t, c)| t == "a mail address needs an at sign" && *c == palette.problem),
        "{colors:?}"
    );
    assert!(colors.iter().all(|(t, _)| t != "an address"), "{colors:?}");
}

#[test]
fn an_empty_problem_is_no_problem() {
    let slots = vec![
        text("value", "ab"),
        text("hint", "an address"),
        text("problem", ""),
    ];
    let colors = text_colors(field(72, slots));
    assert!(colors.iter().any(|(t, _)| t == "an address"), "{colors:?}");
}

#[test]
fn a_display_value_with_a_link_is_drawn_in_the_link_color_with_an_underline() {
    let palette = fs_engine_bevy::Palette::default();
    let display = |with_link: bool| {
        let mut slots = vec![
            text("label", "Mail"),
            text("value", "ab@example.org"),
            (SlotName::parse("display").unwrap(), SlotValue::Flag(true)),
        ];
        if with_link {
            slots.push(text("link", "mailto:ab@example.org"));
        }
        slots
    };
    let plain = fills(field(72, display(false)));
    assert_eq!(fills(field(72, display(true))), plain + 1);
    let colors = text_colors(field(72, display(true)));
    assert!(
        colors
            .iter()
            .any(|(t, c)| t == "ab@example.org" && *c == palette.link),
        "{colors:?}"
    );
}

#[test]
fn a_link_in_an_input_field_is_ignored_and_an_input_hint_draws_nothing() {
    let base = vec![text("value", "ab")];
    let mut more = base.clone();
    more.push(text("link", "mailto:ab"));
    more.push(text("input-hint", "email"));
    assert_eq!(fills(field(72, more)), fills(field(72, base)));
}
