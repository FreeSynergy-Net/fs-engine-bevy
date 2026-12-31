//! The text editors of the render world: one Bevy `EditableText` entity per editable field, edited with Bevy's own systems (the editing
//! of the toolkit is wrapped, never rebuilt). The commands are plain values; the clipboard commands do not exist here (Copy, Cut and Paste are
//! never queued: the compositor owns the clipboard).
//!
//! Pattern: Command (a closed list of edits) applied to a foreign editor, then a Reading of the result.
//!
//! Written with AI help (Claude Sonnet 5.5).

use bevy::prelude::*;
use bevy::text::{EditableText, TextEdit};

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
    world.spawn(EditableText::new(text)).id()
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
