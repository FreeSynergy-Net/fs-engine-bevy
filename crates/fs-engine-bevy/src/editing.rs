//! The engine side of live editing: for every editable field the last text, cursor and selection the render world reported, and the
//! contract's `EditQueue` that counts the steps. A person's input becomes a command for the editor of the render world; what the editor
//! holds afterwards becomes one `Edited` per change (text before and after, joined by common prefix and suffix) or, when only the cursor
//! or the selection moved, one `Selected` (built by `EditQueue::selected`: none for a secret). A text the host set replaces the editor
//! text and sends nothing back.
//!
//! Pattern: Mediator between the engine's events and the editors of the render thread.
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use fs_core_engine::{
    ByteRange, DrawTarget, EditQueue, Gesture, KeyName, NodeId, Revision, SetText, TextChange,
};

use crate::events::FieldInfo;
use crate::field_editor::{FieldCommand, FieldReading};
use crate::worker::Worker;

struct Synced {
    text: String,
    cursor: usize,
    selection: Option<(usize, usize)>,
    queue: EditQueue,
}

/// The slot of one field: its own lock around the synced state.
type FieldSlot = Arc<Mutex<Synced>>;

/// The editing state of all fields of an engine.
#[derive(Default)]
pub(crate) struct Editing {
    fields: Mutex<HashMap<(u64, u64), FieldSlot>>,
}

fn key_of(target: DrawTarget, node: NodeId) -> (u64, u64) {
    (target.0, node.value())
}

/// The change that turns `old` into `new`: the common prefix and the common suffix stay, the middle is replaced.
pub(crate) fn change_between(old: &str, new: &str) -> Option<(usize, usize, String)> {
    if old == new {
        return None;
    }
    let mut start = old
        .bytes()
        .zip(new.bytes())
        .take_while(|(a, b)| a == b)
        .count();
    while !(old.is_char_boundary(start) && new.is_char_boundary(start)) {
        start -= 1;
    }
    let max_tail = old.len().min(new.len()) - start;
    let mut tail = old
        .bytes()
        .rev()
        .zip(new.bytes().rev())
        .take(max_tail)
        .take_while(|(a, b)| a == b)
        .count();
    while !(old.is_char_boundary(old.len() - tail) && new.is_char_boundary(new.len() - tail)) {
        tail -= 1;
    }
    Some((
        start,
        old.len() - tail,
        new[start..new.len() - tail].to_owned(),
    ))
}

fn range_of(selection: Option<(usize, usize)>) -> Option<ByteRange> {
    selection.and_then(|(start, end)| ByteRange::new(start, end).ok())
}

impl Editing {
    /// The state of one field (made with `make` when it is new): the map is locked only for this lookup, so one field never waits for
    /// the round trip of another.
    fn slot(&self, key: (u64, u64), make: impl FnOnce() -> Synced) -> Option<FieldSlot> {
        let mut fields = self.fields.lock().ok()?;
        Some(Arc::clone(
            fields
                .entry(key)
                .or_insert_with(|| Arc::new(Mutex::new(make()))),
        ))
    }

    /// Applies the command of a person's input to the field `node` of `target`; answers the gestures it made (empty when nothing changed,
    /// when the editor is gone, or when the text would pass the limit: then the editor goes back to the text before).
    pub(crate) fn command(
        &self,
        worker: &Worker,
        target: DrawTarget,
        node: NodeId,
        info: &FieldInfo,
        command: FieldCommand,
    ) -> Vec<Gesture> {
        let key = key_of(target, node);
        let Some(slot) = self.slot(key, || Synced {
            text: info.initial.clone(),
            cursor: info.initial.len(),
            selection: None,
            queue: EditQueue::new(Revision::first()),
        }) else {
            return Vec::new();
        };
        let Ok(mut guard) = slot.lock() else {
            return Vec::new();
        };
        let synced = &mut *guard;
        let Ok(Some(reading)) = worker.edit_field(key, &info.initial, None, vec![command]) else {
            return Vec::new();
        };
        // An edit past `max-bytes` is refused: the editor gets the last text back with the cursor, and a selection that was there is dropped
        // (the host is told nothing, as for every refused change).
        if reading.text.len() > info.max_bytes {
            let _ = worker.edit_field(
                key,
                &info.initial,
                Some((&synced.text, Some(synced.cursor))),
                Vec::new(),
            );
            return Vec::new();
        }
        let gestures = report(synced, &reading, info.masked);
        synced.text = reading.text;
        synced.cursor = reading.cursor;
        synced.selection = reading.selection;
        gestures
    }

    /// The host set a text: the editor takes it, the steps start again from its revision, nothing goes back.
    pub(crate) fn set_text(
        &self,
        worker: &Worker,
        target: DrawTarget,
        node: NodeId,
        info: &FieldInfo,
        set: &SetText,
    ) {
        let key = key_of(target, node);
        let Some(slot) = self.slot(key, || Synced {
            text: info.initial.clone(),
            cursor: info.initial.len(),
            selection: None,
            queue: EditQueue::new(Revision::first()),
        }) else {
            return;
        };
        let Ok(mut synced) = slot.lock() else {
            return;
        };
        let Ok(Some(reading)) = worker.edit_field(
            key,
            &info.initial,
            Some((&set.text, set.cursor)),
            Vec::new(),
        ) else {
            return;
        };
        *synced = Synced {
            text: reading.text,
            cursor: reading.cursor,
            selection: reading.selection,
            queue: EditQueue::new(set.revision),
        };
    }

    /// The window is gone: the editors of its fields are dropped in both threads.
    pub(crate) fn forget(&self, worker: &Worker, target: DrawTarget) {
        if let Ok(mut fields) = self.fields.lock() {
            let keys: Vec<(u64, u64)> = fields
                .keys()
                .filter(|(window, _)| *window == target.0)
                .copied()
                .collect();
            for key in &keys {
                fields.remove(key);
            }
            worker.forget_fields(keys);
        }
        worker.forget_target(target.0);
    }
}

/// The gestures for what the editor holds now, against what was reported before.
fn report(synced: &mut Synced, reading: &FieldReading, masked: bool) -> Vec<Gesture> {
    if let Some((start, end, inserted)) = change_between(&synced.text, &reading.text) {
        let made = ByteRange::new(start, end)
            .ok()
            .and_then(|range| TextChange::new(range, &inserted).ok());
        let Some(change) = made else {
            return Vec::new();
        };
        synced.queue.push(change);
        return synced
            .queue
            .take(reading.cursor, range_of(reading.selection))
            .into_iter()
            .map(Gesture::Edited)
            .collect();
    }
    if (reading.cursor, reading.selection) == (synced.cursor, synced.selection) {
        return Vec::new();
    }
    synced
        .queue
        .selected(masked, reading.cursor, range_of(reading.selection))
        .map(Gesture::Selected)
        .into_iter()
        .collect()
}

/// The command a gesture asks of a field, if it asks one. Typed text is text; a key is a word of the key spelling (`backspace`,
/// `arrow-left`, `shift-arrow-left`, `home`, `end`, `ctrl-a`).
pub(crate) fn command_for(gesture: &Gesture) -> Option<FieldCommand> {
    match gesture {
        Gesture::TextInput(text) => Some(FieldCommand::Insert(text.as_str().to_owned())),
        Gesture::Key { key, .. } => key_command(key),
        _ => None,
    }
}

fn key_command(key: &KeyName) -> Option<FieldCommand> {
    Some(match key.as_str() {
        "backspace" => FieldCommand::Backspace,
        "delete" => FieldCommand::Delete,
        "arrow-left" => FieldCommand::Left { extend: false },
        "arrow-right" => FieldCommand::Right { extend: false },
        "shift-arrow-left" => FieldCommand::Left { extend: true },
        "shift-arrow-right" => FieldCommand::Right { extend: true },
        "home" => FieldCommand::Start { extend: false },
        "end" => FieldCommand::End { extend: false },
        "shift-home" => FieldCommand::Start { extend: true },
        "shift-end" => FieldCommand::End { extend: true },
        "ctrl-a" => FieldCommand::SelectAll,
        _ => return None,
    })
}
