//! `fs-engine-bevy`: the 3D and scene engine of the FreeSynergy compositor. It implements `EngineDraw` of the draw contract
//! `fs-core-engine` with Bevy (foreign code, wrapped, never changed), headless: a checked scene is drawn offscreen into a
//! texture and answered as a PNG frame.
//!
//! The mapping from a scene to a plan ([`plan_scene`]) is pure and holds the rules: the contract check first, an unknown block
//! name is refused, the size is bounded, the trusted layer comes only from the contract and is drawn last, and no node id is
//! invented. The render step ([`BevyEngine`]) only follows the plan.
//!
//! Pattern: Port implementation (`EngineDraw`) with a pure mapping in front of a foreign renderer.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![deny(missing_docs)]
#![warn(clippy::pedantic)]

mod blocks;
mod client_plan;
mod clip;
mod editing;
mod encode;
mod engine;
mod events;
mod failure;
mod field;
mod field_editor;
mod grid;
mod headless;
mod limits;
mod mapping;
mod marks;
mod palette;
mod picture;
mod plan;
mod settings;
mod slots;
mod trusted_plan;
mod worker;
mod world;

pub use blocks::{BlockKind, BlockTable};
pub use clip::{outside, overlaps};
pub use engine::{BevyEngine, EngineUnavailable};
pub use events::{EVENTS_CODE_CEILING, EventQueue};
pub use failure::{encode_failed, failure_word, refusal_for};
pub use field_editor::{FieldCommand, FieldReading};
pub use headless::RenderFailure;
pub use limits::{EngineLimits, TEXTURE_BYTES_CODE_CEILING};
pub use mapping::{Mapping, area_of, plan_scene};
pub use palette::{Palette, Rgba};
pub use picture::{Bitmap, NoPictures, PictureSource};
pub use plan::{
    Area, FIELD_MARKS_MAX, FieldMark, Origin, Paint, PlanItem, SELECTION_RECTS_MAX, TrustedPart,
    WorldPlan,
};
pub use settings::{AdapterChoice, EngineSettings};
