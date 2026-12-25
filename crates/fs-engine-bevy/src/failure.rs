//! The words of an engine failure: every render failure is answered as `engine-failed` with one closed [`EngineFailure`] word.
//! The text of the failure never goes into the refusal (no free text, no path). `size-unsupported` is only for a scene that asks
//! for more than the capabilities, and it is made by the mapping, never here.
//!
//! Pattern: Mapping table (failure kind to closed word).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_compositor_scene::{EngineFailure, SceneRefusal, engine_failed};

use crate::headless::RenderFailure;

/// The closed word of a render failure. No adapter or a gone device is `DeviceLost`; a frame that did not arrive in time is
/// `DriverError`; an empty read-back and a stopped render thread (a caught panic) are `Other`.
#[must_use]
pub fn failure_word(failure: &RenderFailure) -> EngineFailure {
    match failure {
        RenderFailure::NoAdapter(_) => EngineFailure::DeviceLost,
        RenderFailure::NoFrame => EngineFailure::DriverError,
        RenderFailure::Empty | RenderFailure::Stopped => EngineFailure::Other,
    }
}

/// The refusal `engine-failed` for a render failure; it carries the closed word only.
#[must_use]
pub fn refusal_for(failure: &RenderFailure) -> SceneRefusal {
    engine_failed(failure_word(failure))
}

/// The refusal for a PNG encoding failure: `engine-failed` with the word `Other`.
#[must_use]
pub fn encode_failed() -> SceneRefusal {
    engine_failed(EngineFailure::Other)
}
