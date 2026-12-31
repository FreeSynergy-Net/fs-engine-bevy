//! Rows of the live editing of a `form-field` on a real adapter: typing is one `Edited`, a caret move is one `Selected`, a secret reports
//! no position, a change and a move in one input give the `Edited` alone, and a text the host sets gives no gesture back. These are the
//! three positive rows of this engine plus the echo row.
//!
//! Pattern: Rows against a real renderer (they skip without an adapter, like the render rows).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{draw, engine_or_skip, node, trusted, window};
use fs_core_engine::{
    AiMark, DisplayText, DrawTarget, EngineDraw, Gesture, KeyName, Node, NodeId, NodeState,
    RawInput, Revision, SetText, SlotName, SlotValue, StateFlag,
};

const TARGET: DrawTarget = DrawTarget(1);

fn field(value: SlotValue) -> Node {
    node(2, "form-field", (0, 30, 200, 72))
        .with_state(NodeState::default().with(StateFlag::Focused))
        .with_slot(SlotName::parse("value").unwrap(), value)
}

fn text(value: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(value).unwrap())
}

fn typed(value: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::TextInput(DisplayText::new(value).unwrap()),
    }
}

fn pressed(key: &str) -> RawInput {
    RawInput {
        position: None,
        gesture: Gesture::Key {
            key: KeyName::parse(key).unwrap(),
            repeat: false,
        },
    }
}

fn gestures(engine: &fs_engine_bevy::BevyEngine) -> Vec<Gesture> {
    engine
        .deliver_client(TARGET)
        .into_iter()
        .map(|event| {
            assert_eq!(event.node, NodeId::new(2));
            event.gesture
        })
        .collect()
}

fn drawn(value: SlotValue) -> Option<fs_engine_bevy::BevyEngine> {
    let engine = engine_or_skip()?;
    draw(
        &engine,
        &window(vec![field(value)], trusted(AiMark::Absent)),
    )
    .unwrap();
    Some(engine)
}

#[test]
fn typing_gives_one_edited_with_the_inserted_text_and_the_cursor() {
    let Some(engine) = drawn(text("ab")) else {
        return;
    };
    engine.input(TARGET, typed("c")).unwrap();
    let got = gestures(&engine);
    let [Gesture::Edited(edited)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(edited.base, Revision::first());
    assert_eq!(
        (
            edited.change.range.start(),
            edited.change.range.end(),
            edited.change.inserted.as_str(),
            edited.cursor
        ),
        (2, 2, "c", 3)
    );
}

#[test]
fn a_caret_move_gives_one_selected_and_no_edited() {
    let Some(engine) = drawn(text("ab")) else {
        return;
    };
    engine.input(TARGET, pressed("arrow-left")).unwrap();
    let got = gestures(&engine);
    let [Gesture::Selected(selected)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!((selected.cursor, selected.selection), (1, None));
}

#[test]
fn a_selection_by_the_keyboard_reports_its_range() {
    let Some(engine) = drawn(text("ab")) else {
        return;
    };
    engine.input(TARGET, pressed("ctrl-a")).unwrap();
    let got = gestures(&engine);
    let [Gesture::Selected(selected)] = got.as_slice() else {
        panic!("{got:?}");
    };
    let range = selected.selection.expect("a selection");
    assert_eq!((range.start(), range.end()), (0, 2));
}

#[test]
fn a_secret_field_reports_no_position() {
    let Some(engine) = drawn(SlotValue::Masked) else {
        return;
    };
    engine.input(TARGET, pressed("arrow-left")).unwrap();
    let got = gestures(&engine);
    assert_eq!(got.len(), 0, "{got:?}");
}

#[test]
fn a_change_and_the_move_it_causes_give_the_edited_alone() {
    let Some(engine) = drawn(text("ab")) else {
        return;
    };
    engine.input(TARGET, typed("c")).unwrap();
    let got = gestures(&engine);
    assert!(
        got.iter().all(|g| matches!(g, Gesture::Edited(_))),
        "{got:?}"
    );
    assert_eq!(got.len(), 1);
}

#[test]
fn a_text_the_host_sets_gives_no_gesture_back() {
    let Some(engine) = drawn(text("ab")) else {
        return;
    };
    let set = SetText {
        revision: Revision::first().next(),
        text: "xyz".to_owned(),
        cursor: Some(1),
    };
    engine.set_text(TARGET, NodeId::new(2), set).unwrap();
    let got = gestures(&engine);
    assert_eq!(got.len(), 0, "{got:?}");
    engine.input(TARGET, typed("!")).unwrap();
    let got = gestures(&engine);
    let [Gesture::Edited(edited)] = got.as_slice() else {
        panic!("{got:?}");
    };
    assert_eq!(edited.base, Revision::first().next());
    assert_eq!(edited.change.inserted, "!");
}
