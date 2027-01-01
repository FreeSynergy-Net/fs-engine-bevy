//! Rows of the selection highlight of the focused input field on a software adapter: nothing is highlighted before a selection, select all
//! highlights the value text, the text stays readable on it (the highlight is drawn BELOW the text), and a secret never shows a highlight.
//! They return early with a printed reason when no adapter can be created (and on Windows, card 23).
//!
//! Pattern: Rows against a real renderer (the highlight color is a color no other part of the field has).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::Arc;

use common::{draw, node, trusted, window};
use fs_core_engine::{
    AiMark, DisplayText, DrawTarget, Gesture, KeyName, Node, NodeState, RawInput, SlotName,
    SlotValue, StateFlag,
};
use fs_engine_bevy::{AdapterChoice, BevyEngine, EngineSettings, NoPictures, Palette, Rgba};

const LIME: [u8; 4] = [0x00, 0xff, 0x00, 0xff];
const TARGET: DrawTarget = DrawTarget(1);

fn engine() -> Option<BevyEngine> {
    if cfg!(windows) {
        println!("SKIPPED: the software adapter of Windows draws only the clear colour (card 23)");
        return None;
    }
    let settings = EngineSettings {
        adapter: AdapterChoice::Software,
        palette: Palette {
            selection: Rgba(LIME),
            ..Palette::default()
        },
        ..EngineSettings::default()
    };
    match BevyEngine::start(settings, Arc::new(NoPictures)) {
        Ok(engine) => Some(engine),
        Err(unavailable) => {
            println!("SKIPPED: no graphics adapter: {}", unavailable.reason);
            None
        }
    }
}

fn field(value: SlotValue) -> Node {
    node(2, "form-field", (0, 0, 200, 80))
        .with_state(NodeState::default().with(StateFlag::Focused))
        .with_slot(SlotName::parse("value").unwrap(), value)
}

fn select_all(engine: &BevyEngine) {
    let input = RawInput {
        position: None,
        gesture: Gesture::Key {
            key: KeyName::parse("ctrl-a").unwrap(),
            repeat: false,
        },
    };
    let _ = engine.input(TARGET, input);
}

/// The pixels of the value line of a frame: `(lime columns, columns with the text color)`.
fn columns(frame: &fs_core_engine::Frame) -> (Vec<u32>, Vec<u32>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(frame.bytes.clone()))
        .read_info()
        .unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    let ink = Palette::default().text.0;
    let (mut lime, mut text) = (Vec::new(), Vec::new());
    for y in 26..46 {
        for x in 0..info.width {
            let at = ((y * info.width + x) * 4) as usize;
            let pixel = buffer[at..at + 4].to_vec();
            if pixel == LIME && !lime.contains(&x) {
                lime.push(x);
            } else if pixel == ink && !text.contains(&x) {
                text.push(x);
            }
        }
    }
    (lime, text)
}

fn draw_field(engine: &BevyEngine, value: SlotValue) -> fs_core_engine::Frame {
    draw(engine, &window(vec![field(value)], trusted(AiMark::Absent))).unwrap()
}

fn text(value: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(value).unwrap())
}

#[test]
fn nothing_is_highlighted_before_a_selection() {
    let Some(engine) = engine() else {
        return;
    };
    let (lime, _) = columns(&draw_field(&engine, text("Ada Lovelace")));
    assert!(lime.is_empty(), "{lime:?}");
}

#[test]
fn select_all_highlights_the_value_text_and_the_text_stays_readable() {
    let Some(engine) = engine() else {
        return;
    };
    draw_field(&engine, text("Ada Lovelace"));
    select_all(&engine);
    let (lime, ink) = columns(&draw_field(&engine, text("Ada Lovelace")));
    assert!(lime.len() >= 20, "the highlight is too narrow: {lime:?}");
    assert!(lime[0] >= 6 && *lime.last().unwrap() < 198, "{lime:?}");
    // the text is drawn above the highlight: text pixels exist inside the highlighted columns
    assert!(
        ink.iter()
            .any(|x| *x >= lime[0] && *x <= *lime.last().unwrap()),
        "the text is hidden by the highlight: text {ink:?}, highlight {lime:?}"
    );
}

#[test]
fn a_secret_never_shows_a_highlight() {
    let Some(engine) = engine() else {
        return;
    };
    draw_field(&engine, SlotValue::Masked);
    select_all(&engine);
    let (lime, _) = columns(&draw_field(&engine, SlotValue::Masked));
    assert!(lime.is_empty(), "{lime:?}");
}
