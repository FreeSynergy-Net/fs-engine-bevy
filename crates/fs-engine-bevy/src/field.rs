//! The painter of the block `form-field`, read only: the label on the first line, the value in an input box on the second, the hint on the
//! third when the node is high enough. The node carries the texts `label`, `value` (also a number, or a secret as four dots) and `hint`,
//! and the flag `display` (a key and value row: no input box, only the value). The node is one area, so the engine splits it into lines
//! of the height `FIELD_LINE`; a node that is too low drops the lines that do not fit.
//!
//! Pattern: Builder (a pure function from a node to the paints it asks for; no GPU, so the rows test it as a plan).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

use crate::palette::Palette;
use crate::plan::{Area, Paint};

/// The height of one line of a field: label, value and hint each take one.
pub(crate) const FIELD_LINE: u32 = 24;
/// The space between the edge of the input box and its text.
const BOX_INSET: i32 = 2;

/// The wanted paints of a field node: its area, then the label, the input box with the value, the hint.
pub(crate) fn field_paints(node: &Node, area: Area, palette: &Palette) -> Vec<(Area, Paint)> {
    let mut paints = vec![(area, Paint::Fill(palette.area))];
    let display = matches!(slot(node, "display"), Some(SlotValue::Flag(true)));
    let line = |index: u32| -> Option<Area> {
        let offset = index.checked_mul(FIELD_LINE)?;
        (offset + FIELD_LINE <= area.height).then(|| Area {
            x: area.x,
            y: area
                .y
                .saturating_add(i32::try_from(offset).unwrap_or(i32::MAX)),
            width: area.width,
            height: FIELD_LINE,
        })
    };
    let ink = |text: String| Paint::Text {
        text,
        color: palette.text,
        size: palette.text_size,
    };
    if let (Some(place), Some(label)) = (line(0), text_of(node, "label")) {
        paints.push((place, ink(label)));
    }
    if let Some(place) = line(1) {
        if !display {
            paints.push((inset(place), Paint::Fill(palette.input)));
        }
        if let Some(value) = text_of(node, "value") {
            paints.push((inset(place), ink(value)));
        }
    }
    if let (Some(place), Some(hint)) = (line(2), text_of(node, "hint")) {
        paints.push((place, ink(hint)));
    }
    paints
}

/// The input box inside a line.
fn inset(line: Area) -> Area {
    let by = u32::try_from(BOX_INSET).unwrap_or(0) * 2;
    Area {
        x: line.x.saturating_add(BOX_INSET),
        y: line.y.saturating_add(BOX_INSET),
        width: line.width.saturating_sub(by),
        height: line.height.saturating_sub(by),
    }
}

fn slot<'a>(node: &'a Node, name: &str) -> Option<&'a SlotValue> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == name)
        .map(|s| &s.value)
}

/// A text slot as shown: a text, a number, or a secret as four dots (no content, no length).
fn text_of(node: &Node, name: &str) -> Option<String> {
    match slot(node, name) {
        Some(SlotValue::Text(text)) => Some(text.as_str().to_owned()),
        Some(SlotValue::Number(number)) => Some(number.to_string()),
        Some(SlotValue::Masked) => Some("\u{2022}\u{2022}\u{2022}\u{2022}".to_owned()),
        _ => None,
    }
}
