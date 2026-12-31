//! Reading the slots of a node for the painters: one lookup by name, and the three shapes the painters read (a list of nodes, a flag, a
//! text as shown).
//!
//! Pattern: Helper functions (pure reads over a node).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{Node, SlotValue};

/// The value of the slot `name`, when the node has it.
pub(crate) fn slot<'a>(node: &'a Node, name: &str) -> Option<&'a SlotValue> {
    node.slots
        .iter()
        .find(|s| s.name.as_str() == name)
        .map(|s| &s.value)
}

/// The nodes of the list slot `name`; no such slot is an empty list.
pub(crate) fn list_of<'a>(node: &'a Node, name: &str) -> &'a [Node] {
    match slot(node, name) {
        Some(SlotValue::List(items)) => items,
        _ => &[],
    }
}

/// The yes or no of the slot `name`; a missing slot is no.
pub(crate) fn flag_of(node: &Node, name: &str) -> bool {
    matches!(slot(node, name), Some(SlotValue::Flag(true)))
}

/// A text slot as shown: a text, a number, or a secret as four dots (no content, no length).
pub(crate) fn text_of(node: &Node, name: &str) -> Option<String> {
    match slot(node, name) {
        Some(SlotValue::Text(text)) => Some(text.as_str().to_owned()),
        Some(SlotValue::Number(number)) => Some(number.to_string()),
        Some(SlotValue::Masked) => Some("\u{2022}\u{2022}\u{2022}\u{2022}".to_owned()),
        _ => None,
    }
}
