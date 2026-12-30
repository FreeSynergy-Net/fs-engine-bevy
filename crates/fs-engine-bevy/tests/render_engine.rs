//! Rows of the engine as a whole on a real adapter: capabilities, refusals, events and the adapter choice.
//!
//! Pattern: Rows against a real renderer.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{draw, engine_or_skip, node, pixel, trusted, window};
use fs_core_engine::{
    AiMark, ConnectionAudience, DrawTarget, EngineDraw, FrameFormat, Gesture, NodeId, Point,
    RawInput, Routed, SceneCode, SceneEvent,
};
use std::sync::Arc;

use fs_engine_bevy::{AdapterChoice, BevyEngine, EngineSettings, NoPictures, Palette};

fn rgba(color: fs_engine_bevy::Rgba) -> [u8; 4] {
    color.0
}

#[test]
fn the_adapter_is_named() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    println!("adapter: {}", engine.adapter_name());
    assert_ne!(engine.adapter_name(), "");
}

#[test]
fn the_capabilities_answer_blocks_size_and_png() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let caps = engine.capabilities();
    assert_eq!(caps.formats, [FrameFormat::Png]);
    assert_eq!((caps.max_size.width, caps.max_size.height), (4096, 4096));
    assert_ne!(caps.blocks.len(), 0);
}

#[test]
fn a_refused_scene_gives_no_frame_and_no_input_target() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "sparkle", (0, 0, 10, 10))],
        trusted(AiMark::Absent),
    );
    let refused = draw(&engine, &scene).unwrap_err();
    assert_eq!(refused.code(), SceneCode::BlockUnsupported);
    assert_eq!(engine.input(DrawTarget(1), press(5, 5)), None);
}

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

#[test]
fn a_press_reaches_the_client_node_under_it_and_is_delivered_once() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "button", (0, 30, 50, 20))],
        trusted(AiMark::Absent),
    );
    draw(&engine, &scene).unwrap();
    assert!(matches!(
        engine.input(DrawTarget(1), press(10, 40)),
        Some(Routed::Client(_))
    ));
    let event = SceneEvent {
        node: NodeId::new(2),
        gesture: Gesture::Press(Point { x: 10, y: 40 }),
    };
    assert_eq!(engine.deliver_client(DrawTarget(1)), [event]);
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
}

#[test]
fn a_press_in_the_safe_zone_goes_to_the_trusted_path_only() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "panel", (0, 0, 200, 100))],
        trusted(AiMark::Absent),
    );
    draw(&engine, &scene).unwrap();
    assert!(matches!(
        engine.input(DrawTarget(1), press(10, 5)),
        Some(Routed::Trusted(_))
    ));
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 0);
    let refused = engine
        .deliver_trusted(DrawTarget(1), ConnectionAudience::Other)
        .unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
    let taken = engine.deliver_trusted(DrawTarget(1), ConnectionAudience::Compositor);
    assert_eq!(taken.unwrap().len(), 1, "the refused call took nothing");
}

#[test]
fn a_trusted_layer_does_not_pass_the_check_on_a_client_connection() {
    let scene = window(vec![], trusted(AiMark::Present));
    let refused = scene.check_for(ConnectionAudience::Other).unwrap_err();
    assert_eq!(
        refused.code(),
        SceneCode::TrustedLayerNeedsCompositorAudience
    );
}

#[test]
fn an_adapter_that_does_not_exist_is_a_typed_error_not_a_panic() {
    let settings = EngineSettings {
        adapter: AdapterChoice::Named("no-such-adapter-zz".to_owned()),
        ..EngineSettings::default()
    };
    // A typed error with a reason, never a panic. Where the machine has no adapter at all, Bevy fails before it can name the missing
    // one, so the reason only names it when there are adapters (card).
    let refused = BevyEngine::start(settings, Arc::new(NoPictures)).err();
    assert!(refused.is_some_and(|unavailable| !unavailable.reason.is_empty()));
}

#[test]
fn the_best_adapter_draws_too() {
    let settings = EngineSettings {
        adapter: AdapterChoice::Automatic,
        ..EngineSettings::default()
    };
    let Ok(engine) = BevyEngine::start(settings, Arc::new(NoPictures)) else {
        println!("SKIPPED: no graphics adapter in this environment");
        return;
    };
    println!("adapter: {}", engine.adapter_name());
    let scene = window(
        vec![node(2, "panel", (10, 30, 80, 40))],
        trusted(AiMark::Absent),
    );
    let frame = draw(&engine, &scene).unwrap();
    assert_eq!(pixel(&frame.bytes, 40, 50), rgba(Palette::default().area));
}
