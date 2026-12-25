//! Rows of the engine failure words: every render failure is `engine-failed` with one closed word and no text; an oversized
//! scene stays `size-unsupported`.
//!
//! Pattern: Rows of a mapping table.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{draw, engine_or_skip, trusted, window};
use fs_core_compositor_scene::{AiMark, EngineFailure, SceneCode, engine_failed};
use fs_engine_bevy::{
    AdapterChoice, BevyEngine, EngineSettings, NoPictures, RenderFailure, encode_failed,
    refusal_for,
};
use std::sync::Arc;

#[test]
fn a_missing_adapter_is_device_lost_without_the_reason_text() {
    let settings = EngineSettings {
        adapter: AdapterChoice::Named("no-such-adapter-zz".to_owned()),
        ..EngineSettings::default()
    };
    let unavailable = BevyEngine::start(settings, Arc::new(NoPictures))
        .err()
        .unwrap();
    assert_eq!(
        unavailable.refusal(),
        engine_failed(EngineFailure::DeviceLost)
    );
    assert_eq!(unavailable.refusal().code(), SceneCode::EngineFailed);
}

#[test]
fn each_render_failure_has_its_closed_word() {
    let cases = [
        (
            RenderFailure::NoAdapter("secret text".into()),
            EngineFailure::DeviceLost,
        ),
        (RenderFailure::NoFrame, EngineFailure::DriverError),
        (RenderFailure::Empty, EngineFailure::Other),
        (RenderFailure::Stopped, EngineFailure::Other),
    ];
    for (failure, word) in cases {
        let refused = refusal_for(&failure);
        assert_eq!(refused, engine_failed(word), "{failure:?}");
        assert_eq!(refused.params().count(), 1, "one word, no free text");
    }
}

#[test]
fn an_encoding_failure_is_other() {
    assert_eq!(encode_failed(), engine_failed(EngineFailure::Other));
}

#[test]
fn an_oversized_scene_still_answers_size_unsupported() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let mut scene = window(vec![], trusted(AiMark::Absent));
    scene.root.geometry = common::geometry(0, 0, 5000, 100);
    let refused = draw(&engine, &scene).unwrap_err();
    assert_eq!(refused.code(), SceneCode::SizeUnsupported);
}
