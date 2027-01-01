//! The painter of the block `form-field`, read only: the label on the first line, the value in an input box on the second, the hint on the
//! third when the node is high enough. The node carries the texts `label`, `value` (also a number, or a secret as four dots) and `hint`,
//! and the flag `display` (a key and value row: no input box, only the value). Three more texts come from the kind of the field: `problem` (the
//! refusal: it takes the place of the hint in the color of a problem and the box gets a border of that color), `link` (in the display form the
//! value is drawn as a link: link color and an underline) and `input-hint` (a word for the keyboard of a window: nothing to draw here, the
//! engine host has no keyboard; card in CHECKLIST.md). The node is one area, so the engine splits it into lines
//! of the height `FIELD_LINE`; a node that is too low drops the lines that do not fit.
//!
//! Pattern: Builder (a pure function from a node to the paints it asks for; no GPU, so the rows test it as a plan).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::Node;

use crate::palette::Palette;
use crate::plan::{Area, Paint};
use crate::slots::{flag_of, text_of};

/// The height of one line of a field: label, value and hint each take one.
pub(crate) const FIELD_LINE: u32 = 24;
/// The space between the edge of the input box and its text.
const BOX_INSET: i32 = 2;

/// The wanted paints of a field node: its area, then the label, the input box with the value, the hint.
pub(crate) fn field_paints(node: &Node, area: Area, palette: &Palette) -> Vec<(Area, Paint)> {
    let mut paints = vec![(area, Paint::Fill(palette.area))];
    let display = flag_of(node, "display");
    let line = |index: u32| line_of(area, index);
    let ink = |text: String, color| Paint::Text {
        text,
        color,
        size: palette.text_size,
    };
    let problem = text_of(node, "problem").filter(|text| !text.is_empty());
    let as_link = display && text_of(node, "link").is_some_and(|text| !text.is_empty());
    if let (Some(place), Some(label)) = (line(0), text_of(node, "label")) {
        paints.push((place, ink(label, palette.text)));
    }
    if let Some(place) = line(1) {
        if !display {
            if problem.is_some() {
                paints.push((inset_by(place, BOX_INSET - 1), Paint::Fill(palette.problem)));
            }
            paints.push((inset(place), Paint::Fill(palette.input)));
        }
        if let Some(value) = text_of(node, "value") {
            let color = if as_link { palette.link } else { palette.text };
            paints.push((inset(place), ink(value, color)));
        }
        if as_link {
            let inner = inset(place);
            paints.push((
                Area {
                    y: inner
                        .y
                        .saturating_add(i32::try_from(inner.height).unwrap_or(0))
                        .saturating_sub(1),
                    height: 1,
                    ..inner
                },
                Paint::Fill(palette.link),
            ));
        }
    }
    if let Some(place) = line(2) {
        match (problem, text_of(node, "hint")) {
            (Some(problem), _) => paints.push((place, ink(problem, palette.problem))),
            (None, Some(hint)) => paints.push((place, ink(hint, palette.text))),
            (None, None) => {}
        }
    }
    paints
}

/// The area of line `index` of a field node (a node that is too low has no such line).
fn line_of(area: Area, index: u32) -> Option<Area> {
    let offset = index.checked_mul(FIELD_LINE)?;
    (offset + FIELD_LINE <= area.height).then(|| Area {
        x: area.x,
        y: area
            .y
            .saturating_add(i32::try_from(offset).unwrap_or(i32::MAX)),
        width: area.width,
        height: FIELD_LINE,
    })
}

/// The area of the value text of an input form field (not the display form): the inside of the input box on the second line; `None` for the
/// display form and for a node that is too low. The caret and the selection of the focused field are placed in it.
pub(crate) fn value_area(node: &Node, area: Area) -> Option<Area> {
    if flag_of(node, "display") {
        return None;
    }
    line_of(area, 1).map(inset)
}

/// The input box inside a line.
fn inset(line: Area) -> Area {
    inset_by(line, BOX_INSET)
}

/// A line made smaller by `by` pixels on every side.
fn inset_by(line: Area, by: i32) -> Area {
    let both = u32::try_from(by).unwrap_or(0) * 2;
    Area {
        x: line.x.saturating_add(by),
        y: line.y.saturating_add(by),
        width: line.width.saturating_sub(both),
        height: line.height.saturating_sub(both),
    }
}
