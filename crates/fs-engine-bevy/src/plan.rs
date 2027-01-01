//! The plan: the scene as a flat list of things to draw, in drawing order, with no Bevy type in it. The rules live in the
//! mapping that builds it (`plan_scene`); the render step only follows it.
//!
//! Pattern: Value object (a description of the world to draw; builder in `mapping.rs`).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_engine::NodeId;

use crate::palette::Rgba;
use crate::picture::Bitmap;

/// Which part of the trusted layer an item belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrustedPart {
    /// The frame: the bar and the program name.
    Frame,
    /// The AI mark.
    AiMark,
    /// The outline of the safe zone.
    SafeZone,
    /// The vault or door prompt.
    Prompt,
}

/// Who an item comes from: a client node or a part of the trusted layer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A node of the client tree.
    Client(NodeId),
    /// The trusted layer, built by the compositor.
    Trusted(TrustedPart),
}

/// A rectangle in logical pixels, origin at the top left of the frame.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    /// The left edge.
    pub x: i32,
    /// The top edge.
    pub y: i32,
    /// The width.
    pub width: u32,
    /// The height.
    pub height: u32,
}

/// What an item draws.
#[derive(Clone, Debug, PartialEq)]
pub enum Paint {
    /// A filled area.
    Fill(Rgba),
    /// A text inside the area.
    Text {
        /// The displayed text.
        text: String,
        /// The text color.
        color: Rgba,
        /// The text size in pixels.
        size: f32,
    },
    /// A picture; `None` pixels mean a placeholder tile of the given color.
    Picture {
        /// The pixels, when the source knew the picture.
        bitmap: Option<Bitmap>,
        /// The tile color used without pixels.
        placeholder: Rgba,
    },
}

/// One thing to draw.
#[derive(Clone, Debug, PartialEq)]
pub struct PlanItem {
    /// Who asked for it.
    pub origin: Origin,
    /// Where it sits.
    pub area: Area,
    /// What it draws.
    pub paint: Paint,
}

/// The most field marks (caret and selection of a focused field) in one plan: one window has one keyboard focus.
pub const FIELD_MARKS_MAX: usize = 1;
/// The most selection rectangles drawn for one mark: a selection over more lines is cut.
pub const SELECTION_RECTS_MAX: usize = 64;

/// The caret and the selection of the focused input field, asked of the render world: only the editor of the field knows the glyph
/// geometry, so the plan names the field and the render step places the rectangles (the value text is drawn by the plan as usual).
#[derive(Clone, Debug, PartialEq)]
pub struct FieldMark {
    /// The node of the field.
    pub node: NodeId,
    /// The area of the value text inside the input box; the rectangles are clamped to it.
    pub text_area: Area,
    /// The text size in pixels, the same as the drawn value text.
    pub size: f32,
    /// The field holds a secret: the caret sits after the last dot and no selection is drawn.
    pub masked: bool,
    /// The displayed value the editor starts with when it does not exist yet (four dots for a secret).
    pub value: String,
    /// The color of the caret.
    pub caret: Rgba,
    /// The color of the selection highlight.
    pub selection: Rgba,
}

/// The whole plan of one frame: the size and the items from first drawn to last drawn.
#[derive(Clone, Debug, PartialEq)]
pub struct WorldPlan {
    /// The frame width in pixels.
    pub width: u32,
    /// The frame height in pixels.
    pub height: u32,
    /// The client nodes of the scene in drawing order.
    pub nodes: Vec<NodeId>,
    /// The items in drawing order; every trusted item comes after every client item.
    pub items: Vec<PlanItem>,
    /// The caret and selection wanted over the focused input field: none, or one (two focused fields are a plan error and give none).
    pub fields: Vec<FieldMark>,
}

impl WorldPlan {
    /// The ids of the client nodes the frame holds, in drawing order (the only ids an event may name; also nodes that draw nothing).
    #[must_use]
    pub fn client_nodes(&self) -> &[NodeId] {
        &self.nodes
    }

    /// Whether the order rule holds: no client item after a trusted item.
    #[must_use]
    pub fn trusted_is_last(&self) -> bool {
        let first_trusted = self
            .items
            .iter()
            .position(|item| matches!(item.origin, Origin::Trusted(_)));
        first_trusted.is_none_or(|at| {
            self.items[at..]
                .iter()
                .all(|item| matches!(item.origin, Origin::Trusted(_)))
        })
    }
}
