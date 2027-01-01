//! Rows of the caret of the focused input field on a software adapter: it is drawn after the value text inside the input box, at the
//! start of an empty value, not at all in an unfocused field, and after the last dot of a secret. They return early with a printed
//! reason when no adapter can be created (and on Windows, card 23).
//!
//! Pattern: Rows against a real renderer (the caret color is a color no other part of the field has).
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use std::sync::Arc;

use common::{draw, node, trusted, window};
use fs_core_engine::{
    AiMark, DisplayText, DrawTarget, EngineDraw, Node, NodeState, SlotName, SlotValue, StateFlag,
};
use fs_engine_bevy::{AdapterChoice, BevyEngine, EngineSettings, NoPictures, Palette, Rgba};

const RED: [u8; 4] = [0xff, 0x00, 0x00, 0xff];

fn engine() -> Option<BevyEngine> {
    if cfg!(windows) {
        println!("SKIPPED: the software adapter of Windows draws only the clear colour (card 23)");
        return None;
    }
    let palette = Palette {
        caret: Rgba(RED),
        ..Palette::default()
    };
    let settings = EngineSettings {
        adapter: AdapterChoice::Software,
        palette,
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

fn field(focused: bool, value: SlotValue) -> Node {
    let mut base =
        node(2, "form-field", (0, 0, 200, 80)).with_slot(SlotName::parse("value").unwrap(), value);
    if focused {
        base = base.with_state(NodeState::default().with(StateFlag::Focused));
    }
    base
}

fn text(value: &str) -> SlotValue {
    SlotValue::Text(DisplayText::new(value).unwrap())
}

/// The columns (x) of the caret color on the value line of a frame.
fn caret_columns_of(frame: &fs_core_engine::Frame) -> Vec<u32> {
    let mut reader = png::Decoder::new(std::io::Cursor::new(frame.bytes.clone()))
        .read_info()
        .unwrap();
    let mut buffer = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buffer).unwrap();
    let mut columns = Vec::new();
    for y in 26..46 {
        for x in 0..info.width {
            let at = ((y * info.width + x) * 4) as usize;
            if buffer[at..at + 4] == RED && !columns.contains(&x) {
                columns.push(x);
            }
        }
    }
    columns.sort_unstable();
    columns
}

/// The same for a scene with one field, on a fresh engine; `None` without an adapter.
fn caret_columns(field: Node) -> Option<Vec<u32>> {
    let engine = engine()?;
    let frame = draw(&engine, &window(vec![field], trusted(AiMark::Absent))).unwrap();
    Some(caret_columns_of(&frame))
}

#[test]
fn the_caret_is_at_least_two_pixels_wide_inside_the_input_box() {
    let Some(columns) = caret_columns(field(true, text("Ada"))) else {
        return;
    };
    assert!(columns.len() >= 2, "the caret is too thin: {columns:?}");
    assert!(
        columns[0] >= 6,
        "the caret starts left of the text: {columns:?}"
    );
    assert!(
        *columns.last().unwrap() < 198,
        "the caret leaves the box: {columns:?}"
    );
}

#[test]
fn the_caret_of_a_longer_value_is_further_right() {
    let (Some(short), Some(long)) = (
        caret_columns(field(true, text("Ada"))),
        caret_columns(field(true, text("Ada Lovelace"))),
    ) else {
        return;
    };
    assert!(long[0] > short[0], "short {short:?}, long {long:?}");
}

#[test]
fn the_caret_of_an_empty_value_is_at_the_start() {
    let Some(columns) = caret_columns(field(true, text(""))) else {
        return;
    };
    assert_ne!(columns, Vec::<u32>::new());
    assert!(columns[0] <= 8, "{columns:?}");
}

#[test]
fn an_unfocused_field_has_no_caret() {
    let Some(columns) = caret_columns(field(false, text("Ada"))) else {
        return;
    };
    assert_eq!(columns, Vec::<u32>::new());
}

#[test]
fn a_secret_has_its_caret_after_the_last_dot_whatever_its_length() {
    let (Some(secret), Some(plain)) = (
        caret_columns(field(true, SlotValue::Masked)),
        caret_columns(field(true, text("\u{2022}\u{2022}\u{2022}\u{2022}"))),
    ) else {
        return;
    };
    assert_ne!(secret, Vec::<u32>::new());
    assert_eq!(
        secret, plain,
        "the secret and four dots show the caret at the same place"
    );
}

#[test]
fn a_forgotten_window_draws_its_caret_again_from_a_fresh_editor() {
    let Some(engine) = engine() else {
        return;
    };
    let scene = window(vec![field(true, text("Ada"))], trusted(AiMark::Absent));
    let columns = |frame: fs_core_engine::Frame| caret_columns_of(&frame);
    let first = columns(draw(&engine, &scene).unwrap());
    engine.forget(DrawTarget(1));
    let again = columns(draw(&engine, &scene).unwrap());
    assert_ne!(first, Vec::<u32>::new());
    assert_eq!(
        first, again,
        "a fresh editor places the caret at the same place"
    );
}
