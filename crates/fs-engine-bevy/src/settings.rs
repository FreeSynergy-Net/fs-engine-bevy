//! The settings of the engine: which adapter, how it is limited and what it draws with. All data; the defaults are changeable.
//!
//! Pattern: Value object (settings read once at start).
//!
//! Written with AI help (Claude Sonnet 5.5).

use crate::blocks::BlockTable;
use crate::limits::EngineLimits;
use crate::palette::Palette;

/// Which graphics adapter renders.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum AdapterChoice {
    /// The best adapter wgpu finds (a real GPU when there is one).
    #[default]
    Automatic,
    /// Only a software adapter (llvmpipe through Mesa Vulkan): the same pixels on every machine, for golden rows and CI.
    Software,
    /// The adapter whose name contains this text (case ignored).
    Named(String),
}

/// What an engine is started with.
#[derive(Clone, Debug, Default)]
pub struct EngineSettings {
    /// The adapter.
    pub adapter: AdapterChoice,
    /// The limits.
    pub limits: EngineLimits,
    /// The block table.
    pub blocks: BlockTable,
    /// The colors and sizes.
    pub palette: Palette,
}
