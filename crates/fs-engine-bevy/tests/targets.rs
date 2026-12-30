//! Rows of the per-target event queues and of the audience: two targets never see each other's events, an unknown target answers an
//! empty list, and the engine never makes a `Compositor` audience itself (the engine host sets it from the verified stamp; the engine
//! only compares it).
//!
//! Pattern: Rows against a real renderer, and a source scan.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{draw_for, engine_or_skip, node, trusted, window};
use fs_core_engine::{
    AiMark, ConnectionAudience, DrawTarget, EngineDraw, Gesture, Point, RawInput, SceneCode,
};

fn press(x: i32, y: i32) -> RawInput {
    RawInput {
        position: Some(Point { x, y }),
        gesture: Gesture::Press(Point { x, y }),
    }
}

#[test]
fn two_targets_do_not_see_each_others_events() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "button", (0, 30, 50, 20))],
        trusted(AiMark::Absent),
    );
    let (first, second) = (DrawTarget(1), DrawTarget(2));
    draw_for(&engine, first, &scene).unwrap();
    draw_for(&engine, second, &scene).unwrap();
    assert!(engine.input(first, press(10, 40)).is_some());
    assert_eq!(engine.deliver_client(second).len(), 0, "not the second's");
    assert_eq!(engine.deliver_client(first).len(), 1, "the first's own");
    assert!(engine.input(second, press(10, 5)).is_some());
    let compositor = ConnectionAudience::Compositor;
    assert_eq!(engine.deliver_trusted(first, compositor).unwrap().len(), 0);
    assert_eq!(engine.deliver_trusted(second, compositor).unwrap().len(), 1);
}

#[test]
fn an_unknown_target_answers_an_empty_list() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "button", (0, 30, 50, 20))],
        trusted(AiMark::Absent),
    );
    draw_for(&engine, DrawTarget(1), &scene).unwrap();
    assert!(engine.input(DrawTarget(1), press(10, 40)).is_some());
    let unknown = DrawTarget(99);
    assert_eq!(engine.deliver_client(unknown).len(), 0);
    assert!(engine.input(unknown, press(10, 40)).is_none());
    let taken = engine.deliver_trusted(unknown, ConnectionAudience::Compositor);
    assert_eq!(taken.unwrap().len(), 0);
    assert_eq!(engine.deliver_client(DrawTarget(1)).len(), 1, "untouched");
}

#[test]
fn the_audience_is_checked_before_the_target_for_trusted_events() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let refused = engine.deliver_trusted(DrawTarget(99), ConnectionAudience::Other);
    assert_eq!(
        refused.unwrap_err().code(),
        SceneCode::TrustedEventsNeedCompositorAudience
    );
}

#[test]
fn the_engine_never_constructs_a_compositor_audience() {
    let sources = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut seen = 0;
    for entry in std::fs::read_dir(sources).unwrap() {
        let text = std::fs::read_to_string(entry.unwrap().path()).unwrap();
        for line in text
            .lines()
            .filter(|line| !line.trim_start().starts_with("//"))
        {
            if line.contains("Audience::Compositor") {
                seen += 1;
                assert!(line.contains("!= ConnectionAudience::Compositor"), "{line}");
            }
        }
    }
    assert_eq!(seen, 1, "only the one comparison in deliver_trusted");
}

#[test]
fn a_forgotten_target_takes_no_input_and_leaves_the_other_target_alone() {
    let Some(engine) = engine_or_skip() else {
        return;
    };
    let scene = window(
        vec![node(2, "button", (0, 30, 50, 20))],
        trusted(AiMark::Absent),
    );
    let (first, second) = (DrawTarget(1), DrawTarget(2));
    draw_for(&engine, first, &scene).unwrap();
    draw_for(&engine, second, &scene).unwrap();
    assert!(engine.input(first, press(10, 40)).is_some());
    engine.forget(first);
    assert_eq!(
        engine.deliver_client(first).len(),
        0,
        "queued events are gone"
    );
    assert!(
        engine.input(first, press(10, 40)).is_none(),
        "no scene any more"
    );
    assert!(
        engine.input(second, press(10, 40)).is_some(),
        "the other target stays"
    );
    engine.forget(DrawTarget(99));
}
