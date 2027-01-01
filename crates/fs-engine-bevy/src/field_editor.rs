//! The text editors of the render world: one Bevy `EditableText` entity per editable field, edited with Bevy's own systems (the editing
//! of the toolkit is wrapped, never rebuilt). The commands are plain values; the clipboard commands do not exist here (Copy, Cut and Paste are
//! never queued: the compositor owns the clipboard).
//!
//! Pattern: Command (a closed list of edits) applied to a foreign editor, then a Reading of the result.
//!
//! Written with AI help (Claude Sonnet 5.5).

use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};
use parley::StyleProperty;

use crate::plan::SELECTION_RECTS_MAX;

/// The text size the editors lay out with: the text size of the default palette (the drawn value text uses the same size; a host with
/// another palette size is a card in CHECKLIST.md).
pub(crate) const EDITOR_TEXT_SIZE: f32 = 14.0;
/// The width of the caret rectangle in pixels.
pub(crate) const CARET_WIDTH: f32 = 2.0;

/// One edit of the person on a field. Every move can extend the selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldCommand {
    /// Typed text at the cursor (replaces the selection).
    Insert(String),
    /// The character before the cursor goes (the selection goes, when there is one).
    Backspace,
    /// The character after the cursor goes (the selection goes, when there is one).
    Delete,
    /// The cursor one character to the left.
    Left {
        /// Extend the selection.
        extend: bool,
    },
    /// The cursor one character to the right.
    Right {
        /// Extend the selection.
        extend: bool,
    },
    /// The cursor to the start of the text.
    Start {
        /// Extend the selection.
        extend: bool,
    },
    /// The cursor to the end of the text.
    End {
        /// Extend the selection.
        extend: bool,
    },
    /// The whole text is selected.
    SelectAll,
}

impl FieldCommand {
    fn edit(&self) -> TextEdit {
        match self {
            Self::Insert(text) => TextEdit::Insert(text.as_str().into()),
            Self::Backspace => TextEdit::Backspace,
            Self::Delete => TextEdit::Delete,
            Self::Left { extend } => TextEdit::Left(*extend),
            Self::Right { extend } => TextEdit::Right(*extend),
            Self::Start { extend } => TextEdit::TextStart(*extend),
            Self::End { extend } => TextEdit::TextEnd(*extend),
            Self::SelectAll => TextEdit::SelectAll,
        }
    }
}

/// What the editor holds after the edits: the text, the cursor and the selection (byte offsets on character boundaries).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldReading {
    /// The text.
    pub text: String,
    /// The cursor (the focus end of the selection).
    pub cursor: usize,
    /// The selected range `(start, end)`, `None` when the selection is empty.
    pub selection: Option<(usize, usize)>,
}

/// Spawns the editor of a field with its text, the cursor at the end.
pub(crate) fn spawn_editor(world: &mut World, text: &str) -> Entity {
    let mut editable = EditableText::new(text);
    editable
        .editor
        .edit_styles()
        .insert(StyleProperty::FontSize(EDITOR_TEXT_SIZE));
    world.spawn(editable).id()
}

/// A rectangle inside the laid out value text: the origin is the top-left corner of the text line, the unit is the pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct TextRect {
    pub(crate) x0: f32,
    pub(crate) y0: f32,
    pub(crate) x1: f32,
    pub(crate) y1: f32,
}

/// The caret and the selection rectangles of an editor (already laid out by a frame): `None` when the entity is gone or has no caret.
#[allow(clippy::cast_possible_truncation)] // pixel values are far below the range of f32
pub(crate) fn geometry(world: &World, entity: Entity) -> Option<(TextRect, Vec<TextRect>)> {
    let editable = world.get::<EditableText>(entity)?;
    let rect = |b: parley::BoundingBox| TextRect {
        x0: b.x0 as f32,
        y0: b.y0 as f32,
        x1: b.x1 as f32,
        y1: b.y1 as f32,
    };
    let caret = rect(editable.editor.cursor_geometry(CARET_WIDTH)?);
    let selection = editable
        .editor
        .selection_geometry()
        .into_iter()
        .take(SELECTION_RECTS_MAX)
        .map(|(bounds, _)| rect(bounds))
        .collect();
    Some((caret, selection))
}

/// Replaces the text of an editor (the host set a text): the cursor goes to the end, or to `cursor` when it is given.
pub(crate) fn replace_text(world: &mut World, entity: Entity, text: &str, cursor: Option<usize>) {
    let Some(mut editable) = world.get_mut::<EditableText>(entity) else {
        return;
    };
    editable.clear();
    editable.editor.set_text(text);
    editable.queue_edit(TextEdit::TextEnd(false));
    if let Some(at) = cursor.filter(|at| *at <= text.len() && text.is_char_boundary(*at)) {
        editable.queue_edit(TextEdit::TextStart(false));
        for _ in text[..at].chars() {
            editable.queue_edit(TextEdit::Right(false));
        }
    }
}

/// Queues the edits on an editor; the next frame applies them.
pub(crate) fn queue_edits(world: &mut World, entity: Entity, commands: &[FieldCommand]) {
    if let Some(mut editable) = world.get_mut::<EditableText>(entity) {
        for command in commands {
            editable.queue_edit(command.edit());
        }
    }
}

/// Reads the editor; `None` when the entity is gone.
pub(crate) fn read(world: &World, entity: Entity) -> Option<FieldReading> {
    let editable = world.get::<EditableText>(entity)?;
    let selection = editable.editor.raw_selection();
    let range = selection.text_range();
    Some(FieldReading {
        text: editable.value().to_string(),
        cursor: selection.focus().index(),
        selection: (range.start != range.end).then_some((range.start, range.end)),
    })
}
