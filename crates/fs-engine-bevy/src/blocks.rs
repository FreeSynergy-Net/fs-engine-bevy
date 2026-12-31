//! The block table: which block names the engine draws and how. The names are data; the engine draws three kinds.
//!
//! Pattern: Registry (a named table; the default is data the host can replace).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::{BlockName, SceneCode, SceneRefusal, refuse};

/// How a block is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlockKind {
    /// A filled area; its first text slot is drawn inside it.
    Area,
    /// A text without an area.
    Text,
    /// A picture (or a placeholder tile while the picture is unknown).
    Picture,
    /// Rows and columns read only: a head of labels and the cells of the rows (`grid`, `table`).
    Grid,
    /// A form row read only: label, value in an input box, hint (`form-field`).
    Field,
}

/// The block names the engine draws, with their kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BlockTable {
    entries: Vec<(BlockName, BlockKind)>,
}

/// The default entries: a first set of common block names (the engine registry will say the real list).
const DEFAULT_BLOCKS: [(&str, BlockKind); 14] = [
    ("window", BlockKind::Area),
    ("panel", BlockKind::Area),
    ("list", BlockKind::Area),
    ("row", BlockKind::Area),
    ("button", BlockKind::Area),
    ("toolbar", BlockKind::Area),
    ("label", BlockKind::Text),
    ("heading", BlockKind::Text),
    ("text", BlockKind::Text),
    ("grid", BlockKind::Grid),
    ("table", BlockKind::Grid),
    ("form-field", BlockKind::Field),
    ("image", BlockKind::Picture),
    ("avatar", BlockKind::Picture),
];

impl BlockTable {
    /// A table from entries.
    #[must_use]
    pub fn new(entries: Vec<(BlockName, BlockKind)>) -> Self {
        Self { entries }
    }

    /// The names of the table, in order.
    #[must_use]
    pub fn names(&self) -> Vec<BlockName> {
        self.entries.iter().map(|(name, _)| name.clone()).collect()
    }

    /// How a block is drawn.
    ///
    /// # Errors
    /// `block-unsupported` (with `block`) when the table does not list the name.
    pub fn kind_of(&self, block: &BlockName) -> Result<BlockKind, SceneRefusal> {
        self.entries
            .iter()
            .find(|(name, _)| name == block)
            .map(|(_, kind)| *kind)
            .ok_or_else(|| refuse(SceneCode::BlockUnsupported).with_text("block", block.as_str()))
    }
}

impl Default for BlockTable {
    fn default() -> Self {
        let entries = DEFAULT_BLOCKS
            .iter()
            .filter_map(|(name, kind)| BlockName::parse(name).ok().map(|n| (n, *kind)))
            .collect();
        Self { entries }
    }
}
